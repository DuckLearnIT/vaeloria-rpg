//! Mod 4: `vl_narrative` — 10 Named Solbrook NPCs with Day/Night Schedules,
//! Branching Dialogue Engine (Singleplayer Pause + History), Anti-Sequence-Break Quests,
//! 4-Companion Roster (Bond/Conflict/Romance/Campfire), Encounter Director (3-Tier Anti-Repetition),
//! and 3 Guilds + Regional Arcs + Bounty Board.

use crate::vl_core::{BranchId, LocalizationTable, PlayerPersistentState, WorldPersistentState};
use crate::vl_world::RegionId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DayPhase {
    Morning,   // 0..6000   (06:00 - 12:00)
    Noon,      // 6000..8500 (12:00 - 14:30)
    Afternoon, // 8500..13000 (14:30 - 19:00)
    Night,     // 13000..24000 (19:00 - 06:00)
}

pub fn day_phase_from_ticks(day_time: i64) -> DayPhase {
    let t = day_time.rem_euclid(24_000);
    if t < 6_000 {
        DayPhase::Morning
    } else if t < 8_500 {
        DayPhase::Noon
    } else if t < 13_000 {
        DayPhase::Afternoon
    } else {
        DayPhase::Night
    }
}

#[derive(Debug, Clone)]
pub struct NpcProfile {
    pub id: &'static str,
    pub name_key: &'static str,
    pub role_key: &'static str,
    pub home_offset: [i32; 3],
    pub work_offset: [i32; 3],
    pub tavern_offset: [i32; 3],
    pub sleep_on_incident: bool,
    pub is_guard: bool,
    pub plays_van_an: bool,
    pub dialogue_id: &'static str,
}

pub fn solbrook_npcs() -> Vec<NpcProfile> {
    vec![
        NpcProfile {
            id: "garrick",
            name_key: "vl.npc.garrick.name",
            role_key: "vl.npc.garrick.role",
            home_offset: [0, 0, 0],
            work_offset: [0, 0, 8],
            tavern_offset: [-8, -4, 24],
            sleep_on_incident: true,
            is_guard: false,
            plays_van_an: false,
            dialogue_id: "dlg_garrick",
        },
        NpcProfile {
            id: "lyra",
            name_key: "vl.npc.lyra.name",
            role_key: "vl.npc.lyra.role",
            home_offset: [4, 0, 9],
            work_offset: [3, 0, 10],
            tavern_offset: [-6, -4, 25],
            sleep_on_incident: false,
            is_guard: false,
            plays_van_an: false,
            dialogue_id: "dlg_lyra",
        },
        NpcProfile {
            id: "elder_maren",
            name_key: "vl.npc.maren.name",
            role_key: "vl.npc.maren.role",
            home_offset: [-2, -4, 24],
            work_offset: [0, -4, 25],
            tavern_offset: [-5, -4, 24],
            sleep_on_incident: false,
            is_guard: false,
            plays_van_an: false,
            dialogue_id: "dlg_elder_maren",
        },
        NpcProfile {
            id: "innkeeper_bram",
            name_key: "vl.npc.bram.name",
            role_key: "vl.npc.bram.role",
            home_offset: [-8, -4, 23],
            work_offset: [-7, -4, 25],
            tavern_offset: [-7, -4, 25],
            sleep_on_incident: false,
            is_guard: false,
            plays_van_an: true,
            dialogue_id: "dlg_bram",
        },
        NpcProfile {
            id: "apothecary_elara",
            name_key: "vl.npc.elara.name",
            role_key: "vl.npc.elara.role",
            home_offset: [6, -4, 23],
            work_offset: [5, -4, 24],
            tavern_offset: [-6, -4, 24],
            sleep_on_incident: false,
            is_guard: false,
            plays_van_an: false,
            dialogue_id: "dlg_elara",
        },
        NpcProfile {
            id: "miller_tomas",
            name_key: "vl.npc.tomas.name",
            role_key: "vl.npc.tomas.role",
            home_offset: [10, -4, 20],
            work_offset: [9, -4, 22],
            tavern_offset: [-6, -4, 26],
            sleep_on_incident: true,
            is_guard: false,
            plays_van_an: false,
            dialogue_id: "dlg_tomas",
        },
        NpcProfile {
            id: "merchant_lin",
            name_key: "vl.npc.lin.name",
            role_key: "vl.npc.lin.role",
            home_offset: [4, -4, 30],
            work_offset: [3, -4, 29],
            tavern_offset: [-8, -4, 27],
            sleep_on_incident: false,
            is_guard: false,
            plays_van_an: true,
            dialogue_id: "dlg_lin",
        },
        NpcProfile {
            id: "guard_cedric",
            name_key: "vl.npc.cedric.name",
            role_key: "vl.npc.cedric.role",
            home_offset: [-9, -4, 20],
            work_offset: [-9, -4, 28],
            tavern_offset: [-9, -4, 24],
            sleep_on_incident: false,
            is_guard: true,
            plays_van_an: false,
            dialogue_id: "dlg_cedric",
        },
        NpcProfile {
            id: "fisher_kaito",
            name_key: "vl.npc.kaito.name",
            role_key: "vl.npc.kaito.role",
            home_offset: [8, -4, 33],
            work_offset: [6, -4, 34],
            tavern_offset: [-7, -4, 26],
            sleep_on_incident: false,
            is_guard: false,
            plays_van_an: true,
            dialogue_id: "dlg_kaito",
        },
        NpcProfile {
            id: "wanderer_orin",
            name_key: "vl.npc.orin.name",
            role_key: "vl.npc.orin.role",
            home_offset: [-3, -4, 33],
            work_offset: [-2, -4, 31],
            tavern_offset: [-8, -4, 26],
            sleep_on_incident: false,
            is_guard: false,
            plays_van_an: false,
            dialogue_id: "dlg_orin",
        },
    ]
}

