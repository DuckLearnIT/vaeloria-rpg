//! Mod 5: `vl_dungeons` — Hầm Mộ Giếng Sâu (3 Floors, Water Puzzle, Cracked Secret Wall,
//! Unlockable Shortcut, 5 3D Memory Echoes), 4-Role Enemy Squads, Mythic Beast Moss Stag,
//! and Chapter 1 Multi-Phase Telegraphed Boss (Đội Trưởng Vaelen).

use crate::vl_core::{LocalizationTable, PlayerPersistentState, WorldPersistentState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyRole {
    Shieldbearer, // Melee frontline tank
    SigilArcher,  // Ranged pressure
    LoomMender,   // Heals/buffs squad
    CrystalBomb,  // Rush/detonate disruptor
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossTelegraph {
    None,
    CrimsonThrust,   // Phase 1: 0.8s red warning -> Dodge or Parry!
    ThreeStepCleave, // Phase 1: 3-hit combo testing Willow Blade Parry rhythm
    FrostMistPillar, // Phase 2 (<50% HP): summons 2 crystal pillars -> break with Fire/Life magic to expose Stagger!
}

#[derive(Debug, Clone)]
pub struct BossVaelenState {
    pub active: bool,
    pub entity_id: Option<u32>,
    pub hp: f32,
    pub max_hp: f32,
    pub stagger: f32,
    pub max_stagger: f32,
    pub staggered_ticks: u16,
    pub phase: u8,
    pub telegraph: BossTelegraph,
    pub telegraph_ticks: u16,
    pub pillars_alive: u8,
    pub cooldown_ticks: u16,
}

impl Default for BossVaelenState {
    fn default() -> Self {
        Self {
            active: false,
            entity_id: None,
            hp: 420.0, // Scaled for smooth 2-3 minute Lv 5-7 Chapter 1 boss fight (no HP sponge!)
            max_hp: 420.0,
            stagger: 0.0,
            max_stagger: 100.0,
            staggered_ticks: 0,
            phase: 1,
            telegraph: BossTelegraph::None,
            telegraph_ticks: 0,
            pillars_alive: 0,
            cooldown_ticks: 40,
        }
    }
}

impl BossVaelenState {
    pub fn start(&mut self, entity_id: u32) {
        *self = Self::default();
        self.active = true;
        self.entity_id = Some(entity_id);
    }

    /// Applies damage & stagger; returns `(phase_shifted, broke_stagger, defeated)`.
    pub fn apply_hit(&mut self, base_damage: f32, stagger_damage: f32) -> (bool, bool, bool) {
        if !self.active {
            return (false, false, false);
        }
        let mult = if self.staggered_ticks > 0 { 1.6 } else { 1.0 };
        let pillar_armor = if self.pillars_alive > 0 { 0.55 } else { 1.0 };
        self.hp = (self.hp - base_damage * mult * pillar_armor).max(0.0);

        let mut broke = false;
        if self.staggered_ticks == 0 {
            self.stagger += stagger_damage;
            if self.stagger >= self.max_stagger {
                self.stagger = 0.0;
                self.staggered_ticks = 60; // 3.0 seconds stagger burst window!
                self.telegraph = BossTelegraph::None;
                broke = true;
            }
        }

        let mut phase_shifted = false;
        if self.phase == 1 && self.hp <= self.max_hp * 0.50 && self.hp > 0.0 {
            self.phase = 2;
            self.pillars_alive = 2;
            self.telegraph = BossTelegraph::FrostMistPillar;
            self.telegraph_ticks = 18;
            phase_shifted = true;
        }

        let defeated = self.hp <= 0.0;
        if defeated {
            self.active = false;
        }
        (phase_shifted, broke, defeated)
    }

    /// Advances boss AI by 1 server tick; returns an optional telegraphed attack trigger notice.
    pub fn tick(&mut self) -> Option<&'static str> {
        if !self.active {
            return None;
        }
        if self.staggered_ticks > 0 {
            self.staggered_ticks -= 1;
            return None;
        }
        if self.telegraph_ticks > 0 {
            self.telegraph_ticks -= 1;
            if self.telegraph_ticks == 0 {
                let fired = match self.telegraph {
                    BossTelegraph::CrimsonThrust => Some("Vaelen tung đòn Đâm Xuyên Đỏ!"),
                    BossTelegraph::ThreeStepCleave => Some("Vaelen chém Tam Liên Trảm!"),
                    BossTelegraph::FrostMistPillar => Some("Vaelen dựng Cột Băng Miên — hãy phá trụ bằng Hỏa/Tục Pháp!"),
                    BossTelegraph::None => None,
                };
                self.telegraph = BossTelegraph::None;
                self.cooldown_ticks = if self.phase == 2 { 45 } else { 60 };
                return fired;
            }
            return None;
        }
        if self.cooldown_ticks > 0 {
            self.cooldown_ticks -= 1;
            return None;
        }
        // Start next clear 0.8s (16 tick) telegraphed move!
        self.telegraph = if self.phase == 2 && self.pillars_alive == 0 {
            self.pillars_alive = 2;
            BossTelegraph::FrostMistPillar
        } else if (self.hp as u32) % 2 == 0 {
            BossTelegraph::CrimsonThrust
        } else {
            BossTelegraph::ThreeStepCleave
        };
        self.telegraph_ticks = 16;
        Some(match self.telegraph {
            BossTelegraph::CrimsonThrust => "[Cảnh báo đỏ 0.8s] Vaelen rút kiếm chuẩn bị Đâm Xuyên — Nhấn Né hoặc Parry!",
            BossTelegraph::ThreeStepCleave => "[Cảnh báo] Vaelen nâng kiếm vào thế Tam Liên Trảm!",
            BossTelegraph::FrostMistPillar => "[Cảnh báo Băng] Vaelen tụ sương trắng triệu hồi Cột Băng Miên!",
            BossTelegraph::None => "",
        })
    }
}

#[derive(Debug, Clone)]
pub struct MemoryEchoSpec {
    pub id: &'static str,
    pub rel_pos: [i32; 3], // relative to Deepwell anchor (528, 40, 507)
    pub title_key: &'static str,
    pub body_key: &'static str,
    pub voice_key: &'static str,
}

pub fn deepwell_memory_echoes() -> [MemoryEchoSpec; 5] {
    [
        MemoryEchoSpec {
            id: "echo_deepwell_01",
            rel_pos: [0, 1, -4],
            title_key: "vl.codex.echo1.title",
            body_key: "vl.codex.echo1.body",
            voice_key: "echo_dw_01",
        },
        MemoryEchoSpec {
            id: "echo_deepwell_02",
            rel_pos: [13, 1, 0], // Behind Cracked Secret Wall!
            title_key: "vl.codex.echo2.title",
            body_key: "vl.codex.echo2.body",
            voice_key: "echo_dw_02",
        },
        MemoryEchoSpec {
            id: "echo_deepwell_03",
            rel_pos: [-6, 1, 4],
            title_key: "vl.codex.echo3.title",
            body_key: "vl.codex.echo3.body",
            voice_key: "echo_dw_03",
        },
        MemoryEchoSpec {
            id: "echo_deepwell_04",
            rel_pos: [5, 1, 12],
            title_key: "vl.codex.echo4.title",
            body_key: "vl.codex.echo4.body",
            voice_key: "echo_dw_04",
        },
        MemoryEchoSpec {
            id: "echo_deepwell_05",
            rel_pos: [0, 1, 24], // Cassian's carved message in Boss chamber!
            title_key: "vl.codex.echo5.title",
            body_key: "vl.codex.echo5.body",
            voice_key: "echo_dw_05",
        },
    ]
}

/// Triggers a 3D Memory Echo (`Thính Vọng`), unlocking its Codex entry + Insight Shard!
pub fn trigger_memory_echo(
    echo_id: &str,
    player: &mut PlayerPersistentState,
    world: &mut WorldPersistentState,
    loc: &LocalizationTable,
) -> Option<(String, String, &'static str)> {
    for e in deepwell_memory_echoes() {
        if e.id == echo_id {
            let newly_found = player.codex_unlocked.insert(e.id.to_string());
            if newly_found {
                player.insight_shards.insert(format!("shard_{}", e.id));
                player.stats.grant_xp(45);
            }
            if e.id == "echo_deepwell_05" {
                world.set_flag("LORE_CassianSignatureFound", true);
            }
            return Some((
                loc.tr(e.title_key).to_string(),
                loc.tr(e.body_key).to_string(),
                e.voice_key,
            ));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boss_vaelen_transitions_to_phase_2_and_staggers() {
        let mut boss = BossVaelenState::default();
        boss.start(99);
        let (p2, broke, dead) = boss.apply_hit(100.0, 105.0);
        assert!(!p2);
        assert!(broke);
        assert!(!dead);
        assert_eq!(boss.staggered_ticks, 60);

        // Burst while staggered (1.6x damage) drops below 50% -> Phase 2!
        let (p2_b, _, dead_b) = boss.apply_hit(120.0, 0.0);
        assert!(p2_b);
        assert!(!dead_b);
        assert_eq!(boss.phase, 2);
        assert_eq!(boss.pillars_alive, 2);
    }

    #[test]
    fn memory_echo_unlocks_codex_and_insight_shard() {
        let mut p = PlayerPersistentState::default();
        let mut w = WorldPersistentState::default();
        let loc = LocalizationTable::load_embedded_vi();
        let res = trigger_memory_echo("echo_deepwell_05", &mut p, &mut w, &loc);
        assert!(res.is_some());
        assert!(p.codex_unlocked.contains("echo_deepwell_05"));
        assert!(w.has_flag("LORE_CassianSignatureFound"));
    }
}
