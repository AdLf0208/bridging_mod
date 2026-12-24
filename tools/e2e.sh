#!/usr/bin/env bash
# In-game check for Bridging Mod (reach-around placement).
#
# The player stands on the south platform at its edge, looks north and down
# over the edge into the void, and right-clicks in the air with dirt. The
# crosshair must MISS (no block within reach), so the click reaches the mod's
# `right_click_item` hook and the port fills the cell beside the platform,
# (0,99,-1), from the platform block at (0,99,0). Upstream is a client-only aim
# assist; here the server's own pick misses, so the server can do the same
# target.
#
# Since the SDK migration (2026-11-18) the mod is a flat `.hmod` the launcher
# compiles into the game, so GAME must name a game the launcher built with it:
#   horizon-launcher native-build ports/bridgingmod --instance <i> --trust-native-code
# and then `GAME=<that horizon-client> tools/e2e.sh`. The default below is the
# retired `tools/horizon.py build` output and no longer exists; the script fails
# with "missing binary" rather than running an unmodded game, which is intended.
#
#   GAME=… tools/e2e.sh                        # bridge + negatives, below
#   GAME=… COUNTERFACTUAL=1 tools/e2e.sh       # same click with a stick: nothing happens
#   GAME=… SELFTEST=1 tools/e2e.sh             # phase 4a asserted inverted: must FAIL
#   GAME=… SELFTEST=bridge tools/e2e.sh        # phase 1 asserted inverted: must FAIL
#   GAME=… SELFTEST=survival tools/e2e.sh      # phase 7's air assertion inverted: must FAIL
#   GAME=… SELFTEST=place-cancel tools/e2e.sh  # phase 9a's cancelled click asserted inverted: must FAIL
#   GAME=… SELFTEST=place-payload tools/e2e.sh  # phase 10's payload asserted inverted (a wrong field): must FAIL
#   GAME=… SELFTEST=place-placement tools/e2e.sh  # phase 11's bridged placement asserted inverted: must FAIL
#   GAME=… CONTROL_GAME=<unmodded game> tools/e2e.sh   # extra leg B: no mod, no bridge
#   SHOT_DIR=<dir> GAME=… tools/e2e.sh         # offscreen + one screenshot of the frame
#
# Why the crosshair must miss (and is asserted): with a block under the
# crosshair, Minecraft's own use-on-block would place dirt at (0,99,-1) from the
# far platform's south face, and the check would pass without the port (the
# false PASS this scenario was rewritten to stop on 2026-11-08).
#
# Phases in the default run:
#   1. bridge: a miss into the gap places exactly one dirt at (0,99,-1);
#   2. sky: a block item clicked with no target places nothing and spends
#      nothing (the click path itself cannot place);
#   3. normal block click: vanilla places on the clicked face, the bridging
#      gap stays empty, and the bridge did not divert the placement;
#   4. crouch: with onlyBridgeWhenCrouched=true a standing gap click places
#      nothing, the same click while sneaking fills the gap and spends one
#      dirt, and with supportedBridgeAxesWhenCrouched="VERTICAL" the sneaking
#      click skips the horizontally-supported gap and places nothing;
#   5. config: the game wrote config/bridgingmod-server.toml with upstream's
#      defaults; setting enableBridgingAssist=false (the game reloads changed
#      config text) makes the same gap click place nothing and spend nothing;
#   6. (COUNTERFACTUAL=1) the same gap click with a plain stick: nothing is
#      placed and no dirt is spent;
#   9. entity_place: with the diagnostic listener cancelling, a bridged click
#      places and spends nothing (and the cancel is recorded); with the
#      listener off the same click fills the gap and spends one;
#  10. entity_place payload: the listener records pos/state/placed_against/
#      placer for a bridged click and for a vanilla block click of the same
#      item, and the two agree on state/against/placer (the differential);
#  11. entity_place placement: the bridged bed's announcement is one single
#      placement, while vanilla's bed click posts one multi placement listing
#      both cells (foot and head) - the measurement that closes the
#      multi-placement row.
set -euo pipefail
trap 'echo "FAILED at line $LINENO: $BASH_COMMAND" >&2' ERR

CLONE=${CLONE:-/home/adlf/Desktop/all_the_mods_10_rust_rewrite}
PORT=${PORT:-$CLONE/ports/bridgingmod}
SHARED=$CLONE/ports/_shared/bin/horizon-ee172b7
CTL=${CTL:-$SHARED/horizon-ctl}
GAME=${GAME:-$PORT/target/horizon-cargo/fast/horizon-client}
CONTROL_GAME=${CONTROL_GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.4.1}}
SOCK=${SOCK:-/tmp/opencode/bridgingmod-e2e.sock}
SHOT_DIR=${SHOT_DIR:-}
COUNTERFACTUAL=${COUNTERFACTUAL:-0}
SELFTEST=${SELFTEST:-0}

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -x "$GAME" ] || {
    echo "missing horizon-client: $GAME" >&2
    echo "build one with the mod: horizon-launcher native-build ports/bridgingmod --instance <i> --trust-native-code" >&2
    exit 1
}
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }
echo "ctl: $CTL"
echo "game: $GAME"

