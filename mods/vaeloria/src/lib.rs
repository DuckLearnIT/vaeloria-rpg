#![allow(dead_code)]
//! Dư Âm Đại Lục: Vaeloria (v2.0) — Horizon 26.4.1 Native Rust RPG Mod
//! Complete zero-command interactive RPG UX:
//! - Auto Solbrook sunlit valley opening + real Starter RPG Gear in hotbar & armor slots
//! - Skyrim/Witcher rotating Top-Center Compass Bar + Guiding Aether Wind [X] + 3D [!] Marker
//! - Mouse-clickable & 1-4 hotkey Mod Screens (Dialogue, 4-Tab Journal [H], Air-Sigil [Z],
//!   Vân Ấn, Modular Forge, Lockpicking, Bounty Board)
//! - Native built-in replacements for left-out community mods: 3D Floating Damage Numbers,
//!   Crosshair Target Info HUD (Jade), Smooth Zoom [C] (Zoomify), Smooth HurtCam, Relic Slots
//! - Living Solbrook: Ambient NPC speech bubbles, Dawn/Dusk village bell, Follower Companion Lyra!

mod vi_vn_data;
mod vl_combat;
mod vl_core;
mod vl_dungeons;
mod vl_narrative;
mod vl_ui_pack;
mod vl_world;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, OnceLock};

use mod_api::{
    self, BlockUpdateFlags, BossBarColor, BossBarOverlay, BreakBlockEvent, ClientHost,
    ClientTickPostEvent, Command, ComputeFovEvent, CrosshairTarget, DrawContext,
    EntityInteractSpecificEvent, EntityRef, EntitySpawn, EquipmentSlot, Flow, Hooks, HostSide,
    HurtCameraEvent, Identifier, InteractionKey, InteractionKeyMappingTriggeredEvent, ItemStack,
    KeyConflictContext, KeyRegistration, LevelRandomHost, LivingDamagePostEvent, LivingDeathEvent,
    LivingIncomingDamageEvent, ParticleKey, ParticleOptions, PlayerFishEvent, PlayerLoginEvent,
    PlayerRef, PlayerRespawnedEvent, PlayerTickPreEvent, RegisterCommandsEvent, Registrar,
    RegistrationContext, RenderGuiPostEvent, RunModCommandEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenRenderPostEvent, ServerHost, ServerTickEvent,
    ServerTickPhase, SoundSource, SpawnBody, SpawnReason, Tag, TickTargetMillisEvent,
    command::CommandArgumentValue,
    text::Text,
};

use vl_combat::{
    CombatRuntime, Element, SigilOutcome, TailGesture, check_elemental_reaction,
    combo_keys_to_nodes, evaluate_air_sigil, forge_modular_gear, report_crime, test_lockpick,
};
use vl_core::{
    AptitudeGrade, BranchId, CoreStat, LocalizationTable, PlayerPersistentState, SaveCheckpoint,
    WorldPersistentState, deserialize_state_compact, serialize_state_compact,
};
use vl_dungeons::{BossVaelenState, EnemyRole, deepwell_memory_echoes, trigger_memory_echo};
use vl_narrative::{
    EncounterDirector, active_main_quest_stage, active_quest_objective, add_companion_bond,
    ambient_npc_chatter, build_dialogue_node, day_phase_from_ticks, party_banter_for_region,
    solbrook_npcs,
};
use vl_ui_pack::{
    ActiveScreen, COL_AETHER_CYAN, COL_BRASS_DIM, COL_BRASS_GOLD, COL_HP_CRIMSON, COL_MANA_AZURE,
    COL_PANEL_WARM, COL_PARCHMENT_DARK, COL_STAMINA_EMERALD, COL_STEALTH_AMBER, COL_TEXT_CREAM,
    COL_TEXT_MUTED, JournalTab, VanAnMatch, adaptive_music_track, all_relics, compass_relative_deg,
    forge_presets, format_aptitude_summary, format_quest_log, roll_regional_fish, solbrook_bounties,
    wrap_text,
};
use vl_world::{
    BlockRule, ClimateHazard, check_block_break, clamped_mob_level, region_at,
    regional_landmark_blueprint, solbrook_ch1_blueprint, subzone_at, wayshrine_pos,
};

const MOD_SCREEN_ID: &str = "vaeloria";

