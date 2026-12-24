//! Game-side glue for Bridging Mod: recompute upstream's reach-around target from the acting
//! player's eye ray, then place the held block.
//!
//! Upstream is a client-side assist that intercepts `Minecraft.startUseItem` when the crosshair
//! misses. Here the same click reaches `Hooks::right_click_item` (NeoForge's
//! `PlayerInteractEvent.RightClickItem`, immediately before `Item.use`), so the target and the
//! placement happen on the authoritative side.
//!
//! The target model itself is [`crate::runtime`]; this module only reads the game (block facts,
//! the player's box, the eye ray, the held stack) and writes the result back.

use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::{
    BlockFace, BlockKey, BlockMetadata, BlockPos, BlockState, ClipBlock, ClipFluid, ClipHit,
    CommandArgumentValue, CommandInvocation, Direction, EntityRef, Host, HostBlockStates,
    HostTransaction, InteractionResult, ItemClick, ItemKey, ItemPlace, ItemResource, ItemStack,
    LevelRef, Placement, PlacementContext, PlacementSource, PlayerRef, ServerHost, SoundSource,
    StatType, StateConstraint, Tag,
};

use crate::runtime::{
    Aabb, Assist, AxisMode, Block, Face, MIN_BRIDGE_FRACTION, REACH_FALLBACK, SNAP_STRENGTH,
    Settings, View, World, assist_target, is_torch,
};

/// The upstream defaults this slice keeps (see `BridgingConfig`).
const SETTINGS: Settings = Settings {
    min_fraction: MIN_BRIDGE_FRACTION,
    adjacency: true,
    snap: SNAP_STRENGTH,
    axis: AxisMode::Both,
    replace_non_solid: true,
};

/// The text the game writes to this mod's server config file when it is
/// missing (`config/bridgingmod-server.toml`). Keys keep upstream's names
/// (`BridgingConfig.java`); only the keys the server slice can honour are
/// listed — the crouch, delay and slab keys need client state the server
/// does not keep and stay unported (see `notes.md`).
pub const DEFAULT_CONFIG_TEXT: &str = "\
# Bridging Mod server settings (upstream BridgingConfig keys/defaults).
enableBridgingAssist = true
minBridgeDistance = 20
bridgingSnapStrength = 1.0
onlyBridgeWhenCrouched = false
supportedBridgeAxes = \"BOTH\"
supportedBridgeAxesWhenCrouched = \"FALLBACK\"
enableNonSolidReplace = true
skipTorchBridging = true
bridgingAdjacency = \"CORNERS\"
# Diagnostic, not upstream: a test listener cancels the bridged placement, so
# the e2e can prove the entity_place notification is posted and honoured.
cancelBridgedPlacement = false
";

/// What the assist does, as the server config file names it. The defaults are
/// exactly the hard-coded slice shipped before the file existed, so
/// registering the config changes nothing until a user edits the file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AssistConfig {
    /// Upstream's `enableBridgingAssist`: false turns the assist off entirely.
    pub enabled: bool,
    /// Upstream's `skipTorchBridging`.
    pub skip_torches: bool,
    /// Upstream's `onlyBridgeWhenCrouched`: bridge only while the sneak key is held.
    pub only_when_crouched: bool,
    /// Upstream's `supportedBridgeAxesWhenCrouched`: the support-axis mode that
    /// replaces `settings.axis` while crouched; `None` is upstream's `FALLBACK`
    /// (keep the base mode).
    pub crouched_axis: Option<AxisMode>,
    /// Diagnostic, not upstream: the port's own `entity_place` listener cancels
    /// the placement the assist announces, so the e2e proves the notification is
    /// posted and honoured. Off by default; it cancels nothing when off.
    pub cancel_placement: bool,
    /// The target-model settings (`minBridgeDistance` as a fraction, …).
    pub settings: Settings,
}

impl Default for AssistConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            skip_torches: true,
            only_when_crouched: false,
            crouched_axis: None,
            cancel_placement: false,
            settings: SETTINGS,
        }
    }
}

/// Upstream's crouch test (`MinecraftClientMixin.onItemUse`): with
/// `onlyBridgeWhenCrouched` set, the assist runs only while the player sneaks.
pub fn may_bridge(config: &AssistConfig, crouched: bool) -> bool {
    !config.only_when_crouched || crouched
}

/// The support-axis mode for this click (`PathTraversalHandler.canSideBeBuiltOffOf`):
/// while crouched, `supportedBridgeAxesWhenCrouched` replaces the base mode
/// unless it is `FALLBACK`.
pub fn effective_axis(config: &AssistConfig, crouched: bool) -> AxisMode {
    if crouched {
        config.crouched_axis.unwrap_or(config.settings.axis)
    } else {
        config.settings.axis
    }
}

/// One `key = value` line's value, trimmed and unquoted; `None` when the key
/// is absent. Comments and malformed lines simply never match a key.
fn config_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|line| {
        let (name, value) = line.split_once('=')?;
        if name.trim() != key {
            return None;
        }
        let value = value.trim();
        Some(
            value
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .unwrap_or(value),
        )
    })
}