SELFTEST_HINT=
if [ "$COUNTERFACTUAL" = 1 ]; then
    TOOL=minecraft:stick
    EXPECT=minecraft:air
    EXPECT_DELTA=0
elif [ "$SELFTEST" = bridge ]; then
    # The inverted phase-1 assertion: with the bridge working this must FAIL.
    TOOL=minecraft:dirt
    EXPECT=minecraft:air
    EXPECT_DELTA=0
    SELFTEST_HINT=' (selftest: bridge must fail)'
else
    TOOL=minecraft:dirt
    EXPECT=minecraft:dirt
    EXPECT_DELTA=1
fi

SCRATCH=$(mktemp -d /tmp/opencode/bridgingmod-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")"
rm -f "$SOCK"
# The game's game folder defaults to the working directory: run from scratch so
# saves/options/caches never land in the port tree.
cd "$SCRATCH"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
fail() { echo "FAIL: $*" >&2; exit 1; }
count_item() { ctl inventory | jq -r --arg i "$1" '[.counts[$i] // 0] | add'; }
# One cell's block name (air when the reply has no block).
cell() { ctl block "$1" "$2" "$3" | jq -r '.block // "minecraft:air"'; }
# The crosshair's block, or "none" when the pick misses.
crosshair() { ctl state | jq -r '.looking_at.kind'; }
# The mod's reply to one command, diffed out of the chat history (which the
# game never clears): only the lines this call added are printed. Native mod
# commands go through the player's chat (`ctl chat`), not the console.
probe() { # probe <command without slash>
    local before after
    before=$(ctl messages 100 | jq -c '.chat')
    ctl chat "/$1" >/dev/null
    ctl wait 2
    after=$(ctl messages 100 | jq -c '.chat')
    jq -r -n --argjson b "$before" --argjson a "$after" '
        ($b | group_by(.) | map({k: .[0], n: length})) as $B
        | ($a | group_by(.) | map({k: .[0], n: length})) as $A
        | [ $A[] | . as $x
            | (($B | map(select(.k == $x.k)) | .[0].n) // 0) as $bn
            | range(0; $x.n - $bn) | $x.k ]
        | .[]'
}
# One `key=value` field of a probe line.
value() { echo "$1" | tr ' ' '\n' | sed -n "s/^$2=//p" | head -n 1; }
# The crosshair must be a miss: a block click would be vanilla's placement.
expect_miss() {
    local kind
    kind=$(crosshair)
    echo "crosshair: $kind ($1)"
    [ "$kind" = "none" ] || fail "the crosshair is on a $kind ($1): the click would be vanilla"
}

STATUS=0
cleanup() {
    STATUS=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    rm -rf "$SCRATCH" || true
    echo "EXIT:$STATUS"
}
trap cleanup EXIT

# A screenshot needs a renderer: offscreen renders without a window, headless has
# none (the hosted runner provides Xvfb for offscreen).
RENDER=(--headless)
if [ -n "$SHOT_DIR" ]; then RENDER=(--offscreen); fi
echo "== launch (survival world BridgingE2E, ${RENDER[0]}) =="
"$CTL" --socket "$SOCK" launch \
    --game "$GAME" --world BridgingE2E --seed 20261105 "${RENDER[@]}" --wait \
    --game-dir "$SCRATCH/game" --resources "$RES"
ctl wait-ready 120

echo "== a near platform with an open edge; the gap cell is beside it =="
ctl command "time set noon"
ctl command "difficulty peaceful"
ctl command "clear @s"
# Open air around the rig so the look ray misses everything below the platform.
ctl fill -6 95 -8 6 110 8 minecraft:air
# The near platform: z=0..2 at y=99. The gap cell (0,99,-1) sits off its north
# edge and is built off the platform block at (0,99,0).
ctl fill -2 99 0 2 99 2 minecraft:stone
# A platform out of reach (>= 6 blocks away) stays as the far scenery control;
# it must not move in any phase.
ctl fill -2 99 -6 2 99 -5 minecraft:stone
# Stand in the middle of the block at (0,100,1): `ctl tp` with whole numbers puts the
# player on a block corner (x=0.0), and the ray down from a corner runs along the column
# boundary, so the assist picks the column west of the gap. The arena's geometry is the
# gap in front of the platform's north edge, and the player is centred on it.
ctl tp 0.5 100 1.5
ctl wait 2

# Yaw 180 is north (-Z); pitch 45 looks down 45 degrees over the edge.
ctl look 180 45
ctl wait 2

ctl give minecraft:dirt 16 >/dev/null || fail "cannot give dirt"
ctl give minecraft:stick 1 >/dev/null || fail "cannot give the control stick"
ctl wait 2
ctl select "$TOOL" >/dev/null || fail "cannot select $TOOL"
ctl wait 2
held=$(ctl inventory | jq -r '.held.item // "none"')
echo "held: $held"
[ "$held" = "$TOOL" ] || fail "the held item is $held, expected $TOOL"

echo "== phase 1: right click in the air with $TOOL =="
expect_miss "the bridge click"
before=$(count_item minecraft:dirt)
gap_before=$(cell 0 99 -1)
echo "dirt before: $before"
echo "gap before: $gap_before"
[ "$gap_before" = "minecraft:air" ] || fail "the gap is not empty before the click"
[ "$(cell 0 99 -2)" = "minecraft:air" ] || fail "the cell beyond the gap is not air"

ctl use-item
ctl wait 10

after=$(count_item minecraft:dirt)
gap_after=$(cell 0 99 -1)
echo "dirt after: $after"
echo "gap after: $gap_after"

[ "$gap_after" = "$EXPECT" ] || fail "the gap holds $gap_after, expected $EXPECT$SELFTEST_HINT"
[ $((before - after)) -eq "$EXPECT_DELTA" ] \
    || fail "the click consumed $((before - after)) dirt, expected $EXPECT_DELTA$SELFTEST_HINT"
# The placement is the gap cell alone: the cell beyond it and the far platform
# (out of reach) must be untouched, so vanilla's use-on-block is not the source.
[ "$(cell 0 99 -2)" = "minecraft:air" ] || fail "the click placed at (0,99,-2), beyond the gap"
[ "$(cell 0 99 -6)" = "minecraft:stone" ] || fail "the click changed the far platform"

if [ "$SELFTEST" = bridge ]; then
    # Reached only if the inverted assertion held, i.e. the bridge did not fire:
    # that means phase 1 cannot tell the mod from the unmodded game.
    echo "SELFTEST: the bridge did not fire, so phase 1's assertion is vacuous"
    exit 0
fi

if [ "$COUNTERFACTUAL" = 1 ]; then
    # Nothing else may have moved: the far platform and the cell beyond the
    # gap stay as they were.
    [ "$(cell 0 99 -2)" = "minecraft:air" ] || fail "the counterfactual changed (0,99,-2)"
    [ "$(cell 0 99 -6)" = "minecraft:stone" ] || fail "the counterfactual changed the far platform"
    echo "PASS (counterfactual, plain minecraft:stick): the gap stayed empty and no dirt was used"
    exit 0
fi

echo "== phase 2: a block item clicked with no target places nothing =="
# Straight up: no replaceable cell along the ray has a solid support.
ctl look 180 -90
ctl wait 2
expect_miss "the sky click"
sky_before=$(count_item minecraft:dirt)
ctl use-item
ctl wait 10
sky_after=$(count_item minecraft:dirt)
above=$(ctl blocks 0 102 1 0 106 1 | jq -r '.blocks | length')
echo "dirt before/after: $sky_before/$sky_after, blocks above: $above"
[ "$sky_after" -eq "$sky_before" ] || fail "the sky click spent $((sky_before - sky_after)) dirt"
[ "$above" -eq 0 ] || fail "the sky click placed $above block(s)"
[ "$(cell 0 99 -1)" = "minecraft:dirt" ] || fail "the sky click changed the bridged gap"

echo "== phase 3: a normal block click is vanilla's, not the bridge's =="
# An empty gap again, then a click with a real block under the crosshair: the
# dirt goes on the clicked face, and the gap must stay empty.
ctl setblock 0 99 -1 minecraft:air
ctl wait 2
[ "$(cell 0 99 -1)" = "minecraft:air" ] || fail "cannot clear the gap"
block_before=$(count_item minecraft:dirt)
ctl interact 2 99 0 up
ctl wait 10
block_after=$(count_item minecraft:dirt)
placed=$(cell 2 100 0)
gap_after_block=$(cell 0 99 -1)
echo "dirt before/after: $block_before/$block_after"
echo "(2,100,0): $placed   gap (0,99,-1): $gap_after_block"
[ "$placed" = "minecraft:dirt" ] || fail "the normal block click placed $placed at (2,100,0)"
[ "$gap_after_block" = "minecraft:air" ] \
    || fail "the bridge fired on a block click: the gap holds $gap_after_block"
[ $((block_before - block_after)) -eq 1 ] \
    || fail "the normal block click spent $((block_before - block_after)) dirt, expected 1 (vanilla)"

echo "== phase 4: crouch-conditioned bridging (onlyBridgeWhenCrouched) =="
# Upstream gates the assist on the crouch key and can override the support
# axes while crouched (BridgingConfig.onlyBridgeWhenCrouched /
# supportedBridgeAxesWhenCrouched). The pin exposes the sneak state to the
# server (EntityRef::is_shift_key_down), so the same air click is run standing
# and sneaking.
CFG="$SCRATCH/game/config/bridgingmod-server.toml"
if [ ! -f "$CFG" ]; then
    echo "config search:" >&2
    find "$SCRATCH" -name 'bridgingmod-server.toml' >&2 || true
    fail "the game wrote no bridgingmod server config at $CFG (register_configs did not fire)"
fi
grep -q '^onlyBridgeWhenCrouched = false' "$CFG" \
    || fail "the written config does not carry the upstream crouch default: $(grep -i crouch "$CFG" | head -n 2)"
ctl setblock 0 99 -1 minecraft:air
ctl setblock 2 100 0 minecraft:air
# Stand centred over the platform's edge column: from there the eye ray clears
# the platform edge both standing and sneaking (the lower sneaking eye would
# hit the platform top from further back and the click would be vanilla's).
ctl tp 0.5 100 0.5
ctl look 180 45
ctl give minecraft:dirt 16 >/dev/null || fail "cannot give dirt for the crouch phase"
ctl select minecraft:dirt >/dev/null || fail "cannot select dirt for the crouch phase"
ctl wait 2
sed -i 's/^onlyBridgeWhenCrouched = false/onlyBridgeWhenCrouched = true/' "$CFG"
grep -q '^onlyBridgeWhenCrouched = true' "$CFG" || fail "the crouch config edit did not take"
ctl wait 60

echo "== phase 4a: standing, onlyBridgeWhenCrouched = true =="
expect_miss "the standing crouch-gated click"
before=$(count_item minecraft:dirt)
ctl use-item
ctl wait 10
after=$(count_item minecraft:dirt)
crouch_gap=$(cell 0 99 -1)
echo "dirt before/after (standing): $before/$after   gap (0,99,-1): $crouch_gap"
if [ "$SELFTEST" = 1 ]; then
    # The inverted standing assertion: with the gate honoured it must FAIL.
    if [ "$crouch_gap" != "minecraft:air" ] || [ $((before - after)) -ne 0 ]; then
        fail "standing with onlyBridgeWhenCrouched=true placed $crouch_gap and spent $((before - after)) dirt: the crouch gate is not honoured"
    fi
    fail "the standing click placed nothing, so the standing assertion cannot fail (selftest, must fail)"
fi
[ "$crouch_gap" = "minecraft:air" ] \
    || fail "standing placed $crouch_gap despite onlyBridgeWhenCrouched=true"
[ $((before - after)) -eq 0 ] \
    || fail "the standing click spent $((before - after)) dirt despite onlyBridgeWhenCrouched=true"

echo "== phase 4b: sneaking, onlyBridgeWhenCrouched = true =="
ctl key shift down
ctl wait 2
expect_miss "the sneaking crouch-gated click"
before=$(count_item minecraft:dirt)
ctl use-item
ctl wait 10
after=$(count_item minecraft:dirt)
crouch_gap=$(cell 0 99 -1)
echo "dirt before/after (sneaking): $before/$after   gap (0,99,-1): $crouch_gap"
[ "$crouch_gap" = "minecraft:dirt" ] \
    || fail "sneaking did not fill the gap: it holds $crouch_gap"
[ $((before - after)) -eq 1 ] \
    || fail "the sneaking click spent $((before - after)) dirt, expected 1"

echo "== phase 4c: sneaking, supportedBridgeAxesWhenCrouched = \"VERTICAL\" =="
ctl setblock 0 99 -1 minecraft:air
sed -i 's/^supportedBridgeAxesWhenCrouched = "FALLBACK"/supportedBridgeAxesWhenCrouched = "VERTICAL"/' "$CFG"
grep -q '^supportedBridgeAxesWhenCrouched = "VERTICAL"' "$CFG" \
    || fail "the axis config edit did not take"
ctl wait 60
expect_miss "the vertical-only sneaking click"
before=$(count_item minecraft:dirt)
ctl use-item
ctl wait 10
after=$(count_item minecraft:dirt)
crouch_gap=$(cell 0 99 -1)
echo "dirt before/after (vertical): $before/$after   gap (0,99,-1): $crouch_gap"
[ "$crouch_gap" = "minecraft:air" ] \
    || fail "the horizontal-support gap was filled $crouch_gap under a vertical-only crouch mode"
[ $((before - after)) -eq 0 ] \
    || fail "the vertical-only click spent $((before - after)) dirt, expected 0"

# Back to the defaults the next phase assumes.
sed -i 's/^supportedBridgeAxesWhenCrouched = "VERTICAL"/supportedBridgeAxesWhenCrouched = "FALLBACK"/' "$CFG"
sed -i 's/^onlyBridgeWhenCrouched = true/onlyBridgeWhenCrouched = false/' "$CFG"
ctl key shift up
ctl wait 60

echo "== phase 5: enableBridgingAssist=false in the server config turns the assist off =="
# The game writes the registered config's default text to <game-dir>/config/
# and reloads changed text on its server tick. A click that still bridges
# after the edit proves the reload path (or the parse) is not wired.
if [ ! -f "$CFG" ]; then
    echo "config search:" >&2
    find "$SCRATCH" -name 'bridgingmod-server.toml' >&2 || true
    fail "the game wrote no bridgingmod server config at $CFG (register_configs did not fire)"
fi
grep -q '^enableBridgingAssist = true' "$CFG" \
    || fail "the written config does not carry the upstream default: $(head -n 3 "$CFG")"
echo "config: $CFG (default text written by the game)"
ctl setblock 0 99 -1 minecraft:air
ctl setblock 2 100 0 minecraft:air
ctl wait 2
[ "$(cell 0 99 -1)" = "minecraft:air" ] || fail "cannot clear the gap for phase 4"
[ "$(cell 2 100 0)" = "minecraft:air" ] || fail "cannot clear the phase-3 cell for phase 4"
ctl tp 0.5 100 1.5
ctl look 180 45
ctl wait 2
ctl give minecraft:dirt 16 >/dev/null || fail "cannot give dirt for phase 4"
ctl wait 2
ctl select minecraft:dirt >/dev/null || fail "cannot select dirt for phase 4"
ctl wait 2
sed -i 's/^enableBridgingAssist = true/enableBridgingAssist = false/' "$CFG"
grep -q '^enableBridgingAssist = false' "$CFG" || fail "the config edit did not take"
ctl wait 60
expect_miss "the config-off click"
config_before=$(count_item minecraft:dirt)
ctl use-item
ctl wait 10
config_after=$(count_item minecraft:dirt)
config_gap=$(cell 0 99 -1)
echo "dirt before/after (config off): $config_before/$config_after   gap (0,99,-1): $config_gap"
[ "$config_gap" = "minecraft:air" ] \
    || fail "the assist placed at the gap despite enableBridgingAssist=false: the gap holds $config_gap (config reload did not apply)"
[ $((config_before - config_after)) -eq 0 ] \
    || fail "the config-off click spent $((config_before - config_after)) dirt, expected 0"

echo "== phase 6: the placement-state query matches vanilla's placed state =="
# A slab clicked onto the top face of a floor block: vanilla's
# getStateForPlacement resolves it to a bottom slab. The command reports what
# the read-only query answers for the player's real crosshair hit and held
# item; the actual vanilla placement afterwards must land the same state.
ctl setblock 1 100 1 minecraft:air
ctl tp 1.5 100 2.5
ctl look-at-block 1 99 1 up
ctl give minecraft:stone_slab 8 >/dev/null || fail "cannot give the slab"
ctl wait 2
ctl select minecraft:stone_slab >/dev/null || fail "cannot select the slab"
ctl wait 2
probe_line=$(probe 'bridgingmod probe')
echo "probe: $probe_line"
predicted=$(value "$probe_line" state)
echo "predicted: $predicted"
[ "$predicted" = "minecraft:stone_slab[type=bottom,waterlogged=false]" ] \
    || fail "the query predicted $predicted, expected a bottom stone slab"
[ "$(value "$probe_line" survives)" = "true" ] \
    || fail "the predicted slab does not survive on the stone: $probe_line"
[ "$(value "$probe_line" unobstructed)" = "true" ] \
    || fail "the predicted slab destination is obstructed: $probe_line"
ctl use-item
ctl wait 10
# The actually placed state, read through the SDK's full state registry (the
# control client's `block` prints the pack-asset registry, which drops
# properties for states its blockstate variants do not name exactly).
placed=$(value "$(probe 'bridgingmod state 1 100 1')" state)
echo "placed: $placed"
[ "$placed" = "$predicted" ] \
    || fail "the query predicted $predicted but vanilla placed $placed"
[ "$placed" = "minecraft:stone_slab[type=bottom,waterlogged=false]" ] \
    || fail "vanilla placed $placed, expected a bottom stone slab"
placed_name=$(cell 1 100 1)
[ "${placed_name%%\[*}" = "minecraft:stone_slab" ] \
    || fail "the control client reads $placed_name at the placement cell"

echo "== phase 7: the survival query =="
# A torch survives on a solid floor and not in the air: the same query, two
# world states, so the assertion is a differential.
ctl setblock 7 99 7 minecraft:stone
ctl setblock 7 100 7 minecraft:air
on_stone=$(probe 'bridgingmod cansurvive 7 100 7 minecraft:torch')
echo "on stone: $on_stone"
[ "$(value "$on_stone" survives)" = "true" ] \
    || fail "a torch on stone did not survive: $on_stone"
ctl setblock 7 99 7 minecraft:air
in_air=$(probe 'bridgingmod cansurvive 7 100 7 minecraft:torch')
echo "in air: $in_air"
air_survives=$(value "$in_air" survives)
if [ "$SELFTEST" = survival ]; then
    # The inverted air assertion: with the query working it must FAIL.
    [ "$air_survives" = "true" ] \
        || fail "the air query answered survives=$air_survives, so the inverted assertion cannot fail (selftest: must fail)"
    fail "the air query answered survives=true (selftest: must fail)"
fi
[ "$air_survives" = "false" ] || fail "a torch in air survived: $in_air"

echo "== phase 8: the assist honours the survival rule =="
# Re-enable the assist (phase 5 turned it off) and click into the empty gap
# with a cactus: it cannot survive there, so nothing is placed and nothing is
# spent. Dirt right after fills the same gap, so the refusal is the state's
# rule, not a dead assist.
sed -i 's/^enableBridgingAssist = false/enableBridgingAssist = true/' "$CFG"
grep -q '^enableBridgingAssist = true' "$CFG" || fail "the config re-enable did not take"
ctl wait 60
ctl setblock 0 99 -1 minecraft:air
ctl tp 0.5 100 1.5
ctl look 180 45
ctl give minecraft:cactus 4 >/dev/null || fail "cannot give the cactus"
ctl wait 2
ctl select minecraft:cactus >/dev/null || fail "cannot select the cactus"
ctl wait 2
expect_miss "the cactus gap click"
before=$(count_item minecraft:cactus)
ctl use-item
ctl wait 10
after=$(count_item minecraft:cactus)
cactus_gap=$(cell 0 99 -1)
echo "cactus before/after: $before/$after   gap: $cactus_gap"
[ "$cactus_gap" = "minecraft:air" ] || fail "a cactus that cannot survive was placed: $cactus_gap"
[ "$before" -eq "$after" ] || fail "the refused cactus click spent an item"
ctl select minecraft:dirt >/dev/null || fail "cannot select dirt"
before=$(count_item minecraft:dirt)
ctl use-item
ctl wait 10
after=$(count_item minecraft:dirt)
dirt_gap=$(cell 0 99 -1)
echo "dirt before/after: $before/$after   gap: $dirt_gap"
[ "$dirt_gap" = "minecraft:dirt" ] || fail "dirt did not bridge after the cactus refusal: $dirt_gap"
[ $((before - after)) -eq 1 ] || fail "the dirt click spent $((before - after)), expected 1"

echo "== phase 9: the entity_place notification is posted and honoured =="
# The port's write bypasses vanilla's BlockItem.place, so it posts
# EntityPlaceEvent itself (PlayerRef::place_canceled) before the write. The
# diagnostic listener (cancelBridgedPlacement) cancels only the placement the
# assist announces: with it on the same bridged click places and spends
# nothing; with it off the click fills the gap and spends one.
ctl setblock 0 99 -1 minecraft:air
sed -i 's/^cancelBridgedPlacement = false/cancelBridgedPlacement = true/' "$CFG"
grep -q '^cancelBridgedPlacement = true' "$CFG" || fail "the cancel config edit did not take"
ctl wait 60
ctl tp 0.5 100 1.5
ctl look 180 45
ctl give minecraft:dirt 16 >/dev/null || fail "cannot give dirt for the cancel phase"
ctl select minecraft:dirt >/dev/null || fail "cannot select dirt for the cancel phase"
ctl wait 2
expect_miss "the cancelled bridged click"
before=$(count_item minecraft:dirt)
ctl use-item
ctl wait 10
after=$(count_item minecraft:dirt)
cancel_gap=$(cell 0 99 -1)
last=$(probe 'bridgingmod last')
echo "dirt before/after (cancel on): $before/$after   gap: $cancel_gap   last: $last"
if [ "$SELFTEST" = place-cancel ]; then
    # The inverted cancel assertion: with the listener cancelling it must FAIL.
    if [ "$cancel_gap" != "minecraft:air" ] || [ $((before - after)) -ne 0 ]; then
        fail "the cancelled click placed $cancel_gap and spent $((before - after)) dirt: the entity_place cancel is not honoured"
    fi
    fail "the cancelled click placed nothing, so the cancelled assertion cannot fail (selftest: must fail)"
fi
[ "$cancel_gap" = "minecraft:air" ] || fail "the cancelled bridged click placed $cancel_gap"
[ $((before - after)) -eq 0 ] || fail "the cancelled bridged click spent $((before - after)) dirt"
echo "$last" | grep -q "place cancelled" || fail "the cancel was not recorded (the notification did not run): $last"

echo "== phase 9b: with the listener off the same click bridges =="
sed -i 's/^cancelBridgedPlacement = true/cancelBridgedPlacement = false/' "$CFG"
grep -q '^cancelBridgedPlacement = false' "$CFG" || fail "the cancel config revert did not take"
ctl wait 60
ctl tp 0.5 100 1.5
ctl look 180 45
before=$(count_item minecraft:dirt)
ctl use-item
ctl wait 10
after=$(count_item minecraft:dirt)
cancel_gap=$(cell 0 99 -1)
echo "dirt before/after (cancel off): $before/$after   gap: $cancel_gap"
[ "$cancel_gap" = "minecraft:dirt" ] || fail "with the listener off the bridged click placed $cancel_gap"
[ $((before - after)) -eq 1 ] || fail "with the listener off the click spent $((before - after)) dirt, expected 1"

echo "== phase 10: the entity_place payload carries vanilla's fields =="
# The listener records every entity_place payload it hears (pos, state,
# placed_against, placer). A bridged dirt click into the stone-supported gap
# and a vanilla dirt click on a stone face must carry the same state/against/
# placer values for the same item (the differential), each at its own cell.
ctl setblock 0 99 -1 minecraft:air
ctl setblock 2 100 0 minecraft:air
ctl tp 0.5 100 1.5
ctl look 180 45
ctl give minecraft:dirt 16 >/dev/null || fail "cannot give dirt for the payload phase"
ctl select minecraft:dirt >/dev/null || fail "cannot select dirt for the payload phase"
ctl wait 2
expect_miss "the payload bridged click"
ctl use-item
ctl wait 10
bridge_payload=$(probe 'bridgingmod payload' | grep -E '^(place posted|place none)' | tail -n 1)
echo "bridged: $bridge_payload"
[ "$bridge_payload" = "place posted pos=[0, 99, -1] state=minecraft:dirt against=minecraft:stone placer=player placement=single" ] \
    || fail "the bridged payload reads: $bridge_payload"
# The vanilla differential: the same item clicked on a stone face posts its own
# entity_place through vanilla's BlockItem.place.
ctl interact 2 99 0 up
ctl wait 10
vanilla_payload=$(probe 'bridgingmod payload' | grep -E '^(place posted|place none)' | tail -n 1)
echo "vanilla: $vanilla_payload"
[ "$vanilla_payload" = "place posted pos=[2, 100, 0] state=minecraft:dirt against=minecraft:stone placer=player placement=single" ] \
    || fail "the vanilla payload reads: $vanilla_payload"
for field in state against placer; do
    bridge_value=$(value "$bridge_payload" "$field")
    vanilla_value=$(value "$vanilla_payload" "$field")
    [ -n "$bridge_value" ] && [ "$bridge_value" = "$vanilla_value" ] \
        || fail "the payload field $field differs: bridged '$bridge_value' vs vanilla '$vanilla_value'"
done
# The position is each placement's own cell, parsed out of the bracketed form.
bridge_pos=$(echo "$bridge_payload" | sed -n 's/.*pos=\[\([^]]*\)\].*/\1/p' | tr -d ' ')
vanilla_pos=$(echo "$vanilla_payload" | sed -n 's/.*pos=\[\([^]]*\)\].*/\1/p' | tr -d ' ')
echo "positions: bridged $bridge_pos vanilla $vanilla_pos"
[ "$bridge_pos" = "0,99,-1" ] || fail "the bridged payload position is $bridge_pos"
[ "$vanilla_pos" = "2,100,0" ] || fail "the vanilla payload position is $vanilla_pos"
if [ "$SELFTEST" = place-payload ]; then
    # The inverted payload assertion (a wrong field): the faithful payload must FAIL it.
    [ "$(value "$bridge_payload" against)" = "minecraft:dirt" ] \
        || fail "the payload reads against=$(value "$bridge_payload" against), so the inverted assertion (against=dirt) cannot fail (selftest: must fail)"
    fail "the payload reads against=minecraft:dirt (selftest: must fail)"
fi

echo "== phase 11: the entity_place payload's placement field =="
# The placement kind: vanilla writes a bed as two blocks and posts them as ONE
# multi placement (foot and head), while the assist's announcement
# (PlayerRef::place_canceled) takes one state at one cell. A stone under the
# bridged foot lets the bed survive there; it is off the eye ray, which the
# crosshair-miss check would otherwise turn into a hit.
ctl setblock 0 98 -1 minecraft:stone
ctl setblock 0 99 -1 minecraft:air
ctl setblock 0 99 -2 minecraft:air
ctl tp 0.5 100 1.5
ctl look 180 45
ctl give minecraft:red_bed 8 >/dev/null || fail "cannot give the bed"
ctl wait 2
ctl select minecraft:red_bed >/dev/null || fail "cannot select the bed"
ctl wait 2
expect_miss "the bridged bed click"
ctl use-item
ctl wait 10
bridged_bed=$(probe 'bridgingmod payload' | grep -E '^(place posted|place none)' | tail -n 1)
echo "bridged bed: $bridged_bed"
bridged_pos=$(echo "$bridged_bed" | sed -n 's/.*pos=\[\([^]]*\)\].*/\1/p' | tr -d ' ')
[ "$bridged_pos" = "0,99,-1" ] || fail "the bridged bed was announced at $bridged_pos, expected 0,99,-1"
bridged_bed_state=$(value "$bridged_bed" state)
echo "bridged bed state: $bridged_bed_state"
case "$bridged_bed_state" in
    minecraft:red_bed*part=foot*) ;;
    *) fail "the bridged bed payload state is $bridged_bed_state, expected a red_bed foot" ;;
