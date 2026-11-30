# Player swings and F5 camera parity

The later [first-person arm swing verification](ARM_SWING_PARITY.md) supersedes
the default-preset and first-person pose/equip limitations described below.

Protocol 18 animation kind 1 now starts a remote player's model swing. Previously
the packet was decoded but discarded. Local attack/use swings also start the
local model, so the animation appears in either third-person view. The biped
uses Beta's torso twist, moving shoulder pivots, eased right-arm attack, head-pitch
adjustment and idle motion. Modern outer layers and local armor share those poses.
Animation kind 2 applies the existing remote hurt presentation.

Remote swings use Beta's eight-tick state machine, including the initial -1
counter, restart behavior and wrapped previous/current interpolation. Local model
swings also use eight ticks and follow the first-person animation cadence.
Melee packet repetition and server-authoritative damage remain separate from
the visual animation.

## Camera corrections

The normal world FOV is now 70 degrees, replacing 65; underwater FOV is 60.
The near plane is 0.05 blocks. Mouse look matches Beta's default sensitivity
of 0.15 degrees per mouse count, replacing 0.0025 radians, and pitch reaches
the original +/-90-degree limit. Explicit view rotations avoid a singularity
when looking straight up or down. Sky unprojection includes camera rotations
without walking translation, preventing sky parallax as the player walks.

World camera walking motion now follows `EntityRenderer.setupViewBobbing`:
20 Hz walking-distance accumulation, smoothed horizontal velocity amplitude,
vertical-velocity pitch and render interpolation. It applies in both F5 views.
The local model renders at the same interpolated player position as the camera;
it no longer interpolates that position a second time and trails by another tick.

The four-block rear offset and eight obstruction probes remain. Probe directions
now use Beta's MathHelper lookup table. Front third person remains a requested
extension: original Beta only toggles first/rear views. Its front view uses the
same collision logic with the camera direction reversed.

## Original-bytecode evidence

`scripts/TraceVanillaCombatCamera.java` verifies the original client SHA-1
`43db9b498cb67058d2e12d394e6507722e71bb45`. It runs original `ModelBiped`,
`EntityRenderer` camera/bobbing/FOV and entity mouse-look methods without a window.
Only GL matrix calls, clear-world ray requests, underwater status and the cloud
query are intercepted. The camera ray callback records endpoints and returns
no hit; it does not validate the original world's block ray-tracing routine.

- `data/vanilla-combat-models.csv`: 294 bone rotations and pivots across seven
  swing fractions, standing/sneaking, walking/idle and three head pitches.
  Rust tests compare two rendered face normals and each cuboid center, within
  3e-6, against the original model values.
- `data/vanilla-swing.csv`: 156 original samples covering single swings,
  mid-swing restarts, five-tick restarts and four interpolation fractions.
- `data/vanilla-camera.json`: 16 clear rear-camera transforms and their 128
  probe rays, five walking-bob matrices, three mouse/pitch-limit samples and
  normal/underwater FOV. Transform tolerance is 3e-6; probe tolerance is 0.0006
  blocks, allowing for float angle conversion and a MathHelper table entry.
  Bob matrices match within 1e-6.

Additional tests cover incoming animation dispatch, unknown/own IDs, unrelated
animation kinds, local swing timing at 30/60/144 render FPS, direct local model
positioning, front/rear collision corners and liquid transparency. GPU captures
verify remote swings and armored local swings from both F5 views, comparing each
attack with a nonswinging model of the same age. Related skin/cape, inventory
and distant layered-model regressions also pass. Captures are under
`.local/screenshots/combat-camera/`.

```powershell
$jdk = '.local/retromcp/tools/jdk8/jdk8u504-b01/bin'
$asmJars = (rg --files .local/retromcp/b1.7.3/libraries -g 'asm-9*.jar' -g 'asm-tree-9*.jar') -join ';'
& "$jdk/javac.exe" -cp $asmJars -d .local/retromcp/trace scripts/TraceVanillaCombatCamera.java
& "$jdk/java.exe" -cp ".local/retromcp/trace;$asmJars" TraceVanillaCombatCamera `
    .local/retromcp/b1.7.3/jars/minecraft.jar .local/retromcp/b1.7.3/libraries `
    .local/retromcp/b1.7.3/conf/mappings.tiny `
    .local/reference/combat-models.csv .local/reference/camera.json
cargo test --locked --workspace --all-targets
cargo test --locked -p oxide-client player_swings_render -- --ignored --nocapture --test-threads=1
```

Full gameplay screenshot equivalence remains open. Held equipment, riding/death
and remaining mob attack poses, hurt/death camera effects, sleeping camera,
inside-block view switching/overlays, configurable mouse sensitivity/inversion,
and the optional smooth-camera mode are not covered by this verification.
The first-person hand retains its existing geometry and animation implementation.

## First-person swing restart correction (5 November 2026)

FirstPerson now consumes the same verified tick state as the player model.
Every accepted swing restarts the counter at -1, including rapid re-clicks before
halfway; previous/current interpolation wraps across a restart as Java does.
All 156 original swing samples match through the first-person input path.
Held animation repeats are five ticks apart. Hand geometry and remaining first-person pose/equip/lighting verification
are still separate work. See [current combined evidence](DEATH_PARTICLES_AND_SWING.md).
