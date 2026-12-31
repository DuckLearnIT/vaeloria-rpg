#![allow(dead_code)]
//! Rust Steve Model (`rust_steve_model`) — Clean-Room Open Bedrock 3D Model Engine for Horizon 26.4.1!
//! - Parses standard Blockbench / Minecraft Bedrock `.geo.json` + `.animation.json` + Molang
//! - GPU-caches hierarchical skeletal models via Horizon's `DrawClientHost::keep_model` & `kept_model`
//! - Replaces Player model (`render_player_pre`) AND Vaeloria Companions/NPCs (`render_living_pre` — Lyra & Garrick!)
//! - Interactive Mouse-Clickable Model Picker UI on `[Y]` + `/rsm` commands + hot-reloadable `custom_models/` folder!

mod rsm_anim;
mod rsm_bedrock;
mod rsm_builtin_models;
mod rsm_json;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

use mod_api::{
    self, ClientHost, ClientTickPostEvent, Command, DrawContext, Flow, Hooks, Identifier,
    KeptModel, KeyConflictContext, KeyRegistration, PartPose, RegisterCommandsEvent, Registrar,
    RegistrationContext, RenderLivingPreEvent, RenderPlayerPreEvent, RunModCommandEvent,
    ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent, ScreenRenderPostEvent, ServerHost,
    command::CommandArgumentValue,
    text::Text,
};

use rsm_anim::{BedrockAnimClip, build_frame_overrides};
use rsm_bedrock::BedrockGeometry;
use rsm_builtin_models::{ANIME_FEMALE_GEO_JSON, ANIME_MALE_GEO_JSON};

const RSM_SCREEN_ID: &str = "rust_steve_model";

#[derive(Clone)]
struct LoadedModel {
    id: String,
    display_name: String,
    desc: String,
    sprite: String,
    kept: KeptModel,
    bones: BTreeMap<String, (u32, PartPose)>,
    anim_clip: Option<BedrockAnimClip>,
}

#[derive(Clone, Copy)]
struct RsmButton {
    rect: [f32; 4],
    kind: RsmBtnKind,
}

#[derive(Clone, Copy)]
enum RsmBtnKind {
    Close,
    SelectPlayerModel(usize),
    SelectVanilla,
    ToggleNpcModels,
    ReloadCustom,
}

struct RsmState {
    initialized: bool,
    models: Vec<LoadedModel>,
    active_player_model: Option<String>, // None = Vanilla Steve
    npc_models_enabled: bool,
    ui_open: bool,
    mod_screen_was_open: bool,
    prev_y_down: bool,
    buttons: Vec<RsmButton>,
    status_toast: Option<(String, u16)>,
}

impl Default for RsmState {
    fn default() -> Self {
        Self {
            initialized: false,
            models: Vec::new(),
            active_player_model: Some("vaeloria_aria".to_string()),
            npc_models_enabled: true,
            ui_open: false,
            mod_screen_was_open: false,
            prev_y_down: false,
            buttons: Vec::new(),
            status_toast: None,
        }
    }
}

#[derive(Default)]
struct RustSteveModelMod {
    state: Mutex<RsmState>,
}

impl RustSteveModelMod {
    fn custom_models_dir() -> Option<PathBuf> {
        let appdata = std::env::var("APPDATA").ok()?;
        let p = PathBuf::from(appdata)
            .join("horizon")
            .join("instances")
            .join("vaeloriarpg")
            .join("custom_models");
        let _ = std::fs::create_dir_all(&p);
        Some(p)
    }

