//! Minecraft Bedrock 1.12+ `.geo.json` Geometry Compiler -> Horizon 0.2 `ModelPart` Tree!
//! Supports hierarchical bones, pivots, rotations, box UV, per-face UV, inflate, and mirror.

use std::collections::BTreeMap;

use mod_api::{ModelPart, ModelPolygon, ModelVertex, PartPose};

use crate::rsm_json::JsonVal;

#[derive(Debug, Clone)]
pub enum CubeUv {
    BoxUv([f32; 2]),
    PerFace {
        north: Option<([f32; 2], [f32; 2])>,
        south: Option<([f32; 2], [f32; 2])>,
        east: Option<([f32; 2], [f32; 2])>,
        west: Option<([f32; 2], [f32; 2])>,
        up: Option<([f32; 2], [f32; 2])>,
        down: Option<([f32; 2], [f32; 2])>,
    },
}

#[derive(Debug, Clone)]
pub struct BedrockCube {
    pub origin: [f32; 3],
    pub size: [f32; 3],
    pub uv: CubeUv,
    pub inflate: f32,
    pub mirror: bool,
}

#[derive(Debug, Clone)]
pub struct BedrockBone {
    pub name: String,
    pub parent: Option<String>,
    pub pivot: [f32; 3],
    pub rotation: [f32; 3], // degrees
    pub mirror: bool,
    pub cubes: Vec<BedrockCube>,
}

#[derive(Debug, Clone)]
pub struct BedrockGeometry {
    pub identifier: String,
    pub texture_width: f32,
    pub texture_height: f32,
    pub bones: Vec<BedrockBone>,
}

impl BedrockGeometry {
    /// Parse standard Blockbench / Bedrock `1.12.0+` `.geo.json` text!
    pub fn parse_geo_json(src: &str) -> Option<Self> {
        let root = JsonVal::parse(src)?;
        let geom = root.get("minecraft:geometry")?.as_arr()?.first()?;
        let desc = geom.get("description")?;
        let identifier = desc
            .get("identifier")
            .and_then(JsonVal::as_str)
            .unwrap_or("geometry.rsm")
            .to_string();
        let texture_width = desc.get("texture_width").and_then(JsonVal::as_f32).unwrap_or(64.0).max(1.0);
        let texture_height = desc.get("texture_height").and_then(JsonVal::as_f32).unwrap_or(64.0).max(1.0);

        let mut bones = Vec::new();
        if let Some(arr) = geom.get("bones").and_then(JsonVal::as_arr) {
            for b in arr {
                let name = b.get("name").and_then(JsonVal::as_str).unwrap_or("bone").to_string();
                let parent = b.get("parent").and_then(JsonVal::as_str).map(String::from);
                let pivot = b.get("pivot").and_then(JsonVal::as_vec3).unwrap_or([0.0, 0.0, 0.0]);
                let rotation = b.get("rotation").and_then(JsonVal::as_vec3).unwrap_or([0.0, 0.0, 0.0]);
                let bone_mirror = b.get("mirror").and_then(JsonVal::as_bool).unwrap_or(false);

                let mut cubes = Vec::new();
                if let Some(carr) = b.get("cubes").and_then(JsonVal::as_arr) {
                    for c in carr {
                        let origin = c.get("origin").and_then(JsonVal::as_vec3).unwrap_or([0.0, 0.0, 0.0]);
                        let size = c.get("size").and_then(JsonVal::as_vec3).unwrap_or([1.0, 1.0, 1.0]);
                        let inflate = c.get("inflate").and_then(JsonVal::as_f32).unwrap_or(0.0);
                        let mirror = c.get("mirror").and_then(JsonVal::as_bool).unwrap_or(bone_mirror);

                        let uv = if let Some(uv_val) = c.get("uv") {
                            if let Some(v2) = uv_val.as_vec2() {
                                CubeUv::BoxUv(v2)
                            } else {
                                let read_face = |face_key: &str| -> Option<([f32; 2], [f32; 2])> {
                                    let f = uv_val.get(face_key)?;
                                    let u = f.get("uv")?.as_vec2()?;
                                    let sz = f.get("uv_size").and_then(JsonVal::as_vec2).unwrap_or([1.0, 1.0]);
                                    Some((u, sz))
                                };
                                CubeUv::PerFace {
                                    north: read_face("north"),
                                    south: read_face("south"),
                                    east: read_face("east"),
                                    west: read_face("west"),
                                    up: read_face("up"),
                                    down: read_face("down"),
                                }
                            }
                        } else {
                            CubeUv::BoxUv([0.0, 0.0])
                        };

                        cubes.push(BedrockCube { origin, size, uv, inflate, mirror });
                    }
                }
                bones.push(BedrockBone { name, parent, pivot, rotation, mirror: bone_mirror, cubes });
            }
        }

        Some(Self { identifier, texture_width, texture_height, bones })
    }

