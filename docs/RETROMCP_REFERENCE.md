# Isolated source-level reference

Prepared on 4 November 2026 under ignored `.local/retromcp/`. The Vanilla 173
MultiMC installation and upstream source checkouts were not modified.

## Workspace and toolchain

- Workspace: `.local/retromcp/b1.7.3/`.
- [RetroMCP CLI v1.2](https://github.com/MCPHackers/RetroMCP-Java/releases/tag/v1.2),
  SHA-256 `707ffc3f84d7f4a0840a2cabbdc09c51d872dc360b9586e65dadc923fd935e7e`.
- Portable [Temurin JDK 8u504-b01](https://github.com/adoptium/temurin8-binaries/releases/tag/jdk8u504-b01),
  Windows x64 HotSpot ZIP SHA-256
  `ea43d46ede95b51e44a12c66711706cddc762e0a766c54bccea18954e902b2aa`.
- Java lives under `.local/retromcp/tools/jdk8/jdk8u504-b01/`; global Java/PATH
  settings were not changed. Artifact URLs and hashes are in ignored
  `.local/retromcp/toolchain.json`.
- `setup` selected `b1.7.3`; `decompile client` completed successfully. The
  workspace contains client/server JARs, but only the client was decompiled.
- The client JAR matches the vanilla SHA-1
  `43db9b498cb67058d2e12d394e6507722e71bb45`.
- Mapped sources are in `minecraft/src_original/net/minecraft/src/`; generated
  project sources are in `minecraft/src/`. Mappings are in `conf/mappings.tiny`.

```powershell
& .\scripts\Run-RetroMCP.ps1 -Task help
# Regenerates the workspace's generated client sources:
& .\scripts\Run-RetroMCP.ps1 -Task decompile -TaskArguments client
```

Use `src_original` and original bytecode as the evidence source. Generated
sources, downloaded resources, tools, and game binaries remain outside Git.

## Walking sway findings

The requested correction concerns walking sway, not clicking/attacking.
`Entity.moveEntity` accumulates horizontal distance multiplied by 0.6;
`EntityRenderer.setupViewBobbing` multiplies that distance by PI before taking
sine/cosine. Rust previously used five radians per block, approximately 2.65
times the reference frequency. It now uses 0.6 * PI, or one lateral cycle per
10/3 blocks. Strength smoothing and the remaining view-bob transforms are still
approximations; this fix matches the walking cadence rather than claiming full
camera/hand visual parity. The attack defaults from the pulled commit remain.

## Separate attack-swing findings

The reference is Beta 1.7.3, not a later release's swing implementation:

- `EntityPlayer.swingItem` sets the counter to -1 and marks swinging active,
  including when called again during a swing. There is no halfway guard here.
- `EntityPlayer.updatePlayerActionState` increments the counter each tick,
  resets at 8, and derives current progress by division by 8. The initial
  -1 produces a zero-progress tick before the progression advances.
- `EntityLiving.onEntityUpdate` saves the preceding progress.
- `EntityLiving.getSwingProgress` interpolates previous/current progress and
  adds 1 to a negative difference at rollover/restart.
- `Minecraft.runTick` repeats held clicks after five ticks; a miss sets a
  ten-tick left-click cooldown. This is separate from the eight-tick animation.
- `ItemRenderer` consumes the interpolated progress. The nominal progression
  is eight 50 ms ticks (400 ms), with tick-phase/render interpolation latency;
  a continuous 400 ms wall-clock tween is not the same state machine.

These attack findings were investigated before the user clarified that the
problem was walking sway. The experimental attack-state changes were removed;
the pulled commit's attack presets and defaults are retained. The trace remains
available for future attack parity work. Full hand geometry/lighting and complete
combat input parity still need broader comparisons.

## Original-bytecode differential check

`scripts/TraceVanillaSwing.java` validates the original JAR hash, allocates an
uninitialized player without running game/world constructors, and directly
executes the original `gs.J`, `gs.f_`, and `ls.d(float)` methods. It bypasses the
local-player override of the tick method to isolate the original player swing
routine. Only the previous-progress snapshot is supplied by the harness.

The trace covers single swings, mid-swing restarts, and five-tick restarts at
four interpolation fractions, producing 156 records in `data/vanilla-swing.csv`.
The swing state in `swing.rs` matches these records. Remote player models, local
third-person models and the first-person hand all use the eight-tick timing.
The additional combat/camera oracle executes original biped, camera and mouse
methods; see [current evidence](COMBAT_CAMERA_PARITY.md).

```powershell
$jdk = '.local/retromcp/tools/jdk8/jdk8u504-b01/bin'
& "$jdk/javac.exe" -d .local/retromcp/trace scripts/TraceVanillaSwing.java
& "$jdk/java.exe" -cp .local/retromcp/trace TraceVanillaSwing `
    .local/retromcp/b1.7.3/jars/minecraft.jar `
    .local/retromcp/b1.7.3/libraries |
    Set-Content -Encoding ascii .local/reference/vanilla-swing.csv
cargo test --locked -p oxide-client first_person::tests
```

Compare regenerated output with the committed trace before updating a fixture.
The trace is animation-state evidence, not proof of complete renderer parity.

## Drop and piston reference workspace restoration (5 November 2026)

The generated `.local/retromcp` directory was absent from the X: checkout.
RetroMCP CLI v1.2 was downloaded again and its documented SHA-256 verified;
`setup` selected b1.7.3 and `decompile client` completed. This run used the
existing Temurin 8u432-b06 installation under `C:/Program Files/Eclipse Adoptium`.
No global Java settings or upstream tool sources were changed. The wrapper now
accepts `-Java` and falls back to an installed Adoptium JDK 8 if its old portable
Java location is absent. Drop/piston source and original-bytecode checks are
recorded in [DROP_AND_PISTON_SIMULATION.md](DROP_AND_PISTON_SIMULATION.md).

## Current swing and particle implementation (5 November 2026)

The earlier statement that the first-person hand uses a separate continuous
swing no longer applies: it now uses the verified restartable Swing state.
Death and block-debris numeric oracles were added using the same local original
JAR and RetroMCP workspace. See
[DEATH_PARTICLES_AND_SWING.md](DEATH_PARTICLES_AND_SWING.md).
