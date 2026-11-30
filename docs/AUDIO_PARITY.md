# Beta 1.7.3 audio verification

For the subsequent measured JOrbis decoding and OpenAL Soft 1.15.1 panning
corrections, see [legacy playback verification](AUDIO_PLAYBACK_PARITY.md).
For resource-pool filtering, variant selection and the executed dirt/log/leaf
event traces, see [block sound sequence verification](BLOCK_SOUND_SEQUENCE_PARITY.md).

The Windows resource-discovery fix alone did not supply missing gameplay sound
triggers. This pass compares those triggers with the local RetroMCP decompilation
and executes the remapped Java classes to extract the sound mappings.

## Reference and reproduction

The official client input has SHA-1
`43db9b498cb67058d2e12d394e6507722e71bb45`. The existing RetroMCP workspace is
`.local/retromcp/b1.7.3`. `scripts/TraceVanillaSounds.java` executes its remapped
`Block`, `StepSound`, `SoundPool` and supported `EntityLiving` subclasses and
writes numeric/string data to `data/beta-sounds.json`. No game classes or audio
assets are distributed with that data. The entity RNG is seeded for repeatable
extraction; live ambient sound choice is probabilistic.

```powershell
./scripts/Test-SoundParity.ps1
cargo test --locked --workspace --all-targets
$env:OXIDE_ASSETS = 'D:\Games\MultiMC\instances\Vanilla 173\.minecraft'
cargo test --locked -p oxide-client effects::tests -- --ignored --nocapture --test-threads=1
```

The oracle check requires JDK 8 and the existing RetroMCP workspace; use
`-JavaHome` when Java is installed elsewhere. The ignored tests require a
user-owned resource installation, and the playback test requires an output
device. On the development Windows machine, 231 clips resolved and decoded for
55 sound names. Playback also verified GUI click gain and music consumption by
the output device. Normal tests do not require audio hardware.

## Corrected behavior

| Path | Java evidence and resulting behavior |
| --- | --- |
| GUI buttons and sliders | `GuiScreen.mouseClicked` calls `playSoundFX("random.click",1,1)` before the action. Enabled controls click; disabled controls and empty space do not. `SoundManager.playSoundFX` uses quarter gain and no distance attenuation. |
| Walking | `Entity.moveEntity` accumulates `0.6 * horizontal distance`, plays at successive integer thresholds starting at 1, and suppresses accumulation while sneaking on the ground. It probes 0.2 blocks below the feet, handles fences, applies the snow-layer override, and suppresses liquid footsteps. Step gain is `volume * 0.15`. Oxide fixes the vanilla airborne backlog by setting the next threshold to `floor(walked) + 1` after a step; it never replays skipped thresholds on later ticks. |
| Hit / place / break | `PlayerControllerMP`, `ItemBlock`, `ItemReed` and effect 2001 use the extracted `StepSound` methods. Breaking stone uses `step.stone`, glass uses `random.glass`, and sand uses `step.gravel`. There is no blanket conversion to `dig.*`. Metal retains its 1.5 base pitch. Placement and breaking play on the local action rather than waiting for a server acknowledgment. |
| Special item placement | Beta's door, bed, sign, seed and redstone item classes do not emit the generic ItemBlock placement sound. They stay silent. |
| Flint and steel | The Beta item plays `fire.ignite` at the center of the empty adjacent block, at volume 1 and pitch 0.8–1.2. Oxide uses that same sound rule for native singleplayer and local multiplayer feedback. |
| Player water entry / landing | `Entity.onEntityUpdate` supplies velocity-scaled splash volume and randomized pitch; `EntityLiving.fall` supplies the block landing sound after a fall over three blocks. |
| Server effects | `RenderGlobal.func_28136_a` distinguishes 1000/1001 click pitches, 1002 bow, randomized door choice/pitch, fizz volume/pitch, records and block destruction. |
| Notes and pistons | `BlockNote.playBlock` uses instrument and semitone data from block-action packets; notes have volume 3 and pitch `2^((note-12)/12)`. `BlockPistonBase` supplies separate extension/retraction names and pitch ranges. |
| Entity status / pickup / explosion | `EntityLiving.handleHealthUpdate`, `NetClientHandler.handleCollect` and `Explosion` supply hurt/death, pop and explosion sounds. Explosion packets retain their position and preserve protocol framing. Creeper swell metadata starts its fuse sound. |
| Ambient sounds | `EntityLiving.livingSoundTime` and talk intervals drive supported mob calls. `BlockFire`, `BlockFluid` and `BlockPortal.randomDisplayTick` supply fire, flowing-water and portal sounds on fixed ticks, independently of particle settings. |
| Projectiles | Bow use requires an arrow; local snowball and egg use supplies the Java bow sound, volume and pitch formula. |
| Resource pool | `SoundPool.addSound` strips all trailing variant digits. Ogg and WAV variants beyond 1–4 are accepted. Missing groups report their Java name once per cached group. |
| Playback | Full clips play without the former three-second truncation. Linear distance gain uses `16 * max(1, volume)` and clamps source gain to 1. Paulscode's pitch clamp is 0.5–2. Records use the sound slider, a 64-block radius, and interrupt background music. Music uses the Java 0–600-second initial and 600–1200-second subsequent delay ranges. |

Regression tests exercise mappings, silent sneaking, footstep cadence, snow and
fence selection, sound-pool variants, packet sound triggers and explosion packet
framing. These checks verify the listed event paths and parameters. They are not
a claim of bit-identical OpenAL output: directional mixing, moving-source
attenuation, rain/thunder and all projectile/fishing collision callbacks still
need separate parity work. Java's independently seeded random streams also do
not produce a reproducible audible sequence across two client launches.