#[derive(Debug, Clone)]
enum PendingServerAction {
    DialogueChoose(usize),
    StartTrial,
    AllocateStat(CoreStat),
    ToggleRelic(String),
    SetTransmog(String),
    ForgePreset(usize),
    VanAnPlay(usize),
    TryLockpick(f32),
    CastSigilPreset(&'static str, TailGesture),
    AcceptBounty(usize),
    TriggerGuidingWind,
    RecruitLyra,
    FastTravel(&'static str),
    SaveNow,
}

#[derive(Debug, Clone)]
struct FloatingLabel {
    entity_id: u32,
    ttl_ticks: i32,
    rise_per_tick: f64,
}

#[derive(Debug, Clone)]
struct PendingDamagePopup {
    entity_id: i32,
    amount: f32,
    is_crit: bool,
}

#[derive(Debug, Clone, Copy)]
struct ClickButton {
    rect: [f32; 4], // x, y, w, h
    action: UiClickAction,
}

#[derive(Debug, Clone, Copy)]
enum UiClickAction {
    Close,
    DialogueChoice(usize),
    JournalTab(JournalTab),
    AllocateStat(CoreStat),
    ToggleRelic(usize),
    CycleTransmog,
    ForgePreset(usize),
    VanAnPlay(usize),
    LockpickSetAngle(f32),
    LockpickTest,
    SigilNode(usize),
    SigilCastPreset(usize),
    AcceptBounty(usize),
    RecruitLyra,
    FastTravel(&'static str),
}

struct GameState {
    world: WorldPersistentState,
    player: PlayerPersistentState,
    combat: CombatRuntime,
    boss_vaelen: BossVaelenState,
    encounters: EncounterDirector,
    checkpoints: Vec<SaveCheckpoint>,
    active_screen: ActiveScreen,
    trial_biases: Vec<BranchId>,
    last_subzone_id: Option<String>,
    toast_line: Option<(String, u16)>,
    tick_counter: i64,
    solbrook_origin: [i32; 3],
    pending_solbrook_build: Option<u8>,
    entity_elements: BTreeMap<i32, Element>,
    prev_keys: [bool; 5], // H, V, Z, X, C edge detection
    zoom_factor: f32,
    last_music_track: &'static str,
    // Client-side interactive UI & HUD state
    mod_screen_was_open: bool,
    last_buttons: Vec<ClickButton>,
    sigil_clicked_nodes: Vec<u8>,
    cached_player_pos: [f64; 3],
    cached_player_yaw: f32,
    // Server-side living world queues & 3D markers
    pending_actions: Vec<PendingServerAction>,
    pending_dmg_popups: Vec<PendingDamagePopup>,
    floating_labels: Vec<FloatingLabel>,
    quest_marker_id: Option<u32>,
    last_quest_stage_marked: Option<&'static str>,
    lyra_entity_id: Option<u32>,
    last_ambient_chatter_tick: i64,
    last_bell_phase: Option<u8>,
    did_initial_world_sync: bool,
    built_landmarks: BTreeSet<String>,
}

impl Default for GameState {
    fn default() -> Self {
        Self {
            world: WorldPersistentState::default(),
            player: PlayerPersistentState::default(),
            combat: CombatRuntime::default(),
            boss_vaelen: BossVaelenState::default(),
            encounters: EncounterDirector::default(),
            checkpoints: Vec::new(),
            active_screen: ActiveScreen::None,
            trial_biases: Vec::new(),
            last_subzone_id: None,
            toast_line: None,
            tick_counter: 0,
            solbrook_origin: [520, 72, 480],
            pending_solbrook_build: None,
            entity_elements: BTreeMap::new(),
            prev_keys: [false; 5],
            zoom_factor: 1.0,
            last_music_track: "",
            mod_screen_was_open: false,
            last_buttons: Vec::new(),
            sigil_clicked_nodes: Vec::new(),
            cached_player_pos: [520.5, 72.0, 485.0],
            cached_player_yaw: 0.0,
            pending_actions: Vec::new(),
            pending_dmg_popups: Vec::new(),
            floating_labels: Vec::new(),
            quest_marker_id: None,
            last_quest_stage_marked: None,
            lyra_entity_id: None,
            last_ambient_chatter_tick: 0,
            last_bell_phase: None,
            did_initial_world_sync: false,
            built_landmarks: BTreeSet::new(),
        }
    }
}

struct ParticleKeys {
    end_rod: ParticleKey,
    soul_flame: ParticleKey,
    happy: ParticleKey,
}

struct VaeloriaMod {
    state: Mutex<GameState>,
    loc: OnceLock<LocalizationTable>,
    particles: OnceLock<ParticleKeys>,
}

impl Default for VaeloriaMod {
    fn default() -> Self {
        Self {
            state: Mutex::new(GameState::default()),
            loc: OnceLock::new(),
            particles: OnceLock::new(),
        }
    }
}

fn make_named_stack(
    host: &dyn ServerHost,
    item_id: &str,
    count: u32,
    display_name: &str,
    lore_lines: &[&str],
    glint: Option<bool>,
    leather_color: Option<u32>,
) -> Option<ItemStack> {
    let ident = Identifier::parse(item_id).ok()?;
    let key = host.item_key(&ident)?;
    let mut stack = ItemStack::new(key, count)?;
    let name_txt = Text::literal(display_name);
    let lore_txts: Vec<Text> = lore_lines.iter().map(|l| Text::literal(*l)).collect();
    let _ = stack.set_display(host, Some(&name_txt), &lore_txts);
    if let Some(g) = glint {
        stack.set_glint_override(host, Some(g));
    }
    if let Some(col) = leather_color {
        stack.set_leather_color(host, Some(col));
    }
    Some(stack)
}

impl VaeloriaMod {
    fn loc(&self) -> &LocalizationTable {
        self.loc.get_or_init(LocalizationTable::load_embedded_vi)
    }

    fn save_to_player(&self, host: &mut dyn ServerHost, player_ref: PlayerRef, st: &GameState) {
        let raw = serialize_state_compact(&st.world, &st.player);
        let mut nbt = player_ref.persistent_data(host).unwrap_or_default();
        nbt.insert("vaeloria_save_v1".into(), Tag::String(raw.as_str().into()));
        let _ = player_ref.set_persistent_data(host, nbt);
    }

    fn load_from_player(&self, host: &dyn ServerHost, player_ref: PlayerRef, st: &mut GameState) {
        if let Some(nbt) = player_ref.persistent_data(host) {
            if let Some(Tag::String(raw)) = nbt.get(&"vaeloria_save_v1".into()) {
                if let Ok(s) = raw.to_string() {
                    deserialize_state_compact(&s, &mut st.world, &mut st.player);
                }
            }
        }
    }

    fn create_checkpoint(st: &mut GameState, label: &str) {
        st.checkpoints.push(SaveCheckpoint {
            label: label.to_string(),
            world: st.world.clone(),
            player: st.player.clone(),
        });
        if st.checkpoints.len() > 5 {
            st.checkpoints.remove(0);
        }
    }

    /// Grants real equipped RPG Starter Gear into hotbar + armor slots on first arrival!
    fn grant_starter_kit_if_needed(
        &self,
        host: &mut dyn ServerHost,
        player_ref: PlayerRef,
        st: &mut GameState,
    ) {
        if st.world.has_flag("STARTER_KIT_GRANTED") {
            return;
        }
        let items: [(u32, &str, u32, &str, &[&str], Option<bool>, Option<u32>); 8] = [
            (
                0,
                "minecraft:iron_sword",
                1,
                "§6Kiếm Tập Luyện Chú Garrick",
                &["§7Rèn từ thép biên giới Solbrook", "§eNhánh Kiếm • Bấm [V] Né đòn | [Z] Vẽ Ấn"],
                None,
                None,
            ),
            (
                1,
                "minecraft:shield",
                1,
                "§bKhiên Gỗ Solbrook",
                &["§7Giữ Chuột Phải đúng nhịp để Đỡ Chuẩn (Parry)"],
                None,
                None,
            ),
            (
                2,
                "minecraft:bread",
                6,
                "§eBánh Mì Nướng Ấm Solbrook",
                &["§7Vừa ra lò tại Quán Trọ Đèn Lồng"],
                None,
                None,
            ),
            (
                3,
                "minecraft:honey_bottle",
                3,
                "§aBình Thảo Dược Hồi Phục",
                &["§7Uống để hồi Sinh Lực & Thể Lực nhanh"],
                None,
                None,
            ),
            (
                4,
                "minecraft:lantern",
                4,
                "§dĐèn Lồng Lữ Khách",
                &["§7Soi sáng đường xuống Hầm Mộ Giếng Sâu"],
                None,
                None,
            ),
            (
                8,
                "minecraft:book",
                1,
                "§6✦ Sổ Tay Lữ Khách Vaeloria",
                &["§e[Chuột Phải] hoặc bấm [H] mở Nhiệm Vụ, Thiên Phú & Cổ Vật!"],
                Some(true),
                None,
            ),
            (
                561, // Chestplate armor slot (Horizon container index 561)
                "minecraft:leather_chestplate",
                1,
                "§6Áo Khoác Lữ Khách Solbrook",
                &["§7Trang phục khởi đầu • +8 Giáp nhẹ"],
                None,
                Some(0x6E4E30),
            ),
            (
                563, // Boots armor slot (Horizon container index 563)
                "minecraft:leather_boots",
                1,
                "§eỦng Hành Trình Solbrook",
                &["§7Êm chân trên đồi cỏ thung lũng"],
                None,
                Some(0x3E2A1E),
            ),
        ];

        for (slot, id, count, name, lore, glint, col) in items {
            if let Some(stack) = make_named_stack(host, id, count, name, lore, glint, col) {
                if player_ref.set_inventory_slot(host, slot, Some(stack.clone())).is_err() {
                    let _ = player_ref.give_stack(host, stack);
                }
            }
        }
        st.world.set_flag("STARTER_KIT_GRANTED", true);
    }

    fn spawn_floating_label(
        &self,
        host: &mut dyn ServerHost,
        player_ref: PlayerRef,
        pos: [f64; 3],
        text: &str,
        ttl_ticks: i32,
        rise_per_tick: f64,
        st: &mut GameState,
    ) -> Option<u32> {
        let level = player_ref.level(host)?;
        let spawn = EntitySpawn::new(SpawnBody::General);
        let ent = level.spawn_entity(host, "minecraft:armor_stand", pos, &spawn)?;
        let _ = ent.set_invisible(host, true);
        let _ = ent.set_no_gravity(host, true);
        let _ = ent.set_invulnerable(host, true);
        let _ = ent.set_silent(host, true);
        let _ = ent.set_pickable(host, false);
        let _ = ent.set_custom_name(host, Some(Text::literal(text)));
        let _ = ent.set_custom_name_visible(host, true);
        let _ = ent.add_tag(host, "vl_fx_label");
        let id = ent.id();
        if ttl_ticks > 0 {
            st.floating_labels.push(FloatingLabel {
                entity_id: id,
                ttl_ticks,
                rise_per_tick,
            });
        }
        Some(id)
    }

    fn sync_3d_quest_marker(
        &self,
        host: &mut dyn ServerHost,
        player_ref: PlayerRef,
        st: &mut GameState,
    ) {
        if !st.world.world_built_ch1 {
            return;
        }
        let obj = active_quest_objective(st.solbrook_origin, &st.world);
        let target_pos = [obj.pos[0], obj.pos[1] + 2.35, obj.pos[2]];
        if st.last_quest_stage_marked == Some(obj.stage_id) && st.quest_marker_id.is_some() {
            // Gentle sparkle halo at active objective every 15 ticks
            if st.tick_counter % 15 == 0 {
                if let (Some(level), Some(pkeys)) = (player_ref.level(host), self.particles.get()) {
                    let opts = ParticleOptions::simple(pkeys.end_rod);
                    let _ = level.send_particles(host, &opts, None, target_pos, [0.35, 0.25, 0.35], 0.01, 2);
                }
            }
            return;
        }
        // Discard previous quest marker if any
        if let (Some(old_id), Some(level)) = (st.quest_marker_id.take(), player_ref.level(host)) {
            if let Some(entities) = level.all_entities(host) {
                if let Some(old_ent) = entities.into_iter().find(|e| e.id() == old_id) {
                    let _ = old_ent.discard(host);
                }
            }
        }
        let label = format!("§6§l[ ! ] {}", obj.target_name);
        st.quest_marker_id = self.spawn_floating_label(host, player_ref, target_pos, &label, 0, 0.0, st);
        st.last_quest_stage_marked = Some(obj.stage_id);
    }

    fn emit_guiding_wind(
        &self,
        host: &mut dyn ServerHost,
        player_ref: PlayerRef,
        st: &mut GameState,
    ) {
        let Some(level) = player_ref.level(host) else { return };
        let Some(pkeys) = self.particles.get() else { return };
        let ppos = player_ref.entity().position(host).unwrap_or(st.cached_player_pos);
        let obj = active_quest_objective(st.solbrook_origin, &st.world);
        let dx = obj.pos[0] - ppos[0];
        let dy = (obj.pos[1] + 1.0) - (ppos[1] + 1.1);
        let dz = obj.pos[2] - ppos[2];
        let dist = (dx * dx + dy * dy + dz * dz).sqrt().max(0.5);
        let trail_len = dist.min(18.0);
        let steps = 14usize;
        let gold_opts = ParticleOptions::simple(pkeys.end_rod);
        let cyan_opts = ParticleOptions::simple(pkeys.soul_flame);
        for i in 1..=steps {
            let t = (i as f64) / (steps as f64);
            let frac = (trail_len * t) / dist;
            let arc_y = (t * std::f64::consts::PI).sin() * 0.9;
            let px = ppos[0] + dx * frac;
            let py = ppos[1] + 1.0 + dy * frac + arc_y;
            let pz = ppos[2] + dz * frac;
            let opts = if i % 3 == 0 { &cyan_opts } else { &gold_opts };
            let _ = level.send_particles(host, opts, None, [px, py, pz], [0.06, 0.06, 0.06], 0.015, 2);
        }
        let _ = player_ref.play_sound(host, "minecraft:block.amethyst_cluster.chime", SoundSource::Ambient, 0.65, 1.35);
        st.toast_line = Some((
            format!("✦ Gió Dẫn Lối -> {} ({:.0}m)", obj.target_name, dist),
            65,
        ));
    }

    fn build_solbrook_if_needed(&self, host: &mut dyn ServerHost, player_ref: PlayerRef, st: &mut GameState) {
        if st.world.world_built_ch1 {
            return;
        }
        let Some(level) = player_ref.level(host) else {
            return;
        };
        let mut origin = st.solbrook_origin;
        for cx in ((origin[0] - 28) >> 4)..=((origin[0] + 48) >> 4) {
            for cz in ((origin[2] - 32) >> 4)..=((origin[2] + 64) >> 4) {
                let _ = level.load_chunk(host, [cx, cz]);
            }
        }
        let mut surface_y = origin[1];
        for y in (60..=210).rev() {
            if let Some(bs) = level.block_state(host, [origin[0], y, origin[2]]) {
                let id = bs.block().id(host);
                if !id.contains("air") && !id.contains("leaves") && !id.contains("log") && !id.contains("grass") && !id.contains("snow") {
                    surface_y = (y + 1).clamp(64, 175);
                    break;
                }
            }
        }
        origin[1] = surface_y;
        st.solbrook_origin = origin;
        st.player.last_shrine_pos = [origin[0], origin[1] - 4, origin[2] + 24];

        let blueprint = solbrook_ch1_blueprint(origin);
        let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::KNOWN_SHAPE;
        let mut placed = 0u32;
        for (pos, block_id) in blueprint {
            if let Some(bs) = host.block_state_id(block_id) {
                if level.set_block(host, pos, bs, flags).unwrap_or(false) {
                    placed += 1;
                }
            }
        }

        if placed == 0 {
            st.pending_solbrook_build = Some(15);
            return;
        }

        // Remove any duplicate older Vaeloria NPCs before spawning fresh ones
        if let Some(existing) = level.all_entities(host) {
            for e in existing {
                if let Some(tags) = e.tags(host) {
                    if tags.iter().any(|t| t.starts_with("vl_npc:") || t == "vl_fx_label") {
                        let _ = e.discard(host);
                    }
                }
            }
        }

        // Place player cleanly on Garrick's sunlit wooden porch facing straight at Chú Garrick (3.5 blocks ahead)!
        let _ = player_ref.entity().teleport_to(
            host,
            [origin[0] as f64 + 0.5, origin[1] as f64 + 0.2, origin[2] as f64 + 4.8],
            Some([0.0, 9.0]),
        );

        let loc = self.loc();
        let day_time = level.day_time(host).unwrap_or(1400);
        for npc in solbrook_npcs() {
            let p = npc.scheduled_target(origin, day_time, &st.world);
            let mob_kind = if npc.is_guard { "minecraft:iron_golem" } else { "minecraft:villager" };
            if let Some(ent) = level.spawn_mob(
                host,
                mob_kind,
                [p[0] as f64 + 0.5, p[1] as f64 + 0.2, p[2] as f64 + 0.5],
                SpawnReason::Command,
            ) {
                let label = if npc.id == "garrick" {
                    format!("§6{} §e[{}]", loc.tr(npc.name_key), loc.tr(npc.role_key))
                } else if npc.id == "lyra" {
                    format!("§d{} §b[{}]", loc.tr(npc.name_key), loc.tr(npc.role_key))
                } else {
                    format!("{} [{}]", loc.tr(npc.name_key), loc.tr(npc.role_key))
                };
                let _ = ent.set_custom_name(host, Some(Text::literal(label)));
                let _ = ent.set_custom_name_visible(host, true);
                let _ = ent.set_invulnerable(host, true);
                let _ = ent.add_tag(host, &format!("vl_npc:{}", npc.id));
                if npc.id == "garrick" {
                    // Turn Chú Garrick to face the player on the porch!
                    let _ = ent.set_rotation(host, 180.0, 0.0);
                }
                if npc.id == "lyra" {
                    st.lyra_entity_id = Some(ent.id());
                }
            }
        }

        self.grant_starter_kit_if_needed(host, player_ref, st);

        st.world.world_built_ch1 = true;
        st.pending_solbrook_build = None;
        st.world.set_flag("GAME_STARTED", true);
        st.built_landmarks.insert("solbrook_valley".to_string());
        st.last_quest_stage_marked = None;
        self.sync_3d_quest_marker(host, player_ref, st);

        let _ = player_ref.title(host, Text::literal("§6Thung Lũng Solbrook"));
        let _ = player_ref.subtitle(host, Text::literal("§e[Chuột Phải] nói chuyện với Chú Garrick trước mặt"));
        let _ = player_ref.tell(
            host,
            Text::literal(format!(
                "§6✦ Chào mừng tới Thung Lũng Solbrook!§r ({} khối, 10 NPC, đã trang bị sẵn Đồ Tân Thủ)\n\
                 §e• [Chuột Phải]§r vào §6Chú Garrick§r ngay trước mặt để bắt đầu cốt truyện!\n\
                 §e• [H]§r Sổ Tay Lữ Khách | §e[V]§r Né Đòn | §e[Z]§r Vẽ Ấn Slow-Mo | §e[X]§r Gió Dẫn Lối | §e[C]§r Phóng To",
                placed
            )),
        );
    }

    fn travel_to_fixed_landmark(
        &self,
        host: &mut dyn ServerHost,
        player_ref: PlayerRef,
        st: &mut GameState,
        dest: &str,
    ) {
        if dest == "solbrook_valley" {
            let o = st.solbrook_origin;
            let _ = player_ref.entity().teleport_to(
                host,
                [o[0] as f64 + 0.5, o[1] as f64 + 0.2, o[2] as f64 + 4.8],
                Some([0.0, 9.0]),
            );
            st.toast_line = Some(("✦ Đã dịch chuyển về Thung Lũng Solbrook!".to_string(), 60));
            return;
        }
        let Some(base) = wayshrine_pos(dest) else { return };
        let Some(level) = player_ref.level(host) else { return };
        for cx in ((base[0] - 16) >> 4)..=((base[0] + 16) >> 4) {
            for cz in ((base[2] - 16) >> 4)..=((base[2] + 16) >> 4) {
                let _ = level.load_chunk(host, [cx, cz]);
            }
        }
        let mut sy = base[1];
        for y in (60..=210).rev() {
            if let Some(bs) = level.block_state(host, [base[0], y, base[2]]) {
                let id = bs.block().id(host);
                if !id.contains("air") && !id.contains("leaves") && !id.contains("log") && !id.contains("grass") && !id.contains("snow") {
                    sy = (y + 1).clamp(64, 175);
                    break;
                }
            }
        }
        let origin = [base[0], sy, base[2]];
        if !st.built_landmarks.contains(dest) {
            let bp = regional_landmark_blueprint(dest, origin);
            let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::KNOWN_SHAPE;
            for (pos, bid) in bp {
                if let Some(bs) = host.block_state_id(bid) {
                    let _ = level.set_block(host, pos, bs, flags);
                }
            }
            st.built_landmarks.insert(dest.to_string());
        }
        st.world.unlocked_wayshrines.insert(dest.to_string());
        st.player.last_shrine_pos = [origin[0], origin[1], origin[2] + 4];
        let _ = player_ref.entity().teleport_to(
            host,
            [origin[0] as f64 + 0.5, origin[1] as f64 + 0.2, origin[2] as f64 + 4.5],
            Some([180.0, 4.0]),
        );
        let _ = player_ref.play_sound(host, "minecraft:entity.enderman.teleport", SoundSource::Players, 0.7, 1.15);
        let _ = player_ref.title(host, Text::literal(format!("§b✦ Đền Trụ: {}", dest)));
        st.toast_line = Some((format!("✦ Đã tới địa danh cố định {} (Y={})!", dest, origin[1]), 70));
        self.save_to_player(host, player_ref, st);
    }

    fn execute_dialogue_choice(
        &self,
        host: &mut dyn ServerHost,
        player_ref: PlayerRef,
        st: &mut GameState,
        idx: usize,
    ) {
        let loc = self.loc();
        let current_node = match &st.active_screen {
            ActiveScreen::Dialogue(n) => Some(n.clone()),
            _ => None,
        };
        let Some(node) = current_node else { return };
        let Some(choice) = node.choices.get(idx).cloned() else { return };

        for b in choice.aptitude_bias {
            st.trial_biases.push(*b);
        }
        // Special interactive NPC utility tags
        if choice.tag == "heal" {
            st.player.hp = st.player.stats.max_hp();
            st.player.stamina = st.player.stats.max_stamina();
            st.player.mana = st.player.stats.max_mana();
            let _ = player_ref.play_sound(host, "minecraft:entity.player.levelup", SoundSource::Players, 0.7, 1.2);
            st.toast_line = Some(("✦ Trưởng Làng Maren ban phúc: Hồi đầy Sinh/Thể/Ma Lực!".to_string(), 75));
        } else if choice.tag == "potion" {
            if let Some(stack) = make_named_stack(
                host,
                "minecraft:honey_bottle",
                2,
                "§aThảo Dược Sương Mai Elara",
                &["§7Dược sư Elara tặng riêng cho dân làng Solbrook"],
                None,
                None,
            ) {
                let _ = player_ref.give_stack(host, stack);
            }
            st.toast_line = Some(("✦ Đã nhận 2 Bình Thảo Dược Sương Mai từ cô Elara!".to_string(), 75));
        }

        if let Some(flag) = choice.set_flag {
            st.world.set_flag(flag, true);
            if flag == "Q01_AptitudeAwakened" {
                let biases = st.trial_biases.clone();
                st.player.apply_stele_trial(&biases);
                st.world.set_flag("Q01_SolbrookIncident", true);
                let _ = player_ref.title(host, Text::literal("§bThiên Phú Thức Tỉnh!"));
                let _ = player_ref.subtitle(host, Text::literal("§cKhói Tĩnh Miên bốc lên từ Quảng Trường..."));
            }
            if flag == "COMPANION_LYRA_JOINED" {
                st.player.active_companion = Some("lyra".to_string());
                st.toast_line = Some(("★ Đồng hành Lyra đã gia nhập và sẽ đi theo bảo vệ bạn!".to_string(), 85));
            }
        }
        if let Some((comp, delta)) = choice.bond_delta {
            let new_bond = add_companion_bond(&mut st.player, comp, delta);
            st.toast_line = Some((format!("♥ Gắn kết với {} đạt Cấp {}/10!", comp, new_bond), 65));
        }

        if let Some(next_id) = choice.next_node {
            if let Some(next_node) = build_dialogue_node(node.dialogue_id, next_id, loc, &st.world) {
                st.player.push_dialogue_history(&next_node.speaker, &next_node.text);
                st.active_screen = ActiveScreen::Dialogue(next_node);
            }
        } else if let Some(ui) = choice.open_ui {
            st.active_screen = match ui {
                "modular_forge" => ActiveScreen::ModularForge,
                "aptitude_loom" => ActiveScreen::Journal(JournalTab::Aptitude),
                "journal_relics" => ActiveScreen::Journal(JournalTab::Relics),
                "journal_codex" => ActiveScreen::Journal(JournalTab::Codex),
                "bounty_board" => ActiveScreen::BountyBoard,
                "van_an_game" => ActiveScreen::VanAnCardGame(VanAnMatch::new_vs_bram()),
                "shop_inn" => ActiveScreen::BountyBoard,
                _ => ActiveScreen::None,
            };
        } else {
            st.active_screen = ActiveScreen::None;
        }
        self.sync_3d_quest_marker(host, player_ref, st);
        self.save_to_player(host, player_ref, st);
    }

    fn spawn_boss_vaelen(&self, host: &mut dyn ServerHost, player_ref: PlayerRef, st: &mut GameState) {
        Self::create_checkpoint(st, "Trước cửa Boss Vaelen");
        if let Some(level) = player_ref.level(host) {
            let boss_pos = [
                st.solbrook_origin[0] as f64 + 8.5,
                41.0,
                st.solbrook_origin[2] as f64 + 46.5,
            ];
            let _ = player_ref.entity().teleport_to(
                host,
                [st.solbrook_origin[0] as f64 + 8.5, 40.2, st.solbrook_origin[2] as f64 + 38.5],
                Some([0.0, 6.0]),
            );
            if let Some(ent) = level.spawn_mob(host, "minecraft:vindicator", boss_pos, SpawnReason::Command) {
                let _ = ent.set_custom_name(host, Some(Text::literal("§cĐội Trưởng Vaelen — Hội Tịch Mạch")));
                let _ = ent.set_custom_name_visible(host, true);
                let _ = ent.add_tag(host, "vl_boss:vaelen");
                st.boss_vaelen.start(ent.id());
                if let Ok(Some(bar)) = host.create_boss_bar("vaeloria:vaelen", Text::literal("§cĐội Trưởng Vaelen — Phase 1")) {
                    let _ = bar.set_color(host, BossBarColor::Red);
                    let _ = bar.set_overlay(host, BossBarOverlay::Notched10);
                    let _ = bar.set_max(host, st.boss_vaelen.max_hp as i32);
                    let _ = bar.set_value(host, st.boss_vaelen.hp as i32);
                    let _ = bar.add_player(host, player_ref);
                }
                let _ = player_ref.title(host, Text::literal("§cĐỘI TRƯỞNG VAELEN"));
                let _ = player_ref.subtitle(host, Text::literal("§7Hội Tịch Mạch • Auto-Save Đã Lưu"));
            }
        }
    }

    fn execute_sigil_cast(
        &self,
        host: &mut dyn ServerHost,
        player_ref: PlayerRef,
        st: &mut GameState,
        pattern: &str,
        tail: TailGesture,
    ) {
        let loc = self.loc();
        let chars: Vec<char> = pattern.to_uppercase().chars().collect();
        let nodes = if chars.len() >= 3 {
            combo_keys_to_nodes([chars[0], chars[1], chars[2]])
        } else {
            vec![0, 2, 3, 5]
        };
        let overdrive = st.player.overdrive >= 80.0;
        let relic_bonus = if st.player.equipped_relics.contains("relic_skyweave_shard") { 1.08 } else { 1.0 };
        match evaluate_air_sigil(&nodes, tail, &st.player, overdrive) {
            SigilOutcome::CleanSpell { sigil_id, branch, form, power_mult, mana_cost, .. } => {
                if st.player.mana >= mana_cost {
                    st.player.mana -= mana_cost;
                    let nm = st.player.gain_branch_mastery(branch, 22.0);
                    st.toast_line = Some((
                        format!("✦ Vẽ Ấn: {} ({:.0}% Uy Lực)", form, power_mult * relic_bonus * 100.0),
                        60,
                    ));
                    let _ = player_ref.play_sound(host, "minecraft:entity.experience_orb.pickup", SoundSource::Players, 0.7, 1.4);
                    // Emit Aether cast burst particles right in front of the player!
                    if let (Some(level), Some(pkeys), Some(ppos)) =
                        (player_ref.level(host), self.particles.get(), player_ref.entity().position(host))
                    {
                        let opts = ParticleOptions::simple(pkeys.soul_flame);
                        let _ = level.send_particles(host, &opts, None, [ppos[0], ppos[1] + 1.4, ppos[2]], [0.6, 0.4, 0.6], 0.05, 16);
                    }
                    let _ = player_ref.tell(
                        host,
                        Text::literal(format!(
                            "§b[Vẽ Ấn Thành Công]§r {} -> §e{}§r (Uy lực {:.0}%, -{:.0} MP)",
                            sigil_id, form, power_mult * relic_bonus * 100.0, mana_cost
                        )),
                    );
                    if let Some(nm_msg) = nm {
                        let _ = player_ref.title(host, Text::literal(format!("§5{}", nm_msg)));
                    }
                    if form == "mat_tam_mach_secret_pulse" {
                        let _ = player_ref.tell(
                            host,
                            Text::literal("§a[Mắt Tầm Mạch] Phát hiện Tường Nứt Bí Mật phía Đông Hầm Mộ Giếng Sâu!"),
                        );
                    } else if form == "thinh_vong_memory_echo" {
                        if let Some((title, body, _)) = trigger_memory_echo("echo_deepwell_01", &mut st.player, &mut st.world, loc) {
                            let _ = player_ref.tell(host, Text::literal(format!("§d[Bóng Ma Ký Ức 3D — {}]§r {}", title, body)));
                        }
                    }
                } else {
                    st.toast_line = Some(("Không đủ Ma Lực để kết Ấn!".to_string(), 45));
                }
            }
            SigilOutcome::WildResonance { name_key, aoe_radius, damage_mult, self_recoil_pct, .. } => {
                let recoil = st.player.stats.max_hp() * self_recoil_pct;
                st.player.hp = (st.player.hp - recoil).max(1.0);
                st.toast_line = Some((
                    format!("★ {} (×{:.2} Sát thương, -{:.0} HP phản chấn)!", loc.tr(name_key), damage_mult, recoil),
                    70,
                ));
                let _ = player_ref.tell(
                    host,
                    Text::literal(format!(
                        "§d[{}]§r Sóng hỗn loạn bán kính {:.1}m (×{:.2} sát thương, phản chấn -{:.0} HP)!",
                        loc.tr(name_key), aoe_radius, damage_mult, recoil
                    )),
                );
            }
            SigilOutcome::Fizzle => {
                st.toast_line = Some(("Nét Ấn chưa đủ điểm kết nối!".to_string(), 40));
            }
        }
        st.combat.air_sigil_open = false;
        self.save_to_player(host, player_ref, st);
    }

    fn process_pending_actions(&self, host: &mut dyn ServerHost, player_ref: PlayerRef, st: &mut GameState) {
        if st.pending_actions.is_empty() {
            return;
        }
        let actions: Vec<PendingServerAction> = st.pending_actions.drain(..).collect();
        let loc = self.loc();
        for act in actions {
            match act {
                PendingServerAction::DialogueChoose(idx) => {
                    self.execute_dialogue_choice(host, player_ref, st, idx);
                }
                PendingServerAction::StartTrial => {
                    if let Some(node) = build_dialogue_node("dlg_aptitude_stele", "q1", loc, &st.world) {
                        st.trial_biases.clear();
                        st.active_screen = ActiveScreen::Dialogue(node);
                    }
                }
                PendingServerAction::AllocateStat(cs) => {
                    if st.player.stats.allocate(cs) {
                        st.player.hp = st.player.hp.min(st.player.stats.max_hp());
                        let _ = player_ref.play_sound(host, "minecraft:entity.experience_orb.pickup", SoundSource::Players, 0.5, 1.3);
                        st.toast_line = Some((format!("★ +1 điểm {:?}! (Còn {} điểm dư)", cs, st.player.stats.unspent_points), 50));
                        self.save_to_player(host, player_ref, st);
                    }
                }
                PendingServerAction::ToggleRelic(rid) => {
                    if st.player.equipped_relics.contains(&rid) {
                        st.player.equipped_relics.remove(&rid);
                        st.toast_line = Some(("Đã tháo Cổ Vật khỏi ô trang bị.".to_string(), 45));
                    } else {
                        st.player.equipped_relics.insert(rid);
                        let _ = player_ref.play_sound(host, "minecraft:item.armor.equip_gold", SoundSource::Players, 0.7, 1.1);
                        st.toast_line = Some(("✦ Đã đeo Cổ Vật Vaeloria!".to_string(), 55));
                    }
                    self.save_to_player(host, player_ref, st);
                }
                PendingServerAction::SetTransmog(set_id) => {
                    st.player.transmog_set = set_id.clone();
                    st.toast_line = Some((format!("✦ Đã đổi Ngoại Trang: {}", set_id), 55));
                    self.save_to_player(host, player_ref, st);
                }
                PendingServerAction::ForgePreset(idx) => {
                    if let Some(pr) = forge_presets().get(idx) {
                        if st.player.copper >= pr.cost_copper {
                            st.player.copper -= pr.cost_copper;
                            let gear = forge_modular_gear(pr.name, pr.form, pr.material, pr.stone);
                            let mc_item = if pr.form == "aether_staff" { "minecraft:blaze_rod" } else { "minecraft:diamond_sword" };
                            let lore_line = format!("§eBậc {} | +{:.0} ATK | Đá {}", gear.tier, gear.bonus_atk, gear.stone_id);
                            if let Some(stack) = make_named_stack(
                                host,
                                mc_item,
                                1,
                                &format!("§6✦ {}", pr.name),
                                &[&lore_line, "§7Rèn Lắp Ráp tại Lò Rèn Solbrook"],
                                Some(true),
                                None,
                            ) {
                                let _ = player_ref.give_stack(host, stack);
                            }
                            let _ = player_ref.play_sound(host, "minecraft:block.anvil.use", SoundSource::Blocks, 0.8, 1.1);
                            st.player.forged_gear.push(gear);
                            st.toast_line = Some((format!("★ Rèn thành công {} (đã bỏ vào túi đồ)!", pr.name), 75));
                            self.save_to_player(host, player_ref, st);
                        } else {
                            st.toast_line = Some((format!("Cần {} Đồng để rèn món này!", pr.cost_copper), 55));
                        }
                    }
                }
                PendingServerAction::VanAnPlay(idx) => {
                    let mut done_won: Option<bool> = None;
                    let mut line_msg = String::new();
                    if let ActiveScreen::VanAnCardGame(ref mut m) = st.active_screen {
                        done_won = m.play_card(idx);
                        line_msg = m.status_line.clone();
                    }
                    let _ = player_ref.play_sound(host, "minecraft:item.book.page_turn", SoundSource::Players, 0.8, 1.1);
                    if let Some(won) = done_won {
                        if won {
                            st.player.copper += 150;
                        }
                        st.toast_line = Some((format!("✦ Vân Ấn: {}", line_msg), 80));
                        st.active_screen = ActiveScreen::None;
                        self.save_to_player(host, player_ref, st);
                    }
                }
                PendingServerAction::TryLockpick(angle) => {
                    let (opened, closeness) = test_lockpick(angle, 95.0, st.player.stats.agi_pts);
                    if opened {
                        st.active_screen = ActiveScreen::None;
                        st.player.copper += 120;
                        let _ = player_ref.play_sound(host, "minecraft:block.chest.open", SoundSource::Blocks, 0.8, 1.2);
                        st.toast_line = Some(("★ BẺ KHÓA THÀNH CÔNG! (+120 Đồng từ Rương Mật!)".to_string(), 75));
                        self.save_to_player(host, player_ref, st);
                    } else {
                        let _ = player_ref.play_sound(host, "minecraft:block.iron_trapdoor.close", SoundSource::Blocks, 0.6, 1.4);
                        if let ActiveScreen::Lockpicking { ref mut pick_angle, ref mut picks_left, .. } = st.active_screen {
                            *pick_angle = angle;
                            *picks_left = picks_left.saturating_sub(1);
                        }
                        st.toast_line = Some((format!("Trượt chốt (Độ sát: {:.0}%) — dịch góc gần hơn!", closeness * 100.0), 50));
                    }
                }
                PendingServerAction::CastSigilPreset(pat, tail) => {
                    self.execute_sigil_cast(host, player_ref, st, pat, tail);
                }
                PendingServerAction::AcceptBounty(idx) => {
                    if let Some(b) = solbrook_bounties().get(idx) {
                        st.world.set_flag(b.flag, true);
                        let _ = player_ref.play_sound(host, "minecraft:item.book.page_turn", SoundSource::Players, 0.8, 1.0);
                        if b.id == "bounty_deepwell_boss" {
                            st.active_screen = ActiveScreen::None;
                            self.spawn_boss_vaelen(host, player_ref, st);
                        } else {
                            st.toast_line = Some((format!("✦ Đã nhận Ủy Thác: {} (+{} Đồng)", b.title, b.reward_copper), 75));
                        }
                        self.save_to_player(host, player_ref, st);
                    }
                }
                PendingServerAction::TriggerGuidingWind => {
                    self.emit_guiding_wind(host, player_ref, st);
                }
                PendingServerAction::RecruitLyra => {
                    st.world.set_flag("COMPANION_LYRA_JOINED", true);
                    st.player.active_companion = Some("lyra".to_string());
                    st.toast_line = Some(("★ Lyra đã gia nhập đội hình và đi theo bạn!".to_string(), 75));
                    self.save_to_player(host, player_ref, st);
                }
                PendingServerAction::FastTravel(dest) => {
                    self.travel_to_fixed_landmark(host, player_ref, st, dest);
                }
                PendingServerAction::SaveNow => {
                    self.save_to_player(host, player_ref, st);
                }
            }
        }
    }

    fn handle_vl_command(
        &self,
        host: &mut dyn ServerHost,
        player_ref: PlayerRef,
        args: &[String],
    ) {
        let loc = self.loc();
        let mut guard = self.state.lock().unwrap();
        let st = &mut *guard;
        let sub = args.first().map(String::as_str).unwrap_or("help");

        match sub {
            "setup" | "start" => {
                let origin = st.solbrook_origin;
                let _ = player_ref.entity().teleport_to(
                    host,
                    [origin[0] as f64 + 0.5, origin[1] as f64 + 14.0, origin[2] as f64 + 4.8],
                    Some([0.0, 9.0]),
                );
                st.world.world_built_ch1 = false;
                st.pending_solbrook_build = Some(10);
                self.save_to_player(host, player_ref, st);
            }
            "quest" | "j" | "h" => {
                st.active_screen = ActiveScreen::Journal(JournalTab::Quests);
                for line in format_quest_log(&st.world, loc) {
                    let _ = player_ref.tell(host, Text::literal(line));
                }
            }
            "aptitude" | "k" => {
                st.active_screen = ActiveScreen::Journal(JournalTab::Aptitude);
                for line in format_aptitude_summary(&st.player, loc) {
                    let _ = player_ref.tell(host, Text::literal(line));
                }
            }
            "relics" => {
                st.active_screen = ActiveScreen::Journal(JournalTab::Relics);
            }
            "bounty" => {
                st.active_screen = ActiveScreen::BountyBoard;
            }
            "wind" | "guide" => {
                self.emit_guiding_wind(host, player_ref, st);
            }
            "stat" => {
                if let Some(s) = args.get(1).map(String::as_str) {
                    let target = match s {
                        "str" => Some(CoreStat::Str),
                        "agi" => Some(CoreStat::Agi),
                        "int" => Some(CoreStat::Int),
                        "vit" => Some(CoreStat::Vit),
                        "wil" => Some(CoreStat::Wil),
                        _ => None,
                    };
                    if let Some(cs) = target {
                        if st.player.stats.allocate(cs) {
                            let _ = player_ref.tell(host, Text::literal(format!("§aĐã cộng +1 điểm vào {:?}!", cs)));
                        } else {
                            let _ = player_ref.tell(host, Text::literal("§cBạn chưa có điểm chỉ số dư."));
                        }
                    }
                }
            }
            "trial" => {
                if let Some(node) = build_dialogue_node("dlg_aptitude_stele", "q1", loc, &st.world) {
                    st.trial_biases.clear();
                    st.active_screen = ActiveScreen::Dialogue(node.clone());
                    let _ = player_ref.tell(host, Text::literal(format!("§b[Phiến Đá Thử Mạch]§r {}", node.text)));
                }
            }
            "talk" => {
                let target = args.get(1).map(String::as_str).unwrap_or("garrick");
                let dlg_id = match target {
                    "garrick" => "dlg_garrick",
                    "lyra" => "dlg_lyra",
                    "bram" | "innkeeper_bram" => "dlg_bram",
                    "maren" | "elder_maren" => "dlg_elder_maren",
                    "elara" | "apothecary_elara" => "dlg_elara",
                    "tomas" | "miller_tomas" => "dlg_tomas",
                    "lin" | "merchant_lin" => "dlg_lin",
                    "cedric" | "guard_cedric" => "dlg_cedric",
                    "kaito" | "fisher_kaito" => "dlg_kaito",
                    "orin" | "wanderer_orin" => "dlg_orin",
                    "vaelen" => "dlg_vaelen_aftermath",
                    "stele" => "dlg_aptitude_stele",
                    other => other,
                };
                let start_node = if dlg_id == "dlg_aptitude_stele" { "q1" } else { "start" };
                if let Some(node) = build_dialogue_node(dlg_id, start_node, loc, &st.world) {
                    st.player.push_dialogue_history(&node.speaker, &node.text);
                    st.active_screen = ActiveScreen::Dialogue(node.clone());
                    let _ = player_ref.tell(host, Text::literal(format!("§6[{}]§r {}", node.speaker, node.text)));
                } else {
                    let _ = player_ref.tell(host, Text::literal("§cKhông tìm thấy hội thoại này."));
                }
            }
            "choose" => {
                let idx = args
                    .get(1)
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(1)
                    .saturating_sub(1);
                self.execute_dialogue_choice(host, player_ref, st, idx);
            }
            "dodge" => {
                let ok = st.combat.trigger_dodge(&mut st.player);
                let msg = if ok {
                    "§a[Né Đòn] Lướt nhanh! (0.25s Bất Tử)"
                } else {
                    "§cKhông đủ Thể lực để né đòn!"
                };
                let _ = player_ref.action_bar(host, Text::literal(msg));
            }
            "parry" => {
                st.combat.trigger_parry(&st.player);
                let _ = player_ref.action_bar(host, Text::literal("§e[Thế Đỡ Chuẩn] Canh nhịp phản kích phá Stagger!"));
            }
            "sigil" => {
                let pattern = args.get(1).map(String::as_str).unwrap_or("toggle");
                if pattern == "toggle" {
                    st.combat.air_sigil_open = !st.combat.air_sigil_open;
                    let state_str = if st.combat.air_sigil_open { "BẬT (Slow-Mo 30%)" } else { "TẮT" };
                    let _ = player_ref.action_bar(host, Text::literal(format!("§b[Vẽ Ấn Không Trung] {}", state_str)));
                } else {
                    let tail = match args.get(2).map(String::as_str).unwrap_or("forward") {
                        "circle" => TailGesture::Circle,
                        "down" => TailGesture::Down,
                        "up" => TailGesture::Up,
                        _ => TailGesture::Forward,
                    };
                    self.execute_sigil_cast(host, player_ref, st, pattern, tail);
                }
            }
            "forge" => {
                if args.len() <= 1 {
                    st.active_screen = ActiveScreen::ModularForge;
                } else {
                    let form = args.get(1).map(String::as_str).unwrap_or("willow_blade");
                    let mat = args.get(2).map(String::as_str).unwrap_or("solbrook_iron");
                    let stone = args.get(3).map(String::as_str).unwrap_or("still_dew");
                    let name = if args.len() > 4 { args[4..].join(" ") } else { "Kiếm Solbrook Của Ta".to_string() };
                    let gear = forge_modular_gear(&name, form, mat, stone);
                    if let Some(stack) = make_named_stack(
                        host,
                        "minecraft:diamond_sword",
                        1,
                        &format!("§6✦ {}", gear.custom_name),
                        &[&format!("§eBậc {} | +{:.0} ATK | Đá {}", gear.tier, gear.bonus_atk, gear.stone_id)],
                        Some(true),
                        None,
                    ) {
                        let _ = player_ref.give_stack(host, stack);
                    }
                    let _ = player_ref.tell(
                        host,
                        Text::literal(format!(
                            "§6[Rèn Lắp Ráp Thành Công]§r §e{}§r (Bậc {} | +{:.0} ATK | Đá {})",
                            gear.custom_name, gear.tier, gear.bonus_atk, gear.stone_id
                        )),
                    );
                    st.player.forged_gear.push(gear);
                    self.save_to_player(host, player_ref, st);
                }
            }
            "transmog" => {
                let set_id = args.get(1).map(String::as_str).unwrap_or("kazenori_mist_robe");
                if set_id == "hide_helmet" {
                    st.player.hide_helmet = !st.player.hide_helmet;
                    let _ = player_ref.tell(host, Text::literal(format!("§e[Ngoại Trang] Ẩn mũ: {}", st.player.hide_helmet)));
                } else {
                    st.player.transmog_set = set_id.to_string();
                    let _ = player_ref.tell(host, Text::literal(format!("§e[Ngoại Trang] Đã phủ bộ: {}", set_id)));
                }
                self.save_to_player(host, player_ref, st);
            }
            "vanan" => {
                if let Some(card_idx) = args.get(1).and_then(|s| s.parse::<usize>().ok()) {
                    if let ActiveScreen::VanAnCardGame(ref mut m) = st.active_screen {
                        if let Some(won) = m.play_card(card_idx.saturating_sub(1)) {
                            let status = m.status_line.clone();
                            if won {
                                st.player.copper += 150;
                            }
                            let _ = player_ref.tell(host, Text::literal(format!("§6[Vân Ấn]§r {}", status)));
                            st.active_screen = ActiveScreen::None;
                        } else {
                            let status = m.status_line.clone();
                            let _ = player_ref.tell(host, Text::literal(format!("§6[Vân Ấn]§r {}", status)));
                        }
                    }
                } else {
                    let m = VanAnMatch::new_vs_bram();
                    let _ = player_ref.tell(host, Text::literal(format!("§6[Vân Ấn vs {}]§r {}", m.opponent_name, m.status_line)));
                    st.active_screen = ActiveScreen::VanAnCardGame(m);
                }
            }
            "lockpick" => {
                let angle = args.get(1).and_then(|s| s.parse::<f32>().ok()).unwrap_or(90.0);
                let (opened, closeness) = test_lockpick(angle, 95.0, st.player.stats.agi_pts);
                if opened {
                    st.active_screen = ActiveScreen::None;
                    let _ = player_ref.tell(host, Text::literal("§a[Bẻ Khóa Thành Công!] Rương mật đã mở!"));
                } else {
                    st.active_screen = ActiveScreen::Lockpicking {
                        target_label: "Rương Mật Solbrook".to_string(),
                        sweet_spot: 95.0,
                        pick_angle: angle,
                        picks_left: 4,
                    };
                    let _ = player_ref.tell(host, Text::literal(format!("§e[Bẻ Khóa] Trượt chốt (Độ sát: {:.0}%). Thử góc gần hơn!", closeness * 100.0)));
                }
            }
            "paybounty" => {
                let pos = player_ref.entity().block_position(host).unwrap_or(st.solbrook_origin);
                let reg = region_at(pos[0], pos[2]);
                let owed = st.world.regional_bounties.get(reg.as_str()).copied().unwrap_or(0) as u64;
                if owed > 0 && st.player.copper >= owed {
                    st.player.copper -= owed;
                    st.world.clear_bounty(reg.as_str());
                    let _ = player_ref.tell(host, Text::literal(format!("§a[Nộp Phạt] Đã xóa truy nã tại {} (-{} Đồng).", reg.display_name(), owed)));
                } else {
                    let _ = player_ref.tell(host, Text::literal("§eKhông có truy nã hoặc chưa đủ tiền nộp phạt."));
                }
            }
            "checkpoint" => {
                if let Some(cp) = st.checkpoints.pop() {
                    st.world = cp.world;
                    st.player = cp.player;
                    let _ = player_ref.tell(host, Text::literal(format!("§a[Checkpoint] Đã khôi phục mốc lưu: {}", cp.label)));
                } else {
                    Self::create_checkpoint(st, "Lưu thủ công của người chơi");
                    let _ = player_ref.tell(host, Text::literal("§a[Checkpoint] Đã tạo mốc lưu thủ công an toàn!"));
                }
            }
            "squad" => {
                if let Some(level) = player_ref.level(host) {
                    let base = [st.solbrook_origin[0] as f64 + 8.5, 41.0, st.solbrook_origin[2] as f64 + 34.5];
                    let roles = [
                        (EnemyRole::Shieldbearer, "minecraft:zombie", "§cVệ Sĩ Khiên Tịch Mạch", [0.0, 0.0, 0.0]),
                        (EnemyRole::SigilArcher, "minecraft:skeleton", "§eCung Thủ Ấn", [3.0, 0.0, 2.0]),
                        (EnemyRole::LoomMender, "minecraft:witch", "§dPháp Sư Hồi Mạch", [-3.0, 0.0, 2.0]),
                        (EnemyRole::CrystalBomb, "minecraft:creeper", "§bẤn Nổ Pha Lê", [0.0, 0.0, -3.0]),
                    ];
                    for (_role, mob, name, off) in roles {
                        if let Some(e) = level.spawn_mob(host, mob, [base[0] + off[0], base[1], base[2] + off[2]], SpawnReason::Command) {
                            let _ = e.set_custom_name(host, Some(Text::literal(name)));
                            let _ = e.set_custom_name_visible(host, true);
                        }
                    }
                    let _ = player_ref.tell(host, Text::literal("§c[Đội Hình 4 Vai Trò] Đã triệu hồi tiểu đội Hội Tịch Mạch trong Hầm Mộ Giếng Sâu!"));
                }
            }
            "ngplus" => {
                st.player = st.player.start_new_game_plus();
                st.world = WorldPersistentState::default();
                let _ = player_ref.title(host, Text::literal(format!("§6NEW GAME+ (Vòng {})", st.player.ng_plus_cycle)));
                let _ = player_ref.subtitle(host, Text::literal("§eGiữ nguyên Vũ khí tự rèn, Ngoại Trang & Thẻ Vân Ấn!"));
                self.save_to_player(host, player_ref, st);
            }
            "crime" => {
                let pos = player_ref.entity().block_position(host).unwrap_or(st.solbrook_origin);
                let reg = region_at(pos[0], pos[2]);
                let bounty = report_crime(&mut st.world, reg.as_str(), 250);
                let _ = player_ref.tell(
                    host,
                    Text::literal(format!(
                        "§c[Truy Nã — {}]§r Mức thưởng hiện tại: {} Đồng.",
                        reg.display_name(), bounty
                    )),
                );
            }
            "jail" => {
                let pos = player_ref.entity().block_position(host).unwrap_or(st.solbrook_origin);
                let reg = region_at(pos[0], pos[2]);
                let p = reg.prison_pos();
                let _ = player_ref.entity().teleport_to(host, [p[0] as f64, p[1] as f64, p[2] as f64], None);
                let _ = player_ref.tell(host, Text::literal(format!("§c[Nhà Ngục {}]§r Tìm viên gạch nứt hoặc bẻ khóa để vượt ngục!", reg.display_name())));
            }
            "boss" => {
                self.spawn_boss_vaelen(host, player_ref, st);
            }
            "echo" => {
                let id = args.get(1).map(String::as_str).unwrap_or("echo_deepwell_01");
                if let Some((title, body, _vk)) = trigger_memory_echo(id, &mut st.player, &mut st.world, loc) {
                    let _ = player_ref.tell(host, Text::literal(format!("§d[Bóng Ma Ký Ức 3D — {}]§r\n{}", title, body)));
                    self.save_to_player(host, player_ref, st);
                }
            }
            "codex" | "l" => {
                st.active_screen = ActiveScreen::Journal(JournalTab::Codex);
            }
            "wayshrine" | "tp" => {
                let dest = args.get(1).map(String::as_str).unwrap_or("solbrook_valley");
                self.travel_to_fixed_landmark(host, player_ref, st, dest);
            }
            "unstuck" => {
                let p = st.player.last_shrine_pos;
                let _ = player_ref.entity().teleport_to(host, [p[0] as f64 + 0.5, p[1] as f64 + 1.0, p[2] as f64 + 0.5], None);
                let _ = player_ref.tell(host, Text::literal("§a[Unstuck] Đã đưa bạn an toàn về Đền Nghỉ gần nhất!"));
            }
            "debug" => {
                let action = args.get(1).map(String::as_str).unwrap_or("status");
                match action {
                    "flag" => {
                        if let Some(f) = args.get(2) {
                            st.world.set_flag(f, true);
                        }
                    }
                    "apt" => {
                        if let (Some(b), Some(g)) = (
                            args.get(2).and_then(|s| BranchId::from_str(s)),
                            args.get(3).and_then(|s| AptitudeGrade::from_str(s)),
                        ) {
                            st.player.aptitudes.insert(b, g);
                        }
                    }
                    "gold" => {
                        st.player.copper += 10_000;
                        let _ = player_ref.tell(host, Text::literal(format!("§7[Debug] Tiền: {}", st.player.format_currency())));
                    }
                    "xp" => {
                        let lv = st.player.stats.grant_xp(500);
                        let _ = player_ref.tell(host, Text::literal(format!("§7[Debug] +500 XP (+{} cấp -> Lv {})", lv, st.player.stats.level)));
                    }
                    "close" => {
                        st.active_screen = ActiveScreen::None;
                        st.combat.air_sigil_open = false;
                    }
                    _ => {
                        let (stage, _) = active_main_quest_stage(&st.world);
                        let _ = player_ref.tell(
                            host,
                            Text::literal(format!(
                                "§7[Status] Lv {} | Stage {} | Relics {} | Flags {} | Money {}",
                                st.player.stats.level,
                                stage,
                                st.player.equipped_relics.len(),
                                st.world.flags.len(),
                                st.player.format_currency()
                            )),
                        );
                    }
                }
                self.save_to_player(host, player_ref, st);
            }
            _ => {
                let _ = player_ref.tell(
                    host,
                    Text::literal(
                        "§6=== DƯ ÂM ĐẠI LỤC: VAELORIA (PHÍM TẮT KHÔNG TRÙNG) ===§r\n\
                         §e[H]§r Sổ Tay Lữ Khách (Nhiệm Vụ · Thiên Phú · Cổ Vật · Bách Khoa)\n\
                         §e[V]§r Né Đòn (0.25s Bất Tử) | §e[Z]§r Vẽ Ấn Slow-Mo | §e[X]§r Gió Dẫn Lối | §e[C]§r Phóng To\n\
                         §e[Chuột Phải]§r Nói chuyện NPC, bấm Đe Rèn, Bảng Ủy Thác, Phiến Đá hoặc cầm Sổ Tay!\n\
                         §7Lệnh phụ: /vl setup | /vl boss | /vl bounty | /vl forge | /vl vanan | /unstuck",
                    ),
                );
            }
        }
    }

    fn apply_ui_click_action(&self, st: &mut GameState, action: UiClickAction) {
        match action {
            UiClickAction::Close => {
                st.active_screen = ActiveScreen::None;
                st.combat.air_sigil_open = false;
            }
            UiClickAction::DialogueChoice(idx) => {
                st.pending_actions.push(PendingServerAction::DialogueChoose(idx));
            }
            UiClickAction::JournalTab(tab) => {
                st.active_screen = ActiveScreen::Journal(tab);
            }
            UiClickAction::AllocateStat(cs) => {
                st.pending_actions.push(PendingServerAction::AllocateStat(cs));
            }
            UiClickAction::ToggleRelic(idx) => {
                if let Some(r) = all_relics().get(idx) {
                    st.pending_actions.push(PendingServerAction::ToggleRelic(r.id.to_string()));
                }
            }
            UiClickAction::CycleTransmog => {
                let sets = [
                    "solbrook_traveler",
                    "kazenori_mist_robe",
                    "aurelia_white_cloak",
                    "qasir_amber_silk",
                    "skjold_frost_fur",
                ];
                let pos = sets.iter().position(|s| *s == st.player.transmog_set).unwrap_or(0);
                let next = sets[(pos + 1) % sets.len()];
                st.pending_actions.push(PendingServerAction::SetTransmog(next.to_string()));
            }
            UiClickAction::ForgePreset(idx) => {
                st.pending_actions.push(PendingServerAction::ForgePreset(idx));
            }
            UiClickAction::VanAnPlay(idx) => {
                st.pending_actions.push(PendingServerAction::VanAnPlay(idx));
            }
            UiClickAction::LockpickSetAngle(ang) => {
                if let ActiveScreen::Lockpicking { ref mut pick_angle, .. } = st.active_screen {
                    *pick_angle = ang.clamp(0.0, 180.0);
                }
            }
            UiClickAction::LockpickTest => {
                if let ActiveScreen::Lockpicking { pick_angle, .. } = st.active_screen {
                    st.pending_actions.push(PendingServerAction::TryLockpick(pick_angle));
                }
            }
            UiClickAction::SigilNode(n) => {
                let nb = n as u8;
                if st.sigil_clicked_nodes.last().copied() != Some(nb) {
                    st.sigil_clicked_nodes.push(nb);
                }
                if st.sigil_clicked_nodes.len() >= 3 {
                    let pat = match (st.sigil_clicked_nodes[0], st.sigil_clicked_nodes[1], st.sigil_clicked_nodes[2]) {
                        (0, 1, 2) | (0, 2, 3) => "ZXZ",
                        (1, 2, 3) | (1, 3, 4) => "XCX",
                        (2, 3, 4) | (3, 4, 5) => "CZC",
                        (0, 3, 5) | (5, 0, 1) => "ZCZ",
                        _ => "ZCX", // Wild Resonance!
                    };
                    st.sigil_clicked_nodes.clear();
                    st.pending_actions.push(PendingServerAction::CastSigilPreset(pat, TailGesture::Forward));
                }
            }
            UiClickAction::SigilCastPreset(idx) => {
                let (pat, tail) = match idx {
                    0 => ("ZXZ", TailGesture::Forward),
                    1 => ("XCX", TailGesture::Circle),
                    2 => ("CZC", TailGesture::Down),
                    3 => ("ZCZ", TailGesture::Up),
                    _ => ("ZCX", TailGesture::Circle),
                };
                st.sigil_clicked_nodes.clear();
                st.pending_actions.push(PendingServerAction::CastSigilPreset(pat, tail));
            }
            UiClickAction::AcceptBounty(idx) => {
                st.pending_actions.push(PendingServerAction::AcceptBounty(idx));
            }
            UiClickAction::RecruitLyra => {
                st.pending_actions.push(PendingServerAction::RecruitLyra);
            }
            UiClickAction::FastTravel(dest) => {
                st.active_screen = ActiveScreen::None;
                st.pending_actions.push(PendingServerAction::FastTravel(dest));
            }
        }
    }

    fn draw_interactive_modal(
        &self,
        draw: &mut dyn DrawContext,
        st: &mut GameState,
        mouse: [f32; 2],
    ) {
        let [sw, sh] = draw.size();
        let loc = self.loc();
        let mut buttons = Vec::new();

        let mx = mouse[0];
        let my = mouse[1];
        let hit = |r: [f32; 4]| mx >= r[0] && mx <= r[0] + r[2] && my >= r[1] && my <= r[1] + r[3];

        // Soft dark vignette behind modal so text pops effortlessly
        draw.fill([0.0, 0.0, sw, sh], 0x77090705);

        let draw_brass_panel = |d: &mut dyn DrawContext, x: f32, y: f32, w: f32, h: f32| {
            d.fill([x - 1.5, y - 1.5, w + 3.0, h + 3.0], COL_BRASS_GOLD);
            d.fill([x - 0.5, y - 0.5, w + 1.0, h + 1.0], COL_BRASS_DIM);
            d.fill_gradient([x, y, w, h], COL_PANEL_WARM, COL_PARCHMENT_DARK);
        };

        let push_btn = |btns: &mut Vec<ClickButton>, d: &mut dyn DrawContext, r: [f32; 4], label: &str, col: u32, act: UiClickAction, scale: f32| {
            let hovered = hit(r);
            let bg = if hovered { 0xBB564228 } else { 0x66342A1E };
            let border = if hovered { COL_BRASS_GOLD } else { COL_BRASS_DIM };
            d.fill([r[0] - 0.5, r[1] - 0.5, r[2] + 1.0, r[3] + 1.0], border);
            d.fill(r, bg);
            d.text_scaled(label, [r[0] + 5.0, r[1] + (r[3] - 7.0 * scale) * 0.5], if hovered { 0xFFFFFFFF } else { col }, true, scale);
            btns.push(ClickButton { rect: r, action: act });
        };

        // Air-Sigil Interactive Hexagram Modal ([Z])
        if st.combat.air_sigil_open {
            let bw = 320.0;
            let bh = 186.0;
            let bx = (sw - bw) * 0.5;
            let by = (sh - bh) * 0.5;
            draw_brass_panel(draw, bx, by, bw, bh);
            draw.text_scaled("✦ VẼ ẤN KHÔNG TRUNG (SLOW-MO 30%) ✦", [bx + 12.0, by + 8.0], COL_AETHER_CYAN, true, 0.80);
            push_btn(&mut buttons, draw, [bx + bw - 20.0, by + 5.0, 14.0, 13.0], "X", COL_HP_CRIMSON, UiClickAction::Close, 0.78);

            // Left side: Clickable 6-node Aether Hexagram
            let cx = bx + 78.0;
            let cy = by + 98.0;
            let r = 44.0;
            let mut pts = [[0.0f32; 2]; 6];
            for i in 0..6 {
                let ang = (i as f32 * 60.0 - 90.0).to_radians();
                pts[i] = [cx + r * ang.cos(), cy + r * ang.sin()];
            }
            for i in 0..6 {
                let p0 = pts[i];
                let p1 = pts[(i + 1) % 6];
                let dx = p1[0] - p0[0];
                let dy = p1[1] - p0[1];
                let len = (dx * dx + dy * dy).sqrt().max(1.0);
                let nx = -dy / len * 1.1;
                let ny = dx / len * 1.1;
                draw.quad([[p0[0] + nx, p0[1] + ny], [p1[0] + nx, p1[1] + ny], [p1[0] - nx, p1[1] - ny], [p0[0] - nx, p0[1] - ny]], 0xAA74C6F4);
            }
            for i in 0..6 {
                let [nx, ny] = pts[i];
                let node_rect = [nx - 8.0, ny - 8.0, 16.0, 16.0];
                let selected = st.sigil_clicked_nodes.contains(&(i as u8));
                let hovered = hit(node_rect);
                draw.fill([nx - 8.0, ny - 8.0, 16.0, 16.0], if selected || hovered { 0xFFFFFFFF } else { COL_BRASS_GOLD });
                draw.fill([nx - 6.0, ny - 6.0, 12.0, 12.0], if selected { COL_STEALTH_AMBER } else { COL_AETHER_CYAN });
                draw.text_scaled(&format!("{}", i), [nx - 2.5, ny - 3.5], 0xFF0E1420, false, 0.80);
                buttons.push(ClickButton { rect: node_rect, action: UiClickAction::SigilNode(i) });
            }
            draw.text_scaled(&format!("Nút đã nối: {}/3", st.sigil_clicked_nodes.len()), [bx + 42.0, by + 160.0], COL_TEXT_MUTED, true, 0.72);

            // Right side: 1-Click Quick Cast Spell Buttons (OR keys 1-5!)
            draw.text_scaled("Kết Ấn Nhanh (Click hoặc phím 1–5):", [bx + 150.0, by + 28.0], COL_BRASS_GOLD, true, 0.72);
            let presets = [
                "[1] Mũi Tên Aether (Công Pháp)",
                "[2] Khiên Kết Giới (Hộ Pháp)",
                "[3] Mắt Tầm Mạch (Soi Tường Ẩn)",
                "[4] Sương Lành Hồi Phục (Y Pháp)",
                "[5] ★ Dị Ấn Hỗn Loạn (Nổ AOE!)",
            ];
            for (i, label) in presets.iter().enumerate() {
                push_btn(
                    &mut buttons,
                    draw,
                    [bx + 150.0, by + 44.0 + (i as f32) * 23.0, 158.0, 18.0],
                    label,
                    if i == 4 { COL_STEALTH_AMBER } else { COL_TEXT_CREAM },
                    UiClickAction::SigilCastPreset(i),
                    0.70,
                );
            }
            st.last_buttons = buttons;
            return;
        }

        let screen_snapshot = st.active_screen.clone();
        match screen_snapshot {
            ActiveScreen::Dialogue(node) => {
                let bw = (sw * 0.62).clamp(320.0, 440.0);
                let text_lines = wrap_text(&node.text, 58);
                let bh = 46.0 + (text_lines.len() as f32) * 11.5 + (node.choices.len() as f32) * 20.0 + 18.0;
                let bx = (sw - bw) * 0.5;
                let by = (sh - bh) * 0.5 + 10.0;
                draw_brass_panel(draw, bx, by, bw, bh);
                draw.text(&format!("✦ {}", node.speaker), [bx + 12.0, by + 8.0], COL_BRASS_GOLD, true);
                push_btn(&mut buttons, draw, [bx + bw - 20.0, by + 5.0, 14.0, 13.0], "X", COL_HP_CRIMSON, UiClickAction::Close, 0.78);
                draw.fill([bx + 10.0, by + 22.0, bw - 20.0, 1.0], COL_BRASS_DIM);
                let mut cur_y = by + 28.0;
                for line in &text_lines {
                    draw.text_scaled(line, [bx + 12.0, cur_y], COL_TEXT_CREAM, true, 0.82);
                    cur_y += 11.5;
                }
                cur_y += 7.0;
                for (i, ch) in node.choices.iter().enumerate() {
                    push_btn(
                        &mut buttons,
                        draw,
                        [bx + 12.0, cur_y, bw - 24.0, 16.0],
                        &format!("[{}] {}", i + 1, ch.label),
                        COL_AETHER_CYAN,
                        UiClickAction::DialogueChoice(i),
                        0.76,
                    );
                    cur_y += 20.0;
                }
                draw.text_scaled("Click chuột hoặc bấm phím [1–4] • [ESC] để đóng", [bx + 12.0, by + bh - 12.0], COL_TEXT_MUTED, false, 0.68);
            }
            ActiveScreen::Journal(_) | ActiveScreen::QuestLog | ActiveScreen::AptitudeLoom | ActiveScreen::Codex => {
                let active_tab = match screen_snapshot {
                    ActiveScreen::Journal(t) => t,
                    ActiveScreen::AptitudeLoom => JournalTab::Aptitude,
                    ActiveScreen::Codex => JournalTab::Codex,
                    _ => JournalTab::Quests,
                };
                let bw = 432.0;
                let bh = 216.0;
                let bx = (sw - bw) * 0.5;
                let by = (sh - bh) * 0.5;
                draw_brass_panel(draw, bx, by, bw, bh);
                draw.text_scaled("✦ SỔ TAY LỮ KHÁCH VAELORIA", [bx + 10.0, by + 7.0], COL_BRASS_GOLD, true, 0.85);
                push_btn(&mut buttons, draw, [bx + bw - 20.0, by + 5.0, 14.0, 13.0], "X", COL_HP_CRIMSON, UiClickAction::Close, 0.78);

                // Top 4 clickable Tabs
                let tabs = [
                    (JournalTab::Quests, "[1] Nhiệm Vụ"),
                    (JournalTab::Aptitude, "[2] Thiên Phú"),
                    (JournalTab::Relics, "[3] Cổ Vật & Đồ"),
                    (JournalTab::Codex, "[4] Bách Khoa"),
                ];
                for (i, (t, label)) in tabs.iter().enumerate() {
                    let tr = [bx + 10.0 + (i as f32) * 102.0, by + 21.0, 98.0, 16.0];
                    let col = if *t == active_tab { COL_BRASS_GOLD } else { COL_TEXT_MUTED };
                    push_btn(&mut buttons, draw, tr, label, col, UiClickAction::JournalTab(*t), 0.74);
                }
                draw.fill([bx + 10.0, by + 40.0, bw - 20.0, 1.0], COL_BRASS_DIM);

                match active_tab {
                    JournalTab::Quests => {
                        let obj = active_quest_objective(st.solbrook_origin, &st.world);
                        draw.text_scaled(&format!("◆ Mục Tiêu Đang Chỉ Đường: {}", obj.target_name), [bx + 12.0, by + 46.0], COL_BRASS_GOLD, true, 0.78);
                        draw.text_scaled(&format!("  Hướng dẫn: {}", obj.action_hint), [bx + 12.0, by + 58.0], COL_AETHER_CYAN, true, 0.74);
                        let mut cy = by + 74.0;
                        for raw in format_quest_log(&st.world, loc).into_iter().skip(1) {
                            for wl in wrap_text(&raw, 64) {
                                if cy < by + bh - 34.0 {
                                    draw.text_scaled(&wl, [bx + 12.0, cy], COL_TEXT_CREAM, true, 0.72);
                                    cy += 11.0;
                                }
                            }
                        }
                        if st.player.active_companion.is_none() {
                            push_btn(
                                &mut buttons,
                                draw,
                                [bx + 12.0, by + bh - 26.0, 150.0, 15.0],
                                "★ Mời Lyra Đồng Hành",
                                COL_STAMINA_EMERALD,
                                UiClickAction::RecruitLyra,
                                0.68,
                            );
                        }
                        // Quick Wayshrine Fast-Travel buttons to Fixed Landmarks across Terralith 3.0!
                        let shrines = [
                            ("solbrook_valley", "Solbrook"),
                            ("kazenori_mist_town", "Kazenori"),
                            ("aurelia_white_citadel", "Aurelia"),
                            ("qasir_amber_port", "Qasir"),
                            ("skjold_hearth_fortress", "Skjold"),
                        ];
                        for (i, (sid, lbl)) in shrines.iter().enumerate() {
                            push_btn(
                                &mut buttons,
                                draw,
                                [bx + 168.0 + (i as f32) * 51.0, by + bh - 26.0, 48.0, 15.0],
                                lbl,
                                COL_AETHER_CYAN,
                                UiClickAction::FastTravel(sid),
                                0.62,
                            );
                        }
                    }
                    JournalTab::Aptitude => {
                        let lines = format_aptitude_summary(&st.player, loc);
                        for (i, line) in lines.iter().enumerate() {
                            draw.text_scaled(
                                line,
                                [bx + 10.0, by + 45.0 + (i as f32) * 13.0],
                                if i == 0 { COL_BRASS_GOLD } else if i == 1 { COL_AETHER_CYAN } else { COL_TEXT_CREAM },
                                true,
                                0.72,
                            );
                        }
                        if st.player.stats.unspent_points > 0 {
                            let stats_btns = [
                                (CoreStat::Str, "+STR"),
                                (CoreStat::Agi, "+AGI"),
                                (CoreStat::Int, "+INT"),
                                (CoreStat::Vit, "+VIT"),
                                (CoreStat::Wil, "+WIL"),
                            ];
                            for (i, (cs, lbl)) in stats_btns.iter().enumerate() {
                                push_btn(
                                    &mut buttons,
                                    draw,
                                    [bx + 10.0 + (i as f32) * 52.0, by + bh - 24.0, 48.0, 15.0],
                                    lbl,
                                    COL_STAMINA_EMERALD,
                                    UiClickAction::AllocateStat(*cs),
                                    0.72,
                                );
                            }
                        }
                        let ocx = bx + bw - 58.0;
                        let ocy = by + 132.0;
                        let orad = 38.0;
                        let mut opts = [[0.0f32; 2]; 8];
                        for (i, b) in BranchId::ALL.iter().enumerate() {
                            let ang = (i as f32 * 45.0 - 90.0).to_radians();
                            let scale = match st.player.aptitudes.get(b).copied().unwrap_or(AptitudeGrade::B) {
                                AptitudeGrade::S => 1.0,
                                AptitudeGrade::A => 0.78,
                                AptitudeGrade::B => 0.56,
                                AptitudeGrade::C => 0.36,
                            };
                            opts[i] = [ocx + orad * scale * ang.cos(), ocy + orad * scale * ang.sin()];
                            draw.fill([ocx + orad * ang.cos() - 1.5, ocy + orad * ang.sin() - 1.5, 3.0, 3.0], COL_BRASS_DIM);
                        }
                        for i in 0..8 {
                            draw.quad([[ocx, ocy], opts[i], opts[(i + 1) % 8], [ocx, ocy]], 0x6674C6F4);
                            draw.fill([opts[i][0] - 2.0, opts[i][1] - 2.0, 4.0, 4.0], COL_BRASS_GOLD);
                        }
                        draw.text_scaled("Bát Giác Thiên Phú", [ocx - 32.0, ocy + orad + 6.0], COL_BRASS_GOLD, true, 0.68);
                    }
                    JournalTab::Relics => {
                        draw.text_scaled("✦ Ô CỔ VẬT VAELORIA (Bấm chuột để Đeo / Tháo — thay thế Trinkets):", [bx + 12.0, by + 46.0], COL_BRASS_GOLD, true, 0.76);
                        for (i, r) in all_relics().iter().enumerate() {
                            let eq = st.player.equipped_relics.contains(r.id);
                            let tag = if eq { "[ĐANG ĐEO] " } else { "[Chưa đeo] " };
                            push_btn(
                                &mut buttons,
                                draw,
                                [bx + 12.0, by + 62.0 + (i as f32) * 26.0, bw - 24.0, 21.0],
                                &format!("{}{} — {}", tag, r.name, r.bonus),
                                if eq { COL_STAMINA_EMERALD } else { COL_TEXT_CREAM },
                                UiClickAction::ToggleRelic(i),
                                0.74,
                            );
                        }
                        draw.text_scaled(&format!("Ngoại Trang hiện tại: {}", st.player.transmog_set), [bx + 12.0, by + 150.0], COL_STEALTH_AMBER, true, 0.76);
                        push_btn(
                            &mut buttons,
                            draw,
                            [bx + 12.0, by + 166.0, 210.0, 18.0],
                            "✦ Đổi Bộ Ngoại Trang 5 Nền Văn Hóa",
                            COL_AETHER_CYAN,
                            UiClickAction::CycleTransmog,
                            0.74,
                        );
                    }
                    JournalTab::Codex => {
                        draw.text_scaled(&format!("• Bóng Ma Ký Ức 3D đã thu thập: {}/5", st.player.codex_unlocked.len()), [bx + 14.0, by + 50.0], COL_AETHER_CYAN, true, 0.80);
                        draw.text_scaled(&format!("• Tranh Phác Họa Cảnh Đẹp cùng Lyra: {}/5", st.player.sketches_unlocked.len()), [bx + 14.0, by + 68.0], COL_TEXT_CREAM, true, 0.80);
                        draw.text_scaled(&format!("• Bộ Thẻ Bài Vân Ấn: {} lá | Vũ Khí Tự Rèn: {} món", st.player.van_an_cards.len(), st.player.forged_gear.len()), [bx + 14.0, by + 86.0], COL_STEALTH_AMBER, true, 0.80);
                        draw.text_scaled("• Bảng Phím Nhanh (Không Trùng Phím Gốc):", [bx + 14.0, by + 112.0], COL_BRASS_GOLD, true, 0.78);
                        draw.text_scaled("  [H] Sổ Tay Lữ Khách | [V] Né Đòn | [Z] Vẽ Ấn Slow-Mo | [X] Gió Dẫn Lối | [C] Phóng To", [bx + 14.0, by + 128.0], COL_TEXT_CREAM, true, 0.72);
                        draw.text_scaled("  [Chuột Phải] Nói chuyện NPC · Đe Rèn · Bảng Ủy Thác · Phiến Đá Thử Mạch", [bx + 14.0, by + 142.0], COL_TEXT_MUTED, true, 0.72);
                    }
                }
                draw.text_scaled("[1–4] Chuyển Tab • Click trực tiếp • [H] hoặc [ESC] đóng", [bx + bw - 210.0, by + bh - 12.0], COL_TEXT_MUTED, false, 0.66);
            }
            ActiveScreen::ModularForge => {
                let bw = 400.0;
                let bh = 160.0;
                let bx = (sw - bw) * 0.5;
                let by = (sh - bh) * 0.5;
                draw_brass_panel(draw, bx, by, bw, bh);
                draw.text_scaled(&format!("✦ LÒ RÈN LẮP RÁP SOLBROOK • Tiền: {}", st.player.format_currency()), [bx + 10.0, by + 8.0], COL_BRASS_GOLD, true, 0.80);
                push_btn(&mut buttons, draw, [bx + bw - 20.0, by + 5.0, 14.0, 13.0], "X", COL_HP_CRIMSON, UiClickAction::Close, 0.78);
                draw.fill([bx + 10.0, by + 22.0, bw - 20.0, 1.0], COL_BRASS_DIM);
                for (i, pr) in forge_presets().iter().enumerate() {
                    push_btn(
                        &mut buttons,
                        draw,
                        [bx + 12.0, by + 32.0 + (i as f32) * 34.0, bw - 24.0, 26.0],
                        &format!("[{}] {} ({} Đồng) — {}", i + 1, pr.name, pr.cost_copper, pr.desc),
                        COL_STEALTH_AMBER,
                        UiClickAction::ForgePreset(i),
                        0.72,
                    );
                }
                draw.text_scaled("Click hoặc bấm [1–3] để rèn thẳng vào túi đồ! • [ESC] đóng", [bx + 12.0, by + bh - 14.0], COL_TEXT_MUTED, false, 0.68);
            }
            ActiveScreen::BountyBoard => {
                let bw = 420.0;
                let bh = 178.0;
                let bx = (sw - bw) * 0.5;
                let by = (sh - bh) * 0.5;
                draw_brass_panel(draw, bx, by, bw, bh);
                draw.text_scaled("✦ BẢNG ỦY THÁC QUẢNG TRƯỜNG SOLBROOK", [bx + 10.0, by + 8.0], COL_BRASS_GOLD, true, 0.82);
                push_btn(&mut buttons, draw, [bx + bw - 20.0, by + 5.0, 14.0, 13.0], "X", COL_HP_CRIMSON, UiClickAction::Close, 0.78);
                draw.fill([bx + 10.0, by + 22.0, bw - 20.0, 1.0], COL_BRASS_DIM);
                for (i, b) in solbrook_bounties().iter().enumerate() {
                    let accepted = st.world.has_flag(b.flag);
                    let status = if accepted { "[ĐÃ NHẬN] " } else { "[Nhận] " };
                    let r = [bx + 12.0, by + 30.0 + (i as f32) * 40.0, bw - 24.0, 33.0];
                    let hovered = hit(r);
                    draw.fill([r[0] - 0.5, r[1] - 0.5, r[2] + 1.0, r[3] + 1.0], if hovered { COL_BRASS_GOLD } else { COL_BRASS_DIM });
                    draw.fill(r, if hovered { 0xBB564228 } else { 0x66342A1E });
                    draw.text_scaled(
                        &format!("{}{} (+{} Đồng)", status, b.title, b.reward_copper),
                        [r[0] + 6.0, r[1] + 5.0],
                        if accepted { COL_STAMINA_EMERALD } else { COL_BRASS_GOLD },
                        true,
                        0.76,
                    );
                    draw.text_scaled(b.desc, [r[0] + 6.0, r[1] + 18.0], COL_TEXT_CREAM, true, 0.68);
                    buttons.push(ClickButton { rect: r, action: UiClickAction::AcceptBounty(i) });
                }
                draw.text_scaled("Click trực tiếp hoặc bấm [1–3] để nhận hợp đồng • [ESC] đóng", [bx + 12.0, by + bh - 14.0], COL_TEXT_MUTED, false, 0.68);
            }
            ActiveScreen::Lockpicking { target_label, pick_angle, picks_left, .. } => {
                let bw = 340.0;
                let bh = 114.0;
                let bx = (sw - bw) * 0.5;
                let by = (sh - bh) * 0.5;
                draw_brass_panel(draw, bx, by, bw, bh);
                draw.text_scaled(&format!("✦ BẺ KHÓA: {} (Còn {} chốt)", target_label, picks_left), [bx + 10.0, by + 9.0], COL_BRASS_GOLD, true, 0.80);
                push_btn(&mut buttons, draw, [bx + bw - 20.0, by + 5.0, 14.0, 13.0], "X", COL_HP_CRIMSON, UiClickAction::Close, 0.78);
                let bar_x = bx + 20.0;
                let bar_w = bw - 40.0;
                draw.fill([bar_x, by + 38.0, bar_w, 14.0], 0xFF14110E);
                let marker = bar_x + ((pick_angle / 180.0).clamp(0.0, 1.0)) * bar_w;
                draw.fill([marker - 3.0, by + 35.0, 6.0, 20.0], COL_AETHER_CYAN);
                push_btn(&mut buttons, draw, [bx + 20.0, by + 64.0, 74.0, 18.0], "◀ Xoay Trái [A]", COL_TEXT_CREAM, UiClickAction::LockpickSetAngle(pick_angle - 10.0), 0.70);
                push_btn(&mut buttons, draw, [bx + 104.0, by + 64.0, 132.0, 18.0], &format!("★ Thử Chốt ({:.0}°) [Space]", pick_angle), COL_STAMINA_EMERALD, UiClickAction::LockpickTest, 0.72);
                push_btn(&mut buttons, draw, [bx + 246.0, by + 64.0, 74.0, 18.0], "Xoay Phải [D] ▶", COL_TEXT_CREAM, UiClickAction::LockpickSetAngle(pick_angle + 10.0), 0.70);
                draw.text_scaled("Dùng [A]/[D] hoặc Click xoay chốt, [Space] thử mở!", [bx + 20.0, by + 94.0], COL_TEXT_MUTED, false, 0.68);
            }
            ActiveScreen::VanAnCardGame(m) => {
                let bw = 396.0;
                let bh = 166.0;
                let bx = (sw - bw) * 0.5;
                let by = (sh - bh) * 0.5;
                draw_brass_panel(draw, bx, by, bw, bh);
                draw.text(&format!("✦ VÂN ẤN vs {} (Hiệp {})", m.opponent_name, m.round), [bx + 10.0, by + 8.0], COL_BRASS_GOLD, true);
                push_btn(&mut buttons, draw, [bx + bw - 20.0, by + 5.0, 14.0, 13.0], "X", COL_HP_CRIMSON, UiClickAction::Close, 0.78);
                draw.fill([bx + 10.0, by + 22.0, bw - 20.0, 1.0], COL_BRASS_DIM);
                draw.text_scaled(&format!("Điểm Bạn: {} (Thắng {}) | Đối Thủ: {} (Thắng {})", m.player_score, m.player_wins, m.opponent_score, m.opponent_wins), [bx + 12.0, by + 27.0], COL_AETHER_CYAN, true, 0.80);
                draw.text_scaled(&m.status_line, [bx + 12.0, by + 42.0], COL_TEXT_CREAM, true, 0.76);
                for (i, card) in m.player_hand.iter().enumerate() {
                    push_btn(
                        &mut buttons,
                        draw,
                        [bx + 12.0, by + 58.0 + (i as f32) * 21.0, bw - 24.0, 17.0],
                        &format!("[{}] {} — Lực {} ({})", i + 1, card.name, card.power, card.ability),
                        COL_STEALTH_AMBER,
                        UiClickAction::VanAnPlay(i),
                        0.76,
                    );
                }
                draw.text_scaled("Click thẻ bài hoặc bấm [1–4] để ra bài! • [ESC] đóng", [bx + 12.0, by + bh - 13.0], COL_TEXT_MUTED, false, 0.68);
            }
            _ => {}
        }
        st.last_buttons = buttons;
    }
}

#[mod_api::horizon_mod]
impl Hooks for VaeloriaMod {
    fn register(&self, reg: &mut dyn Registrar, _ctx: &RegistrationContext) {
        // Zero-conflict RPG hotkeys (never touches K shader toggle, L advancements, R recipe, G quick actions!)
        for (id, key, label) in [
            ("journal", "key.keyboard.h", "Vaeloria: Sổ Tay Lữ Khách (NV/Thiên Phú/Cổ Vật)"),
            ("dodge_roll", "key.keyboard.v", "Vaeloria: Né Đòn (Dodge Roll)"),
            ("air_sigil", "key.keyboard.z", "Vaeloria: Vẽ Ấn Không Trung (Slow-Mo)"),
            ("guiding_wind", "key.keyboard.x", "Vaeloria: Làn Gió Dẫn Lối (Chỉ Đường)"),
            ("focus_zoom", "key.keyboard.c", "Vaeloria: Tập Trung / Phóng To (Zoom)"),
        ] {
            reg.register_key_mapping(
                KeyRegistration::new(id, key)
                    .category("key.categories.vaeloria")
                    .label(label)
                    .context(KeyConflictContext::InGame),
            );
        }
        let end_rod = reg.particle_key("minecraft:end_rod");
        let soul_flame = reg.particle_key("minecraft:soul_fire_flame");
        let happy = reg.particle_key("minecraft:happy_villager");
        let _ = self.particles.set(ParticleKeys { end_rod, soul_flame, happy });
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new("vl [sub:string] [a:string] [b:string] [c:string] [d:string]"));
        event.commands.push(Command::new("vl [sub:string] [a:string] [b:string] [c:string]"));
        event.commands.push(Command::new("vl [sub:string] [a:string] [b:string]"));
        event.commands.push(Command::new("vl [sub:string] [a:string]"));
        event.commands.push(Command::new("vl [sub:string]"));
        event.commands.push(Command::new("vl"));
        event.commands.push(Command::new("unstuck"));
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let Some(player_ref) = event.command.player() else {
            return Flow::Continue;
        };
        let root = event.command.literals.first().map(String::as_str).unwrap_or("");
        if root == "unstuck" {
            self.handle_vl_command(host, player_ref, &["unstuck".to_string()]);
            event.cancelled = true;
            return Flow::Cancel;
        }
        if root != "vl" {
            return Flow::Continue;
        }
        let mut args = Vec::new();
        for arg in &event.command.arguments {
            if let CommandArgumentValue::String(s) = &arg.value {
                args.push(s.clone());
            }
        }
        self.handle_vl_command(host, player_ref, &args);
        event.cancelled = true;
        Flow::Cancel
    }

    fn player_login(&self, host: &mut dyn ServerHost, event: &mut PlayerLoginEvent<'_>) -> Flow {
        if let Some(player_ref) = host.players().player_by_name(event.name) {
            let mut guard = self.state.lock().unwrap();
            let st = &mut *guard;
            self.load_from_player(host, player_ref, st);
            // Auto-build & teleport directly into sunlit Thung Lũng Solbrook on ANY brand-new world!
            if !st.world.world_built_ch1 {
                let origin = st.solbrook_origin;
                let _ = player_ref.entity().teleport_to(
                    host,
                    [origin[0] as f64 + 0.5, origin[1] as f64 + 14.0, origin[2] as f64 + 4.8],
                    Some([0.0, 9.0]),
                );
                st.pending_solbrook_build = Some(10);
            } else {
                self.grant_starter_kit_if_needed(host, player_ref, st);
                st.last_quest_stage_marked = None;
                let _ = player_ref.tell(
                    host,
                    Text::literal(
                        "§6✦ Chào mừng trở lại Dư Âm Đại Lục: Vaeloria ✦§r\n\
                         §e[H]§r Sổ Tay Lữ Khách | §e[X]§r Làn Gió Dẫn Lối | §e[V]§r Né Đòn | §e[Z]§r Vẽ Ấn | §e[C]§r Phóng To",
                    ),
                );
            }
        }
        Flow::Continue
    }

    fn player_respawned(&self, host: &mut dyn ServerHost, event: &mut PlayerRespawnedEvent<'_>) {
        if let Some(player_ref) = host.players().player_by_name(event.name) {
            let mut guard = self.state.lock().unwrap();
            let st = &mut *guard;
            let lost = st.player.copper / 10;
            st.player.copper = st.player.copper.saturating_sub(lost);
            st.player.hp = st.player.stats.max_hp();
            st.player.stamina = st.player.stats.max_stamina();
            st.player.mana = st.player.stats.max_mana();
            let shrine = st.player.last_shrine_pos;
            let _ = player_ref.entity().teleport_to(
                host,
                [shrine[0] as f64 + 0.5, shrine[1] as f64 + 1.0, shrine[2] as f64 + 0.5],
                None,
            );
            let _ = player_ref.tell(
                host,
                Text::literal(format!(
                    "§e[Hồi Sinh Đền Nghỉ]§r Toàn bộ trang bị được giữ nguyên (-{} Đồng).",
                    lost
                )),
            );
            self.save_to_player(host, player_ref, st);
        }
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        let block_id = event.state.block().id(host);
        let st = self.state.lock().unwrap();
        match check_block_break(event.pos, &block_id, &st.world) {
            BlockRule::ProtectArchitecture => {
                if let Some(p) = host.players().acting_player() {
                    if !p.is_creative(host).unwrap_or(false) {
                        event.cancelled = true;
                        let _ = p.action_bar(
                            host,
                            Text::literal("§e[Bảo Vệ Kiến Trúc] Thị trấn & Hầm ngục cốt truyện không thể phá (trừ Tường Nứt Bí Mật)."),
                        );
                        return Flow::Cancel;
                    }
                }
            }
            BlockRule::AllowSecretBreak => {
                if let Some(p) = host.players().acting_player() {
                    let _ = p.tell(host, Text::literal("§a✦ Bạn vừa phá vỡ Tường Nứt Bí Mật! Hãy kiểm tra phía sau!"));
                }
            }
            BlockRule::AllowFreeBuild => {}
        }
        Flow::Continue
    }

    fn entity_interact_specific(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityInteractSpecificEvent<'_>,
    ) -> Flow {
        let Some(player_ref) = host.players().acting_player() else {
            return Flow::Continue;
        };
        let Some(level) = player_ref.level(host) else {
            return Flow::Continue;
        };
        if let Some(entities) = level.all_entities(host) {
            if let Some(target) = entities.into_iter().find(|e| e.id() as i32 == event.entity) {
                if let Some(tags) = target.tags(host) {
                    for t in tags {
                        if let Some(npc_id) = t.strip_prefix("vl_npc:") {
                            self.handle_vl_command(host, player_ref, &["talk".to_string(), npc_id.to_string()]);
                            event.cancelled = true;
                            return Flow::Cancel;
                        }
                    }
                }
            }
        }
        Flow::Continue
    }

    /// Direct Right-Click interaction on Sổ Tay Lữ Khách book, Anvil Forge, Bounty Board Lectern, or Moss Stele!
    fn interaction_key_mapping_triggered(
        &self,
        host: &mut dyn ClientHost,
        event: &mut InteractionKeyMappingTriggeredEvent,
    ) -> Flow {
        if event.key != InteractionKey::Use || host.current_screen().is_some() {
            return Flow::Continue;
        }
        // 1. Holding "Sổ Tay Lữ Khách" book -> open Unified Tabbed Journal!
        if let Some(held) = host.local_equipment(EquipmentSlot::MainHand) {
            if let Some(name) = held.display_name_plain(host) {
                if name.contains("Sổ Tay Lữ Khách") {
                    if let Ok(mut st) = self.state.try_lock() {
                        st.active_screen = ActiveScreen::Journal(JournalTab::Quests);
                        event.cancelled = true;
                        return Flow::Cancel;
                    }
                }
            }
        }
        // 2. Looking at interactive RPG stations (Anvil/Smithing -> Forge, Lectern -> Bounty Board, Lodestone/Amethyst -> Stele)
        if let Some(CrosshairTarget::Block { state, .. }) = host.crosshair_target() {
            let bid = state.block().id(host);
            if bid.contains("anvil") || bid.contains("smithing_table") {
                if let Ok(mut st) = self.state.try_lock() {
                    st.active_screen = ActiveScreen::ModularForge;
                    event.cancelled = true;
                    return Flow::Cancel;
                }
            } else if bid.contains("lectern") {
                if let Ok(mut st) = self.state.try_lock() {
                    st.active_screen = ActiveScreen::BountyBoard;
                    event.cancelled = true;
                    return Flow::Cancel;
                }
            } else if bid.contains("lodestone") || bid.contains("amethyst_block") {
                if let Ok(mut st) = self.state.try_lock() {
                    st.pending_actions.push(PendingServerAction::StartTrial);
                    event.cancelled = true;
                    return Flow::Cancel;
                }
            }
        }
        Flow::Continue
    }

    fn living_incoming_damage(
        &self,
        _host: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        let mut guard = self.state.lock().unwrap();
        let st = &mut *guard;
        if event.kind == "minecraft:player" {
            let armor_bonus = if st.player.equipped_relics.contains("relic_garrick_crest") { 0.85 } else { 1.0 };
            let (final_dmg, parried, _stagger) =
                st.combat.resolve_incoming_hit(event.container.original() * armor_bonus, &mut st.player, 12.0);
            if final_dmg <= 0.0 {
                event.cancelled = true;
                if parried {
                    st.toast_line = Some(("★ PARRY CHUẨN! (+15 Thể Lực & Phá Thế Kẻ Địch!)".to_string(), 50));
                }
                return Flow::Cancel;
            }
            event.container.set_new_damage(final_dmg);
        } else if st.boss_vaelen.active && st.boss_vaelen.entity_id == Some(event.entity as u32) {
            let mut atk = if st.player.active_sword_branch.is_sword() {
                st.player.stats.phys_atk(18.0)
            } else {
                st.player.stats.magic_atk(18.0)
            };
            if let Some(prev_elem) = st.entity_elements.insert(event.entity, Element::Fire) {
                if let Some((react, mult)) = check_elemental_reaction(prev_elem, Element::Fire) {
                    atk *= mult;
                    st.toast_line = Some((format!("✦ PHẢN ỨNG NGUYÊN TỐ: {:?} (×{:.2})!", react, mult), 45));
                }
            }
            let (_p2, broke, defeated) = st.boss_vaelen.apply_hit(atk, 16.0);
            if broke {
                st.toast_line = Some(("★ VỠ THANH THẾ VAELEN! (×1.6 Sát thương trong 3s!)".to_string(), 60));
            }
            if defeated {
                st.world.set_flag("Q01_VaelenDefeated", true);
                st.world.defeated_bosses.insert("vaelen".to_string());
                st.toast_line = Some(("✦ ĐỘI TRƯỞNG VAELEN GỤC NGÃ! Nói chuyện với hắn để quyết định.".to_string(), 100));
            }
        }
        Flow::Continue
    }

    /// Native 3D Floating Damage Numbers queue (replaces JeremySeq's Damage Indicators!)
    fn living_damage_post(
        &self,
        _host: &mut dyn LevelRandomHost,
        event: &mut LivingDamagePostEvent<'_>,
    ) {
        if event.kind == "minecraft:player" {
            return;
        }
        let dmg = event.container.new_damage().max(event.container.inflicted());
        if dmg > 0.2 {
            if let Ok(mut st) = self.state.try_lock() {
                let is_crit = dmg >= 9.0;
                st.pending_dmg_popups.push(PendingDamagePopup {
                    entity_id: event.entity,
                    amount: dmg,
                    is_crit,
                });
            }
        }
    }

    fn living_death(&self, host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) -> Flow {
        let mut st = self.state.lock().unwrap();
        if st.boss_vaelen.entity_id == Some(event.entity) {
            st.boss_vaelen.active = false;
            st.world.set_flag("Q01_VaelenDefeated", true);
            if let Some(bar) = host.boss_bar("vaeloria:vaelen") {
                let _ = bar.remove(host);
            }
            if let Some(player_ref) = host.players().server_players().into_iter().next() {
                let _ = player_ref.tell(
                    host,
                    Text::literal("§6[Chiến Thắng Boss Chương 1]§r Vaelen khuỵu gối buông kiếm. Gõ §e/vl talk vaelen§r để đối chất!"),
                );
            }
        } else if event.kind != "minecraft:player" && event.kind != "minecraft:armor_stand" {
            let gained = st.player.stats.grant_xp(35);
            st.player.copper += 28;
            let branch = st.player.active_sword_branch;
            let _ = st.player.gain_branch_mastery(branch, 12.0);
            if gained > 0 {
                st.toast_line = Some((format!("★ LÊN CẤP {}! (+3 Điểm Chỉ Số — Bấm [H] để cộng!)", st.player.stats.level), 85));
            }
        }
        Flow::Continue
    }

    fn player_fish(&self, host: &mut dyn ServerHost, event: &mut PlayerFishEvent<'_>) -> Flow {
        if let Some(player_ref) = host.players().player_by_name(event.name) {
            let pos = player_ref.entity().block_position(host).unwrap_or([520, 72, 480]);
            let reg = region_at(pos[0], pos[2]);
            let st = self.state.lock().unwrap();
            let (fish_name, _fish_id) = roll_regional_fish(reg, st.tick_counter as u64);
            let _ = player_ref.action_bar(
                host,
                Text::literal(format!("§b[Câu Cá Vùng Miền]§r Đặc sản {}: §e{}", reg.display_name(), fish_name)),
            );
        }
        Flow::Continue
    }

    fn player_tick_pre(&self, _side: HostSide, _event: &mut PlayerTickPreEvent) {}

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            return;
        }
        let loc = self.loc();
        let mut guard = self.state.lock().unwrap();
        let st = &mut *guard;
        st.tick_counter += 1;

        // Relic regen bonuses (Solbrook Lantern +20% Stamina, Skyweave Shard +25% Mana!)
        st.combat.tick(&mut st.player);
        if st.player.equipped_relics.contains("relic_solbrook_lantern") {
            st.player.stamina = (st.player.stamina + 0.14).min(st.player.stats.max_stamina());
        }
        if st.player.equipped_relics.contains("relic_skyweave_shard") {
            st.player.mana = (st.player.mana + 0.12).min(st.player.stats.max_mana());
        }

        let player_opt = host.players().server_players().into_iter().next();

        // Reliable first-tick auto-onboarding: works 100% on ANY fresh world even before player_login resolves!
        if !st.did_initial_world_sync {
            if let Some(player_ref) = player_opt {
                st.did_initial_world_sync = true;
                self.load_from_player(host, player_ref, st);
                if !st.world.world_built_ch1 && st.pending_solbrook_build.is_none() {
                    let origin = st.solbrook_origin;
                    let _ = player_ref.entity().teleport_to(
                        host,
                        [origin[0] as f64 + 0.5, origin[1] as f64 + 36.0, origin[2] as f64 + 4.8],
                        Some([0.0, 9.0]),
                    );
                    st.pending_solbrook_build = Some(10);
                } else {
                    self.grant_starter_kit_if_needed(host, player_ref, st);
                }
            }
        }

        if let Some(delay) = st.pending_solbrook_build {
            if delay > 0 {
                st.pending_solbrook_build = Some(delay - 1);
            } else if let Some(player_ref) = player_opt {
                self.build_solbrook_if_needed(host, player_ref, st);
                if st.world.world_built_ch1 {
                    self.save_to_player(host, player_ref, st);
                }
            }
        }

        if let Some(player_ref) = player_opt {
            self.process_pending_actions(host, player_ref, st);
            self.sync_3d_quest_marker(host, player_ref, st);

            // Spawn queued 3D Floating Damage Numbers!
            if !st.pending_dmg_popups.is_empty() {
                let popups: Vec<PendingDamagePopup> = st.pending_dmg_popups.drain(..).collect();
                if let Some(level) = player_ref.level(host) {
                    if let Some(entities) = level.all_entities(host) {
                        for p in popups {
                            if let Some(ent) = entities.iter().find(|e| e.id() as i32 == p.entity_id) {
                                if let Some(ep) = ent.position(host) {
                                    let txt = if p.is_crit {
                                        format!("§6§l★ -{:.0}!", p.amount * 4.0)
                                    } else {
                                        format!("§c-{:.0}", p.amount * 3.5)
                                    };
                                    let _ = self.spawn_floating_label(
                                        host,
                                        player_ref,
                                        [ep[0], ep[1] + 1.8, ep[2]],
                                        &txt,
                                        18,
                                        0.045,
                                        st,
                                    );
                                }
                            }
                        }
                    }
                }
            }

            // Animate & clean up 3D floating damage numbers and NPC speech bubbles
            if !st.floating_labels.is_empty() {
                if let Some(level) = player_ref.level(host) {
                    let all_ents = level.all_entities(host).unwrap_or_default();
                    let mut i = 0;
                    while i < st.floating_labels.len() {
                        st.floating_labels[i].ttl_ticks -= 1;
                        let eid = st.floating_labels[i].entity_id;
                        let rise = st.floating_labels[i].rise_per_tick;
                        if let Some(ent) = all_ents.iter().find(|e| e.id() == eid) {
                            if st.floating_labels[i].ttl_ticks <= 0 {
                                let _ = ent.discard(host);
                                st.floating_labels.remove(i);
                                continue;
                            } else if rise > 0.0 {
                                if let Some(pos) = ent.position(host) {
                                    let _ = ent.teleport_to(host, [pos[0], pos[1] + rise, pos[2]], None);
                                }
                            }
                        } else if st.floating_labels[i].ttl_ticks <= 0 {
                            st.floating_labels.remove(i);
                            continue;
                        }
                        i += 1;
                    }
                }
            }
        }

        if let Some((_, ref mut ttl)) = st.toast_line {
            if *ttl > 0 {
                *ttl -= 1;
            } else {
                st.toast_line = None;
            }
        }

        // Boss Vaelen telegraphed AI & BossBar sync
        if let Some(warn) = st.boss_vaelen.tick() {
            if !warn.is_empty() {
                for p in host.players().server_players() {
                    let _ = p.action_bar(host, Text::literal(format!("§c{}", warn)));
                }
            }
        }
        if st.boss_vaelen.active {
            if let Some(bar) = host.boss_bar("vaeloria:vaelen") {
                let _ = bar.set_value(host, st.boss_vaelen.hp as i32);
                let title = format!(
                    "§cĐội Trưởng Vaelen — Phase {} | Thanh Thế: {:.0}/100",
                    st.boss_vaelen.phase, st.boss_vaelen.stagger
                );
                let _ = bar.set_name(host, Text::literal(title));
            }
        }

        // Every 20 ticks (1s): Sub-zone banner, Companion Lyra Follower, Ambient NPC Bubbles, Village Bell, Echoes!
        if st.tick_counter % 20 == 0 {
            if let Some(player_ref) = player_opt {
                if let Some(ppos_f) = player_ref.entity().position(host) {
                    st.cached_player_pos = ppos_f;
                }
                if let Some(pos) = player_ref.entity().block_position(host) {
                    let reg = region_at(pos[0], pos[2]);
                    if let Some(sz) = subzone_at(pos) {
                        if st.last_subzone_id.as_deref() != Some(sz.id) {
                            st.last_subzone_id = Some(sz.id.to_string());
                            let mob_lv = clamped_mob_level(pos, st.player.stats.level);
                            let name = loc.tr(sz.name_key).to_string();
                            let danger = if mob_lv >= st.player.stats.level + 6 { " §c[☠ NGUY HIỂM]" } else { "" };
                            let sub = format!("Cấp vùng: Lv {}–{} (Mục tiêu Lv {}){}", sz.min_level, sz.max_level, mob_lv, danger);
                            let _ = player_ref.title(host, Text::literal(format!("§6{}", name)));
                            let _ = player_ref.subtitle(host, Text::literal(format!("§e{}", sub)));

                            let is_night = player_ref
                                .level(host)
                                .and_then(|lvl| lvl.day_time(host))
                                .map(|t| matches!(day_phase_from_ticks(t), vl_narrative::DayPhase::Night))
                                .unwrap_or(false);
                            let track = adaptive_music_track(sz.region, is_night, sz.protected_town, false, st.boss_vaelen.active);
                            if st.last_music_track != track {
                                st.last_music_track = track;
                                let _ = player_ref.play_sound(host, track, SoundSource::Music, 0.5, 1.0);
                            }

                            match sz.hazard {
                                ClimateHazard::BlizzardFrost | ClimateHazard::ExtremeBlizzard => {
                                    let _ = player_ref.tell(host, Text::literal("§b[Rào Cản Khí Hậu] Bão tuyết Skjold làm lạnh giá! Hãy dùng Súp Nóng hoặc Tục Pháp Điều Hòa."));
                                }
                                ClimateHazard::SandstormHeat | ClimateHazard::ScorchingSun => {
                                    let _ = player_ref.tell(host, Text::literal("§6[Rào Cản Khí Hậu] Nắng gắt sa mạc Qasir làm hao Thể lực nhanh hơn!"));
                                }
                                _ => {}
                            }

                            if let Some(comp) = st.player.active_companion.clone() {
                                if let Some(banter) = party_banter_for_region(&comp, reg) {
                                    let _ = player_ref.tell(host, Text::literal(format!("§d{}", banter)));
                                }
                            }
                        }
                    }

                    // Active Companion Lyra: follows player gently + lantern sparkles + periodic heal!
                    if st.player.active_companion.as_deref() == Some("lyra") {
                        if let (Some(level), Some(ppos)) = (player_ref.level(host), player_ref.entity().position(host)) {
                            if let Some(entities) = level.all_entities(host) {
                                let lyra_ent: Option<EntityRef> = entities.into_iter().find(|e| {
                                    st.lyra_entity_id == Some(e.id())
                                        || e.tags(host).map(|ts| ts.iter().any(|t| t == "vl_npc:lyra")).unwrap_or(false)
                                });
                                if let Some(lyra) = lyra_ent {
                                    st.lyra_entity_id = Some(lyra.id());
                                    if let Some(lpos) = lyra.position(host) {
                                        let dx = ppos[0] - lpos[0];
                                        let dy = ppos[1] - lpos[1];
                                        let dz = ppos[2] - lpos[2];
                                        let d2 = dx * dx + dy * dy + dz * dz;
                                        if d2 > 36.0 {
                                            // Gently step beside player
                                            let _ = lyra.teleport_to(host, [ppos[0] + 1.8, ppos[1] + 0.1, ppos[2] + 1.4], None);
                                        } else if d2 > 9.0 {
                                            let dist = d2.sqrt();
                                            let _ = lyra.move_self(host, [dx / dist * 0.85, 0.0, dz / dist * 0.85]);
                                        }
                                        if let Some(pkeys) = self.particles.get() {
                                            let opts = ParticleOptions::simple(pkeys.end_rod);
                                            let _ = level.send_particles(host, &opts, None, [lpos[0], lpos[1] + 1.5, lpos[2]], [0.2, 0.2, 0.2], 0.01, 1);
                                        }
                                    }
                                    if st.player.hp < st.player.stats.max_hp() * 0.75 && st.tick_counter % 100 == 0 {
                                        st.player.hp = (st.player.hp + 10.0).min(st.player.stats.max_hp());
                                        st.toast_line = Some(("♥ Lyra dùng Sương Đèn Lồng hồi +10 Sinh Lực cho bạn!".to_string(), 55));
                                    }
                                }
                            }
                        }
                    }

                    // Ambient NPC 3D Speech Bubbles when walking near a Solbrook villager (every ~7 seconds)
                    if st.tick_counter - st.last_ambient_chatter_tick >= 140 {
                        if let (Some(level), Some(ppos)) = (player_ref.level(host), player_ref.entity().position(host)) {
                            if let Some(entities) = level.all_entities(host) {
                                for ent in entities {
                                    if let Some(tags) = ent.tags(host) {
                                        if let Some(npc_id) = tags.iter().find_map(|t| t.strip_prefix("vl_npc:")) {
                                            if let Some(ep) = ent.position(host) {
                                                let d2 = (ep[0] - ppos[0]).powi(2) + (ep[2] - ppos[2]).powi(2);
                                                if d2 <= 30.0 {
                                                    let line = ambient_npc_chatter(npc_id, st.tick_counter as u64);
                                                    let _ = self.spawn_floating_label(
                                                        host,
                                                        player_ref,
                                                        [ep[0], ep[1] + 2.35, ep[2]],
                                                        &format!("§f\"{}\"", line),
                                                        70,
                                                        0.0,
                                                        st,
                                                    );
                                                    st.last_ambient_chatter_tick = st.tick_counter;
                                                    break;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Village Bell gentle chime at Dawn & Dusk!
                    if let Some(day_time) = player_ref.level(host).and_then(|l| l.day_time(host)) {
                        let t = day_time.rem_euclid(24_000);
                        let phase_tag = if t < 500 { Some(0u8) } else if (12_000..12_600).contains(&t) { Some(1u8) } else { None };
                        if phase_tag.is_some() && st.last_bell_phase != phase_tag {
                            st.last_bell_phase = phase_tag;
                            let _ = player_ref.play_sound(host, "minecraft:block.bell.use", SoundSource::Blocks, 0.7, 0.95);
                            st.toast_line = Some((
                                if phase_tag == Some(0) {
                                    "♪ Chuông Làng Solbrook ngân vang chào bình minh!".to_string()
                                } else {
                                    "♪ Chuông Chiều Solbrook vang lên — Đèn lồng quảng trường đã thắp sáng!".to_string()
                                },
                                80,
                            ));
                        }
                    }

                    // Encounter Director
                    let tick_now = st.tick_counter;
                    let mut world_tmp = st.world.clone();
                    if let Some(enc_msg) = st.encounters.try_roll_encounter(tick_now, reg, &mut world_tmp, loc) {
                        st.world = world_tmp;
                        let _ = player_ref.tell(host, Text::literal(format!("§e{}", enc_msg)));
                    }

                    // 5 3D Memory Echoes proximity inside Hầm Mộ Giếng Sâu
                    let anchor = [st.solbrook_origin[0] + 8, 40, st.solbrook_origin[2] + 27];
                    for echo in deepwell_memory_echoes() {
                        let ex = anchor[0] + echo.rel_pos[0];
                        let ey = anchor[1] + echo.rel_pos[1];
                        let ez = anchor[2] + echo.rel_pos[2];
                        let d2 = (pos[0] - ex).pow(2) + (pos[1] - ey).pow(2) + (pos[2] - ez).pow(2);
                        if d2 <= 9 && !st.player.codex_unlocked.contains(echo.id) {
                            let mut p_clone = st.player.clone();
                            let mut w_clone = st.world.clone();
                            if let Some((title, body, _vk)) = trigger_memory_echo(echo.id, &mut p_clone, &mut w_clone, loc) {
                                st.player = p_clone;
                                st.world = w_clone;
                                let _ = player_ref.play_sound(host, "minecraft:block.amethyst_cluster.chime", SoundSource::Ambient, 0.8, 1.1);
                                let _ = player_ref.tell(host, Text::literal(format!("§d✦ [Bóng Ma Ký Ức 3D — {}]§r\n§f{}", title, body)));
                            }
                        }
                    }
                }
            }
        }
    }

    fn tick_target_millis(&self, _host: &dyn ClientHost, event: &mut TickTargetMillisEvent) {
        if let Ok(st) = self.state.try_lock() {
            if st.combat.air_sigil_open {
                event.millis = st.combat.target_tick_millis();
            }
        }
    }

    /// Native Smooth RPG Zoom [C] (replaces Zoomify!)
    fn compute_fov(&self, _host: &dyn ClientHost, event: &mut ComputeFovEvent) {
        if let Ok(st) = self.state.try_lock() {
            if st.zoom_factor < 0.995 {
                event.degrees *= st.zoom_factor;
            }
        }
    }

    /// Native Smooth Reduced Hurt Camera (replaces BetterHurtCam!)
    fn hurt_camera(&self, _host: &dyn ClientHost, event: &mut HurtCameraEvent) -> Flow {
        event.strength *= 0.25;
        Flow::Continue
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        if let Ok(mut guard) = self.state.try_lock() {
            let st = &mut *guard;

            // Sync camera yaw + position for Skyrim Rotating Compass Bar
            if let Some(rot) = host.local_rotation() {
                st.cached_player_yaw = rot[0];
            }
            if let Some(lp) = host.local_player() {
                if let Some(p) = lp.entity().position(host) {
                    st.cached_player_pos = p;
                }
            }

            // Smooth Zoom interpolation while holding [C]
            let want_zoom = host.current_screen().is_none() && host.is_key_down("key.keyboard.c");
            let target_zoom = if want_zoom { 0.34 } else { 1.0 };
            st.zoom_factor += (target_zoom - st.zoom_factor) * 0.28;

            // Synchronize interactive Mouse-Clickable Mod Screen lifecycle!
            let wants_modal = !matches!(st.active_screen, ActiveScreen::None) || st.combat.air_sigil_open;
            let is_open = host.mod_screen() == Some(MOD_SCREEN_ID);
            if wants_modal && !is_open {
                if st.mod_screen_was_open {
                    // User closed our mod screen via ESC!
                    st.active_screen = ActiveScreen::None;
                    st.combat.air_sigil_open = false;
                    st.mod_screen_was_open = false;
                } else if host.current_screen().is_none() {
                    if host.mod_screen_open(MOD_SCREEN_ID) {
                        st.mod_screen_was_open = true;
                    }
                }
            } else if !wants_modal && is_open {
                host.mod_screen_close(MOD_SCREEN_ID);
                st.mod_screen_was_open = false;
            } else if !wants_modal {
                st.mod_screen_was_open = false;
            }

            // Edge-triggered zero-conflict RPG hotkeys when no vanilla menu is open
            if host.current_screen().is_none() {
                let keys = [
                    host.is_key_down("key.keyboard.h"),
                    host.is_key_down("key.keyboard.v"),
                    host.is_key_down("key.keyboard.z"),
                    host.is_key_down("key.keyboard.x"),
                    host.is_key_down("key.keyboard.c"),
                ];
                // [H]: Unified 4-Tab Sổ Tay Lữ Khách
                if keys[0] && !st.prev_keys[0] {
                    st.active_screen = ActiveScreen::Journal(JournalTab::Quests);
                }
                // [V]: Dodge Roll + Forward Dash Velocity!
                if keys[1] && !st.prev_keys[1] {
                    if st.combat.trigger_dodge(&mut st.player) {
                        let yaw_rad = st.cached_player_yaw.to_radians();
                        host.push_player([-yaw_rad.sin() * 0.65, 0.14, yaw_rad.cos() * 0.65]);
                        st.toast_line = Some(("✦ NÉ ĐÒN! (0.25s Bất Tử)".to_string(), 28));
                    } else {
                        st.toast_line = Some(("Hết Thể Lực để né đòn!".to_string(), 25));
                    }
                }
                // [Z]: Toggle Air-Sigil Weaving Slow-Mo 30%
                if keys[2] && !st.prev_keys[2] {
                    st.combat.air_sigil_open = !st.combat.air_sigil_open;
                    st.sigil_clicked_nodes.clear();
                }
                // [X]: Guiding Aether Wind trail toward current Quest Objective!
                if keys[3] && !st.prev_keys[3] {
                    st.pending_actions.push(PendingServerAction::TriggerGuidingWind);
                }
                st.prev_keys = keys;
            }
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(MOD_SCREEN_ID) || event.button != 0 {
            return Flow::Continue;
        }
        let [mx, my] = event.screen.mouse;
        if let Ok(mut guard) = self.state.try_lock() {
            let st = &mut *guard;
            let hit_act = st
                .last_buttons
                .iter()
                .rev()
                .find(|b| mx >= b.rect[0] && mx <= b.rect[0] + b.rect[2] && my >= b.rect[1] && my <= b.rect[1] + b.rect[3])
                .map(|b| b.action);
            if let Some(act) = hit_act {
                self.apply_ui_click_action(st, act);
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
        if host.mod_screen() != Some(MOD_SCREEN_ID) {
            return Flow::Continue;
        }
        if let Ok(mut guard) = self.state.try_lock() {
            let st = &mut *guard;
            match event.key {
                "key.keyboard.escape" | "key.keyboard.h" => {
                    st.active_screen = ActiveScreen::None;
                    st.combat.air_sigil_open = false;
                    event.cancelled = true;
                    return Flow::Cancel;
                }
                "key.keyboard.z" if st.combat.air_sigil_open => {
                    st.combat.air_sigil_open = false;
                    event.cancelled = true;
                    return Flow::Cancel;
                }
                "key.keyboard.1" | "key.keyboard.2" | "key.keyboard.3" | "key.keyboard.4" | "key.keyboard.5" => {
                    let idx = match event.key {
                        "key.keyboard.1" => 0,
                        "key.keyboard.2" => 1,
                        "key.keyboard.3" => 2,
                        "key.keyboard.4" => 3,
                        _ => 4,
                    };
                    if st.combat.air_sigil_open {
                        self.apply_ui_click_action(st, UiClickAction::SigilCastPreset(idx));
                    } else {
                        match st.active_screen {
                            ActiveScreen::Dialogue(_) => self.apply_ui_click_action(st, UiClickAction::DialogueChoice(idx)),
                            ActiveScreen::VanAnCardGame(_) => self.apply_ui_click_action(st, UiClickAction::VanAnPlay(idx)),
                            ActiveScreen::ModularForge => self.apply_ui_click_action(st, UiClickAction::ForgePreset(idx)),
                            ActiveScreen::BountyBoard => self.apply_ui_click_action(st, UiClickAction::AcceptBounty(idx)),
                            ActiveScreen::Journal(_) | ActiveScreen::QuestLog | ActiveScreen::AptitudeLoom | ActiveScreen::Codex => {
                                let t = match idx {
                                    0 => JournalTab::Quests,
                                    1 => JournalTab::Aptitude,
                                    2 => JournalTab::Relics,
                                    _ => JournalTab::Codex,
                                };
                                self.apply_ui_click_action(st, UiClickAction::JournalTab(t));
                            }
                            _ => {}
                        }
                    }
                    event.cancelled = true;
                    return Flow::Cancel;
                }
                "key.keyboard.tab" => {
                    let next = match st.active_screen {
                        ActiveScreen::Journal(JournalTab::Quests) | ActiveScreen::QuestLog => Some(JournalTab::Aptitude),
                        ActiveScreen::Journal(JournalTab::Aptitude) | ActiveScreen::AptitudeLoom => Some(JournalTab::Relics),
                        ActiveScreen::Journal(JournalTab::Relics) => Some(JournalTab::Codex),
                        ActiveScreen::Journal(JournalTab::Codex) | ActiveScreen::Codex => Some(JournalTab::Quests),
                        _ => None,
                    };
                    if let Some(t) = next {
                        st.active_screen = ActiveScreen::Journal(t);
                        event.cancelled = true;
                        return Flow::Cancel;
                    }
                }
                "key.keyboard.a" => {
                    if let ActiveScreen::Lockpicking { pick_angle, .. } = st.active_screen {
                        self.apply_ui_click_action(st, UiClickAction::LockpickSetAngle(pick_angle - 8.0));
                        event.cancelled = true;
                        return Flow::Cancel;
                    }
                }
                "key.keyboard.d" => {
                    if let ActiveScreen::Lockpicking { pick_angle, .. } = st.active_screen {
                        self.apply_ui_click_action(st, UiClickAction::LockpickSetAngle(pick_angle + 8.0));
                        event.cancelled = true;
                        return Flow::Cancel;
                    }
                }
                "key.keyboard.space" => {
                    if matches!(st.active_screen, ActiveScreen::Lockpicking { .. }) {
                        self.apply_ui_click_action(st, UiClickAction::LockpickTest);
                        event.cancelled = true;
                        return Flow::Cancel;
                    }
                }
                _ => {}
            }
        }
        Flow::Continue
    }

    /// Renders interactive Mouse-Clickable Vaeloria screens directly under the live mouse cursor!
    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if host.mod_screen() != Some(MOD_SCREEN_ID) {
            return;
        }
        if let Ok(mut guard) = self.state.try_lock() {
            let st = &mut *guard;
            self.draw_interactive_modal(event.draw, st, event.screen.mouse);
        }
    }

    /// Live In-Game HUD: Brass-Parchment Combat Panel + Skyrim Rotating Compass Bar + Jade Target Info HUD!
    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        let Ok(st) = self.state.try_lock() else {
            return;
        };
        let draw: &mut dyn DrawContext = event.draw;
        let [sw, sh] = draw.size();

        let draw_brass_panel = |d: &mut dyn DrawContext, x: f32, y: f32, w: f32, h: f32| {
            d.fill([x - 1.5, y - 1.5, w + 3.0, h + 3.0], COL_BRASS_GOLD);
            d.fill([x - 0.5, y - 0.5, w + 1.0, h + 1.0], COL_BRASS_DIM);
            d.fill_gradient([x, y, w, h], COL_PANEL_WARM, COL_PARCHMENT_DARK);
        };

        // 1. Top-Left Traveler's Journal RPG Combat Panel (HP / Stamina / Mana / Armor / Relics / Money)
        let px = 8.0;
        let py = 8.0;
        let pw = 166.0;
        let ph = 64.0;
        draw_brass_panel(draw, px, py, pw, ph);

        let header = format!("Vaeloria Lv.{} • {}", st.player.stats.level, st.player.format_currency());
        draw.text_scaled(&header, [px + 5.0, py + 4.0], COL_BRASS_GOLD, true, 0.76);

        let draw_bar = |d: &mut dyn DrawContext, x: f32, y: f32, w: f32, frac: f32, col: u32, label: &str| {
            d.fill([x, y, w, 8.5], 0xDD110E0B);
            let fill_w = ((w - 2.0) * frac.clamp(0.0, 1.0)).max(0.0);
            if fill_w > 0.5 {
                d.fill([x + 1.0, y + 1.0, fill_w, 6.5], col);
            }
            d.text_scaled(label, [x + 4.0, y + 1.2], COL_TEXT_CREAM, true, 0.68);
        };

        let hp_frac = st.player.hp / st.player.stats.max_hp().max(1.0);
        let st_frac = st.player.stamina / st.player.stats.max_stamina().max(1.0);
        let mp_frac = st.player.mana / st.player.stats.max_mana().max(1.0);
        draw_bar(draw, px + 5.0, py + 15.0, pw - 10.0, hp_frac, COL_HP_CRIMSON, &format!("Sinh Lực {:.0}/{:.0}", st.player.hp, st.player.stats.max_hp()));
        draw_bar(draw, px + 5.0, py + 25.5, pw - 10.0, st_frac, COL_STAMINA_EMERALD, &format!("Thể Lực {:.0}/{:.0}", st.player.stamina, st.player.stats.max_stamina()));
        draw_bar(draw, px + 5.0, py + 36.0, pw - 10.0, mp_frac, COL_MANA_AZURE, &format!("Ma Lực {:.0}/{:.0}", st.player.mana, st.player.stats.max_mana()));

        let armor_def = st.player.stats.defense(if st.player.equipped_relics.contains("relic_garrick_crest") { 12.0 } else { 0.0 });
        let comp_str = st
            .player
            .active_companion
            .as_deref()
            .map(|c| format!("Giáp {:.0} • CổVật {} • Đồng hành: {}", armor_def, st.player.equipped_relics.len(), c))
            .unwrap_or_else(|| format!("Giáp {:.0} • CổVật {} • [H]Sổ [V]Né [Z]Ấn [X]Gió", armor_def, st.player.equipped_relics.len()));
        draw.text_scaled(&comp_str, [px + 5.0, py + 47.0], COL_TEXT_MUTED, true, 0.62);
        let key_hint = if st.player.stats.unspent_points > 0 {
            format!("★ Có {} điểm chỉ số! Bấm [H] để cộng!", st.player.stats.unspent_points)
        } else {
            "[H] Sổ Tay  [V] Né  [Z] Ấn  [X] Dẫn Lối  [C] Zoom".to_string()
        };
        draw.text_scaled(&key_hint, [px + 5.0, py + 55.0], if st.player.stats.unspent_points > 0 { COL_STAMINA_EMERALD } else { COL_BRASS_GOLD }, true, 0.60);

        // 2. Top-Center SKYRIM / WITCHER Rotating Compass Bar (hidden only during BossBar so they never collide!)
        let modal_open = !matches!(st.active_screen, ActiveScreen::None) || st.combat.air_sigil_open;
        if !modal_open && !st.boss_vaelen.active {
            let obj = active_quest_objective(st.solbrook_origin, &st.world);
            let (rel_deg, dist) = compass_relative_deg(st.cached_player_yaw, st.cached_player_pos, obj.pos);

            let cw = 192.0;
            let ch = 15.0;
            let cx = (sw - cw) * 0.5;
            let cy = 6.0;
            draw_brass_panel(draw, cx, cy, cw, ch);

            // Rotating cardinal points (N/E/S/W -> B/Đ/N/T in Vietnamese!)
            let cardinals = [(180.0f32, "B"), (-90.0f32, "Đ"), (0.0f32, "N"), (90.0f32, "T")];
            for (yaw_c, lbl) in cardinals {
                let mut diff = (yaw_c - st.cached_player_yaw) % 360.0;
                if diff > 180.0 { diff -= 360.0; }
                if diff < -180.0 { diff += 360.0; }
                if diff.abs() <= 85.0 {
                    let tx = cx + cw * 0.5 + (diff / 90.0) * (cw * 0.45);
                    draw.text_scaled(lbl, [tx - 2.0, cy + 4.0], COL_TEXT_MUTED, true, 0.72);
                }
            }

            // Glowing Golden Objective Diamond on the Compass Ribbon!
            let clamped = rel_deg.clamp(-86.0, 86.0);
            let mx_pos = cx + cw * 0.5 + (clamped / 90.0) * (cw * 0.45);
            draw.fill([mx_pos - 3.5, cy + 3.5, 7.0, 7.0], COL_BRASS_GOLD);
            draw.fill([mx_pos - 2.0, cy + 5.0, 4.0, 4.0], 0xFFFFFFFF);

            // Objective Distance & Clear Action Prompt right below the Compass!
            let dir_arrow = if rel_deg.abs() < 22.0 {
                "↑"
            } else if rel_deg > 0.0 {
                "→"
            } else {
                "←"
            };
            let nav_line = format!("◆ {} ({:.0}m {})", obj.target_name, dist, dir_arrow);
            let nw = draw.text_width(&nav_line) * 0.74;
            draw.text_scaled(&nav_line, [(sw - nw) * 0.5, cy + ch + 4.0], COL_BRASS_GOLD, true, 0.74);

            let act_w = draw.text_width(obj.action_hint) * 0.66;
            draw.text_scaled(obj.action_hint, [(sw - act_w) * 0.5, cy + ch + 13.0], COL_TEXT_CREAM, true, 0.66);
        }

        // 3. Crosshair Target Info HUD (Native Jade Replacement!)
        if !modal_open {
            if let Some(target) = host.crosshair_target() {
                let target_banner: Option<(String, String, u32)> = match target {
                    CrosshairTarget::Entity { entity, .. } => {
                        let name = entity.name(host).unwrap_or_else(|| "Thực Thể".to_string());
                        if let Some(tags) = entity.tags(host) {
                            if tags.iter().any(|t| t.starts_with("vl_npc:")) {
                                Some((format!("✦ {}", name), "[Chuột Phải] Nói chuyện với NPC".to_string(), COL_BRASS_GOLD))
                            } else if tags.iter().any(|t| t == "vl_boss:vaelen") {
                                Some((format!("☠ {}", name), "BOSS CHƯƠNG 1 • Dùng [V] Né & [Z] Vẽ Ấn!".to_string(), COL_HP_CRIMSON))
                            } else {
                                None
                            }
                        } else if !name.contains("Armor Stand") {
                            let lv = clamped_mob_level(
                                [st.cached_player_pos[0] as i32, st.cached_player_pos[1] as i32, st.cached_player_pos[2] as i32],
                                st.player.stats.level,
                            );
                            Some((format!("{} • Lv.{}", name, lv), "Sinh vật hoang dã / Mục tiêu".to_string(), COL_TEXT_CREAM))
                        } else {
                            None
                        }
                    }
                    CrosshairTarget::Block { state, .. } => {
                        let bid = state.block().id(host);
                        if bid.contains("anvil") || bid.contains("smithing_table") {
                            Some(("✦ Bàn Rèn Lắp Ráp Solbrook".to_string(), "[Chuột Phải] Mở giao diện Rèn Vũ Khí".to_string(), COL_STEALTH_AMBER))
                        } else if bid.contains("lectern") {
                            Some(("✦ Bảng Ủy Thác Quảng Trường".to_string(), "[Chuột Phải] Xem & Nhận Nhiệm Vụ Săn Quái".to_string(), COL_BRASS_GOLD))
                        } else if bid.contains("lodestone") || bid.contains("amethyst_block") {
                            Some(("✦ Phiến Đá Thử Mạch".to_string(), "[Chuột Phải] Làm bài Thức Tỉnh Thiên Phú S/A/B/C".to_string(), COL_AETHER_CYAN))
                        } else if bid.contains("cracked_stone_bricks") {
                            Some(("✦ Tường Nứt Bí Mật!".to_string(), "Có thể phá vỡ để mở Phòng Kho Báu ẩn!".to_string(), COL_STAMINA_EMERALD))
                        } else {
                            None
                        }
                    }
                    _ => None,
                };
                if let Some((title, sub, col)) = target_banner {
                    let tw = (draw.text_width(&title).max(draw.text_width(&sub)) * 0.76 + 16.0).clamp(150.0, 260.0);
                    let tx = (sw - tw) * 0.5;
                    let ty = sh * 0.5 + 16.0;
                    draw_brass_panel(draw, tx, ty, tw, 24.0);
                    draw.text_scaled(&title, [tx + 7.0, ty + 4.0], col, true, 0.74);
                    draw.text_scaled(&sub, [tx + 7.0, ty + 14.0], COL_TEXT_CREAM, true, 0.66);
                }
            }
        }

        // 4. Center Bottom Toast Notification (Parry, Level Up, Guiding Wind, Relic, Forge)
        if let Some((ref msg, _)) = st.toast_line {
            let tw = (draw.text_width(msg) * 0.80 + 18.0).min(sw - 30.0);
            let tx = (sw - tw) * 0.5;
            let ty = sh - 66.0;
            draw_brass_panel(draw, tx, ty, tw, 18.0);
            draw.text_scaled(msg, [tx + 9.0, ty + 5.0], COL_TEXT_CREAM, true, 0.78);
        }

        // 5. Fallback non-modal rendering (e.g., for headless screenshot capture if mod screen isn't open yet)
        if modal_open && host.mod_screen() != Some(MOD_SCREEN_ID) {
            drop(st);
            if let Ok(mut st_mut) = self.state.try_lock() {
                self.draw_interactive_modal(draw, &mut st_mut, host.cursor());
            }
        }
    }
}
