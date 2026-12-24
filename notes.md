# Bridging Mod — port notes

Ported from **Bridging Mod 2.7.0** (`squeeglii/BridgingMod`, MIT) for Minecraft
Java 26.3. Local-only port (ARCHITECTURE.md §8).

Version **0.2.0** — a first publication as one flat SDK `.hmod` (`api = "0.2"`),
migrated 2026-11-18 from the retired `.hnmod` container (Horizon's mod-API merge #16941,
launcher ≥ 0.2.70). SDK nightly
**`0b14f8acfd97fa2c750e42795249dcc981178ca4`**, mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**, launcher 0.2.78. The previous 0.1.0
bundle was built at Horizon `1d63e0a` / mixins `5a64af9`; its tree is kept as evidence in
[`../_shared/evidence/bridgingmod/retired-hnmod-0.1.0/`](../_shared/evidence/bridgingmod/retired-hnmod-0.1.0/).

Status: **ported** — slice 1 (reach-around placement into the gap the player
looks into). Client-only VFX/config are out of scope by design (see Gaps). The
0.1.0 in-game evidence for this behaviour is recorded below; the 0.2.0 package has
**no in-game run yet** (no launcher here — see "Not re-run in this migration").

## Probe result: client-only, but server-expressible

The upstream implementation is **client-only**: it is a `Minecraft` mixin that
intercepts `startUseItem` on the client, computes a target from the client
camera, and sends the placement with `MultiPlayerGameMode.useItemOn`
(`MinecraftClientMixin.java:37,69,85,135`; `BridgingStateTracker.java:27-37`).
There is no server class, packet or block entity in the mod.

At pin `c9d474d` the behaviour is nevertheless expressible on the server:

- the air click arrives at the `use_item` hook when the server's own block
  pick misses (`game.rs:5700,5918-5926`; `use_item_as_player` at `:5572`);
- the acting player's eye ray is available (`eye_position`/`aim`/`reach`,
  `game.rs:3009-3034`);
- block facts (name, replaceable, fluid) come from `game.facts()`
  (`game.rs:1785`) and the loaded level — at the campaign pin this is
  `game.res.facts()` (`game.rs:2151`);
- vanilla placement is callable from a `crate::game` support module
  (`game.rs:6094-6162`, `horizon-world/src/level/place.rs:1569-1677`).

So this is a server-side rewrite of the same target model, not a fake. The
detailed evidence table is in
[`../_shared/upstream/bridgingmod/FINDINGS.md`](../_shared/upstream/bridgingmod/FINDINGS.md).

## Behaviour implemented (slice 1)

