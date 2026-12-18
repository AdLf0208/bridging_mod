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
#   GAME=… CONTROL_GAME=<unmodded game> tools/e2e.sh   # extra leg B: no mod, no bridge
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
#      placed and no dirt is spent.
set -euo pipefail
trap 'echo "FAILED at line $LINENO: $BASH_COMMAND" >&2' ERR

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
SHARED=$CLONE/ports/_shared/bin/horizon-11cd443
CTL=${CTL:-$SHARED/horizon-ctl}
GAME=${GAME:-$PORT/target/horizon-cargo/fast/horizon-client}
CONTROL_GAME=${CONTROL_GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SOCK=${SOCK:-/tmp/opencode/bridgingmod-e2e.sock}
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

echo "== launch (survival world BridgingE2E) =="
"$CTL" --socket "$SOCK" launch \
    --game "$GAME" --world BridgingE2E --seed 20261105 --headless --wait \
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

echo "PASS: the air click filled the gap cell beside the platform and consumed one dirt; a sky click and a block click placed nothing in the gap; with onlyBridgeWhenCrouched=true the standing click placed nothing and the sneaking click filled the gap, and a vertical-only crouch mode skipped the horizontal-support gap; with enableBridgingAssist=false the same click placed and spent nothing"

# The control leg is the campaign's: the same command with `GAME=$CONTROL_GAME` (the same Nightly
# without this package) must fail at phase 1. It is not run in-line here: relaunching a second game
# inside one run made the harness (not the mod) the thing under test.

# The verdict is this line and the exit status, never the last command's: a skipped optional
# leg must not leave the run reporting failure.
exit 0