/// A config bool: only an explicit `true`/`false` (any case) counts.
fn config_bool(text: &str, key: &str) -> Option<bool> {
    match config_value(text, key)?.to_ascii_lowercase().as_str() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// A config number: finite parses only, so `NaN`/`inf` written by hand read
/// as malformed rather than silently becoming a setting.
fn config_number(text: &str, key: &str) -> Option<f64> {
    config_value(text, key)?
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
}

/// Parse the server config text. Each malformed value refuses only its own
/// key; unknown keys are ignored, so a newer file cannot break this build.
pub fn parse_assist_config(text: &str) -> AssistConfig {
    let mut config = AssistConfig::default();
    if let Some(enabled) = config_bool(text, "enableBridgingAssist") {
        config.enabled = enabled;
    }
    if let Some(skip) = config_bool(text, "skipTorchBridging") {
        config.skip_torches = skip;
    }
    if let Some(percent) = config_number(text, "minBridgeDistance") {
        config.settings.min_fraction = percent.clamp(0.0, 100.0) / 100.0;
    }
    if let Some(snap) = config_number(text, "bridgingSnapStrength") {
        config.settings.snap = snap.clamp(0.0, 1.0);
    }
    if let Some(replace) = config_bool(text, "enableNonSolidReplace") {
        config.settings.replace_non_solid = replace;
    }
    if let Some(only) = config_bool(text, "onlyBridgeWhenCrouched") {
        config.only_when_crouched = only;
    }
    if let Some(cancel) = config_bool(text, "cancelBridgedPlacement") {
        config.cancel_placement = cancel;
    }
    if let Some(axes) = config_value(text, "supportedBridgeAxes") {
        config.settings.axis = match axes.to_ascii_uppercase().as_str() {
            "HORIZONTAL" => AxisMode::Horizontal,
            "VERTICAL" => AxisMode::Vertical,
            "BOTH" => AxisMode::Both,
            _ => config.settings.axis,
        };
    }
    if let Some(axes) = config_value(text, "supportedBridgeAxesWhenCrouched") {
        config.crouched_axis = match axes.to_ascii_uppercase().as_str() {
            "HORIZONTAL" => Some(AxisMode::Horizontal),
            "VERTICAL" => Some(AxisMode::Vertical),
            "BOTH" => Some(AxisMode::Both),
            // FALLBACK, and any unknown word, keeps the base mode.
            _ => None,
        };
    }
    // The runtime model carries one adjacency switch (see `notes.md`): only
    // upstream's DISABLED turns it off; FACES/EDGES/CORNERS keep the slice's
    // behaviour, whose corner/edge split the model does not represent.
    if config_value(text, "bridgingAdjacency").is_some_and(|v| v.eq_ignore_ascii_case("DISABLED")) {
        config.settings.adjacency = false;
    }
    config
}

/// A player's block interaction range (`Player.blockInteractionRange`, the
/// `minecraft:block_interaction_range` attribute).
const REACH_ATTRIBUTE: &str = "minecraft:block_interaction_range";
/// The item component naming the placed state's properties (vanilla applies it on top of the
/// block's own placement state).
const BLOCK_STATE_COMPONENT: &str = "minecraft:block_state";
/// The item component carrying a block entity's own saved data onto the placed block.
const BLOCK_ENTITY_DATA: &str = "minecraft:block_entity_data";

/// The unit view vector of a vanilla look (`Entity.getViewVector`).
fn view_vector(yaw: f32, pitch: f32) -> [f64; 3] {
    let (yaw, pitch) = (f64::from(yaw).to_radians(), f64::from(pitch).to_radians());
    [
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ]
}

/// The acting player's view for one click: the eye ray and the rotation/sneak
/// `PlacementContext.source` reports.
struct Aim {
    eye: [f64; 3],
    look: [f64; 3],
    reach: f64,
    yaw: f32,
    pitch: f32,
    sneaking: bool,
}

/// Read the player's aim. A reach attribute that cannot be read falls back to
/// vanilla's default, and an unanswerable sneak flag counts as not crouched.
fn aim(host: &dyn Host, entity: EntityRef) -> Option<Aim> {
    let eye = entity.eye_position(host)?;
    let [yaw, pitch] = entity.rotation(host)?;
    let reach = host
        .living(entity)
        .and_then(|living| living.attribute_value(host, REACH_ATTRIBUTE))
        .unwrap_or(REACH_FALLBACK);
    Some(Aim {
        eye,
        look: view_vector(yaw, pitch),
        reach,
        yaw,
        pitch,
        sneaking: entity.is_shift_key_down(host).unwrap_or(false),
    })
}

/// The stack in the player's main hand: the hotbar slot they selected.
fn held_stack(host: &dyn Host, player: PlayerRef) -> Option<ItemStack> {
    let selected = player.selected_slot(host)?;
    player
        .inventory_slots(host)?
        .into_iter()
        .find(|(slot, _)| *slot as usize == selected)
        .map(|(_, stack)| stack)
}

/// The state properties an item's `minecraft:block_state` component names, in the component's
/// own order. Anything but a string value is ignored: the component's codec is a map of property
/// names to serialized values.
fn placement_constraints(tag: Option<&Tag>) -> Vec<(String, String)> {
    let Some(Tag::Compound(entries)) = tag else {
        return Vec::new();
    };
    entries
        .iter()
        .filter_map(|(name, value)| match value {
            Tag::String(text) => Some((name.to_string_lossy(), text.to_string_lossy())),
            _ => None,
        })
        .collect()
}

/// The volume and pitch vanilla plays a place sound at (`BlockItem.place`):
/// `(volume + 1) / 2` and `pitch * 0.8`.
fn place_sound_levels(volume: f32, pitch: f32) -> (f32, f32) {
    ((volume + 1.0) / 2.0, pitch * 0.8)
}

/// A runtime face as the game's `BlockFace`.
const fn block_face(face: Face) -> BlockFace {
    match face {
        Face::Down => BlockFace::Down,
        Face::Up => BlockFace::Up,
        Face::North => BlockFace::North,
        Face::South => BlockFace::South,
        Face::West => BlockFace::West,
        Face::East => BlockFace::East,
    }
}

/// Block reads for the target search: the loaded level's own states.
struct GameWorld<'a> {
    host: &'a dyn Host,
    level: LevelRef,
}

impl World for GameWorld<'_> {
    fn block(&self, pos: [i32; 3]) -> Option<Block> {
        if !self.level.is_loaded(self.host, pos)
            || self.level.in_world_bounds(self.host, pos) != Some(true)
        {
            return None;
        }
        let state = self.level.block_state(self.host, pos)?;
        let states = self.host.block_states();
        let name = states.name(state.block()).ok()?.to_string();
        let replaceable = states.replaceable(state).unwrap_or(false);
        let liquid = self
            .level
            .fluid_state(self.host, pos)
            .is_some_and(|fluid| !fluid.is_empty());
        Some(Block::new(name, replaceable, liquid))
    }
}

/// The read-only placement query's answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Placed {
    /// The state vanilla's `getStateForPlacement` returns.
    State(BlockState),
    /// Vanilla's `null`: the block goes nowhere with this context.
    Refused,
    /// The level could not answer the query (stale handle, unloaded position, …).
    Unavailable,
}

/// Ask the level which state `block` would take if placed with `context`
/// (`LevelRef::state_for_placement`, the read-only `Block.getStateForPlacement`).
fn query_placement(
    host: &mut dyn ServerHost,
    level: LevelRef,
    block: BlockKey,
    context: &PlacementContext,
) -> Placed {
    match level.state_for_placement(host, block, context) {
        Ok(Some(state)) => Placed::State(state),
        Ok(None) => Placed::Refused,
        Err(_) => Placed::Unavailable,
    }
}

/// `state` with the item's `minecraft:block_state` component applied, which vanilla
/// does after `getStateForPlacement` (`BlockItem.updateBlockStateFromTag`).
fn with_item_component(
    metadata: &dyn BlockMetadata,
    mut state: BlockState,
    stack: &ItemStack,
) -> BlockState {
    let component = stack
        .components()
        .and_then(|patch| patch.as_nbt().get(&BLOCK_STATE_COMPONENT.into()));
    for (name, value) in placement_constraints(component) {
        if let Ok(changed) = state.with(metadata, &name, &value) {
            state = changed;
        }
    }
    state
}