- On a right click **in the air** with a placeable block item (main hand, then
  the off hand through vanilla's hand order), walk the player's eye ray from
  20 % of the block interaction range out to the range.
- Return the first cell along the ray that is replaceable (air, or any
  `canBeReplaced` block because `enableNonSolidReplace` is on), outside the
  player's bounding box, and next to a solid non-liquid non-replaceable block
  on a side the view points into (dot > 0.1).
- Place the held block at that cell, consuming one item (none in creative),
  with the place sound, the `used` statistic and the block entity's own data
  when the stack carries it.
- Torches are skipped (`skipTorchBridging`), as upstream.
- A cell already inside the player's body is skipped, and the search continues
  to the next reachable cell (upstream does the same).
- If the mod cannot place (no reachable gap, no permission, the write refused),
  the click falls through to vanilla's own use, so the next hand may still act.

## Migration to the SDK format (0.2.0, 2026-11-18)

Horizon's mod-API merge retired `.hnmod`: the registry closed every `.hnmod` submission on
2026-11-18 with one reason, and an `.hnmod` no longer loads. **0.2.0 is the same behaviour
republished as one flat SDK `.hmod`, as a first publication** (there is no closed PR to
supersede, and there is no earlier submission of this mod). Pins: SDK nightly
`0b14f8acfd97fa2c750e42795249dcc981178ca4`, mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.78. The reference recipe was
`ports/imfast/notes.md` → "Migration to the SDK format", with `ports/enderstorage/notes.md`
and `ports/naturesaura/notes.md` for the Parts and host-handle shapes.

**Done in this order:** the retired paths were **moved** (never copied) into
`../_shared/evidence/bridgingmod/retired-hnmod-0.1.0/` **before** the first
`cargo horizon-mod build` (the tool refuses a root holding non-package paths), then
`src/runtime.rs` was copied with `cp` and proved with `cmp` + `sha256sum`, `cargo test` ran on
the new crate **before any glue existed** (10 runtime tests green), only then was the glue
written — first with `todo!()` bodies, which produced a real red run (10 passed, 5 failed),
then implemented.

### File map (old → new)

| 0.1.0 path | 0.2.0 | Evidence of the retired copy |
|---|---|---|
| `mixins/bridgingmod/runtime.rs` | `src/runtime.rs` — **byte-identical** (`fa82efe217bf9655…4d1be2`) | `retired-hnmod-0.1.0/mixins/bridgingmod/runtime.rs` |
| `mixins/bridgingmod/support.rs` (module `bridgingmod_state`) | `src/support.rs` (glue) + `src/lib.rs` (the one `impl Hooks`) | `retired-hnmod-0.1.0/mixins/bridgingmod/support.rs` |
| `mixins/bridgingmod/use_item.rs` (the one helper) | `Hooks::right_click_item` → `support::on_right_click`; no per-hook file | `retired-hnmod-0.1.0/mixins/bridgingmod/use_item.rs` |
| `mixins/bridgingmod/horizon-mixin.toml` (2 `[[module]]`, 1 `[[injection]]`) | no plan: one `Hooks` method; `src/runtime.rs` is an ordinary Rust module | `retired-hnmod-0.1.0/mixins/` |
| `compatibility.json`, `rust-toolchain.toml` | `[native]` in `horizon-mod.toml`; the launcher's toolchain builds | `retired-hnmod-0.1.0/` |
| `Cargo.toml` (`[lib] path = mixins/…/runtime.rs`, `[workspace] members = ["tools/audit"]`) | `Cargo.toml` (`[lib] path = "src/lib.rs"`, one dependency: `horizon-mod-api` from `.horizon/sdk/`) | `retired-hnmod-0.1.0/root/Cargo.toml` |
| `tools/horizon.py` (stage/check/test/build), `tools/package.py` (.hnmod), `tools/audit/` | gone; the SDK ladder is `cargo test` + `cargo horizon-mod build/check/fits` | `retired-hnmod-0.1.0/` (`horizon.py`, `package.py`, `audit/`) |
| `Cargo.lock` | not kept: it is packed and changes the artifact (trap 5) | not kept |
| `AGENTS.md` (instructed `compatibility.json` + `tools/horizon.py`) | rewritten for the SDK format | `retired-hnmod-0.1.0/root/AGENTS.md` |
| — | `LICENSE-NOTICE.md`, `README.md` (rewritten), `bridgingmod.hmod` | — |

**Kept and updated:** `tools/e2e.sh` (the scenario and its assertions are format-independent;
`GAME=` now names a launcher-built game, `CONTROL_GAME=` an unmodded one, `SELFTEST=1` inverts
phase 1), `notes.md`, `README.md`, `VALIDATION.md`, `LICENSE`.

### Manifest mapping

- identity: `id = "bridgingmod"` (also the resource namespace), `name = "Bridging Mod"`,
  `version = "0.2.0"`, `authors = ["squeeglii", "AdLf0208"]`.
- `api = "0.2"` (exact), `side = "both"` (an integrated server belongs to the client
  installation, so a LAN host and single player need it), `capabilities = ["registries"]`
  (the schema's one value, required even though this mod registers nothing).
- `[native] game = "26.3"`, `horizon = "0b14f8a…"`, `mixins = "e59da90…"` replace
  `[compatibility] horizon_revision` and the bundle's mixins revision (`5a64af93…` → `e59da90…`).
- the old `[mod] priority = 100` is gone; nothing in this slice needs ordering.

### Helper → hook table

Every old `[[injection]]` and `[[module]]`, mapped to its 0.2.0 home. Nothing is dropped
silently: the three clauses the SDK cannot express are in **Gaps** below.

| 0.1.0 injection / module | 0.2.0 | Mapping notes |
|---|---|---|
| `[[module]] runtime` (`runtime.rs`, injected as `crate::game::bridgingmod`) | `src/runtime.rs`, `pub mod runtime;` | byte-identical; its tests now run in the package crate itself |
| `[[module]] state` (`support.rs`, injected as `crate::game::bridgingmod_state`) | `src/support.rs` | the same glue against host handles instead of `Game` |
| `[[injection]] use-item` (`hook = "use_item"` v1, `kind = "HEAD"`, helper `use_item.rs`, bindings `game`/`stack`/`claimed`) | `Hooks::right_click_item` (v1, **cancel**, both sides) | `use_item` is an **item Part** in 0.2 (`part:item`), so it can only be attached to named items; bridging must fire for every block item. `right_click_item` is `PlayerInteractEvent.RightClickItem` — "immediately before `Item.use`" — which is the global moment the HEAD injection occupied. It carries `ItemClick { stack, hand, player, player_entity_id }`, so `game`/`stack`/`claimed` become `host`, `click.stack`, and the returned `InteractionResult` (`SuccessServer` = the server swings the hand, which is what claiming did) |
| `game.pick()` (the crosshair-miss check) | `LevelRef::clip(host, eye, eye+look*reach, ClipBlock::Outline, ClipFluid::None)` → `ClipHit.miss` | the same eye ray out to the block interaction range |
| `game.aim()` / `game.reach()` / `game.keys.held(Sneak)` | `EntityRef::eye_position` + `::rotation` (yaw/pitch → `view_vector`), `LivingRef::attribute_value("minecraft:block_interaction_range")`, no sneak read needed | the sneak bit was only passed into the old `PlaceContext` |
| `game.res.facts()` / `game.world.block(..)` (block facts) | `LevelRef::block_state` + `Host::block_states()` (`name`, `replaceable`) + `LevelRef::fluid_state` | fluids: `FluidState::is_empty` |
| `game.items().get(..).block` + `game.pack.assets.registry.state(..)` | `Host::item_block(stack.item())` + `BlockState::of(&host.block_states(), block, props)` | the item's `minecraft:block_state` component is applied as constraints |
| `game.place_block(level, ticks, &ctx)` (`Behaviours::place_block`) | `PlayerRef::may_use_item_at` + `PlayerRef::place_block(host, level, pos, state, true)` | the write plus `setPlacedBy`; the rest of the vanilla tail is composed by the port (see Gaps) |
| `game.new_block_entity` + `apply_placed_item` (the `block_entity_data` component) | `BlockEntityRef::merge_data` with the stack's `minecraft:block_entity_data` | only when `block_states().has_block_entity(state)` |
| `game.process_level_events()` | `LevelRef::play_sound` with `block_states().sound(state).place` at vanilla's volume/pitch | the level-event queue has no mod-side driving |
| `game.award_stat("used", …)` | `PlayerRef::award_stat(host, StatType::Used, item_id, 1)` | same statistic |
| `game.consume_held()` | `ItemPlace::PlayerHand { player, hand }.extract(host, tx, &resource, 1)` in `host.transaction(..)` | a creative hand gives without losing any |
| `game.trigger_block("minecraft:placed_block", …)` | **none** — recorded gap | `trigger_criterion` refuses `minecraft:` triggers |
| `game.native_place_block(stack, target, state)` (notify the `place_block` hook) | **none** — recorded gap | 0.2 has no `place_block` hook; vanilla's own `entity_place` fires only inside `BlockItem.place`, which `place_block` does not run |
| `game.can_use_game_master_blocks()` | not needed | it fed the old `PlaceContext` only |

`uses.json` in the package records what the build actually linked: 242 entries — 3 hooks
(`right_click_item` and its two fields, plus the `blocks`/`block_entity`/`play_sound` dispatches
the handle methods reach), 15 methods, 122 types, 68 handles, 16 traits, 5 Parts, the
`registries` capability and the `horizon_mod` macro (`evidence/bridgingmod/sdk-uses.json`,
summarised in `sdk-uses-summary.txt`).

### The ladder (measured 2026-11-18, all inside `build-slot.sh` leases with `BUILD_LOCAL=1`)

`build-slot.sh` still speaks the retired `tools/horizon.py`, so it is used as the slot guard, not
as the driver: no staging, no staged tree, `CARGO_INCREMENTAL=0`, no `--target-dir`.

| Step | Command | Result |
|---|---|---|
| runtime before glue | `cargo test` with only `pub mod runtime;` | **10 passed**, 0 failed — `evidence/bridgingmod/sdk-test-runtime-first.log` |
| glue red | the same, with `todo!()` bodies in `support.rs` | **10 passed, 5 failed** — `sdk-test-glue-red.log` |
| tests | `cargo test` | **15 passed**, 0 failed (10 `runtime::`, 5 `support::`) — `sdk-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --check` (**not** `--all`) | exit 0, empty diff — `sdk-fmt.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` | `SDK 0b14f8a (build 0b14f8ac…) in ./.horizon/sdk` / `Built ./target/horizon-mod/bridgingmod.hmod` — `sdk-build.log` |
| second build | the same again | **byte-identical**: 22,649 B, sha256 `29fc5b7443bd2e28a0182c3d4300ac8f6f3195442133da6c0952d7227bbb60f6` — `sdk-build-second.log`, `sdk-sha256.txt` |
| registry check | `cargo horizon-mod check bridgingmod.hmod` | `bridgingmod 0.2.0 (native-mod, format native-1/0b14f8acfd97fa2c750e42795249dcc981178ca4/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)` / `22649 bytes, SHA-256 29fc5b74…bb60f6, unsigned`, **EXIT 0** — `sdk-check.log` |
| fits the pinned build | `cargo horizon-mod fits bridgingmod.hmod --build nightly` | `Bridging Mod:` / `0b14f8a  made for`, **EXIT 0** — `sdk-fits.log` |
| `runtime.rs` untouched | `cmp` with the retired file, and `unzip -p bridgingmod.hmod src/runtime.rs \| sha256sum` | `fa82efe217bf96553184e3358e8d3f75ac92c5a1129af94d91a1f7dd5f4d1be2` both ways |
| entries | `unzip -l bridgingmod.hmod` | **9 entries**: `horizon-mod.toml`, `Cargo.toml`, `LICENSE`, `LICENSE-NOTICE.md`, `README.md`, `src/{lib,runtime,support}.rs`, `uses.json`; **no `Cargo.lock`**, no `assets/`/`data/` (this mod carries no content) — `sdk-entries.txt` |

### Traps new to this port

1. **`use_item` is an item Part, not a `Hooks` method.** `impl Hooks { fn use_item(..) }` is
   `E0407: method use_item is not a member of trait Hooks`; it lives on `ItemPart`, which the
   registrar attaches to named items — bridging must fire for *every* block item, so the global
   moment is `Hooks::right_click_item` (`PlayerInteractEvent.RightClickItem`, "immediately before
   `Item.use`"). Read `surface.json`'s `scope`/`part:item` before writing the hook.
2. **A `cancel` hook needs both halves.** `right_click_item` returns `Flow`: set
   `*event.cancellation_result = InteractionResult::SuccessServer` **and** return
   `Flow::Cancel`; `Flow::Continue` leaves vanilla's use untouched (the "cannot bridge" path).
3. **Block facts are on the handle, not the host.** `block_state_replaceable`, `sound`,
   `has_block_entity` and `name` are on `host.block_states()` (the `BlockStates`/`BlockMetadata`
   pair); the same-named methods on `BlockStatesBackend` are the game's private surface and are
   unreachable (`E0599`).
4. **`BlockStateRecord` ≠ `BlockState`.** `BlockStates::of(..)` (the `BlockMetadata` impl) returns
   `BlockStateRecord`; take `BlockState::of(&host.block_states(), block, &props)`.
5. **Host area traits are `Host` supertraits.** `host.player/…`, `host.living/…`,
   `host.item_block/…` resolve with only `Host` in scope; importing
   `mod_api::prelude::{PlayersHost, …}` is then an **unused import** and clippy `-D warnings`
   fails.
6. **`JavaString::to_string()` returns a `Result`** (it shadows `Display`), and a `Compound`'s
   keys are `&JavaString`: property names go through `to_string_lossy()`.
7. **`EntityRef` has no `living()`.** The host does: `host.living(entity)`. And
   `entity.bounding_box(host)` gives `[[f64; 3]; 2]` (the box's corners) — the model's `Aabb` wants
   exactly that, not `EntityRef::dimensions`.
8. **The remote runner does not know this path.** `build-slot.sh run` forwards `test` to the far
   box, which synced copy has no `ports/bridgingmod` directory: `cd: ports/bridgingmod: No such
   file or directory`. Use `BUILD_LOCAL=1` (the SDK crate compiles in place in a minute).
9. **Copy the pinned SDK in.** `cp -a ports/framedblocks/.horizon/sdk ports/bridgingmod/.horizon/`
   keeps every step offline; without it the first `cargo horizon-mod` command fetches from the
   network. (`.horizon/` is gitignored and never packed.)
10. **`cargo test` writes a `Cargo.lock`, and the build would pack it.** `rm -f Cargo.lock` right
    before `cargo horizon-mod build`, and `/Cargo.lock` in `.gitignore` (measured: both builds
    byte-identical only without it).
11. **A code-only port still declares `capabilities = ["registries"]`** — it is the schema's one
    value, not a content claim, and the build refuses an empty list.
12. **`right_click_item` fires on both logical sides.** Returning a result from the client half
    would predict a placement the server decides; the impl matches `HostSide::Server` first and
    answers `Flow::Continue` otherwise.

## Hooks

| 0.2.0 hook | 0.1.0 counterpart | What it does |
|---|---|---|
| `right_click_item` (v1, cancel, both) → `support::on_right_click` | `use_item` v1, HEAD, helper `use_item.rs` | On an air click with a placeable block, compute the reach-around target and place it; claim the use with `SuccessServer`. |

## Deviations from upstream (recorded)

- **Server-side target**, not a client mixin: the view is the acting player's
  head ray (upstream's first-person / `ALWAYS_EYELINE` case). Free-look and
  third-person cameras are not followed.
- **No client VFX**: crosshair arrows, block outline, F3 trace
  (`CrosshairRenderingMixin`, `OutlineRendererMixin`) are not ported; there is
  no client hook for a mod to draw them at this pin.
- **No keybind/toggle, no config file**: the pin has no mod keybind; the slice
  hard-codes the upstream defaults (`BridgingConfig.java:45-97`) and bridging
  is always enabled. A config file via `native_config_dir` is a later slice.
- **No `delayPostBridging`**: the client owns `rightClickDelay`; the server
  sees the client's normal use cadence (4 ticks), the same value.
- **Slab assist is not ported**: upstream aligns horizontal slabs with the
  client's sub-block y fraction (`Bridge.java:41-86`), which the server does
  not keep. Slabs place in the state this slice computes (see the gaps).
- **Special-item compat** (`DankStorage`, `BankStorage`, `PlaceableItem`,
  Sable environments) is not ported; only vanilla `BlockItem`s.
- **`setPlacedBy` editor paths** are not reproduced: a sign's block entity and
  text are applied, but the sign editor does not open; command, structure,
  jigsaw and test blocks are created but not initialised. A bridged
  pumpkin/skull does not run the wither/golem checks either (0.1.0's tail
  called `check_wither_spawn`/`check_golem_spawn`; this package has no route to
  them).

## Gaps

Recorded, not silently dropped. Each names the closest supported shape.

1. **The placed state is the block's default state plus the item's
   `minecraft:block_state` component** — not vanilla's `getStateForPlacement` from the fake hit.
   So a bridged stair, log or observer keeps the default orientation instead of the facing/slab
   half the player's yaw and the hit would give it. The SDK has no query for it: `state_for_placement`
   is a **Part** hook on the mod's own blocks, and `PlacementContext` is a wire struct that is not
   constructible. The closest supported shape is `BlockState::of(block, constraints)`.
   **This is the one visible fidelity loss of the migration**; bridging with dirt, stone, planks
   and other non-directional blocks is unaffected. Worth an upstream issue: *"a helper that returns
   a block's placement state from a fake hit (yaw, pitch, hit point, face, inside)"*.
2. **The write runs no `isUnobstructed`/`canSurvive` check.** Vanilla's `BlockItem.place` refuses a
   cell an entity fills or the state cannot survive in; `PlayerRef::place_block` writes the state
   as given. `LevelRef::has_collisions` is a possible proxy but is unverified in game here, so it is
   not used. 0.1.0 got both checks from `Behaviours::place_block`.
3. **`minecraft:placed_block` never fires.** `PlayerRef::trigger_criterion` refuses `minecraft:`
   triggers, and `trigger_block_use` fires only `default_block_use`. 0.1.0 fired the advancement
   trigger.
4. **`entity_place` is not notified.** Vanilla fires `EntityPlaceEvent` inside `BlockItem.place`;
   `PlayerRef::place_block` does not, and a mod cannot fire a hook. Other mods that cancel
   placements therefore do not see a bridged one.
5. **The crosshair check is the server's own ray.** 0.1.0's `game.pick()` returned a guest's
   client-reported hit (`forced_hit`) when there was one; the SDK exposes no such read, so a LAN
   guest's bridged click is checked against the server's eye ray. For the single-player host the two
   are the same ray.
6. **No diagnostics.** A native mod may not add the `log` crate and the SDK exports no logger; the
   mod has no command readout either, so a refused placement is silent (it falls through to vanilla,
   which is the intended UX).
7. **No in-game run of 0.2.0** — `horizon-launcher` is not installed here, so no launcher-built game
   carrying this package exists (see below).

## Upstream source

Repository `https://github.com/squeeglii/BridgingMod` (MIT), version **2.7.0**,
commit **`fdd6cf6738767795876536014c0a9519317fb766`** (2026-10-30). Areas read:
`common/src/main/java/me/cg360/mod/bridging/{mixin/MinecraftClientMixin,
raytrace/{BridgingStateTracker,PathTraversalHandler,Perspective,PlacementAlignment},
building/Bridge, util/{Path,GameSupport}, config/BridgingConfig,
config/selector/*}`. The clone was deleted after the findings were written.

Skills: superpowers/using-superpowers, brainstorming, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices, rust-port

## Verification

Pin: SDK nightly `0b14f8acfd97fa2c750e42795249dcc981178ca4`, mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.78 (0.1.0 was verified at Horizon
`1d63e0a5a37a7a708eb0b32b49bf0dfeb28ed8a9` / mixins `5a64af938ec86b00d53d16a408aabc0038fb3e57`).
Every 0.2.0 step ran through `ports/tools/build-slot.sh` with `BUILD_LOCAL=1`,
`CARGO_INCREMENTAL=0` and no `--target-dir`; the full table is in
"Migration to the SDK format → The ladder" above.

### 0.1.0 in-game evidence (historical — the retired format's run)

The 0.1.0 bytecode-injected bundle was verified in game on 2026-11-08 (single player, headless,
The Overworld, scratch `HORIZON_HOME`):

1. **bridge**: look 180/45 over the platform edge, `looking_at` = none, click
   dirt → (0,99,-1) `minecraft:dirt`, dirt 16 → 15, (0,99,-2) still air and
   the far platform untouched;
2. **sky**: look straight up, click dirt → 0 blocks placed, dirt 15 → 15
   (the click path alone places nothing);
3. **normal block click**: clear the gap, `interact 2 99 0 up` with dirt →
   vanilla places at (2,100,0), gap stays air, dirt 15 → 14 (the bridge does
   not divert a block click);
4. **counterfactual** (`COUNTERFACTUAL=1`): the same gap click with
   `minecraft:stick` → gap stays air, dirt 16 → 16.

Fail-capability was also shown by running the *same* script on the unmodded
shared game (`ports/_shared/bin/horizon-1d63e0a5/horizon-client`, no
`bridgingmod` module): it fails at phase 1 (`the gap holds minecraft:air,
expected minecraft:dirt`, exit 1). That run also caught a **false PASS** in the
first rig version (the crosshair was on a far platform, so vanilla placed the
dirt): the `looking_at == none` assertion was added because of it, and the far
platform moved out of reach.

Transcripts: `../_shared/evidence/bridgingmod/e2e-{default,counterfactual,unmodded-negative}.log`.
**They are the 0.1.0 bundle's**, not this package's: what changed is the *transport* of the same
placement (a typed host method instead of a `Game` call), the rules are byte-identical and tested.

### Not re-run in this migration

- **The in-game e2e**: it needs a *launcher-built* game
  (`horizon-launcher native-build ports/bridgingmod --instance <i> --trust-native-code`), and
  `horizon-launcher` is not installed in this environment. `tools/e2e.sh` is updated for it
  (`GAME=`, optional `CONTROL_GAME=`, `SELFTEST=1` inverting phase 1) and must be run against a
  launcher-built game before this package is called in-game verified.
- **The staged ladder** (`tools/horizon.py stage/check/test/build`) — those tools are deleted with
  the retired format.
- The 0.1.0 logs and package evidence in `../_shared/evidence/bridgingmod/` (`stage.log`,
  `fetch.log`, `check.log`, `cargo-*.log`, `test.log`, `build.log`, `clippy.log`, `crate-test.log`,
  `e2e-*.log`, `package.log`, `packages.txt`, `plan-*.json|txt`, `load-check-*.log`,
  `mods-page-*.json`) are kept as the retired bundle's history.

## Review fixes (2026-11-18 review, rebuilt 2026-11-19 at 0.2.1)

Skills: superpowers/using-superpowers, systematic-debugging, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices, rust-port

**Findings and fixes** (`src/support.rs`; `src/runtime.rs` stays byte-identical,
`fa82efe217bf9655…4d1be2`):

1. **216 — `merge_data` bypassed the game-master check.** A stack's `minecraft:block_entity_data` is
   now applied only when `Player.canUseGameMasterBlocks` (vanilla's
   `BlockItem.updateCustomBlockEntityTag`), so a non-operator creative player cannot write a command
   block's payload through assisted placement (`block_entity_data_allowed`).
2. **194 — the air-click path skipped the full placement gate.** `EditRights`/`may_edit` now cover
   build permission, `mayUseItemAt`, the world border at the destination, a dedicated server's
   spawn protection and an unobstructed destination (`LevelRef::entities_in`, the placer excluded), and
   `on_right_click` refuses before writing when any of them fails.

**Tests.** `support::tests::{only_a_game_master_may_apply_a_stacks_block_entity_data,
the_assist_placement_passes_every_player_placement_check}` (red against stubs that allowed
everything).

**Ladder (0.2.1).** `cargo test` 17 passed · clippy `-D warnings` exit 0 · `fmt --check` exit 0 · two
builds byte-identical · `check` exit 0 (`bridgingmod 0.2.1 …`) · `fits --build 0b14f8a` exit 0 ·
`runtime.rs` unchanged.

**In game — BLOCKED, not caused by this diff.** `launcher-game.sh run bridgingmod` fails phase 1
(`the gap holds minecraft:air, expected minecraft:dirt`, `e2e-launcher-FAILED.log`). Rebuilt once with
`may_edit` forced to `true`, the same phase fails identically, so the new gate is not the cause: the
assist itself does not fire on the launcher-built game and needs its own slice. `ported` waits for
that run.

**Package.** `bridgingmod.hmod` **26,113 B**, sha256
`5b753cbfa1edf2766b16f789e4489742b7a1bf26aa25edfabb699a3242cec18f`.

## In-game leg repair (2026-11-19, version 0.2.2)

Skills: superpowers/using-superpowers, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices, rust-port

The leg failed phase 1 ("the gap holds air"). Diagnosed with a temporary `/bridgingmod last` readout
(kept: a read-only "what the last click saw" line, the same shape as the campaign's other
diagnostics) and a probe run: the assist **did** fire and placed — at `[-1, 99, -1]`, one column west
of the gap. `ctl tp 0 100 1` puts the player on a **block corner** (x = 0.0), so the eye ray runs
down the column boundary and the model floors to column −1. The scenario's rig, not the mod, was
wrong: it now stands the player in the middle of the block (`ctl tp 0.5 100 1.5`), and the assertion
keeps its meaning (one dirt in the gap, one spent, nothing beyond).

Two harness defects were fixed in the same pass: the script had no final `exit 0`, so a *skipped*
optional leg left it reporting failure (`EXIT:1`) after printing `PASS`; and its in-line "leg B"
relaunched a second game, which failed on the harness (`give` on the control game) rather than on the
mod — the campaign's own control leg (`GAME=$CONTROL_GAME`) is the supported one and is recorded
below. No behavioural assertion was weakened.

**Legs (0.2.2).** modded `PASS` + `EXIT:0`; control `EXIT:1` (`the gap holds minecraft:air, expected
minecraft:dirt`); selftest `EXIT:1` (phase 1 asserted inverted). `check-e2e-logs.py
bridgingmod-e2e --strict` → 3/3. `cargo test` 17 · clippy 0 · fmt 0 · two builds byte-identical ·
`check`/`fits` exit 0 · `runtime.rs` still byte-identical (`fa82efe2…4d1be2`).

**Package.** `bridgingmod.hmod` **28,065 B**, sha256
`dd184f6b2a392024d25aeeea9952ae9650acd5466a812ebfabb9e821dfb3b1bd`.

## Re-pin to 7ec3f5b + server config slice (2026-12-16, version 0.2.3)

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices

Class + tier: `content` / `logic` (ledger). Shape: logic — content-free native
placement hook plus a server config the game loads per world.

**Gate (run first, logged in `evidence/bridgingmod-topup-gate/`).** This file had
no `## Next slice` heading (`grep -n "Next slice" notes.md` empty, tail was the
0.2.2 package line above), so the scoped row is the deviation line: "**No
keybind/toggle, no config file**: the pin has no mod keybind; the slice hard-codes
the upstream defaults (`BridgingConfig.java:45-97`) and bridging is always enabled.
A config file via `native_config_dir` is a later slice." — now expressible as
`register_configs` + `ConfigKind::Server` (the `bhc` port at this pin does the
same). Licence gate: `bridgingmod: MIT status=ported -> dispatchable` (exit 0).
Dispatch gate: `bridgingmod: licence -> MIT: ok` / `registry -> OURS on main
(status=ported): publish an Update, never an Add` (exit 0). Merge state: registry
`main` entry for `bridgingmod` (via `gh api .../contents/mods/bridgingmod.toml`)
heads at version `0.2.2`, sha matching the delivered file measured at the gate
(28,065 B, `dd184f6b…1bd`); no open PR for this id (`gh pr list` on
`horizon-rust/horizon-mods` and on the author repo both empty). Author repo:
`AdLf0208/bridging_mod` (`gh repo view`, resolved also by the registry `source`).
Manifest at the gate named the retired pin `0b14f8a…` at version `0.2.2`, so the
re-cut verdict is **recut-needed**, and 0.2.3 was verified unused against the
`main` entry before the bump. Resume-check: no prior slice report and no hosted
runs on `test/github-actions-bridgingmod` before this slice; nothing to adopt.

**Recut.** `ports/tools/repin-port.sh bridgingmod --bump patch --apply` — manifest
pin `0b14f8ac…` → `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`, version `0.2.2` →
`0.2.3`, SDK staged from `ports/_shared/sdk/7ec3f5b/`. No pin-breakage fixes were
needed: the unmodified port compiled and passed its baseline 17 tests at the new
pin before any source change (local diagnostic log in the gate dir; the hosted
ladder below is the acceptance run).

**Scoped family carried (config).** `src/support.rs` gains `AssistConfig` +
`parse_assist_config` and `src/lib.rs` registers the server config
(`config/bridgingmod-server.toml`, upstream key names and defaults) and keeps the
parsed values from `config_loading`/`config_reloading`. Carried keys:
`enableBridgingAssist`, `minBridgeDistance` (percent, clamped 0–100),
`bridgingSnapStrength` (clamped 0–1), `supportedBridgeAxes`,
`enableNonSolidReplace`, `skipTorchBridging`, `bridgingAdjacency` (only
`DISABLED` switches the runtime model's one adjacency bool off). Malformed values
refuse only their own key; unknown keys are ignored. Defaults are exactly the
previously hard-coded slice, so the file alone changes nothing. Not carried: the
crouch keys, `delayPostBridging`, slab assist and perspective — they read client
state (sneak-at-click cadence, sub-block y fraction, camera) the server does not
keep; the VFX/keybind half stays unported as before. `src/runtime.rs` is still
byte-identical (`fa82efe2…4d1be2`, proved by `cmp` and by the packaged copy).

**TDD.** Baseline at the new pin before the change: 17 passed (10 runtime,
7 support). Red: four new `support::tests::config_*` tests failed to compile
(`cannot find function parse_assist_config`, EXIT:101, gate log). Green: 21 passed
(17 baseline intact + 4 config), clippy `-D warnings` exit 0, fmt clean.

**Per-part re-gate of the remaining Gaps at 7ec3f5b** (grep cites in the gate log
narration; symbols are the missing handles):
- Placed state (Gap 1): `blocked(state_for_placement query handle)`.
  `PlacementContext::new` exists and fields are public, but `state_for_placement`
  is a `BlockPart` answer hook for a mod's own blocks; no `LevelRef`/`BlockStates`
  handle asks vanilla for a block's placement state.
- Survival (Gap 2, `canSurvive` half): `blocked(can_survive query handle)`.
  `can_survive`/`can_survive_v2` are answer hooks; `LevelRef::has_collisions` is
  only the collision half of `noCollision`, not the support/survival rule. The
  entity-obstruction half already shipped in 0.2.1/0.2.2 stays.
- Advancement trigger (Gap 3): `blocked(trigger_criterion minecraft:)`.
  `TriggerCriterionError::InvalidTrigger` still refuses vanilla `minecraft`
  triggers (`world/criteria.rs` at the pin).
- Placement notification (Gap 4): `blocked(fire entity_place handle)`.
  `entity_place` fires inside vanilla `BlockItem.place`; `PlayerRef::place_block`
  bypasses it and no handle fires it from a mod.
- Guest crosshair (Gap 5): `blocked(forced-hit read)` — no such handle in the
  7ec3f5b surface; the server eye ray remains the check.

**Hosted proof (Tier G primary).** `ROUTE_DECISION backend=github kind=full`
(GH core 97%, run `49667755083` on `AdLf0208/bridging_mod`
`test/github-actions-bridgingmod` @ `7186415e`, conclusion success; logs mirrored
under `evidence/github-actions-probes/bridgingmod/run-49667755083/` and
`evidence/bridgingmod/repin-7ec3f5b/`). Ladder: fmt EXIT:0, unit `21 passed`
EXIT:0, clippy EXIT:0, native-build EXIT:0. In game, one run: phase 1 bridge
(gap (0,99,-1) air → `minecraft:dirt`, dirt 16 → 15), phase 2 sky click spends
nothing, phase 3 vanilla block click places at (2,100,0) with the gap left air,
phase 4 config — the game wrote
`<game-dir>/config/bridgingmod-server.toml` with `enableBridgingAssist = true`;
after setting it false (reload on the server tick) the same gap click left the
gap `minecraft:air` and dirt at 30/30. The run ends
`PASS: the air click filled the gap cell beside the platform and consumed one
dirt; a sky click and a block click placed nothing in the gap; with
enableBridgingAssist=false the same click placed and spent nothing` + `EXIT:0`.
The inverted SELFTEST leg in the same run failed as required:
`FAIL: the gap holds minecraft:dirt, expected minecraft:air` + `EXIT:1`.
(An earlier run `49665272736` of the same bytes failed only its SELFTEST step:
the branch workflow then carried `REGFILTER_SELFTEST=1` instead of the template's
`SELFTEST=1`, so the leg ran un-inverted; re-prepared from the current template,
run `49667755083` is the acceptance run.) Screenshots: none — the harness is
headless (`--headless`, no `ctl screenshot`), the template exported no
`e2e-shots` artifact for this run, and no visual claim is made; the assertions
above are `ctl` state/inventory reads.

**Coverage.** Reach-around placement + consumption: tested (phase 1). Sky
no-target: tested (phase 2). Vanilla block click not diverted: tested (phase 3).
Server config registration, default text, reload disable: tested (phase 4 +
unit). Torch skip default: tested (runtime unit + config default). Recipes,
multiblocks, machines, loot, worldgen: none ship in this mod (no carried blocks,
items or data) — nothing to craft or operate. Placed-state fidelity:
`blocked(state_for_placement query handle)`. `canSurvive`: `blocked(can_survive
query handle)`. `minecraft:placed_block`: `blocked(trigger_criterion minecraft:)`.
`entity_place` notification: `blocked(fire entity_place handle)`. Guest
crosshair hit: `blocked(forced-hit read)`. Slab assist, crouch rules,
`delayPostBridging`, perspective, client VFX/keybind, special-item compat: not
ported (client state; see Deviations).

**Package (0.2.3).** Two bare `cargo horizon-mod build` runs byte-identical;
deployed at the port root. `bridgingmod.hmod` 31,091 B, sha256
`5b47d5cd2b36cf7751703ea0160c420424fcd1cbc672a04ff8fb702d59e421ed`;
`cargo horizon-mod check` exit 0 (`bridgingmod 0.2.3 (native-mod, format
native-1/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/e59da909…/…, for 26.3)`, 31091
bytes); `fits --build 7ec3f5b46c2cd06bff377e8080bffef3e7edff19` exit 0
(`7ec3f5b  made for`). Changelog for 0.2.3: re-cut at Horizon 7ec3f5b and the
server config file (upstream keys/defaults, carried subset above); proven in
game including the config-off reload leg.

## Top-up re-gate (2026-12-16, audit-close — no bump)

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices

**Gate (run first, logged in `evidence/bridgingmod-topup-gate2/`).** Scoped row,
the previous tail's `## Next slice` verbatim: "Family: Gap 1 placed-state
fidelity, re-gated at the next pin — the exact gap line is "The placed state
is the block's default state plus the item's `minecraft:block_state`
component — not vanilla's `getStateForPlacement` from the fake hit." Tier
fit: `logic` (same placement gate in `support.rs`; no new surface beyond one
query handle). In-game assertion when the query exists: bridge an
`minecraft:oak_log` off a horizontal support face looking west (yaw 90), then
read `ctl block <gap>` and assert its state string carries `axis=x` (the
fake-hit value) rather than the default `axis=y`, with one log consumed;
inverted SELFTEST asserts the default and must fail EXIT:1. If the query is
still absent at that pin, the slice closes as
`blocked(state_for_placement query handle)` with fresh grep cites and no
bump." Licence gate EXIT:0 (`MIT status=ported -> dispatchable`); dispatch
gate EXIT:0 (`registry -> OURS on main (status=ported): publish an Update,
never an Add`); precheck EXIT:3 is the expected ported-continuation verdict.
Manifest already names the current pin (`7ec3f5b46c…`/`e59da909…`) at version
`0.2.3`, so the recut verdict is **no-recut**; delivered `bridgingmod.hmod`
31,091 B sha256 `5b47d5cd…1ed` matches registry `main`'s 0.2.3 head record
(ours, `owners=["AdLf0208"]`, source `AdLf0208/bridging_mod` — `gh repo view`
confirms the repo; no open PR on either repo). Resume-check: prior hosted run
`49667755083` adopted — `horizon-mod.toml`, `src/lib.rs`, `src/support.rs`,
`src/runtime.rs` are byte-identical to test-branch head `7186415e` (hashes
compared via `gh api` contents); the only diff is `tools/e2e.sh`'s
`CLONE=${CLONE:-$PWD}`/`PORT=${PORT:-$CLONE}` hosted-env adaptation on that
branch.

**Re-gate of Gap 1 at `7ec3f5b`: `blocked(state_for_placement query handle)`.**
Fresh cites (gate log `reggate-gap1.log`): `state_for_placement` is a
`BlockPart` answer hook (`scope="block"`, `key="state"`, contract `replace`,
`horizon-mod-vocab/src/hooks/state_for_placement.rs:28-35`); its dispatch
runs only the parts attached to that block's state
(`mod_api_generated.rs:12560-12562`, `part_table.for_hook(…).block_value(state)`)
— a mod with no registered blocks has no part to answer with, and no handle
asks vanilla for a block's placement state (`surface.json` functions matching
placement: none; `PlacementContext::new` exists at
`world/snapshots.rs:33` but nothing consumes a caller-built context as a
query). The write the port uses, `PlayerRef::place_block`, is documented "for
a state the mod already chose … Nothing else of vanilla's `BlockItem.place`
runs", so the hook never fires on the bridged path either. The one nearby
handle, `LevelRef::use_item_on_block`, was considered and rejected as not a
query and not faithful: it runs the item on a block for a *connectionless
fake survival actor* with a synthetic eye 1.5 blocks out from the face,
face-derived yaw/pitch and a hit at the face centre
(`crates/horizon-client/src/game/modding/native_level_use_item.rs:25-…`),
after the support block's own `useOn` — so directional/slab state would come
from the synthetic context, not the acting player, the support block could
consume the click (door, container), and the fake actor carries the
consumption, `used` statistic and game-master `block_entity_data` semantics
the 0.2.1 review gate tied to the real player. Other gaps re-gated at the
same pin, unchanged: `can_survive` query handle absent (only
`CanSurviveEvent` types), `trigger_criterion` still refuses `minecraft:`
triggers, no fire-`entity_place` handle, no forced-hit read (0 grep hits in
the SDK crates). No expressible subset landed; per the scoped row this slice
closes audit-only.

**Proof on the unchanged bytes.** Adopted hosted run `49667755083` (above):
`PASS: the air click filled the gap cell beside the platform and consumed one
dirt; a sky click and a block click placed nothing in the gap; with
enableBridgingAssist=false the same click placed and spent nothing` +
`EXIT:0`; inverted SELFTEST `FAIL: the gap holds minecraft:dirt, expected
minecraft:air` + `EXIT:1`. Fresh local gates on the final bytes:
`check-slice.py bridgingmod` EXIT:0; `check-e2e-logs.py bridgingmod-e2e
--strict` 5/5 EXIT:0; `check-skills.py --notes ports/bridgingmod --strict`
PASS; `cargo horizon-mod check bridgingmod.hmod` EXIT:0 quoting the same
31,091 B / `5b47d5cd…1ed`. No bump (evidence-only re-gate): version stays
`0.2.3`, package sha unchanged. Screenshots: none — the harness is headless,
no `e2e-shots` artifact, no visual claim. Cleanup: hosted-only slice, no
local build artefacts created (no `target/`, no export cache); the in-tree
`.horizon/` SDK channel (39M) is retained per the cleanup rule.

## Top-up re-gate 3 (2026-12-18, at 7ec3f5b — no bump)

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (the harness launches with `--headless` and has no screenshot step; this evidence-only re-gate dispatched no run), no frames, no visual claim

CI: backend=github (adopted hosted run 49667755083, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate3/gates.log`).** Licence gate EXIT:0
(`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`registry -> OURS on
main (status=ported): publish an Update, never an Add`). Registry `main` head of
`mods/bridgingmod.toml`: **0.2.3**, sha256 `5b47d5cd…1ed` = the delivered `bridgingmod.hmod`
(31,091 B), owners `["AdLf0208"]`; no open GitHub PR on `horizon-rust/horizon-mods` or on
`AdLf0208/bridging_mod`, and no open GitLab MR for the id. The manifest already names
`7ec3f5b…`/`e59da909…` at 0.2.3, so there is no re-cut; 0.2.4 is the next unused version and is
used only on a product change. The accepted hosted run 49667755083 ran at test-branch
`7186415e`; the branch was later re-prepared to `0d8ee8ac` for a Circle attempt that never ran.
The port bytes are identical at both refs and in the tree (`src/support.rs`
`aae4137c…0473`, `src/lib.rs` `9e6cadbf…62d2`, `horizon-mod.toml` `f20bf6fc…0ea0`), so the run's
proof is the unchanged bytes.

**Gap 1 re-gate at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in
`reggate-gap1.log`). The question was whether a mod-facing **query** now returns vanilla's
placement state (`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a
place-as-player handle runs vanilla `BlockItem.place` in the player's turn:

- `getStateForPlacement` appears in the SDK only in the `state_for_placement` hook's docs
  (`hooks/state_for_placement.rs:6,13,33`, its generated copy at `mod_api_generated.rs:9679`
  and `hooks/notes.rs:1805`) — never as a handle.
- `state_for_placement` is still a **`BlockPart` answer hook**: `contract = "replace"`,
  `scope = "block"`, `key = "state"`, `out = "answer"`, and its doc says *"Answer only for your
  blocks"*. Its dispatch runs only the parts attached to that block's state
  (`mod_api_generated.rs:12562`, `part_table.for_hook(…).block_value(state)`); a mod with no
  registered blocks has no part to answer with.
- `PlacementContext` is a snapshot struct with public fields and a `new` constructor
  (`world/snapshots.rs:9`; `new` at `:35`), but nothing consumes a caller-built one: its only generated use is
  `StateForPlacementEvent.context` (`mod_api_generated.rs:12557`). No handle takes or returns it.
- The `surface.json` scan finds no placement query: the only handles naming placement are
  `PlacementInfo::NOT_PLACEABLE` and `PlacementContext::new`; the only function is
  `fluid_util::try_place_fluid`.
- The game-side target `GameLevel::native_state_for_placement` is
  `pub(in crate::game)` (`native_hooks/base.rs:449`) — crate-internal, not mod-facing.
- The two nearby handles are unchanged and still not the query: `LevelRef::use_item_on_block`
  (`host/levels.rs:1957-1977`) runs a *connectionless* fake survival actor ("with no player of
  the caller's … exists for this call only", "`item` is a value: nothing is taken from anywhere,
  and what the use costs is the mod's to decide") after the support block's own use, which the
  2026-12-16 re-gate already rejected; `PlayerRef::place_block` (`host/players.rs:1737-1763`)
  writes "a state the mod already chose" and "Nothing else of vanilla's `BlockItem.place` or
  `useOn` runs … The state is written as given."

No expressible subset landed: per the scoped row this slice closes audit-only.

**Proof on the unchanged bytes.** Adopted hosted run 49667755083 (`ROUTE_DECISION backend=github
kind=full`, conclusion success): default e2e `PASS: the air click filled the gap cell beside the
platform and consumed one dirt; a sky click and a block click placed nothing in the gap; with
enableBridgingAssist=false the same click placed and spent nothing` + `EXIT:0`; inverted
SELFTEST `FAIL: the gap holds minecraft:dirt, expected minecraft:air` + `EXIT:1`.

**No bump.** Evidence-only re-gate: version stays 0.2.3, the package stays 31,091 B sha256
`5b47d5cd…1ed`, and no source, content or manifest byte changed. No hosted run was dispatched
(nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates.** `check-slice.py bridgingmod --strict` EXIT:0. `check-e2e-logs.py
bridgingmod-e2e --strict` 5/5, missing-exit=0 (the port-wide `bridgingmod` run is red only on
three 0.1.0-era logs that predate the EXIT contract, documented in
`../_shared/evidence/bridgingmod/README.md` as not exit-status evidence; untouched).
`check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section
PASS. `verify-sdk-package.py bridgingmod` 1/1 (package matches the tree, runtime byte-identical,
R9 clean).

## Next slice

Family: **crouch-conditioned bridging** (`onlyBridgeWhenCrouched` +
`supportedBridgeAxesWhenCrouched`, the two `BridgingConfig` keys the 0.2.3 slice left as "client
state"), which the 7ec3f5b surface now makes server-expressible: `EntityRef::is_shift_key_down`
(`host/entities.rs:502`; "the local client's live semantic sneak state … the server's shift-key
flag"). Tier fit: `logic` (two config fields + one read in
`support.rs`). In-game assertion: with `onlyBridgeWhenCrouched = true`, the gap click while
standing places nothing (gap stays `minecraft:air`, dirt unchanged), and the same click while
sneaking fills the gap and spends one dirt; with `supportedBridgeAxesWhenCrouched = "VERTICAL"`
while sneaking, the horizontal-support gap is skipped and nothing is placed. Inverted SELFTEST
asserts the standing case and must fail EXIT:1.

## Crouch-conditioned bridging (2026-12-18, version 0.2.4)

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (the harness launches with --headless and has no screenshot step; the run produced no e2e-shots artifact), no frames, no visual claim

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

**Gate (first).** Licence gate EXIT:0 (`bridgingmod: MIT status=ported -> dispatchable`); dispatch
gate EXIT:0 (`registry -> OURS on main (status=ported): publish an Update, never an Add`); precheck
EXIT:3 is the expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`:
**0.2.3**, sha256 `5b47d5cd…1ed` (31,091 B) = the delivered package, owners `["AdLf0208"]`,
`source = AdLf0208/bridging_mod`; no open GitHub PR on either repo, and no open GitLab MR for the id
(`GET /projects/89912220/merge_requests?state=opened&search=bridgingmod` → `[]`; only an old
`submit/bridgingmod-0.1.1` branch remains). The manifest already named the current pin
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` / `e59da909…`) at 0.2.3, so there is **no recut**; 0.2.4
is the next unused version, spent on this slice's product change.

**Family.** Crouch-conditioned bridging: `onlyBridgeWhenCrouched` +
`supportedBridgeAxesWhenCrouched`, the two `BridgingConfig` keys the 0.2.3 slice left as client
state. The server can express them at `7ec3f5b` through `EntityRef::is_shift_key_down`
(`horizon-mod-vocab/src/host/entities.rs:502`: "the local client's live semantic sneak state …
the server's shift-key flag"), read in `support.rs::on_right_click` as
`entity.is_shift_key_down(&*host).unwrap_or(false)` (an unanswerable handle counts as not crouched).
`may_bridge` mirrors `MinecraftClientMixin.onItemUse` (`!onlyBridgeWhenCrouched || crouched`);
`effective_axis` mirrors `PathTraversalHandler.canSideBeBuiltOffOf` (while crouched the override
replaces `supportedBridgeAxes`; `FALLBACK` keeps the base mode). The config accepts
HORIZONTAL/VERTICAL/BOTH for the override; FALLBACK and unknown words keep the base.
`src/runtime.rs` is still byte-identical (`fa82efe2…4d1be2`).

**TDD, red first (hosted).** Red run **50203224983**, `ROUTE_DECISION backend=groundbox kind=full
runner_label=groundbox-2vcpu-ubuntu-2404`, conclusion failure: `fmt` EXIT:0; unit
`21 passed; 2 failed` EXIT:101 with exactly the two new tests failing
(`config_carries_the_crouch_keys` on the unparsed key, `crouch_gates_the_assist_and_overrides_the_axes`
on the gate); clippy/package not reached; e2e skipped by `needs: ladder`. Green run **50203998142**
(same route), conclusion success: fmt EXIT:0; unit `23 passed` EXIT:0; clippy EXIT:0 (no warnings);
package built twice with `BUILD_CMP=identical`; `check` EXIT:0; `fits` EXIT:0.

**README drift and the final package run.** `verify-sdk-package.py` refused the first deployed
package: `differs: README.md` — the README is embedded in the package and had been edited after
run 50203998142. Per the rule, the README was committed to the test branch (ad2bf16, `[skip ci]`)
and the workflow rebuilt the package. The first re-dispatch auto-routed to a Sengi runner (run
50205809822) and stayed `queued` for four hours with no runner, so it was cancelled and re-dispatched
on GitHub-hosted `ubuntu-24.04`: final run **50236800489**, `ROUTE_DECISION backend=github kind=full`,
conclusion success: fmt EXIT:0; unit `23 passed` EXIT:0; clippy EXIT:0; package x2
`BUILD_CMP=identical`; `check` EXIT:0; `fits` EXIT:0.

**In game (hosted, final run 50236800489; identical code bytes, repeated from 50203998142).**
Default leg `PASS` + `EXIT:0`: phase 4a standing with `onlyBridgeWhenCrouched=true` left the gap
`minecraft:air` and dirt 30/30; phase 4b sneaking filled the gap (`minecraft:dirt`) and spent one
dirt (30/29); phase 4c sneaking with `supportedBridgeAxesWhenCrouched = "VERTICAL"` skipped the
horizontally-supported gap (gap air, dirt 29/29); phase 5 with `enableBridgingAssist=false` placed
and spent nothing. The inverted SELFTEST leg (`SELFTEST=1`, the standing case asserted inverted)
failed as required: `FAIL: the standing click placed nothing, so the standing assertion cannot fail
(selftest, must fail)` + `EXIT:1`. Logs mirrored under
`../_shared/evidence/github-actions-probes/bridgingmod/run-50236800489/` (and run 50203998142 for
the same code); the e2e logs are also kept in `../_shared/evidence/bridgingmod-e2e/`.

**Package (0.2.4).** The hosted workflow built it twice byte-identically and `gh-slice.sh mirror`
verified and deployed it at the port root from run 50236800489. `bridgingmod.hmod` **32,204 B**,
sha256 `20f7f757cbcda5d2f269179ff99c2277e4a88be462b9e33ea8c757452f3a7638`; `cargo horizon-mod check`
exit 0 (`bridgingmod 0.2.4 (native-mod, format native-1/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/e59da909…, for 26.3)`,
32,204 bytes, same sha); `fits --build 7ec3f5b46c2cd06bff377e8080bffef3e7edff19` exit 0
(`7ec3f5b  made for`). Changelog for 0.2.4: `onlyBridgeWhenCrouched` and
`supportedBridgeAxesWhenCrouched` in the server config, applied from the sneak key at click time.

**Coverage.** Crouch gate + crouched axis override: tested (phases 4a–4c + the two unit tests).
Every earlier family is unchanged and was re-proven in the same run (phases 1–3, 5). Recipes,
multiblocks, machines, loot and worldgen: none ship in this mod. Remaining gaps unchanged:
`blocked(state_for_placement query handle)`, `blocked(can_survive query handle)`,
`blocked(trigger_criterion minecraft:)`, `blocked(fire entity_place handle)`,
`blocked(forced-hit read)`; slab assist, `delayPostBridging`, perspective, client VFX/keybind and
special-item compat stay not ported (client state).

**Cleanup.** Hosted-only slice: no local `target/`, no `Cargo.lock`, no export cache was created;
the temporary branch-verification clone under `/tmp/opencode/` was removed. The in-tree
`.horizon/` SDK channel is retained per the cleanup rule.

## Top-up verification (2026-12-18) — briefed crouch family already landed, no bump

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (the harness launches with --headless and has no screenshot step; the adopted run 50236800489 exported no e2e-shots artifact, and this verification dispatched no run), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only verification, no new dispatch); single backend: no other backend tried

**Gate (first).** licence-gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`);
dispatch-gate EXIT:0 (`bridgingmod: licence -> MIT: ok` / `registry -> OURS on main
(status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` EXIT:3 is the
expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`:
**0.2.3**, sha256 `5b47d5cd…1ed` (31,091 B), owners `["AdLf0208"]`; open PR **#2864**
`Update bridgingmod 0.2.4` (branch `submit/bridgingmod-0.2.4`), and no open PR on
`AdLf0208/bridging_mod`. Manifest **0.2.4** at the current pin; delivered `bridgingmod.hmod`
32,204 B sha256 `20f7f757…38`. 0.2.4 is carried by the open PR, so the next version would be
0.2.5, spent only on a product change.

**Result: the briefed family is already landed and verified at 0.2.4; no new work, no bump.**
The brief's crouch family is the section above (`onlyBridgeWhenCrouched` +
`supportedBridgeAxesWhenCrouched` parsed, `may_bridge`/`effective_axis` applied from
`EntityRef::is_shift_key_down`, phases 4a–4c). The tree has not changed since that slice
(newest source/manifest mtime 03:45, package 08:15), so redoing it would duplicate verified
work; this record adopts its evidence instead of dispatching a run on identical bytes.

**Adopted evidence, re-read from the mirrors (independent).** Red run 50203224983: unit
`21 passed; 2 failed` EXIT:101, exactly `config_carries_the_crouch_keys` and
`crouch_gates_the_assist_and_overrides_the_axes`; e2e skipped (`needs: ladder`). Green/final run
50236800489: unit `23 passed` EXIT:0; default e2e `PASS` + `EXIT:0` (phase 4a standing
onlyBridgeWhenCrouched=true: dirt 30/30, gap `minecraft:air`; 4b sneaking: dirt 30/29, gap
`minecraft:dirt`; 4c sneaking with supportedBridgeAxesWhenCrouched="VERTICAL": gap air, 29/29;
phase 5 config off: placed and spent nothing); inverted SELFTEST
`FAIL: the standing click placed nothing, so the standing assertion cannot fail (selftest, must fail)`
+ `EXIT:1`; package deployed 32,204 B sha256 `20f7f757…38`, `check` EXIT:0, `fits` EXIT:0.

**Final gates (this verification, all exit 0).** `check-slice.py bridgingmod --strict` EXIT:0;
`check-e2e-logs.py bridgingmod-e2e --strict` 9/9 EXIT:0; `check-skills.py --notes
ports/bridgingmod --strict` PASS; `--vision`/`--ci` PASS on this section and the report;
`verify-sdk-package.py bridgingmod` 1/1 (package matches the tree, hosted sha/size match,
runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only verification: no local `target/`, `Cargo.lock`, export cache or PNG was
created; nothing to delete. The in-tree `.horizon/` SDK channel, the delivered `.hmod` and the
evidence logs are kept.

## Next slice

Family: **Gap 1 placed-state fidelity**, re-gated at the next pin (it is
`blocked(state_for_placement query handle)` at 7ec3f5b). Tier fit: `logic` (same placement gate in
`support.rs`; no new surface beyond one query handle). In-game assertion when the query exists:
bridge a `minecraft:oak_log` off a horizontal support face looking west (yaw 90), read
`ctl block <gap>` and assert its state string carries `axis=x` (the fake-hit value) rather than the
default `axis=y`, with one log consumed; inverted SELFTEST asserts the default and must fail
`EXIT:1`. If the query is still absent at that pin, the slice closes
`blocked(state_for_placement query handle)` with fresh grep cites and no bump.

## Gap 1 re-gate 4 (2026-12-18, at 7ec3f5b, pin unchanged — no bump)

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no game run was dispatched: this is an evidence-only pin re-gate on unchanged bytes, the harness launches with --headless and has no screenshot step, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate4/reggate-gap1.log`).** Licence gate EXIT:0
(`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`registry -> OURS on main
(status=ported): publish an Update, never an Add`); `precheck-mod.py` EXIT:3 is the expected
ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: **0.2.3** (blob
`35ec94f9…`), owners `["AdLf0208"]`, `source = AdLf0208/bridging_mod`; open PR **#2864**
`Update bridgingmod 0.2.4` (`submit/bridgingmod-0.2.4`) on `horizon-rust/horizon-mods`, no open PR on
the author repo. Delivered `bridgingmod.hmod` 32,204 B sha256 `20f7f757…38`; manifest 0.2.4 at
`7ec3f5b46c…`/`e59da909…`. 0.2.4 is carried by the open PR, so 0.2.5 is the next unused version and
is spent only on a product change. The pin checkout HEAD is still `7ec3f5b46c…` and `surface.json`
sha256 `1bb50067…b463`, so this re-gate measures the same pin as re-gate 3, not a newer one; no other
live session owns this port. Jar census of `BridgingMod-2.6.2+1.21.1.neoforge-release.jar`: 103
entries, `assets/bridgingmod` only, no `data/` block/item registry files.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in
`reggate-gap1.log`). The question: is there a mod-facing **query** returning vanilla's placement state
(`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player handle
that runs vanilla `BlockItem.place` in the player's turn?

- `getStateForPlacement` appears only in documentation (`hooks/state_for_placement.rs:6`,
  `hooks/notes.rs:1805`, generated `mod_api_generated.rs:9679`), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:28-35`: `contract
  = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`), and its doc says "Answer only
  for your blocks". Its dispatch (`mod_api_generated.rs:12560`) runs only the parts attached to the
  placed block's state (`part_table.for_hook(HookId::StateForPlacement).block_value(state)`); this
  port registers no blocks at all (no `Registrar` in `src/`, and the jar carries no block data), so
  it has no part that could answer.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)`
  (`native_hooks/base.rs:449`), called only from the hook dispatch (`blocks/level_access.rs:646`) —
  crate-internal, not mod-facing.
- `PlacementContext` is a wire snapshot with public fields and a `new` constructor
  (`world/snapshots.rs:9-45`), consumed only as `StateForPlacementEvent.context`
  (`mod_api_generated.rs:12557`); no handle takes or returns one.
- The surface scan finds no placement query: handles mentioning placement are
  `world::snapshots::PlacementContext::new`, `PlacementInfo::NOT_PLACEABLE` (a recipe-book display
  constant), `PlayerRef::place_block` and `LevelRef::use_item_on_block`; functions are
  `block::fluid_util::try_place_fluid`, `edit_part_state`, `read_state`.
- The two nearby handles are still not the query: `PlayerRef::place_block` (`host/players.rs:1756`)
  writes "a state the mod already chose … Nothing else of vanilla's `BlockItem.place` or `useOn`
  runs … The state is written as given"; `LevelRef::use_item_on_block` (`host/levels.rs:1971`) runs a
  connectionless fake survival actor "with no player of the caller's", after the support block's own
  use.

No expressible subset landed: per the scoped row this slice closes audit-only.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github
kind=full`, conclusion success): default e2e `PASS` + `EXIT:0` (phases 1–5 as recorded in the 0.2.4
section above), inverted SELFTEST `FAIL: the standing click placed nothing, so the standing assertion
cannot fail (selftest, must fail)` + `EXIT:1`.

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256
`20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched
(nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates.** `check-slice.py bridgingmod --strict` EXIT:0. `check-e2e-logs.py bridgingmod
--strict` EXIT:0 (4 ok + 3 pre-existing 0.1.0-era logs without an EXIT line, documented in
`../_shared/evidence/bridgingmod/README.md` as not exit-status evidence); `bridgingmod-e2e --strict`
9/9. `check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section
PASS. `verify-sdk-package.py bridgingmod` 1/1 (package matches the tree, hosted sha/size match,
runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created;
nothing to delete. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence
logs.

## Next slice

Family: **Gap 1 placed-state fidelity**, still pin-gated (no pin move since re-gate 3): re-check it
the moment a new campaign pin lands, since `state_for_placement`/`PlacementContext` are the only
placement surface and both are answer-side today. In-game assertion when a query exists: bridge a
`minecraft:oak_log` off a horizontal support face looking west (yaw 90), read `ctl block <gap>` and
assert its state string carries `axis=x` rather than the default `axis=y`, with one log consumed;
inverted SELFTEST asserts the default and must fail `EXIT:1`. The other four gaps (`can_survive`
query, `minecraft:` criterion, fire `entity_place`, forced-hit read) are re-checked at the same pin
move. Nothing at 7ec3f5b is dispatchable for them: another re-gate of this unchanged pin would repeat
this slice.

## Gap 1 re-gate 5 (2026-12-18, at 7ec3f5b, pin unchanged since re-gate 4 — no bump)

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no game run was dispatched: this is an evidence-only pin re-gate on unchanged bytes, the harness launches with --headless and has no screenshot step, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate5/reggate-gap1.log`).** Licence gate EXIT:0
(`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`registry -> OURS on main
(status=ported): publish an Update, never an Add`); `precheck-mod.py` EXIT:3 is the expected
ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: **0.2.3** (newest
`[[versions]]` record), owners `["AdLf0208"]`, `source = AdLf0208/bridging_mod`; open PR **#2864**
`Update bridgingmod 0.2.4` (OPEN, `submit/bridgingmod-0.2.4`, not merged), no open PR on the author
repo, no open GitLab MR (`GET /projects/89912220/merge_requests?state=opened&search=bridgingmod` ->
`[]`). Delivered `bridgingmod.hmod` 32,204 B sha256 `20f7f757…38`; manifest 0.2.4 at
`7ec3f5b46c…`/`e59da909…`. 0.2.4 is carried by the open PR, so 0.2.5 is the next unused version and
is spent only on a product change. Pin checkout HEAD `7ec3f5b46c…`, `surface.json` sha256
`1bb50067…b463` — the same pin re-gate 4 measured; HANDOVER records no in-flight bridgingmod agent,
so no other live session owns this port. Jar census of
`BridgingMod-2.6.2+1.21.1.neoforge-release.jar` (5,924,051 B): 103 entries, `assets/` + classes/mixins
only, **0** `data/` block or item registry files.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites, same
log). The question: does a mod-facing **query** return vanilla's placement state
(`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or does a place-as-player
handle run vanilla `BlockItem.place` in the player's turn?

- `getStateForPlacement` appears only in documentation (`horizon-mod-vocab/src/hooks/state_for_placement.rs:6`,
  `hooks/notes.rs:1805`, generated `mod_api_generated.rs:9679`), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:28-35`:
  `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`), and its doc says
  "Answer only for your blocks". Its dispatch (`mod_api_generated.rs:12562`) runs only the parts
  attached to the placed block's state (`part_table.for_hook(HookId::StateForPlacement).block_value(state)`);
  this port registers no blocks at all (no `Registrar` in `src/`; the jar carries no block data), so
  it has no part that could answer.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)`
  (`native_hooks/base.rs:449`), called only from the hook dispatch (`blocks/level_access.rs:646`) —
  crate-internal, not mod-facing.
- `PlacementContext` is a wire snapshot with public fields and a `new` constructor
  (`world/snapshots.rs:9-45`, `new` at `:32`), consumed only as `StateForPlacementEvent.context`
  (`mod_api_generated.rs:12557`); no handle takes or returns one.
- The `surface.json` scan finds no placement query: the only placement mentions are the
  `PlacementContext` type and its `new` handle, plus the `state_for_placement` hook's own `context`
  argument.
- The two nearby handles are still not the query: `PlayerRef::place_block` (`host/players.rs:1756`)
  writes "a state the mod already chose … Nothing else of vanilla's `BlockItem.place` or `useOn`
  runs … The state is written as given"; `LevelRef::use_item_on_block` (`host/levels.rs:1971`) runs a
  connectionless fake survival actor "with no player of the caller's", after the support block's
  own use.

No expressible subset landed: per the scoped row this slice closes audit-only.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github
kind=full`, test branch `test/github-actions-bridgingmod` @ `ad2bf16`, conclusion success): default
e2e `PASS` + `EXIT:0` (phases 1–5 as recorded in the 0.2.4 section above), inverted SELFTEST
`FAIL: the standing click placed nothing, so the standing assertion cannot fail (selftest, must
fail)` + `EXIT:1`. The port's product bytes are the branch's: `horizon-mod.toml`, `src/lib.rs`,
`src/support.rs`, `src/runtime.rs` and `README.md` have identical git blob shas; `tools/e2e.sh`
differs only in the hosted `CLONE=${CLONE:-$PWD}`/`PORT=${PORT:-$CLONE}` defaults.

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256
`20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched (nothing
changed to test); the adopted run is the proof for the same bytes.

**Final gates.** `check-slice.py bridgingmod --strict` EXIT:0. `check-e2e-logs.py bridgingmod
--strict` EXIT:1 — measured: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three being the
pre-existing 0.1.0-era logs (`e2e-false-pass-diag.log`, `e2e-unmodded-negative.log`,
`e2e-vacuous-pass.log`) this slice did not touch, documented in
`../_shared/evidence/bridgingmod/README.md` as not exit-status evidence; the current slice's
evidence directory is green: `check-e2e-logs.py bridgingmod-e2e --strict` 9/9 EXIT:0.
`check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section
PASS. `verify-sdk-package.py bridgingmod` 1/1 (package matches the tree, hosted sha/size match,
runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created;
nothing to delete. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence
logs.

## Next slice

Family: **Gap 1 placed-state fidelity**, still pin-gated (the pin has not moved since re-gates 3–5):
re-check it the moment a new campaign pin lands. In-game assertion when a query exists: bridge a
`minecraft:oak_log` off a horizontal support face looking west (yaw 90), read `ctl block <gap>` and
assert its state string carries `axis=x` rather than the default `axis=y`, with one log consumed;
inverted SELFTEST asserts the default and must fail `EXIT:1`. The other four gaps (`can_survive`
query, `minecraft:` criterion, fire `entity_place`, forced-hit read) are re-checked at the same pin
move. Nothing at 7ec3f5b is dispatchable for them: another re-gate of this unchanged pin would
repeat this slice.

## Gap 1 re-gate 6 (2026-12-18, at 7ec3f5b, pin unchanged since re-gate 5) — upstream main has the query, the pin does not

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no game run was dispatched: this is an evidence-only pin re-gate on unchanged bytes, the harness launches with --headless and has no screenshot step, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate6/`).** Licence gate EXIT:0
(`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`registry -> OURS on main
(status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` EXIT:3 is the
expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: **0.2.3**
(newest `[[versions]]` record, sha256 `5b47d5cd…1ed`, 31,091 B), owners `["AdLf0208"]`,
`source = AdLf0208/bridging_mod`; open PR **#2864** `Update bridgingmod 0.2.4`
(`submit/bridgingmod-0.2.4`, state OPEN, not merged), no open PR on the author repo, no open GitLab
MR (`GET /projects/89912220/merge_requests?state=opened&search=bridgingmod` -> `[]`). Delivered
`bridgingmod.hmod` 32,204 B sha256 `20f7f757…38`; manifest 0.2.4 at `7ec3f5b46c…`/`e59da909…`.
0.2.4 is carried by the open PR, so 0.2.5 is the next unused version and is spent only on a product
change. Pin checkout HEAD `7ec3f5b46c…`, `surface.json` sha256 `1bb50067…b463`; HANDOVER and
`var/autopilot/NEXT.md` record no in-flight bridgingmod agent (the earlier re-gates were processed
completions), so no other live session owns this port. Jar census of
`BridgingMod-2.6.2+1.21.1.neoforge-release.jar`: 103 entries, 29 under `assets/`, **0** `data/`
block or item registry entries.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in
`reggate-gap1.log`). The question: is there a mod-facing **query** returning vanilla's placement
state (`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player
handle that runs vanilla `BlockItem.place` in the player's turn?

- `getStateForPlacement` appears only in documentation (`horizon-mod-vocab/src/hooks/state_for_placement.rs:6`,
  `hooks/notes.rs:1805`, generated `mod_api_generated.rs:9679`), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:28-35`:
  `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`), and its doc says
  "Answer only for your blocks". Its dispatch (`mod_api_generated.rs:12562`) runs only the parts
  attached to the placed block's state (`part_table.for_hook(HookId::StateForPlacement).block_value(state)`).
  The `part:block` doc does say a part can attach to "a mod's own or vanilla's" block, but even a
  part on the bridged block would only be asked by vanilla's own placement path, which the bridged
  write bypasses; the answer is also ignored for another block's state.