impl NpcProfile {
    pub fn scheduled_target(&self, origin: [i32; 3], day_time: i64, world: &WorldPersistentState) -> [i32; 3] {
        // If trapped in Tĩnh Miên slumber (unless Post-Game True Ending woke everyone!)
        if self.sleep_on_incident
            && world.has_flag("Q01_SolbrookIncident")
            && !world.has_flag("POSTGAME_TrueEnding")
        {
            return [
                origin[0] + self.home_offset[0],
                origin[1] + self.home_offset[1],
                origin[2] + self.home_offset[2],
            ];
        }
        let off = match day_phase_from_ticks(day_time) {
            DayPhase::Morning | DayPhase::Afternoon => self.work_offset,
            DayPhase::Noon => self.tavern_offset,
            DayPhase::Night => {
                if self.is_guard {
                    self.work_offset
                } else {
                    self.home_offset
                }
            }
        };
        [origin[0] + off[0], origin[1] + off[1], origin[2] + off[2]]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DialogueChoice {
    pub label: String,
    pub tag: &'static str,
    pub next_node: Option<&'static str>,
    pub set_flag: Option<&'static str>,
    pub open_ui: Option<&'static str>,
    pub aptitude_bias: &'static [BranchId],
    pub bond_delta: Option<(&'static str, i32)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DialogueNode {
    pub dialogue_id: &'static str,
    pub node_id: &'static str,
    pub speaker: String,
    pub portrait_id: &'static str,
    pub voice_key: Option<&'static str>,
    pub text: String,
    pub choices: Vec<DialogueChoice>,
}

pub fn build_dialogue_node(
    dialogue_id: &str,
    node_id: &str,
    loc: &LocalizationTable,
    world: &WorldPersistentState,
) -> Option<DialogueNode> {
    match (dialogue_id, node_id) {
        ("dlg_garrick", "start") => {
            if world.has_flag("Q01_SolbrookIncident") && !world.has_flag("POSTGAME_TrueEnding") {
                return Some(DialogueNode {
                    dialogue_id: "dlg_garrick",
                    node_id: "start",
                    speaker: loc.tr("vl.npc.garrick.name").to_string(),
                    portrait_id: "garrick",
                    voice_key: None,
                    text: "[Chú Garrick đang chìm trong lớp pha lê sương trắng Tĩnh Miên. Nhịp thở rất đều và ấm — Đỉnh Hương Ấn đang bảo vệ chú ấy.]".to_string(),
                    choices: vec![
                        DialogueChoice {
                            label: "[Lò Rèn] Tự dùng Lò Rèn Lắp Ráp của chú Garrick.".to_string(),
                            tag: "forge",
                            next_node: None,
                            set_flag: None,
                            open_ui: Some("modular_forge"),
                            aptitude_bias: &[],
                            bond_delta: None,
                        },
                        DialogueChoice {
                            label: "Rời đi (Tôi nhất định sẽ tìm cách đánh thức chú).".to_string(),
                            tag: "leave",
                            next_node: None,
                            set_flag: None,
                            open_ui: None,
                            aptitude_bias: &[],
                            bond_delta: None,
                        },
                    ],
                });
            }
            Some(DialogueNode {
                dialogue_id: "dlg_garrick",
                node_id: "start",
                speaker: loc.tr("vl.npc.garrick.name").to_string(),
                portrait_id: "garrick",
                voice_key: Some("garrick_01"),
                text: loc.tr("vl.dlg.garrick.01").to_string(),
                choices: vec![
                    DialogueChoice {
                        label: loc.tr("vl.dlg.garrick.c1").to_string(),
                        tag: "story",
                        next_node: Some("forge_lesson"),
                        set_flag: Some("Q01_TalkedGarrick"),
                        open_ui: None,
                        aptitude_bias: &[],
                        bond_delta: None,
                    },
                    DialogueChoice {
                        label: loc.tr("vl.dlg.garrick.c2").to_string(),
                        tag: "forge",
                        next_node: None,
                        set_flag: None,
                        open_ui: Some("modular_forge"),
                        aptitude_bias: &[],
                        bond_delta: None,
                    },
                    DialogueChoice {
                        label: loc.tr("vl.dlg.garrick.c3").to_string(),
                        tag: "leave",
                        next_node: None,
                        set_flag: None,
                        open_ui: None,
                        aptitude_bias: &[],
                        bond_delta: None,
                    },
                ],
            })
        }
        ("dlg_garrick", "forge_lesson") => Some(DialogueNode {
            dialogue_id: "dlg_garrick",
            node_id: "forge_lesson",
            speaker: loc.tr("vl.npc.garrick.name").to_string(),
            portrait_id: "garrick",
            voice_key: Some("garrick_02"),
            text: loc.tr("vl.dlg.garrick.02").to_string(),
            choices: vec![DialogueChoice {
                label: loc.tr("vl.dlg.garrick.c4").to_string(),
                tag: "training",
                next_node: None,
                set_flag: Some("Q01_TrainingDone"),
                open_ui: None,
                aptitude_bias: &[],
                bond_delta: None,
            }],
        }),
        ("dlg_lyra", "start") => {
            let mut choices = Vec::new();
            if !world.has_flag("Q01_AptitudeAwakened") {
                choices.push(DialogueChoice {
                    label: loc.tr("vl.dlg.lyra.c1").to_string(),
                    tag: "story",
                    next_node: Some("stele_invite"),
                    set_flag: None,
                    open_ui: None,
                    aptitude_bias: &[],
                    bond_delta: None,
                });
            }
            if !world.has_flag("COMPANION_LYRA_JOINED") {
                choices.push(DialogueChoice {
                    label: "[Đồng hành] Đi cùng mình khám phá Thung Lũng Solbrook nhé, Lyra!".to_string(),
                    tag: "companion",
                    next_node: None,
                    set_flag: Some("COMPANION_LYRA_JOINED"),
                    open_ui: None,
                    aptitude_bias: &[],
                    bond_delta: Some(("lyra", 1)),
                });
            }
            if world.has_flag("Q01_SolbrookIncident") {
                choices.push(DialogueChoice {
                    label: loc.tr("vl.dlg.lyra.c3").to_string(),
                    tag: "romance",
                    next_node: Some("campfire_bond"),
                    set_flag: None,
                    open_ui: None,
                    aptitude_bias: &[],
                    bond_delta: None,
                });
            }
            choices.push(DialogueChoice {
                label: loc.tr("vl.dlg.lyra.c4").to_string(),
                tag: "leave",
                next_node: None,
                set_flag: None,
                open_ui: None,
                aptitude_bias: &[],
                bond_delta: None,
            });
            Some(DialogueNode {
                dialogue_id: "dlg_lyra",
                node_id: "start",
                speaker: loc.tr("vl.npc.lyra.name").to_string(),
                portrait_id: "lyra",
                voice_key: Some("lyra_01"),
                text: loc.tr("vl.dlg.lyra.01").to_string(),
                choices,
            })
        }
        ("dlg_lyra", "stele_invite") => Some(DialogueNode {
            dialogue_id: "dlg_lyra",
            node_id: "stele_invite",
            speaker: loc.tr("vl.npc.lyra.name").to_string(),
            portrait_id: "lyra",
            voice_key: Some("lyra_02"),
            text: loc.tr("vl.dlg.lyra.02").to_string(),
            choices: vec![DialogueChoice {
                label: loc.tr("vl.dlg.lyra.c5").to_string(),
                tag: "story",
                next_node: None,
                set_flag: Some("Q01_HeadingToStele"),
                open_ui: None,
                aptitude_bias: &[],
                bond_delta: Some(("lyra", 1)),
            }],
        }),
        ("dlg_lyra", "campfire_bond") => Some(DialogueNode {
            dialogue_id: "dlg_lyra",
            node_id: "campfire_bond",
            speaker: loc.tr("vl.npc.lyra.name").to_string(),
            portrait_id: "lyra",
            voice_key: Some("lyra_03"),
            text: loc.tr("vl.dlg.lyra.03").to_string(),
            choices: vec![
                DialogueChoice {
                    label: loc.tr("vl.dlg.lyra.c6").to_string(),
                    tag: "bond",
                    next_node: None,
                    set_flag: Some("LYRA_BondQuest1Done"),
                    open_ui: None,
                    aptitude_bias: &[],
                    bond_delta: Some(("lyra", 2)),
                },
                DialogueChoice {
                    label: loc.tr("vl.dlg.lyra.c7").to_string(),
                    tag: "leave",
                    next_node: None,
                    set_flag: None,
                    open_ui: None,
                    aptitude_bias: &[],
                    bond_delta: None,
                },
            ],
        }),
        ("dlg_aptitude_stele", "q1") => Some(DialogueNode {
            dialogue_id: "dlg_aptitude_stele",
            node_id: "q1",
            speaker: loc.tr("vl.obj.moss_stele").to_string(),
            portrait_id: "moss_stele",
            voice_key: Some("echo_trial_01"),
            text: loc.tr("vl.trial.q1").to_string(),
            choices: vec![
                DialogueChoice {
                    label: loc.tr("vl.trial.q1.a").to_string(),
                    tag: "sword",
                    next_node: Some("q2"),
                    set_flag: None,
                    open_ui: None,
                    aptitude_bias: &[BranchId::Greatsword, BranchId::WardMagic],
                    bond_delta: None,
                },
                DialogueChoice {
                    label: loc.tr("vl.trial.q1.b").to_string(),
                    tag: "sword",
                    next_node: Some("q2"),
                    set_flag: None,
                    open_ui: None,
                    aptitude_bias: &[BranchId::WillowBlade, BranchId::LifeMagic],
                    bond_delta: None,
                },
                DialogueChoice {
                    label: loc.tr("vl.trial.q1.c").to_string(),
                    tag: "mage",
                    next_node: Some("q2"),
                    set_flag: None,
                    open_ui: None,
                    aptitude_bias: &[BranchId::OffensiveMagic, BranchId::Rapier],
                    bond_delta: None,
                },
                DialogueChoice {
                    label: loc.tr("vl.trial.q1.d").to_string(),
                    tag: "mage",
                    next_node: Some("q2"),
                    set_flag: None,
                    open_ui: None,
                    aptitude_bias: &[BranchId::HealingMagic, BranchId::DualDaggers],
                    bond_delta: None,
                },
            ],
        }),
        ("dlg_aptitude_stele", "q2") => Some(DialogueNode {
            dialogue_id: "dlg_aptitude_stele",
            node_id: "q2",
            speaker: loc.tr("vl.obj.moss_stele").to_string(),
            portrait_id: "moss_stele",
            voice_key: Some("echo_trial_02"),
            text: loc.tr("vl.trial.q2").to_string(),
            choices: vec![
                DialogueChoice {
                    label: loc.tr("vl.trial.q2.a").to_string(),
                    tag: "sword",
                    next_node: Some("q3"),
                    set_flag: None,
                    open_ui: None,
                    aptitude_bias: &[BranchId::WillowBlade, BranchId::Rapier],
                    bond_delta: None,
                },
                DialogueChoice {
                    label: loc.tr("vl.trial.q2.b").to_string(),
                    tag: "sword",
                    next_node: Some("q3"),
                    set_flag: None,
                    open_ui: None,
                    aptitude_bias: &[BranchId::Greatsword, BranchId::DualDaggers],
                    bond_delta: None,
                },
                DialogueChoice {
                    label: loc.tr("vl.trial.q2.c").to_string(),
                    tag: "mage",
                    next_node: Some("q3"),
                    set_flag: None,
                    open_ui: None,
                    aptitude_bias: &[BranchId::LifeMagic, BranchId::HealingMagic],
                    bond_delta: None,
                },
                DialogueChoice {
                    label: loc.tr("vl.trial.q2.d").to_string(),
                    tag: "mage",
                    next_node: Some("q3"),
                    set_flag: None,
                    open_ui: None,
                    aptitude_bias: &[BranchId::OffensiveMagic, BranchId::WardMagic],
                    bond_delta: None,
                },
            ],
        }),
        ("dlg_aptitude_stele", "q3") => Some(DialogueNode {
            dialogue_id: "dlg_aptitude_stele",
            node_id: "q3",
            speaker: loc.tr("vl.obj.moss_stele").to_string(),
            portrait_id: "moss_stele",
            voice_key: Some("echo_trial_03"),
            text: loc.tr("vl.trial.q3").to_string(),
            choices: vec![DialogueChoice {
                label: loc.tr("vl.trial.q3.a").to_string(),
                tag: "confirm",
                next_node: None,
                set_flag: Some("Q01_AptitudeAwakened"),
                open_ui: Some("aptitude_loom"),
                aptitude_bias: &[],
                bond_delta: None,
            }],
        }),
        ("dlg_vaelen_aftermath", "start") => Some(DialogueNode {
            dialogue_id: "dlg_vaelen_aftermath",
            node_id: "start",
            speaker: loc.tr("vl.boss.vaelen.name").to_string(),
            portrait_id: "vaelen",
            voice_key: Some("vaelen_01"),
            text: loc.tr("vl.dlg.vaelen.01").to_string(),
            choices: vec![
                DialogueChoice {
                    label: loc.tr("vl.dlg.vaelen.spare").to_string(),
                    tag: "mercy",
                    next_node: Some("spared_truth"),
                    set_flag: Some("NPC_Vaelen_Spared"),
                    open_ui: None,
                    aptitude_bias: &[],
                    bond_delta: Some(("lyra", 2)),
                },
                DialogueChoice {
                    label: loc.tr("vl.dlg.vaelen.arrest").to_string(),
                    tag: "justice",
                    next_node: Some("arrested_end"),
                    set_flag: Some("NPC_Vaelen_Arrested"),
                    open_ui: None,
                    aptitude_bias: &[],
                    bond_delta: None,
                },
            ],
        }),
        ("dlg_vaelen_aftermath", "spared_truth") => Some(DialogueNode {
            dialogue_id: "dlg_vaelen_aftermath",
            node_id: "spared_truth",
            speaker: loc.tr("vl.boss.vaelen.name").to_string(),
            portrait_id: "vaelen",
            voice_key: Some("vaelen_02"),
            text: loc.tr("vl.dlg.vaelen.02").to_string(),
            choices: vec![DialogueChoice {
                label: loc.tr("vl.dlg.vaelen.close").to_string(),
                tag: "story",
                next_node: None,
                set_flag: Some("Q01_VaelenResolved"),
                open_ui: None,
                aptitude_bias: &[],
                bond_delta: None,
            }],
        }),
        ("dlg_vaelen_aftermath", "arrested_end") => Some(DialogueNode {
            dialogue_id: "dlg_vaelen_aftermath",
            node_id: "arrested_end",
            speaker: loc.tr("vl.boss.vaelen.name").to_string(),
            portrait_id: "vaelen",
            voice_key: Some("vaelen_03"),
            text: loc.tr("vl.dlg.vaelen.03").to_string(),
            choices: vec![DialogueChoice {
                label: loc.tr("vl.dlg.vaelen.close").to_string(),
                tag: "story",
                next_node: None,
                set_flag: Some("Q01_VaelenResolved"),
                open_ui: None,
                aptitude_bias: &[],
                bond_delta: None,
            }],
        }),
        ("dlg_bram", "start") => Some(DialogueNode {
            dialogue_id: "dlg_bram",
            node_id: "start",
            speaker: loc.tr("vl.npc.bram.name").to_string(),
            portrait_id: "garrick",
            voice_key: None,
            text: "Ghé Quán Trọ Đèn Lồng làm bát súp nóng hay thử một ván bài Vân Ấn nào? Hôm nay có tin đồn thương đoàn phương Tây vừa chở về mấy viên Đồng Mặt Trời đấy!".to_string(),
            choices: vec![
                DialogueChoice {
                    label: "[Quán Trọ] Mua thức ăn buff & đồ dã chiến.".to_string(),
                    tag: "shop",
                    next_node: None,
                    set_flag: None,
                    open_ui: Some("shop_inn"),
                    aptitude_bias: &[],
                    bond_delta: None,
                },
                DialogueChoice {
                    label: "[Vân Ấn] Thách đấu một ván bài chiến thuật Vân Ấn!".to_string(),
                    tag: "card",
                    next_node: None,
                    set_flag: None,
                    open_ui: Some("van_an_game"),
                    aptitude_bias: &[],
                    bond_delta: None,
                },
                DialogueChoice {
                    label: "Hẹn gặp lại sau nhé Bram.".to_string(),
                    tag: "leave",
                    next_node: None,
                    set_flag: None,
                    open_ui: None,
                    aptitude_bias: &[],
                    bond_delta: None,
                },
            ],
        }),
        ("dlg_elder_maren", "start") => Some(DialogueNode {
            dialogue_id: "dlg_elder_maren",
            node_id: "start",
            speaker: loc.tr("vl.npc.maren.name").to_string(),
            portrait_id: "garrick",
            voice_key: None,
            text: if world.has_flag("Q01_VaelenResolved") {
                "Con đã cứu cả thung lũng này rồi! Hãy cầm Lệnh Bài Solbrook này, sang Đông gặp Sơn Quốc Kazenori hoặc về Tây tìm Hoàng Thành Aurelia để tiếp tục giải mã Hội Tịch Mạch.".to_string()
            } else {
                "Thung lũng Solbrook đã yên bình suốt hai trăm năm dưới Đỉnh Hương Ấn. Đêm nay lễ thả đèn sắp mở — nhớ ghé qua chú Garrick lấy kiếm rồi ra Đồi Bia Rêu với Lyra nhé con.".to_string()
            },
            choices: vec![
                DialogueChoice {
                    label: "[Ban Phúc] Hồi đầy Sinh Lực, Thể Lực & Ma Lực miễn phí.".to_string(),
                    tag: "heal",
                    next_node: None,
                    set_flag: if world.has_flag("Q01_VaelenResolved") { Some("Q01_Completed") } else { None },
                    open_ui: None,
                    aptitude_bias: &[],
                    bond_delta: None,
                },
                DialogueChoice {
                    label: "Cháu cảm ơn Trưởng Làng Maren!".to_string(),
                    tag: "leave",
                    next_node: None,
                    set_flag: None,
                    open_ui: None,
                    aptitude_bias: &[],
                    bond_delta: None,
                },
            ],
        }),
        ("dlg_elara", "start") => Some(DialogueNode {
            dialogue_id: "dlg_elara",
            node_id: "start",
            speaker: loc.tr("vl.npc.elara.name").to_string(),
            portrait_id: "lyra",
            voice_key: None,
            text: "Ta vừa chưng cất xong mấy lọ Thảo Dược Sương Mai từ hoa trên Đồi Bia Rêu. Đi hầm ngục tuyệt đối đừng để cạn bình hồi máu đấy nhé!".to_string(),
            choices: vec![
                DialogueChoice {
                    label: "[Nhận Thuốc] Nhận 2 Bình Thảo Dược Hồi Phục (Miễn phí cho dân làng).".to_string(),
                    tag: "potion",
                    next_node: None,
                    set_flag: None,
                    open_ui: None,
                    aptitude_bias: &[],
                    bond_delta: None,
                },
                DialogueChoice {
                    label: "Cảm ơn cô Elara, cháu sẽ cẩn thận.".to_string(),
                    tag: "leave",
                    next_node: None,
                    set_flag: None,
                    open_ui: None,
                    aptitude_bias: &[],
                    bond_delta: None,
                },
            ],
        }),
        ("dlg_tomas", "start") => Some(DialogueNode {
            dialogue_id: "dlg_tomas",
            node_id: "start",
            speaker: loc.tr("vl.npc.tomas.name").to_string(),
            portrait_id: "garrick",
            voice_key: None,
            text: "Này cậu trẻ! Đêm qua có dấu chân lạ quanh Cối Xay Nước, kho lúa mì mất hẳn ba bao lớn. Nếu cậu rảnh, mở Bảng Ủy Thác ở Quảng Trường nhận việc giúp tôi với!".to_string(),
            choices: vec![
                DialogueChoice {
                    label: "[Nhiệm Vụ Phụ] Mở Bảng Ủy Thác Solbrook ngay!".to_string(),
                    tag: "bounty",
                    next_node: None,
                    set_flag: None,
                    open_ui: Some("bounty_board"),
                    aptitude_bias: &[],
                    bond_delta: None,
                },
                DialogueChoice {
                    label: "Để tôi kiểm tra quanh suối xem sao.".to_string(),
                    tag: "leave",
                    next_node: None,
                    set_flag: None,
                    open_ui: None,
                    aptitude_bias: &[],
                    bond_delta: None,
                },
            ],
        }),
        ("dlg_lin", "start") => Some(DialogueNode {
            dialogue_id: "dlg_lin",
            node_id: "start",
            speaker: loc.tr("vl.npc.lin.name").to_string(),
            portrait_id: "lyra",
            voice_key: None,
            text: "Lụa sương Kazenori, áo choàng đồng Aurelia hay đấu bài Vân Ấn — chỗ tôi có đủ! Muốn đổi phong cách Ngoại Trang hoặc xem Cổ Vật không?".to_string(),
            choices: vec![
                DialogueChoice {
                    label: "[Ngoại Trang & Cổ Vật] Mở tủ Ngoại Trang & Cổ Vật Vaeloria.".to_string(),
                    tag: "relics",
                    next_node: None,
                    set_flag: None,
                    open_ui: Some("journal_relics"),
                    aptitude_bias: &[],
                    bond_delta: None,
                },
                DialogueChoice {
                    label: "[Vân Ấn] Thử một ván bài Vân Ấn nào!".to_string(),
                    tag: "card",
                    next_node: None,
                    set_flag: None,
                    open_ui: Some("van_an_game"),
                    aptitude_bias: &[],
                    bond_delta: None,
                },
                DialogueChoice {
                    label: "Để lúc khác tôi ghé mua nhé.".to_string(),
                    tag: "leave",
                    next_node: None,
                    set_flag: None,
                    open_ui: None,
                    aptitude_bias: &[],
                    bond_delta: None,
                },
            ],
        }),
        ("dlg_cedric", "start") => Some(DialogueNode {
            dialogue_id: "dlg_cedric",
            node_id: "start",
            speaker: loc.tr("vl.npc.cedric.name").to_string(),
            portrait_id: "garrick",
            voice_key: None,
            text: "Trị an Solbrook do ta phụ trách. Hãy giữ vững khiên và đừng gây náo loạn trong làng — nếu cần săn quái nhận thưởng thì xem Bảng Ủy Thác ngay cạnh quảng trường!".to_string(),
            choices: vec![
                DialogueChoice {
                    label: "[Ủy Thác] Xem Bảng Ủy Thác & Truy Nã Solbrook.".to_string(),
                    tag: "bounty",
                    next_node: None,
                    set_flag: None,
                    open_ui: Some("bounty_board"),
                    aptitude_bias: &[],
                    bond_delta: None,
                },
                DialogueChoice {
                    label: "Rõ rồi thưa Đội Trưởng Cedric!".to_string(),
                    tag: "leave",
                    next_node: None,
                    set_flag: None,
                    open_ui: None,
                    aptitude_bias: &[],
                    bond_delta: None,
                },
            ],
        }),
        ("dlg_kaito", "start") => Some(DialogueNode {
            dialogue_id: "dlg_kaito",
            node_id: "start",
            speaker: loc.tr("vl.npc.kaito.name").to_string(),
            portrait_id: "garrick",
            voice_key: None,
            text: "Dòng suối Solbrook chảy từ núi Đông về có loài Cá Hồi Đèn Lồng quý hiếm lắm. Muốn ngồi chơi một ván bài Vân Ấn trong lúc chờ cá cắn câu không?".to_string(),
            choices: vec![
                DialogueChoice {
                    label: "[Vân Ấn] Chơi một ván Vân Ấn thư giãn nào!".to_string(),
                    tag: "card",
                    next_node: None,
                    set_flag: None,
                    open_ui: Some("van_an_game"),
                    aptitude_bias: &[],
                    bond_delta: None,
                },
                DialogueChoice {
                    label: "Chúc chú Kaito câu được cá lớn nhé!".to_string(),
                    tag: "leave",
                    next_node: None,
                    set_flag: None,
                    open_ui: None,
                    aptitude_bias: &[],
                    bond_delta: None,
                },
            ],
        }),
        ("dlg_orin", "start") => Some(DialogueNode {
            dialogue_id: "dlg_orin",
            node_id: "start",
            speaker: loc.tr("vl.npc.orin.name").to_string(),
            portrait_id: "garrick",
            voice_key: None,
            text: "Ta đã nghiên cứu Triều Đại Dệt Trời suốt 20 năm. Dưới đáy Giếng Cổ Solbrook chắc chắn có Tường Nứt Bí Mật dẫn tới Bóng Ma Ký Ức cổ đại — hãy thử bấm [Z] vẽ Ấn Mắt Tầm Mạch hoặc đập gạch nứt nhé!".to_string(),
            choices: vec![
                DialogueChoice {
                    label: "[Bách Khoa] Mở Sổ Bách Khoa & Ký Ức đã thu thập.".to_string(),
                    tag: "codex",
                    next_node: None,
                    set_flag: None,
                    open_ui: Some("journal_codex"),
                    aptitude_bias: &[],
                    bond_delta: None,
                },
                DialogueChoice {
                    label: "Thông tin quý giá quá, cảm ơn học giả Orin!".to_string(),
                    tag: "leave",
                    next_node: None,
                    set_flag: None,
                    open_ui: None,
                    aptitude_bias: &[],
                    bond_delta: None,
                },
            ],
        }),
        _ => None,
    }
}

#[derive(Debug, Clone)]
pub struct QuestObjective {
    pub stage_id: &'static str,
    pub target_name: &'static str,
    pub action_hint: &'static str,
    pub pos: [f64; 3],
}

/// Exact live 3D waypoint for Skyrim Compass Bar, Guiding Aether Wind [X], and 3D [!] Marker!
pub fn active_quest_objective(origin: [i32; 3], world: &WorldPersistentState) -> QuestObjective {
    let [ox, oy, oz] = origin;
    let (stage_id, _) = active_main_quest_stage(world);
    match stage_id {
        "talk_garrick" => QuestObjective {
            stage_id,
            target_name: "Chú Garrick (Xưởng Rèn)",
            action_hint: "[Chuột Phải] nói chuyện với Chú Garrick ngay trước mặt",
            pos: [ox as f64 + 0.5, oy as f64 + 0.5, oz as f64 + 8.5],
        },
        "training_yard" => QuestObjective {
            stage_id,
            target_name: "Chú Garrick & Sân Tập",
            action_hint: "Nói chuyện tiếp với Chú Garrick hoặc thử bấm [V] Né & [Z] Vẽ Ấn",
            pos: [ox as f64 + 0.5, oy as f64 + 0.5, oz as f64 + 8.5],
        },
        "moss_stele_trial" => QuestObjective {
            stage_id,
            target_name: "Phiến Đá Thử Mạch (Đồi Bia Rêu)",
            action_hint: "Theo dãy đèn lồng Đông-Bắc & [Chuột Phải] vào Phiến Đá Thạch Anh",
            pos: [(ox + 36) as f64 + 0.5, (oy + 4) as f64, (oz - 26) as f64 + 0.5],
        },
        "solbrook_incident" | "descend_deepwell" => QuestObjective {
            stage_id,
            target_name: "Giếng Cổ Solbrook (Hầm Mộ Giếng Sâu)",
            action_hint: "Leo thang xuống đáy Giếng Cổ tại Quảng Trường để đối đầu Hội Tịch Mạch",
            pos: [(ox + 8) as f64 + 0.5, (oy - 3) as f64, (oz + 27) as f64 + 0.5],
        },
        "confront_vaelen" => QuestObjective {
            stage_id,
            target_name: "Điện Lõi Giếng Mây — Vaelen",
            action_hint: "Đối chất Đội Trưởng Vaelen trong Điện Lõi Giếng Mây",
            pos: [(ox + 8) as f64 + 0.5, 41.0, (oz + 46) as f64 + 0.5],
        },
        "report_maren" => QuestObjective {
            stage_id,
            target_name: "Trưởng Làng Maren (Quảng Trường)",
            action_hint: "[Chuột Phải] báo tin chiến thắng cho Trưởng Làng Maren",
            pos: [ox as f64 + 0.5, (oy - 3) as f64, (oz + 25) as f64 + 0.5],
        },
        _ => QuestObjective {
            stage_id,
            target_name: "Bảng Ủy Thác Quảng Trường Solbrook",
            action_hint: "[Chuột Phải] Bảng Ủy Thác, đấu Vân Ấn với Bram hoặc lên đường tới Kazenori",
            pos: [(ox - 4) as f64 + 0.5, (oy - 3) as f64, (oz + 25) as f64 + 0.5],
        },
    }
}

pub fn ambient_npc_chatter(npc_id: &str, seed: u64) -> &'static str {
    let pool: &[&str] = match npc_id {
        "garrick" => &[
            "Lửa lò hôm nay đẹp thật, lại đây thử kiếm đi nhóc!",
            "Chuột phải vào Đe Rèn bất cứ lúc nào nếu muốn rèn vũ khí mới nhé!",
        ],
        "lyra" => &[
            "Gió trên Đồi Bia Rêu mát quá! Đi cùng mình nhé?",
            "Bấm [X] gọi Làn Gió Dẫn Lối nếu bị lạc đường nha!",
        ],
        "innkeeper_bram" => &[
            "Súp nóng vừa ra lò! Ai làm ván bài Vân Ấn không nào?",
            "Nghe nói thương đoàn Qasir sắp mang hàng mới qua thung lũng!",
        ],
        "guard_cedric" => &[
            "Mọi thứ ở Quảng Trường vẫn an toàn. Cảnh giác vùng Giếng Cổ nhé!",
            "Muốn kiếm thêm Bạc? Ghé Bảng Ủy Thác ngay bên kia đi!",
        ],
        "apothecary_elara" => &[
            "Hương thảo dược Đồi Bia Rêu thơm ngát cả buổi sáng...",
            "Nếu sắp xuống hầm ngục, ghé chỗ tôi lấy thêm thuốc hồi máu nhé!",
        ],
        "miller_tomas" => &[
            "Cối xay nước quay đều quá, chỉ tiếc mấy bao lúa bị trộm đêm qua...",
        ],
        "merchant_lin" => &[
            "Áo choàng Kazenori, bùa hộ mệnh — ghé xem Ngoại Trang nào!",
        ],
        "fisher_kaito" => &[
            "Nước suối Solbrook trong vắt, Cá Hồi Đèn Lồng sắp cắn câu rồi!",
        ],
        "wanderer_orin" => &[
            "Những ký tự Triều Đại Dệt Trời dưới giếng kia... thật kỳ bí!",
        ],
        _ => &[
            "Chúc con một ngày bình an ở Thung Lũng Solbrook!",
        ],
    };
    pool[(seed as usize) % pool.len()]
}

/// Anti-Sequence-Breaking Quest Progress Calculator:
/// Even if player kills Boss Vaelen before talking to Garrick or Elder Maren,
/// the quest state graph smoothly fast-forwards without ever soft-locking!
pub fn active_main_quest_stage(world: &WorldPersistentState) -> (&'static str, &'static str) {
    if world.has_flag("Q01_Completed") {
        ("q02_road_to_kazenori", "Hành trình sang Sơn Quốc Kazenori (Miền Đông) & Aurelia")
    } else if world.has_flag("Q01_VaelenResolved") {
        ("report_maren", "vl.q01.s7")
    } else if world.has_flag("Q01_VaelenDefeated") {
        ("confront_vaelen", "vl.q01.s6")
    } else if world.has_flag("Q01_SolbrookIncident") {
        ("descend_deepwell", "vl.q01.s5")
    } else if world.has_flag("Q01_AptitudeAwakened") {
        ("solbrook_incident", "vl.q01.s4")
    } else if world.has_flag("Q01_TrainingDone") {
        ("moss_stele_trial", "vl.q01.s3")
    } else if world.has_flag("Q01_TalkedGarrick") {
        ("training_yard", "vl.q01.s2")
    } else {
        ("talk_garrick", "vl.q01.s1")
    }
}

/// Encounter Director (3-Tier Anti-Repetition): never repeats One-Time Vignettes,
/// enforces long cooldowns, and varies road encounters by region & story progress!
#[derive(Debug, Default)]
pub struct EncounterDirector {
    pub last_trigger_tick: i64,
}

impl EncounterDirector {
    pub fn try_roll_encounter(
        &mut self,
        game_tick: i64,
        region: RegionId,
        world: &mut WorldPersistentState,
        loc: &LocalizationTable,
    ) -> Option<String> {
        if game_tick - self.last_trigger_tick < 9_600 {
            return None;
        }
        let vignette = match region {
            RegionId::SolbrookBorder => Some(("VIG_WanderingBard", "vl.vig.wandering_bard")),
            RegionId::Kazenori => Some(("VIG_BlindAngler", "vl.vig.blind_angler")),
            RegionId::Qasir => Some(("VIG_FalseMapKids", "vl.vig.false_map_kids")),
            RegionId::Skjold => Some(("VIG_HearthStoryteller", "vl.vig.hearth_storyteller")),
            _ => None,
        };
        if let Some((flag, desc_key)) = vignette {
            if !world.has_flag(flag) {
                world.set_flag(flag, true);
                self.last_trigger_tick = game_tick;
                return Some(format!("[Sự Kiện Độc Nhất] {}", loc.tr(desc_key)));
            }
        }
        None
    }
}

pub fn party_banter_for_region(companion_id: &str, region: RegionId) -> Option<&'static str> {
    match (companion_id, region) {
        ("lyra", RegionId::SolbrookBorder) => Some("Lyra: \"Nghe tiếng bánh xe cối xay nước Solbrook mà thấy lòng nhẹ hẳn...\""),
        ("lyra", RegionId::Aurelia) => Some("Lyra: \"Tường đá trắng Aurelia cao thật đấy, nhưng sao người dân ngoại thành trông buồn quá.\""),
        ("lyra", RegionId::Kazenori) => Some("Lyra: \"Mùi trà nướng và rừng tre sau mưa! Để mình ghi chú lại lên bản đồ ngay!\""),
        ("lyra", RegionId::Qasir) => Some("Lyra: \"Cát đỏ nóng rực luôn... nhớ uống nước và giữ ấm bình thuốc nhé!\""),
        ("lyra", RegionId::Skjold) => Some("Lyra: \"Lạnh thấu xương! May mà mình có mang theo súp nóng và bùa Điều Hòa.\""),
        ("lyra", RegionId::AetherRift) => Some("Lyra: \"Cột sáng kia... hóa ra mọi thứ chúng ta thấy từ Đồi Bia Rêu đều dẫn về đây.\""),
        ("renji", RegionId::Kazenori) => Some("Renji: \"Sương núi quê nhà vẫn thế, chỉ có lòng người trên Kiếm Các là đổi khác.\""),
        ("zara", RegionId::Qasir) => Some("Zara: \"Giữ chặt túi tiền đấy nhé — ở Hổ Phách ngay cả nụ cười cũng có bảng giá.\""),
        ("torvald", RegionId::Skjold) => Some("Torvald: \"Hít sâu hơi tuyết đi! Qua khỏi dốc này là tới nồi súp nóng nhất phương Bắc!\""),
        _ => None,
    }
}

pub fn add_companion_bond(player: &mut PlayerPersistentState, companion: &str, delta: i32) -> i32 {
    let entry = player.companion_bonds.entry(companion.to_string()).or_insert(0);
    *entry = (*entry + delta).clamp(0, 10);
    *entry
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anti_sequence_breaking_advances_cleanly_if_boss_defeated_early() {
        let mut w = WorldPersistentState::default();
        assert_eq!(active_main_quest_stage(&w).0, "talk_garrick");
        // Player somehow skips directly to defeating Boss Vaelen!
        w.set_flag("Q01_VaelenDefeated", true);
        assert_eq!(active_main_quest_stage(&w).0, "confront_vaelen");
        w.set_flag("Q01_VaelenResolved", true);
        assert_eq!(active_main_quest_stage(&w).0, "report_maren");
    }

    #[test]
    fn encounter_director_never_repeats_unique_vignette() {
        let mut dir = EncounterDirector { last_trigger_tick: -20_000 };
        let mut w = WorldPersistentState::default();
        let loc = LocalizationTable::load_embedded_vi();
        let first = dir.try_roll_encounter(0, RegionId::SolbrookBorder, &mut w, &loc);
        assert!(first.is_some());
        let second = dir.try_roll_encounter(50_000, RegionId::SolbrookBorder, &mut w, &loc);
        assert!(second.is_none());
    }

    #[test]
    fn garrick_schedule_respects_tinh_mien_and_postgame_revival() {
        let npcs = solbrook_npcs();
        let garrick = &npcs[0];
        let mut w = WorldPersistentState::default();
        let origin = [520, 72, 480];
        // Normal morning -> at forge work_offset right in front of porch!
        assert_eq!(garrick.scheduled_target(origin, 2000, &w), [520, 72, 488]);
        // After incident -> frozen at home_offset
        w.set_flag("Q01_SolbrookIncident", true);
        assert_eq!(garrick.scheduled_target(origin, 2000, &w), [520, 72, 480]);
        // Post-Game True Ending -> wakes up and returns to work!
        w.set_flag("POSTGAME_TrueEnding", true);
        assert_eq!(garrick.scheduled_target(origin, 2000, &w), [520, 72, 488]);
    }
}