    /// Compile Bedrock bone hierarchy into a Horizon `ModelPart` tree + lookup map of `(bone_name -> (part_index, base_pose))`!
    pub fn compile_to_model_part(&self) -> (ModelPart, BTreeMap<String, (u32, PartPose)>) {
        let mut children_map: BTreeMap<Option<String>, Vec<usize>> = BTreeMap::new();
        for (idx, b) in self.bones.iter().enumerate() {
            children_map.entry(b.parent.clone()).or_default().push(idx);
        }

        let mut root_children = Vec::new();
        let mut base_poses: BTreeMap<String, PartPose> = BTreeMap::new();
        if let Some(roots) = children_map.get(&None) {
            for &idx in roots {
                let b = &self.bones[idx];
                let mp = self.build_bone_part(idx, None, &children_map, &mut base_poses);
                root_children.push((b.name.clone(), mp));
            }
        }

        let root_pose = PartPose::ZERO;
        let root = ModelPart::new(Vec::new(), root_children, root_pose);

        let mut bone_indices = BTreeMap::new();
        for (name, pose) in base_poses {
            if let Some(idx) = root.part_index(&name) {
                bone_indices.insert(name, (idx, pose));
            }
        }
        (root, bone_indices)
    }

    fn build_bone_part(
        &self,
        bone_idx: usize,
        parent_pivot: Option<[f32; 3]>,
        children_map: &BTreeMap<Option<String>, Vec<usize>>,
        base_poses: &mut BTreeMap<String, PartPose>,
    ) -> ModelPart {
        let bone = &self.bones[bone_idx];
        // Convert Bedrock Y-up (feet=0) -> Minecraft ModelPart Y-down (feet=24.0)
        let (px, py, pz) = match parent_pivot {
            None => (bone.pivot[0], 24.0 - bone.pivot[1], bone.pivot[2]),
            Some(pp) => (
                bone.pivot[0] - pp[0],
                -(bone.pivot[1] - pp[1]),
                bone.pivot[2] - pp[2],
            ),
        };
        let pose = PartPose::offset_and_rotation(
            px,
            py,
            pz,
            bone.rotation[0].to_radians(),
            bone.rotation[1].to_radians(),
            bone.rotation[2].to_radians(),
        );
        base_poses.insert(bone.name.clone(), pose);

        let mut polys = Vec::new();
        for cube in &bone.cubes {
            self.emit_cube_polygons(cube, bone.pivot, &mut polys);
        }

        let mut kids = Vec::new();
        if let Some(child_idxs) = children_map.get(&Some(bone.name.clone())) {
            for &ci in child_idxs {
                let cb = &self.bones[ci];
                kids.push((
                    cb.name.clone(),
                    self.build_bone_part(ci, Some(bone.pivot), children_map, base_poses),
                ));
            }
        }

        ModelPart::new(polys, kids, pose)
    }