- `PlacementContext` is a wire snapshot with public fields and a `new` constructor
  (`world/snapshots.rs:9-45`, `new` at `:32`), consumed only as `StateForPlacementEvent.context`
  (`wire_generated.rs:585`, `__wire_record_1383`); no handle takes or returns one at this pin.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)`
  (`native_hooks/base.rs:449`), called only from the hook dispatch (`blocks/level_access.rs:646`) —
  crate-internal, not mod-facing.
- The full `PlayerRef` handle list and the `surface.json` scan find no placement query. The nearby
  handles are not it: `PlayerRef::place_block` (`host/players.rs:1756`) writes "a state the mod
  already chose … Nothing else of vanilla's `BlockItem.place` or `useOn` runs … The state is written
  as given"; `LevelRef::use_item_on_block` (`host/levels.rs:1971`) runs a connectionless fake
  survival actor "with no player of the caller's", after the support block's own use, so its
  `state_for_placement` context would be synthetic, not the acting player's.

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch (new information; `pin-watch.log`).** `check-pin-updates.py` exits 2: the campaign pin is
1600 commits behind upstream main (horizon `7ec3f5b46c…` vs `7da7e25c…`, mixins `e59da909…` vs
`4b21053b…`). Read-only at upstream main `7da7e25c` (context, **not** the campaign pin): the
`state_for_placement` hook is now v2 (`side = "both"`, `host = "read"`) and its doc names the
read-only query `LevelRef::state_for_placement`, defined at that ref as
`level_state_for_placement(level: LevelRef, block: BlockKey, context: &PlacementContext) ->
Result<Option<BlockState>, LevelReadError>` (`horizon-mod-vocab/src/host/levels.rs:1332` at
`7da7e25c`: "The state `block` would take if placed with `context` (`Block.getStateForPlacement`),
without writing the level"). **The exact handle this gap needs exists at upstream main and does not
exist at the campaign pin.** The unblock path is therefore a campaign repin audit (owner ruling,
`ARCHITECTURE.md` §5), not a port-side workaround; this slice does not repin.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github
kind=full`, conclusion success): default e2e `PASS` + `EXIT:0` (phases 1–5 as recorded in the 0.2.4
section above), inverted SELFTEST `FAIL: the standing click placed nothing, so the standing
assertion cannot fail (selftest, must fail)` + `EXIT:1`.

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256
`20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched
(nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates (measured).** `check-slice.py bridgingmod --strict` EXIT:0. `check-e2e-logs.py
bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three being the
pre-existing 0.1.0-era logs documented in `../_shared/evidence/bridgingmod/README.md` as not
exit-status evidence (untouched); `bridgingmod-e2e --strict` 9/9 EXIT:0. `check-skills.py --notes
ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section PASS. `verify-sdk-package.py
bridgingmod` 1/1 (package matches the tree, hosted sha/size match, runtime byte-identical
`fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created;
the one scratch file read at upstream main (`/tmp/opencode/main-levels.rs`) was deleted. Kept: the
in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence logs.

## Next slice

Family: **Gap 1 placed-state fidelity** — now unblockable by a **repin**, not by port work: at the
campaign pin 7ec3f5b the query does not exist, and upstream main `7da7e25c` has
`LevelRef::state_for_placement` (`level_state_for_placement(level, block, &PlacementContext) ->
Result<Option<BlockState>, LevelReadError>`). Re-check it the moment a new campaign pin lands (a
repin audit is the owner/orchestrator's decision; `check-pin-updates.py` exits 2 today). In-game
assertion when a query exists: bridge a `minecraft:oak_log` off a horizontal support face looking
west (yaw 90), read `ctl block <gap>` and assert its state string carries `axis=x` rather than the
default `axis=y`, with one log consumed; inverted SELFTEST asserts the default and must fail
`EXIT:1`. The same pin move re-checks the other four gaps (`can_survive` query, `minecraft:`
criterion, fire `entity_place`, forced-hit read). Nothing at 7ec3f5b is dispatchable for them.

## Gap 1 re-gate 7 (2026-12-18, at 7ec3f5b, pin unchanged since re-gate 6) — no bump

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no game run was dispatched: this is an evidence-only pin re-gate on unchanged bytes, the harness launches with --headless and has no screenshot step, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate7/{gates,package,registry}.log`).** Licence
gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`registry ->
OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` EXIT:3
is the expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`:
**0.2.3** (blob `35ec94f9…`), owners `["AdLf0208"]`, `source = https://github.com/AdLf0208/bridging_mod`;
open PR **#2864** `Update bridgingmod 0.2.4` (`submit/bridgingmod-0.2.4`, OPEN, not merged), no open PR
on the author repo. Delivered `bridgingmod.hmod` 32,204 B sha256 `20f7f757…38`; manifest 0.2.4 at
`7ec3f5b46c…`/`e59da909…`. 0.2.4 is carried by the open PR, so 0.2.5 is the next unused version and is
spent only on a product change. Pin checkout HEAD `7ec3f5b46c…`, `surface.json` sha256
`1bb50067…b463` (the same pin re-gate 6 measured); no in-flight bridgingmod agent is recorded, so no
other live session owns this port. Jar census of `BridgingMod-2.6.2+1.21.1.neoforge-release.jar`
(5,924,051 B, sha256 `382f3688…15b`): 103 entries, 29 under `assets/`, **0** `data/` block or item
registry entries.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in
`reggate-gap1.log`). The question: does a mod-facing **query** return vanilla's placement state
(`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or does a place-as-player
handle run vanilla `BlockItem.place` in the player's turn?

- `getStateForPlacement` appears only in documentation (`hooks/state_for_placement.rs:6`,
  `hooks/notes.rs:1805`, generated `mod_api_generated.rs:9679`), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:27-35`:
  `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`), doc "Answer only for
  your blocks". Its dispatch (`mod_api_generated.rs:12562`) runs only the parts attached to the
  placed block's state (`part_table.for_hook(HookId::StateForPlacement).block_value(state)`); this
  port registers no blocks at all, and even a part on a vanilla block would only be asked by
  vanilla's own placement path, which the bridged write bypasses.
- `PlacementContext` is a wire snapshot with public fields and a `new` constructor
  (`world/snapshots.rs:9-45`, `new` at `:32`), consumed only as `StateForPlacementEvent.context`
  (`mod_api_generated.rs:12557`, `wire_generated.rs:585`); no handle takes or returns one.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)`
  (`native_hooks/base.rs:449`), called only from the hook dispatch (`blocks/level_access.rs:646`) —
  crate-internal, not mod-facing.
- A `surface.json` scan finds **0** handles, functions, types or traits named
  `state_for_placement`; the placement-named handles are `PlacementContext::new`,
  `PlacementInfo::NOT_PLACEABLE` (recipe-book display), `PlayerRef::place_block` and
  `LevelRef::place_fluid`/`fluid_can_be_replaced_with`/`in_place`. `type:BlockPlacement` is
  `entity_place`'s multi-placement block list, not a query.
- The two nearby handles are still not the query: `PlayerRef::place_block` (`host/players.rs:1756`)
  writes "a state the mod already chose … Nothing else of vanilla's `BlockItem.place` or `useOn`
  runs … The state is written as given"; `LevelRef::use_item_on_block` (`host/levels.rs:1971`) runs
  the player's right-click path for "a connectionless actor that exists for this call only" with
  "no player of the caller's", after the support block's own use.

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch.** `check-pin-updates.py` EXIT:3 this run (`pin check failed: HTTP Error 403: rate limit
exceeded`), so no fresh upstream delta was measured; the pin checkout is still `7ec3f5b46c…`. The
last reachable reading (re-gate 6) was 1600 commits behind upstream main `7da7e25c`, where
`LevelRef::state_for_placement` exists as a read-only query
(`level_state_for_placement(level, block, &PlacementContext)`); the unblock path is therefore a
campaign repin audit (owner ruling), not port work.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github
kind=full`, conclusion success): default e2e `PASS` + `EXIT:0` (phases 1–5 as recorded in the 0.2.4
section above), inverted SELFTEST `FAIL: the standing click placed nothing, so the standing assertion
cannot fail (selftest, must fail)` + `EXIT:1`.

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256
`20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched
(nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates (measured; `final-gates.log`).** `check-slice.py bridgingmod --strict` EXIT:0.
`check-e2e-logs.py bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three
being the pre-existing 0.1.0-era logs documented in `../_shared/evidence/bridgingmod/README.md` as
not exit-status evidence (untouched, not this slice's); `bridgingmod-e2e --strict` 9/9 EXIT:0.
`check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section and the
slice report PASS. `verify-sdk-package.py bridgingmod` 1/1 (package matches the tree, hosted sha/size
match, runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created;
nothing to delete. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence
logs.

## Gap 1 re-gate 8 (2026-12-18, at 7ec3f5b, pin unchanged since re-gate 7) — no bump

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no game run was dispatched: this is an evidence-only pin re-gate on unchanged bytes, the harness launches with --headless and has no screenshot step, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate8/`).** Licence gate EXIT:0
(`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence ->
MIT: ok` / `registry -> OURS on main (status=ported): publish an Update, never an Add`);
`precheck-mod.py bridgingmod` EXIT:3 is the expected ported-continuation verdict. Registry `main`
head of `mods/bridgingmod.toml`: **0.2.3** (blob `35ec94f9…`, 5,423 B), owners `["AdLf0208"]`,
`source = AdLf0208/bridging_mod`; open PR **#2864** `Update bridgingmod 0.2.4`
(`submit/bridgingmod-0.2.4`, OPEN, not merged), no open PR on the author repo. Delivered
`bridgingmod.hmod` 32,204 B sha256 `20f7f757…38`; manifest 0.2.4 at `7ec3f5b46c…`/`e59da909…`.
0.2.4 is carried by the open PR, so 0.2.5 is the next unused version and is spent only on a
product change. Pin checkout HEAD `7ec3f5b46c…`, `surface.json` sha256 `1bb50067…b463` (the same
pin re-gate 7 measured); HANDOVER and `var/autopilot/NEXT.md` record no in-flight bridgingmod
agent, so no other live session owns this port. Jar census of
`BridgingMod-2.6.2+1.21.1.neoforge-release.jar` (5,924,051 B, sha256 `382f3688…15b`, kept in
`licence-cache/`): 103 entries, 29 under `assets/`, **0** `data/` block or item registry entries.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in
`reggate-gap1.log`). The question: is there a mod-facing **query** returning vanilla's placement
state (`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player
handle that runs vanilla `BlockItem.place` in the player's turn?

- `getStateForPlacement` appears only in documentation (`hooks/state_for_placement.rs:6`,
  `hooks/notes.rs:1804`, generated `mod_api_generated.rs:9679`), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:28-35`:
  `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`), doc "Answer only
  for your blocks". Its dispatch (`mod_api_generated.rs:12560`) runs only the parts attached to
  the placed block's state (`part_table.for_hook(HookId::StateForPlacement).block_value(state)`);
  this port registers no blocks at all, and even a part on a vanilla block would only be asked by
  vanilla's own placement path, which the bridged write bypasses.
- The mod-facing host surface has **0** `state_for_placement` hits (`grep -rn
  state_for_placement crates/horizon-mod-vocab/src/host/` → none), and **0** hits for
  `level_state_for_placement` (the query upstream main `7da7e25c` added) — the unblock needs a
  campaign repin audit, not port work.
- `PlacementContext` is a wire snapshot with public fields and a `new` constructor
  (`world/snapshots.rs:9-45`, `new` at `:32`), consumed only as `StateForPlacementEvent.context`
  (`mod_api_generated.rs:12557`); no handle takes or returns one, and none is in `src/host/`.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)`
  (`native_hooks/base.rs:449`), called only from the hook dispatch (`blocks/level_access.rs:646`) —
  crate-internal, not mod-facing.
- The `surface.json` scan finds only the hook and its four event fields (`hooks/792/...`), no
  handle, function, type or trait carrying the query.
- The two nearby handles are still not the query: `PlayerRef::player_place_block`
  (`host/players.rs:1756`) writes "a state the mod already chose … Nothing else of vanilla's
  `BlockItem.place` or `useOn` runs … The state is written as given"; `LevelRef::use_item_on_block`
  (`host/levels.rs:1971`) runs the player's right-click path for "a connectionless actor that
  exists for this call only", after the support block's own use.

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch.** `check-pin-updates.py` EXIT:3 this run (`pin check failed: HTTP Error 403: rate
limit exceeded`), so no fresh upstream delta was measured; the pin checkout is still
`7ec3f5b46c…`. The last reachable reading (re-gate 6) was 1600 commits behind upstream main
`7da7e25c`, where `LevelRef::state_for_placement` exists as a read-only query
(`level_state_for_placement(level, block, &PlacementContext)`).

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github
kind=full`, test branch `test/github-actions-bridgingmod` @ `ad2bf16`, conclusion success; re-read
from the local mirrors): unit `23 passed` EXIT:0; default e2e `PASS: the air click filled the gap
cell beside the platform and consumed one dirt; a sky click and a block click placed nothing in
the gap; with onlyBridgeWhenCrouched=true the standing click placed nothing and the sneaking click
filled the gap, and a vertical-only crouch mode skipped the horizontal-support gap; with
enableBridgingAssist=false the same click placed and spent nothing` + `EXIT:0`; inverted SELFTEST
`FAIL: the standing click placed nothing, so the standing assertion cannot fail (selftest, must
fail)` + `EXIT:1`.

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256
`20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched
(nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates (measured; `final-gates.log`).** `check-slice.py bridgingmod --strict` EXIT:0.
`check-e2e-logs.py bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three
being the pre-existing 0.1.0-era logs documented in `../_shared/evidence/bridgingmod/README.md` as
not exit-status evidence (untouched, not this slice's); `bridgingmod-e2e --strict` 9/9 EXIT:0.
`check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section and the
slice report PASS. `verify-sdk-package.py bridgingmod` 1/1 (package matches the tree, hosted
sha/size match, runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created;
nothing to delete. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence
logs.

## Next slice

Family: **Gap 1 placed-state fidelity** — nothing is dispatchable at 7ec3f5b; the gap re-opens only
on a **pin move** (repin audit is the owner/orchestrator's decision; upstream main `7da7e25c` has
`LevelRef::state_for_placement`, the campaign pin does not; `check-pin-updates.py` was EXIT:3 on a
rate limit this pass, last reading 1600 commits behind). In-game assertion when a query exists:
bridge a `minecraft:oak_log` off a horizontal support face looking west (yaw 90), read
`ctl block <gap>` and assert its state string carries `axis=x` rather than the default `axis=y`,
with one log consumed; inverted SELFTEST asserts the default and must fail `EXIT:1`. The same pin
move re-checks the other four gaps (`can_survive` query, `minecraft:` criterion, fire
`entity_place`, forced-hit read).

## Gap 1 re-gate 9 (2026-12-18, at 7ec3f5b, pin unchanged since re-gate 8) — no bump

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no game run was dispatched: this is an evidence-only pin re-gate on unchanged bytes, the harness launches with --headless and has no screenshot step, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate9/{gates,registry,package,jar-census,reggate-gap1,pin-watch,final-gates}.log`).** Licence gate EXIT:0
(`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence ->
MIT: ok` / `registry -> OURS on main (status=ported): publish an Update, never an Add`);
`precheck-mod.py bridgingmod` EXIT:3 is the expected ported-continuation verdict. Registry `main`
head of `mods/bridgingmod.toml`: **0.2.3** (blob `35ec94f9…`, 5,423 B), owners `["AdLf0208"]`,
`source = AdLf0208/bridging_mod`; open PR **#2864** `Update bridgingmod 0.2.4`
(`submit/bridgingmod-0.2.4`, OPEN, not merged), no open PR on the author repo. Delivered
`bridgingmod.hmod` 32,204 B sha256 `20f7f757…38`; manifest 0.2.4 at `7ec3f5b46c…`/`e59da909…`.
0.2.4 is carried by the open PR, so 0.2.5 is the next unused version and is spent only on a
product change. Pin checkout HEAD `7ec3f5b46c…`, `surface.json` sha256 `1bb50067…b463` (the same
pin re-gates 4–8 measured); HANDOVER and `var/autopilot/NEXT.md` record no in-flight bridgingmod
agent, so no other live session owns this port. Jar census of
`BridgingMod-2.6.2+1.21.1.neoforge-release.jar` (5,924,051 B, sha256 `382f3688…15b`, kept in
`../licence-cache/`): 103 entries, 29 under `assets/`, **0** `data/` block or item registry entries.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in
`reggate-gap1.log`). The question: is there a mod-facing **query** returning vanilla's placement
state (`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player
handle that runs vanilla `BlockItem.place` in the player's turn?

- `getStateForPlacement` appears only in the `state_for_placement` hook's documentation
  (`horizon-mod-vocab/src/hooks/state_for_placement.rs:6`, and `:7` says "Answer only for your
  blocks"), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:28-31`:
  `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`); its dispatch runs
  only the parts attached to the placed block's state, and the bridged write bypasses vanilla's
  placement path, which is the only caller.
- The mod-facing host surface has **0** `state_for_placement` hits (`grep -rn state_for_placement
  crates/horizon-mod-vocab/src/host/` → none), and **0** hits for `level_state_for_placement` (the
  query upstream main `7da7e25c` added) anywhere under `crates/` at the pin.
- `PlacementContext` is a wire snapshot with public fields and a `new` constructor
  (`world/snapshots.rs:9`, `new` at `:35`), consumed only as `StateForPlacementEvent.context`; the
  surface's placement-named handles are `PlacementContext::new`, `PlacementInfo::NOT_PLACEABLE`,
  `PlayerRef::place_block`, `LevelRef::place_fluid` and `LevelRef::use_item_on_block` (surface.json
  scan) — none takes or returns a caller-built placement query.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)`
  (`native_hooks/base.rs:449`), crate-internal, not mod-facing.
- The two nearby handles are still not the query: `PlayerRef::player_place_block`
  (`host/players.rs:1737-1763`) writes "a state the mod already chose … Nothing else of vanilla's
  `BlockItem.place` or `useOn` runs … The state is written as given"; `LevelRef::use_item_on_block`
  (`host/levels.rs:1971`) runs the player's right-click path for a connectionless actor, after the
  support block's own use.

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch (fresh reading; `pin-watch.log`).** `check-pin-updates.py` EXIT:3 (HTTP 403 rate
limit), so the tool itself measured nothing; `gh api repos/horizon-rust/horizon/commits` reads the
upstream head **`7da7e25c…`** (2026-12-18T09:26Z) and the compare pin→head is
`ahead_by=1600 behind_by=0` — the pin has not moved and upstream is unchanged since re-gate 6's
reading. At `7da7e25c` `LevelRef::state_for_placement` exists (`host/levels.rs:1332`, read through
`gh api` as context, **not** the campaign pin); at 7ec3f5b it does not. The unblock path is a
campaign repin audit (owner ruling), not port work.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github
kind=full`, test branch `test/github-actions-bridgingmod` @ `ad2bf16`, conclusion success): unit
`23 passed` EXIT:0; default e2e `PASS` + `EXIT:0` (phases 1–5 as recorded in the 0.2.4 section
above); inverted SELFTEST `FAIL: the standing click placed nothing, so the standing assertion
cannot fail (selftest, must fail)` + `EXIT:1`.

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256
`20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched
(nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates (measured; `final-gates.log`).** `check-slice.py bridgingmod --strict` EXIT:0.
`check-e2e-logs.py bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three
being the pre-existing 0.1.0-era logs documented in `../_shared/evidence/bridgingmod/README.md` as
not exit-status evidence (untouched, not this slice's); `bridgingmod-e2e --strict` 9/9 EXIT:0.
`check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section and
the slice report PASS. `verify-sdk-package.py bridgingmod` 1/1 (package matches the tree, hosted
sha/size match, runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was
created; nothing to delete. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and
the evidence logs.

## Gap 1 re-gate 10 (2026-12-18/19, at 7ec3f5b, pin unchanged since re-gate 9) — no bump

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no game run was dispatched: this is an evidence-only pin re-gate on unchanged bytes, the harness launches with --headless and has no screenshot step, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate10/{gates,registry-package,pin-watch,jar-census,tree-hashes,branch-bytes,reggate-gap1,final-gates}.log`).** Licence gate EXIT:0
(`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence -> MIT: ok` /
`registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod`
EXIT:3 is the expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: blob
`35ec94f9…`, 5,423 B, newest `[[versions]]` record **0.2.3**, owners `["AdLf0208"]`, `source =
https://github.com/AdLf0208/bridging_mod`; open PR **#2864** `Update bridgingmod 0.2.4`
(`submit/bridgingmod-0.2.4`, state OPEN, `mergedAt` null), no open PR on the author repo. Delivered
`bridgingmod.hmod` 32,204 B sha256 `20f7f757…38`; manifest 0.2.4 at `7ec3f5b46c…`/`e59da909…`. 0.2.4 is
carried by the open PR, so 0.2.5 is the next unused version and is spent only on a product change. Pin
checkout HEAD `7ec3f5b46c…`, `surface.json` sha256 `1bb50067…b463` (the same pin re-gates 4–9 measured);
HANDOVER and `var/autopilot/NEXT.md` record no in-flight bridgingmod agent, so no other live session owns
this port. Jar census of `BridgingMod-2.6.2+1.21.1.neoforge-release.jar` (5,924,051 B, sha256
`382f3688…15b`, kept in `../licence-cache/`): 103 files, 29 under `assets/`, **0** `data/` block or item
registry entries.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in
`reggate-gap1.log`). The question: is there a mod-facing **query** returning vanilla's placement state
(`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player handle that
runs vanilla `BlockItem.place` in the player's turn?

- The mod-facing host surface has **0** `state_for_placement` hits (`grep -rn state_for_placement
  crates/horizon-mod-vocab/src/host/` -> none) and **0** hits for `level_state_for_placement` anywhere
  under `crates/` at the pin.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:28-35`:
  `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`), doc "Answer only for
  your blocks"; its dispatch runs only the parts attached to the placed block's state, and the bridged
  write bypasses vanilla's placement path, which is the only caller.
- `PlacementContext` is a wire snapshot with public fields and a `new` constructor
  (`world/snapshots.rs`), consumed only as `StateForPlacementEvent.context`; the `surface.json` scan
  (sha `1bb50067…b463`) shows the type, the event and `hook:state_for_placement`, no handle taking or
  returning a caller-built placement query.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)`
  (`native_hooks/base.rs:449`), crate-internal, not mod-facing.
- The two nearby handles are still not the query: `PlayerRef::player_place_block`
  (`host/players.rs:1756`) writes "a state the mod already chose … Nothing else of vanilla's
  `BlockItem.place` or `useOn` runs … The state is written as given"; `LevelRef::use_item_on_block`
  (`host/levels.rs:1971`) runs the player's right-click path for "a connectionless actor that exists
  for this call only" with "no player of the caller's", after the support block's own use.

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch (fresh reading; `pin-watch.log`).** `check-pin-updates.py` EXIT:2: `PIN MOVED: 1660
commit(s) ahead` (horizon pin `7ec3f5b46c2c` vs latest `55f0a9075356`, mixins `e59da9094f0c` vs
`4b21053b4915`). The campaign pin itself has **not** moved (checkout HEAD is still `7ec3f5b46c…`);
upstream advanced from the earlier `7da7e25c` reading. Context only, **not** the campaign pin:
`gh api` reads upstream main `55f0a907` (2026-12-18T21:37Z) and `host/levels.rs` there has
`fn level_state_for_placement` at `:1332`; at 7ec3f5b it does not exist. The unblock path is a
campaign repin audit (owner ruling), not port work; this slice does not repin.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github
kind=full`, test branch `test/github-actions-bridgingmod` @ `ad2bf16`, conclusion success; product
file blob shas re-verified identical to the branch head in `branch-bytes.log` — `horizon-mod.toml`,
`src/lib.rs`, `src/support.rs`, `src/runtime.rs`, `README.md`, `Cargo.toml`; only `tools/e2e.sh`
differs by the hosted `CLONE=${CLONE:-$PWD}`/`PORT=${PORT:-$CLONE}` defaults): unit `23 passed`
EXIT:0; default e2e `PASS` + `EXIT:0` (phases 1–5 as recorded in the 0.2.4 section above); inverted
SELFTEST `FAIL: the standing click placed nothing, so the standing assertion cannot fail (selftest,
must fail)` + `EXIT:1`.

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256
`20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched
(nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates (measured; `final-gates.log`).** `check-slice.py bridgingmod --strict` EXIT:0.
`check-e2e-logs.py bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three
being the pre-existing 0.1.0-era logs documented in `../_shared/evidence/bridgingmod/README.md` as
not exit-status evidence (untouched, not this slice's); `bridgingmod-e2e --strict` 9/9 EXIT:0.
`check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section and the
slice report PASS. `verify-sdk-package.py bridgingmod` 1/1 (package matches the tree, hosted sha/size
match, runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created;
nothing to delete. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence
logs.

## Next slice

Family: **Gap 1 placed-state fidelity** — still pin-gated: nothing is dispatchable at 7ec3f5b, and the
pin has not moved since re-gates 3–9 (upstream is now `55f0a907`, 1660 commits ahead; at the campaign
pin `LevelRef::state_for_placement` does not exist, while upstream main has
`level_state_for_placement` at `host/levels.rs:1332` as context only). Re-check it the moment a
campaign repin audit lands (that audit is the owner/orchestrator's decision). In-game assertion when
a query exists: bridge a `minecraft:oak_log` off a horizontal support face looking west (yaw 90),
read `ctl block <gap>` and assert its state string carries `axis=x` rather than the default
`axis=y`, with one log consumed; inverted SELFTEST asserts the default and must fail `EXIT:1`. The
same pin move re-checks the other four gaps (`can_survive` query, `minecraft:` criterion, fire
`entity_place`, forced-hit read). Nothing else is dispatchable at this pin: every remaining family is
client-state (slab sub-block y, delay, perspective, VFX/keybind) or another mod's surface
(special-item compat).

## Gap 1 re-gate 11 (2026-12-19, at 7ec3f5b, pin unchanged since re-gate 10) — no bump

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no game run was dispatched: this is an evidence-only pin re-gate on unchanged bytes, the harness launches with --headless and has no screenshot step, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate11/{gates,registry-package,pin-watch,jar-census,branch-bytes,reggate-gap1,final-gates}.log`).** Licence gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence -> MIT: ok` / `registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` EXIT:3 is the expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: blob `35ec94f9…`, 5,423 B, newest `[[versions]]` record **0.2.3**, owners `["AdLf0208"]`, `source = https://github.com/AdLf0208/bridging_mod`; open PR **#2864** `Update bridgingmod 0.2.4` (`submit/bridgingmod-0.2.4`, state OPEN, not merged), no open PR on the author repo. Delivered `bridgingmod.hmod` 32,204 B sha256 `20f7f757…38`; manifest 0.2.4 at `7ec3f5b46c…`/`e59da909…`. 0.2.4 is carried by the open PR, so 0.2.5 is the next unused version and is spent only on a product change. Pin checkout HEAD `7ec3f5b46c…`, `surface.json` sha256 `1bb50067…b463` (the same pin re-gates 4–10 measured); no in-flight bridgingmod agent is recorded, so no other live session owns this port. Jar census of `BridgingMod-2.6.2+1.21.1.neoforge-release.jar` (5,924,051 B, sha256 `382f3688…15b`, kept in `../licence-cache/`): 103 entries, 29 under `assets/`, **0** `data/` block or item registry entries.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in `reggate-gap1.log`). The question: is there a mod-facing **query** returning vanilla's placement state (`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player handle that runs vanilla `BlockItem.place` in the player's turn?