esac
[ "$(value "$bridged_bed" placement)" = "single" ] \
    || fail "the bridged bed announcement reads placement=$(value "$bridged_bed" placement), expected single: place_canceled takes one state at one cell"
# The vanilla differential: the same item placed on a block face goes through
# BlockItem.place, which posts every written block as one multi placement.
# A bed stacks to one, so the bridged click emptied its hotbar slot: pick the
# next bed stack before the vanilla click.
ctl select minecraft:red_bed >/dev/null || fail "cannot select a second bed for the vanilla click"
ctl wait 2
ctl interact 2 99 2 up
ctl wait 10
vanilla_bed=$(probe 'bridgingmod payload' | grep -E '^(place posted|place none)' | tail -n 1)
echo "vanilla bed: $vanilla_bed"
vanilla_bed_state=$(value "$vanilla_bed" state)
echo "vanilla bed state: $vanilla_bed_state"
case "$vanilla_bed_state" in
    minecraft:red_bed*part=foot*) ;;
    *) fail "the vanilla bed payload state is $vanilla_bed_state, expected a red_bed foot" ;;
esac
[ "$(value "$vanilla_bed" placement)" = "multi" ] \
    || fail "the vanilla bed payload reads placement=$(value "$vanilla_bed" placement), expected multi"
