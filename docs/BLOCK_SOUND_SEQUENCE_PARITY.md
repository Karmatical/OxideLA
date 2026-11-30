# Dirt, log and leaf sound selection and timing

The latest audit found differences in resource registration and event timing,
even though the block-to-sound mappings themselves already matched Beta.

## Corrected behavior

- **Resource pool:** Beta `Minecraft.installResource` registers effects from
  `newsound/` and `sound/`. It ignores `sound3/` and `sounds/`. Rust previously
  combined all four folders. In the local installation this mixed later gravel,
  wood and grass recordings into the Beta variants, including six later wood
  and grass variants. A resource tree containing Beta folders now uses only
  those folders. Standalone alternate packs remain supported as a fallback.
- **Variant choice:** `SoundPool.getRandomSoundFromSoundPool` uses its own
  `java.util.Random.nextInt(poolSize)`. Rust now does the same, independently
  of music timing. Java chooses variants randomly; there is no fixed ascending
  playback cycle. A seeded trace verifies the same 24 choices for each of the
  gravel, wood and grass pools, including registration order and duplicates.
- **First mining hit:** `Minecraft` invokes `clickBlock` and
  `sendBlockRemoving` in the initial input tick. Rust previously waited until
  the following tick for the first hit. The first hit and progress increment
  now occur in that initial tick. Continuing hits occur every four ticks.
- **Short taps:** mouse-down now processes a fresh attack immediately, and
  mouse-up cancels it immediately. A press and release between redraws can no
  longer disappear before the fixed-tick controller sees it. Held mining
  continues at 20 Hz; repeated presses during an existing mining action do
  not add progress ticks.
- **Break order:** server effect 2001 now queues its sound as the packet is
  handled, alongside note, entity and other effect sounds. Previously its sound
  was deferred to the particle-effect pass, moving it behind later packets.
  Sound no longer depends on whether a particle selection shape is available.
  The later particle pass does not replay the sound.

The expected groups are `step.gravel` for dirt, `step.wood` for logs, and
`step.grass` for leaves. Mining hits use volume 0.25 / pitch 0.5 for these
blocks; breaking uses volume 1 / pitch 0.8. Shears break leaves immediately,
with a break sound and no preceding mining-hit sound, as in Java.

## Executed Java evidence

`scripts/TraceVanillaBlockAudio.java` runs RetroMCP's remapped original
`Minecraft.installResource`, `SoundPool`, `PlayerControllerMP`, and
`RenderGlobal` classes. It verifies the input client SHA-1
`43db9b498cb67058d2e12d394e6507722e71bb45`. Test doubles capture output and
isolate world/network/particle side effects; the original controller and
sound methods execute unchanged.

`data/vanilla-block-audio.json` contains resource-pool traces and twelve mining
scenarios: dirt, logs and leaves with bare hands, diamond shovel, diamond axe
and shears. Rust checks each event's tick, order, name, volume and pitch.
For example, bare-hand dirt hits at ticks 0, 4, 8 and 12, then breaks at tick 14;
diamond-axe logs hit at ticks 0 and 4, then break at tick 7. Tick zero is the
initial input tick.

```powershell
./scripts/Test-SoundParity.ps1
cargo test --locked --workspace --all-targets
$env:OXIDE_ASSETS = 'D:/Folders/MultiMC/instances/Vanilla 173/.minecraft'
cargo test --locked -p oxide-client effects::tests::sound_catalog_decodes -- --ignored --nocapture
```

Validation: 237 normal tests passed; the original Java oracle reproduced;
144 local clips resolved and decoded for all 55 audited sound names after
excluding later resource folders; Windows output-device playback passed.
Seeded traces establish repeatable selection parity, while separate Java and
Rust launches naturally use different random seeds. These checks do not claim
bit-identical final device output; see [playback scope](AUDIO_PLAYBACK_PARITY.md).