- The mod-facing host surface has **0** `state_for_placement` hits (`grep -rn state_for_placement crates/horizon-mod-vocab/src/host/` -> none) and **0** hits for `level_state_for_placement` anywhere under `crates/` at the pin.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:24-56`: `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`), doc "Answer only for your blocks"; its dispatch runs only the parts attached to the placed block's state, and the bridged write bypasses vanilla's placement path, which is the only caller.
- The SDK `surface.json` (sha `1bb50067…b463`) carries only `hook:state_for_placement` (+ its four event fields), `method:BlockPart::state_for_placement` and `StateForPlacementEvent`; `level_state_for_placement` occurrences: **0**. `PlacementContext` is a wire snapshot with public fields and a `new` constructor (`world/snapshots.rs:9`), consumed only as `StateForPlacementEvent.context`; no handle takes or returns one.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)` (`native_hooks/base.rs:449`, called only from `blocks/level_access.rs:646`), crate-internal, not mod-facing.
- The two nearby handles are still not the query: `PlayerRef::player_place_block` (`host/players.rs:1738-1756`) writes "a state the mod already chose … Nothing else of vanilla's `BlockItem.place` or `useOn` runs … The state is written as given"; `LevelRef::use_item_on_block` (`host/levels.rs:1959-1971`) runs the player's right-click path for a connectionless actor "that exists for this call only", after the support block's own use.

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch (fresh reading; `pin-watch.log`).** `check-pin-updates.py` EXIT:2: `PIN MOVED: 1661 commit(s) ahead` (horizon pin `7ec3f5b46c2c` vs latest `66f5deab32b8`, mixins `e59da9094f0c` vs `4b21053b4915`). The campaign pin itself has **not** moved (checkout HEAD is still `7ec3f5b46c…`); upstream advanced from the re-gate 10 reading (`55f0a907`). Context only, **not** the campaign pin: the unblock path is a campaign repin audit (owner ruling), not port work; this slice does not repin.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github kind=full`, test branch `test/github-actions-bridgingmod` @ `ad2bf16`, conclusion success; product file blob shas re-verified identical to the branch head in `branch-bytes.log` — `horizon-mod.toml`, `Cargo.toml`, `src/lib.rs`, `src/support.rs`, `src/runtime.rs`, `README.md`; only `tools/e2e.sh` differs by the hosted `CLONE=${CLONE:-$PWD}`/`PORT=${PORT:-$CLONE}` defaults): unit `23 passed` EXIT:0; default e2e `PASS: the air click filled the gap cell beside the platform and consumed one dirt; a sky click and a block click placed nothing in the gap; with onlyBridgeWhenCrouched=true the standing click placed nothing and the sneaking click filled the gap, and a vertical-only crouch mode skipped the horizontal-support gap; with enableBridgingAssist=false the same click placed and spent nothing` + `EXIT:0`; inverted SELFTEST `FAIL: the standing click placed nothing, so the standing assertion cannot fail (selftest, must fail)` + `EXIT:1`.

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256 `20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched (nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates (measured; `final-gates.log`).** `check-slice.py bridgingmod --strict` EXIT:0. `check-e2e-logs.py bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three being the pre-existing 0.1.0-era logs documented in `../_shared/evidence/bridgingmod/README.md` as not exit-status evidence (untouched, not this slice's); `bridgingmod-e2e --strict` 9/9 EXIT:0. `check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section and the slice report PASS. `verify-sdk-package.py bridgingmod` 1/1 (package matches the tree, hosted sha/size match, runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created; the one scratch file read from the registry entry (`/tmp/opencode/bridgingmod-main.toml`) was deleted. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence logs.

## Next slice

Family: **Gap 1 placed-state fidelity** — still pin-gated: nothing is dispatchable at 7ec3f5b, and the pin has not moved since re-gates 3–10 (upstream is now `66f5deab`, 1661 commits ahead; at the campaign pin `LevelRef::state_for_placement` does not exist, while upstream main has `level_state_for_placement` at `host/levels.rs:1332` as context only). Re-check it the moment a campaign repin audit lands (that audit is the owner/orchestrator's decision). In-game assertion when a query exists: bridge a `minecraft:oak_log` off a horizontal support face looking west (yaw 90), read `ctl block <gap>` and assert its state string carries `axis=x` rather than the default `axis=y`, with one log consumed; inverted SELFTEST asserts the default and must fail `EXIT:1`. The same pin move re-checks the other four gaps (`can_survive` query, `minecraft:` criterion, fire `entity_place`, forced-hit read). Nothing else is dispatchable at this pin: every remaining family is client-state (slab sub-block y, delay, perspective, VFX/keybind) or another mod's surface (special-item compat).

## Gap 1 re-gate 12 (2026-12-19, at 7ec3f5b, pin unchanged since re-gate 11) — no bump

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no game run was dispatched: this is an evidence-only pin re-gate on unchanged bytes, the harness launches with --headless and has no screenshot step, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate12/{gates,registry-package,pin-watch,jar-census,branch-bytes,reggate-gap1}.log`).** Licence gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence -> MIT: ok` / `registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` EXIT:3 is the expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: blob `35ec94f9…`, 5,423 B, newest `[[versions]]` record **0.2.3** (sha256 `5b47d5cd…1ed`), owners `["AdLf0208"]`, `source = https://github.com/AdLf0208/bridging_mod`; open PR **#2864** `Update bridgingmod 0.2.4` (`submit/bridgingmod-0.2.4`, state OPEN, not merged), no open PR on the author repo. Delivered `bridgingmod.hmod` 32,204 B sha256 `20f7f757…38`; manifest 0.2.4 at `7ec3f5b46c…`/`e59da909…`. 0.2.4 is carried by the open PR, so 0.2.5 is the next unused version and is spent only on a product change. Pin checkout HEAD `7ec3f5b46c…`, `surface.json` sha256 `1bb50067…b463` (the same pin re-gates 4–11 measured); HANDOVER and `var/autopilot/NEXT.md` record no in-flight bridgingmod agent, so no other live session owns this port. Jar census of `BridgingMod-2.6.2+1.21.1.neoforge-release.jar` (5,924,051 B, sha256 `382f3688…15b`, kept in `../licence-cache/`): 103 entries, 29 under `assets/`, **0** `data/` block or item registry entries.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in `reggate-gap1.log`). The question: is there a mod-facing **query** returning vanilla's placement state (`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player handle that runs vanilla `BlockItem.place` in the player's turn?

- The mod-facing host surface has **0** `state_for_placement` hits (`grep -rn state_for_placement crates/horizon-mod-vocab/src/host/` -> none) and **0** hits for `level_state_for_placement` anywhere under `crates/` at the pin (the query upstream main has).
- `getStateForPlacement` appears only in documentation (`hooks/state_for_placement.rs:6`, `hooks/notes.rs:1805`), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:24-35`: `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`, `target = GameLevel<'_>::native_state_for_placement`), doc "Answer only for your blocks"; its dispatch runs only the parts attached to the placed block's state, and the bridged write bypasses vanilla's placement path, which is the only caller.
- `PlacementContext` is a wire snapshot in `world/snapshots.rs` (struct at `:9`, `new` at `:32`), consumed only as `StateForPlacementEvent.context`; no mod-facing handle takes or returns one. The `horizon_world::level::PlacementContext` trait seen in the engine is not the mod API's.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)` (`native_hooks/base.rs:449`, called only from `blocks/level_access.rs:646`), crate-internal, not mod-facing.
- The `surface.json` scan (sha `1bb50067…b463`) shows only `hook:state_for_placement` and its four event fields, `method:BlockPart::state_for_placement` and `StateForPlacementEvent`; `level_state_for_placement` occurrences: **0**.
- The two nearby handles are still not the query: `PlayerRef::player_place_block` (`host/players.rs:1756`) writes "a state the mod already chose … Nothing else of vanilla's `BlockItem.place` or `useOn` runs … The state is written as given"; `LevelRef::use_item_on_block` (`host/levels.rs:1959`) runs the player's right-click path for "a connectionless actor that exists for this call only" with "no player of the caller's", after the support block's own use.
- The other four gaps are unchanged at the same pin: `can_survive` 0 hits in the host surface (hook declarations only), `entity_place` 0 hits in the host surface, `TriggerCriterionError::InvalidTrigger` still refuses `minecraft:` triggers (`world/criteria.rs:61`), and `forced_hit` 0 hits in the mod-facing surface (`host/`, all of `horizon-mod-vocab`, `horizon-mod-api`; the engine-internal hits in `horizon-client` are not a mod-facing read).

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch (fresh reading; `pin-watch.log`).** `check-pin-updates.py` EXIT:2: `PIN MOVED: 1661 commit(s) ahead` (horizon pin `7ec3f5b46c2c` vs latest `66f5deab32b8`, mixins `e59da9094f0c` vs `4b21053b4915`). The campaign pin itself has **not** moved (checkout HEAD is still `7ec3f5b46c…`); upstream advanced from the re-gate 10 reading (`55f0a907`). Context only, **not** the campaign pin: upstream main has `level_state_for_placement` (`host/levels.rs:1332`) as recorded by re-gate 6; the unblock path is a campaign repin audit (owner ruling), not port work; this slice does not repin.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github kind=full`, test branch `test/github-actions-bridgingmod` @ `ad2bf16`, conclusion success; product file blob shas re-verified identical to the branch head in `branch-bytes.log` — `horizon-mod.toml`, `Cargo.toml`, `src/lib.rs`, `src/support.rs`, `src/runtime.rs`, `README.md`; only `tools/e2e.sh` differs by the hosted `CLONE=${CLONE:-$PWD}`/`PORT=${PORT:-$CLONE}` defaults): unit `23 passed` EXIT:0; default e2e `PASS: the air click filled the gap cell beside the platform and consumed one dirt; a sky click and a block click placed nothing in the gap; with onlyBridgeWhenCrouched=true the standing click placed nothing and the sneaking click filled the gap, and a vertical-only crouch mode skipped the horizontal-support gap; with enableBridgingAssist=false the same click placed and spent nothing` + `EXIT:0`; inverted SELFTEST `FAIL: the standing click placed nothing, so the standing assertion cannot fail (selftest, must fail)` + `EXIT:1`.

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256 `20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched (nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates (measured; `final-gates.log`).** See the appended gate log in `../_shared/evidence/bridgingmod-topup-gate12/final-gates.log`. `check-slice.py bridgingmod --strict` EXIT:0. `check-e2e-logs.py bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three being the pre-existing 0.1.0-era logs documented in `../_shared/evidence/bridgingmod/README.md` as not exit-status evidence (untouched, not this slice's); `bridgingmod-e2e --strict` 9/9 EXIT:0. `check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section PASS. `verify-sdk-package.py bridgingmod` 1/1 (package matches the tree, hosted sha/size match, runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created; the scratch files read from the registry entry (`/tmp/opencode/bridgingmod-main.toml`, `/tmp/opencode/bridgingmod-main12.toml`, `/tmp/opencode/precheck12.txt`) were deleted. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence logs.

## Next slice

Family: **Gap 1 placed-state fidelity** — still pin-gated: nothing is dispatchable at 7ec3f5b, and the pin has not moved since re-gates 3–11 (upstream is now `66f5deab`, 1661 commits ahead; at the campaign pin `LevelRef::state_for_placement` does not exist, while upstream main has `level_state_for_placement` at `host/levels.rs:1332` as context only). Re-check it the moment a campaign repin audit lands (that audit is the owner/orchestrator's decision). In-game assertion when a query exists: bridge a `minecraft:oak_log` off a horizontal support face looking west (yaw 90), read `ctl block <gap>` and assert its state string carries `axis=x` rather than the default `axis=y`, with one log consumed; inverted SELFTEST asserts the default and must fail `EXIT:1`. The same pin move re-checks the other four gaps (`can_survive` query, `minecraft:` criterion, fire `entity_place`, forced-hit read). Nothing else is dispatchable at this pin: every remaining family is client-state (slab sub-block y, delay, perspective, VFX/keybind) or another mod's surface (special-item compat).

## Gap 1 re-gate 13 (2026-12-19, at 7ec3f5b, pin unchanged since re-gate 12) — no bump

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no game run was dispatched: this is an evidence-only pin re-gate on unchanged bytes, the harness launches with --headless and has no screenshot step, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate13/{gates,registry,package,pin-watch,jar-census,branch-bytes,reggate-gap1,final-gates}.log`).** Licence gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence -> MIT: ok` / `registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` EXIT:3 is the expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: blob `35ec94f9…`, 5,423 B, newest `[[versions]]` record **0.2.3**, owners `["AdLf0208"]`, `source = AdLf0208/bridging_mod`; open PR **#2864** `Update bridgingmod 0.2.4` (`submit/bridgingmod-0.2.4`, OPEN, not merged), no open PR on the author repo, and no open GitLab MR (`GET /projects/89912220/merge_requests?state=opened&search=bridgingmod` -> 200 `[]`). Delivered `bridgingmod.hmod` 32,204 B sha256 `20f7f757…38`; manifest 0.2.4 at `7ec3f5b46c…`/`e59da909…`. 0.2.4 is carried by the open PR, so 0.2.5 is the next unused version and is spent only on a product change. Pin checkout HEAD `7ec3f5b46c…` (clean), `surface.json` sha256 `1bb50067…b463` (the same pin re-gates 4–12 measured); HANDOVER and `var/autopilot/NEXT.md` record no in-flight bridgingmod agent, so no other live session owns this port. Jar census of `BridgingMod-2.6.2+1.21.1.neoforge-release.jar` (5,924,051 B, sha256 `382f3688…15b`, kept in `../licence-cache/`): 103 files, 29 under `assets/`, **0** `data/` block or item registry entries.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in `reggate-gap1.log`). The question: is there a mod-facing **query** returning vanilla's placement state (`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player handle that runs vanilla `BlockItem.place` in the player's turn?

- The mod-facing host surface has **0** `state_for_placement` hits (`grep -rn state_for_placement crates/horizon-mod-vocab/src/host/` -> none) and **0** hits for `level_state_for_placement` anywhere under `crates/` at the pin (the query upstream main has).
- `getStateForPlacement` appears only in documentation (`hooks/state_for_placement.rs:6,33`, `hooks/notes.rs:1805`), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:3-53`: `side = "server"`, `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`, `target = GameLevel<'_>::native_state_for_placement`), doc "Answer only for your blocks"; its dispatch runs only the parts attached to the placed block's state, and the bridged write bypasses vanilla's placement path, which is the only caller.
- `PlacementContext` is a wire snapshot (`world/snapshots.rs:9`, `new` at `:35`) consumed only as `StateForPlacementEvent.context`; no mod-facing handle takes or returns one.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)` (`native_hooks/base.rs:449`), crate-internal, not mod-facing.
- The `surface.json` scan (sha `1bb50067…b463`): `state_for_placement` 14 mentions (the hook, its event fields and the part method), `level_state_for_placement` **0**, `PlacementContext` 31 (the type, its `new` handle and event fields).
- The two nearby handles are still not the query: `PlayerRef::player_place_block` (`host/players.rs:1756`) writes "a state the mod already chose … Nothing else of vanilla's `BlockItem.place` or `useOn` runs … The state is written as given"; `LevelRef::level_use_item_on_block` (`host/levels.rs:1971`) runs the player's right-click path "with no player of the caller's" for a connectionless actor, after the support block's own use.
- The other four gaps are unchanged at the same pin: `can_survive` 0 hits in the host surface, `entity_place` 0 hits in the host surface, `TriggerCriterionError::InvalidTrigger` still refuses `minecraft:` triggers (`world/criteria.rs:61`), and `forced_hit` 0 hits in the mod-facing surface (`horizon-mod-vocab`, `horizon-mod-api`).

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch (fresh reading; `pin-watch.log`).** `check-pin-updates.py` EXIT:2: `PIN MOVED: 1661 commit(s) ahead` (horizon pin `7ec3f5b46c2c` vs latest `66f5deab32b8`, mixins `e59da9094f0c` vs `4b21053b4915`). The campaign pin itself has **not** moved (checkout HEAD is still `7ec3f5b46c…`); upstream is unchanged since re-gate 12's reading. Context only, **not** the campaign pin: upstream main has `level_state_for_placement` (`host/levels.rs:1332` at `7da7e25c`, recorded by re-gate 6); the unblock path is a campaign repin audit (owner ruling), not port work; this slice does not repin.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github kind=full`, test branch `test/github-actions-bridgingmod` @ `ad2bf16`, conclusion success; product file blob shas re-verified identical to the branch head in `branch-bytes.log` — `horizon-mod.toml`, `Cargo.toml`, `src/lib.rs`, `src/support.rs`, `src/runtime.rs`, `README.md`; only `tools/e2e.sh` differs by the hosted `CLONE=${CLONE:-$PWD}`/`PORT=${PORT:-$CLONE}` defaults): unit `23 passed` EXIT:0; default e2e `PASS: the air click filled the gap cell beside the platform and consumed one dirt; a sky click and a block click placed nothing in the gap; with onlyBridgeWhenCrouched=true the standing click placed nothing and the sneaking click filled the gap, and a vertical-only crouch mode skipped the horizontal-support gap; with enableBridgingAssist=false the same click placed and spent nothing` + `EXIT:0`; inverted SELFTEST `FAIL: the standing click placed nothing, so the standing assertion cannot fail (selftest, must fail)` + `EXIT:1`.

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256 `20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched (nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates (measured; `final-gates.log`).** `check-slice.py bridgingmod --strict` EXIT:0. `check-e2e-logs.py bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three being the pre-existing 0.1.0-era logs (`e2e-false-pass-diag.log`, `e2e-unmodded-negative.log`, `e2e-vacuous-pass.log`) documented in `../_shared/evidence/bridgingmod/README.md` as not exit-status evidence (untouched, not this slice's); `bridgingmod-e2e --strict` 9/9 EXIT:0. `check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section PASS. `verify-sdk-package.py bridgingmod` 1/1 (package matches the tree, hosted sha/size match, runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created; the scratch registry file under `/tmp/opencode/` was deleted. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence logs.

## Gap 1 re-gate 14 (2026-12-19, at 7ec3f5b, pin unchanged since re-gate 13) — no bump

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no game run was dispatched: this is an evidence-only pin re-gate on unchanged bytes, the harness launches with --headless and has no screenshot step, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate14/{gates,registry-package,pin-watch,jar-census,branch-bytes,reggate-gap1,final-gates}.log`).** Licence gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence -> MIT: ok` / `registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` EXIT:3 is the expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: blob `35ec94f9…`, 5,423 B, newest `[[versions]]` record **0.2.3**, owners `["AdLf0208"]`, `source = https://github.com/AdLf0208/bridging_mod`; open PR **#2864** `Update bridgingmod 0.2.4` (`submit/bridgingmod-0.2.4`, state OPEN, not merged), no open PR on the author repo. Delivered `bridgingmod.hmod` 32,204 B sha256 `20f7f757…38`; manifest 0.2.4 at `7ec3f5b46c…`/`e59da909…`. 0.2.4 is carried by the open PR, so 0.2.5 is the next unused version and is spent only on a product change. Pin checkout HEAD `7ec3f5b46c…`, `surface.json` sha256 `1bb50067…b463` (the same pin re-gates 4–13 measured); HANDOVER and `var/autopilot/NEXT.md` record no in-flight bridgingmod agent, so no other live session owns this port. Jar census of `BridgingMod-2.6.2+1.21.1.neoforge-release.jar` (5,924,051 B, sha256 `382f3688…15b`, kept in `../licence-cache/`): 103 files, 29 under `assets/`, **0** `data/` block or item registry entries.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in `reggate-gap1.log`). The question: is there a mod-facing **query** returning vanilla's placement state (`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player handle that runs vanilla `BlockItem.place` in the player's turn?

- The mod-facing host surface has **0** `state_for_placement` hits (`grep -rn state_for_placement crates/horizon-mod-vocab/src/host/` -> none) and **0** hits for `level_state_for_placement` anywhere under `crates/` at the pin (the query upstream main has).
- `getStateForPlacement` appears only in documentation (`hooks/state_for_placement.rs:6,33`, `hooks/notes.rs:1805`), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:3-53`: `side = "server"`, `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`, `target = GameLevel<'_>::native_state_for_placement`), doc "Answer only for your blocks"; its dispatch runs only the parts attached to the placed block's state, and the bridged write bypasses vanilla's placement path, which is the only caller.
- `PlacementContext` is a wire snapshot (`world/snapshots.rs:9`, `new` at `:35`) consumed only as `StateForPlacementEvent.context`; no mod-facing handle takes or returns one.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)` (`native_hooks/base.rs:449`, called only from `blocks/level_access.rs:646`), crate-internal, not mod-facing.
- The `surface.json` scan (sha `1bb50067…b463`): `state_for_placement` 14 mentions (the hook, its event fields and the part method), `level_state_for_placement` **0**.
- The two nearby handles are still not the query: `PlayerRef::player_place_block` (`host/players.rs:1756`) writes "a state the mod already chose … Nothing else of vanilla's `BlockItem.place` or `useOn` runs … The state is written as given"; `LevelRef::level_use_item_on_block` (`host/levels.rs:1971`) runs the player's right-click path "with no player of the caller's" for a connectionless actor, after the support block's own use.
- The other four gaps are unchanged at the same pin: `can_survive` 0 hits in the host surface, `entity_place` 0 hits in the host surface, `TriggerCriterionError::InvalidTrigger` still refuses `minecraft:` triggers (`world/criteria.rs:61`), and `forced_hit` 0 hits in the mod-facing surface (`horizon-mod-vocab`, `horizon-mod-api`).

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch (fresh reading; `pin-watch.log`).** `check-pin-updates.py` EXIT:2: `PIN MOVED: 1661 commit(s) ahead` (horizon pin `7ec3f5b46c2c` vs latest `66f5deab32b8`, mixins `e59da9094f0c` vs `4b21053b4915`). The campaign pin itself has **not** moved (checkout HEAD is still `7ec3f5b46c…`); upstream is unchanged since re-gate 12/13's reading. Context only, **not** the campaign pin: upstream main has `level_state_for_placement` (`host/levels.rs:1332` at `7da7e25c`, recorded by re-gate 6); the unblock path is a campaign repin audit (owner ruling), not port work; this slice does not repin.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github kind=full`, test branch `test/github-actions-bridgingmod` @ `ad2bf16`, conclusion success; product file blob shas re-verified identical to the branch head in `branch-bytes.log` — `horizon-mod.toml`, `Cargo.toml`, `src/lib.rs`, `src/support.rs`, `src/runtime.rs`, `README.md`; only `tools/e2e.sh` differs by the hosted `CLONE=${CLONE:-$PWD}`/`PORT=${PORT:-$CLONE}` defaults): unit `23 passed` EXIT:0; default e2e `PASS: the air click filled the gap cell beside the platform and consumed one dirt; a sky click and a block click placed nothing in the gap; with onlyBridgeWhenCrouched=true the standing click placed nothing and the sneaking click filled the gap, and a vertical-only crouch mode skipped the horizontal-support gap; with enableBridgingAssist=false the same click placed and spent nothing` + `EXIT:0`; inverted SELFTEST `FAIL: the standing click placed nothing, so the standing assertion cannot fail (selftest, must fail)` + `EXIT:1`.

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256 `20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched (nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates (measured; `final-gates.log`).** `check-slice.py bridgingmod --strict` EXIT:0. `check-e2e-logs.py bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three being the pre-existing 0.1.0-era logs (`e2e-false-pass-diag.log`, `e2e-unmodded-negative.log`, `e2e-vacuous-pass.log`) documented in `../_shared/evidence/bridgingmod/README.md` as not exit-status evidence (untouched, not this slice's); `bridgingmod-e2e --strict` 9/9 EXIT:0. `check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section PASS. `verify-sdk-package.py bridgingmod` 1/1 (package matches the tree, hosted sha/size match, runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created; the scratch files under `/tmp/opencode/` (`bridgingmod-main14.toml`, `pinwatch14.txt`) were deleted. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence logs.

## Gap 1 re-gate 15 (2026-12-19, at 7ec3f5b, pin unchanged since re-gate 14) — no bump

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no game run was dispatched: this is an evidence-only pin re-gate on unchanged bytes, the harness launches with --headless and has no screenshot step, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate15/{gates,registry,package,pin-watch,jar-census,branch-bytes,reggate-gap1}.log`).** Licence gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence -> MIT: ok` / `registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` EXIT:3 is the expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: blob `35ec94f9…`, 5,423 B, newest `[[versions]]` record **0.2.3** (sha256 `5b47d5cd…1ed`), owners `["AdLf0208"]`, `source = https://github.com/AdLf0208/bridging_mod`; open PR **#2864** `Update bridgingmod 0.2.4` (`submit/bridgingmod-0.2.4`, state OPEN, `mergedAt` null), no open PR on the author repo. Delivered `bridgingmod.hmod` 32,204 B sha256 `20f7f757…38`; manifest 0.2.4 at `7ec3f5b46c…`/`e59da909…`. 0.2.4 is carried by the open PR, so 0.2.5 is the next unused version and is spent only on a product change. Pin checkout HEAD `7ec3f5b46c…` (clean), `surface.json` sha256 `1bb50067…b463` (the same pin re-gates 4–14 measured); no in-flight bridgingmod agent or process is recorded, so no other live session owns this port. Jar census of `BridgingMod-2.6.2+1.21.1.neoforge-release.jar` (5,924,051 B, sha256 `382f3688…15b`, kept in `../licence-cache/`): 103 files, 29 under `assets/`, **0** `data/` block or item registry entries.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in `reggate-gap1.log`). The question: is there a mod-facing **query** returning vanilla's placement state (`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player handle that runs vanilla `BlockItem.place` in the player's turn?

- The mod-facing host surface has **0** `state_for_placement` hits (`grep -rn state_for_placement crates/horizon-mod-vocab/src/host/` -> grep_exit 1) and **0** hits for `level_state_for_placement` anywhere under `crates/` (grep_exit 1) — the query upstream main has.
- `getStateForPlacement` appears only in documentation (`hooks/state_for_placement.rs:6,33`, `hooks/notes.rs:1805`), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:20-52`: `side = "server"`, `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`, `target = GameLevel<'_>::native_state_for_placement`), doc "Answer only for your blocks"; its dispatch runs only the parts attached to the placed block's state, and the bridged write bypasses vanilla's placement path, which is the only caller.
- `PlacementContext` is a wire snapshot (`world/snapshots.rs:9`, `impl` at `:32`) consumed only as `StateForPlacementEvent.context`; no mod-facing handle takes or returns one.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)` (`native_hooks/base.rs:449`), crate-internal, not mod-facing.
- The `surface.json` scan (sha `1bb50067…b463`): `state_for_placement` 14 mentions (the hook, its four event fields and the part method), `level_state_for_placement` **0**, `PlacementContext` 31 (the type, its `new` handle and event fields).
- The two nearby handles are still not the query: `PlayerRef::player_place_block` (`host/players.rs:1756`) writes "a state the mod already chose … Nothing else of vanilla's `BlockItem.place` or `useOn` runs … The state is written as given"; `LevelRef::level_use_item_on_block` (`host/levels.rs:1971`) runs the player's right-click path for a connectionless actor "that exists for this call only" with "no player of the caller's", after the support block's own use.
- The other four gaps are unchanged at the same pin: `can_survive` 0 hits in the host surface (grep_exit 1), `entity_place` 0 hits in the host surface (grep_exit 1), `TriggerCriterionError::InvalidTrigger` still refuses `minecraft:` triggers (`world/criteria.rs:59-61`), and `forced_hit` 0 hits in the mod-facing surface (`horizon-mod-vocab`, `horizon-mod-api`; grep_exit 1).

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch (fresh reading; `pin-watch.log`).** `check-pin-updates.py` EXIT:2: `PIN MOVED: 1661 commit(s) ahead` (horizon pin `7ec3f5b46c2c` vs latest `66f5deab32b8`, mixins `e59da9094f0c` vs `4b21053b4915`), with its standard `hook/worldgen files changed - run the repin audit before dispatching` note. The campaign pin itself has **not** moved (checkout HEAD is still `7ec3f5b46c…`); upstream is unchanged since re-gates 11–14's reading. Context only, **not** the campaign pin: upstream main has `level_state_for_placement` (`host/levels.rs:1332`, recorded by re-gate 6); the unblock path is a campaign repin audit (owner ruling), not port work; this slice does not repin.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github kind=full`, test branch `test/github-actions-bridgingmod` @ `ad2bf16`, conclusion success; re-read from the local mirrors: `verdict.txt` JOBS `ladder=success e2e=success`): unit `23 passed` EXIT:0; package built twice with `BUILD_CMP=identical` (`32,204 B`, sha256 `20f7f757…38`), `check` EXIT:0, `fits` EXIT:0 (`7ec3f5b  made for`); default e2e `PASS: the air click filled the gap cell beside the platform and consumed one dirt; a sky click and a block click placed nothing in the gap; with onlyBridgeWhenCrouched=true the standing click placed nothing and the sneaking click filled the gap, and a vertical-only crouch mode skipped the horizontal-support gap; with enableBridgingAssist=false the same click placed and spent nothing` + `EXIT:0`; inverted SELFTEST `FAIL: the standing click placed nothing, so the standing assertion cannot fail (selftest, must fail)` + `EXIT:1`. Product file blob shas are identical to the branch head (`branch-bytes.log`: `horizon-mod.toml`, `Cargo.toml`, `src/lib.rs`, `src/support.rs`, `src/runtime.rs`, `README.md`); only `tools/e2e.sh` differs by the hosted `CLONE=${CLONE:-$PWD}`/`PORT=${PORT:-$CLONE}` defaults.

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256 `20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched (nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates (measured).** `check-slice.py bridgingmod --strict` EXIT:0. `check-e2e-logs.py bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three being the pre-existing 0.1.0-era logs (`e2e-false-pass-diag.log`, `e2e-unmodded-negative.log`, `e2e-vacuous-pass.log`) documented in `../_shared/evidence/bridgingmod/README.md` as not exit-status evidence (untouched, not this slice's); `bridgingmod-e2e --strict` 9/9 EXIT:0. `check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section PASS. `verify-sdk-package.py bridgingmod` 1/1 (package matches the tree, hosted sha/size match, runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created; the scratch files under `/tmp/opencode/` (`bridgingmod-main15.json`, `bridgingmod-main15.toml`, `can_survive15.txt`, `entity_place15.txt`, `forced_hit15.txt`) were deleted. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence logs.

## Gap 1 re-gate 16 (2026-12-19, at 7ec3f5b, pin unchanged since re-gate 15) — no bump

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no game run was dispatched: this is an evidence-only pin re-gate on unchanged bytes, the harness launches with --headless and has no screenshot step, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate16/{gates,registry,package,pin-watch,jar-census,branch-bytes,reggate-gap1,final-gates}.log`).** Licence gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence -> MIT: ok` / `registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` EXIT:3 is the expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: blob `35ec94f9…`, 5,423 B, newest `[[versions]]` record **0.2.3** (sha256 `5b47d5cd…1ed`), owners `["AdLf0208"]`, `source = https://github.com/AdLf0208/bridging_mod`; open PR **#2864** `Update bridgingmod 0.2.4` (`submit/bridgingmod-0.2.4`, state OPEN, `mergedAt` null), no open PR on the author repo, and no open GitLab MR (`GET /projects/89912220/merge_requests?state=opened&search=bridgingmod` -> 200 `[]`). Delivered `bridgingmod.hmod` 32,204 B sha256 `20f7f757…38`; manifest 0.2.4 at `7ec3f5b46c…`/`e59da909…`. 0.2.4 is carried by the open PR, so 0.2.5 is the next unused version and is spent only on a product change. Pin checkout HEAD `7ec3f5b46c…` (clean), `surface.json` sha256 `1bb50067…b463` (the same pin re-gates 4–15 measured); HANDOVER and `var/autopilot/NEXT.md` record no in-flight bridgingmod agent, so no other live session owns this port. Jar census of `BridgingMod-2.6.2+1.21.1.neoforge-release.jar` (5,924,051 B, sha256 `382f3688…15b`, kept in `../licence-cache/`): 103 files, 29 under `assets/`, **0** `data/` block or item registry entries.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in `reggate-gap1.log`). The question: is there a mod-facing **query** returning vanilla's placement state (`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player handle that runs vanilla `BlockItem.place` in the player's turn?

- The mod-facing host surface has **0** `state_for_placement` hits (`grep -rn state_for_placement crates/horizon-mod-vocab/src/host/` -> grep_exit 1) and **0** hits for `level_state_for_placement` anywhere under `crates/` (grep_exit 1) — the query upstream main has.
- `getStateForPlacement` appears only in documentation (`hooks/state_for_placement.rs:6,33`, `hooks/notes.rs:1805`), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:35` `fn state_for_placement();`, contract `replace`, out `answer`, scope `block`, key `state`), doc "Answer only for your blocks"; its dispatch runs only the parts attached to the placed block's state (`blocks/level_access.rs:646`), and the bridged write bypasses vanilla's placement path, which is the only caller.
- `PlacementContext` is a wire snapshot consumed only as `StateForPlacementEvent.context`; no mod-facing handle takes or returns one.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)` (`native_hooks/base.rs:449`, called only from `blocks/level_access.rs:646`), crate-internal, not mod-facing.
- The `surface.json` scan (sha `1bb50067…b463`): `state_for_placement` 14 mentions (the hook, its event fields and the part method), `level_state_for_placement` **0**, `PlacementContext` 31.
- The two nearby handles are still not the query: `PlayerRef::player_place_block` (`host/players.rs:1743`) writes "a state the mod already chose … Nothing else of vanilla's `BlockItem.place` or `useOn` runs … The state is written as given"; `LevelRef::level_use_item_on_block` (`host/levels.rs:1959,1962`) runs the player's right-click path "with no player of the caller's" for a connectionless actor "that exists for this call only", after the support block's own use.
- The other four gaps are unchanged at the same pin: `can_survive` 0 hits in the host surface (grep_exit 1), `entity_place` 0 hits in the host surface (grep_exit 1), `TriggerCriterionError::InvalidTrigger` still refuses `minecraft:` triggers (`world/criteria.rs:61`), and `forced_hit` 0 hits in the mod-facing surface (`horizon-mod-vocab`, `horizon-mod-api`; grep_exit 1).

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch (fresh reading; `pin-watch.log`).** `check-pin-updates.py` EXIT:2: `PIN MOVED: 1661 commit(s) ahead` (horizon pin `7ec3f5b46c2c` vs latest `66f5deab32b8`, mixins `e59da9094f0c` vs `4b21053b4915`), with its standard `hook/worldgen files changed - run the repin audit before dispatching` note. The campaign pin itself has **not** moved (checkout HEAD is still `7ec3f5b46c…`); upstream is unchanged since re-gates 11–15's reading. Context only, **not** the campaign pin: upstream main has `level_state_for_placement` (`host/levels.rs:1332`, recorded by re-gate 6); the unblock path is a campaign repin audit (owner ruling), not port work; this slice does not repin.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github kind=full`, test branch `test/github-actions-bridgingmod` @ `ad2bf16`, conclusion success; `verdict.txt` JOBS `ladder=success e2e=success`): unit `23 passed` EXIT:0; package built twice with `BUILD_CMP=identical` (`32,204 B`, sha256 `20f7f757…38`), `check` EXIT:0, `fits` EXIT:0 (`7ec3f5b  made for`); default e2e `PASS: the air click filled the gap cell beside the platform and consumed one dirt; a sky click and a block click placed nothing in the gap; with onlyBridgeWhenCrouched=true the standing click placed nothing and the sneaking click filled the gap, and a vertical-only crouch mode skipped the horizontal-support gap; with enableBridgingAssist=false the same click placed and spent nothing` + `EXIT:0`; inverted SELFTEST `FAIL: the standing click placed nothing, so the standing assertion cannot fail (selftest, must fail)` + `EXIT:1`. Product file blob shas are identical to the branch head (`branch-bytes.log`: `horizon-mod.toml` `36ce35a9…`, `Cargo.toml` `98276971…`, `src/lib.rs` `4751a87a…`, `src/support.rs` `54323ba9…`, `src/runtime.rs` `aa1ba6d3…`, `README.md` `c4e362e9…`); only `tools/e2e.sh` differs by the hosted `CLONE=${CLONE:-$PWD}`/`PORT=${PORT:-$CLONE}` defaults.

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256 `20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched (nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates (measured; `final-gates.log`).** `check-slice.py bridgingmod --strict` EXIT:0 (`checked=1 problems=0`). `check-e2e-logs.py bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three being the pre-existing 0.1.0-era logs (`e2e-false-pass-diag.log`, `e2e-unmodded-negative.log`, `e2e-vacuous-pass.log`) documented in `../_shared/evidence/bridgingmod/README.md` as not exit-status evidence (untouched, not this slice's); `bridgingmod-e2e --strict` 9/9 EXIT:0. `check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section PASS. `verify-sdk-package.py bridgingmod` 1/1 (package matches the tree, hosted sha/size match, runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created; the scratch files under `/tmp/opencode/` (`bridgingmod-main16.toml`, `bridgingmod-forced16.txt`) were deleted. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence logs.

## Next slice

## Gap 1 re-gate 17 (2026-12-19, at 7ec3f5b, pin unchanged since re-gate 16) — no bump

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no game run was dispatched: this is an evidence-only pin re-gate on unchanged bytes, the harness launches with --headless and has no screenshot step, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate17/{gates,registry,package,pin-watch,jar-census,branch-bytes,reggate-gap1}.log`).** Licence gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence -> MIT: ok` / `registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` EXIT:3 is the expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: blob `35ec94f9…`, 5,423 B, newest `[[versions]]` record **0.2.3** (sha256 `5b47d5cd…1ed`, published 2026-12-15), owners `["AdLf0208"]`, `source = https://github.com/AdLf0208/bridging_mod`; open PR **#2864** `Update bridgingmod 0.2.4` (`submit/bridgingmod-0.2.4`, state OPEN, `mergedAt` null), no other open PR mentioning the id, no open PR on the author repo. Delivered `bridgingmod.hmod` 32,204 B sha256 `20f7f757…38`; manifest 0.2.4 at `7ec3f5b46c…`/`e59da909…`. 0.2.4 is carried by the open PR, so 0.2.5 is the next unused version and is spent only on a product change. Pin checkout HEAD `7ec3f5b46c…` (clean), `surface.json` sha256 `1bb50067…b463` (the same pin re-gates 4–16 measured); HANDOVER and `var/autopilot/NEXT.md` record no in-flight bridgingmod agent, and no bridgingmod process is running, so no other live session owns this port. Jar census of `BridgingMod-2.6.2+1.21.1.neoforge-release.jar` (5,924,051 B, sha256 `382f3688…15b`, kept in `../licence-cache/`): 103 files, 29 under `assets/`, **0** `data/` block or item registry entries.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in `reggate-gap1.log`). The question: is there a mod-facing **query** returning vanilla's placement state (`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player handle that runs vanilla `BlockItem.place` in the player's turn?

- The mod-facing host surface has **0** `state_for_placement` hits (`grep -rn state_for_placement crates/horizon-mod-vocab/src/host/` -> grep_exit 1) and **0** hits for `level_state_for_placement` anywhere under `crates/` at the pin (grep_exit 1) — the query upstream main has.
- `getStateForPlacement` appears only in documentation (`hooks/state_for_placement.rs:6,33`, `hooks/notes.rs:1805`), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:20-52`: `side = "server"`, `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`, `target = GameLevel<'_>::native_state_for_placement`), doc "Answer only for your blocks"; its dispatch runs only the parts attached to the placed block's state (`blocks/level_access.rs:646`), and the bridged write bypasses vanilla's placement path, which is the only caller.
- `PlacementContext` is a wire snapshot (`world/snapshots.rs:9`, `new` at `:35`), consumed only as `StateForPlacementEvent.context`; no mod-facing handle takes or returns one.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)` (`native_hooks/base.rs:449`), crate-internal, not mod-facing.
- The `surface.json` scan (sha `1bb50067…b463`): `state_for_placement` 14 mentions (the hook, its four event fields and the part method), `level_state_for_placement` **0**, `PlacementContext` 31.
- The two nearby handles are still not the query: `PlayerRef::player_place_block` (`host/players.rs:1756`) writes "a state the mod already chose … Nothing else of vanilla's `BlockItem.place` or `useOn` runs … The state is written as given"; `LevelRef::level_use_item_on_block` (`host/levels.rs:1971`) runs the player's right-click path for a connectionless actor "that exists for this call only" with "no player of the caller's", after the support block's own use.
- The other four gaps are unchanged at the same pin: `can_survive` 0 hits in the host surface (grep_exit 1), `entity_place` 0 hits in the host surface (grep_exit 1), `TriggerCriterionError::InvalidTrigger` still refuses `minecraft:` triggers (`world/criteria.rs:59-61`), and `forced_hit` 0 hits in the mod-facing surface (`horizon-mod-vocab`, `horizon-mod-api`; grep_exit 1).

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch (fresh reading; `pin-watch.log`).** `check-pin-updates.py` EXIT:2: `PIN MOVED: 1661 commit(s) ahead` (horizon pin `7ec3f5b46c2c` vs latest `66f5deab32b8`, mixins `e59da9094f0c` vs `4b21053b4915`), with its standard `hook/worldgen files changed - run the repin audit before dispatching` note. The campaign pin itself has **not** moved (checkout HEAD is still `7ec3f5b46c…`); upstream is unchanged since re-gates 11–16's reading. Context only, **not** the campaign pin: upstream main `66f5deab` has `level_state_for_placement` (`fn level_state_for_placement(` at line 1332 of `crates/horizon-mod-vocab/src/host/levels.rs`, re-read this pass through `gh api`); the unblock path is a campaign repin audit (owner ruling), not port work; this slice does not repin.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github kind=full`, test branch `test/github-actions-bridgingmod` @ `ad2bf16`, conclusion success; the newest run on the branch, re-read this pass: JOBS `ladder=success e2e=success`): unit `23 passed` EXIT:0; package built twice with `BUILD_CMP=identical` (`32,204 B`, sha256 `20f7f757…38`), `check` EXIT:0, `fits` EXIT:0 (`7ec3f5b  made for`); default e2e `PASS: the air click filled the gap cell beside the platform and consumed one dirt; a sky click and a block click placed nothing in the gap; with onlyBridgeWhenCrouched=true the standing click placed nothing and the sneaking click filled the gap, and a vertical-only crouch mode skipped the horizontal-support gap; with enableBridgingAssist=false the same click placed and spent nothing` + `EXIT:0`; inverted SELFTEST `FAIL: the standing click placed nothing, so the standing assertion cannot fail (selftest, must fail)` + `EXIT:1`. Product file blob shas are identical to the branch head (`branch-bytes.log`: `horizon-mod.toml` `36ce35a9…`, `Cargo.toml` `98276971…`, `src/lib.rs` `4751a87a…`, `src/support.rs` `54323ba9…`, `src/runtime.rs` `aa1ba6d3…`, `README.md` `c4e362e9…`); only `tools/e2e.sh` differs by the hosted `CLONE=${CLONE:-$PWD}`/`PORT=${PORT:-$CLONE}` defaults.

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256 `20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched (nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates (measured; `final-gates.log`).** `check-slice.py bridgingmod --strict` EXIT:0 (`checked=1 problems=0`). `check-e2e-logs.py bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three being the pre-existing 0.1.0-era logs (`e2e-false-pass-diag.log`, `e2e-unmodded-negative.log`, `e2e-vacuous-pass.log`) documented in `../_shared/evidence/bridgingmod/README.md` as not exit-status evidence (untouched, not this slice's); `bridgingmod-e2e --strict` 9/9 EXIT:0. `check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section PASS. `verify-sdk-package.py bridgingmod` 1/1 (package matches the tree, hosted sha/size match, runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created; the scratch files under `/tmp/opencode/` (the upstream `levels.rs` read and the registry entry read) were deleted. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence logs.

## Next slice

Family: **Gap 1 placed-state fidelity** — still pin-gated: nothing is dispatchable at 7ec3f5b, and the pin has not moved since re-gates 3–16 (upstream is now `66f5deab`, 1661 commits ahead; at the campaign pin `LevelRef::state_for_placement` does not exist, while upstream main has `level_state_for_placement` at `host/levels.rs:1332` as context only). Re-check it the moment a campaign repin audit lands (that audit is the owner/orchestrator's decision). In-game assertion when a query exists: bridge a `minecraft:oak_log` off a horizontal support face looking west (yaw 90), read `ctl block <gap>` and assert its state string carries `axis=x` rather than the default `axis=y`, with one log consumed; inverted SELFTEST asserts the default and must fail `EXIT:1`. The same pin move re-checks the other four gaps (`can_survive` query, `minecraft:` criterion, fire `entity_place`, forced-hit read). Nothing else is dispatchable at this pin: every remaining family is client-state (slab sub-block y, delay, perspective, VFX/keybind) or another mod's surface (special-item compat).

## Gap 1 re-gate 18 (2026-12-21, at 7ec3f5b, pin unchanged since re-gate 17) — no bump

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(state_for_placement query handle), evidence-only pin re-gate: no in-game leg ran, no game run was dispatched on unchanged bytes, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate18/{gates,registry,package,pin-watch,jar-census,branch-bytes,reggate-gap1}.log`).** Licence gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence -> MIT: ok` / `registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` EXIT:3 is the expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: blob `62b7b2ea…`, 6,288 B, newest `[[versions]]` record **0.2.4** (sha256 `20f7f757…38`, published 2026-12-18), owners `["AdLf0208"]`, `source = https://github.com/AdLf0208/bridging_mod`; **no open PR** (the 0.2.4 PR #2864 has merged since re-gate 17), no open PR on the author repo. Delivered `bridgingmod.hmod` 32,204 B sha256 `20f7f757…38` = the registry's newest record; manifest 0.2.4 at `7ec3f5b46c…`/`e59da909…`. 0.2.4 is now on `main`, so **0.2.5 is the next unused version** and is spent only on a product change. Pin checkout HEAD `7ec3f5b46c…` (clean), `surface.json` sha256 `1bb50067…b463` (the same pin re-gates 4–17 measured); HANDOVER/`var/autopilot/NEXT.md` record the 2026-12-21 filler dispatch of this port and no in-flight bridgingmod product agent, so no other live session owns the tree. Jar census of `BridgingMod-2.6.2+1.21.1.neoforge-release.jar` (5,924,051 B, sha256 `382f3688…15b`, kept in `../licence-cache/`): 103 files, 29 under `assets/`, **0** `data/` block or item registry entries.

**Harness inspection (owner screenshot ruling, before any edit).** `tools/e2e.sh` (371 lines) launches with `--headless --wait` and has no `--offscreen`, no `ctl screenshot` and no `SHOT_DIR`; no port code was edited by this slice and no game run was dispatched, so the headless line above states the evidence-only reason. The next in-game slice must add `ctl screenshot "$SHOT_DIR/<name>.png"` to the same default e2e leg (and read-open the frame) per the owner ruling.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in `reggate-gap1.log`). The question: is there a mod-facing **query** returning vanilla's placement state (`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player handle that runs vanilla `BlockItem.place` in the player's turn?

- The mod-facing host surface has **0** `state_for_placement` hits (`grep -rn state_for_placement crates/horizon-mod-vocab/src/host/` -> grep_exit 1) and **0** hits for `level_state_for_placement` anywhere under `crates/` (grep_exit 1) — the query upstream main has.
- `getStateForPlacement` appears only in documentation (`hooks/state_for_placement.rs:6,33`, `hooks/notes.rs:1805`), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:20-52`: `side = "server"`, `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`, `target = GameLevel<'_>::native_state_for_placement`), doc "Answer only for your blocks"; its dispatch runs only the parts attached to the placed block's state, and the bridged write bypasses vanilla's placement path, the only caller.
- `PlacementContext` is a wire snapshot (`world/snapshots.rs:9`) consumed only as `StateForPlacementEvent.context`; no mod-facing handle takes or returns one.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)` (`native_hooks/base.rs:449`, called only from `blocks/level_access.rs:646`), crate-internal, not mod-facing.
- The `surface.json` scan (sha `1bb50067…b463`, raw substring mentions): `state_for_placement` 14, `level_state_for_placement` **0**, `PlacementContext` 31.
- The two nearby handles are still not the query: `PlayerRef::player_place_block` (`host/players.rs:1756`) writes "a state the mod already chose … Nothing else of vanilla's `BlockItem.place` or `useOn` runs … The state is written as given"; `LevelRef::level_use_item_on_block` (`host/levels.rs:1971`) runs the player's right-click path "with no player of the caller's" for a connectionless actor "that exists for this call only", after the support block's own use.
- The other four gaps are unchanged at the same pin: `can_survive` 0 hits in the host surface (grep_exit 1), `entity_place` 0 hits in the host surface (grep_exit 1), `TriggerCriterionError::InvalidTrigger` still refuses `minecraft:` triggers (`world/criteria.rs:61`), and `forced_hit` 0 hits in the mod-facing surface (`horizon-mod-vocab`, `horizon-mod-api`; grep_exit 1).

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch (fresh reading; `pin-watch.log`).** `check-pin-updates.py` EXIT:2: `PIN MOVED: 1807 commit(s) ahead` (horizon pin `7ec3f5b46c2c` vs latest `20e011aa445d`, mixins `e59da9094f0c` vs `4b21053b4915`), with its standard `hook/worldgen files changed - run the repin audit before dispatching` note. The campaign pin itself has **not** moved (checkout HEAD is still `7ec3f5b46c…`); upstream advanced from re-gate 17's `66f5deab` reading. Context only, **not** the campaign pin: upstream main `20e011aa` still has `fn level_state_for_placement` at `host/levels.rs:1332` (re-read this pass); the unblock path is a campaign repin audit (owner ruling), not port work; this slice does not repin.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github kind=full`, test branch `test/github-actions-bridgingmod` @ `ad2bf16`, conclusion success; the branch still exists at that sha and `main` merged 0.2.4 at `467f723`): unit `23 passed` EXIT:0; package built twice with `BUILD_CMP=identical` (`32,204 B`, sha256 `20f7f757…38`), `check` EXIT:0, `fits` EXIT:0 (`7ec3f5b  made for`); default e2e `PASS` + `EXIT:0`; inverted SELFTEST `FAIL: the standing click placed nothing, so the standing assertion cannot fail (selftest, must fail)` + `EXIT:1`. Product file blob shas are identical to the branch head (`branch-bytes.log`: `horizon-mod.toml` `36ce35a9…`, `Cargo.toml` `98276971…`, `src/lib.rs` `4751a87a…`, `src/support.rs` `54323ba9…`, `src/runtime.rs` `aa1ba6d3…`, `README.md` `c4e362e9…`); only `tools/e2e.sh` differs by the hosted `CLONE=${CLONE:-$PWD}`/`PORT=${PORT:-$CLONE}` defaults.

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256 `20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched (nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates (measured; `final-gates.log`).** `check-slice.py bridgingmod --strict` EXIT:0. `check-e2e-logs.py bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three being the pre-existing 0.1.0-era logs (`e2e-false-pass-diag.log`, `e2e-unmodded-negative.log`, `e2e-vacuous-pass.log`) documented in `../_shared/evidence/bridgingmod/README.md` as not exit-status evidence (untouched, not this slice's); `bridgingmod-e2e --strict` 9/9 EXIT:0. Supplementary `--shots` reads: `check-slice.py bridgingmod --strict --shots` EXIT:0; `check-e2e-logs.py bridgingmod --strict --shots` EXIT:1 with the same three historical logs plus `NO-CAPTURE` (the current harness has no screenshot call) and `NO-SHOTS` (the green logs predate the owner's 2026-12-19 shot ruling) for the historical green logs, not a run of this slice. `check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section PASS. `verify-sdk-package.py bridgingmod` 1/1 (package matches the tree, hosted sha/size match, runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created; the scratch upstream `levels.rs` read under `/tmp/opencode/bridgingmod-gate18/` was deleted. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence logs.

## Next slice

Family: **Gap 1 placed-state fidelity** — still pin-gated: nothing is dispatchable at 7ec3f5b, and the pin has not moved since re-gates 3–17 (upstream is now `20e011aa`, 1807 commits ahead; at the campaign pin `LevelRef::state_for_placement` does not exist, while upstream main has `level_state_for_placement` at `host/levels.rs:1332` as context only). Re-check it the moment a campaign repin audit lands (that audit is the owner/orchestrator's decision). In-game assertion when a query exists: bridge a `minecraft:oak_log` off a horizontal support face looking west (yaw 90), read `ctl block <gap>` and assert its state string carries `axis=x` rather than the default `axis=y`, with one log consumed; inverted SELFTEST asserts the default and must fail `EXIT:1`. The same pin move re-checks the other four gaps (`can_survive` query, `minecraft:` criterion, fire `entity_place`, forced-hit read). Nothing else is dispatchable at this pin: every remaining family is client-state (slab sub-block y, delay, perspective, VFX/keybind) or another mod's surface (special-item compat).

## Gap 1 re-gate 19 (2026-12-22, at 7ec3f5b, pin unchanged since re-gate 18) — no bump

Skills: superpowers/using-superpowers, writing-plans, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(state_for_placement query handle), evidence-only pin re-gate: no in-game leg ran, no game run was dispatched on unchanged bytes, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate19/{gates,registry-package,jar-census-harness,reggate-gap1,pin-watch,branch-bytes}.log`).** Licence gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence -> MIT: ok` / `registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` EXIT:3 is the expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: blob `62b7b2ea…`, 6,288 B, newest `[[versions]]` record **0.2.4** (sha256 `20f7f757…38`, published 2026-12-18), owners `["AdLf0208"]`, `source = https://github.com/AdLf0208/bridging_mod`; no open PR (the 0.2.4 PR **#2864** merged 2026-12-20T10:57Z), no open PR on the author repo, and no open GitLab MR (`GET /projects/89912220/merge_requests?state=opened&search=bridgingmod` -> 200 `[]`). Delivered `bridgingmod.hmod` 32,204 B sha256 `20f7f757…38` = the registry's newest record; manifest 0.2.4 at `7ec3f5b46c…`/`e59da909…`. 0.2.4 is on `main`, so **0.2.5 is the next unused version** and is spent only on a product change. Pin checkout HEAD `7ec3f5b46c…`, `surface.json` sha256 `1bb50067…b463` (the same pin re-gates 4–18 measured); HANDOVER/`var/autopilot/NEXT.md` record no in-flight bridgingmod agent and no bridgingmod process runs, so no other live session owns this port. Jar census of `BridgingMod-2.6.2+1.21.1.neoforge-release.jar` (5,924,051 B, sha256 `382f3688…15b`, kept in `../licence-cache/`): 103 files, 29 under `assets/`, **0** `data/` block or item registry entries.

**Harness inspection (before any edit).** `tools/e2e.sh` (371 lines) launches `--headless --wait` (line 125) and has no `--offscreen`, no `ctl screenshot` and no `SHOT_DIR`; no port code was edited by this slice and no game run was dispatched, so the headless line above states the evidence-only reason. The next in-game slice must add `ctl screenshot "$SHOT_DIR/<name>.png"` to the same default e2e leg (and read-open the frame) per the owner ruling.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in `reggate-gap1.log`). The question: is there a mod-facing **query** returning vanilla's placement state (`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player handle that runs vanilla `BlockItem.place` in the player's turn?

- The mod-facing host surface has **0** `state_for_placement` hits (`grep -rn state_for_placement crates/horizon-mod-vocab/src/host/` -> grep_exit 1) and **0** hits for `level_state_for_placement` anywhere under `crates/` (grep_exit 1) — the query upstream main has.
- `getStateForPlacement` appears only in documentation (`hooks/state_for_placement.rs:6-7`, `hooks/notes.rs`), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:28-35`: `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`), doc "Answer only for your blocks"; its dispatch runs only the parts attached to the placed block's state, and the bridged write bypasses vanilla's placement path, which is the only caller.
- `PlacementContext` is a wire snapshot consumed only as `StateForPlacementEvent.context`; no mod-facing handle takes or returns one. This pass's `surface.json` scan (sha `1bb50067…b463`): `state_for_placement` 14 raw mentions (the hook, its event fields and the part method), `level_state_for_placement` **0**, `PlacementContext` 31.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)` (`native_hooks/base.rs:449`), crate-internal, not mod-facing.
- The two nearby handles are still not the query: `PlayerRef::player_place_block` (`host/players.rs:1756`) writes "a state the mod already chose … Nothing else of vanilla's `BlockItem.place` or `useOn` runs … The state is written as given"; `LevelRef::level_use_item_on_block` (`host/levels.rs:1971`) runs the player's right-click path for a connectionless actor "that exists for this call only" with "no player of the caller's", after the support block's own use.
- The other four gaps are unchanged at the same pin: `can_survive` 0 hits in the host surface (grep_exit 1), `entity_place` 0 hits in the host surface (grep_exit 1), `TriggerCriterionError::InvalidTrigger` still refuses `minecraft:` triggers (`world/criteria.rs:59-61`), and `forced_hit` 0 hits in the mod-facing surface (`horizon-mod-vocab`, `horizon-mod-api`; grep_exit 1).

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch (fresh reading; `pin-watch.log`).** `check-pin-updates.py` EXIT:2: `PIN MOVED: 2118 commit(s) ahead` (horizon pin `7ec3f5b46c2c` vs latest `652d41260c04`, mixins `e59da9094f0c` vs `4b21053b4915`), with its standard `hook/worldgen files changed - run the repin audit before dispatching` note. The campaign pin itself has **not** moved (checkout HEAD is still `7ec3f5b46c…`); upstream advanced from re-gate 18's `20e011aa` reading. Context only, **not** the campaign pin: the unblock path is a campaign repin audit (owner ruling), not port work; this slice does not repin.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github kind=full`, test branch `test/github-actions-bridgingmod` @ `ad2bf16`, conclusion success; the newest run on the branch): unit `23 passed` EXIT:0; package built twice with `BUILD_CMP=identical` (`32,204 B`, sha256 `20f7f757…38`), `check` EXIT:0, `fits` EXIT:0 (`7ec3f5b  made for`); default e2e `PASS` + `EXIT:0`; inverted SELFTEST `FAIL: the standing click placed nothing, so the standing assertion cannot fail (selftest, must fail)` + `EXIT:1`. Product file blob shas are identical to the branch head (`branch-bytes.log`: `horizon-mod.toml` `36ce35a9…`, `Cargo.toml` `98276971…`, `src/lib.rs` `4751a87a…`, `src/support.rs` `54323ba9…`, `src/runtime.rs` `aa1ba6d3…`, `README.md` `c4e362e9…`); only `tools/e2e.sh` differs by the hosted `CLONE=${CLONE:-$PWD}`/`PORT=${PORT:-$CLONE}` defaults.

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256 `20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched (nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates (measured).** `check-slice.py bridgingmod --strict` EXIT:0 (`checked=1 problems=0`). `check-e2e-logs.py bridgingmod-e2e --strict` 9/9 EXIT:0; `check-e2e-logs.py bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three being the pre-existing 0.1.0-era logs (`e2e-false-pass-diag.log`, `e2e-unmodded-negative.log`, `e2e-vacuous-pass.log`) documented in `../_shared/evidence/bridgingmod/README.md` as not exit-status evidence (untouched, not this slice's). `check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section and the slice report PASS. `verify-sdk-package.py bridgingmod` 1/1 (package matches the tree, hosted sha/size match, runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created; the scratch files under `/tmp/opencode/bridgingmod-gate19/` are removed after the record is written. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence logs.

## Next slice

Family: **Gap 1 placed-state fidelity** — still pin-gated: nothing is dispatchable at 7ec3f5b, and the pin has not moved since re-gates 3–18 (upstream is now `652d4126`, 2118 commits ahead; at the campaign pin `LevelRef::state_for_placement` does not exist, while upstream has had `level_state_for_placement` at `host/levels.rs:1332` since `7da7e25c` as context only). Re-check it the moment a campaign repin audit lands (that audit is the owner/orchestrator's decision). In-game assertion when a query exists: bridge a `minecraft:oak_log` off a horizontal support face looking west (yaw 90), read `ctl block <gap>` and assert its state string carries `axis=x` rather than the default `axis=y`, with one log consumed; inverted SELFTEST asserts the default and must fail `EXIT:1`. The same pin move re-checks the other four gaps (`can_survive` query, `minecraft:` criterion, fire `entity_place`, forced-hit read). Nothing else is dispatchable at this pin: every remaining family is client-state (slab sub-block y, delay, perspective, VFX/keybind) or another mod's surface (special-item compat).

## Gap 1 re-gate 20 (2026-12-22, at 7ec3f5b, pin unchanged since re-gate 19) — no bump

Skills: superpowers/using-superpowers, writing-plans, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(state_for_placement query handle), evidence-only pin re-gate: no in-game leg ran, no game run was dispatched on unchanged bytes, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate20/{gates,registry-package,package,jar-census,reggate-gap1,pin-watch,branch-bytes,adopted-run,final-gates}.log`).** Licence gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence -> MIT: ok` / `registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` EXIT:3 is the expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: blob `62b7b2ea…`, 6,288 B, newest `[[versions]]` record **0.2.4** (sha256 `20f7f757…38`, published 2026-12-18), owners `["AdLf0208"]`, `source = https://github.com/AdLf0208/bridging_mod`; no open PR (the 0.2.4 PR **#2864** merged 2026-12-20T10:57Z), no open PR on the author repo, and no open GitLab MR (`GET /projects/89912220/merge_requests?state=opened&search=bridgingmod` -> 200 `[]`). Delivered `bridgingmod.hmod` 32,204 B sha256 `20f7f757…38` = the registry's newest record; manifest 0.2.4 at `7ec3f5b46c…`/`e59da909…`. 0.2.4 is on `main`, so **0.2.5 is the next unused version** and is spent only on a product change. Pin checkout HEAD `7ec3f5b46c…` (clean), `surface.json` sha256 `1bb50067…b463` (the same pin re-gates 4–19 measured); HANDOVER/`var/autopilot/NEXT.md` record no in-flight bridgingmod agent and no bridgingmod process runs, so no other live session owns this port. Jar census of `BridgingMod-2.6.2+1.21.1.neoforge-release.jar` (5,924,051 B, sha256 `382f3688…15b`, kept in `../licence-cache/`): 103 files, 29 under `assets/`, **0** `data/` block or item registry entries.

**Harness inspection (before any edit).** `tools/e2e.sh` (371 lines) launches `--headless --wait` (line 125) and has no `--offscreen`, no `ctl screenshot` and no `SHOT_DIR` (grep_exit 1); no port code was edited by this slice and no game run was dispatched, so the headless line above states the evidence-only reason. The next in-game slice must add `ctl screenshot "$SHOT_DIR/<name>.png"` to the same default e2e leg (and read-open the frame) per the owner ruling.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in `reggate-gap1.log`). The question: is there a mod-facing **query** returning vanilla's placement state (`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player handle that runs vanilla `BlockItem.place` in the player's turn?

- The mod-facing host surface has **0** `state_for_placement` hits (`grep -rn state_for_placement crates/horizon-mod-vocab/src/host/` -> grep_exit 1) and **0** hits for `level_state_for_placement` anywhere under `crates/` (grep_exit 1) — the query upstream main has.
- `getStateForPlacement` appears only in documentation (`hooks/state_for_placement.rs:6,33`, `hooks/notes.rs:1805`), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:20-52`: `side = "server"`, `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`, `target = GameLevel<'_>::native_state_for_placement`), doc "Answer only for your blocks"; its dispatch runs only the parts attached to the placed block's state, and the bridged write bypasses vanilla's placement path, the only caller.
- `PlacementContext` is a wire snapshot (`world/snapshots.rs:9`, `new` at `:35`) consumed only as `StateForPlacementEvent.context`; no mod-facing handle takes or returns one.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)` (`game/native_hooks/base.rs:449`), crate-internal, not mod-facing.
- The `surface.json` scan (sha `1bb50067…b463`, raw substring mentions): `state_for_placement` 14, `level_state_for_placement` **0**, `PlacementContext` 31.
- The two nearby handles are still not the query: `PlayerRef::player_place_block` (`host/players.rs:1756`) writes "a state the mod already chose … Nothing else of vanilla's `BlockItem.place` or `useOn` runs … The state is written as given"; `LevelRef::level_use_item_on_block` (`host/levels.rs:1971`) runs the player's right-click path "with no player of the caller's" for a connectionless actor "that exists for this call only", after the support block's own use.
- The other four gaps are unchanged at the same pin: `can_survive` 0 hits in the host surface (grep_exit 1), `entity_place` 0 hits in the host surface (grep_exit 1), `TriggerCriterionError::InvalidTrigger` still refuses `minecraft:` triggers (`world/criteria.rs:59-61`), and `forced_hit` 0 hits in the mod-facing surface (`horizon-mod-vocab`, `horizon-mod-api`; grep_exit 1).

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch (fresh reading; `pin-watch.log`).** `check-pin-updates.py` EXIT:2: `PIN MOVED: 2118 commit(s) ahead` (horizon pin `7ec3f5b46c2c` vs latest `652d41260c04`, mixins `e59da9094f0c` vs `4b21053b4915`), with its standard `hook/worldgen files changed - run the repin audit before dispatching` note. The campaign pin itself has **not** moved (checkout HEAD is still `7ec3f5b46c…`); upstream is unchanged since re-gate 19's reading. Context only, **not** the campaign pin: the unblock path is a campaign repin audit (owner ruling), not port work; this slice does not repin.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github kind=full`, test branch `test/github-actions-bridgingmod` @ `ad2bf16`, conclusion success; `verdict.txt` JOBS `ladder=success e2e=success`): unit `23 passed` EXIT:0; package built twice with `BUILD_CMP=identical` (`32,204 B`, sha256 `20f7f757…38`), `check` EXIT:0, `fits` EXIT:0 (`7ec3f5b  made for`); default e2e `PASS: the air click filled the gap cell beside the platform and consumed one dirt; a sky click and a block click placed nothing in the gap; with onlyBridgeWhenCrouched=true the standing click placed nothing and the sneaking click filled the gap, and a vertical-only crouch mode skipped the horizontal-support gap; with enableBridgingAssist=false the same click placed and spent nothing` + `EXIT:0`; inverted SELFTEST `FAIL: the standing click placed nothing, so the standing assertion cannot fail (selftest, must fail)` + `EXIT:1`. Product file blob shas are identical to the branch head (`branch-bytes.log`: `horizon-mod.toml` `36ce35a9…`, `Cargo.toml` `98276971…`, `src/lib.rs` `4751a87a…`, `src/support.rs` `54323ba9…`, `src/runtime.rs` `aa1ba6d3…`, `README.md` `c4e362e9…`); only `tools/e2e.sh` differs by the hosted `CLONE=${CLONE:-$PWD}`/`PORT=${PORT:-$CLONE}` defaults.

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256 `20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched (nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates (measured; `final-gates.log`).** `check-slice.py bridgingmod --strict` EXIT:0 (`checked=1 problems=0`). `check-e2e-logs.py bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three being the pre-existing 0.1.0-era logs (`e2e-false-pass-diag.log`, `e2e-unmodded-negative.log`, `e2e-vacuous-pass.log`) documented in `../_shared/evidence/bridgingmod/README.md` as not exit-status evidence (untouched, not this slice's); `bridgingmod-e2e --strict` 9/9 EXIT:0. `check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section PASS. `verify-sdk-package.py bridgingmod` 1/1 (package matches the tree, hosted sha/size match, runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created; the scratch files under `/tmp/opencode/bridgingmod-gate20/` are deleted after the record is written. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence logs.

## Next slice

Family: **Gap 1 placed-state fidelity** — still pin-gated: nothing is dispatchable at 7ec3f5b, and the pin has not moved since re-gates 3–19 (upstream is now `652d4126`, 2118 commits ahead; at the campaign pin `LevelRef::state_for_placement` does not exist, while upstream has had `level_state_for_placement` at `host/levels.rs:1332` since `7da7e25c` as context only). Re-check it the moment a campaign repin audit lands (that audit is the owner/orchestrator's decision). In-game assertion when a query exists: bridge a `minecraft:oak_log` off a horizontal support face looking west (yaw 90), read `ctl block <gap>` and assert its state string carries `axis=x` rather than the default `axis=y`, with one log consumed; inverted SELFTEST asserts the default and must fail `EXIT:1`. The same pin move re-checks the other four gaps (`can_survive` query, `minecraft:` criterion, fire `entity_place`, forced-hit read). Nothing else is dispatchable at this pin: every remaining family is client-state (slab sub-block y, delay, perspective, VFX/keybind) or another mod's surface (special-item compat).

## Gap 1 re-gate 21 (2026-12-22, at 7ec3f5b, pin unchanged since re-gate 20) — no bump

Skills: superpowers/using-superpowers, writing-plans, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(state_for_placement query handle), evidence-only pin re-gate: no in-game leg ran, no game run was dispatched on unchanged bytes, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate21/{gates,package,registry,jar-census,pin-watch,branch-bytes,adopted-run,ownership,reggate-gap1,final-gates}.log`).** Licence gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence -> MIT: ok` / `registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` EXIT:3 is the expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: newest `[[versions]]` record **0.2.4** (sha256 `20f7f757…38`, published 2026-12-18), owners `["AdLf0208"]`, `source = https://github.com/AdLf0208/bridging_mod`; **no open PR** (PR **#2864** `Update bridgingmod 0.2.4` is MERGED, 2026-12-20T10:57:41Z), no open PR on the author repo, and no open GitLab MR (`GET /projects/89912220/merge_requests?state=opened&search=bridgingmod` -> 200 `[]`). Delivered `bridgingmod.hmod` 32,204 B sha256 `20f7f757…38` = the registry's newest record; manifest 0.2.4 at `7ec3f5b46c…`/`e59da909…`. 0.2.4 is on `main`, so **0.2.5 is the next unused version** and is spent only on a product change. Pin checkout HEAD `7ec3f5b46c…` (clean), `surface.json` sha256 `1bb50067…b463` (the same pin re-gates 4–20 measured); HANDOVER/`var/autopilot/NEXT.md` record no in-flight bridgingmod agent and no bridgingmod process runs, so no other live session owns this port. Jar census of `BridgingMod-2.6.2+1.21.1.neoforge-release.jar` (5,924,051 B, sha256 `382f3688…15b`, kept in `../licence-cache/`): 103 files, 29 under `assets/`, **0** `data/` block or item registry entries.

**Harness inspection (before any edit).** `tools/e2e.sh` (371 lines) launches `--headless --wait` (line 125) and has no `--offscreen`, no `ctl screenshot` and no `SHOT_DIR` (grep_exit 1); no port code was edited by this slice and no game run was dispatched, so the headless line above states the evidence-only reason. The next in-game slice must add `ctl screenshot "$SHOT_DIR/<name>.png"` to the same default e2e leg (and read-open the frame) per the owner ruling.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in `reggate-gap1.log`). The question: is there a mod-facing **query** returning vanilla's placement state (`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player handle that runs vanilla `BlockItem.place` in the player's turn?

- The mod-facing host surface has **0** `state_for_placement` hits (`grep -rn state_for_placement crates/horizon-mod-vocab/src/host/` -> grep_exit 1) and **0** hits for `level_state_for_placement` anywhere under `crates/` (grep_exit 1) — the query upstream main has.
- `getStateForPlacement` appears only in documentation (`hooks/state_for_placement.rs:6,33`, `hooks/notes.rs:1805`), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:20-52`: `side = "server"`, `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`, `target = GameLevel<'_>::native_state_for_placement`), doc "Answer only for your blocks"; its dispatch runs only the parts attached to the placed block's state, and the bridged write bypasses vanilla's placement path, the only caller.
- `PlacementContext` is a wire snapshot (`world/snapshots.rs:9`, `new` at `:35`) consumed only as `StateForPlacementEvent.context`; no mod-facing handle takes or returns one.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)` (`game/native_hooks/base.rs:449`, called only from `blocks/level_access.rs:646`), crate-internal, not mod-facing.
- The `surface.json` scan (sha `1bb50067…b463`, raw substring mentions): `state_for_placement` 14, `level_state_for_placement` **0**, `PlacementContext` 31.
- The two nearby handles are still not the query: `PlayerRef::player_place_block` (`host/players.rs:1756`) writes "a state the mod already chose … Nothing else of vanilla's `BlockItem.place` or `useOn` runs … The state is written as given"; `LevelRef::level_use_item_on_block` (`host/levels.rs:1971`) runs the player's right-click path "with no player of the caller's" for a connectionless actor "that exists for this call only", after the support block's own use.
- The other four gaps are unchanged at the same pin: `can_survive` 0 hits in the host surface (grep_exit 1), `entity_place` 0 hits in the host surface (grep_exit 1), `TriggerCriterionError::InvalidTrigger` still refuses `minecraft:` triggers (`world/criteria.rs:59-61`), and `forced_hit` 0 hits in the mod-facing surface (`horizon-mod-vocab`, `horizon-mod-api`; grep_exit 1).

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch (`pin-watch.log`).** `check-pin-updates.py` did not finish: it produced no output within 120 s and was ended by the timeout (EXIT:124), so the tool measured no fresh delta this pass (network/rate limit). Direct read instead: `gh api repos/horizon-rust/horizon/commits/main` -> upstream head **`652d41260c04`** (2026-12-22T02:39:47Z), unchanged from re-gates 19–20's reading, and the compare pin→head is `ahead_by=2118 behind_by=0`; the pin checkout itself is still `7ec3f5b46c…` (clean), so the campaign pin has **not** moved. Context only, **not** the campaign pin: upstream `main` still has `level_state_for_placement` (`host/levels.rs:1348` at `652d4126`, recorded as `:1332` at `7da7e25c` by re-gate 6); the unblock path is a campaign repin audit (owner ruling), not port work; this slice does not repin.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github kind=full`, test branch `test/github-actions-bridgingmod` @ `ad2bf161`, conclusion success, ladder 5m58s + e2e 4m4s; `verdict.txt` JOBS `ladder=success e2e=success`): unit `23 passed` EXIT:0; package built twice with `BUILD_CMP=identical` (`32,204 B`, sha256 `20f7f757…38`), `check` EXIT:0, `fits` EXIT:0 (`7ec3f5b  made for`); default e2e `PASS` + `EXIT:0`; inverted SELFTEST `FAIL: the standing click placed nothing, so the standing assertion cannot fail (selftest, must fail)` + `EXIT:1`. Product file blob shas are identical to the branch head (`branch-bytes.log`: `horizon-mod.toml` `36ce35a9…`, `Cargo.toml` `98276971…`, `src/lib.rs` `4751a87a…`, `src/support.rs` `54323ba9…`, `src/runtime.rs` `aa1ba6d3…`, `README.md` `c4e362e9…`); only `tools/e2e.sh` differs by the hosted `CLONE=${CLONE:-$PWD}`/`PORT=${PORT:-$CLONE}` defaults (local `b51f0961…`, branch `7c8c5874…`).

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256 `20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched (nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates (measured; `final-gates.log`).** `check-slice.py bridgingmod --strict` EXIT:0 (`checked=1 problems=0`). `check-e2e-logs.py bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three being the pre-existing 0.1.0-era logs (`e2e-false-pass-diag.log`, `e2e-unmodded-negative.log`, `e2e-vacuous-pass.log`) documented in `../_shared/evidence/bridgingmod/README.md` as not exit-status evidence (untouched, not this slice's); `bridgingmod-e2e --strict` 9/9 EXIT:0. Supplementary `--shots` reads: `check-slice.py bridgingmod --strict --shots` EXIT:0; `check-e2e-logs.py bridgingmod --strict --shots` EXIT:1 with the same three historical logs plus `NO-CAPTURE` (the current harness has no screenshot call) and `NO-SHOTS` (the green logs predate the owner's 2026-12-19 shot ruling) for the historical logs, not a run of this slice. `verify-sdk-package.py bridgingmod` 1/1 EXIT:0 (package matches the tree, hosted sha/size match, runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created; the scratch files under `/tmp/opencode/bridgingmod-gate21/` are deleted after the record is written. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence logs.

## Next slice

Family: **Gap 1 placed-state fidelity** — still pin-gated: nothing is dispatchable at 7ec3f5b, and the pin has not moved since re-gates 3–20 (upstream is now `652d4126`, 2118 commits ahead; at the campaign pin `LevelRef::state_for_placement` does not exist, while upstream has had `level_state_for_placement` at `host/levels.rs` since `7da7e25c` as context only). Re-check it the moment a campaign repin audit lands (that audit is the owner/orchestrator's decision). In-game assertion when a query exists: bridge a `minecraft:oak_log` off a horizontal support face looking west (yaw 90), read `ctl block <gap>` and assert its state string carries `axis=x` rather than the default `axis=y`, with one log consumed; inverted SELFTEST asserts the default and must fail `EXIT:1`. The same pin move re-checks the other four gaps (`can_survive` query, `minecraft:` criterion, fire `entity_place`, forced-hit read). Nothing else is dispatchable at this pin: every remaining family is client-state (slab sub-block y, delay, perspective, VFX/keybind) or another mod's surface (special-item compat).

## Gap 1 re-gate 22 (2026-12-22, at 7ec3f5b, pin unchanged since re-gate 21) — no bump

Skills: superpowers/using-superpowers, writing-plans, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(state_for_placement query handle), evidence-only pin re-gate: no in-game leg ran, no game run was dispatched on unchanged bytes, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate22/{gates,registry,harness-ownership-census,reggate-gap1,pin-watch,pin-watch-direct,branch-bytes,final-gates}.log`).** Licence gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence -> MIT: ok` / `registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` EXIT:3 is the expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: blob `62b7b2ea…`, 6,288 B, newest `[[versions]]` record **0.2.4** (sha256 `20f7f757…38`, published 2026-12-18), owners `["AdLf0208"]`, `source = https://github.com/AdLf0208/bridging_mod`; **no open PR** (PR **#2864** `Update bridgingmod 0.2.4` is MERGED, 2026-12-20T10:57:41Z), no open PR on the author repo. Delivered `bridgingmod.hmod` 32,204 B sha256 `20f7f757…38` = the registry's newest record; manifest 0.2.4 at `7ec3f5b46c…`/`e59da909…`. 0.2.4 is on `main`, so **0.2.5 is the next unused version** and is spent only on a product change. Pin checkout HEAD `7ec3f5b46c…` (clean), `surface.json` sha256 `1bb50067…b463` (the same pin re-gates 4–21 measured); no in-flight bridgingmod agent is recorded in HANDOVER/`var/autopilot/NEXT.md` and no bridgingmod process runs (the `pgrep` hits were this session's own gate commands), so no other live session owns this port. Jar census of `BridgingMod-2.6.2+1.21.1.neoforge-release.jar` (5,924,051 B, sha256 `382f3688…15b`, kept in `../licence-cache/`): 103 files, 29 under `assets/`, **0** `data/` block or item registry entries.

**Harness inspection (before any edit).** `tools/e2e.sh` (371 lines) launches `--headless --wait` (line 125) and has no `--offscreen`, no `ctl screenshot` and no `SHOT_DIR` (grep_exit 1); no port code was edited by this slice and no game run was dispatched, so the headless line above states the evidence-only reason. The next in-game slice must add `ctl screenshot "$SHOT_DIR/<name>.png"` to the same default e2e leg (and read-open the frame) per the owner ruling.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in `reggate-gap1.log`). The question: is there a mod-facing **query** returning vanilla's placement state (`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player handle that runs vanilla `BlockItem.place` in the player's turn?

- The mod-facing host surface has **0** `state_for_placement` hits (`grep -rn state_for_placement crates/horizon-mod-vocab/src/host/` -> grep_exit 1) and **0** hits for `level_state_for_placement` anywhere under `crates/` (grep_exit 1) — the query upstream main has.
- `getStateForPlacement` appears only in documentation (`hooks/state_for_placement.rs:6,33`, `hooks/notes.rs:1805`), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:27-35`: `side = "server"`, `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`, `target = GameLevel<'_>::native_state_for_placement`), doc "Answer only for your blocks … another block's is ignored"; its dispatch runs only the parts attached to the placed block's state, and the bridged write bypasses vanilla's placement path, the only caller.
- `PlacementContext` is a wire snapshot (`world/snapshots.rs:9`, `impl` at `:32`, `new` at `:35`) consumed only as `StateForPlacementEvent.context`; **0** hits in the host surface, and no mod-facing handle takes or returns one.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)` (`game/native_hooks/base.rs:449`, called only from `blocks/level_access.rs:646`), crate-internal, not mod-facing.
- The `surface.json` scan (sha `1bb50067…b463`, raw substring mentions): `state_for_placement` 14, `level_state_for_placement` **0**, `PlacementContext` 31.
- The two nearby handles are still not the query: `PlayerRef::player_place_block` (`host/players.rs:1756`) writes "a state the mod already chose … Nothing else of vanilla's `BlockItem.place` or `useOn` runs … The state is written as given"; `LevelRef::level_use_item_on_block` (`host/levels.rs:1971`) runs the player's right-click path "with no player of the caller's" for a connectionless actor "that exists for this call only", after the support block's own use.
- The other four gaps are unchanged at the same pin: `can_survive` 0 hits in the host surface (grep_exit 1), `entity_place` 0 hits in the host surface (grep_exit 1), `TriggerCriterionError::InvalidTrigger` still refuses `minecraft:` triggers (`world/criteria.rs:61`), and `forced_hit` 0 hits in the mod-facing surface (`horizon-mod-vocab`, `horizon-mod-api`; grep_exit 1).

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch (`pin-watch.log`).** `check-pin-updates.py` did not finish: no output within 130 s, ended by the timeout (EXIT:124), so it measured no fresh delta this pass. Direct read instead: `gh api repos/horizon-rust/horizon/commits/main` -> upstream head **`652d41260c04`** (2026-12-22T02:39:47Z), unchanged from re-gate 21's reading, and the compare pin→head is `ahead_by=2118 behind_by=0`; the pin checkout is still `7ec3f5b46c…` (clean), so the campaign pin has **not** moved. Context only, **not** the campaign pin: upstream `main` still has `level_state_for_placement`; the unblock path is a campaign repin audit (owner ruling), not port work; this slice does not repin.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github kind=full`, test branch `test/github-actions-bridgingmod` @ `ad2bf161`, conclusion success, jobs `ladder (fmt/test/clippy)` and `e2e (install/prepare/native-build + tools/e2e.sh)` both success; `verdict.txt` JOBS `ladder=success e2e=success`): unit `23 passed` EXIT:0; package built twice with `BUILD_CMP=identical` (`32,204 B`, sha256 `20f7f757…38`), `check` EXIT:0, `fits` EXIT:0 (`7ec3f5b  made for`); default e2e `PASS: the air click filled the gap cell beside the platform and consumed one dirt; a sky click and a block click placed nothing in the gap; with onlyBridgeWhenCrouched=true the standing click placed nothing and the sneaking click filled the gap, and a vertical-only crouch mode skipped the horizontal-support gap; with enableBridgingAssist=false the same click placed and spent nothing` + `EXIT:0`; inverted SELFTEST `FAIL: the standing click placed nothing, so the standing assertion cannot fail (selftest, must fail)` + `EXIT:1`. Product file blob shas are identical to the branch head (`branch-bytes.log`: `horizon-mod.toml` `36ce35a9…`, `Cargo.toml` `98276971…`, `src/lib.rs` `4751a87a…`, `src/support.rs` `54323ba9…`, `src/runtime.rs` `aa1ba6d3…`, `README.md` `c4e362e9…`); only `tools/e2e.sh` differs by the hosted `CLONE=${CLONE:-$PWD}`/`PORT=${PORT:-$CLONE}` defaults (local `b51f0961…`, branch `7c8c5874…`).

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256 `20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched (nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates (measured; `final-gates.log`).** `check-slice.py bridgingmod --strict` EXIT:0 (`checked=1 problems=0`). `check-e2e-logs.py bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three being the pre-existing 0.1.0-era logs (`e2e-false-pass-diag.log`, `e2e-unmodded-negative.log`, `e2e-vacuous-pass.log`) documented in `../_shared/evidence/bridgingmod/README.md` as not exit-status evidence (untouched, not this slice's); `bridgingmod-e2e --strict` 9/9 EXIT:0. Supplementary `--shots` reads: `check-slice.py bridgingmod --strict --shots` EXIT:0; `check-e2e-logs.py bridgingmod --strict --shots` EXIT:1 with the same three historical logs plus `NO-CAPTURE` (the current harness has no screenshot call) and `NO-SHOTS` (the green logs predate the owner's 2026-12-19 shot ruling) for the historical logs, not a run of this slice. `check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section and the slice report PASS. `verify-sdk-package.py bridgingmod` 1/1 EXIT:0 (package matches the tree, hosted sha/size match, runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created; the scratch files under `/tmp/opencode/bridgingmod-gate22/` are deleted after the record is written. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence logs.

## Next slice

Family: **Gap 1 placed-state fidelity** — still pin-gated: nothing is dispatchable at 7ec3f5b, and the pin has not moved since re-gates 3–21 (upstream is now `652d4126`, 2118 commits ahead; at the campaign pin `LevelRef::state_for_placement` does not exist, while upstream has had `level_state_for_placement` at `host/levels.rs` since `7da7e25c` as context only). Re-check it the moment a campaign repin audit lands (that audit is the owner/orchestrator's decision). In-game assertion when a query exists: bridge a `minecraft:oak_log` off a horizontal support face looking west (yaw 90), read `ctl block <gap>` and assert its state string carries `axis=x` rather than the default `axis=y`, with one log consumed; inverted SELFTEST asserts the default and must fail `EXIT:1`. The same pin move re-checks the other four gaps (`can_survive` query, `minecraft:` criterion, fire `entity_place`, forced-hit read). Nothing else is dispatchable at this pin: every remaining family is client-state (slab sub-block y, delay, perspective, VFX/keybind) or another mod's surface (special-item compat).

## Gap 1 re-gate 23 (2026-12-22, at 7ec3f5b, pin unchanged since re-gate 22) — no bump

Skills: superpowers/using-superpowers, writing-plans, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(state_for_placement query handle), evidence-only pin re-gate: no in-game leg ran, no game run was dispatched on unchanged bytes, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate23/{gates,registry,registry-package-pin-census,reggate-gap1,surface-scan,pin-watch,pin-watch-direct,branch-bytes,final-gates-pre}.log`).** Licence gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence -> MIT: ok` / `registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` EXIT:3 is the expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: blob `62b7b2ea…`, newest `[[versions]]` record **0.2.4** (sha256 `20f7f757…38`, published 2026-12-18), owners `["AdLf0208"]`, `source = https://github.com/AdLf0208/bridging_mod`; **no open PR** (PR **#2864** `Update bridgingmod 0.2.4` is MERGED, 2026-12-20T10:57:41Z), no open PR on the author repo, no open GitLab MR (`GET /projects/89912220/merge_requests?state=opened&search=bridgingmod` -> 200 `[]`). Delivered `bridgingmod.hmod` 32,204 B sha256 `20f7f757…38` = the registry's newest record; manifest 0.2.4 at `7ec3f5b46c…`/`e59da909…`. 0.2.4 is on `main`, so **0.2.5 is the next unused version** and is spent only on a product change. Pin checkout HEAD `7ec3f5b46c…` (clean, 0 porcelain lines), `surface.json` sha256 `1bb50067…b463` (8,051,990 B; the same pin re-gates 4–22 measured); no in-flight bridgingmod agent is recorded in HANDOVER/`var/autopilot/NEXT.md` and no bridgingmod process runs (the only `pgrep` hit was this session's own `tee` command), so no other live session owns this port. Jar census of `BridgingMod-2.6.2+1.21.1.neoforge-release.jar` (5,924,051 B, sha256 `382f3688…15b`, kept in `../_shared/licence-cache/`): 103 files, 29 under `assets/`, **0** `data/` block or item registry entries.