bed_cells=$(echo "$vanilla_bed" | sed -n 's/.* cells=//p')
echo "vanilla bed cells: $bed_cells"
cell_count=$(echo "$bed_cells" | tr ';' '\n' | wc -l)
[ "$cell_count" -eq 2 ] \
    || fail "the vanilla bed multi placement lists $cell_count cell(s), expected 2: $bed_cells"
first_cell=$(echo "$bed_cells" | cut -d';' -f1 | sed -n 's/^\[\([^]]*\)\]=.*/\1/p')
[ "$first_cell" = "2, 100, 2" ] \
    || fail "the multi placement's first cell is $first_cell, expected the primary 2, 100, 2"
# The click aimed from (0.5,100,1.5) at (2,99,2)'s top face places a bed facing
# north: the foot half is at (2,100,2) and the head half is north of it at
# (2,100,1).
for want in "2, 100, 2" "2, 100, 1"; do
    echo "$bed_cells" | tr ';' '\n' | sed -n 's/^\[\([^]]*\)\]=.*/\1/p' | grep -qx "$want" \
        || fail "the multi placement does not list the cell $want: $bed_cells"
done
if [ "$SELFTEST" = place-placement ]; then
    # The inverted assertion (the bridged bed should announce multi): the
    # single announcement must FAIL it.
    [ "$(value "$bridged_bed" placement)" = "multi" ] \
        || fail "the bridged bed reads placement=$(value "$bridged_bed" placement), so the inverted assertion (placement=multi) cannot fail (selftest: must fail)"
    fail "the bridged bed reads placement=multi (selftest: must fail)"