/// The state the assist places: the placement query's answer with the item's
/// `minecraft:block_state` component on top. `None` when vanilla would place nothing;
/// a context the level cannot answer keeps the pre-query shape (the block's default).
fn placement_state(
    host: &mut dyn ServerHost,
    level: LevelRef,
    block: BlockKey,
    stack: &ItemStack,
    context: Option<&PlacementContext>,
) -> Option<BlockState> {
    let answer = context.map(|context| query_placement(host, level, block, context));
    let states = host.block_states();
    let state = match answer {
        Some(Placed::State(state)) => state,
        Some(Placed::Refused) => return None,
        Some(Placed::Unavailable) | None => BlockState::of(&states, block, &[]).ok()?,
    };
    Some(with_item_component(&states, state, stack))
}

/// A `BlockFace` as the placement API's `Direction`. The two enums share
/// vanilla's six directions; the wildcard keeps a future SDK face compiling.
const fn direction(face: BlockFace) -> Direction {
    match face {
        BlockFace::Down => Direction::Down,
        BlockFace::Up => Direction::Up,
        BlockFace::North => Direction::North,
        BlockFace::South => Direction::South,
        BlockFace::West => Direction::West,
        BlockFace::East => Direction::East,
        _ => Direction::Down,
    }
}

/// The placement context vanilla builds for a click (`BlockPlaceContext`):
/// `hit_pos` and `face` are the clicked block and face, `pos` is the resolved
/// destination (the clicked cell when it is replaceable, else the neighbour the
/// face points at), and `source` is the acting player's real view.
fn context_for(
    clicked: [i32; 3],
    face: Direction,
    hit: [f64; 3],
    inside: bool,
    replace_clicked: bool,
    item: Option<ItemKey>,
    aim: &Aim,
) -> PlacementContext {
    let clicked_pos = BlockPos::new(clicked[0], clicked[1], clicked[2]);
    let mut context = PlacementContext::new(clicked_pos, face, item);
    context.hit = hit;
    context.inside = inside;
    context.replace_clicked = replace_clicked;
    context.source = PlacementSource::Player {
        yaw: aim.yaw,
        pitch: aim.pitch,
        sneaking: aim.sneaking,
    };
    context.pos = if replace_clicked {
        clicked_pos
    } else {
        let [dx, dy, dz] = face.normal();
        clicked_pos.offset(dx, dy, dz)
    };
    context
}

/// The placement context of a real crosshair hit, resolved as vanilla does.
fn clicked_context(
    host: &dyn Host,
    level: LevelRef,
    hit: &ClipHit,
    stack: &ItemStack,
    aim: &Aim,
) -> Option<PlacementContext> {
    let clicked = level.block_state(host, hit.block)?;
    let replace_clicked = host.block_states().replaceable(clicked).unwrap_or(false);
    Some(context_for(
        hit.block,
        direction(hit.face),
        hit.location,
        hit.inside,
        replace_clicked,
        Some(stack.item()),
        aim,
    ))
}

/// The placement context of the assisted placement: upstream's fake hit at the
/// target cell's centre (`BlockHitResult(center(pos), direction, pos, inside = true)`),
/// so the clicked cell is the replaceable gap itself.
fn assist_context(assist: Assist, stack: &ItemStack, aim: &Aim) -> PlacementContext {
    let pos = assist.pos;
    let centre = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.5,
        f64::from(pos[2]) + 0.5,
    ];
    context_for(
        pos,
        direction(block_face(assist.face)),
        centre,
        true,
        true,
        Some(stack.item()),
        aim,
    )
}

/// Vanilla's `getPlacementState` filter for a placed state: it must survive at the
/// destination and the destination must be unobstructed. Both are read-only server
/// queries; an unreadable answer refuses.
fn may_place_state(host: &dyn Host, level: LevelRef, pos: [i32; 3], state: BlockState) -> bool {
    matches!(level.can_survive(host, pos, state), Ok(true))
        && matches!(level.is_unobstructed(host, pos, state), Ok(true))
}

/// `state` as `/setblock` takes it back: the block id, then each property in name order.
fn state_text(host: &dyn Host, state: BlockState) -> String {
    let states = host.block_states();
    let mut text = states.name(state.block()).unwrap_or("unknown").to_owned();
    let mut properties = Vec::new();
    let _ = state.visit_properties(&states, |name, value| {
        properties.push(format!("{name}={value}"));
    });
    if !properties.is_empty() {
        text.push('[');
        text.push_str(&properties.join(","));
        text.push(']');
    }
    text
}

/// A state argument split into its block id and the property constraints after the
/// first `[` (`minecraft:stone_slab[type=bottom,waterlogged=false]`).
fn split_state_argument(text: &str) -> (&str, Vec<StateConstraint>) {
    let Some((name, rest)) = text.split_once('[') else {
        return (text.trim(), Vec::new());
    };
    let properties = rest.strip_suffix(']').unwrap_or(rest);
    let constraints = properties
        .split(',')
        .filter_map(|pair| {
            let (key, value) = pair.split_once('=')?;
            let (key, value) = (key.trim(), value.trim());
            if key.is_empty() || value.is_empty() {
                return None;
            }
            Some(StateConstraint::new(key, value))
        })
        .collect();
    (name.trim(), constraints)
}

/// `/bridgingmod probe`: what the placement query answers for the player's current
/// crosshair click and held item, plus whether that state survives there. The
/// answer is compared against the state vanilla actually places.
pub fn probe_line(host: &mut dyn ServerHost, command: &CommandInvocation) -> String {
    let Some(player) = command.player() else {
        return "probe=no-player".to_owned();
    };
    let Some(level) = player.level(host) else {
        return "probe=no-level".to_owned();
    };
    let Some(aim) = aim(host, player.entity()) else {
        return "probe=no-aim".to_owned();
    };
    let far = [
        aim.eye[0] + aim.look[0] * aim.reach,
        aim.eye[1] + aim.look[1] * aim.reach,
        aim.eye[2] + aim.look[2] * aim.reach,
    ];
    let Some(hit) = level.clip(host, aim.eye, far, ClipBlock::Outline, ClipFluid::None) else {
        return "probe=no-clip".to_owned();
    };
    if hit.miss {
        return "state=none miss".to_owned();
    }
    let Some(stack) = held_stack(host, player) else {
        return "state=none empty-hand".to_owned();
    };
    let Some(block) = host.item_block(stack.item()) else {
        return "state=none not-a-block".to_owned();
    };
    let Some(context) = clicked_context(host, level, &hit, &stack, &aim) else {
        return "state=none clicked-state".to_owned();
    };
    let pos = [context.pos.x, context.pos.y, context.pos.z];
    match query_placement(host, level, block, &context) {
        Placed::Refused => "state=none refused".to_owned(),
        Placed::Unavailable => "state=none unavailable".to_owned(),
        Placed::State(state) => {
            let state = with_item_component(&host.block_states(), state, &stack);
            let survives = match level.can_survive(host, pos, state) {
                Ok(value) => value.to_string(),
                Err(_) => "error".to_owned(),
            };
            let unobstructed = match level.is_unobstructed(host, pos, state) {
                Ok(value) => value.to_string(),
                Err(_) => "error".to_owned(),
            };
            format!(
                "state={} survives={survives} unobstructed={unobstructed}",
                state_text(host, state)
            )
        }
    }
}