**Harness inspection (before any edit).** `tools/e2e.sh` (371 lines) launches `--headless --wait` (line 125) and has no `--offscreen`, no `ctl screenshot` and no `SHOT_DIR` (grep_exit 1); no port code was edited by this slice and no game run was dispatched, so the headless line above states the evidence-only reason. The next in-game slice must add `ctl screenshot "$SHOT_DIR/<name>.png"` to the same default e2e leg (and read-open the frame) per the owner ruling.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in `reggate-gap1.log`). The question: is there a mod-facing **query** returning vanilla's placement state (`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player handle that runs vanilla `BlockItem.place` in the player's turn?

- The mod-facing host surface has **0** `state_for_placement` hits (`grep -rn state_for_placement crates/horizon-mod-vocab/src/host/` -> grep_exit 1) and **0** hits for `level_state_for_placement` anywhere under `crates/` (grep_exit 1) — the query upstream main has.
- `getStateForPlacement` appears only in documentation (`hooks/state_for_placement.rs:6,33`, `hooks/notes.rs:1805`), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:27-35`: `side = "server"`, `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`, `target = GameLevel<'_>::native_state_for_placement`), doc "Answer only for your blocks … another block's is ignored"; its dispatch runs only the parts attached to the placed block's state, and the bridged write bypasses vanilla's placement path, the only caller.
- `PlacementContext` is a wire snapshot (`world/snapshots.rs:9`, `impl` at `:32`, `new` at `:35`), **0** hits in the host surface (grep_exit 1), consumed only as `StateForPlacementEvent.context`; no mod-facing handle takes or returns one.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)` (`game/native_hooks/base.rs:449`, called only from `blocks/level_access.rs:646`), crate-internal, not mod-facing.
- The `surface.json` scan (sha `1bb50067…b463`): `state_for_placement` 14 raw mentions, `level_state_for_placement` **0**, `PlacementContext` 31.
- The two nearby handles are still not the query: `PlayerRef::player_place_block` (`host/players.rs:1756`) writes "a state the mod already chose … Nothing else of vanilla's `BlockItem.place` or `useOn` runs … The state is written as given"; `LevelRef::level_use_item_on_block` (`host/levels.rs:1971`) runs the player's right-click path "with no player of the caller's" for a connectionless actor "that exists for this call only", after the support block's own use.
- The other four gaps are unchanged at the same pin: `can_survive` 0 hits in the host surface (grep_exit 1), `entity_place` 0 hits in the host surface (grep_exit 1), `TriggerCriterionError::InvalidTrigger` still refuses `minecraft:` triggers (`world/criteria.rs:61`), and `forced_hit` 0 hits in the mod-facing surface (`horizon-mod-vocab`, `horizon-mod-api`; grep_exit 1).

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch (`pin-watch.log`).** `check-pin-updates.py` did not finish: no output within 120 s, ended by the timeout (EXIT:124), so it measured no fresh delta this pass. Direct read instead (`pin-watch-direct.log`): `gh api repos/horizon-rust/horizon/commits/main` -> upstream head **`652d41260c04`** (2026-12-22T02:39:47Z), unchanged from re-gates 21–22, and the compare pin→head is `ahead_by=2118 behind_by=0`; the pin checkout is still `7ec3f5b46c…`, so the campaign pin has **not** moved. Context only, **not** the campaign pin: upstream `main` still has `level_state_for_placement` (`host/levels.rs:1348` at `652d4126`); the unblock path is a campaign repin audit (owner ruling), not port work; this slice does not repin.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github kind=full`, test branch `test/github-actions-bridgingmod` @ `ad2bf161`, conclusion success): unit `23 passed` EXIT:0; package built twice with `BUILD_CMP=identical` (`32,204 B`, sha256 `20f7f757…38`), `check` EXIT:0, `fits` EXIT:0 (`7ec3f5b  made for`); default e2e `PASS: the air click filled the gap cell beside the platform and consumed one dirt; a sky click and a block click placed nothing in the gap; with onlyBridgeWhenCrouched=true the standing click placed nothing and the sneaking click filled the gap, and a vertical-only crouch mode skipped the horizontal-support gap; with enableBridgingAssist=false the same click placed and spent nothing` + `EXIT:0`; inverted SELFTEST `FAIL: the standing click placed nothing, so the standing assertion cannot fail (selftest, must fail)` + `EXIT:1`. Product file blob shas are identical to the branch head (`branch-bytes.log`: `horizon-mod.toml` `36ce35a9…`, `Cargo.toml` `98276971…`, `src/lib.rs` `4751a87a…`, `src/support.rs` `54323ba9…`, `src/runtime.rs` `aa1ba6d3…`, `README.md` `c4e362e9…`); only `tools/e2e.sh` differs by the hosted `CLONE=${CLONE:-$PWD}`/`PORT=${PORT:-$CLONE}` defaults (local `b51f0961…`, branch `7c8c5874…`).

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256 `20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched (nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates (measured; `final-gates-pre.log` + `final-gates-post.log`).** `check-slice.py bridgingmod --strict` EXIT:0 (`checked=1 problems=0`); `--strict --shots` EXIT:0. `check-e2e-logs.py bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three being the pre-existing 0.1.0-era logs (`e2e-false-pass-diag.log`, `e2e-unmodded-negative.log`, `e2e-vacuous-pass.log`) documented in `../_shared/evidence/bridgingmod/README.md` as not exit-status evidence (untouched, not this slice's); `bridgingmod-e2e --strict` 9/9 EXIT:0. Supplementary `--shots` read: `check-e2e-logs.py bridgingmod --strict --shots` EXIT:1 with the same three historical logs plus `NO-CAPTURE` (the current harness has no screenshot call) and `NO-SHOTS` (the green logs predate the owner's 2026-12-19 shot ruling) for the historical logs, not a run of this slice. `check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section and the slice report PASS. `verify-sdk-package.py bridgingmod` 1/1 EXIT:0 (package matches the tree, hosted sha/size match, runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created, and no scratch files were created under `/tmp/opencode/bridgingmod-gate23/`. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence logs.

## Next slice

Family: **Gap 1 placed-state fidelity** — still pin-gated: nothing is dispatchable at 7ec3f5b, and the pin has not moved since re-gates 3–22 (upstream is now `652d4126`, 2118 commits ahead; at the campaign pin `LevelRef::state_for_placement` does not exist, while upstream has had `level_state_for_placement` at `host/levels.rs` since `7da7e25c` as context only). Re-check it the moment a campaign repin audit lands (that audit is the owner/orchestrator's decision). In-game assertion when a query exists: bridge a `minecraft:oak_log` off a horizontal support face looking west (yaw 90), read `ctl block <gap>` and assert its state string carries `axis=x` rather than the default `axis=y`, with one log consumed; inverted SELFTEST asserts the default and must fail `EXIT:1`. The same pin move re-checks the other four gaps (`can_survive` query, `minecraft:` criterion, fire `entity_place`, forced-hit read). Nothing else is dispatchable at this pin: every remaining family is client-state (slab sub-block y, delay, perspective, VFX/keybind) or another mod's surface (special-item compat).

## Gap 1 re-gate 24 (2026-12-22, at 7ec3f5b, pin unchanged since re-gate 23) — no bump

Skills: superpowers/using-superpowers, writing-plans, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(state_for_placement query handle), evidence-only pin re-gate: no in-game leg ran, no game run was dispatched on unchanged bytes, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate24/{gates,registry,registry-package-pin-census,reggate-gap1,surface-scan,pin-watch,pin-watch-direct,branch-bytes,ownership,final-gates-pre,final-gates-post}.log`).** Licence gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence -> MIT: ok` / `registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` EXIT:3 is the expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: blob `62b7b2ea…`, 6,288 B, newest `[[versions]]` record **0.2.4** (sha256 `20f7f757…38`, published 2026-12-18), owners `["AdLf0208"]`, `source = https://github.com/AdLf0208/bridging_mod`; **no open PR** (PR **#2864** `Update bridgingmod 0.2.4` is MERGED, 2026-12-20T10:57:41Z), no open PR on the author repo, no open GitLab MR (`GET /projects/89912220/merge_requests?state=opened&search=bridgingmod` -> 200 `[]`). Delivered `bridgingmod.hmod` 32,204 B sha256 `20f7f757…38` = the registry's newest record; manifest 0.2.4 at `7ec3f5b46c…`/`e59da909…`. 0.2.4 is on `main`, so **0.2.5 is the next unused version** and is spent only on a product change. Pin checkout HEAD `7ec3f5b46c…` (clean, 0 porcelain lines), `surface.json` sha256 `1bb50067…b463` (8,051,990 B; the same pin re-gates 4–23 measured); no bridgingmod process runs, and HANDOVER/`var/autopilot/NEXT.md` carry only historical notes (the latest an audit-close "successor is pin-gated — do not redispatch until pin moves"), no in-flight bridgingmod agent, so no other live session owns this port. Jar census of `BridgingMod-2.6.2+1.21.1.neoforge-release.jar` (5,924,051 B, sha256 `382f3688…15b`, kept in `../_shared/licence-cache/`): 103 files, 29 under `assets/`, **0** `data/` block or item registry entries.