fi

if [ -n "$SHOT_DIR" ]; then
    echo "== screenshot =="
    mkdir -p "$SHOT_DIR"
    ctl tp 0.5 100 1.5
    ctl look 180 45
    ctl wait 5
    ctl screenshot "$SHOT_DIR/bridgingmod-e2e.png"
    echo "shot: $SHOT_DIR/bridgingmod-e2e.png"
fi

echo "PASS: the air click filled the gap cell beside the platform and consumed one dirt; a sky click and a block click placed nothing in the gap; with onlyBridgeWhenCrouched=true the standing click placed nothing and the sneaking click filled the gap, and a vertical-only crouch mode skipped the horizontal-support gap; with enableBridgingAssist=false the same click placed and spent nothing; the placement query predicted the slab vanilla then placed; the survival query answered on stone and refused in air; the assist refused a cactus that cannot survive while dirt bridged; with the entity_place listener cancelling the bridged click placed and spent nothing while the same click with it off bridged; the entity_place payload of a bridged click carries the same state, placed_against and placer as a vanilla block click for the same state; and the bridged bed announcement is one single placement where vanilla's bed click posts a multi placement listing both cells"

# The control leg is the campaign's: the same command with `GAME=$CONTROL_GAME` (the same Nightly
# without this package) must fail at phase 1. It is not run in-line here: relaunching a second game
# inside one run made the harness (not the mod) the thing under test.

# The verdict is this line and the exit status, never the last command's: a skipped optional
# leg must not leave the run reporting failure.
exit 0