/// `/bridgingmod state <pos>`: the world's block state at a position, as the SDK
/// registry spells it (the same text `probe` prints).
pub fn world_state_line(host: &mut dyn ServerHost, command: &CommandInvocation) -> String {
    let Some(CommandArgumentValue::BlockPos(pos)) = command.argument("pos") else {
        return "state=no-position".to_owned();
    };
    let Some(player) = command.player() else {
        return "state=no-level".to_owned();
    };
    let Some(level) = player.level(host) else {
        return "state=no-level".to_owned();
    };
    let Some(state) = level.block_state(host, *pos) else {
        return "state=none".to_owned();
    };
    format!("state={}", state_text(host, state))
}

/// `/bridgingmod cansurvive <pos> <state>`: the read-only survival query at a position.
pub fn survival_line(host: &mut dyn ServerHost, command: &CommandInvocation) -> String {
    let Some(CommandArgumentValue::BlockPos(pos)) = command.argument("pos") else {
        return "survives=no-position".to_owned();
    };
    let Some(CommandArgumentValue::String(text)) = command.argument("state") else {
        return "survives=no-state".to_owned();
    };
    let (name, properties) = split_state_argument(text);
    let Some(block) = host.block_key(name) else {
        return format!("survives=unknown-block {name}");
    };
    let Ok(state) = BlockState::of(&host.block_states(), block, &properties) else {
        return format!("survives=unknown-state {text}");
    };
    let Some(player) = command.player() else {
        return "survives=no-level".to_owned();
    };
    let Some(level) = player.level(host) else {
        return "survives=no-level".to_owned();
    };
    match level.can_survive(host, *pos, state) {
        Ok(value) => format!("survives={value}"),
        Err(_) => "survives=error".to_owned(),
    }
}

/// The `minecraft:block_entity_data` compound of a stack, if it carries one.
fn block_entity_data(stack: &ItemStack) -> Option<&Tag> {
    stack
        .components()
        .and_then(|patch| patch.as_nbt().get(&BLOCK_ENTITY_DATA.into()))
}

/// Vanilla's `server.properties` default for `spawn-protection`, and the permission level that
/// bypasses it (`Commands.LEVEL_ADMINS`).
const VANILLA_SPAWN_PROTECTION: i32 = 16;
const LEVEL_ADMINS: u8 = 2;

/// What the game answers about this player's right to place the assisted block at a
/// destination: the gate vanilla's `ServerLevel.mayInteract` and `Level.isUnobstructed`
/// apply to the player's own `BlockItem.place`. The state's survival and the
/// destination's obstruction are separate read-only queries ([`may_place_state`]).
#[derive(Clone, Copy, Debug, PartialEq)]
struct EditRights {
    may_build: bool,
    may_use_at: bool,
    /// The level's world border as `[min_x, min_z, max_x, max_z]`, checked per destination.
    border: Option<[f64; 4]>,
    dedicated: bool,
    op: bool,
    spawn_protection: i32,
    spawn: Option<[i32; 3]>,
    in_overworld: bool,
}

/// Whether the assist may place at `pos`: build permission, the adventure predicate,
/// the world border and a dedicated server's spawn protection.
fn may_edit(pos: [i32; 3], rights: &EditRights) -> bool {
    rights.may_build
        && rights.may_use_at
        && inside_border(pos, rights.border)
        && !spawn_protected(pos, rights)
}

/// `WorldBorder.isWithinBounds`: the block's own x/z against the border's edges.
fn inside_border(pos: [i32; 3], border: Option<[f64; 4]>) -> bool {
    let Some([min_x, min_z, max_x, max_z]) = border else {
        return true;
    };
    let x = f64::from(pos[0]);
    let z = f64::from(pos[2]);
    x >= min_x && x <= max_x && z >= min_z && z <= max_z
}

/// `DedicatedServer.isSpawnProtected`: a non-operator inside a positive `spawn-protection`
/// radius of the Overworld's shared spawn.
fn spawn_protected(pos: [i32; 3], rights: &EditRights) -> bool {
    if !rights.dedicated || rights.op || rights.spawn_protection <= 0 || !rights.in_overworld {
        return false;
    }
    let Some(spawn) = rights.spawn else {
        return false;
    };
    let radius = rights.spawn_protection.max(1);
    (pos[0] - spawn[0]).abs() <= radius && (pos[2] - spawn[2]).abs() <= radius
}

/// `server.properties`'s `spawn-protection`, or vanilla's default when it carries no number.
fn spawn_protection_from(properties: &str) -> i32 {
    properties
        .lines()
        .filter_map(|line| line.trim().split_once('='))
        .find(|(key, _)| key.trim() == "spawn-protection")
        .and_then(|(_, value)| value.trim().parse::<i32>().ok())
        .unwrap_or(VANILLA_SPAWN_PROTECTION)
}

/// Whether a stack's `minecraft:block_entity_data` may be applied to the placed block:
/// `BlockItem.updateCustomBlockEntityTag` only runs for a source with no player or a player
/// that `canUseGameMasterBlocks` (creative plus permission level 2). A plain creative player
/// must not write a command block's payload this way.
const fn block_entity_data_allowed(can_use_game_master: bool) -> bool {
    can_use_game_master
}

/// The player's right to place the assisted block at `pos`: the inputs of [`may_edit`].
/// Unreadable answers refuse, so a stale handle never places.
fn edit_rights(
    host: &dyn ServerHost,
    player: mod_api::PlayerRef,
    level: LevelRef,
    stack: &ItemStack,
    face: BlockFace,
    pos: [i32; 3],
) -> EditRights {
    let dedicated = host.dist() == mod_api::Dist::DedicatedServer;
    let view: &dyn Host = host;
    EditRights {
        may_build: player.may_build(view).unwrap_or(false),
        may_use_at: player
            .may_use_item_at(view, pos, face, stack)
            .unwrap_or(false),
        border: level.world_border(view),
        dedicated,
        op: player.permission_level(view).unwrap_or(0) >= LEVEL_ADMINS,
        spawn_protection: if dedicated {
            spawn_protection_radius(host)
        } else {
            0
        },
        spawn: level.respawn_data(view).map(|data| data.pos),
        in_overworld: level
            .dimension()
            .id(view)
            .is_some_and(|id| id == "minecraft:overworld"),
    }
}

