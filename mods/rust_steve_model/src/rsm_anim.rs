//! Bedrock `.animation.json` Keyframe + Molang Expression Evaluator + Anime Physics Animator!
//! Computes smooth per-bone `PartOverride` poses every frame for Horizon's `kept_model`.

use std::collections::BTreeMap;

use mod_api::{MobRender, PartOverride, PartPose};

use crate::rsm_json::JsonVal;

#[derive(Debug, Clone)]
pub struct MolangContext {
    pub anim_time: f32,
    pub ground_speed: f32,
    pub head_y_rot: f32,
    pub head_x_rot: f32,
}

/// Evaluates common Minecraft Bedrock Molang math expressions (`math.sin`, `math.cos`, `query.*`).
pub fn eval_molang(expr: &str, ctx: &MolangContext) -> f32 {
    let s = expr.trim();
    if let Ok(n) = s.parse::<f32>() {
        return n;
    }
    let replaced = s
        .replace("query.anim_time", &format!("{:.4}", ctx.anim_time))
        .replace("query.life_time", &format!("{:.4}", ctx.anim_time))
        .replace("query.ground_speed", &format!("{:.4}", ctx.ground_speed))
        .replace("query.head_y_rotation", &format!("{:.4}", ctx.head_y_rot))
        .replace("query.head_x_rotation", &format!("{:.4}", ctx.head_x_rot));
    eval_simple_expr(&replaced).unwrap_or(0.0)
}

fn eval_simple_expr(s: &str) -> Option<f32> {
    let s = s.trim();
    if let Ok(v) = s.parse::<f32>() {
        return Some(v);
    }
    if let Some(inner) = s.strip_prefix("math.sin(").and_then(|x| x.strip_suffix(')')) {
        return Some(eval_simple_expr(inner)?.to_radians().sin());
    }
    if let Some(inner) = s.strip_prefix("math.cos(").and_then(|x| x.strip_suffix(')')) {
        return Some(eval_simple_expr(inner)?.to_radians().cos());
    }
    if let Some(inner) = s.strip_prefix("math.abs(").and_then(|x| x.strip_suffix(')')) {
        return Some(eval_simple_expr(inner)?.abs());
    }
    // Split on top-level '+' or '-' or '*'
    let mut depth = 0i32;
    let bytes = s.as_bytes();
    for (idx, &b) in bytes.iter().enumerate().rev() {
        match b {
            b')' => depth += 1,
            b'(' => depth -= 1,
            b'+' if depth == 0 && idx > 0 => {
                return Some(eval_simple_expr(&s[..idx])? + eval_simple_expr(&s[idx + 1..])?);
            }
            b'-' if depth == 0 && idx > 0 => {
                let prev = bytes[idx - 1];
                if !matches!(prev, b'+' | b'-' | b'*' | b'/' | b'(' | b' ') {
                    return Some(eval_simple_expr(&s[..idx])? - eval_simple_expr(&s[idx + 1..])?);
                }
            }
            _ => {}
        }
    }
    depth = 0;
    for (idx, &b) in bytes.iter().enumerate().rev() {
        match b {
            b')' => depth += 1,
            b'(' => depth -= 1,
            b'*' if depth == 0 && idx > 0 => {
                return Some(eval_simple_expr(&s[..idx])? * eval_simple_expr(&s[idx + 1..])?);
            }
            b'/' if depth == 0 && idx > 0 => {
                let r = eval_simple_expr(&s[idx + 1..])?;
                return Some(if r.abs() < 1e-6 { 0.0 } else { eval_simple_expr(&s[..idx])? / r });
            }
            _ => {}
        }
    }
    None
}

#[derive(Debug, Clone, Default)]
pub struct BedrockAnimClip {
    pub loop_anim: bool,
    pub length: f32,
    pub bone_rotations: BTreeMap<String, Vec<(f32, [String; 3])>>,
}

impl BedrockAnimClip {
    /// Parse first animation clip from a standard Bedrock `.animation.json` file!
    pub fn parse_first_from_json(src: &str) -> Option<Self> {
        let root = JsonVal::parse(src)?;
        let anims = root.get("animations")?.as_obj()?;
        let (_name, clip) = anims.iter().next()?;
        let loop_anim = clip.get("loop").and_then(JsonVal::as_bool).unwrap_or(true);
        let length = clip.get("animation_length").and_then(JsonVal::as_f32).unwrap_or(2.0).max(0.1);
        let mut bone_rotations = BTreeMap::new();
        if let Some(bones) = clip.get("bones").and_then(JsonVal::as_obj) {
            for (bname, bval) in bones {
                if let Some(rot) = bval.get("rotation") {
                    let mut keys = Vec::new();
                    if let Some(arr) = rot.as_arr() {
                        if arr.len() >= 3 {
                            let to_s = |v: &JsonVal| match v {
                                JsonVal::Num(n) => format!("{}", n),
                                JsonVal::Str(s) => s.clone(),
                                _ => "0".to_string(),
                            };
                            keys.push((0.0, [to_s(&arr[0]), to_s(&arr[1]), to_s(&arr[2])]));
                        }
                    } else if let Some(kf_map) = rot.as_obj() {
                        for (ts_str, val) in kf_map {
                            let ts = ts_str.parse::<f32>().unwrap_or(0.0);
                            if let Some(arr) = val.as_arr() {
                                if arr.len() >= 3 {
                                    let to_s = |v: &JsonVal| match v {
                                        JsonVal::Num(n) => format!("{}", n),
                                        JsonVal::Str(s) => s.clone(),
                                        _ => "0".to_string(),
                                    };
                                    keys.push((ts, [to_s(&arr[0]), to_s(&arr[1]), to_s(&arr[2])]));
                                }
                            }
                        }
                        keys.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
                    }
                    if !keys.is_empty() {
                        bone_rotations.insert(bname.clone(), keys);
                    }
                }
            }
        }
        Some(Self { loop_anim, length, bone_rotations })
    }

