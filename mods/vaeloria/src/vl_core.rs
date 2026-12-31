//! Mod 1: `vl_core` — Persistent Save/Load, Auto-Save Checkpoints, World State Flags,
//! Vietnamese Localization (`vi_vn.json`), and Internal Dev Debug Commands.

use std::collections::{BTreeMap, BTreeSet};

pub const VI_VN_JSON: &str = crate::vi_vn_data::VI_VN_JSON;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BranchId {
    Greatsword,
    WillowBlade,
    Rapier,
    DualDaggers,
    OffensiveMagic,
    WardMagic,
    HealingMagic,
    LifeMagic,
}

impl BranchId {
    pub const ALL: [BranchId; 8] = [
        BranchId::Greatsword,
        BranchId::WillowBlade,
        BranchId::Rapier,
        BranchId::DualDaggers,
        BranchId::OffensiveMagic,
        BranchId::WardMagic,
        BranchId::HealingMagic,
        BranchId::LifeMagic,
    ];

    pub fn is_sword(self) -> bool {
        matches!(
            self,
            BranchId::Greatsword | BranchId::WillowBlade | BranchId::Rapier | BranchId::DualDaggers
        )
    }

    pub fn as_str(self) -> &'static str {
        match self {
            BranchId::Greatsword => "greatsword",
            BranchId::WillowBlade => "willow_blade",
            BranchId::Rapier => "rapier",
            BranchId::DualDaggers => "dual_daggers",
            BranchId::OffensiveMagic => "offensive_magic",
            BranchId::WardMagic => "ward_magic",
            BranchId::HealingMagic => "healing_magic",
            BranchId::LifeMagic => "life_magic",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "greatsword" | "trong_kiem" => Some(BranchId::Greatsword),
            "willow_blade" | "lieu_kiem" => Some(BranchId::WillowBlade),
            "rapier" | "kiem_manh" => Some(BranchId::Rapier),
            "dual_daggers" | "song_doan" => Some(BranchId::DualDaggers),
            "offensive_magic" | "cong_phap" => Some(BranchId::OffensiveMagic),
            "ward_magic" | "ho_phap" => Some(BranchId::WardMagic),
            "healing_magic" | "y_phap" => Some(BranchId::HealingMagic),
            "life_magic" | "tuc_phap" => Some(BranchId::LifeMagic),
            _ => None,
        }
    }

    pub fn name_key(self) -> &'static str {
        match self {
            BranchId::Greatsword => "vl.branch.greatsword",
            BranchId::WillowBlade => "vl.branch.willow_blade",
            BranchId::Rapier => "vl.branch.rapier",
            BranchId::DualDaggers => "vl.branch.dual_daggers",
            BranchId::OffensiveMagic => "vl.branch.offensive_magic",
            BranchId::WardMagic => "vl.branch.ward_magic",
            BranchId::HealingMagic => "vl.branch.healing_magic",
            BranchId::LifeMagic => "vl.branch.life_magic",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AptitudeGrade {
    S,
    A,
    B,
    C,
}

impl AptitudeGrade {
    pub fn mastery_rate(self) -> f32 {
        match self {
            AptitudeGrade::S => 1.50,
            AptitudeGrade::A => 1.25,
            AptitudeGrade::B => 1.00,
            AptitudeGrade::C => 0.56,
        }
    }

    pub fn resource_cost_mult(self) -> f32 {
        match self {
            AptitudeGrade::S => 0.80,
            AptitudeGrade::A => 0.90,
            AptitudeGrade::B => 1.00,
            AptitudeGrade::C => 1.15,
        }
    }

    pub fn sigil_tolerance(self) -> f32 {
        match self {
            AptitudeGrade::S => 1.35,
            AptitudeGrade::A => 1.15,
            AptitudeGrade::B => 1.00,
            AptitudeGrade::C => 0.82,
        }
    }

    pub fn is_nghich_mach(self) -> bool {
        matches!(self, AptitudeGrade::C)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            AptitudeGrade::S => "S",
            AptitudeGrade::A => "A",
            AptitudeGrade::B => "B",
            AptitudeGrade::C => "C",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "S" | "s" => Some(AptitudeGrade::S),
            "A" | "a" => Some(AptitudeGrade::A),
            "B" | "b" => Some(AptitudeGrade::B),
            "C" | "c" => Some(AptitudeGrade::C),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoreStat {
    Str,
    Agi,
    Int,
    Vit,
    Wil,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StatBlock {
    pub level: u32,
    pub xp: u32,
    pub unspent_points: u32,
    pub str_pts: u32,
    pub agi_pts: u32,
    pub int_pts: u32,
    pub vit_pts: u32,
    pub wil_pts: u32,
}

impl Default for StatBlock {
    fn default() -> Self {
        Self {
            level: 1,
            xp: 0,
            unspent_points: 2,
            str_pts: 5,
            agi_pts: 5,
            int_pts: 5,
            vit_pts: 5,
            wil_pts: 5,
        }
    }
}

impl StatBlock {
    pub fn max_hp(&self) -> f32 {
        100.0 + (self.vit_pts as f32) * 12.0
    }
    pub fn max_stamina(&self) -> f32 {
        100.0 + (self.vit_pts as f32) * 6.0
    }
    pub fn max_mana(&self) -> f32 {
        80.0 + (self.int_pts as f32) * 8.0
    }
    pub fn phys_atk(&self, weapon_atk: f32) -> f32 {
        12.0 + (self.str_pts as f32) * 2.0 + weapon_atk
    }
    pub fn magic_atk(&self, focus_atk: f32) -> f32 {
        12.0 + (self.int_pts as f32) * 2.5 + focus_atk
    }
    pub fn defense(&self, armor_def: f32) -> f32 {
        10.0 + (self.vit_pts as f32) * 1.5 + armor_def
    }
    pub fn crit_chance(&self) -> f32 {
        (0.08 + (self.agi_pts as f32) * 0.015).min(0.75)
    }
    pub fn parry_window_ms(&self) -> u32 {
        220 + self.wil_pts * 4
    }

    pub fn xp_for_next_level(&self) -> u32 {
        if self.level >= 45 {
            return u32::MAX;
        }
        (120.0 * (self.level as f32).powf(1.58)).round() as u32
    }

    pub fn grant_xp(&mut self, amount: u32) -> u32 {
        let mut gained_levels = 0;
        self.xp = self.xp.saturating_add(amount);
        while self.level < 45 {
            let need = self.xp_for_next_level();
            if self.xp >= need {
                self.xp -= need;
                self.level += 1;
                self.unspent_points += 3;
                gained_levels += 1;
            } else {
                break;
            }
        }
        gained_levels
    }

    pub fn allocate(&mut self, stat: CoreStat) -> bool {
        if self.unspent_points == 0 {
            return false;
        }
        self.unspent_points -= 1;
        match stat {
            CoreStat::Str => self.str_pts += 1,
            CoreStat::Agi => self.agi_pts += 1,
            CoreStat::Int => self.int_pts += 1,
            CoreStat::Vit => self.vit_pts += 1,
            CoreStat::Wil => self.wil_pts += 1,
        }
        true
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ForgedGear {
    pub custom_name: String,
    pub form_id: String,
    pub material_id: String,
    pub stone_id: String,
    pub tier: u8,
    pub bonus_atk: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DialogueHistoryEntry {
    pub speaker: String,
    pub line: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorldPersistentState {
    pub flags: BTreeMap<String, bool>,
    pub npc_alive: BTreeMap<String, bool>,
    pub opened_story_chests: BTreeSet<String>,
    pub defeated_bosses: BTreeSet<String>,
    pub unlocked_wayshrines: BTreeSet<String>,
    pub solbrook_guests: BTreeSet<String>,
    pub homestead_owned: bool,
    pub regional_bounties: BTreeMap<String, u32>,
    pub postgame_ending: Option<String>,
    pub world_built_ch1: bool,
}

impl Default for WorldPersistentState {
    fn default() -> Self {
        let mut shrines = BTreeSet::new();
        shrines.insert("solbrook_valley".to_string());
        let mut npc_alive = BTreeMap::new();
        for id in [
            "garrick", "lyra", "elder_maren", "innkeeper_bram", "apothecary_elara",
            "miller_tomas", "merchant_lin", "guard_cedric", "fisher_kaito", "wanderer_orin",
        ] {
            npc_alive.insert(id.to_string(), true);
        }
        Self {
            flags: BTreeMap::new(),
            npc_alive,
            opened_story_chests: BTreeSet::new(),
            defeated_bosses: BTreeSet::new(),
            unlocked_wayshrines: shrines,
            solbrook_guests: BTreeSet::new(),
            homestead_owned: false,
            regional_bounties: BTreeMap::new(),
            postgame_ending: None,
            world_built_ch1: false,
        }
    }
}

impl WorldPersistentState {
    pub fn has_flag(&self, key: &str) -> bool {
        self.flags.get(key).copied().unwrap_or(false)
    }

    pub fn set_flag(&mut self, key: &str, value: bool) {
        self.flags.insert(key.to_string(), value);
    }

    pub fn is_npc_alive(&self, id: &str) -> bool {
        self.npc_alive.get(id).copied().unwrap_or(true)
    }

    pub fn add_bounty(&mut self, region: &str, copper: u32) {
        let entry = self.regional_bounties.entry(region.to_string()).or_insert(0);
        *entry = entry.saturating_add(copper);
    }

    pub fn clear_bounty(&mut self, region: &str) {
        self.regional_bounties.remove(region);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlayerPersistentState {
    pub stats: StatBlock,
    pub hp: f32,
    pub stamina: f32,
    pub mana: f32,
    pub overdrive: f32,
    pub aptitudes: BTreeMap<BranchId, AptitudeGrade>,
    pub mastery_xp: BTreeMap<BranchId, f32>,
    pub mastery_rank: BTreeMap<BranchId, u8>,
    pub nghich_mach_unlocked: BTreeSet<BranchId>,
    pub insight_shards: BTreeSet<String>,
    pub active_weaves: Vec<String>,
    pub active_sword_branch: BranchId,
    pub active_mage_branch: BranchId,
    pub forged_gear: Vec<ForgedGear>,
    pub equipped_relics: BTreeSet<String>,
    pub transmog_set: String,
    pub hide_helmet: bool,
    pub sigil_combo_mode: bool,
    pub copper: u64,
    pub codex_unlocked: BTreeSet<String>,
    pub sketches_unlocked: BTreeSet<String>,
    pub van_an_cards: BTreeSet<String>,
    pub active_companion: Option<String>,
    pub companion_bonds: BTreeMap<String, i32>,
    pub romance_partner: Option<String>,
    pub guild_ranks: BTreeMap<String, u8>,
    pub dialogue_history: Vec<DialogueHistoryEntry>,
    pub last_shrine_pos: [i32; 3],
    pub ng_plus_cycle: u8,
}

impl Default for PlayerPersistentState {
    fn default() -> Self {
        let mut aptitudes = BTreeMap::new();
        let mut mastery_xp = BTreeMap::new();
        let mut mastery_rank = BTreeMap::new();
        // Default balanced starting chart before Moss Stele trial adjusts S/A/B/C
        for (i, b) in BranchId::ALL.iter().enumerate() {
            let g = match i {
                1 | 7 => AptitudeGrade::A,
                0 | 4 => AptitudeGrade::B,
                _ => AptitudeGrade::B,
            };
            aptitudes.insert(*b, g);
            mastery_xp.insert(*b, 0.0);
            mastery_rank.insert(*b, 1);
        }
        let mut starter_cards = BTreeSet::new();
        starter_cards.insert("card_garrick_anvil".to_string());
        starter_cards.insert("card_lyra_lantern".to_string());
        starter_cards.insert("card_aurelia_paladin".to_string());
        starter_cards.insert("card_kazenori_willow".to_string());

        let stats = StatBlock::default();
        let max_hp = stats.max_hp();
        let max_stamina = stats.max_stamina();
        let max_mana = stats.max_mana();

        Self {
            stats,
            hp: max_hp,
            stamina: max_stamina,
            mana: max_mana,
            overdrive: 0.0,
            aptitudes,
            mastery_xp,
            mastery_rank,
            nghich_mach_unlocked: BTreeSet::new(),
            insight_shards: BTreeSet::new(),
            active_weaves: Vec::new(),
            active_sword_branch: BranchId::WillowBlade,
            active_mage_branch: BranchId::LifeMagic,
            forged_gear: Vec::new(),
            equipped_relics: {
                let mut r = BTreeSet::new();
                r.insert("relic_solbrook_lantern".to_string());
                r
            },
            transmog_set: "solbrook_traveler".to_string(),
            hide_helmet: false,
            sigil_combo_mode: false,
            copper: 450,
            codex_unlocked: BTreeSet::new(),
            sketches_unlocked: BTreeSet::new(),
            van_an_cards: starter_cards,
            active_companion: None,
            companion_bonds: BTreeMap::new(),
            romance_partner: None,
            guild_ranks: BTreeMap::new(),
            dialogue_history: Vec::new(),
            last_shrine_pos: [520, 72, 480],
            ng_plus_cycle: 0,
        }
    }
}

impl PlayerPersistentState {
    pub fn format_currency(&self) -> String {
        let gold = self.copper / 10_000;
        let silver = (self.copper % 10_000) / 100;
        let copper = self.copper % 100;
        format!("{} Vàng {} Bạc {} Đồng", gold, silver, copper)
    }

    pub fn push_dialogue_history(&mut self, speaker: &str, line: &str) {
        self.dialogue_history.push(DialogueHistoryEntry {
            speaker: speaker.to_string(),
            line: line.to_string(),
        });
        if self.dialogue_history.len() > 50 {
            self.dialogue_history.remove(0);
        }
    }

    /// Grants branch mastery experience scaled by innate Aptitude S/A/B/C.
    /// Reaching Rank 3 in an Against-the-Grain (`C`) branch unlocks `Nghịch Mạch Phá Cảnh`!
    pub fn gain_branch_mastery(&mut self, branch: BranchId, raw_points: f32) -> Option<String> {
        let grade = self.aptitudes.get(&branch).copied().unwrap_or(AptitudeGrade::B);
        let scaled = raw_points * grade.mastery_rate();
        let xp = self.mastery_xp.entry(branch).or_insert(0.0);
        *xp += scaled;

        let rank = self.mastery_rank.entry(branch).or_insert(1);
        let mut unlocked_notice = None;
        let thresholds = [0.0, 100.0, 260.0, 520.0];
        while (*rank as usize) < thresholds.len() && *xp >= thresholds[*rank as usize] {
            *rank += 1;
            if *rank >= 3 && grade.is_nghich_mach() && self.nghich_mach_unlocked.insert(branch) {
                unlocked_notice = Some(format!("NGHỊCH MẠCH PHÁ CẢNH: {:?}", branch));
            }
        }
        unlocked_notice
    }

    /// Apply 3-choice Moss Stele aptitude trial biases -> symmetric 8-branch S/A/B/C octagon.
    pub fn apply_stele_trial(&mut self, favored: &[BranchId]) {
        let mut scores: BTreeMap<BranchId, i32> = BranchId::ALL.iter().map(|b| (*b, 0)).collect();
        for b in favored {
            *scores.entry(*b).or_insert(0) += 2;
        }
        let mut ranked: Vec<(BranchId, i32)> = scores.into_iter().collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        for (idx, (branch, _)) in ranked.into_iter().enumerate() {
            let grade = match idx {
                0 | 1 => AptitudeGrade::S,
                2 | 3 => AptitudeGrade::A,
                4 | 5 => AptitudeGrade::B,
                _ => AptitudeGrade::C,
            };
            self.aptitudes.insert(branch, grade);
        }
    }

    /// Export New Game+ profile keeping custom forged gear & transmog unlocks.
    pub fn start_new_game_plus(&self) -> Self {
        let mut next = Self::default();
        next.forged_gear = self.forged_gear.clone();
        next.transmog_set = self.transmog_set.clone();
        next.hide_helmet = self.hide_helmet;
        next.van_an_cards = self.van_an_cards.clone();
        next.ng_plus_cycle = self.ng_plus_cycle.saturating_add(1);
        next
    }
}

#[derive(Debug, Clone)]
pub struct SaveCheckpoint {
    pub label: String,
    pub world: WorldPersistentState,
    pub player: PlayerPersistentState,
}

#[derive(Debug, Default)]
pub struct LocalizationTable {
    entries: BTreeMap<String, String>,
}

impl LocalizationTable {
    pub fn load_embedded_vi() -> Self {
        let mut table = Self::default();
        table.parse_flat_json_object(VI_VN_JSON);
        table
    }

    /// Lightweight zero-dependency parser for flat `"key": "value"` JSON lang files.
    fn parse_flat_json_object(&mut self, src: &str) {
        let bytes = src.as_bytes();
        let mut i = 0usize;
        let next_str = |pos: &mut usize| -> Option<String> {
            while *pos < bytes.len() && bytes[*pos] != b'"' {
                *pos += 1;
            }
            if *pos >= bytes.len() {
                return None;
            }
            *pos += 1; // skip opening quote
            let mut out = String::new();
            while *pos < bytes.len() {
                let c = bytes[*pos];
                if c == b'\\' && *pos + 1 < bytes.len() {
                    *pos += 1;
                    match bytes[*pos] {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'n' => out.push('\n'),
                        b't' => out.push('\t'),
                        other => out.push(other as char),
                    }
                    *pos += 1;
                } else if c == b'"' {
                    *pos += 1;
                    return Some(out);
                } else {
                    let ch = src[*pos..].chars().next()?;
                    out.push(ch);
                    *pos += ch.len_utf8();
                }
            }
            None
        };

        while let Some(k) = next_str(&mut i) {
            if let Some(v) = next_str(&mut i) {
                self.entries.insert(k, v);
            }
        }
    }

    pub fn tr<'a>(&'a self, key: &'a str) -> &'a str {
        self.entries.get(key).map(String::as_str).unwrap_or(key)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }
}

/// Compact deterministic persistence string (`key=val` lines) safe for PlayerRef::persistent_data
pub fn serialize_state_compact(world: &WorldPersistentState, player: &PlayerPersistentState) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "lv={};xp={};pts={};str={};agi={};int={};vit={};wil={};copper={};transmog={};hide_helm={};combo={};ng={};built={};homestead={}\n",
        player.stats.level,
        player.stats.xp,
        player.stats.unspent_points,
        player.stats.str_pts,
        player.stats.agi_pts,
        player.stats.int_pts,
        player.stats.vit_pts,
        player.stats.wil_pts,
        player.copper,
        player.transmog_set,
        player.hide_helmet as u8,
        player.sigil_combo_mode as u8,
        player.ng_plus_cycle,
        world.world_built_ch1 as u8,
        world.homestead_owned as u8,
    ));
    let flags_csv: Vec<String> = world
        .flags
        .iter()
        .filter(|(_, v)| **v)
        .map(|(k, _)| k.clone())
        .collect();
    out.push_str(&format!("flags={}\n", flags_csv.join(",")));
    let apts_csv: Vec<String> = BranchId::ALL
        .iter()
        .map(|b| {
            format!(
                "{}:{}",
                b.as_str(),
                player.aptitudes.get(b).copied().unwrap_or(AptitudeGrade::B).as_str()
            )
        })
        .collect();
    out.push_str(&format!("apt={}\n", apts_csv.join(",")));
    let codex_csv: Vec<String> = player.codex_unlocked.iter().cloned().collect();
    out.push_str(&format!("codex={}\n", codex_csv.join(",")));
    let bounties_csv: Vec<String> = world
        .regional_bounties
        .iter()
        .map(|(k, v)| format!("{}:{}", k, v))
        .collect();
    out.push_str(&format!("bounties={}\n", bounties_csv.join(",")));
    out
}

pub fn deserialize_state_compact(raw: &str, world: &mut WorldPersistentState, player: &mut PlayerPersistentState) {
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("flags=") {
            for k in rest.split(',').filter(|s| !s.is_empty()) {
                world.set_flag(k, true);
            }
        } else if let Some(rest) = line.strip_prefix("apt=") {
            for pair in rest.split(',').filter(|s| !s.is_empty()) {
                if let Some((b, g)) = pair.split_once(':') {
                    if let (Some(branch), Some(grade)) = (BranchId::from_str(b), AptitudeGrade::from_str(g)) {
                        player.aptitudes.insert(branch, grade);
                    }
                }
            }
        } else if let Some(rest) = line.strip_prefix("codex=") {
            for id in rest.split(',').filter(|s| !s.is_empty()) {
                player.codex_unlocked.insert(id.to_string());
            }
        } else if let Some(rest) = line.strip_prefix("bounties=") {
            for pair in rest.split(',').filter(|s| !s.is_empty()) {
                if let Some((r, v)) = pair.split_once(':') {
                    if let Ok(amount) = v.parse::<u32>() {
                        world.regional_bounties.insert(r.to_string(), amount);
                    }
                }
            }
        } else if line.starts_with("lv=") {
            for kv in line.split(';') {
                if let Some((k, v)) = kv.split_once('=') {
                    match k {
                        "lv" => if let Ok(n) = v.parse() { player.stats.level = n; },
                        "xp" => if let Ok(n) = v.parse() { player.stats.xp = n; },
                        "pts" => if let Ok(n) = v.parse() { player.stats.unspent_points = n; },
                        "str" => if let Ok(n) = v.parse() { player.stats.str_pts = n; },
                        "agi" => if let Ok(n) = v.parse() { player.stats.agi_pts = n; },
                        "int" => if let Ok(n) = v.parse() { player.stats.int_pts = n; },
                        "vit" => if let Ok(n) = v.parse() { player.stats.vit_pts = n; },
                        "wil" => if let Ok(n) = v.parse() { player.stats.wil_pts = n; },
                        "copper" => if let Ok(n) = v.parse() { player.copper = n; },
                        "transmog" => player.transmog_set = v.to_string(),
                        "hide_helm" => player.hide_helmet = v == "1",
                        "combo" => player.sigil_combo_mode = v == "1",
                        "ng" => if let Ok(n) = v.parse() { player.ng_plus_cycle = n; },
                        "built" => world.world_built_ch1 = v == "1",
                        "homestead" => world.homestead_owned = v == "1",
                        _ => {}
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vietnamese_localization_loads_cleanly() {
        let loc = LocalizationTable::load_embedded_vi();
        assert!(loc.len() >= 100, "Expected >=100 Vietnamese strings, got {}", loc.len());
        assert_eq!(loc.tr("vl.mod.title"), "Dư Âm Đại Lục: Vaeloria");
        assert!(loc.tr("vl.dlg.vaelen.01").contains("Cassian"));
    }

    #[test]
    fn nghich_mach_unlocks_only_on_grade_c_rank_3() {
        let mut p = PlayerPersistentState::default();
        p.aptitudes.insert(BranchId::Greatsword, AptitudeGrade::C);
        p.aptitudes.insert(BranchId::WillowBlade, AptitudeGrade::S);

        // S grade reaches rank 3 quickly without triggering Nghịch Mạch
        let res_s = p.gain_branch_mastery(BranchId::WillowBlade, 400.0);
        assert!(res_s.is_none());
        assert!(!p.nghich_mach_unlocked.contains(&BranchId::WillowBlade));

        // C grade requires heavier grinding (0.56x) and unlocks Nghịch Mạch Phá Cảnh at rank 3
        assert!(p.gain_branch_mastery(BranchId::Greatsword, 200.0).is_none());
        let res_c = p.gain_branch_mastery(BranchId::Greatsword, 350.0);
        assert!(res_c.is_some());
        assert!(p.nghich_mach_unlocked.contains(&BranchId::Greatsword));
    }

    #[test]
    fn compact_save_roundtrip_preserves_flags_and_aptitudes() {
        let mut w = WorldPersistentState::default();
        let mut p = PlayerPersistentState::default();
        w.set_flag("Q01_SolbrookIncident", true);
        w.add_bounty("aurelia", 500);
        p.apply_stele_trial(&[BranchId::WillowBlade, BranchId::LifeMagic]);
        p.codex_unlocked.insert("echo_deepwell_01".to_string());
        p.copper = 12_345;
        p.stats.grant_xp(500);

        let encoded = serialize_state_compact(&w, &p);
        let mut w2 = WorldPersistentState::default();
        let mut p2 = PlayerPersistentState::default();
        deserialize_state_compact(&encoded, &mut w2, &mut p2);

        assert!(w2.has_flag("Q01_SolbrookIncident"));
        assert_eq!(w2.regional_bounties.get("aurelia"), Some(&500));
        assert_eq!(p2.copper, 12_345);
        assert_eq!(p2.stats.level, p.stats.level);
        assert_eq!(p2.aptitudes.get(&BranchId::WillowBlade), Some(&AptitudeGrade::S));
        assert!(p2.codex_unlocked.contains("echo_deepwell_01"));
    }
}