/// The server's `spawn-protection`, read beside the world directory.
fn spawn_protection_radius(host: &dyn ServerHost) -> i32 {
    let Some(root) = host
        .world_dir()
        .and_then(|dir| dir.parent().map(std::path::Path::to_path_buf))
    else {
        return VANILLA_SPAWN_PROTECTION;
    };
    match std::fs::read_to_string(root.join("server.properties")) {
        Ok(text) => spawn_protection_from(&text),
        Err(_) => VANILLA_SPAWN_PROTECTION,
    }
}

/// The placement the assist is announcing right now: `PlayerRef::place_canceled`
/// runs the `entity_place` dispatch synchronously inside the call, and that hook
/// is global, so the diagnostic listener must cancel only our own notification.
static ANNOUNCING: Mutex<Option<[i32; 3]>> = Mutex::new(None);

/// The announcement, with a poisoned lock read as no announcement.
fn announcing() -> MutexGuard<'static, Option<[i32; 3]>> {
    ANNOUNCING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The cell being announced, if any, for the `entity_place` listener.
pub fn announcing_position() -> Option<[i32; 3]> {
    *announcing()
}

/// Whether the diagnostic listener cancels a placement: only the announced one,
/// and only while the toggle is on.
pub fn cancels_announced(toggle: bool, announced: Option<[i32; 3]>, pos: [i32; 3]) -> bool {
    toggle && announced == Some(pos)
}

/// Post `entity_place` for the placement the assist is about to write
/// (`PlayerRef::place_canceled`, vanilla's `EventHooks.onBlockPlace`):
/// `Some(true)` when a listener cancelled it, `Some(false)` when none did.
fn announce_placement(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    pos: [i32; 3],
    face: BlockFace,
    state: BlockState,
) -> Option<bool> {
    *announcing() = Some(pos);
    let answer = player.place_canceled(host, pos, face, state);
    *announcing() = None;
    answer
}

/// The last `entity_place` payload the port's listener heard, as the e2e reads it.
static PAYLOAD: Mutex<Option<String>> = Mutex::new(None);

/// One cell of a multi-block placement, as the payload line prints it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlacementCell {
    pos: [i32; 3],
    state: String,
}

/// One placement cell: its position and full state text.
fn cell_text(pos: [i32; 3], state: &str) -> PlacementCell {
    PlacementCell {
        pos,
        state: state.to_owned(),
    }
}

/// The payload's placement kind, as the port records the event's `Placement`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlacementText {
    /// One block at one cell.
    Single,
    /// Every block of a multi placement, the primary block first.
    Multi(Vec<PlacementCell>),
    /// A placement kind this build does not know.
    Unknown(String),
}

/// The `placement` field of a payload line: `single`, or every cell of a multi
/// placement, or the unknown kind's own name.
pub fn placement_text(placement: &PlacementText) -> String {
    match placement {
        PlacementText::Single => "placement=single".to_owned(),
        PlacementText::Multi(cells) => {
            let cells = cells
                .iter()
                .map(|cell| {
                    format!(
                        "[{}, {}, {}]={}",
                        cell.pos[0], cell.pos[1], cell.pos[2], cell.state
                    )
                })
                .collect::<Vec<_>>()
                .join(";");
            format!("placement=multi cells={cells}")
        }
        PlacementText::Unknown(kind) => format!("placement=unknown({kind})"),
    }
}

/// The event's placement kind with each multi cell's state text resolved through
/// the SDK registry; a future variant is named, never claimed as single or multi.
fn placement_kind(host: &dyn Host, placement: &Placement) -> PlacementText {
    match placement {
        Placement::Single => PlacementText::Single,
        Placement::Multi(cells) => PlacementText::Multi(
            cells
                .iter()
                .map(|cell| {
                    cell_text(
                        [cell.pos.x, cell.pos.y, cell.pos.z],
                        &state_text(host, cell.state),
                    )
                })
                .collect(),
        ),
        other => PlacementText::Unknown(format!("{other:?}")),
    }
}

/// One `entity_place` payload as a line: vanilla's fields in the order the e2e reads
/// them (`pos`, `state`, `placed_against`, `placer`, `placement`). `placer` is
/// `player` when the event carries a placer entity, `none` for a source that is not
/// one (a dispenser).
pub fn payload_line(
    pos: [i32; 3],
    state: &str,
    against: &str,
    placer: bool,
    placement: &PlacementText,
) -> String {
    format!(
        "place posted pos=[{}, {}, {}] state={state} against={against} placer={} {}",
        pos[0],
        pos[1],
        pos[2],
        if placer { "player" } else { "none" },
        placement_text(placement),
    )
}

/// Record one payload line for `/bridgingmod payload`.
pub fn record_payload(line: String) {
    *PAYLOAD.lock().unwrap_or_else(PoisonError::into_inner) = Some(line);
}

/// The recorded payload, or `place none` before the first event.
pub fn payload_recorded() -> String {
    PAYLOAD
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
        .unwrap_or_else(|| "place none".to_owned())
}

/// Record the payload of an `entity_place` event the listener heard, so the e2e can
/// compare a bridged placement with vanilla's own for the same state.
pub fn record_placement(
    host: &dyn Host,
    pos: [i32; 3],
    state: BlockState,
    against: BlockState,
    placer: bool,
    placement: &Placement,
) {
    record_payload(payload_line(
        pos,
        &state_text(host, state),
        &state_text(host, against),
        placer,
        &placement_kind(host, placement),
    ));
}