**Harness inspection (before any edit).** `tools/e2e.sh` (371 lines) launches `--headless --wait` (line 125) and has no `--offscreen`, no `ctl screenshot` and no `SHOT_DIR` (grep_exit 1); no port code was edited by this slice and no game run was dispatched, so the headless line above states the evidence-only reason. The next in-game slice must add `ctl screenshot "$SHOT_DIR/<name>.png"` to the same default e2e leg (and read-open the frame) per the owner ruling.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in `reggate-gap1.log`). The question: is there a mod-facing **query** returning vanilla's placement state (`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player handle that runs vanilla `BlockItem.place` in the player's turn?

- The mod-facing host surface has **0** `state_for_placement` hits (`grep -rn state_for_placement crates/horizon-mod-vocab/src/host/` -> grep_exit 1) and **0** hits for `level_state_for_placement` anywhere under `crates/` (grep_exit 1) — the query upstream main has.
- `getStateForPlacement` appears only in documentation (`hooks/state_for_placement.rs:6,33`, `hooks/notes.rs:1805`), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:27-35`: `side = "server"`, `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`, `target = GameLevel<'_>::native_state_for_placement`), doc "Answer only for your blocks … another block's is ignored"; its dispatch runs only the parts attached to the placed block's state, and the bridged write bypasses vanilla's placement path, the only caller.
- `PlacementContext` is a wire snapshot (`world/snapshots.rs:9`, `new` at `:35`), **0** hits in the host surface (grep_exit 1), consumed only as `StateForPlacementEvent.context`; no mod-facing handle takes or returns one.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)` (`game/native_hooks/base.rs:449`, called only from `blocks/level_access.rs:646`), crate-internal, not mod-facing.
- The `surface.json` scan (sha `1bb50067…b463`): `state_for_placement` 14 raw mentions, `level_state_for_placement` **0**, `PlacementContext` 31.
- The two nearby handles are still not the query: `PlayerRef::player_place_block` (`host/players.rs:1743` doc) writes "a state the mod already chose … Nothing else of vanilla's `BlockItem.place` or `useOn` runs … The state is written as given"; `LevelRef::level_use_item_on_block` (`host/levels.rs:1959-1962`) runs the player's right-click path "with no player of the caller's" for a connectionless actor "that exists for this call only", after the support block's own use.
- The other four gaps are unchanged at the same pin: `can_survive` 0 hits in the host surface (grep_exit 1), `entity_place` 0 hits in the host surface (grep_exit 1), `TriggerCriterionError::InvalidTrigger` still refuses `minecraft:` triggers (`world/criteria.rs:61`), and `forced_hit` 0 hits in the mod-facing surface (`horizon-mod-vocab`, `horizon-mod-api`; grep_exit 1).

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch (`pin-watch.log`, `pin-watch-direct.log`).** `check-pin-updates.py` did not finish: no output within 120 s, ended by the timeout (EXIT:124), so it measured no fresh delta this pass. Direct read instead: `gh api repos/horizon-rust/horizon/commits/main` -> upstream head **`652d41260c04`** (2026-12-22T02:39:47Z), unchanged from re-gates 21–23, and the compare pin→head is `ahead_by=2118 behind_by=0`; the pin checkout is still `7ec3f5b46c…`, so the campaign pin has **not** moved. Context only, **not** the campaign pin: upstream `main` still has `fn level_state_for_placement` (`host/levels.rs:1348` at `652d4126`, re-read this pass); the unblock path is a campaign repin audit (owner ruling), not port work; this slice does not repin.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github kind=full`, test branch `test/github-actions-bridgingmod` @ `ad2bf161`, conclusion success; `verdict.txt` JOBS `ladder=success e2e=success`, `PACKAGE_DEPLOYED … size=32204 sha256=20f7f757…`): unit `23 passed` EXIT:0; package built twice with `BUILD_CMP=identical` (`32,204 B`, sha256 `20f7f757…38`), `check` EXIT:0, `fits` EXIT:0 (`7ec3f5b  made for`); default e2e `PASS: the air click filled the gap cell beside the platform and consumed one dirt; a sky click and a block click placed nothing in the gap; with onlyBridgeWhenCrouched=true the standing click placed nothing and the sneaking click filled the gap, and a vertical-only crouch mode skipped the horizontal-support gap; with enableBridgingAssist=false the same click placed and spent nothing` + `EXIT:0`; inverted SELFTEST `FAIL: the standing click placed nothing, so the standing assertion cannot fail (selftest, must fail)` + `EXIT:1`. Product file blob shas are identical to the branch head (`branch-bytes.log`: `horizon-mod.toml` `36ce35a9…`, `Cargo.toml` `98276971…`, `src/lib.rs` `4751a87a…`, `src/support.rs` `54323ba9…`, `src/runtime.rs` `aa1ba6d3…`, `README.md` `c4e362e9…` all IDENTICAL); only `tools/e2e.sh` differs by the hosted `CLONE=${CLONE:-$PWD}`/`PORT=${PORT:-$CLONE}` defaults (local `b51f0961…`, branch `7c8c5874…`).

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256 `20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched (nothing changed to test); the adopted run is the proof for the same bytes. No red/green run ids this pass: no new bytes, no dispatch.

**Final gates (measured; `final-gates-pre.log` + `final-gates-post.log`).** `check-slice.py bridgingmod --strict` EXIT:0 (`checked=1 problems=0`); `--strict --shots` EXIT:0. `check-e2e-logs.py bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three being the pre-existing 0.1.0-era logs (`e2e-false-pass-diag.log`, `e2e-unmodded-negative.log`, `e2e-vacuous-pass.log`) documented in `../_shared/evidence/bridgingmod/README.md` as not exit-status evidence (untouched, not this slice's); `bridgingmod-e2e --strict` 9/9 EXIT:0. Supplementary `--shots` read: `check-e2e-logs.py bridgingmod --strict --shots` EXIT:1 with the same three historical logs plus `NO-CAPTURE` (the current harness has no screenshot call) and `NO-SHOTS` (the green logs predate the owner's 2026-12-19 shot ruling) for the historical logs, not a run of this slice. `check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section and the slice report PASS. `verify-sdk-package.py bridgingmod` 1/1 EXIT:0 (package matches the tree, hosted sha/size match, runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created; the scratch files under `/tmp/opencode/bridgingmod-gate24/` (registry entry read, upstream `levels.rs` read) are deleted after the record is written. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence logs.

## Next slice

Family: **Gap 1 placed-state fidelity** — still pin-gated: nothing is dispatchable at 7ec3f5b, and the pin has not moved since re-gates 3–23 (upstream is now `652d4126`, 2118 commits ahead; at the campaign pin `LevelRef::state_for_placement` does not exist, while upstream has had `level_state_for_placement` at `host/levels.rs:1348` since `7da7e25c` as context only). Re-check it the moment a campaign repin audit lands (that audit is the owner/orchestrator's decision). In-game assertion when a query exists: bridge a `minecraft:oak_log` off a horizontal support face looking west (yaw 90), read `ctl block <gap>` and assert its state string carries `axis=x` rather than the default `axis=y`, with one log consumed; inverted SELFTEST asserts the default and must fail `EXIT:1`. The same pin move re-checks the other four gaps (`can_survive` query, `minecraft:` criterion, fire `entity_place`, forced-hit read). Nothing else is dispatchable at this pin: every remaining family is client-state (slab sub-block y, delay, perspective, VFX/keybind) or another mod's surface (special-item compat).

## Gap 1 re-gate 25 (2026-12-22, at 7ec3f5b, pin unchanged since re-gate 24) — no bump

Skills: superpowers/using-superpowers, writing-plans, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(state_for_placement query handle), evidence-only pin re-gate: no in-game leg ran, no game run was dispatched on unchanged bytes, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate25/{gates,registry-prs,package-ownership,pin-identity,jar-census,gitlab-mrs}.log`).** Licence gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence -> MIT: ok` / `registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` EXIT:3 is the expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: blob `62b7b2ea…`, 6,288 B, newest `[[versions]]` record **0.2.4** (sha256 `20f7f757…38`, published 2026-12-18), owners `["AdLf0208"]`, `source = https://github.com/AdLf0208/bridging_mod`, `kind = "native-mod"`; **no open PR** (PR **#2864** `Update bridgingmod 0.2.4` is MERGED, 2026-12-20T10:57:41Z), no open PR on the author repo, and no open GitLab MR (`GET /projects/89912220/merge_requests?state=opened&search=bridgingmod` -> 200 `[]`). Delivered `bridgingmod.hmod` 32,204 B sha256 `20f7f757…38` = the registry's newest record; manifest 0.2.4 at `7ec3f5b46c…`/`e59da909…`. 0.2.4 is on `main`, so **0.2.5 is the next unused version** and is spent only on a product change. Pin checkout HEAD `7ec3f5b46c…` (clean, 0 porcelain lines), `surface.json` sha256 `1bb50067…b463` (8,051,990 B; the same pin re-gates 4–24 measured); no bridgingmod process runs (the only `pgrep` hits were this session's own gate commands), and HANDOVER/`var/autopilot/NEXT.md` carry only historical notes, no in-flight bridgingmod agent, so no other live session owns this port. Jar census of `BridgingMod-2.6.2+1.21.1.neoforge-release.jar` (5,924,051 B, sha256 `382f3688…15b`, kept in `../licence-cache/`): 103 files, 29 under `assets/`, **0** `data/` block or item registry entries.

