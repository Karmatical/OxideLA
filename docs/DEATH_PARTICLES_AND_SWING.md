# Death, damage, debris and swing restart parity

Implemented 5 November 2026 against the local RetroMCP Beta 1.7.3 sources and
original client SHA-1 `43db9b498cb67058d2e12d394e6507722e71bb45`.

## Changes

- Status 3 starts a living-entity death animation instead of immediately deleting
  the model. Fixed ticks retain it through deathTime 20, then remove it on tick
  21 and emit one burst of 20 `explode` sprites. An early destroy packet does not
  truncate an already-started visual death. Ordinary despawns produce no burst.
  Repeated death status does not restart the sequence. World resets clear queues.
- `RenderLiving.rotateCorpse` supplies the interpolated square-root rotation:
  `sqrt((deathTime + partial - 1) / 20 * 1.6)`, clamped to one, multiplied by
  90 degrees. Spiders use 180 degrees. Squid overrides omit this generic roll;
  full squid swimming/orientation parity remains separate work.
- Status 2 starts ten hurt ticks. During hurt/death, textured, lit model and
  armour fragments are composited with lit untextured red at alpha 0.4, matching
  `RenderLiving`'s blend rather than multiplying the texture by `(1,.3,.3)`.
  Texture alpha/depth visibility remain intact; held equipment and capes are
  excluded from the body flash. The shader uses a mode flag, decoded before
  texture selection, and applies the blend before distance fog.
- Death sprites use EntityExplodeFX's scale, bright grey range, lifetime formula,
  upward acceleration, 0.9F drag, ground drag and animated eight-sprite row.
  The bounded, fixed-tick particle system draws them relative to the camera and
  clears unloaded/dimension-changed particles. Random trajectories reproduce the
  reference distributions; they are not synchronized with Java's random seeds.
- Block debris now uses the same camera-relative particle system instead of
  frame-based approximate feedback geometry. `EffectRenderer` supplies a 4x4x4
  destroy grid or one face-hit particle; `EntityDiggingFX` supplies metadata-aware
  `getBlockTextureFromSideAndMetadata(0, meta)`, random quarter-tile UV patches,
  0.6 colour multiplication, smaller hit particles and the 0.1-block face offset.
  Grass's side-0 item texture is sprite 3 and has no biome tint: it is not the
  geometric bottom-face dirt texture or the green top-face texture. Leaves and
  tall grass use vegetation colours. Material gravity comes from the original
  numeric registry. Particle motion uses 20 Hz gravity, collision, 0.98F drag and
  ground friction. Server effect 2001 retains its metadata byte. Placement no
  longer emits a spurious digging fragment.
- FirstPerson uses the existing original-bytecode-verified Swing state. Every
  accepted swing sets its counter to -1, including clicks in the first half of
  a swing; the former halfway guard has been removed. Previous/current progress
  interpolation wraps across restarts, producing Beta's apparent cancellation.
  The swing lasts eight ticks. Held-repeat animation requests occur every five ticks.
- Each frame copies the selected inventory stack to the local player's hand
  slot. Both third-person cameras therefore use the shared animated held-item
  renderer. Existing separate local armour rendering is retained without adding
  a second armour copy. Empty slots clear the held item immediately.

## Evidence

`TraceVanillaDeath.java` executes original living-entity update bytecode with a
controlled environment and records 21 hurt/death/removal/particle-count ticks.
It also executes the original living/spider corpse rotation methods with GL
rotation calls intercepted by `TraceVanillaCombatCamera.Capture`, yielding 210
rotation samples. The helper's new capture support does not change game logic.

`TraceVanillaDebris.java` executes original EntityFX tick bytecode with controlled
movement against air/a flat floor, yielding 50 position/velocity records.
`TraceVanillaBlockParticleProperties.java` extracts all 256 particle-gravity slots.
Both generators check the original JAR hash. Tests verify spawn grids, hit offsets,
UV patch width, material textures, lifetime/scale ranges and particle expiration.

FirstPerson is checked against all 156 records in `data/vanilla-swing.csv`,
including mid-swing restarts and five-tick repeats. Rapid first-half re-clicks are
also tested at 30/60/144 FPS. Death timing is tested at these
frame rates, including duplicate status and early destroy packets.

GPU checks on the RX 6900 XT:

- `mob_death_and_damage_render`: passed on DX12 and Vulkan;
  verifies the blend numerically with a controlled skin, then captures the
  original textured hurt/death pose and final particle burst.
- `beta_block_fragments_render`: passed on DX12; captures stone, grass, glass,
  red wool, logs and pine fragments with the normal alpha/depth pipeline.
- `interaction_feedback_and_container_render`: passed on DX12 after moving
  debris out of the selection/crack feedback batch.
- `local_third_person_selected_items_render`: passed on DX12 for front/rear
  views, blocks, swords, bows, apples, slot replacement and empty-hand clearing.

Captures are under `.local/screenshots/mob-death`, `block-particles` and
`local-held-items`. These are regression captures, not full Java screenshots.
The final regular suite passed 146 tests. Clippy completed with existing warnings
in other code; changed Rust sections were formatted and `git diff --check` passed.

```powershell
$jdk = 'C:/Program Files/Eclipse Adoptium/jdk-8.0.432.6-hotspot/bin'
$jar = '.local/retromcp/b1.7.3/jars/minecraft.jar'
$asm = (rg --files .local/retromcp/b1.7.3/libraries -g 'asm-9*.jar' -g 'asm-tree-9*.jar') -join ';'
& "$jdk/javac.exe" -cp "$asm;$jar" -d .local/retromcp/trace scripts/TraceVanillaCombatCamera.java scripts/TraceVanillaDeath.java scripts/TraceVanillaDebris.java scripts/TraceVanillaBlockParticleProperties.java
& "$jdk/java.exe" -cp ".local/retromcp/trace;$jar;$asm" TraceVanillaDeath $jar .local/retromcp/b1.7.3/libraries .local/retromcp/b1.7.3/conf/mappings.tiny .local/death-ticks.csv .local/death-rotation.csv
& "$jdk/java.exe" -cp ".local/retromcp/trace;$jar" TraceVanillaDebris $jar .local/debris.csv
& "$jdk/java.exe" -cp ".local/retromcp/trace;$jar" TraceVanillaBlockParticleProperties $jar .local/block-particle-gravity.json
cargo test --locked -p oxide-client
cargo test --locked -p oxide-client mob_death_and_damage_render -- --ignored --nocapture --test-threads=1
cargo test --locked -p oxide-client beta_block_fragments_render -- --ignored --nocapture --test-threads=1
cargo test --locked -p oxide-client local_third_person_selected_items_render -- --ignored --nocapture --test-threads=1
```

Compare regenerated numeric files with the committed `data/vanilla-*` fixtures
before updating them. Sources, assets, generated workspaces and binaries stay local.
Full environment/random-seed equivalence, Java screenshot comparisons, remaining
mob special poses, and first-person hand geometry/equip/lighting/input-edge
acceptance remain open. No health, damage or loot is locally decided by this work.

The optimized output for this combined change is
`.local/animation-build/release/oxide-client.exe`; the normal release executable
was locked during preceding work. Use
`cargo build --release --locked -p oxide-client --target-dir .local/animation-build`.