/// A right click in the air: fill the gap the player looks into, if any.///
/// `Some(SuccessServer)` claims the use (the server swings the hand); `None` lets vanilla's own
/// item use run, so a click this mod cannot bridge behaves exactly as it would without it.
pub fn on_right_click(
    host: &mut dyn ServerHost,
    click: &ItemClick<'_>,
    config: &AssistConfig,
) -> Option<InteractionResult> {
    if !config.enabled {
        return None;
    }
    let stack = click.stack;
    let player = host.player(click.player)?;
    if player.is_spectator(host) == Some(true) {
        return None;
    }
    let level = player.level(host)?;
    let entity = player.entity();
    let aim = aim(host, entity)?;
    // Upstream's crouch gate reads the sneak key; the pin exposes it to the
    // server as the player's semantic shift-key flag. A handle that cannot
    // answer counts as not crouched, so `onlyBridgeWhenCrouched` stays strict.
    if !may_bridge(config, aim.sneaking) {
        return None;
    }
    // Upstream bridges only when the crosshair misses: a click on a block is vanilla placement.
    // `Entity.pick` is the same eye ray out to the block interaction range, so a miss here is the
    // check.
    let far = [
        aim.eye[0] + aim.look[0] * aim.reach,
        aim.eye[1] + aim.look[1] * aim.reach,
        aim.eye[2] + aim.look[2] * aim.reach,
    ];
    if !level
        .clip(host, aim.eye, far, ClipBlock::Outline, ClipFluid::None)?
        .miss
    {
        return None;
    }
    let block = host.item_block(stack.item())?;
    if config.skip_torches && host.block_states().name(block).is_ok_and(is_torch) {
        return None;
    }
    let [min, max] = entity.bounding_box(host)?;
    let view = View {
        eye: aim.eye,
        look: aim.look,
        reach: aim.reach,
    };
    let assist = {
        let world = GameWorld {
            host: &*host,
            level,
        };
        // While crouched, upstream swaps the support-axis mode for this click.
        let settings = Settings {
            axis: effective_axis(config, aim.sneaking),
            ..config.settings
        };
        assist_target(&world, &view, Aabb::new(min, max), &settings)
    };
    // TEMPORARY diagnostic: what the assist saw, for `/bridgingmod last`.
    let Some(assist) = assist else {
        record("no target", &aim);
        return None;
    };
    let pos = assist.pos;
    let context = assist_context(assist, stack, &aim);
    let Some(state) = placement_state(host, level, block, stack, Some(&context)) else {
        record("no placement state", &aim);
        return None;
    };
    // Vanilla's `getPlacementState` filter: the state must survive at the destination
    // and the destination must be unobstructed (read-only server queries).
    if !may_place_state(host, level, pos, state) {
        record(&format!("state refused at {pos:?}"), &aim);
        return None;
    }
    // The rest of the player-placement gate, not just the item-use predicate the 0.1.0
    // check read: build permission, the world border and a dedicated server's spawn
    // protection. `may_use_item_at` is part of it.
    let rights = edit_rights(host, player, level, stack, block_face(assist.face), pos);
    if !may_edit(pos, &rights) {
        record(&format!("refused: {rights:?} at {pos:?}"), &aim);
        return None;
    }
    // `BlockItem.place` posts `EntityPlaceEvent` before the write; this write
    // bypasses that path, so post it explicitly. A listener may cancel: then
    // nothing is written and nothing is spent, as in vanilla.
    if announce_placement(host, player, pos, block_face(assist.face), state) == Some(true) {
        record(&format!("place cancelled at {pos:?}"), &aim);
        return None;
    }
    // The write, with `setPlacedBy` run in the player's turn (a bed's head, a door's top half).
    if let Err(refusal) = player.place_block(host, level, pos, state, true) {
        record(&format!("place refused: {refusal:?} at {pos:?}"), &aim);
        return None;
    }
    record(&format!("placed at {pos:?}"), &aim);
    if let Some(sound) = host.block_states().sound(state) {
        let (volume, pitch) = place_sound_levels(sound.volume, sound.pitch);
        level.play_sound(
            host,
            sound.place.as_ref(),
            [
                f64::from(pos[0]) + 0.5,
                f64::from(pos[1]) + 0.5,
                f64::from(pos[2]) + 0.5,
            ],
            SoundSource::Blocks,
            volume,
            pitch,
        );
    }
    // `BlockItem.place`'s tail: the block entity's own data from the stack, then the item's
    // `used` statistic and one consumed item (none in creative). The stack's data is a
    // game-master payload in vanilla and is applied only for a source that may use one.
    let may_use_game_master = player.can_use_game_master_blocks(host).unwrap_or(false);
    if block_entity_data_allowed(may_use_game_master)
        && host.block_states().has_block_entity(state) == Some(true)
        && let Some(Tag::Compound(data)) = block_entity_data(stack)
        && let Some(entity) = host.block_entity(level, pos)
    {
        let _ = entity.merge_data(host, data.clone());
    }
    let item_id = stack.item().id(host).to_string();
    player.award_stat(host, StatType::Used, &item_id, 1);
    let resource = ItemResource::of(stack);
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    let _ = host.transaction(|host, tx| {
        // A creative player's hand gives without losing any, as vanilla's creative use does.
        hand.extract(host, tx, &resource, 1);
        Ok::<(), ()>(())
    });
    Some(InteractionResult::SuccessServer)
}

/// TEMPORARY: the last click the assist saw, for `/bridgingmod last`.
static LAST: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

fn record(what: &str, aim: &Aim) {
    let line = format!(
        "eye {:.2},{:.2},{:.2} look {:.2},{:.2},{:.2} reach {:.2}: {what}",
        aim.eye[0], aim.eye[1], aim.eye[2], aim.look[0], aim.look[1], aim.look[2], aim.reach
    );
    *LAST
        .lock()
        .expect("the diagnostic lock is never held across a panic") = Some(line);
}

