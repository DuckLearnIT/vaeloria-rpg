//! Mod 3: `vl_combat` — Action RPG Combat (Combo, Dodge, Parry, Stagger Break),
//! Air-Sigil Weaving (Slow-Mo Gesture + 3-Key Combo + Wild Resonance Misfires),
//! 5 Elemental Reactions, Modular Smithing, Transmog, and Skyrim-style Stealth/Crime.

use crate::vl_core::{AptitudeGrade, BranchId, ForgedGear, PlayerPersistentState, WorldPersistentState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Element {
    Physical,
    Fire,
    Water,
    Ice,
    Lightning,
    Wind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reaction {
    Melt,
    Overload,
    Freeze,
    ElectroCharged,
    Swirl,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TailGesture {
    Forward,
    Circle,
    Down,
    Up,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SigilOutcome {
    CleanSpell {
        sigil_id: &'static str,
        branch: BranchId,
        element: Element,
        form: &'static str,
        power_mult: f32,
        mana_cost: f32,
    },
    WildResonance {
        wild_id: &'static str,
        name_key: &'static str,
        aoe_radius: f32,
        push_force: f32,
        damage_mult: f32,
        self_recoil_pct: f32,
    },
    Fizzle,
}

/// Ratio damage formula verified in `tools/balance_sim.py` (never zero-damage or runaway inflation).
pub fn compute_damage(
    atk: f32,
    defense: f32,
    elem_mult: f32,
    crit_mult: f32,
    stagger_mult: f32,
) -> f32 {
    (atk * (100.0 / (100.0 + defense.max(0.0))) * elem_mult * crit_mult * stagger_mult).max(1.0)
}

pub fn check_elemental_reaction(existing: Element, incoming: Element) -> Option<(Reaction, f32)> {
    use Element::*;
    match (existing, incoming) {
        (Fire, Ice) | (Ice, Fire) => Some((Reaction::Melt, 1.65)),
        (Fire, Lightning) | (Lightning, Fire) => Some((Reaction::Overload, 1.45)),
        (Water, Ice) | (Ice, Water) => Some((Reaction::Freeze, 1.20)),
        (Water, Lightning) | (Lightning, Water) => Some((Reaction::ElectroCharged, 1.35)),
        (Wind, Fire | Water | Ice | Lightning) | (Fire | Water | Ice | Lightning, Wind) => {
            Some((Reaction::Swirl, 1.30))
        }
        _ => None,
    }
}

/// Air-Sigil Weaving Engine: recognizes hexagram node sequence + directional flick tail,
/// scales forgiveness by Aptitude (S/A/B/C), and triggers Wild Resonance (Dị Ấn) on conflicting draws!
pub fn evaluate_air_sigil(
    nodes: &[u8],
    tail: TailGesture,
    player: &PlayerPersistentState,
    overdrive_active: bool,
) -> SigilOutcome {
    if nodes.len() < 2 {
        return SigilOutcome::Fizzle;
    }

    // Intentional conflicting draw (e.g., Fire [0,2,4] colliding with Ice [1,3,5]) -> Wild Resonance!
    let has_fire_nodes = nodes.contains(&0) && nodes.contains(&4);
    let has_ice_nodes = nodes.contains(&1) && nodes.contains(&5);
    if has_fire_nodes && has_ice_nodes {
        let controlled = player.nghich_mach_unlocked.contains(&BranchId::OffensiveMagic);
        return SigilOutcome::WildResonance {
            wild_id: "thermal_shockwave",
            name_key: "vl.wild.thermal_shockwave",
            aoe_radius: 5.5,
            push_force: 1.6,
            damage_mult: if controlled { 1.85 } else { 1.40 },
            self_recoil_pct: if controlled { 0.0 } else { 0.06 },
        };
    }

    struct Pattern {
        id: &'static str,
        branch: BranchId,
        element: Element,
        expected: &'static [u8],
        base_mana: f32,
        forms: [&'static str; 4], // Forward, Circle, Down, Up
    }

    const PATTERNS: [Pattern; 5] = [
        Pattern {
            id: "flame_arc",
            branch: BranchId::OffensiveMagic,
            element: Element::Fire,
            expected: &[0, 2, 4],
            base_mana: 18.0,
            forms: ["fire_lance", "flame_ring_aoe", "scorch_fissure_updraft", "ember_flare_reveal"],
        },
        Pattern {
            id: "frost_veil",
            branch: BranchId::OffensiveMagic,
            element: Element::Ice,
            expected: &[1, 3, 5],
            base_mana: 18.0,
            forms: ["ice_spear", "frost_nova_slow", "ice_bridge_6s", "hail_shard_drop"],
        },
        Pattern {
            id: "aether_ward",
            branch: BranchId::WardMagic,
            element: Element::Wind,
            expected: &[0, 1, 2, 3],
            base_mana: 22.0,
            forms: ["force_push_parry", "dome_barrier", "stone_wall_4blocks", "updraft_pillar"],
        },
        Pattern {
            id: "mending_drop",
            branch: BranchId::HealingMagic,
            element: Element::Water,
            expected: &[0, 3, 5],
            base_mana: 24.0,
            forms: ["heal_companion_beam", "self_heal_cleanse", "sanctuary_pool_6s", "cleansing_rain_reveal"],
        },
        Pattern {
            id: "life_echo_sense",
            branch: BranchId::LifeMagic,
            element: Element::Wind,
            expected: &[0, 2, 3, 5],
            base_mana: 12.0,
            forms: [
                "thinh_vong_memory_echo",
                "dieu_hoa_climate_shield",
                "buoc_may_platform_6s",
                "mat_tam_mach_secret_pulse",
            ],
        },
    ];

    let mut best: Option<(&Pattern, f32)> = None;
    for pat in &PATTERNS {
        let matched = pat.expected.iter().filter(|n| nodes.contains(n)).count();
        let accuracy = matched as f32 / pat.expected.len().max(nodes.len()) as f32;
        if best.map_or(true, |(_, score)| accuracy > score) {
            best = Some((pat, accuracy));
        }
    }

    if let Some((pat, accuracy)) = best {
        let grade = player
            .aptitudes
            .get(&pat.branch)
            .copied()
            .unwrap_or(AptitudeGrade::B);
        let effective_acc = (accuracy * grade.sigil_tolerance()).min(1.0);
        if effective_acc >= 0.65 {
            let tail_idx = match tail {
                TailGesture::Forward => 0,
                TailGesture::Circle => 1,
                TailGesture::Down => 2,
                TailGesture::Up => 3,
            };
            let overdrive_mult = if overdrive_active { 1.45 } else { 1.0 };
            return SigilOutcome::CleanSpell {
                sigil_id: pat.id,
                branch: pat.branch,
                element: pat.element,
                form: pat.forms[tail_idx],
                power_mult: effective_acc * overdrive_mult,
                mana_cost: pat.base_mana * grade.resource_cost_mult(),
            };
        }
    }

    // Severe drawing error triggers smaller Echo Fracture wild magic instead of boring silence
    SigilOutcome::WildResonance {
        wild_id: "echo_fracture",
        name_key: "vl.wild.echo_fracture",
        aoe_radius: 4.0,
        push_force: 0.9,
        damage_mult: 0.95,
        self_recoil_pct: 0.04,
    }
}

/// 3-Key Combo Accessibility Mapper (`Z/X/C`) -> identical Hexagram nodes for touchpad/keyboard players!
pub fn combo_keys_to_nodes(keys: [char; 3]) -> Vec<u8> {
    match keys {
        ['Z', 'X', 'Z'] => vec![0, 2, 4],
        ['X', 'C', 'X'] => vec![1, 3, 5],
        ['C', 'Z', 'C'] => vec![0, 1, 2, 3],
        ['Z', 'C', 'Z'] => vec![0, 3, 5],
        ['X', 'Z', 'C'] => vec![0, 2, 3, 5],
        ['Z', 'C', 'X'] => vec![0, 1, 4, 5], // intentional Wild Resonance shortcut!
        _ => vec![0, 2],
    }
}

#[derive(Debug, Clone)]
pub struct CombatRuntime {
    pub dodge_iframe_ticks: u8,
    pub parry_window_ticks: u8,
    pub hitstop_ticks: u8,
    pub air_sigil_open: bool,
    pub drawn_nodes: Vec<u8>,
    pub stealth_exposure: f32, // 0.0 hidden -> 1.0 spotted
    pub backstab_ready: bool,
}

impl Default for CombatRuntime {
    fn default() -> Self {
        Self {
            dodge_iframe_ticks: 0,
            parry_window_ticks: 0,
            hitstop_ticks: 0,
            air_sigil_open: false,
            drawn_nodes: Vec::new(),
            stealth_exposure: 0.0,
            backstab_ready: false,
        }
    }
}

impl CombatRuntime {
    pub fn tick(&mut self, player: &mut PlayerPersistentState) {
        if self.dodge_iframe_ticks > 0 {
            self.dodge_iframe_ticks -= 1;
        }
        if self.parry_window_ticks > 0 {
            self.parry_window_ticks -= 1;
        }
        if self.hitstop_ticks > 0 {
            self.hitstop_ticks -= 1;
        }
        // Smooth stamina & mana regeneration
        let max_st = player.stats.max_stamina();
        player.stamina = (player.stamina + 0.95).min(max_st);
        let max_mp = player.stats.max_mana();
        let wil_bonus = 1.0 + (player.stats.wil_pts as f32) * 0.05;
        player.mana = (player.mana + 0.42 * wil_bonus).min(max_mp);
        player.overdrive = (player.overdrive - 0.35).max(0.0);
    }

    pub fn trigger_dodge(&mut self, player: &mut PlayerPersistentState) -> bool {
        let grade = player
            .aptitudes
            .get(&player.active_sword_branch)
            .copied()
            .unwrap_or(AptitudeGrade::B);
        let cost = 20.0 * grade.resource_cost_mult();
        if player.stamina < cost {
            return false;
        }
        player.stamina -= cost;
        self.dodge_iframe_ticks = 5; // 250ms @ 20 TPS
        true
    }

    pub fn trigger_parry(&mut self, player: &PlayerPersistentState) {
        let ms = player.stats.parry_window_ms();
        self.parry_window_ticks = ((ms as f32) / 50.0).ceil() as u8;
    }

    /// Evaluates incoming hit against Dodge I-frames and Parry timing.
    /// Returns `(final_damage, parried, stagger_counter_damage)`.
    pub fn resolve_incoming_hit(
        &mut self,
        raw_damage: f32,
        player: &mut PlayerPersistentState,
        armor_def: f32,
    ) -> (f32, bool, f32) {
        if self.dodge_iframe_ticks > 0 {
            return (0.0, false, 0.0);
        }
        if self.parry_window_ticks > 0 {
            self.parry_window_ticks = 0;
            self.hitstop_ticks = 1; // crisp 50ms hitstop
            let max_st = player.stats.max_stamina();
            player.stamina = (player.stamina + 15.0).min(max_st);
            let counter_stagger = if player.nghich_mach_unlocked.contains(&BranchId::WillowBlade) {
                55.0
            } else {
                32.0
            };
            return (0.0, true, counter_stagger);
        }
        let dmg = compute_damage(raw_damage, player.stats.defense(armor_def), 1.0, 1.0, 1.0);
        (dmg, false, 0.0)
    }

    /// Slow-motion target tick length (ms) for Singleplayer Air-Sigil Weaving (`tick_target_millis` hook).
    pub fn target_tick_millis(&self) -> f32 {
        if self.air_sigil_open {
            50.0 / 0.30 // ~166ms per tick -> silky 30% slow-motion!
        } else {
            50.0
        }
    }
}

/// Modular Smithing constructor: Blade/Focus + Regional Material + Aether Stone + Player Custom Name!
pub fn forge_modular_gear(
    custom_name: &str,
    form_id: &str,
    material_id: &str,
    stone_id: &str,
) -> ForgedGear {
    let (tier, mat_atk): (u8, f32) = match material_id {
        "solbrook_iron" => (1, 14.0),
        "aurelia_silverstone" => (2, 22.0),
        "kazenori_jade_steel" => (3, 31.0),
        "qasir_sun_bronze" => (4, 40.0),
        "skjold_frost_forged" => (5, 50.0),
        "aether_loom_alloy" => (6, 64.0),
        _ => (1, 14.0),
    };
    let form_mult: f32 = match form_id {
        "greatsword" => 1.35,
        "aether_staff" => 1.30,
        "willow_blade" => 1.00,
        "rapier" => 0.96,
        "dual_daggers" => 0.85,
        _ => 1.05,
    };
    ForgedGear {
        custom_name: if custom_name.trim().is_empty() {
            format!("Vũ Khí {}", material_id)
        } else {
            custom_name.trim().to_string()
        },
        form_id: form_id.to_string(),
        material_id: material_id.to_string(),
        stone_id: stone_id.to_string(),
        tier,
        bonus_atk: (mat_atk * form_mult).round(),
    }
}

/// Skyrim-style Lockpicking evaluation (sweet-spot angle 0..180, tolerance scales with AGI).
pub fn test_lockpick(pick_angle: f32, sweet_spot: f32, agi_pts: u32) -> (bool, f32) {
    let tolerance = 14.0 + (agi_pts as f32) * 0.8;
    let delta = (pick_angle - sweet_spot).abs();
    if delta <= tolerance {
        (true, 1.0)
    } else {
        let closeness = (1.0 - (delta / 90.0)).clamp(0.0, 0.95);
        (false, closeness)
    }
}

/// Records theft/crime in a region; returns updated bounty.
pub fn report_crime(world: &mut WorldPersistentState, region: &str, severity_copper: u32) -> u32 {
    world.add_bounty(region, severity_copper);
    world.regional_bounties.get(region).copied().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn air_sigil_recognizes_clean_spells_and_wild_resonance() {
        let p = PlayerPersistentState::default();
        let clean = evaluate_air_sigil(&[0, 2, 3, 5], TailGesture::Up, &p, false);
        match clean {
            SigilOutcome::CleanSpell { sigil_id, form, .. } => {
                assert_eq!(sigil_id, "life_echo_sense");
                assert_eq!(form, "mat_tam_mach_secret_pulse");
            }
            other => panic!("Expected CleanSpell, got {:?}", other),
        }

        // Fire + Ice conflict triggers Wild Resonance shockwave!
        let wild = evaluate_air_sigil(&[0, 1, 4, 5], TailGesture::Circle, &p, false);
        assert!(matches!(wild, SigilOutcome::WildResonance { wild_id: "thermal_shockwave", .. }));
    }

    #[test]
    fn parry_and_dodge_negate_damage_and_refund_stamina() {
        let mut p = PlayerPersistentState::default();
        let mut rt = CombatRuntime::default();
        p.stamina = 60.0;
        rt.trigger_parry(&p);
        let (dmg, parried, stagger) = rt.resolve_incoming_hit(45.0, &mut p, 10.0);
        assert_eq!(dmg, 0.0);
        assert!(parried);
        assert!(stagger >= 30.0);
        assert!(p.stamina > 70.0);
    }

    #[test]
    fn modular_forge_and_lockpicking_work() {
        let sword = forge_modular_gear("Thanh Liễu Sương", "willow_blade", "kazenori_jade_steel", "frost_tear");
        assert_eq!(sword.custom_name, "Thanh Liễu Sương");
        assert_eq!(sword.tier, 3);
        assert!(sword.bonus_atk >= 30.0);

        let (opened, _) = test_lockpick(92.0, 90.0, 8);
        assert!(opened);
        let (closed, closeness) = test_lockpick(10.0, 140.0, 5);
        assert!(!closed);
        assert!(closeness < 0.5);
    }
}