    fn emit_cube_polygons(&self, cube: &BedrockCube, pivot: [f32; 3], out: &mut Vec<ModelPolygon>) {
        let [ox, oy, oz] = cube.origin;
        let [sx, sy, sz] = cube.size;
        let inf = cube.inflate;
        let tw = self.texture_width;
        let th = self.texture_height;

        // Local texel coordinates in ModelPart space (+Y down, -Z front, +X left)
        let x0 = ox - pivot[0] - inf;
        let x1 = ox + sx - pivot[0] + inf;
        let y0 = -(oy + sy - pivot[1]) - inf; // top (smaller Y in ModelPart)
        let y1 = -(oy - pivot[1]) + inf;      // bottom (larger Y in ModelPart)
        let z0 = oz - pivot[2] - inf;         // north (-Z front)
        let z1 = oz + sz - pivot[2] + inf;    // south (+Z back)

        let make_quad = |p: [[f32; 3]; 4], u0: f32, v0: f32, u1: f32, v1: f32, normal: [f32; 3]| -> ModelPolygon {
            let (ua, ub) = if cube.mirror { (u1 / tw, u0 / tw) } else { (u0 / tw, u1 / tw) };
            let (va, vb) = (v0 / th, v1 / th);
            ModelPolygon::new(
                [
                    ModelVertex::new(p[0], ub, va),
                    ModelVertex::new(p[1], ua, va),
                    ModelVertex::new(p[2], ua, vb),
                    ModelVertex::new(p[3], ub, vb),
                ],
                normal,
            )
        };

        // 8 corners
        let v_000 = [x0, y0, z0];
        let v_100 = [x1, y0, z0];
        let v_110 = [x1, y1, z0];
        let v_010 = [x0, y1, z0];
        let v_001 = [x0, y0, z1];
        let v_101 = [x1, y0, z1];
        let v_111 = [x1, y1, z1];
        let v_011 = [x0, y1, z1];

        match &cube.uv {
            CubeUv::BoxUv([u, v]) => {
                let (u, v) = (*u, *v);
                let dx = sx.floor();
                let dy = sy.floor();
                let dz = sz.floor();
                // Standard Minecraft/Bedrock Box UV unfolding:
                // Up (-Y): [u + dz, v] .. [u + dz + dx, v + dz]
                out.push(make_quad([v_100, v_000, v_001, v_101], u + dz, v, u + dz + dx, v + dz, [0.0, -1.0, 0.0]));
                // Down (+Y): [u + dz + dx, v] .. [u + dz + dx + dx, v + dz]
                out.push(make_quad([v_111, v_011, v_010, v_110], u + dz + dx, v + dz, u + dz + dx + dx, v, [0.0, 1.0, 0.0]));
                // North (-Z front): [u + dz, v + dz] .. [u + dz + dx, v + dz + dy]
                out.push(make_quad([v_100, v_000, v_010, v_110], u + dz, v + dz, u + dz + dx, v + dz + dy, [0.0, 0.0, -1.0]));
                // South (+Z back): [u + dz + dx + dz, v + dz] .. [u + dz + dx + dz + dx, v + dz + dy]
                out.push(make_quad([v_001, v_101, v_111, v_011], u + dz + dx + dz, v + dz, u + dz + dx + dz + dx, v + dz + dy, [0.0, 0.0, 1.0]));
                // West (-X right): [u, v + dz] .. [u + dz, v + dz + dy]
                out.push(make_quad([v_000, v_001, v_011, v_010], u, v + dz, u + dz, v + dz + dy, [-1.0, 0.0, 0.0]));
                // East (+X left): [u + dz + dx, v + dz] .. [u + dz + dx + dz, v + dz + dy]
                out.push(make_quad([v_101, v_100, v_110, v_111], u + dz + dx, v + dz, u + dz + dx + dz, v + dz + dy, [1.0, 0.0, 0.0]));
            }
            CubeUv::PerFace { north, south, east, west, up, down } => {
                if let Some(([u, v], [us, vs])) = *up {
                    out.push(make_quad([v_100, v_000, v_001, v_101], u, v, u + us, v + vs, [0.0, -1.0, 0.0]));
                }
                if let Some(([u, v], [us, vs])) = *down {
                    out.push(make_quad([v_111, v_011, v_010, v_110], u, v, u + us, v + vs, [0.0, 1.0, 0.0]));
                }
                if let Some(([u, v], [us, vs])) = *north {
                    out.push(make_quad([v_100, v_000, v_010, v_110], u, v, u + us, v + vs, [0.0, 0.0, -1.0]));
                }
                if let Some(([u, v], [us, vs])) = *south {
                    out.push(make_quad([v_001, v_101, v_111, v_011], u, v, u + us, v + vs, [0.0, 0.0, 1.0]));
                }
                if let Some(([u, v], [us, vs])) = *west {
                    out.push(make_quad([v_000, v_001, v_011, v_010], u, v, u + us, v + vs, [-1.0, 0.0, 0.0]));
                }
                if let Some(([u, v], [us, vs])) = *east {
                    out.push(make_quad([v_101, v_100, v_110, v_111], u, v, u + us, v + vs, [1.0, 0.0, 0.0]));
                }
            }
        }
    }
}