    pub fn sample_bone_rot_deg(&self, bone: &str, ctx: &MolangContext) -> Option<[f32; 3]> {
        let keys = self.bone_rotations.get(bone)?;
        if keys.is_empty() {
            return None;
        }
        let t = if self.loop_anim { ctx.anim_time % self.length } else { ctx.anim_time.min(self.length) };
        let eval_triplet = |tri: &[String; 3]| -> [f32; 3] {
            [eval_molang(&tri[0], ctx), eval_molang(&tri[1], ctx), eval_molang(&tri[2], ctx)]
        };
        if keys.len() == 1 || t <= keys[0].0 {
            return Some(eval_triplet(&keys[0].1));
        }
        for w in keys.windows(2) {
            if t >= w[0].0 && t <= w[1].0 {
                let span = (w[1].0 - w[0].0).max(1e-4);
                let alpha = ((t - w[0].0) / span).clamp(0.0, 1.0);
                let a = eval_triplet(&w[0].1);
                let b = eval_triplet(&w[1].1);
                return Some([
                    a[0] + (b[0] - a[0]) * alpha,
                    a[1] + (b[1] - a[1]) * alpha,
                    a[2] + (b[2] - a[2]) * alpha,
                ]);
            }
        }
        Some(eval_triplet(&keys.last()?.1))
    }
}

/// Computes expressive Anime RPG skeletal animation overrides (head tracking, twin-tail physics,
/// cape flutter, breathing, walk/sprint swing, and jump lift) + optional Bedrock `.animation.json` layer!
pub fn build_frame_overrides(
    mob: &MobRender<'_>,
    bones: &BTreeMap<String, (u32, PartPose)>,
    custom_clip: Option<&BedrockAnimClip>,
) -> Vec<PartOverride> {
    let t = mob.age * 0.05; // seconds
    let walk_pos = mob.walk_position;
    let walk_spd = mob.walk_speed.clamp(0.0, 1.0);

    // Smooth head delta relative to body yaw
    let mut head_dy = (mob.head_yaw - mob.body_yaw) % 360.0;
    if head_dy > 180.0 { head_dy -= 360.0; }
    if head_dy < -180.0 { head_dy += 360.0; }
    let head_y_rad = head_dy.clamp(-65.0, 65.0).to_radians();
    let head_x_rad = mob.pitch.clamp(-55.0, 55.0).to_radians();

    let breathe = (t * 2.4).sin();
    let swing = (walk_pos * 0.6662).cos() * 0.85 * walk_spd;
    let arm_idle = (t * 2.1).sin() * 0.055;
    let jump_lift = if !mob.on_ground { 0.28 } else { 0.0 };

    let mctx = MolangContext {
        anim_time: t,
        ground_speed: walk_spd * 4.3,
        head_y_rot: head_dy,
        head_x_rot: mob.pitch,
    };

    let mut out = Vec::with_capacity(bones.len());
    for (name, &(idx, base)) in bones {
        let mut p = base;
        match name.as_str() {
            "body" => {
                p.y += breathe * 0.16;
                p.x_rot += walk_spd * 0.06;
            }
            "head" => {
                p.y_rot += head_y_rad;
                p.x_rot += head_x_rad + breathe * 0.025;
            }
            "hair_left" => {
                p.x_rot += 0.10 + walk_spd * 0.35 + jump_lift * 0.6 + (t * 2.8).sin() * 0.06;
                p.z_rot += -0.10 + (t * 2.2).cos() * 0.07 - walk_spd * 0.12;
            }
            "hair_right" => {
                p.x_rot += 0.10 + walk_spd * 0.35 + jump_lift * 0.6 + (t * 2.8 + 0.9).sin() * 0.06;
                p.z_rot += 0.10 - (t * 2.2 + 0.9).cos() * 0.07 + walk_spd * 0.12;
            }
            "cape" => {
                p.x_rot += 0.14 + walk_spd * 0.55 + jump_lift * 0.75 + (t * 3.4).sin() * (0.06 + walk_spd * 0.12);
            }
            "skirt" => {
                p.x_rot += walk_spd * 0.10 + (walk_pos * 1.33).sin().abs() * 0.07 * walk_spd;
            }
            "right_arm" => {
                p.x_rot += -swing * 0.75 + arm_idle - jump_lift * 0.4;
                p.z_rot += 0.06 + breathe * 0.025;
            }
            "left_arm" => {
                p.x_rot += swing * 0.75 - arm_idle - jump_lift * 0.4;
                p.z_rot += -0.06 - breathe * 0.025;
            }
            "right_leg" => {
                p.x_rot += swing + jump_lift * 0.35;
            }
            "left_leg" => {
                p.x_rot += -swing - jump_lift * 0.25;
            }
            _ => {}
        }

        // Layer optional user Bedrock `.animation.json` keyframes on top!
        if let Some(clip) = custom_clip {
            if let Some(rot_deg) = clip.sample_bone_rot_deg(name, &mctx) {
                p.x_rot += rot_deg[0].to_radians();
                p.y_rot += rot_deg[1].to_radians();
                p.z_rot += rot_deg[2].to_radians();
            }
        }

        out.push(PartOverride::new(idx, p, true));
    }
    out
}
