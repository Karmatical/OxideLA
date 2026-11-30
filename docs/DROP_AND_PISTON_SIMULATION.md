# Client drop and piston simulation

Implemented 5 November 2026. The reference is the original Beta 1.7.3 client,
SHA-1 `43db9b498cb67058d2e12d394e6507722e71bb45`, decompiled with the
checksum-verified RetroMCP v1.2 CLI. The tool checkout remains in
`upstream/RetroMCP-Java`; generated sources are ignored under
`.local/retromcp/b1.7.3/minecraft/src_original/net/minecraft/src`.

## Behavior

`EntityItem.onUpdate`, `EntityFallingSand.onUpdate`, `Entity.moveEntity`,
`NetClientHandler`, `BlockPistonBase.playBlock`, `TileEntityPiston` and
`TileEntityRendererPiston` supplied the source-level reference.

- Packet 21 now retains signed spawn velocity divided by 128. Packet 23 retains
  optional velocity divided by 8000; remote packet 28 velocity reaches the entity.
- Dropped block stacks and flat items use 20 Hz gravity, drag, static/moving-block
  collision, ground/ice friction, water currents, lava kicks and solid-block escape.
  The float constants are widened to doubles in the same order as Java.
  Collision cancels the blocked velocity before the on-ground multiplier; Beta's
  `motionY *= -0.5` consequently does not produce an extra visual bounce off a floor.
- Drops retain render interpolation, bobbing/rotation, stack-count copies and
  per-entity phase variation. Block-stack copy offsets rotate with the stack.
  Initial phases use a deterministic ID hash; Java uses unsynchronized randomness,
  so exact phases are not a cross-client parity guarantee.
- Sand/gravel use 0.98F-wide centered bounds, gravity and drag. Spawn clears an
  overlapping matching source block; collision landing hides the entity while
  the server supplies the final block/removal. Simulation waits for loaded chunks.
- Item/sand position corrections snap to the server target, rather than using
  living entities' three-tick interpolation; velocity persists until corrected.
- Packet 54 now dispatches piston block events. Extension reconstructs up to 12
  pushed blocks and their metadata; sticky retraction pulls eligible blocks.
  Numeric block mobility/container properties were extracted from the original JAR.
  Moving blocks use two half-block ticks, previous/current render interpolation,
  and third-tick restoration. Both piston rod lengths are original Java captures.
  Moving collision shapes are available to the player and drops.
- Block replacement, region replacement, unload and dimension reset discard the
  affected moving states. Server updates take precedence over reconstruction.
  The transient moving-block ID is excluded from static chunk geometry; its mesh
  is drawn in the camera-relative dynamic world pass.

Pickup, stack changes and entity removals remain server-controlled. The client
does not invent dropped entities from mining or run local sand/redstone ticks.

## Evidence and reproduction

`TraceVanillaDrops.java` executes the original item/sand tick methods with a
controlled flat-floor movement adapter. The item base environmental tick and
solid-block escape are isolated out of this oracle. Its 115 records cover item
flight, stone/ice friction and sand flight/landing. This verifies motion equations
and operation order, rather than the complete Java collision implementation.

`TraceVanillaPistons.java` executes original piston tile ticks and interpolation
methods with empty entity queries. Its 180 records cover all six directions,
extension/retraction and five partial ticks at each of three tick states.
`TraceVanillaPistonProperties.java` extracts all 256 mobility/container slots.
`BakeVanillaBlockModels.java` has an optional `piston-heads` mode capturing 32
metadata/rod combinations into 25 distinct numeric meshes.

```powershell
$java = 'C:/Program Files/Eclipse Adoptium/jdk-8.0.432.6-hotspot/bin'
$jar = '.local/retromcp/b1.7.3/jars/minecraft.jar'
$trace = '.local/retromcp/trace'
& "$java/javac.exe" -cp $jar -d $trace scripts/TraceVanillaDrops.java scripts/TraceVanillaPistons.java scripts/TraceVanillaPistonProperties.java scripts/BakeVanillaBlockModels.java
& "$java/java.exe" -cp "$trace;$jar" TraceVanillaDrops $jar | Set-Content -Encoding ascii .local/reference-drops.csv
& "$java/java.exe" -cp "$trace;$jar" TraceVanillaPistons $jar | Set-Content -Encoding ascii .local/reference-pistons.csv
& "$java/java.exe" -cp "$trace;$jar" TraceVanillaPistonProperties $jar .local/reference-piston-properties.json
& "$java/java.exe" -cp $trace BakeVanillaBlockModels $jar .local/retromcp/b1.7.3/libraries .local/retromcp/b1.7.3/conf/mappings.tiny .local/reference-piston-heads.json piston-heads
cargo test --locked -p oxide-client
cargo test --locked -p oxide-client drops_and_piston_motion_render -- --ignored --nocapture --test-threads=1
```

Compare regenerated fixtures to the committed files in `data/` before replacing
them. All generators check the original JAR hash. Java sources/assets stay local.

The Rust integration checks cover 30/60/144 FPS, packet stream alignment and
signed velocities, server corrections, six piston directions, sticky/ordinary
retraction, metadata, 12/13-block limits, immovable/container blocks and unload.
The Vulkan check renders five motion frames to
`.local/screenshots/drop-simulation/frame-*.png`, asserts changing pixels and
uses the ordinary GPU path. It is not a Java screenshot comparison.

Validation on 5 November: 133 regular tests and the dedicated Vulkan test passed
on an AMD Radeon RX 6900 XT. The optimized build and a 25-chunk snapshot smoke
test passed. Clippy completed with existing warnings in other code; repository-wide
`cargo fmt --check` still reports pre-existing formatting debt. New modules and
changed sections were formatted, and `git diff --check` passed.

The existing `target/release/oxide-client.exe` was locked by Windows, so the
tested updated executable is `.local/drop-build/release/oxide-client.exe`, built
with `cargo build --release --locked -p oxide-client --target-dir .local/drop-build`.

## Remaining scope

Full Java environmental collision/current/randomness verification, item tints and
special inventory models, pickup flights/delay/despawn rules, local sand placement
and redstone scheduling remain open. Piston entity pushing/crushing and complete
rapid-event ordering need further implementation/verification; moving collision
alone is not the full pushing behavior. Pushed special-block neighbor geometry
and AO lighting exceptions also need broader visual checks. Vanilla-server live
acceptance and full Java screenshot parity have not been established by these tests.