/// TEMPORARY: the diagnostic line.
pub fn last_line() -> String {
    LAST.lock()
        .expect("the diagnostic lock is never held across a panic")
        .clone()
        .unwrap_or_else(|| "no click seen".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(got: [f64; 3], want: [f64; 3]) -> bool {
        (0..3).all(|i| (got[i] - want[i]).abs() < 1e-9)
    }
    #[test]
    fn view_vector_faces_south_at_zero_angles() {
        assert!(near(view_vector(0.0, 0.0), [0.0, 0.0, 1.0]));
    }

    #[test]
    fn view_vector_turns_with_yaw_and_pitch() {
        // Yaw 90 looks west; pitch 90 looks straight down (`Entity.getViewVector`).
        assert!(near(view_vector(90.0, 0.0), [-1.0, 0.0, 0.0]));
        assert!(near(view_vector(0.0, 90.0), [0.0, -1.0, 0.0]));
    }

    #[test]
    fn placement_constraints_read_the_string_properties() {
        let tag = Tag::Compound(
            [("facing".into(), Tag::String("east".into()))]
                .into_iter()
                .collect(),
        );
        assert_eq!(
            placement_constraints(Some(&tag)),
            vec![("facing".to_string(), "east".to_string())]
        );
    }

    #[test]
    fn placement_constraints_ignore_a_missing_or_non_compound_component() {
        assert!(placement_constraints(None).is_empty());
        assert!(placement_constraints(Some(&Tag::Int(3))).is_empty());
    }

    #[test]
    fn place_sound_levels_are_vanillas_volume_and_pitch() {
        assert_eq!(place_sound_levels(1.0, 1.0), (1.0, 0.8));
        assert_eq!(place_sound_levels(0.0, 0.5), (0.5, 0.4));
    }

    /// The review finding: a stack's `minecraft:block_entity_data` is a game-master payload.
    /// Vanilla only applies it in `BlockItem.updateCustomBlockEntityTag`, which runs when there
    /// is no player or `player.canUseGameMasterBlocks()`; a non-operator creative player must
    /// not write a command block's data through assisted placement.
    #[test]
    fn only_a_game_master_may_apply_a_stacks_block_entity_data() {
        assert!(!block_entity_data_allowed(false), "a plain creative player");
        assert!(block_entity_data_allowed(true), "an operator");
    }

    fn rights() -> EditRights {
        EditRights {
            may_build: true,
            may_use_at: true,
            border: None,
            dedicated: false,
            op: false,
            spawn_protection: 0,
            spawn: Some([0, 64, 0]),
            in_overworld: true,
        }
    }

    /// The second review finding: the assist ran the item-use check only for game mode and the
    /// adventure predicate, so it could place past the world border, inside a dedicated
    /// server's spawn protection, or inside an entity.
    #[test]
    fn the_assist_placement_passes_every_player_placement_check() {
        assert!(may_edit([1000, 100, 1000], &rights()), "outside everything");

        let mut spectator = rights();
        spectator.may_build = false;
        assert!(!may_edit([1000, 100, 1000], &spectator));
        let mut adventure = rights();
        adventure.may_use_at = false;
        assert!(!may_edit([1000, 100, 1000], &adventure));

        let mut bordered = rights();
        bordered.border = Some([-100.0, -100.0, 100.0, 100.0]);
        assert!(may_edit([0, 100, 0], &bordered));
        assert!(may_edit([100, 100, 100], &bordered), "on the edge");
        assert!(!may_edit([101, 100, 0], &bordered), "past x");
        assert!(!may_edit([0, 100, -101], &bordered), "past z");

        let mut server = rights();
        server.dedicated = true;
        server.spawn_protection = 16;
        assert!(!may_edit([4, 100, 4], &server), "inside the radius");
        assert!(may_edit([17, 100, 4], &server), "one block outside");
        let mut op = server;
        op.op = true;
        assert!(may_edit([4, 100, 4], &op), "an operator is exempt");
        let mut nether = server;
        nether.in_overworld = false;
        assert!(may_edit([4, 100, 4], &nether), "another dimension");
        let mut integrated = server;
        integrated.dedicated = false;
        assert!(may_edit([4, 100, 4], &integrated), "an integrated server");

        assert_eq!(
            spawn_protection_from("spawn-protection=8\n"),
            8,
            "the server's own radius"
        );
        assert_eq!(
            spawn_protection_from("max-players=2\n"),
            VANILLA_SPAWN_PROTECTION
        );
    }

    /// The config slice: an absent or empty file keeps the hard-coded upstream
    /// defaults this port shipped before the file existed, so registering the
    /// config cannot change behaviour on its own.
    #[test]
    fn config_defaults_match_the_hard_coded_slice() {
        assert_eq!(parse_assist_config(""), AssistConfig::default());
        assert_eq!(
            parse_assist_config("# only a comment\n"),
            AssistConfig::default()
        );
        let config = AssistConfig::default();
        assert!(config.enabled, "upstream enableBridgingAssist=true");
        assert!(config.skip_torches, "upstream skipTorchBridging=true");
        assert_eq!(config.settings, SETTINGS);
    }

    /// Each upstream key the slice carries reaches the field it names.
    #[test]
    fn config_parses_each_carried_upstream_key() {
        let config = parse_assist_config(
            "enableBridgingAssist = false\n\
             minBridgeDistance = 50\n\
             bridgingSnapStrength = 0.25\n\
             supportedBridgeAxes = \"HORIZONTAL\"\n\
             enableNonSolidReplace = false\n\
             skipTorchBridging = false\n\
             bridgingAdjacency = \"DISABLED\"\n",
        );
        assert!(!config.enabled);
        assert!(!config.skip_torches);
        assert_eq!(config.settings.min_fraction, 0.5);
        assert_eq!(config.settings.snap, 0.25);
        assert_eq!(config.settings.axis, AxisMode::Horizontal);
        assert!(!config.settings.replace_non_solid);
        assert!(!config.settings.adjacency);
    }

    /// A malformed value refuses only its own key: the rest of the file still
    /// applies, and unknown keys are ignored (a newer file must not break an
    /// older build).
    #[test]
    fn config_ignores_malformed_and_unknown_lines_per_key() {
        let config = parse_assist_config(
            "enableBridgingAssist = banana\n\
             minBridgeDistance = 50\n\
             not a key value line\n\
             someFutureKey = 3\n",
        );
        assert!(config.enabled, "banana is not a bool: keep the default");
        assert_eq!(config.settings.min_fraction, 0.5);
    }

    /// The crouch family's two keys: upstream's defaults (`false`/`FALLBACK`)
    /// leave the shipped behaviour alone, and each named value reaches its field.
    #[test]
    fn config_carries_the_crouch_keys() {
        let config = AssistConfig::default();
        assert!(!config.only_when_crouched, "upstream default false");
        assert_eq!(config.crouched_axis, None, "upstream default FALLBACK");
        let text = "onlyBridgeWhenCrouched = true\n\
                    supportedBridgeAxesWhenCrouched = \"VERTICAL\"\n";
        let config = parse_assist_config(text);
        assert!(config.only_when_crouched);
        assert_eq!(config.crouched_axis, Some(AxisMode::Vertical));
        // FALLBACK (and an unknown word) keeps the base mode.
        let fallback = parse_assist_config("supportedBridgeAxesWhenCrouched = \"FALLBACK\"\n");
        assert_eq!(fallback.crouched_axis, None);
        let unknown = parse_assist_config("supportedBridgeAxesWhenCrouched = \"SIDEWAYS\"\n");
        assert_eq!(unknown.crouched_axis, None);
    }

    /// Upstream's crouch gate (`MinecraftClientMixin.onItemUse`) and the crouched
    /// axis override (`PathTraversalHandler.canSideBeBuiltOffOf`).
    #[test]
    fn crouch_gates_the_assist_and_overrides_the_axes() {
        let mut config = AssistConfig::default();
        assert!(may_bridge(&config, false), "bridging is on by default");
        config.only_when_crouched = true;
        assert!(!may_bridge(&config, false), "the gate refuses standing");
        assert!(may_bridge(&config, true), "sneaking passes the gate");
        config.crouched_axis = Some(AxisMode::Vertical);
        assert_eq!(effective_axis(&config, false), AxisMode::Both);
        assert_eq!(effective_axis(&config, true), AxisMode::Vertical);
        config.crouched_axis = None;
        config.settings.axis = AxisMode::Horizontal;
        assert_eq!(effective_axis(&config, true), AxisMode::Horizontal);
    }

    use mod_api::{BlockPos, Direction, PlacementSource};

    /// The state argument a command carries: the block id, and the property
    /// constraints that go on top of its default state.
    #[test]
    fn state_argument_keeps_the_block_and_its_properties() {
        let text = "minecraft:stone_slab[type=bottom,waterlogged=false]";
        let (block, properties) = split_state_argument(text);
        assert_eq!(block, "minecraft:stone_slab");
        assert_eq!(properties.len(), 2);
        assert_eq!(properties[0], StateConstraint::new("type", "bottom"));
        assert_eq!(properties[1], StateConstraint::new("waterlogged", "false"));
        let (block, properties) = split_state_argument("minecraft:torch");
        assert_eq!(block, "minecraft:torch");
        assert!(properties.is_empty(), "a plain block id has no properties");
    }

    /// The read-only placement query is given vanilla's `BlockPlaceContext`:
    /// the clicked cell and face, the resolved destination, and the acting
    /// player's real view (not `PlacementContext::new`'s zero angles).
    #[test]
    fn the_query_context_resolves_like_vanillas_place_context() {
        let aim = Aim {
            eye: [0.0; 3],
            look: [0.0, 0.0, 1.0],
            reach: REACH_FALLBACK,
            yaw: 90.0,
            pitch: 45.0,
            sneaking: true,
        };
        let replaceable = context_for(
            [1, 2, 3],
            Direction::North,
            [1.5, 2.5, 3.5],
            true,
            true,
            None,
            &aim,
        );
        assert_eq!(
            replaceable.pos,
            BlockPos::new(1, 2, 3),
            "a replaceable click keeps the clicked cell"
        );
        assert_eq!(replaceable.hit_pos, BlockPos::new(1, 2, 3));
        assert_eq!(replaceable.face, Direction::North);
        assert_eq!(replaceable.hit, [1.5, 2.5, 3.5]);
        assert!(replaceable.inside);
        assert!(replaceable.replace_clicked);
        let source = PlacementSource::Player {
            yaw: 90.0,
            pitch: 45.0,
            sneaking: true,
        };
        assert_eq!(
            replaceable.source, source,
            "the query carries the player's real view"
        );
        let solid = context_for(
            [1, 2, 3],
            Direction::North,
            [1.5, 2.5, 3.0],
            false,
            false,
            None,
            &aim,
        );
        assert_eq!(
            solid.pos,
            BlockPos::new(1, 2, 2),
            "a solid click places against the face"
        );
        assert!(!solid.replace_clicked);
    }

    /// The Gap 4 diagnostic toggle: off by default (it is not upstream), on
    /// only when the file says so, and a malformed value keeps the default.
    #[test]
    fn config_carries_the_cancel_toggle() {
        assert!(
            !AssistConfig::default().cancel_placement,
            "the diagnostic listener is off by default"
        );
        assert!(
            parse_assist_config("cancelBridgedPlacement = true\n").cancel_placement,
            "the toggle reaches its field"
        );
        assert!(
            !parse_assist_config("cancelBridgedPlacement = banana\n").cancel_placement,
            "a malformed value keeps the default"
        );
    }

    /// The payload record carries every field vanilla's `EntityPlaceEvent`
    /// carries: the destination cell, the placed state, the block placed
    /// against, the placer and the placement kind.
    #[test]
    fn payload_line_carries_every_vanilla_field() {
        let single = PlacementText::Single;
        assert_eq!(
            payload_line(
                [0, 99, -1],
                "minecraft:dirt",
                "minecraft:stone",
                true,
                &single
            ),
            "place posted pos=[0, 99, -1] state=minecraft:dirt against=minecraft:stone placer=player placement=single"
        );
    }

    /// A placement with no placer entity (a dispenser, a falling block) is named
    /// as such, so the differential cannot read `player` from an event that
    /// carries none.
    #[test]
    fn payload_line_names_a_missing_placer() {
        let single = PlacementText::Single;
        assert_eq!(
            payload_line(
                [2, 100, 0],
                "minecraft:dirt",
                "minecraft:stone",
                false,
                &single
            ),
            "place posted pos=[2, 100, 0] state=minecraft:dirt against=minecraft:stone placer=none placement=single"
        );
    }

    /// The payload's `placement` field: one block, or every block of a multi
    /// placement (a bed's foot and head, the primary block first), each cell
    /// with its full state text.
    #[test]
    fn placement_text_lists_every_cell_of_a_multi_placement() {
        assert_eq!(placement_text(&PlacementText::Single), "placement=single");
        let multi = PlacementText::Multi(vec![
            cell_text([2, 100, 2], "minecraft:red_bed[facing=north,part=foot]"),
            cell_text([2, 100, 1], "minecraft:red_bed[facing=north,part=head]"),
        ]);
        assert_eq!(
            placement_text(&multi),
            "placement=multi cells=[2, 100, 2]=minecraft:red_bed[facing=north,part=foot];[2, 100, 1]=minecraft:red_bed[facing=north,part=head]"
        );
    }

    /// A placement kind this build does not know prints as itself, never as
    /// single or multi (the event's enum is non-exhaustive).
    #[test]
    fn placement_text_never_claims_an_unknown_kind() {
        assert_eq!(
            placement_text(&PlacementText::Unknown("Wide(2)".to_owned())),
            "placement=unknown(Wide(2))"
        );
    }

    /// The diagnostic `entity_place` listener cancels only the placement the
    /// assist is announcing, and only while the toggle is on: the hook is
    /// global, so anything else would cancel other mods' and vanilla's
    /// placements.
    #[test]
    fn the_diagnostic_listener_cancels_only_the_announced_placement() {
        let gap = [0, 99, -1];
        assert!(
            cancels_announced(true, Some(gap), gap),
            "the announced cell"
        );
        assert!(
            !cancels_announced(true, Some(gap), [0, 99, -2]),
            "another cell is another placement"
        );
        assert!(
            !cancels_announced(false, Some(gap), gap),
            "the toggle is off"
        );
        assert!(!cancels_announced(true, None, gap), "nothing is announced");
    }

    /// Percentages and snap strength clamp to upstream's slider ranges, and a
    /// non-finite number is malformed, not a value.
    #[test]
    fn config_clamps_ranges_and_rejects_non_finite_numbers() {
        assert_eq!(
            parse_assist_config("minBridgeDistance = 250\n")
                .settings
                .min_fraction,
            1.0
        );
        assert_eq!(
            parse_assist_config("minBridgeDistance = -5\n")
                .settings
                .min_fraction,
            0.0
        );
        assert_eq!(
            parse_assist_config("bridgingSnapStrength = 2.5\n")
                .settings
                .snap,
            1.0
        );
        assert_eq!(
            parse_assist_config("bridgingSnapStrength = NaN\n")
                .settings
                .snap,
            SNAP_STRENGTH
        );
    }
}