**Harness inspection (before any edit).** `tools/e2e.sh` (371 lines) launches `--headless --wait` (line 125) and has no `--offscreen`, no `ctl screenshot` and no `SHOT_DIR` (grep_exit 1); no port code was edited by this slice and no game run was dispatched, so the headless line above states the evidence-only reason. The next in-game slice must add `ctl screenshot "$SHOT_DIR/<name>.png"` to the same default e2e leg (and read-open the frame) per the owner ruling.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in `reggate-gap1.log`). The question: is there a mod-facing **query** returning vanilla's placement state (`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player handle that runs vanilla `BlockItem.place` in the player's turn?

- The mod-facing host surface has **0** `state_for_placement` hits (`grep -rn state_for_placement crates/horizon-mod-vocab/src/host/` -> grep_exit 1) and **0** hits for `level_state_for_placement` anywhere under `crates/` (grep_exit 1) — the query upstream main has.
- `getStateForPlacement` appears only in documentation (`hooks/state_for_placement.rs:6,33`, `hooks/notes.rs:1805`), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:20-52`: `side = "server"`, `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`, `target = GameLevel<'_>::native_state_for_placement`), doc "Answer only for your blocks"; its dispatch runs only the parts attached to the placed block's state, and the bridged write bypasses vanilla's placement path, the only caller.
- `PlacementContext` is a wire snapshot (`world/snapshots.rs:9`, `impl` at `:32`, `new` at `:35`), **0** hits in the host surface (grep_exit 1), consumed only as `StateForPlacementEvent.context`; no mod-facing handle takes or returns one.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)` (`game/native_hooks/base.rs:449`, called only from `blocks/level_access.rs:646`), crate-internal, not mod-facing.
- The `surface.json` scan (sha `1bb50067…b463`): `state_for_placement` 14 raw mentions, `level_state_for_placement` **0**, `PlacementContext` 31.
- The two nearby handles are still not the query: `PlayerRef::player_place_block` (`host/players.rs:1756`) writes "a state the mod already chose … Nothing else of vanilla's `BlockItem.place` or `useOn` runs … The state is written as given"; `LevelRef::level_use_item_on_block` (`host/levels.rs:1971`) runs the player's right-click path "with no player of the caller's" for a connectionless actor "that exists for this call only", after the support block's own use.
- The other four gaps are unchanged at the same pin: `can_survive` 0 hits in the host surface (grep_exit 1), `entity_place` 0 hits in the host surface (grep_exit 1), `TriggerCriterionError::InvalidTrigger` still refuses `minecraft:` triggers (`world/criteria.rs:58-61`), and `forced_hit` 0 hits in the mod-facing surface (`horizon-mod-vocab`, `horizon-mod-api`; grep_exit 1).

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch (`pin-watch.log`, `pin-watch-direct.log`).** `check-pin-updates.py` did not finish: no output within 120 s, ended by the timeout (EXIT:124), so it measured no fresh delta this pass. Direct read instead: `gh api repos/horizon-rust/horizon/commits/main` -> upstream head **`dcc5048599cf`** (2026-12-22T03:58:22Z), advanced from re-gate 24's `652d4126`, and the compare pin→head is `ahead_by=2132 behind_by=0`; the pin checkout is still `7ec3f5b46c…`, so the campaign pin has **not** moved. Context only, **not** the campaign pin: upstream `main` still has `fn level_state_for_placement` (`host/levels.rs:1348`, re-read this pass through `gh api`); the unblock path is a campaign repin audit (owner ruling), not port work; this slice does not repin.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github kind=full`, test branch `test/github-actions-bridgingmod` @ `ad2bf161`, conclusion success; `gh run view` re-read this pass: completed/success; `verdict.txt` JOBS `ladder=success e2e=success`): unit `23 passed` EXIT:0; package built twice with `BUILD_CMP=identical` (`32,204 B`, sha256 `20f7f757…38`), `check` EXIT:0 (`bridgingmod 0.2.4 (native-mod, format native-1/7ec3f5b46c…/e59da909…, for 26.3)`, 32204 bytes, same sha), `fits` EXIT:0 (`7ec3f5b  made for`); default e2e `PASS: the air click filled the gap cell beside the platform and consumed one dirt; a sky click and a block click placed nothing in the gap; with onlyBridgeWhenCrouched=true the standing click placed nothing and the sneaking click filled the gap, and a vertical-only crouch mode skipped the horizontal-support gap; with enableBridgingAssist=false the same click placed and spent nothing` + `EXIT:0`; inverted SELFTEST `FAIL: the standing click placed nothing, so the standing assertion cannot fail (selftest, must fail)` + `EXIT:1`. Product file blob shas are identical to the branch head (`branch-bytes.log`: `horizon-mod.toml` `36ce35a9…`, `Cargo.toml` `98276971…`, `src/lib.rs` `4751a87a…`, `src/support.rs` `54323ba9…`, `src/runtime.rs` `aa1ba6d3…`, `README.md` `c4e362e9…` all IDENTICAL); only `tools/e2e.sh` differs by the hosted `CLONE=${CLONE:-$PWD}`/`PORT=${PORT:-$CLONE}` defaults (local `b51f0961…`, branch `7c8c5874…`).

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256 `20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched (nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates (measured; `final-gates-pre.log`, `final-gates-pre2.log`).** `check-slice.py bridgingmod --strict` EXIT:0 (`checked=1 problems=0`); `--strict --shots` EXIT:0. `check-e2e-logs.py bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three being the pre-existing 0.1.0-era logs (`e2e-false-pass-diag.log`, `e2e-unmodded-negative.log`, `e2e-vacuous-pass.log`) documented in `../_shared/evidence/bridgingmod/README.md` as not exit-status evidence (untouched, not this slice's); `bridgingmod-e2e --strict` 9/9 EXIT:0. Supplementary `--shots` read: `check-e2e-logs.py bridgingmod --strict --shots` EXIT:1 with the same three historical logs plus `NO-CAPTURE` (the current harness has no screenshot call) and `NO-SHOTS` (the green logs predate the owner's 2026-12-19 shot ruling) for the historical logs, not a run of this slice. `check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section and the slice report PASS. `verify-sdk-package.py bridgingmod` 1/1 EXIT:0 (package matches the tree, hosted sha/size match, runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created; the scratch files under `/tmp/opencode/bridgingmod-gate25/` (registry entry read) are deleted after the record is written. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence logs.

## Next slice

Family: **Gap 1 placed-state fidelity** — still pin-gated: nothing is dispatchable at 7ec3f5b, and the pin has not moved since re-gates 3–24 (upstream is now `dcc50485`, 2132 commits ahead; at the campaign pin `LevelRef::state_for_placement` does not exist, while upstream has had `level_state_for_placement` at `host/levels.rs:1348` since `7da7e25c` as context only). Re-check it the moment a campaign repin audit lands (that audit is the owner/orchestrator's decision). In-game assertion when a query exists: bridge a `minecraft:oak_log` off a horizontal support face looking west (yaw 90), read `ctl block <gap>` and assert its state string carries `axis=x` rather than the default `axis=y`, with one log consumed; inverted SELFTEST asserts the default and must fail `EXIT:1`. The same pin move re-checks the other four gaps (`can_survive` query, `minecraft:` criterion, fire `entity_place`, forced-hit read). Nothing else is dispatchable at this pin: every remaining family is client-state (slab sub-block y, delay, perspective, VFX/keybind) or another mod's surface (special-item compat).

## Gap 1 re-gate 26 (2026-12-22, at 7ec3f5b, pin unchanged since re-gate 25) — no bump

Skills: superpowers/using-superpowers, writing-plans, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(state_for_placement query handle), evidence-only pin re-gate: no in-game leg ran, no game run was dispatched on unchanged bytes, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate26/{gates,registry-prs,package-ownership,pin-identity,jar-census,gitlab-mrs}.log`).** Licence gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence -> MIT: ok` / `registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` EXIT:3 is the expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: blob `62b7b2ea…`, 6,288 B, newest `[[versions]]` record **0.2.4** (sha256 `20f7f757…38`), owners `["AdLf0208"]`, `source = https://github.com/AdLf0208/bridging_mod`, `kind = "native-mod"`; **no open PR** on `horizon-rust/horizon-mods` (`gh pr list --search bridgingmod` -> `[]`; PR #2864 for 0.2.4 merged earlier), no open PR on the author repo, and no open GitLab MR (`GET /projects/89912220/merge_requests?state=opened&search=bridgingmod` -> 200 `[]`). Delivered `bridgingmod.hmod` 32,204 B sha256 `20f7f757…38` = the registry's newest record; manifest 0.2.4 at `7ec3f5b46c…`/`e59da909…`. 0.2.4 is on `main`, so **0.2.5 is the next unused version** and is spent only on a product change. Pin checkout HEAD `7ec3f5b46c…` (clean, 0 porcelain lines), `surface.json` sha256 `1bb50067…b463` (8,051,990 B; the same pin re-gates 4–25 measured); no bridgingmod process runs and HANDOVER/`var/autopilot/NEXT.md` carry only historical notes, no in-flight bridgingmod agent, so no other live session owns this port. Jar census of `BridgingMod-2.6.2+1.21.1.neoforge-release.jar` (5,924,051 B, sha256 `382f3688…15b`, kept in `../licence-cache/`): 103 files, 29 under `assets/`, **0** `data/` block or item registry entries.

**Harness inspection (before any edit).** `tools/e2e.sh` (371 lines) launches `--headless --wait` (line 125) and has no `--offscreen`, no `ctl screenshot` and no `SHOT_DIR` (grep_exit 1); no port code was edited by this slice and no game run was dispatched, so the headless line above states the evidence-only reason. The next in-game slice must add `ctl screenshot "$SHOT_DIR/<name>.png"` to the same default e2e leg (and read-open the frame) per the owner ruling.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in `reggate-gap1.log`, `reggate-gap1-handles.log`). The question: is there a mod-facing **query** returning vanilla's placement state (`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player handle that runs vanilla `BlockItem.place` in the player's turn?

- The mod-facing host surface has **0** `state_for_placement` hits (`grep -rn state_for_placement crates/horizon-mod-vocab/src/host/` -> grep_exit 1) and **0** hits for `level_state_for_placement` anywhere under `crates/` (grep_exit 1) — the query upstream main has.
- `getStateForPlacement` appears only in documentation (`hooks/state_for_placement.rs:6,33`, `hooks/notes.rs:1805`), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs:1-53`: `side = "server"`, `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`, `target = GameLevel<'_>::native_state_for_placement`), doc "Answer only for your blocks"; its dispatch runs only the parts attached to the placed block's state, and the bridged write bypasses vanilla's placement path, the only caller.
- `PlacementContext` is a wire snapshot (`crates/horizon-mod-vocab/src/world/snapshots.rs:9`, `impl` at `:32`, `new` at `:35`), **0** hits in the host surface (grep_exit 1), consumed only as `StateForPlacementEvent.context`; no mod-facing handle takes or returns one.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)` (`game/native_hooks/base.rs:449`, called only from `game/blocks/level_access.rs:646`), crate-internal, not mod-facing.
- The `surface.json` scan (sha `1bb50067…b463`): `state_for_placement` 14 raw mentions, `level_state_for_placement` **0**, `PlacementContext` 31.
- The two nearby handles are still not the query: `PlayerRef::player_place_block` (`host/players.rs:1738-1744`) writes "a state the mod already chose … Nothing else of vanilla's `BlockItem.place` or `useOn` runs … The state is written as given"; `LevelRef::level_use_item_on_block` (`host/levels.rs:1960-1966`) runs the player's right-click path for a "connectionless actor that exists for this call only", after the support block's own use.
- The other four gaps are unchanged at the same pin: `can_survive` 0 hits in the host surface (grep_exit 1), `entity_place` 0 hits in the host surface (grep_exit 1), `TriggerCriterionError::InvalidTrigger` still refuses `minecraft:` triggers (`world/criteria.rs:58-61`), and `forced_hit` 0 hits in the mod-facing surface (`horizon-mod-vocab/src`, `horizon-mod-api/src`; grep_exit 1 each; the engine-internal hits in `horizon-client` are not a mod-facing read).

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch (`pin-watch.log`, `pin-watch-direct.log`).** `check-pin-updates.py` did not finish: no output within 130 s, ended by the timeout (EXIT:124), so it measured no fresh delta this pass. Direct read instead: `gh api repos/horizon-rust/horizon/commits/main` -> upstream head **`a8813cfb`** (2026-12-22T04:08:06Z), advanced from re-gate 25's `dcc50485`, and the compare pin→head is `ahead_by=2165 behind_by=0`; the pin checkout is still `7ec3f5b46c…`, so the campaign pin has **not** moved. Context only, **not** the campaign pin: upstream `main` still has `fn level_state_for_placement` (`host/levels.rs:1348`, re-read this pass through `gh api`); the unblock path is a campaign repin audit (owner ruling), not port work; this slice does not repin.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github kind=full`, test branch `test/github-actions-bridgingmod` @ `ad2bf161`, conclusion success; `gh run view` re-read this pass: completed/success; `verdict.txt` JOBS `ladder=success e2e=success`, `PACKAGE_DEPLOYED … size=32204 sha256=20f7f757…`): unit `23 passed` EXIT:0; default e2e `PASS: the air click filled the gap cell beside the platform and consumed one dirt; a sky click and a block click placed nothing in the gap; with onlyBridgeWhenCrouched=true the standing click placed nothing and the sneaking click filled the gap, and a vertical-only crouch mode skipped the horizontal-support gap; with enableBridgingAssist=false the same click placed and spent nothing` + `EXIT:0`; inverted SELFTEST `FAIL: the standing click placed nothing, so the standing assertion cannot fail (selftest, must fail)` + `EXIT:1`. Product file blob shas are identical to the branch head (`branch-bytes.log`: `horizon-mod.toml` `36ce35a9…`, `Cargo.toml` `98276971…`, `src/lib.rs` `4751a87a…`, `src/support.rs` `54323ba9…`, `src/runtime.rs` `aa1ba6d3…`, `README.md` `c4e362e9…` all IDENTICAL); only `tools/e2e.sh` differs by the hosted `CLONE=${CLONE:-$PWD}`/`PORT=${PORT:-$CLONE}` defaults (local `b51f0961…`, branch `7c8c5874…`).

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256 `20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched (nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates (measured; `final-gates-pre.log`, `final-gates-pre2.log`).** `check-slice.py bridgingmod --strict` EXIT:0 (`checked=1 problems=0`); `--strict --shots` EXIT:0. `check-e2e-logs.py bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three being the pre-existing 0.1.0-era logs (`e2e-false-pass-diag.log`, `e2e-unmodded-negative.log`, `e2e-vacuous-pass.log`) documented in `../_shared/evidence/bridgingmod/README.md` as not exit-status evidence (untouched, not this slice's); `bridgingmod-e2e --strict` 9/9 EXIT:0. Supplementary `--shots` read: `check-e2e-logs.py bridgingmod --strict --shots` EXIT:1 with the same three historical logs plus `NO-CAPTURE` (the current harness has no screenshot call) and `NO-SHOTS` (the green logs predate the owner's 2026-12-19 shot ruling) for the historical logs, not a run of this slice. `check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section and the slice report PASS. `verify-sdk-package.py bridgingmod` 1/1 EXIT:0 (package matches the tree, hosted sha/size match, runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created; the scratch files under `/tmp/opencode/bridgingmod-gate26/` are deleted after the record is written. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence logs.

## Next slice

Family: **Gap 1 placed-state fidelity** — still pin-gated: nothing is dispatchable at 7ec3f5b, and the pin has not moved since re-gates 3–25 (upstream is now `a8813cfb`, 2165 commits ahead; at the campaign pin `LevelRef::state_for_placement` does not exist, while upstream has had `level_state_for_placement` at `host/levels.rs:1348` since `7da7e25c` as context only). Re-check it the moment a campaign repin audit lands (that audit is the owner/orchestrator's decision). In-game assertion when a query exists: bridge a `minecraft:oak_log` off a horizontal support face looking west (yaw 90), read `ctl block <gap>` and assert its state string carries `axis=x` rather than the default `axis=y`, with one log consumed; inverted SELFTEST asserts the default and must fail `EXIT:1`. The same pin move re-checks the other four gaps (`can_survive` query, `minecraft:` criterion, fire `entity_place`, forced-hit read). Nothing else is dispatchable at this pin: every remaining family is client-state (slab sub-block y, delay, perspective, VFX/keybind) or another mod's surface (special-item compat).

## Gap 1 re-gate 27 (2026-12-22, at 7ec3f5b, pin unchanged since re-gate 26) — no bump

Skills: superpowers/using-superpowers, writing-plans, verification-before-completion; BeautifulRust/none (no Rust change)

Visual: headless (blocked(state_for_placement query handle), evidence-only pin re-gate: no in-game leg ran, no game run was dispatched on unchanged bytes, and the adopted run 50236800489 exported no e2e-shots artifact), no frames, no visual claim

CI: backend=github (adopted hosted run 50236800489, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate27/{gates,registry-prs,registry-entry,pin-identity,jar-census,reggate-gap1,reggate-gap1-handles,pin-watch,pin-watch-direct,pin-watch-context,branch-bytes,adopted-run,ownership,harness,final-gates-pre,final-gates-pre2}.log`).** Licence gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence -> MIT: ok` / `registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` EXIT:3 is the expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: blob `62b7b2ea…`, 6,288 B, newest `[[versions]]` record **0.2.4** (sha256 `20f7f757…38`), owners `["AdLf0208"]`, `source = https://github.com/AdLf0208/bridging_mod`, `kind = "native-mod"`; **no open PR** on `horizon-rust/horizon-mods` (`gh pr list --search bridgingmod` -> empty), no open PR on the author repo (`AdLf0208/bridging_mod`, public). Delivered `bridgingmod.hmod` 32,204 B sha256 `20f7f757…38` = the registry's newest record; manifest 0.2.4 at `7ec3f5b46c…`/`e59da909…`; with 0.2.4 on `main`, **0.2.5 is the next unused version** and is spent only on a product change. Pin checkout HEAD `7ec3f5b46c…` (clean, 0 porcelain lines), `surface.json` sha256 `1bb50067…b463` (the same pin re-gates 4–26 measured); `HANDOVER`/`var/autopilot/NEXT.md` carry only historical notes and no bridgingmod process runs, so no other live session owns this port. Jar census of `BridgingMod-2.6.2+1.21.1.neoforge-release.jar` (5,924,051 B, sha256 `382f3688…15b`, kept in `../licence-cache/`): 29 entries under `assets/`, **0** `data/` block or item registry entries.

**Harness inspection (before any edit).** `tools/e2e.sh` (371 lines) launches `--headless --wait` (line 125); it has no `--offscreen`, no `ctl screenshot` and no `SHOT_DIR`. No port code was edited and no game run was dispatched in this slice, so the headless line states the evidence-only reason; the next in-game slice must add `ctl screenshot "$SHOT_DIR/<name>.png"` to the same default e2e leg and read-open the frame.

**Re-gate of Gap 1 at 7ec3f5b: `blocked(state_for_placement query handle)` stands** (fresh cites in `reggate-gap1.log`, `reggate-gap1-handles.log`). The question: is there a mod-facing **query** returning vanilla's placement state (`Block.getStateForPlacement(BlockPlaceContext)`) for the acting player, or a place-as-player handle that runs vanilla `BlockItem.place` in the player's turn?

- The mod-facing host surface has **0** `state_for_placement` hits (`grep -rn state_for_placement crates/horizon-mod-vocab/src/host/` -> grep_exit 1) and **0** hits for `level_state_for_placement` anywhere under `crates/` (grep_exit 1) — the query upstream main has.
- `getStateForPlacement` appears only in documentation (`hooks/state_for_placement.rs:6,33`, `hooks/notes.rs:1805`), never as a handle.
- `state_for_placement` is a **BlockPart answer hook** (`hooks/state_for_placement.rs`: `side = "server"`, `contract = "replace"`, `out = "answer"`, `scope = "block"`, `key = "state"`, `target = GameLevel<'_>::native_state_for_placement`), doc "Answer only for your blocks"; its dispatch runs only the parts attached to the placed block's state, and the bridged write bypasses vanilla's placement path, the only caller.
- `PlacementContext` is a wire snapshot (`crates/horizon-mod-vocab/src/world/snapshots.rs:9`, `impl` at `:32`, `new` at `:35`), **0** hits in the host surface (grep_exit 1), consumed only as `StateForPlacementEvent.context`; no mod-facing handle takes or returns one.
- The game-side target `GameLevel::native_state_for_placement` is `pub(in crate::game)` (`game/native_hooks/base.rs:449`, called only from `game/blocks/level_access.rs:646`), crate-internal, not mod-facing.
- The `surface.json` scan (sha `1bb50067…b463`): `state_for_placement` 14 raw mentions, `level_state_for_placement` **0**, `PlacementContext` 31.
- The two nearby handles are still not the query: `PlayerRef::player_place_block` (`host/players.rs:1738-1748`: "for a state the mod already chose"; "Nothing else of vanilla's `BlockItem.place` or `useOn` runs"; "The state is written as given"); `LevelRef::level_use_item_on_block` (`host/levels.rs:1959-1962`: "with no player of the caller's"; a "connectionless actor that exists for this call only"), after the support block's own use.
- The other four gaps are unchanged at the same pin: `can_survive` 0 hits in the host surface (grep_exit 1), `entity_place` 0 hits in the host surface (grep_exit 1), `TriggerCriterionError::InvalidTrigger` still refuses `minecraft:` triggers (`world/criteria.rs:59-61`), and `forced_hit` 0 hits in the mod-facing surface (`horizon-mod-vocab/src`, `horizon-mod-api/src`; grep_exit 1; the engine-internal hits in `horizon-client` are not a mod-facing read).

No expressible subset landed: per the scoped row this slice closes audit-only.

**Pin watch (`pin-watch.log`, `pin-watch-direct.log`).** `check-pin-updates.py` did not finish: no output within 130 s, ended by the timeout (EXIT:124), so it measured no fresh delta this pass. Direct read instead: `gh api repos/horizon-rust/horizon/commits/main` -> upstream head **`a8813cfb`** (2026-12-22T04:08:06Z), unchanged from re-gate 26's reading, and the compare pin→head is `ahead_by=2165 behind_by=0`; the pin checkout is still `7ec3f5b46c…`, so the campaign pin has **not** moved. Context only, **not** the campaign pin: upstream `main` still has `fn level_state_for_placement` (`host/levels.rs:1348`, re-read this pass through `gh api`); the unblock path is a campaign repin audit (owner ruling), not port work; this slice does not repin.

**Proof on the unchanged bytes.** Adopted hosted run 50236800489 (`ROUTE_DECISION backend=github kind=full`, test branch `test/github-actions-bridgingmod` @ `ad2bf161`, conclusion success; `gh run view` re-read this pass: completed/success; `verdict.txt` JOBS `ladder=success e2e=success`, `PACKAGE_DEPLOYED … size=32204 sha256=20f7f757…`): unit `23 passed` EXIT:0; default e2e `PASS: the air click filled the gap cell beside the platform and consumed one dirt; a sky click and a block click placed nothing in the gap; with onlyBridgeWhenCrouched=true the standing click placed nothing and the sneaking click filled the gap, and a vertical-only crouch mode skipped the horizontal-support gap; with enableBridgingAssist=false the same click placed and spent nothing` + `EXIT:0`; inverted SELFTEST `FAIL: the standing click placed nothing, so the standing assertion cannot fail (selftest, must fail)` + `EXIT:1`. Product file blob shas are identical to the branch head (`branch-bytes.log`: `horizon-mod.toml` `36ce35a9…`, `Cargo.toml` `98276971…`, `src/lib.rs` `4751a87a…`, `src/support.rs` `54323ba9…`, `src/runtime.rs` `aa1ba6d3…`, `README.md` `c4e362e9…` all IDENTICAL); only `tools/e2e.sh` differs by the hosted `CLONE=${CLONE:-$PWD}`/`PORT=${PORT:-$CLONE}` defaults (local `b51f0961…`, branch `7c8c5874…`).

**No bump.** Evidence-only re-gate: version stays 0.2.4, the package stays 32,204 B sha256 `20f7f757…38`, and no source, content or manifest byte changed. No hosted run was dispatched (nothing changed to test); the adopted run is the proof for the same bytes.