    fn load_all_models(&self, host: &mut dyn ClientHost, st: &mut RsmState) {
        st.models.clear();
        let builtins = [
            (
                "vaeloria_aria",
                "Aria — Kiếm Sĩ Anime (Tóc 2 Chùm + Áo Choàng)",
                "Model Bedrock 10 xương • Tóc & áo choàng rung động vật lý",
                "rust_steve_model:entity/vaeloria_aria",
                ANIME_FEMALE_GEO_JSON,
            ),
            (
                "vaeloria_kael",
                "Kael — Lữ Khách Kiếm Sĩ (Áo Khoác Chàm + Khăn Choàng)",
                "Model Bedrock 8 xương • Phong cách kiếm khách phương Đông",
                "rust_steve_model:entity/vaeloria_kael",
                ANIME_MALE_GEO_JSON,
            ),
            (
                "lyra_starlight",
                "Lyra — Tinh Quang Đèn Lồng (Đồng Hành Chính)",
                "Model Bedrock 10 xương • Tóc bạch kim, kẹp sao vàng & váy lam",
                "rust_steve_model:entity/lyra_starlight",
                ANIME_FEMALE_GEO_JSON,
            ),
            (
                "garrick_smith",
                "Chú Garrick — Thợ Rèn Solbrook",
                "Model Bedrock 8 xương • Tạp dề da & găng lửa lò rèn",
                "rust_steve_model:entity/garrick_smith",
                ANIME_MALE_GEO_JSON,
            ),
        ];

        for (id, display, desc, sprite, geo_json) in builtins {
            if let Some(geom) = BedrockGeometry::parse_geo_json(geo_json) {
                let (mp, bones) = geom.compile_to_model_part();
                if let Ok(ident) = Identifier::from_parts("rust_steve_model", id) {
                    if let Ok(kept) = host.keep_model(&ident, &mp) {
                        st.models.push(LoadedModel {
                            id: id.to_string(),
                            display_name: display.to_string(),
                            desc: desc.to_string(),
                            sprite: sprite.to_string(),
                            kept,
                            bones,
                            anim_clip: None,
                        });
                    }
                }
            }
        }

        // Also hot-load any user-dropped Blockbench Bedrock `.geo.json` + `.animation.json` packs in `custom_models/<pack>/`!
        if let Some(dir) = Self::custom_models_dir() {
            if let Ok(entries) = std::fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if !path.is_dir() {
                        continue;
                    }
                    let Some(folder_name) = path.file_name().and_then(|s| s.to_str()) else {
                        continue;
                    };
                    let slug: String = folder_name
                        .to_lowercase()
                        .chars()
                        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
                        .collect();
                    if slug.is_empty() || st.models.iter().any(|m| m.id == slug) {
                        continue;
                    }
                    // Find first `.geo.json` and optional `.animation.json` inside folder
                    let mut geo_text = None;
                    let mut anim_text = None;
                    if let Ok(files) = std::fs::read_dir(&path) {
                        for f in files.flatten() {
                            let fp = f.path();
                            let fname = fp.file_name().and_then(|s| s.to_str()).unwrap_or("");
                            if fname.ends_with(".geo.json") && geo_text.is_none() {
                                geo_text = std::fs::read_to_string(&fp).ok();
                            } else if fname.ends_with(".animation.json") && anim_text.is_none() {
                                anim_text = std::fs::read_to_string(&fp).ok();
                            }
                        }
                    }
                    if let Some(raw_geo) = geo_text {
                        if let Some(geom) = BedrockGeometry::parse_geo_json(&raw_geo) {
                            let (mp, bones) = geom.compile_to_model_part();
                            let anim_clip = anim_text.and_then(|a| BedrockAnimClip::parse_first_from_json(&a));
                            if let Ok(ident) = Identifier::from_parts("rust_steve_model", &slug) {
                                if let Ok(kept) = host.keep_model(&ident, &mp) {
                                    st.models.push(LoadedModel {
                                        id: slug.clone(),
                                        display_name: format!("★ [Custom Bedrock] {}", folder_name),
                                        desc: format!("Nạp từ custom_models/{} ({} xương)", folder_name, bones.len()),
                                        sprite: "rust_steve_model:entity/vaeloria_aria".to_string(),
                                        kept,
                                        bones,
                                        anim_clip,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
        st.initialized = true;
    }

    fn draw_picker_ui(&self, draw: &mut dyn DrawContext, st: &mut RsmState, mouse: [f32; 2]) {
        let [sw, sh] = draw.size();
        let [mx, my] = mouse;
        let hit = |r: [f32; 4]| mx >= r[0] && mx <= r[0] + r[2] && my >= r[1] && my <= r[1] + r[3];

        draw.fill([0.0, 0.0, sw, sh], 0x77090705);
        let bw = 408.0;
        let rows = st.models.len().min(5);
        let bh = 96.0 + (rows as f32) * 32.0;
        let bx = (sw - bw) * 0.5;
        let by = (sh - bh) * 0.5;

        draw.fill([bx - 1.5, by - 1.5, bw + 3.0, bh + 3.0], 0xFFD8AE5E);
        draw.fill([bx - 0.5, by - 0.5, bw + 1.0, bh + 1.0], 0xFF8C6932);
        draw.fill_gradient([bx, by, bw, bh], 0xF028221C, 0xE81C1814);

        draw.text_scaled("✦ RUST STEVE MODEL (BEDROCK 3D ENGINE — [Y])", [bx + 10.0, by + 8.0], 0xFFD8AE5E, true, 0.80);
        draw.fill([bx + 10.0, by + 22.0, bw - 20.0, 1.0], 0xFF8C6932);

        let mut btns = Vec::new();
        let close_r = [bx + bw - 20.0, by + 5.0, 14.0, 13.0];
        draw.fill(close_r, if hit(close_r) { 0xFFD64545 } else { 0x77442222 });
        draw.text_scaled("X", [close_r[0] + 4.5, close_r[1] + 2.5], 0xFFFFFFFF, true, 0.78);
        btns.push(RsmButton { rect: close_r, kind: RsmBtnKind::Close });

        let mut cy = by + 28.0;
        for (i, m) in st.models.iter().take(5).enumerate() {
            let active = st.active_player_model.as_deref() == Some(m.id.as_str());
            let r = [bx + 12.0, cy, bw - 24.0, 27.0];
            let hov = hit(r);
            draw.fill([r[0] - 0.5, r[1] - 0.5, r[2] + 1.0, r[3] + 1.0], if active || hov { 0xFFD8AE5E } else { 0xFF8C6932 });
            draw.fill(r, if active { 0xAA2F4B3B } else if hov { 0xBB564228 } else { 0x66342A1E });
            let tag = if active { "[ĐANG DÙNG] " } else { "" };
            draw.text_scaled(&format!("{}{}", tag, m.display_name), [r[0] + 6.0, r[1] + 4.0], if active { 0xFF4EC286 } else { 0xFF74C6F4 }, true, 0.74);
            draw.text_scaled(&m.desc, [r[0] + 6.0, r[1] + 15.0], 0xFFF5EAD6, true, 0.64);
            btns.push(RsmButton { rect: r, kind: RsmBtnKind::SelectPlayerModel(i) });
            cy += 32.0;
        }

        // Bottom control row: Vanilla Steve | Toggle Lyra/Garrick 3D | Reload custom_models/
        let row_y = by + bh - 38.0;
        let b1 = [bx + 12.0, row_y, 118.0, 17.0];
        let b2 = [bx + 136.0, row_y, 152.0, 17.0];
        let b3 = [bx + 294.0, row_y, 102.0, 17.0];
        for (r, lbl, col, kind) in [
            (
                b1,
                if st.active_player_model.is_none() { "[ĐANG DÙNG] Vanilla" } else { "Dùng Steve Gốc" },
                0xFFE8B44C,
                RsmBtnKind::SelectVanilla,
            ),
            (
                b2,
                if st.npc_models_enabled { "Model Lyra/Garrick: BẬT" } else { "Model Lyra/Garrick: TẮT" },
                if st.npc_models_enabled { 0xFF4EC286 } else { 0xFFD64545 },
                RsmBtnKind::ToggleNpcModels,
            ),
            (b3, "↻ Nạp Lại Folder", 0xFF74C6F4, RsmBtnKind::ReloadCustom),
        ] {
            let hov = hit(r);
            draw.fill([r[0] - 0.5, r[1] - 0.5, r[2] + 1.0, r[3] + 1.0], if hov { 0xFFD8AE5E } else { 0xFF8C6932 });
            draw.fill(r, if hov { 0xBB564228 } else { 0x66342A1E });
            draw.text_scaled(lbl, [r[0] + 5.0, r[1] + 5.0], col, true, 0.68);
            btns.push(RsmButton { rect: r, kind });
        }

        draw.text_scaled(
            "Bấm [F5] để ngắm model 3D • Thả file Bedrock .geo.json vào custom_models/ • [Y]/[ESC] đóng",
            [bx + 12.0, by + bh - 14.0],
            0xFFB8A992,
            false,
            0.64,
        );
        st.buttons = btns;
    }
}

#[mod_api::horizon_mod]
impl Hooks for RustSteveModelMod {
    fn register(&self, reg: &mut dyn Registrar, _ctx: &RegistrationContext) {
        reg.register_key_mapping(
            KeyRegistration::new("open_rsm", "key.keyboard.y")
                .category("key.categories.vaeloria")
                .label("Rust Steve Model: Chọn Model 3D [Y]")
                .context(KeyConflictContext::InGame),
        );
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new("rsm [sub:string] [arg:string]"));
        event.commands.push(Command::new("rsm [sub:string]"));
        event.commands.push(Command::new("rsm"));
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let root = event.command.literals.first().map(String::as_str).unwrap_or("");
        if root != "rsm" {
            return Flow::Continue;
        }
        let Some(player_ref) = event.command.player() else {
            return Flow::Continue;
        };
        let mut args = Vec::new();
        for a in &event.command.arguments {
            if let CommandArgumentValue::String(s) = &a.value {
                args.push(s.clone());
            }
        }
        let sub = args.first().map(String::as_str).unwrap_or("ui");
        let mut st = self.state.lock().unwrap();
        match sub {
            "ui" | "menu" => {
                st.ui_open = !st.ui_open;
            }
            "set" => {
                let target = args.get(1).map(String::as_str).unwrap_or("vaeloria_aria");
                if target == "vanilla" || target == "off" {
                    st.active_player_model = None;
                    let _ = player_ref.tell(host, Text::literal("§e[Rust Steve Model] Đã chuyển về Steve gốc."));
                } else {
                    st.active_player_model = Some(target.to_string());
                    let _ = player_ref.tell(host, Text::literal(format!("§a[Rust Steve Model] Đã chọn model 3D: §b{}§r (Bấm F5 để xem!)", target)));
                }
            }
            "npc" => {
                let val = args.get(1).map(String::as_str).unwrap_or("toggle");
                st.npc_models_enabled = match val {
                    "on" => true,
                    "off" => false,
                    _ => !st.npc_models_enabled,
                };
                let _ = player_ref.tell(host, Text::literal(format!("§e[Rust Steve Model] Model 3D Đồng hành Lyra & Garrick: {}", if st.npc_models_enabled { "BẬT" } else { "TẮT" })));
            }
            "reload" => {
                st.initialized = false;
                let _ = player_ref.tell(host, Text::literal("§b[Rust Steve Model] Đã đánh dấu nạp lại custom_models/!"));
            }
            "close" => {
                st.ui_open = false;
            }
            _ => {
                let list: Vec<String> = st.models.iter().map(|m| m.id.clone()).collect();
                let _ = player_ref.tell(
                    host,
                    Text::literal(format!(
                        "§6=== RUST STEVE MODEL (Horizon 26.4.1 Bedrock Engine) ===§r\n\
                         Models sẵn có: §b{}§r\n\
                         Phím §e[Y]§r mở bảng chọn chuột | §e/rsm set <tên|vanilla>§r | §e/rsm npc <on|off>§r | §e/rsm reload§r",
                        list.join(", ")
                    )),
                );
            }
        }
        event.cancelled = true;
        Flow::Cancel
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        if let Ok(mut st) = self.state.try_lock() {
            if !st.initialized {
                self.load_all_models(host, &mut st);
            }
            if let Some((_, ref mut ttl)) = st.status_toast {
                if *ttl > 0 { *ttl -= 1; } else { st.status_toast = None; }
            }

            // Mod screen lifecycle sync for `[Y]` Model Picker!
            let is_open = host.mod_screen() == Some(RSM_SCREEN_ID);
            if st.ui_open && !is_open {
                if st.mod_screen_was_open {
                    st.ui_open = false;
                    st.mod_screen_was_open = false;
                } else if host.current_screen().is_none() && host.mod_screen_open(RSM_SCREEN_ID) {
                    st.mod_screen_was_open = true;
                }
            } else if !st.ui_open && is_open {
                host.mod_screen_close(RSM_SCREEN_ID);
                st.mod_screen_was_open = false;
            } else if !st.ui_open {
                st.mod_screen_was_open = false;
            }

            if host.current_screen().is_none() {
                let y_down = host.is_key_down("key.keyboard.y");
                if y_down && !st.prev_y_down {
                    st.ui_open = !st.ui_open;
                }
                st.prev_y_down = y_down;
            }
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if host.mod_screen() != Some(RSM_SCREEN_ID) {
            return;
        }
        if let Ok(mut st) = self.state.try_lock() {
            self.draw_picker_ui(event.draw, &mut st, event.screen.mouse);
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(RSM_SCREEN_ID) || event.button != 0 {
            return Flow::Continue;
        }
        let [mx, my] = event.screen.mouse;
        if let Ok(mut st) = self.state.try_lock() {
            let act = st
                .buttons
                .iter()
                .rev()
                .find(|b| mx >= b.rect[0] && mx <= b.rect[0] + b.rect[2] && my >= b.rect[1] && my <= b.rect[1] + b.rect[3])
                .map(|b| b.kind);
            if let Some(k) = act {
                match k {
                    RsmBtnKind::Close => st.ui_open = false,
                    RsmBtnKind::SelectPlayerModel(idx) => {
                        if let Some(m) = st.models.get(idx) {
                            st.active_player_model = Some(m.id.clone());
                        }
                    }
                    RsmBtnKind::SelectVanilla => st.active_player_model = None,
                    RsmBtnKind::ToggleNpcModels => st.npc_models_enabled = !st.npc_models_enabled,
                    RsmBtnKind::ReloadCustom => st.initialized = false,
                }
                event.cancelled = true;
                return Flow::Cancel;
            }
        }
        Flow::Continue
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(RSM_SCREEN_ID) {
            return Flow::Continue;
        }
        if matches!(event.key, "key.keyboard.escape" | "key.keyboard.y") {
            if let Ok(mut st) = self.state.try_lock() {
                st.ui_open = false;
            }
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    /// Replaces the Player's blocky Steve model with our GPU-cached Bedrock 3D skeletal model!
    fn render_player_pre(&self, _host: &dyn ClientHost, event: &mut RenderPlayerPreEvent<'_>) -> Flow {
        let Ok(st) = self.state.try_lock() else {
            return Flow::Continue;
        };
        let Some(ref active_id) = st.active_player_model else {
            return Flow::Continue;
        };
        let Some(model) = st.models.iter().find(|m| &m.id == active_id) else {
            return Flow::Continue;
        };

        let overrides = build_frame_overrides(event.player, &model.bones, model.anim_clip.as_ref());
        let tint = if event.player.hurt_time > 0 { 0xFF8888 } else { 0xFFFFFF };
        event.draw.push();
        event.draw.scale([1.0, -1.0, -1.0]);
        event.draw.translate([0.0, -1.501, 0.0]);
        let drew = event.draw.kept_model(model.kept, &overrides, &model.sprite, tint);
        event.draw.pop();
        if drew {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    /// Automatically replaces Companion Lyra & Chú Garrick's vanilla villager model with animated 3D Bedrock models!
    fn render_living_pre(&self, _host: &dyn ClientHost, event: &mut RenderLivingPreEvent<'_>) -> Flow {
        let Ok(st) = self.state.try_lock() else {
            return Flow::Continue;
        };
        if !st.npc_models_enabled || event.entity.kind != "minecraft:villager" {
            return Flow::Continue;
        }
        let Some(cname) = event.entity.custom_name else {
            return Flow::Continue;
        };
        let target_model_id = if cname.contains("Lyra") {
            "lyra_starlight"
        } else if cname.contains("Garrick") {
            "garrick_smith"
        } else {
            return Flow::Continue;
        };
        let Some(model) = st.models.iter().find(|m| m.id == target_model_id) else {
            return Flow::Continue;
        };

        let overrides = build_frame_overrides(event.entity, &model.bones, model.anim_clip.as_ref());
        let tint = if event.entity.hurt_time > 0 { 0xFF8888 } else { 0xFFFFFF };
        event.draw.push();
        event.draw.scale([1.0, -1.0, -1.0]);
        event.draw.translate([0.0, -1.501, 0.0]);
        let drew = event.draw.kept_model(model.kept, &overrides, &model.sprite, tint);
        event.draw.pop();
        if drew {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }
}
