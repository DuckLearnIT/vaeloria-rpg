//! Mod 2: `vl_world` — Macro 5-Region Continent Geography (4000x4000), Hybrid Clamped
//! Sub-Zones, Selective Block Protection, Terraced Solbrook Valley + Deepwell Catacombs
//! Placement Plans, Homestead & 4-Tier Traversal.

use crate::vl_core::WorldPersistentState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RegionId {
    SolbrookBorder,
    Aurelia,
    Kazenori,
    Qasir,
    Skjold,
    AetherRift,
}

impl RegionId {
    pub fn as_str(self) -> &'static str {
        match self {
            RegionId::SolbrookBorder => "solbrook_border",
            RegionId::Aurelia => "aurelia",
            RegionId::Kazenori => "kazenori",
            RegionId::Qasir => "qasir",
            RegionId::Skjold => "skjold",
            RegionId::AetherRift => "aether_rift",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            RegionId::SolbrookBorder => "Biên Giới Trung–Đông (Solbrook)",
            RegionId::Aurelia => "Vương Quốc Aurelia (Miền Trung)",
            RegionId::Kazenori => "Sơn Quốc Kazenori (Miền Đông)",
            RegionId::Qasir => "Liên Bang Sa Hải Qasir (Miền Tây)",
            RegionId::Skjold => "Lãnh Địa Sương Sắt Skjold (Miền Bắc)",
            RegionId::AetherRift => "Vết Nứt Aether (Vùng Lõi)",
        }
    }

    pub fn prison_pos(self) -> [i32; 3] {
        match self {
            RegionId::Aurelia | RegionId::SolbrookBorder => [-310, 66, 1170],
            RegionId::Kazenori => [1070, 72, 130],
            RegionId::Qasir => [-1140, 66, 150],
            RegionId::Skjold => [90, 74, -1110],
            RegionId::AetherRift => [520, 72, 480],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClimateHazard {
    None,
    MildChill,
    BlizzardFrost,
    ExtremeBlizzard,
    SandstormHeat,
    ScorchingSun,
    SpiritFog,
    AetherPressure,
}

#[derive(Debug, Clone)]
pub struct SubZone {
    pub id: &'static str,
    pub region: RegionId,
    pub name_key: &'static str,
    pub center: [i32; 2],
    pub radius: i32,
    pub y_max: Option<i32>,
    pub min_level: u32,
    pub max_level: u32,
    pub protected_town: bool,
    pub protected_dungeon: bool,
    pub hazard: ClimateHazard,
}

pub fn all_subzones() -> Vec<SubZone> {
    vec![
        SubZone {
            id: "deepwell_catacombs",
            region: RegionId::SolbrookBorder,
            name_key: "vl.zone.deepwell_catacombs",
            center: [520, 480],
            radius: 110,
            y_max: Some(54),
            min_level: 4,
            max_level: 9,
            protected_town: false,
            protected_dungeon: true,
            hazard: ClimateHazard::None,
        },
        SubZone {
            id: "solbrook_valley",
            region: RegionId::SolbrookBorder,
            name_key: "vl.zone.solbrook_valley",
            center: [520, 480],
            radius: 220,
            y_max: None,
            min_level: 1,
            max_level: 5,
            protected_town: true,
            protected_dungeon: false,
            hazard: ClimateHazard::None,
        },
        SubZone {
            id: "moss_stele_hill",
            region: RegionId::SolbrookBorder,
            name_key: "vl.zone.moss_stele_hill",
            center: [620, 390],
            radius: 130,
            y_max: None,
            min_level: 3,
            max_level: 7,
            protected_town: false,
            protected_dungeon: false,
            hazard: ClimateHazard::None,
        },
        SubZone {
            id: "aurelia_white_citadel",
            region: RegionId::Aurelia,
            name_key: "vl.zone.aurelia_white_citadel",
            center: [-320, 1180],
            radius: 240,
            y_max: None,
            min_level: 8,
            max_level: 14,
            protected_town: true,
            protected_dungeon: false,
            hazard: ClimateHazard::None,
        },
        SubZone {
            id: "ashen_library_ruins",
            region: RegionId::Aurelia,
            name_key: "vl.zone.ashen_library_ruins",
            center: [-560, 820],
            radius: 190,
            y_max: None,
            min_level: 12,
            max_level: 18,
            protected_town: false,
            protected_dungeon: true,
            hazard: ClimateHazard::None,
        },
        SubZone {
            id: "aurelia_highroad",
            region: RegionId::Aurelia,
            name_key: "vl.zone.aurelia_highroad",
            center: [-180, 920],
            radius: 480,
            y_max: None,
            min_level: 6,
            max_level: 12,
            protected_town: false,
            protected_dungeon: false,
            hazard: ClimateHazard::None,
        },
        SubZone {
            id: "kazenori_mist_town",
            region: RegionId::Kazenori,
            name_key: "vl.zone.kazenori_mist_town",
            center: [1080, 120],
            radius: 260,
            y_max: None,
            min_level: 9,
            max_level: 15,
            protected_town: true,
            protected_dungeon: false,
            hazard: ClimateHazard::None,
        },
        SubZone {
            id: "firefly_crane_tomb",
            region: RegionId::Kazenori,
            name_key: "vl.zone.firefly_crane_tomb",
            center: [1460, -140],
            radius: 240,
            y_max: None,
            min_level: 14,
            max_level: 21,
            protected_town: false,
            protected_dungeon: true,
            hazard: ClimateHazard::SpiritFog,
        },
        SubZone {
            id: "cloud_bamboo_pavilion",
            region: RegionId::Kazenori,
            name_key: "vl.zone.cloud_bamboo_pavilion",
            center: [1320, 420],
            radius: 210,
            y_max: None,
            min_level: 24,
            max_level: 30,
            protected_town: false,
            protected_dungeon: false,
            hazard: ClimateHazard::SpiritFog,
        },
        SubZone {
            id: "qasir_amber_port",
            region: RegionId::Qasir,
            name_key: "vl.zone.qasir_amber_port",
            center: [-1150, 140],
            radius: 280,
            y_max: None,
            min_level: 14,
            max_level: 20,
            protected_town: true,
            protected_dungeon: false,
            hazard: ClimateHazard::None,
        },
        SubZone {
            id: "qasir_sunken_library",
            region: RegionId::Qasir,
            name_key: "vl.zone.qasir_sunken_library",
            center: [-1480, -280],
            radius: 260,
            y_max: None,
            min_level: 19,
            max_level: 27,
            protected_town: false,
            protected_dungeon: true,
            hazard: ClimateHazard::SandstormHeat,
        },
        SubZone {
            id: "qasir_deep_sand_tomb",
            region: RegionId::Qasir,
            name_key: "vl.zone.qasir_deep_sand_tomb",
            center: [-1680, 260],
            radius: 210,
            y_max: None,
            min_level: 30,
            max_level: 36,
            protected_town: false,
            protected_dungeon: true,
            hazard: ClimateHazard::ScorchingSun,
        },
        SubZone {
            id: "skjold_hearth_fortress",
            region: RegionId::Skjold,
            name_key: "vl.zone.skjold_hearth_fortress",
            center: [80, -1120],
            radius: 260,
            y_max: None,
            min_level: 20,
            max_level: 26,
            protected_town: true,
            protected_dungeon: false,
            hazard: ClimateHazard::MildChill,
        },
        SubZone {
            id: "skjold_ancient_forge",
            region: RegionId::Skjold,
            name_key: "vl.zone.skjold_ancient_forge",
            center: [-260, -1480],
            radius: 260,
            y_max: None,
            min_level: 26,
            max_level: 34,
            protected_town: false,
            protected_dungeon: true,
            hazard: ClimateHazard::BlizzardFrost,
        },
        SubZone {
            id: "skjold_eternal_storm_peak",
            region: RegionId::Skjold,
            name_key: "vl.zone.skjold_eternal_storm_peak",
            center: [420, -1580],
            radius: 220,
            y_max: None,
            min_level: 35,
            max_level: 42,
            protected_town: false,
            protected_dungeon: false,
            hazard: ClimateHazard::ExtremeBlizzard,
        },
        SubZone {
            id: "skyweaver_spire",
            region: RegionId::AetherRift,
            name_key: "vl.zone.skyweaver_spire",
            center: [0, 0],
            radius: 140,
            y_max: None,
            min_level: 38,
            max_level: 45,
            protected_town: false,
            protected_dungeon: true,
            hazard: ClimateHazard::AetherPressure,
        },
        SubZone {
            id: "aether_rift_rim",
            region: RegionId::AetherRift,
            name_key: "vl.zone.aether_rift_rim",
            center: [0, 0],
            radius: 380,
            y_max: None,
            min_level: 32,
            max_level: 38,
            protected_town: false,
            protected_dungeon: false,
            hazard: ClimateHazard::AetherPressure,
        },
    ]
}

/// Deterministic domain-warped continent classifier (organic natural mountain/river borders).
pub fn region_at(x: i32, z: i32) -> RegionId {
    let fx = x as f64;
    let fz = z as f64;
    let dist = (fx * fx + fz * fz).sqrt();
    if dist < 380.0 {
        return RegionId::AetherRift;
    }
    let dx_s = fx - 520.0;
    let dz_s = fz - 480.0;
    if (dx_s * dx_s + dz_s * dz_s).sqrt() < 260.0 {
        return RegionId::SolbrookBorder;
    }

    // Organic domain warp so borders curve like real geography
    let warp_x = fx + (fz * 0.0045).sin() * 140.0;
    let warp_z = fz + (fx * 0.0045).cos() * 140.0;
    let angle = warp_z.atan2(warp_x); // -PI..PI

    if angle >= -std::f64::consts::FRAC_PI_4 * 3.0 && angle < -std::f64::consts::FRAC_PI_4 {
        RegionId::Skjold // North (-Z)
    } else if angle >= -std::f64::consts::FRAC_PI_4 && angle < std::f64::consts::FRAC_PI_4 {
        RegionId::Kazenori // East (+X)
    } else if angle >= std::f64::consts::FRAC_PI_4 && angle < std::f64::consts::FRAC_PI_4 * 3.0 {
        RegionId::Aurelia // Center/South (+Z)
    } else {
        RegionId::Qasir // West (-X)
    }
}

pub fn subzone_at(pos: [i32; 3]) -> Option<SubZone> {
    for z in all_subzones() {
        if let Some(ymax) = z.y_max {
            if pos[1] > ymax {
                continue;
            }
        }
        let dx = (pos[0] - z.center[0]) as i64;
        let dz = (pos[2] - z.center[1]) as i64;
        if dx * dx + dz * dz <= (z.radius as i64) * (z.radius as i64) {
            return Some(z);
        }
    }
    None
}

/// Hybrid Clamped Scaling: mob level tracks player inside sub-zone's [min_level, max_level].
pub fn clamped_mob_level(pos: [i32; 3], player_level: u32) -> u32 {
    if let Some(sz) = subzone_at(pos) {
        player_level.clamp(sz.min_level, sz.max_level)
    } else {
        let (lo, hi) = match region_at(pos[0], pos[2]) {
            RegionId::SolbrookBorder => (1, 6),
            RegionId::Aurelia => (6, 15),
            RegionId::Kazenori => (10, 22),
            RegionId::Qasir => (15, 29),
            RegionId::Skjold => (21, 36),
            RegionId::AetherRift => (32, 45),
        };
        player_level.clamp(lo, hi)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockRule {
    AllowFreeBuild,
    AllowSecretBreak,
    ProtectArchitecture,
}

/// Selective Block Protection: protects Solbrook/towns & story dungeons while allowing
/// cracked secret walls (`cracked_stone_bricks`) and 100% free building in wilderness & Homestead!
pub fn check_block_break(
    pos: [i32; 3],
    block_id: &str,
    world: &WorldPersistentState,
) -> BlockRule {
    // Player Homestead plot near Solbrook outskirts: 100% free build once owned
    let hx = pos[0] - 430;
    let hz = pos[2] - 560;
    if world.homestead_owned && hx.abs() <= 40 && hz.abs() <= 40 {
        return BlockRule::AllowFreeBuild;
    }

    if let Some(sz) = subzone_at(pos) {
        if sz.protected_dungeon && block_id.contains("cracked_stone_bricks") {
            return BlockRule::AllowSecretBreak;
        }
        if sz.protected_town || sz.protected_dungeon {
            // Allow harvesting crops, campfires, torches, and interactive props
            if block_id.contains("torch")
                || block_id.contains("campfire")
                || block_id.contains("wheat")
                || block_id.contains("carrots")
                || block_id.contains("potatoes")
            {
                return BlockRule::AllowFreeBuild;
            }
            return BlockRule::ProtectArchitecture;
        }
    }
    BlockRule::AllowFreeBuild
}

/// Procedural blueprint for Solbrook's iconic 60-second Terraced Valley opening + Training Yard
/// + Flowing Brook & Arch Bridge + Watermill + Lantern Inn + Deepwell Entrance + Moss Stele Hill!
pub fn solbrook_ch1_blueprint(origin: [i32; 3]) -> Vec<([i32; 3], &'static str)> {
    let mut blocks = Vec::with_capacity(4096);
    let [ox, oy, oz] = origin;

    // 0. Wide sunlit valley meadow clearing + SOLID STONE RETAINING FOUNDATION (never floats on Terralith cliffs!)
    for dx in -20i32..=20 {
        for dz in -10i32..=40 {
            let base_y = if dz <= 16 { oy } else { oy - 4 };
            // Clear overhanging trees & canopy into the sky with gentle rounded edges
            let dist_edge = dx.abs().max((dz - 15).abs() - 10);
            let clear_h = if dist_edge <= 16 { 22 } else { 14 };
            for dy in 0..=clear_h {
                blocks.push(([ox + dx, base_y + dy, oz + dz], "minecraft:air"));
            }
            if dz <= 16 && dx.abs() <= 15 {
                // Solid stone retaining foundation down 8 blocks for steep Terralith hillsides
                for fy in 2..=8 {
                    let mat = if dx.abs() == 15 || dz == -10 { "minecraft:stone_bricks" } else { "minecraft:cobblestone" };
                    blocks.push(([ox + dx, oy - fy, oz + dz], mat));
                }
                blocks.push(([ox + dx, oy - 1, oz + dz], "minecraft:grass_block"));
            } else if dz > 16 && dz <= 38 && dx.abs() <= 16 {
                for fy in 2..=8 {
                    let mat = if dx.abs() == 16 || dz == 38 { "minecraft:stone_bricks" } else { "minecraft:cobblestone" };
                    blocks.push(([ox + dx, base_y - fy, oz + dz], mat));
                }
                blocks.push(([ox + dx, base_y - 1, oz + dz], "minecraft:grass_block"));
            }
        }
    }
    // Warm sunlit flowers lining Garrick's upper meadow terrace
    for dx in [-10, -8, 8, 10] {
        blocks.push(([ox + dx, oy, oz + 8], "minecraft:poppy"));
        blocks.push(([ox + dx, oy, oz + 11], "minecraft:dandelion"));
        blocks.push(([ox + dx, oy, oz + 13], "minecraft:cornflower"));
    }
    // Stone lantern posts guiding the eye from Garrick's porch straight down the stairs!
    for lx in [-4, 4] {
        blocks.push(([ox + lx, oy, oz + 14], "minecraft:stone_brick_wall"));
        blocks.push(([ox + lx, oy + 1, oz + 14], "minecraft:oak_fence"));
        blocks.push(([ox + lx, oy + 2, oz + 14], "minecraft:lantern"));
    }

    // 1. Garrick's Blacksmith Cottage & Timber Roof (overlooking the valley!)
    for dx in -5..=5 {
        for dz in -4..=4 {
            blocks.push(([ox + dx, oy - 1, oz + dz], "minecraft:cobblestone"));
            if dx.abs() == 5 || dz.abs() == 4 {
                if !(dz == 4 && dx.abs() <= 1) {
                    for dy in 0..=3 {
                        let mat = if dx.abs() == 5 && dz.abs() == 4 {
                            "minecraft:stripped_spruce_log"
                        } else if dy == 0 {
                            "minecraft:stone_bricks"
                        } else if dy == 2 && (dx == 0 || dz == 0) {
                            "minecraft:glass_pane"
                        } else {
                            "minecraft:oak_planks"
                        };
                        blocks.push(([ox + dx, oy + dy, oz + dz], mat));
                    }
                }
            }
            blocks.push(([ox + dx, oy + 4, oz + dz], "minecraft:spruce_planks"));
            if dz.abs() <= 3 {
                blocks.push(([ox + dx, oy + 5, oz + dz], "minecraft:dark_oak_planks"));
            }
            if dz.abs() <= 1 {
                blocks.push(([ox + dx, oy + 6, oz + dz], "minecraft:dark_oak_slab"));
            }
        }
    }
    for dy in 0..=7 {
        blocks.push(([ox + 4, oy + dy, oz - 3], "minecraft:bricks"));
    }
    blocks.push(([ox + 4, oy + 8, oz - 3], "minecraft:campfire"));
    blocks.push(([ox + 3, oy, oz - 2], "minecraft:blast_furnace"));
    blocks.push(([ox + 2, oy, oz - 2], "minecraft:anvil"));
    blocks.push(([ox + 4, oy, oz - 2], "minecraft:smithing_table"));
    blocks.push(([ox, oy + 3, oz], "minecraft:lantern"));
    for dx in -5..=5 {
        blocks.push(([ox + dx, oy - 1, oz + 5], "minecraft:oak_planks"));
        blocks.push(([ox + dx, oy - 1, oz + 6], "minecraft:oak_planks"));
        if dx.abs() >= 2 {
            blocks.push(([ox + dx, oy, oz + 6], "minecraft:oak_fence"));
        }
    }
    blocks.push(([ox - 2, oy + 1, oz + 6], "minecraft:lantern"));
    blocks.push(([ox + 2, oy + 1, oz + 6], "minecraft:lantern"));

    // 2. Sân Tập Hình Nộm & Bia Tập Vẽ Ấn (right outside workshop)
    for dx in -4..=4 {
        for dz in 7..=14 {
            blocks.push(([ox + dx, oy - 1, oz + dz], "minecraft:coarse_dirt"));
        }
    }
    blocks.push(([ox - 2, oy, oz + 10], "minecraft:oak_fence"));
    blocks.push(([ox - 2, oy + 1, oz + 10], "minecraft:hay_block"));
    blocks.push(([ox - 2, oy + 2, oz + 10], "minecraft:carved_pumpkin"));
    blocks.push(([ox + 2, oy, oz + 10], "minecraft:chiseled_stone_bricks"));
    blocks.push(([ox + 2, oy + 1, oz + 10], "minecraft:amethyst_block"));
    blocks.push(([ox + 2, oy + 2, oz + 10], "minecraft:sea_lantern"));

    // 2b. Flowing Solbrook Stream + Stone Arch Bridge + Wooden Waterwheel
    let sq_y = oy - 4;
    for dz in 12..=38 {
        for dx in 11..=14 {
            blocks.push(([ox + dx, sq_y - 2, oz + dz], "minecraft:gravel"));
            blocks.push(([ox + dx, sq_y - 1, oz + dz], "minecraft:water"));
            for dy in 0..=6 {
                blocks.push(([ox + dx, sq_y + dy, oz + dz], "minecraft:air"));
            }
        }
    }
    for dx in 10..=15 {
        for dz in 25..=28 {
            blocks.push(([ox + dx, sq_y, oz + dz], "minecraft:stone_brick_slab"));
        }
        blocks.push(([ox + dx, sq_y + 1, oz + 25], "minecraft:stone_brick_wall"));
        blocks.push(([ox + dx, sq_y + 1, oz + 28], "minecraft:stone_brick_wall"));
    }
    blocks.push(([ox + 12, sq_y + 2, oz + 25], "minecraft:lantern"));
    blocks.push(([ox + 12, sq_y + 2, oz + 28], "minecraft:lantern"));
    for (dy, dz) in [(0, 19), (1, 18), (2, 18), (3, 19), (3, 20), (2, 21), (1, 21), (0, 20)] {
        blocks.push(([ox + 11, sq_y + dy, oz + dz], "minecraft:spruce_planks"));
    }
    blocks.push(([ox + 10, sq_y + 1, oz + 19], "minecraft:stripped_spruce_log"));
    blocks.push(([ox + 10, sq_y + 2, oz + 20], "minecraft:stripped_spruce_log"));

    // 3. Stone Stairs leading down to Lantern Pavilion Square & Quán Trọ Đèn Lồng
    for step in 0..4 {
        for dx in -2..=2 {
            blocks.push(([ox + dx, oy - 1 - step, oz + 15 + step], "minecraft:stone_brick_stairs[facing=north]"));
            for dy in 0..=6 {
                blocks.push(([ox + dx, oy - step + dy, oz + 15 + step], "minecraft:air"));
            }
        }
    }
    for dx in -12..=10 {
        for dz in 19..=36 {
            let mat = if (dx + dz) % 2 == 0 {
                "minecraft:stone_bricks"
            } else {
                "minecraft:polished_andesite"
            };
            blocks.push(([ox + dx, sq_y - 1, oz + dz], mat));
            for dy in 0..=8 {
                blocks.push(([ox + dx, sq_y + dy, oz + dz], "minecraft:air"));
            }
        }
    }
    for dx in -12..=-6 {
        for dz in 21..=29 {
            blocks.push(([ox + dx, sq_y - 1, oz + dz], "minecraft:spruce_planks"));
            if dx == -12 || dx == -6 || dz == 21 || dz == 29 {
                if !(dx == -6 && dz >= 24 && dz <= 26) {
                    for dy in 0..=3 {
                        let mat = if (dx == -12 || dx == -6) && (dz == 21 || dz == 29) {
                            "minecraft:dark_oak_log"
                        } else if dy == 2 && dz == 25 {
                            "minecraft:glass_pane"
                        } else {
                            "minecraft:white_terracotta"
                        };
                        blocks.push(([ox + dx, sq_y + dy, oz + dz], mat));
                    }
                }
            }
            blocks.push(([ox + dx, sq_y + 4, oz + dz], "minecraft:dark_oak_planks"));
        }
    }
    blocks.push(([ox - 5, sq_y + 2, oz + 23], "minecraft:lantern"));
    blocks.push(([ox - 5, sq_y + 2, oz + 27], "minecraft:lantern"));

    // Đỉnh Hương Ấn (Aether Incense Brazier keeping Tĩnh Miên villagers safe)
    blocks.push(([ox, sq_y, oz + 27], "minecraft:chiseled_polished_blackstone"));
    blocks.push(([ox, sq_y + 1, oz + 27], "minecraft:soul_campfire"));
    for corner in [(-4, 22), (4, 22), (-4, 32), (4, 32)] {
        for dy in 0..=3 {
            blocks.push(([ox + corner.0, sq_y + dy, oz + corner.1], "minecraft:spruce_fence"));
        }
        blocks.push(([ox + corner.0, sq_y + 4, oz + corner.1], "minecraft:lantern"));
    }
    for dx in -3..=3 {
        blocks.push(([ox + dx, sq_y - 1, oz + 35], "minecraft:grass_block"));
        blocks.push(([ox + dx, sq_y, oz + 35], if dx % 2 == 0 { "minecraft:poppy" } else { "minecraft:dandelion" }));
    }

    // Iconic Solbrook Blossom Lantern Tree overlooking the square!
    for dy in 0..=4 {
        blocks.push(([ox - 8, sq_y + dy, oz + 33], "minecraft:cherry_log"));
    }
    for dx in -2i32..=2 {
        for dz in -2i32..=2 {
            for dy in 4..=6 {
                if dx.abs() + dz.abs() <= 3 && !(dy == 6 && dx.abs() + dz.abs() > 1) {
                    blocks.push(([ox - 8 + dx, sq_y + dy, oz + 33 + dz], "minecraft:cherry_leaves"));
                }
            }
        }
    }
    blocks.push(([ox - 6, sq_y + 3, oz + 33], "minecraft:lantern[hanging=true]"));
    blocks.push(([ox - 8, sq_y + 3, oz + 31], "minecraft:lantern[hanging=true]"));

    // Interactive Solbrook Bounty Board (Right-click Lectern to open Bounty Contracts!)
    blocks.push(([ox - 4, sq_y, oz + 25], "minecraft:lectern"));
    blocks.push(([ox - 5, sq_y, oz + 25], "minecraft:oak_fence"));
    blocks.push(([ox - 5, sq_y + 1, oz + 25], "minecraft:oak_fence"));
    blocks.push(([ox - 5, sq_y + 2, oz + 25], "minecraft:lantern"));

    // Solbrook Village Bell Tower (rings gently at Dawn & Dusk!)
    for dy in 0..=3 {
        blocks.push(([ox + 4, sq_y + dy, oz + 21], "minecraft:stone_bricks"));
    }
    blocks.push(([ox + 4, sq_y + 4, oz + 21], "minecraft:oak_fence"));
    blocks.push(([ox + 3, sq_y + 3, oz + 21], "minecraft:bell"));
    blocks.push(([ox + 4, sq_y + 5, oz + 21], "minecraft:lantern"));

    // Lantern-lit footpath heading East-North toward Đồi Bia Rêu (Aptitude Stele)!
    for step in 1..=5 {
        let px = ox + step * 6;
        let pz = oz - step * 4;
        for dy in 0..=10 {
            blocks.push(([px, oy + dy, pz], "minecraft:air"));
        }
        blocks.push(([px, oy - 1, pz], "minecraft:cobblestone"));
        blocks.push(([px, oy, pz], "minecraft:spruce_fence"));
        blocks.push(([px, oy + 1, pz], "minecraft:spruce_fence"));
        blocks.push(([px, oy + 2, pz], "minecraft:lantern"));
    }

    // 4. Giếng Cổ Solbrook (Entrance shaft down to Hầm Mộ Giếng Sâu)
    let well_z = oz + 27;
    let well_x = ox + 8;
    for dx in -2i32..=2 {
        for dz in -2i32..=2 {
            if dx.abs() == 2 || dz.abs() == 2 {
                blocks.push(([well_x + dx, sq_y, well_z + dz], "minecraft:mossy_stone_bricks"));
            } else {
                // Spiral stair access shaft down to Floor 1 (Y = 40) from ANY Terralith highland height!
                for y in 40..=sq_y {
                    blocks.push(([well_x + dx, y, well_z + dz], "minecraft:air"));
                }
            }
        }
    }
    for y in 40..=sq_y {
        blocks.push(([well_x - 1, y, well_z], "minecraft:ladder"));
    }

    // 5. Hầm Mộ Giếng Sâu (3-Chamber Vertical Slice Dungeon at Y=40..50!)
    let dy_floor = 40;
    // Floor 1: Water Channel Puzzle Chamber + Cracked Secret Wall
    for dx in -10..=10 {
        for dz in -8..=8 {
            let bx = well_x + dx;
            let bz = well_z + dz;
            blocks.push(([bx, dy_floor - 1, bz], "minecraft:deepslate_bricks"));
            blocks.push(([bx, dy_floor + 5, bz], "minecraft:deepslate_tiles"));
            if dx.abs() == 10 || dz.abs() == 8 {
                for y in 0..=4 {
                    // Grand archway connecting Floor 1 south into Điện Lõi Giếng Mây (Boss Hall)
                    if dz == 8 && dx.abs() <= 2 && y <= 3 {
                        blocks.push(([bx, dy_floor + y, bz], "minecraft:air"));
                    } else if dx == 10 && dz.abs() <= 1 && y <= 2 {
                        // Secret cracked wall on East side hiding Echo II + Treasure!
                        blocks.push(([bx, dy_floor + y, bz], "minecraft:cracked_stone_bricks"));
                    } else {
                        blocks.push(([bx, dy_floor + y, bz], "minecraft:deepslate_bricks"));
                    }
                }
            } else {
                for y in 0..=4 {
                    blocks.push(([bx, dy_floor + y, bz], "minecraft:air"));
                }
            }
        }
    }
    // Atmospheric Aether & Soul Lantern lighting in Floor 1
    for (lx, lz) in [(-6, -4), (6, -4), (-6, 4), (6, 4)] {
        blocks.push(([well_x + lx, dy_floor, well_z + lz], "minecraft:chiseled_deepslate"));
        blocks.push(([well_x + lx, dy_floor + 1, well_z + lz], "minecraft:soul_lantern"));
    }
    // Hidden Secret Room behind cracked wall (rewarding curiosity!)
    for dx in 11..=15 {
        for dz in -2..=2 {
            blocks.push(([well_x + dx, dy_floor - 1, well_z + dz], "minecraft:polished_deepslate"));
            blocks.push(([well_x + dx, dy_floor + 4, well_z + dz], "minecraft:polished_deepslate"));
            for y in 0..=3 {
                blocks.push(([well_x + dx, dy_floor + y, well_z + dz], "minecraft:air"));
            }
        }
    }
    blocks.push(([well_x + 13, dy_floor, well_z], "minecraft:chest"));
    blocks.push(([well_x + 13, dy_floor + 1, well_z], "minecraft:amethyst_cluster"));
    blocks.push(([well_x + 13, dy_floor + 3, well_z], "minecraft:soul_lantern[hanging=true]"));

    // Water channel & Boss Chamber (Điện Lõi Giếng Mây) south of Floor 1
    for dx in -9..=9 {
        for dz in 9..=28 {
            let bx = well_x + dx;
            let bz = well_z + dz;
            blocks.push(([bx, dy_floor - 1, bz], "minecraft:polished_blackstone_bricks"));
            blocks.push(([bx, dy_floor + 7, bz], "minecraft:deepslate_tiles"));
            if dx.abs() == 9 || dz == 28 {
                for y in 0..=6 {
                    blocks.push(([bx, dy_floor + y, bz], "minecraft:deepslate_bricks"));
                }
            } else {
                for y in 0..=6 {
                    blocks.push(([bx, dy_floor + y, bz], "minecraft:air"));
                }
            }
        }
    }
    // Glowing Aether Pillars & Soul Braziers lining Vaelen's Boss Arena!
    for dz in [12, 17, 22] {
        for sx in [-6, 6] {
            for dy in 0..=5 {
                let mat = if dy == 3 { "minecraft:sea_lantern" } else { "minecraft:polished_deepslate" };
                blocks.push(([well_x + sx, dy_floor + dy, well_z + dz], mat));
            }
            blocks.push(([well_x + sx, dy_floor + 6, well_z + dz], "minecraft:amethyst_block"));
        }
        blocks.push(([well_x - 3, dy_floor - 1, well_z + dz], "minecraft:sea_lantern"));
        blocks.push(([well_x + 3, dy_floor - 1, well_z + dz], "minecraft:sea_lantern"));
    }
    // Glowing Aether Core Altar in Vaelen's Boss Arena
    for dx in -2..=2 {
        blocks.push(([well_x + dx, dy_floor, well_z + 24], "minecraft:chiseled_polished_blackstone"));
    }
    blocks.push(([well_x, dy_floor, well_z + 24], "minecraft:sea_lantern"));
    blocks.push(([well_x, dy_floor + 1, well_z + 24], "minecraft:beacon"));
    blocks.push(([well_x - 2, dy_floor + 1, well_z + 24], "minecraft:soul_lantern"));
    blocks.push(([well_x + 2, dy_floor + 1, well_z + 24], "minecraft:soul_lantern"));

    // 6. Đồi Bia Rêu — Phiến Đá Thử Mạch (Aptitude Stele at +100, -90 offset)
    let sx = ox + 36;
    let sz = oz - 26;
    for dx in -3..=3 {
        for dz in -3..=3 {
            blocks.push(([sx + dx, oy + 2, sz + dz], "minecraft:mossy_cobblestone"));
        }
    }
    blocks.push(([sx, oy + 3, sz], "minecraft:lodestone"));
    blocks.push(([sx, oy + 4, sz], "minecraft:amethyst_block"));
    blocks.push(([sx, oy + 5, sz], "minecraft:sea_lantern"));

    blocks
}

pub fn wayshrine_pos(id: &str) -> Option<[i32; 3]> {
    match id {
        "solbrook_valley" => Some([520, 72, 480]),
        "aurelia_white_citadel" => Some([-320, 74, 1180]),
        "kazenori_mist_town" => Some([1080, 78, 120]),
        "qasir_amber_port" => Some([-1150, 70, 140]),
        "skjold_hearth_fortress" => Some([80, 82, -1120]),
        "aether_rift_rim" => Some([0, 90, 320]),
        _ => None,
    }
}

/// Fixed handcrafted landmark blueprints for the 5 other continental anchors on top of Terralith 3.0 wilderness!
/// Every landmark includes a solid 8-block retaining foundation so it sits stably on any Terralith mountain/valley.
pub fn regional_landmark_blueprint(id: &str, origin: [i32; 3]) -> Vec<([i32; 3], &'static str)> {
    let mut b = Vec::with_capacity(2048);
    let [ox, oy, oz] = origin;

    let (base_mat, trim_mat, accent_mat, light_mat) = match id {
        "aurelia_white_citadel" => ("minecraft:quartz_bricks", "minecraft:calcite", "minecraft:blue_terracotta", "minecraft:sea_lantern"),
        "kazenori_mist_town" => ("minecraft:stone_bricks", "minecraft:crimson_planks", "minecraft:cherry_leaves", "minecraft:lantern"),
        "qasir_amber_port" => ("minecraft:smooth_sandstone", "minecraft:cut_sandstone", "minecraft:terracotta", "minecraft:lantern"),
        "skjold_hearth_fortress" => ("minecraft:polished_blackstone_bricks", "minecraft:spruce_planks", "minecraft:deepslate_bricks", "minecraft:soul_lantern"),
        "aether_rift_rim" => ("minecraft:obsidian", "minecraft:amethyst_block", "minecraft:polished_blackstone", "minecraft:sea_lantern"),
        _ => return b,
    };

    // Clear sky + solid terraced plaza with 8-block retaining foundation
    for dx in -9..=9 {
        for dz in -9..=9 {
            for dy in 0..=18 {
                b.push(([ox + dx, oy + dy, oz + dz], "minecraft:air"));
            }
            for fy in 2..=8 {
                b.push(([ox + dx, oy - fy, oz + dz], base_mat));
            }
            let floor = if (dx + dz) % 2 == 0 { base_mat } else { trim_mat };
            b.push(([ox + dx, oy - 1, oz + dz], floor));
        }
    }

    // Central Aether Wayshrine Plinth + Beacon Core
    for dx in -1..=1 {
        for dz in -1..=1 {
            b.push(([ox + dx, oy, oz + dz], base_mat));
        }
    }
    b.push(([ox, oy + 1, oz], "minecraft:lodestone"));
    b.push(([ox, oy + 2, oz], "minecraft:amethyst_block"));
    b.push(([ox, oy + 3, oz], light_mat));

    // Iconic Cultural Architecture per Region!
    match id {
        "kazenori_mist_town" => {
            // Iconic Crimson Torii Gate at North edge + Cherry Blossom Trees!
            for dy in 0..=7 {
                b.push(([ox - 4, oy + dy, oz - 6], "minecraft:crimson_stem"));
                b.push(([ox + 4, oy + dy, oz - 6], "minecraft:crimson_stem"));
            }
            for dx in -6..=6 {
                b.push(([ox + dx, oy + 7, oz - 6], "minecraft:crimson_planks"));
                b.push(([ox + dx, oy + 5, oz - 6], "minecraft:stripped_crimson_stem"));
            }
            b.push(([ox - 6, oy + 8, oz - 6], "minecraft:crimson_slab"));
            b.push(([ox + 6, oy + 8, oz - 6], "minecraft:crimson_slab"));
            // Twin Cherry Blossom Trees
            for sx in [-6, 6] {
                for dy in 0..=4 { b.push(([ox + sx, oy + dy, oz + 5], "minecraft:cherry_log")); }
                for lx in -2..=2 { for lz in -2..=2 { b.push(([ox + sx + lx, oy + 5, oz + 5 + lz], "minecraft:cherry_leaves")); } }
                b.push(([ox + sx, oy + 3, oz + 3], "minecraft:lantern[hanging=true]"));
            }
        }
        "aurelia_white_citadel" => {
            // Grand White Citadel Triumphal Arch + Blue/Gold Banners
            for dy in 0..=8 {
                b.push(([ox - 5, oy + dy, oz - 6], "minecraft:quartz_pillar"));
                b.push(([ox + 5, oy + dy, oz - 6], "minecraft:quartz_pillar"));
            }
            for dx in -5..=5 {
                b.push(([ox + dx, oy + 8, oz - 6], "minecraft:chiseled_quartz_block"));
                b.push(([ox + dx, oy + 9, oz - 6], "minecraft:gold_block"));
            }
            for sx in [-7, 7] {
                for dy in 0..=3 { b.push(([ox + sx, oy + dy, oz + 4], "minecraft:quartz_pillar")); }
                b.push(([ox + sx, oy + 4, oz + 4], "minecraft:sea_lantern"));
            }
        }
        "qasir_amber_port" => {
            // Sandstone Oasis Pool + Amber Desert Archway
            for dx in -3..=3 {
                for dz in 4..=7 {
                    b.push(([ox + dx, oy - 1, oz + dz], "minecraft:water"));
                    b.push(([ox + dx, oy - 2, oz + dz], "minecraft:sand"));
                }
            }
            for dy in 0..=6 {
                b.push(([ox - 5, oy + dy, oz - 6], "minecraft:chiseled_sandstone"));
                b.push(([ox + 5, oy + dy, oz - 6], "minecraft:chiseled_sandstone"));
            }
            for dx in -5..=5 { b.push(([ox + dx, oy + 7, oz - 6], "minecraft:smooth_sandstone")); }
            b.push(([ox, oy + 6, oz - 6], "minecraft:lantern[hanging=true]"));
        }
        "skjold_hearth_fortress" => {
            // Nordic Hearth Pillars + Roaring Campfires against Northern Frost
            for (px, pz) in [(-6, -6), (6, -6), (-6, 6), (6, 6)] {
                for dy in 0..=4 { b.push(([ox + px, oy + dy, oz + pz], "minecraft:polished_blackstone_bricks")); }
                b.push(([ox + px, oy + 5, oz + pz], "minecraft:campfire"));
            }
            for dx in -4..=4 { b.push(([ox + dx, oy, oz - 7], "minecraft:spruce_log")); }
            b.push(([ox, oy + 1, oz - 7], "minecraft:soul_campfire"));
        }
        "aether_rift_rim" => {
            // Towering 20-Block Crystalline Aether Rift Spire
            for dy in 0..=18 {
                let rad = if dy < 6 { 2 } else if dy < 13 { 1 } else { 0 };
                for dx in -rad..=rad {
                    for dz in -rad..=rad {
                        let m = if (dx + dz + dy) % 3 == 0 { "minecraft:sea_lantern" } else if dy % 2 == 0 { "minecraft:amethyst_block" } else { "minecraft:obsidian" };
                        b.push(([ox + dx, oy + dy, oz + dz - 5], m));
                    }
                }
            }
            b.push(([ox, oy + 19, oz - 5], "minecraft:beacon"));
        }
        _ => {}
    }

    // 4 Warm Corner Lantern Posts
    for (cx, cz) in [(-7, -7), (7, -7), (-7, 7), (7, 7)] {
        b.push(([ox + cx, oy, oz + cz], accent_mat));
        b.push(([ox + cx, oy + 1, oz + cz], "minecraft:oak_fence"));
        b.push(([ox + cx, oy + 2, oz + cz], light_mat));
    }

    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_regions_and_subzone_clamping_work() {
        assert_eq!(region_at(0, 0), RegionId::AetherRift);
        assert_eq!(region_at(520, 480), RegionId::SolbrookBorder);
        assert_eq!(region_at(1400, 0), RegionId::Kazenori);
        assert_eq!(region_at(-1400, 0), RegionId::Qasir);
        assert_eq!(region_at(0, -1400), RegionId::Skjold);
        assert_eq!(region_at(0, 1400), RegionId::Aurelia);

        // Inside Western region, harbor is easier than deep tomb even for a Lv 5 rogue explorer
        assert_eq!(clamped_mob_level([-1150, 70, 140], 5), 14);
        assert_eq!(clamped_mob_level([-1680, 70, 260], 5), 30);
        // Inside Solbrook Valley, a Lv 40 player still sees capped Lv 5 mobs (progression clarity!)
        assert_eq!(clamped_mob_level([520, 72, 480], 40), 5);
    }

    #[test]
    fn selective_protection_allows_secret_walls_and_homestead() {
        let mut w = WorldPersistentState::default();
        assert_eq!(
            check_block_break([520, 72, 480], "minecraft:stone_bricks", &w),
            BlockRule::ProtectArchitecture
        );
        assert_eq!(
            check_block_break([520, 42, 480], "minecraft:cracked_stone_bricks", &w),
            BlockRule::AllowSecretBreak
        );
        assert_eq!(
            check_block_break([900, 70, 900], "minecraft:iron_ore", &w),
            BlockRule::AllowFreeBuild
        );
        // Homestead locked until purchased, then 100% free build
        assert_eq!(
            check_block_break([430, 70, 560], "minecraft:oak_planks", &w),
            BlockRule::ProtectArchitecture
        );
        w.homestead_owned = true;
        assert_eq!(
            check_block_break([430, 70, 560], "minecraft:oak_planks", &w),
            BlockRule::AllowFreeBuild
        );
    }
}