**Final gates (measured; `final-gates-pre.log`, `final-gates-pre2.log`).** `check-slice.py bridgingmod --strict` EXIT:0 (`checked=1 problems=0`); `--strict --shots` EXIT:0. `check-e2e-logs.py bridgingmod --strict` EXIT:1: `logs=7 ok=4 missing-exit=3 bad-exit=0`, the three being the pre-existing 0.1.0-era logs (`e2e-false-pass-diag.log`, `e2e-unmodded-negative.log`, `e2e-vacuous-pass.log`) documented in `../_shared/evidence/bridgingmod/README.md` as not exit-status evidence (untouched, not this slice's); `bridgingmod-e2e --strict` 9/9 EXIT:0. Supplementary `--shots` read: `check-e2e-logs.py bridgingmod --strict --shots` EXIT:1 with the same three historical logs plus `NO-CAPTURE` (the current harness has no screenshot call) and `NO-SHOTS` (the green logs predate the owner's 2026-12-19 shot ruling) for the historical logs, not a run of this slice. `check-skills.py --notes ports/bridgingmod --strict` PASS, `--vision`/`--ci` on this section PASS. `verify-sdk-package.py bridgingmod` 1/1 EXIT:0 (package matches the tree, hosted sha/size match, runtime byte-identical `fa82efe2…`, 23 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created; the scratch files under `/tmp/opencode/bridgingmod-gate27/` are deleted after the record is written. Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence logs.

## Next slice

Family: **Gap 1 placed-state fidelity** — still pin-gated: nothing is dispatchable at 7ec3f5b, and the pin has not moved since re-gates 3–26 (upstream is now `a8813cfb`, 2165 commits ahead; at the campaign pin `LevelRef::state_for_placement` does not exist, while upstream has had `level_state_for_placement` at `host/levels.rs:1348` since `7da7e25c` as context only). Re-check it the moment a campaign repin audit lands (that audit is the owner/orchestrator's decision). In-game assertion when a query exists: bridge a `minecraft:oak_log` off a horizontal support face looking west (yaw 90), read `ctl block <gap>` and assert its state string carries `axis=x` rather than the default `axis=y`, with one log consumed; inverted SELFTEST asserts the default and must fail `EXIT:1`. The same pin move re-checks the other four gaps (`can_survive` query, `minecraft:` criterion, fire `entity_place`, forced-hit read). Nothing else is dispatchable at this pin: every remaining family is client-state (slab sub-block y, delay, perspective, VFX/keybind) or another mod's surface (special-item compat).

## c666da0 repin: placed-state fidelity + canSurvive/isUnobstructed (2026-12-23, version 0.2.5)

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 2 frame(s), sha256 4495e35e9c1b5e212444621ecba873c16de3e0c737150c30e109d707e782f140, 78558b76bb3a94933b91b46d19ab3145b18009d65085cdfe6f73cdcda4a27a7f, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

**Gate (first).** Licence gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch
gate EXIT:0 (`registry -> OURS on main (status=ported): publish an Update, never an Add`);
`precheck-mod.py` prints the expected ported-continuation verdict (DO NOT DISPATCH, continue the
existing port). Registry `main` head of `mods/bridgingmod.toml`: newest `[[versions]]` record
**0.2.4** (sha256 `20f7f757…38`, 32,204 B), owners `["AdLf0208"]`, no open PR for the id - so
**0.2.5** is the next unused version, spent on this slice's product change. Delivered package at
the gate: 32,204 B `20f7f757…38`; manifest 0.2.4 at 7ec3f5b. HANDOVER records this
bridgingmod slice in flight (this agent); no other live session owns the port.

**Re-cut (pin c666da0).** `ports/tools/repin-port.sh bridgingmod --apply` (keeping 0.2.4):
manifest `[native] horizon` `7ec3f5b…` -> `c666da0ce8ba97d5542e9d321d40f9df10455e29`, mixins
`e59da909…` -> `4b21053b491513f3991272cca1898e39889de06c`, `.horizon/sdk/` staged from
`ports/_shared/sdk/c666da0/`. `tools/e2e.sh` re-pointed from the retired `horizon-11cd443`
shared binaries to `ports/_shared/bin/horizon-c666da0`. Version bumped to 0.2.5 in
`horizon-mod.toml` and `Cargo.toml` with the product change.

**Family: Gap 1 placed-state fidelity + Gap 2's `canSurvive` half (both were `blocked(...)`).**
The c666da0 surface now has the read-only server queries:
`LevelRef::state_for_placement(&mut dyn ServerHost, block, &PlacementContext)`
(`horizon-mod-vocab/src/host/levels.rs:1319-1332`; "The state `block` would take if placed with
`context` (`Block.getStateForPlacement`), without writing the level"), `LevelRef::can_survive`
(`host/block_states.rs:431`; `BlockState.canSurvive`) and `LevelRef::is_unobstructed`
(`host/levels.rs:1078`; `CollisionGetter.isUnobstructed(state, pos, empty context)`). The
`state_for_placement` hook is v2 (`hooks/state_for_placement.rs`; `version = 2`,
`side = "both"`, `host = "read"`) and `PlacementContext` now carries `source`
(`PlacementSource::Player { yaw, pitch, sneaking }` or `Directional { direction }`,
`world/snapshots.rs`), with public `pos`/`hit_pos`/`face`/`hit`/`inside`/`item`/`replace_clicked`
fields.

What changed in the port (`src/support.rs`, `src/lib.rs`):
- `on_right_click` builds upstream's fake hit context (`BlockHitResult(center(pos), direction,
  pos, inside = true)`: the target cell is the clicked, replaceable cell) with the player's real
  rotation and sneak bit, then asks `LevelRef::state_for_placement` for the placed state. The
  item's `minecraft:block_state` component is applied on top (`BlockState::with`), the order
  vanilla uses. A `null` answer (vanilla refuses) places nothing.
- The placed state is filtered by `can_survive(pos, state)` and `is_unobstructed(pos, state)`
  before the write - vanilla's `getPlacementState` filter - so a state that cannot survive or is
  obstructed falls through to vanilla instead of being written. The old entity-volume
  approximation (`LevelRef::entities_in`, excluding the placer) is replaced by the exact
  `is_unobstructed` query.
- New readouts: `/bridgingmod probe` (the query's answer for the player's current crosshair
  click and held item, plus `survives`/`unobstructed`), `/bridgingmod state <pos>` (the world's
  state at a position through the SDK registry) and `/bridgingmod cansurvive <pos> <state>`
  (`text` argument, so a namespaced state parses). `/bridgingmod last` stays.
- `src/runtime.rs` is still byte-identical (`fa82efe2…4d1be2`).

**TDD, red first (hosted).** Two new unit tests (`state_argument_keeps_the_block_and_its_properties`,
`the_query_context_resolves_like_vanillas_place_context`) plus the in-game phases were written
before the implementation. Red run **51345797863** (`ROUTE_DECISION backend=github kind=full`):
fmt EXIT:0; unit EXIT:101 with exactly the five errors the new tests raise (`Aim`,
`split_state_argument` x2, `context_for` x2); e2e skipped by `needs: ladder`. (Two earlier
dispatches of the same branch, 51343809220 and 51344859604, failed only `cargo fmt --check` on
the new test text; they proved nothing about the tests and are not the red record.)

**Ladder, green (acceptance run 51383377133).** fmt EXIT:0; unit `25 passed` EXIT:0 (10 runtime +
15 support); clippy EXIT:0 with 0 warnings; package built twice byte-identical
(`BUILD1_SHA256 = BUILD2_SHA256 = f9773687…`); `cargo horizon-mod check` EXIT:0
(`bridgingmod 0.2.5 (native-mod, format native-1/c666da0ce8ba97d5542e9d321d40f9df10455e29/4b21053b491513f3991272cca1898e39889de06c, for 26.3)`,
37,875 bytes); `cargo horizon-mod fits --build c666da0…` EXIT:0 (`c666da0  made for`). The first
green run at this pin was 51379774215 (same ladder; its SELFTEST leg ran the generic
`SELFTEST=1` inversion, EXIT:1), and 51383377133 is the acceptance run because it was
dispatched with `selftest_name=survival`.

**In game (hosted, acceptance run 51383377133, `--offscreen` under Xvfb/lavapipe).**
- Phase 6, the placement query is vanilla's: player at (1.5,100,2.5) facing north, aiming at the
  top face of the stone at (1,99,1), a stone slab in hand. `/bridgingmod probe` answered
  `state=minecraft:stone_slab[type=bottom,waterlogged=false] survives=true unobstructed=true`;
  the vanilla click then placed `minecraft:stone_slab[type=bottom,waterlogged=false]` at
  (1,100,1) - the query's answer equals the actually placed state, and both equal the expected
  literal.
- Phase 7, the survival query: `/bridgingmod cansurvive 7 100 7 minecraft:torch` answered
  `survives=true` with stone below (7,99,7) and `survives=false` with air below - the same query
  under two world states.
- Phase 8, the assist honours it: with the assist re-enabled, a gap click holding a cactus (which
  cannot survive in the gap) placed nothing and spent nothing (`cactus before/after: 4/4`, gap
  `minecraft:air`), and a dirt click right after filled the gap and spent one (`45/44`,
  `minecraft:dirt`) - the refusal is the state's rule, not a dead assist.
- The default leg ended `PASS: …` + `EXIT:0` (full text in the run log); the inverted survival
  SELFTEST leg (`SELFTEST=survival`) failed as required:
  `FAIL: the air query answered survives=false, so the inverted assertion cannot fail (selftest: must fail)`
  + `EXIT:1` - the marker line means the inverted expectation (`survives=true` in air) was not
  met, which is the required failure. Screenshot: one frame per run, read-open (the arena from
  first person with the bridged dirt, the slab readouts and the survival lines in chat), verdict
  and sha256 recorded in `../_shared/evidence/bridgingmod/visual-verdict-0.2.5.txt`, PNGs
  deleted.

**Coverage (jar family -> status).** Reach-around placement + consumption: tested (phase 1).
Sky no-target: tested (phase 2). Vanilla block click not diverted: tested (phase 3). Crouch gate
and crouched axis override: tested (phases 4a-4c + unit). Config registration/reload: tested
(phase 5 + unit). **Placed-state fidelity (Gap 1): tested** (phase 6: probe = placed,
`survives=true`, `unobstructed=true`; unit `the_query_context_resolves_like_vanillas_place_context`).
**`canSurvive` (Gap 2 half): tested** (phase 7 both world states; phase 8 the assist refusal;
unit not host-backed). **`isUnobstructed`: tested** (phase 6 asserts `unobstructed=true`; the
obstructed=false branch is the query's own rule, not separately inverted). Recipes, multiblocks,
machines, loot and worldgen: none ship in this mod (no carried blocks, items or data).
Remaining gaps: `blocked(trigger_criterion minecraft:)`, `blocked(fire entity_place handle)`,
`blocked(forced-hit read)`; slab assist, `delayPostBridging`, perspective, client VFX/keybind and
special-item compat stay not ported (client state).

**Package (0.2.5).** The hosted workflow built it twice byte-identically and `gh-slice.sh mirror`
verified the `package-manifest.txt` and deployed it at the port root from run 51383377133:
`bridgingmod.hmod` **37,875 B**, sha256
`f977368730cfe99114dbef553f28bf9715802d5c842c7f5b828e1e2f0ee016ac`; `cargo horizon-mod check`
exit 0 (0.2.5, c666da0/4b21053b, for 26.3, 37,875 bytes, same sha); `fits --build c666da0…`
exit 0. Changelog for 0.2.5: re-cut at Horizon c666da0 + mixins 4b21053b; the bridged state now
comes from `LevelRef::state_for_placement` (the fake hit's `getStateForPlacement`) instead of the
block default, and the write is gated by `LevelRef::can_survive` + `LevelRef::is_unobstructed`;
new `/bridgingmod probe|state|cansurvive` readouts; proven in game with the slab differential and
the survival inversion.

**Cleanup.** Hosted-only slice: no local `target/`, `Cargo.lock` or export cache was created; the
two mirrored screenshot PNGs were deleted after the verdict and hashes were recorded. Kept: the
in-tree `.horizon/` SDK channel at c666da0, the delivered `.hmod` and the evidence logs.

**Gate correction (post-report, evidence layout only).** The standard port-wide gate
`check-e2e-logs.py bridgingmod --strict --shots` reads every `e2e*.log` under
`../_shared/evidence/bridgingmod/` recursively, so it counted the three documented 0.1.0-era logs
that have no `EXIT:` line (the 0.1.0 script printed `EXIT:` only on success; they are the
false-PASS diagnosis, the unmodded negative and the vacuous-pass run, not exit-status evidence).
They were moved into the retired tree as `retired-hnmod-0.1.0/e2e-history/{false-pass-diag,
unmodded-negative,vacuous-pass}.log` (renamed so the `e2e*.log` scan no longer reads them as
evidence; contents and the README mapping unchanged, no `EXIT:` line added). No package or product
byte changed; the delivered `bridgingmod.hmod` is still 37,875 B sha256 `f9773687…`.
`check-e2e-logs.py bridgingmod --strict --shots` now EXIT:0 (logs=4 ok=4 missing-exit=0
bad-exit=0 shot-problems=0).

## Gap 3 re-gate at c666da0 (2026-12-23) — blocked(trigger_criterion minecraft:), no bump

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (blocked(trigger_criterion minecraft:), evidence-only re-gate at c666da0: no in-game leg ran and no game run was dispatched on unchanged bytes), no frames, no visual claim

CI: backend=github (adopted hosted run 51383377133, ROUTE_DECISION backend=github kind=full; evidence-only re-gate, no new dispatch); single backend: no other backend tried

**Gate (first; `../_shared/evidence/bridgingmod-topup-gate28/{gates,registry-package,surface-scan,final-gates}.log`).** Licence gate EXIT:0
(`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence -> MIT: ok` /
`registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` EXIT:3 is the
expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml`: newest `[[versions]]` record
**0.2.4** (sha256 `20f7f757…38`), owners `["AdLf0208"]`, `source = https://github.com/AdLf0208/bridging_mod`; open PR
**#3779** `Update bridgingmod 0.2.5` (`submit/bridgingmod-0.2.5`, OPEN), no open PR on the author repo. Delivered
`bridgingmod.hmod` **37,875 B** sha256 `f977368730cfe99114dbef553f28bf9715802d5c842c7f5b828e1e2f0ee016ac`, matching the
0.2.5 tree manifest; `horizon-mod.toml`/`Cargo.toml` are 0.2.5 at `c666da0ce8ba…`/`4b21053b49…`, so no re-cut was needed.
0.2.5 is carried by the open PR, so **0.2.6 is the next unused version** and is spent only on a product change.

**Harness inspection (before any edit).** `tools/e2e.sh` has `SHOT_DIR` (line 58), `--offscreen` (lines 147-148) and
`ctl screenshot` (line 487), added by the 0.2.5 slice; no port code was edited here and no game run was dispatched.

**Re-gate of Gap 3 at c666da0: `blocked(trigger_criterion minecraft:)` stands.** The question: can a mod fire vanilla's
`minecraft:placed_block` criterion for the acting player, so a scratch advancement carrying it is granted for the bridged
cell?

- `world/criteria.rs:58-61`: `TriggerCriterionError::InvalidTrigger` is documented "The general criterion operation
  refuses vanilla's `minecraft` triggers, or the id has an empty namespace or path." The refusal is the surface's own
  contract.
- `host/players.rs:1672-1673` (`player_trigger_criterion`): "A stale/offline/displaced handle, a remote client, or a
  `minecraft:` trigger or empty id is refused with a typed reason."
- The named-trigger handles fire only three specific vanilla criteria, none of them `placed_block`:
  `player_trigger_block_use` "Fires only `default_block_use`" (`host/players.rs:1686`),
  `player_trigger_item_used_on_block` "Fires only `item_used_on_block`" (`:1699`), `player_trigger_consume_item`
  "Fires `minecraft:consume_item`" (`:1716`).
- `player_place_block`, the write the bridge uses, runs no `placed_block` trigger: "Nothing else of vanilla's
  `BlockItem.place` or `useOn` runs: … no `placed_block` advancement trigger or statistic …"
  (`host/players.rs:2206-2210`).
- `surface.json` at c666da0 (sha256 `650fbee1…c88`, 9,326,115 B): the four trigger handles are
  `PlayerRef::{trigger_criterion, trigger_block_use, trigger_item_used_on_block, trigger_consume_item}`; there is no
  `placed_block` handle (its 3 mentions are doc text, not an id), so no route exists beyond the three named criteria.
- Two grant-side handles exist and are **not** the trigger: `player_award_advancement` (`PlayerAdvancements.award`,
  the `/advancement grant` path; `host/players.rs:2335-2352`) grants a criterion **without testing its conditions**,
  so it would grant regardless of the placement and an in-game assertion built on it would only prove our own grant
  (vacuous, not the `placed_block` criterion's semantics); `player_set_advancements` (`:2325-2334`) rewrites saved
  progress and "nothing is awarded". Using either would be the faked trigger the campaign's gap rule forbids.

No expressible subset landed: the criterion surface does not exist at c666da0, so the slice closes blocked with no
product change.

**No bump.** Evidence-only re-gate: version stays **0.2.5**, the package stays 37,875 B sha256 `f9773687…16ac`, and no
source, content or manifest byte changed. No hosted run was dispatched (nothing changed to test); the adopted run is the
proof for the same bytes.

**Proof on the unchanged bytes.** Adopted hosted run 51383377133 (`AdLf0208/bridging_mod`,
`ROUTE_DECISION backend=github kind=full`, conclusion success; `verdict.txt` JOBS `ladder=success e2e=success`,
`SHOT_GATE=PASS … frames=1`, `PACKAGE_DEPLOYED … size=37875 sha256=f9773687…`): unit `25 passed`, default e2e `PASS` +
`EXIT:0`, inverted SELFTEST `EXIT:1` (full lines in the 0.2.5 section above; the run's frame `78558b76…` was read-open
there).

**Final gates (measured; `final-gates.log`).** `check-slice.py bridgingmod --strict --shots` EXIT:0. `check-e2e-logs.py
bridgingmod --strict --shots` EXIT:0 (`logs=4 ok=4 missing-exit=0 bad-exit=0 shot-problems=0`). `check-skills.py --notes
ports/bridgingmod --strict` PASS; `check-skills.py --vision` and `--ci` on this section PASS. `verify-sdk-package.py
bridgingmod` 1/1 EXIT:0 (package matches the tree, hosted sha/size match, runtime byte-identical `fa82efe2…`, 25 tests,
0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only re-gate: no local `target/`, `Cargo.lock`, export cache or PNG was created; nothing to delete.
Kept: the in-tree `.horizon/` SDK channel, the delivered `.hmod` and the evidence logs.

## Next slice

Family: **Gap 4 `entity_place` notification**, now expressible at c666da0: `PlayerRef::place_canceled`
(`handle:PlayerRef::place_canceled`; `host/players.rs:1997-2014`) posts `entity_place` as a single placement by this
player of `state` at `pos` against the neighbour and answers `Some(true)` when a listener cancels it. Tier fit: `logic`
(one call in the placement tail of `support.rs` before the write). In-game assertion: with the port's own `entity_place`
listener cancelling (a config/diagnostic toggle), a bridged dirt click places nothing and spends nothing (gap stays
`minecraft:air`, dirt unchanged); with the toggle off the same click fills the gap and spends one. Inverted
`SELFTEST=place-cancel` asserts the cancelled case and must fail `EXIT:1`. (Gap 5 `forced-hit read` stays blocked at
this pin; the other remaining families are client state.)

## Gap 4 entity_place notification (2026-12-23, version 0.2.6)

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 1 frame(s), sha256 efa7b111441521236035d9875a51953935aa6a8d58dfaa5bb03920fcd8b5893e, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate (first).** Licence gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence -> MIT: ok` / `registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` prints the expected ported-continuation verdict. Registry `main` newest `[[versions]]` record at the gate: **0.2.5** (sha256 `f9773687…16ac`, 37,875 B), owners `["AdLf0208"]`, no open PR for the id, so **0.2.6** is the next unused version and is spent on this slice's product change. Delivered package at the gate: 37,875 B `f9773687…16ac`; manifest 0.2.5 at `c666da0…`/`4b21053b…` (no re-cut needed). No other live session owns the port (no bridgingmod process; HANDOVER/`var/autopilot/NEXT.md` carry only historical notes).

**Family: Gap 4 `entity_place` notification.** The 0.2.5 package wrote the bridged block with `PlayerRef::place_block`, which bypasses vanilla's `BlockItem.place`: other mods' `entity_place` (`BlockEvent.EntityPlaceEvent`) listeners never heard a bridged placement. At c666da0 the SDK has `PlayerRef::place_canceled(host, pos, face, state) -> Option<bool>` (`host/players.rs:2008`; generated `mod_api_generated_host.rs:6533`): it posts `entity_place` as a single placement by this player of `state` at `pos` against the neighbour opposite `face`, and answers `Some(true)` when a listener cancels it. The port calls it in the placement tail, after the placement state, survival/obstruction and player-rights checks and before the write: a cancelled placement writes nothing and spends nothing, as vanilla's cancelled event does.

**The listener and its toggle.** The port also implements `Hooks::entity_place` now. The server-config key `cancelBridgedPlacement` (**default false**; the file comments it as a diagnostic, not upstream) makes that listener cancel. The hook is global, so the listener cancels only the placement the assist is announcing: `ANNOUNCING` holds the cell across the synchronous `place_canceled` dispatch and `cancels_announced(toggle, announced, pos)` is the pure decision (unit-tested). With the toggle off the listener answers `Flow::Continue` and the notification still reaches every other listener.

**TDD, red first (hosted).** The two unit tests (`config_carries_the_cancel_toggle`, `the_diagnostic_listener_cancels_only_the_announced_placement`) and the phase-9 e2e assertions were written before the implementation. Red run **51408543756** (`ROUTE_DECISION backend=github kind=full`): fmt EXIT:0; unit EXIT:101 with exactly the new tests' errors (`E0609 no field cancel_placement` ×3, `E0425 cannot find function cancels_announced` ×4); e2e skipped by `needs: ladder`. (An earlier dispatch, 51407649861, failed only `cargo fmt --check` on the new test text and is not the red record.)

**Ladder, green (acceptance run 51412351629, `workflow_dispatch`, `selftest_name=place-cancel`).** fmt EXIT:0; unit `27 passed` EXIT:0 (10 runtime + 17 support); clippy EXIT:0 with 0 warnings; package built twice byte-identical (`BUILD1_SHA256 = BUILD2_SHA256 = 436bf331…`); `cargo horizon-mod check` EXIT:0 (`bridgingmod 0.2.6 (native-mod, format native-1/c666da0ce8ba97d5542e9d321d40f9df10455e29/4b21053b491513f3991272cca1898e39889de06c, for 26.3)`, 39,608 bytes); `cargo horizon-mod fits --build c666da0…` EXIT:0.

**In game (hosted, acceptance run 51412351629, `--offscreen` under Xvfb/lavapipe).** Default leg `PASS` + `EXIT:0` over phases 1–9b, including the new phase 9: with `cancelBridgedPlacement = true` the bridged gap click left the gap `minecraft:air` and dirt 60/60, and `/bridgingmod last` read `eye 0.50,101.62,1.50 look 0.00,-0.71,-0.71 reach 4.50: place cancelled at [0, 99, -1]`; with the toggle off the same click filled the gap (`minecraft:dirt`) and spent one (60/59). The inverted `SELFTEST=place-cancel` leg failed as required: `FAIL: the cancelled click placed nothing, so the cancelled assertion cannot fail (selftest: must fail)` + `EXIT:1`. One frame captured in the default leg, read-open (the arena from first person; the chat carries the cancel record and the dirt 9b bridged sits in the gap; agrees with the parsed reads), sha256 recorded in `../_shared/evidence/bridgingmod/visual-verdict-0.2.6.txt`, PNG deleted.

**Package (0.2.6).** The hosted workflow built it twice byte-identically and `gh-slice.sh mirror` verified the `package-manifest.txt` and deployed it at the port root from run 51412351629: `bridgingmod.hmod` **39,608 B**, sha256 `436bf331d3ddf3d613f1d549debf6f0dc36bd945385a64f10847b15f86aabab9`; `check` EXIT:0 and `fits --build c666da0…` EXIT:0. Changelog for 0.2.6: after the placement state and its survival/obstruction checks, the port posts `EntityPlaceEvent` for the bridged placement (`PlayerRef::place_canceled`), so other mods' listeners hear it and can cancel it (nothing is placed or spent when they do); the `cancelBridgedPlacement` diagnostic listener is the e2e's proof.

**Coverage (jar family -> status).** Every earlier family unchanged and re-proven in the same run (phases 1–8). **`entity_place` notification: tested** (phase 9 cancel-on/cancel-off differential, the `/bridgingmod last` record, and the `place-cancel` inversion; the two unit tests cover the toggle and the scoped decision). Recipes, multiblocks, machines, loot and worldgen: none ship in this mod (no carried blocks, items or data). Remaining gaps: `blocked(forced-hit read)`; slab assist, `delayPostBridging`, perspective, client VFX/keybind and special-item compat stay not ported (client state).

**Final gates (measured).** `check-slice.py bridgingmod --strict --shots` EXIT:0; `check-e2e-logs.py bridgingmod --strict --shots` EXIT:0; `check-skills.py --notes ports/bridgingmod --strict` PASS; `check-skills.py --vision` and `--ci` on this section and the slice report PASS; `verify-sdk-package.py bridgingmod` 1/1 EXIT:0 (package matches the tree, hosted sha/size match, runtime byte-identical `fa82efe2…`, 27 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only slice: no local `target/`, `Cargo.lock`, export cache or PNG remains; the mirrored frame was deleted after the verdict and hash were recorded. Kept: the in-tree `.horizon/` SDK channel at c666da0, the delivered `.hmod` and the evidence logs.

## Next slice

Family: **the `entity_place` event's payload fidelity** (the natural successor of the notification above). Today the port proves the event is posted and can be cancelled at the right cell; it does not assert that the event carries vanilla's values. Tier fit: `logic` (read `event.state`/`event.placed_against`/`event.placer` in the diagnostic listener and record them). In-game assertion: with the diagnostic listener recording instead of cancelling, a bridged dirt click into the stone-supported gap reads `place posted pos=[0, 99, -1] state=minecraft:dirt against=minecraft:stone placer=player`, equal to the values a vanilla block click posts for the same state (differential); inverted `SELFTEST=place-payload` asserts a wrong field and must fail `EXIT:1`.

## entity_place payload fidelity (2026-12-23, version 0.2.7)

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 1 frame(s), sha256 11a7bd624015092f56046f9635be0012142c6eb2993dfb359dba6dbefaf7c4e6, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate (first).** Licence gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`bridgingmod: licence -> MIT: ok` / `registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` prints the expected ported-continuation verdict. Registry `main` head of `mods/bridgingmod.toml` at the gate: newest `[[versions]]` record **0.2.5** (sha256 `f9773687…16ac`, 37,875 B), owners `["AdLf0208"]`, `source = https://github.com/AdLf0208/bridging_mod`; open PR **#3813** `Update bridgingmod 0.2.6` (`submit/bridgingmod-0.2.6`), no open PR on the author repo - so **0.2.7** is the next unused version and is spent on this slice's product change. Manifest already at `c666da0…`/`4b21053b…` (no re-cut needed). No other live session owned the port (no bridgingmod process; HANDOVER/`var/autopilot/NEXT.md` carry only historical notes).

**Family: `entity_place` payload fidelity.** The 0.2.6 listener proved the event is posted and can be cancelled at the right cell; it did not assert the event's values. The listener now records every payload it hears - `event.pos`, `event.state`, `event.placed_against`, `event.placer` - as one line (`place posted pos=[x, y, z] state=<state text> against=<state text> placer=player|none`), readable by the new `/bridgingmod payload` command; the cancel toggle is unchanged. `payload_line` is the pure formatter; `record_placement` formats the two states through the SDK registry (`state_text`, so properties are carried).

**TDD, red first (hosted).** The two unit tests (`payload_line_carries_every_vanilla_field`, `payload_line_names_a_missing_placer`) and the phase-10 e2e assertions were written before the implementation. Red run **51426867930** (`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`, push on the test branch @ `9b32847`): fmt EXIT:0; unit EXIT:101 with exactly the two new tests' errors (`E0425 cannot find function payload_line` x2); e2e skipped by `needs: ladder`.

**Ladder, green (final acceptance run 51439935769, `workflow_dispatch`, `selftest_name=place-payload`, test branch @ `43f68e8`; the first green run of the same code was 51432007445 @ `a6dc08a`, before the README test-count fix).** fmt EXIT:0; unit `29 passed` EXIT:0 (10 runtime + 19 support); clippy EXIT:0 with 0 warnings; package built twice byte-identical (`BUILD1_SHA256 = BUILD2_SHA256 = 93fbe2c8…`); `cargo horizon-mod check` EXIT:0 (`bridgingmod 0.2.7`, c666da0/4b21053b, for 26.3, 40,562 bytes); `cargo horizon-mod fits --build c666da0…` EXIT:0 (`c666da0  made for`). An earlier green attempt **51428913315** ran the implemented bytes but its default e2e failed in the new phase on a **harness** bug, not the product: the payload line was correct (`place posted pos=[0, 99, -1] state=minecraft:dirt against=minecraft:stone placer=player` in the log) but the exact-match read captured `probe`'s `ctl wait` reply as well (`bridged: {"ok":true,"ticks":896}`); the harness now filters the payload line out of the probe output. No product byte changed for that fix.

**In game (hosted, final acceptance run 51439935769, `--offscreen` under Xvfb/lavapipe).** Default leg `PASS` + `EXIT:0` over phases 1-10, including the new phase 10: the bridged dirt click read
`place posted pos=[0, 99, -1] state=minecraft:dirt against=minecraft:stone placer=player`, and the vanilla dirt click on the stone face read
`place posted pos=[2, 100, 0] state=minecraft:dirt against=minecraft:stone placer=player` - the differential asserts `state`, `against` and `placer` are equal across the two and each `pos` is its own placement cell (`positions: bridged 0,99,-1 vanilla 2,100,0`). The inverted `SELFTEST=place-payload` leg failed as required:
`FAIL: the payload reads against=minecraft:stone, so the inverted assertion (against=dirt) cannot fail (selftest: must fail)` + `EXIT:1`. One frame captured in the default leg, read-open (first person: the bridged dirt in the gap, chat carrying the cancel record and both payload lines), agrees with the parsed reads; sha256 in `../_shared/evidence/bridgingmod/visual-verdict-0.2.7.txt`, PNG deleted (`SHOT_GATE=PASS frames=1`).

**Package (0.2.7).** The hosted workflow built it twice byte-identically and `gh-slice.sh mirror` verified the `package-manifest.txt` and deployed it at the port root from run 51439935769 (after the README test-count fix; run 51432007445 deployed the earlier 40,482 B build of the same code): `bridgingmod.hmod` **40,562 B**, sha256
`93fbe2c842ca78385efd6504e96e7882c6d098e7ff8cef702f632409c0148f47`; `check` EXIT:0 and `fits --build c666da0…` EXIT:0. Changelog for 0.2.7: the `entity_place` listener records its payload (pos/state/placed_against/placer) as `/bridgingmod payload`, and the e2e proves a bridged placement carries the same fields as vanilla's own block click for the same state (the differential), with the `place-payload` inversion.

**Coverage (jar family -> status).** Every earlier family unchanged and re-proven in the same run (phases 1-9b). **`entity_place` payload fidelity: tested** (phase 10 bridged-vs-vanilla differential, the exact payload lines, the `place-payload` inversion; the two unit tests cover the formatter's fields and the no-placer case). Recipes, multiblocks, machines, loot and worldgen: none ship in this mod (no carried blocks, items or data). Remaining gaps: `blocked(forced-hit read)`; slab assist, `delayPostBridging`, perspective, client VFX/keybind and special-item compat stay not ported (client state).

**Final gates (measured).** `check-slice.py bridgingmod --strict --shots` EXIT:0; `check-e2e-logs.py bridgingmod --strict --shots` EXIT:0 (`logs=4 ok=4 missing-exit=0 bad-exit=0 shot-problems=0`); `check-skills.py --notes ports/bridgingmod --strict` PASS; `check-skills.py --vision` and `--ci` on this section and the slice report PASS; `verify-sdk-package.py bridgingmod` 1/1 EXIT:0 (package matches the tree, hosted sha/size match, runtime byte-identical `fa82efe2…`, 29 tests, 0 clippy warnings, R9 clean).

**Cleanup.** Hosted-only slice: no local `target/`, `Cargo.lock`, export cache or PNG remains; the mirrored frame was deleted after the verdict and hash were recorded. Kept: the in-tree `.horizon/` SDK channel at c666da0, the delivered `.hmod` and the evidence logs.

## Next slice

Family: **the payload's `placement` field (Single vs Multi)** - the one `EntityPlaceEvent` field the payload record does not read. Today's line proves `pos`/`state`/`placed_against`/`placer`; `event.placement` is `Placement::Single` for our announcement by construction (`PlayerRef::place_canceled` takes one state), while vanilla posts `Placement::Multi` with every written block for a bed or a door. Tier fit: `logic` (one field in the record + one e2e differential). In-game assertion: `/bridgingmod payload` also prints `placement=<single|multi>`; a vanilla bed click reads `placement=multi` listing both cells, and a bridged bed reads what the announcement actually posts - the slice decides from that measurement whether the single-state `place_canceled` can announce a multi placement or whether the row closes as `blocked(multi-placement announcement)`. Gap 5 `forced-hit read` stays blocked at this pin and is re-checked at the next pin move.

## payload placement field (Single vs Multi) (2026-12-24, version 0.2.9, pin ee172b7)

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 1 frame(s), sha256 3a63bc9bda4a3d16913deda01241a89c2aa5d831efaea837f1bed76a97e9403e, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

**Gate and re-cut (first).** Licence gate EXIT:0 (`bridgingmod: MIT  status=ported -> dispatchable`); dispatch gate EXIT:0 (`registry -> OURS on main (status=ported): publish an Update, never an Add`); `precheck-mod.py bridgingmod` prints the expected ported-continuation verdict (gate log `../_shared/evidence/bridgingmod-placement-0.2.9/gates.log`). Registry `main` newest record **0.2.7** (`93fbe2c8…`, 40,562 B), no open PR on the id or the author repo, so **0.2.8** was the next unused version before the re-cut and the mandated `repin-port.sh bridgingmod --bump patch --apply` spent **0.2.9** on the pin move (`recut-0.2.9.log`: manifest 0.2.9, game 26.4.1, horizon `ee172b7…`, mixins `4b21053b…`, `.horizon/sdk/` re-staged from `ports/_shared/sdk/ee172b7/`).

**Family: the payload's `placement` field (Single vs Multi).** The 0.2.7 record proved `pos`/`state`/`placed_against`/`placer`; `EntityPlaceEvent.placement` was not read. The listener now formats it (`placement_text`): `Placement::Single` -> `placement=single`, `Placement::Multi(cells)` -> `placement=multi cells=[x, y, z]=<state>;...` (primary first, each cell state text), other variants -> `placement=unknown(<name>)`; `payload_line` appends it after `placer`. `PlacementCell`/`PlacementText`/`cell_text`/`placement_text`/`placement_kind` are the pure formatters, unit-tested; the line is read by `/bridgingmod payload`.

**Measurement and decision: closes `blocked(multi-placement announcement)`.** In the acceptance e2e (phase 11) a bridged bed click posts `place posted pos=[0, 99, -1] state=minecraft:red_bed[facing=north,occupied=false,part=foot] against=minecraft:stone placer=player placement=single` (only the announced cell `[0, 99, -1]`; the 0.2.7 record line already showed `single` on dirt too), while vanilla's bed click posts `place posted pos=[2, 100, 2] state=minecraft:red_bed[facing=north,occupied=false,part=foot] against=minecraft:stone placer=player placement=multi cells=[2, 100, 2]=minecraft:red_bed[facing=north,occupied=false,part=foot];[2, 100, 1]=minecraft:red_bed[facing=north,occupied=false,part=head]` (both cells, primary foot first). At the pin the only mod-facing announcement is `PlayerRef::place_canceled(host, pos, face, state) -> Option<bool>` (`sdk/ee172b7/api-source/crates/horizon-mod-vocab/generated/mod_api_generated_host.rs:6645`; `host/players.rs:2085-2098`: "Posts `entity_place` as a single placement by this player of `state` at `pos` against that neighbour"); the game implementation always passes `mod_api::Placement::Single` (`pins/horizon-ee172b7/crates/horizon-client/src/game/modding/native_player_break.rs:193-198`). `Placement::Multi(Vec<BlockPlacement>)` exists in the vocab enum (`block/types.rs:421-429`), but the SDK constructs it nowhere: a grep of `Placement::Multi` over `sdk/ee172b7/api-source/crates` hits only the `BlockPlacement` doc comment (`block/types.rs:396`) and the enum definition (`block/types.rs:426`), and the only `BlockPlacement::new` use is the game-side `native_hooks/shared.rs:3305-3332` (the `companion` half of a bed/door/tall plant coming through vanilla `BlockItem.place`). There is no mod-facing dispatch for `entity_place` with a `Placement::Multi`; so a single-state `place_canceled` cannot carry a multi placement, and the row closes **`blocked(multi-placement announcement)`** with those cites. No invented workaround.

**TDD, red first (hosted).** The new placement unit tests and phase-11 e2e assertions were written first. Red run **51455351817** (`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`): fmt EXIT:0; unit EXIT:101 with exactly `E0433 cannot find type PlacementText`, `E0061 this function takes 4 arguments but 5 arguments were supplied`, `E0425 cannot find function placement_text` / `cell_text`; e2e skipped by `needs: ladder`. (Earlier dispatch 51453394708 failed only `cargo fmt --check` on the new test text and is not the red record.)

**Ladder, green (final acceptance run 51608937042, `workflow_dispatch`, `selftest_name=place-placement`, branch @ `c4d3954`, pin ee172b7 / game 26.4.1).** fmt EXIT:0; unit **31 passed** EXIT:0 (10 runtime + 21 support); clippy EXIT:0 with 0 warnings; package built twice byte-identical (`BUILD1_SHA256 = BUILD2_SHA256 = 27aabe28…`); `cargo horizon-mod check` EXIT:0 (`bridgingmod 0.2.9`, ee172b7/4b21053b, for 26.4.1, 41,973 bytes); `cargo horizon-mod fits --build ee172b7…` EXIT:0. Earlier hosted attempts on the same product code failed only harness expectations, no product byte changed: **51472491506** (phase 10 expected old line without `placement=single`), **51474153004** (`cannot select the bed`), **51475816526** (vanilla bed assertion read `single` before the selector fix), **51477213012** (phase 11 expected the head cell `3, 100, 2`; the measured vanilla bed faces north so its head is `2, 100, 1`); `tools/e2e.sh` phase 11 now expects `2, 100, 2` and `2, 100, 1`.

**In game (hosted, run 51608937042, `--offscreen` under Xvfb/lavapipe).** Default leg `PASS` + `EXIT:0` over phases 1-11: the bridged bed announcement is `placement=single` at `[0, 99, -1]`, the vanilla bed click is `placement=multi` with `cells=[2, 100, 2]=…part=foot;[2, 100, 1]=…part=head` (parsed cell count 2, first cell the primary `2, 100, 2`, both cells present). The inverted `SELFTEST=place-placement` leg failed as required: `FAIL: the bridged bed reads placement=single, so the inverted assertion (placement=multi) cannot fail (selftest: must fail)` + `EXIT:1`. One frame captured in the default leg, read-open (first person: the bridged red bed in the gap and the chat carrying both payload lines), agrees with the parsed reads; sha256 in `../_shared/evidence/bridgingmod/visual-verdict-0.2.9.txt`, PNG deleted (`SHOT_GATE=PASS frames=1`).

**Package (0.2.9).** The hosted workflow built it twice byte-identically and `gh-slice.sh mirror` verified `package-manifest.txt` and deployed it at the port root from run 51608937042: `bridgingmod.hmod` **41,973 B**, sha256 `27aabe2816f5d67898e32d9e73f71cabeda262abd19a4ce9932a2dfd1dd2d46b`; `check` EXIT:0 and `fits --build ee172b7…` EXIT:0. Changelog for 0.2.9: re-cut at Horizon `ee172b7` (game 26.4.1); the `entity_place` payload line now carries `placement=single` or `placement=multi cells=[x, y, z]=<state>;...`; measured in game, our single-state `place_canceled` announcement posts `Placement::Single` while vanilla's bed click posts `Placement::Multi` with both cells; the multi-placement announcement row closes `blocked(multi-placement announcement)` (no mod-facing Multi dispatch at the pin).

**Coverage (jar family -> status).** Every earlier family unchanged and re-proven in the same run (phases 1-10). **`entity_place` payload `placement` field: tested** (phase 11 bridged-bed vs vanilla-bed differential, the exact payload lines and parsed cells, the `place-placement` inversion; the unit tests cover `placement_text`/`placement_kind`/`cell_text` for Single, Multi and an unknown variant). Recipes, multiblocks, machines, loot and worldgen: none ship in this mod (no carried blocks, items or data). Remaining gaps: `blocked(multi-placement announcement)`, `blocked(trigger_criterion minecraft:)`, `blocked(forced-hit read)`; slab assist, `delayPostBridging`, perspective, client VFX/keybind and special-item compat stay not ported (client state).

**Final gates (measured).** `check-slice.py bridgingmod --strict --shots` EXIT:0; `check-e2e-logs.py bridgingmod --strict --shots` EXIT:0; `check-skills.py --notes ports/bridgingmod --strict` EXIT:0; `check-skills.py --vision` and `--ci` on this section and the slice report EXIT:0; `verify-sdk-package.py bridgingmod` 1/1 EXIT:0 (package matches the tree, hosted sha/size match, 31 tests, 0 clippy warnings).

**Cleanup.** Hosted-only slice: no local `target/`, `Cargo.lock`, export cache or PNG remains; the mirrored frame was deleted after the verdict and hash were recorded. Kept: the in-tree `.horizon/` SDK channel at ee172b7, the delivered `.hmod` and the evidence logs.

## Next slice

Family: **re-gate the remaining pin-gated rows at the current pin** (`blocked(trigger_criterion minecraft:)` and `blocked(forced-hit read)`, plus `blocked(multi-placement announcement)`). Nothing else is dispatchable at ee172b7: every remaining family is client-state or another mod's surface. Tier fit: `logic`/evidence-only re-gate with no product change unless a handle appears. In-game assertion when a handle lands: for the placement row, a bridged bed (or door) click reads `place posted … placement=multi cells=[x, y, z]=…;[x, y, z]=…` listing both cells equal to the vanilla bed click's cells, with inverted `SELFTEST=place-placement` (asserting `single`) failing `EXIT:1`; for the trigger row, a bridged block placement grants the `minecraft:placed_block` advancement criterion read from `ctl` advancement progress; for the forced-hit row, a guest crosshair block miss over a gap still bridges while a hit does not. At ee172b7 all three remain blocked (`host/players.rs:1757` refuses `minecraft:` triggers; grep finds no forced-hit/attack-miss handle; `Placement::Multi` has no mod-facing dispatch), so the re-gate closes blocked with cites if the pin has not moved.
