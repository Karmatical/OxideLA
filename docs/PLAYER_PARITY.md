# Player movement, survival and combat

Oxide predicts player movement at 20 Hz. A connected Beta server owns health,
damage, armor protection/wear, immunity timing, food healing, inventory drops,
spawn points and difficulty. The diagnostic terrain preview remains a movement
viewer without a local survival simulation.

## Implemented client behavior

- Walking, jumping, sneaking, ground/air acceleration and block slipperiness.
  Sneaking checks each axis for an edge on its own, as Beta does, so a sneaker can
  still slip into a hole diagonally across a corner.
  The ground sample uses `floor(feet.y) - 1`, including on slabs. Small velocities
  are preserved; Beta has no later-version 0.005 velocity cutoff.
- Water acceleration, 0.8F drag, gravity, jump buoyancy, metadata-dependent
  horizontal currents and falling-water pull beside walls. Current sums are
  normalized before the 0.014 impulse. Lava uses 0.5 drag and buoyancy.
- The fluid bank escape impulse requires a collision-free, liquid-free offset.
- Ladder horizontal/fall limits, sneak-to-hold and wall-contact climbing.
  Shift works on either side of the keyboard; protocol 19 sends sneak transitions.
- Cobweb displacement scaling and momentum cancellation on the following tick;
  soul sand contact slowdown and ice slipperiness.
- Eye submersion and the 300-tick air counter, including the subsequent 20-tick
  bubble cycle. The HUD displays full and popping bubbles above the hearts.
  Local air prediction never changes health.
  Beta samples materials at `yOffset + getEyeHeight()` (1.62F + 0.12F above
  the feet, less `ySize`), slightly above its render camera.
- `Entity.ySize`: the eyes dip 0.08 while sneaking, and after stepping up part
  of a block by how far into it the step landed (plus 0.01), easing back by 0.4
  a tick. Another step waits until the dip is under 0.05, unless sneaking on
  the ground. Air and underwater mining use
  that same probe.
- Protocol 28 signed velocity updates replace local motion for the own-player
  entity ID. Teleport corrections discard older pending velocity updates; newer
  velocity updates apply after the correction.
- Remote swing packets animate the biped torso/shoulders/right arm. Local model
  swings appear in both F5 views with matching armor and skin layers; the existing
  local vanilla/Oxide visual timing presets are retained. See [combat and camera
  verification](COMBAT_CAMERA_PARITY.md).
- Held melee repeats every five ticks. Existing nearest-visible targeting uses
  three-block entity reach. The server decides damage, wear and hit acceptance.
- Server-confirmed death opens Game over with Respawn and Title menu actions.
  Movement and interactions stop, and container UI closes. Respawn sends one
  protocol 9 request containing the current signed dimension. The client waits
  for server confirmation and a spawn position before resuming play.
- Same-dimension respawns retain loaded terrain/entities; dimension changes
  invalidate the previous world. Server unload packets still take effect.
  Player motion, air, inventory UI and pending interaction state reset on respawn.

## Evidence and repeatable checks

The local [RetroMCP reference workspace](RETROMCP_REFERENCE.md) supplies the
original Beta client sources and the SHA-1 checked original binary. No game
sources or binaries are distributed with Oxide.

`scripts/TraceVanillaMovement.java` executes the original `ls.a_(float,float)`
heading routine, `sn` movement-input routine and `ls.R()` jump routine. The
harness supplies flat-floor collision or a free medium and fixed input/state.
It bypasses world constructors with `Unsafe`, as does the existing swing probe.
The binary hash is checked before executing the trace.

`data/vanilla-movement.csv` contains 240 samples: 20 ticks each of free fall,
small-velocity coasting, walking, ice, sneaking, jumping, swimming/sinking in
water and lava, ladder falling and ladder sneaking. Rust compares all six
position/velocity components within 1e-9 per tick. This verifies those numeric
paths; it does not verify arbitrary collision geometry, currents, input latency
or the complete Java tick loop. Focused Rust fixtures cover currents/waterfalls,
dry bank escape, ladder climbing, web/soul sand callbacks, air and unloaded chunks.

Regenerate the numeric trace with the isolated JDK and original client:

```powershell
$jdk = '.local/retromcp/tools/jdk8/jdk8u504-b01/bin'
$jar = (Resolve-Path .local/retromcp/b1.7.3/jars/minecraft.jar).Path
& "$jdk/javac.exe" -cp $jar -d .local/retromcp/trace scripts/TraceVanillaMovement.java
$libraries = Get-ChildItem .local/retromcp/b1.7.3/libraries -Recurse -Filter *.jar
$classpath = (@('.local/retromcp/trace', $jar) + @($libraries.FullName)) -join ';'
& "$jdk/java.exe" -cp $classpath TraceVanillaMovement $jar |
    Set-Content -Encoding ascii .local/reference/vanilla-movement.csv
cargo test --locked -p oxide-client player::tests
```

Compare regenerated output with the committed fixture before replacing it.
Packet fixtures cover signed velocity framing, dimension bytes, sneak actions,
duplicate respawn requests, packet ordering and same/different-dimension resets.
GPU checks save `death-menu.png`, `respawning-menu.png` and `hud-air-bubbles.png`
under ignored `.local/screenshots/`.

The optional `vanilla_survival_death_and_respawn` test requires a **disposable**
original Beta server with `Oxide_Survival` opped so `/kill` works. It kills only
that test player, requests respawn, and checks health/spawn and resumed terrain
streaming. It does not exercise a valuable player/world.
On 4 November 2026 this passed on the original server in ignored
`.local/survival-test/` at port 25567. The harness keeps movement heartbeats
running and allows the server's spawn grace period before requesting death.

```powershell
$env:OXIDE_TEST_SERVER = '127.0.0.1:25567'
cargo test --locked -p oxide-client vanilla_survival_death_and_respawn -- --ignored --nocapture --test-threads=1
Remove-Item Env:OXIDE_TEST_SERVER
```

## Remaining parity work

Entity pushing, moving pistons, vehicles, death/hurt camera effects, the death
screen's original gradient/score/large heading, sleeping camera and local
survival simulation remain unfinished. Full live-server matrices for
environmental damage, armor, weapons, food, spawn protection and difficulty
remain necessary. The attached planning checklist is not evidence that these
entire areas have been verified.
