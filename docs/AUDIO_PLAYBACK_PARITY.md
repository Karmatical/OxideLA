# Legacy Ogg decoding and Windows panning

This pass measures playback components against the local Java installation,
instead of inferring compatibility from whether an Ogg file can be decoded.

## References

- RetroMCP Beta `SoundManager`, `EntityLiving.handleHealthUpdate`, and
  `World.playSoundAtEntity` supply sound selection, randomized hurt pitch,
  source position, volume and distance behavior.
- The launcher's original `codecjorbis-20101023.jar` executes the Ogg oracle.
  SHA-256: `6c4b4e50e608763564afa1bde2d25ece9dd715e7c9129540faa1faded4896506`.
  RetroMCP currently substitutes a 2023 codec, so that replacement is not used
  as the decoder reference.
- LWJGL's bundled 64-bit OpenAL DLL identifies itself as
  `1.1 ALSOFT 1.15.1`. SHA-256:
  `9261b66010a845ddef9f61d5e4266fe2f08a53f3605da002e9e8f8d202bbdc5e`.
  Its loopback extension measures output without an audio device. The checked-in
  numerical oracle contains 79 positions, including front, rear, side, elevated,
  vertical and coincident sources. Rust also tests these at five listener yaws.

Relevant upstream implementations:
[OpenAL Soft 1.15.1 panning](https://github.com/kcat/openal-soft/blob/openal-soft-1.15.1/Alc/panning.c)
and [mono source gains](https://github.com/kcat/openal-soft/blob/openal-soft-1.15.1/Alc/ALu.c).
Only measured numeric results are checked in; no Java classes, DLLs or Minecraft
audio assets are bundled.

## Changes and evidence

`legacy_vorbis.rs` uses Lewton's float synthesis with JOrbis's signed 16-bit PCM
conversion: multiply by 32767 in double precision, truncate toward zero, and
clamp. A packet of lookahead applies the final absolute sample count when an
earlier audio page established a granule position. Single-page sounds retain
JOrbis's packet padding. There is no fixed duration cutoff. Effects cache this
PCM; music and records stream through the same decoder.

On the local `newsound` directory, all **283 clips / 18,380,686 samples** have
the same decoded length as the executed 2010 JOrbis codec. Every PCM value is
within one signed 16-bit unit. Before this change, 11 clips had extra samples,
including flowing water, lava, and one hurt-flesh variant. The directory also
contains later-version resources; this count describes the tested files, not
the number of Beta sound events implemented.

The specific Beta player `random.hurt` clip has **43,188 mono samples at
44,100 Hz** in both decoders before and after this change. Its original Rust
PCM already closely matched Java. These measurements do not demonstrate a
JOrbis cutoff for that clip, and that reported audible difference remains
unconfirmed. Hurt pitch remains randomized by Beta's formula.

`spatial_audio.rs` now uses OpenAL 1.15.1's default stereo azimuth power
interpolation and vertical ambient floor. The old x-coordinate panner gave
different intermediate-angle and elevated-source gains. Measured gains agree
within 0.0005. Stereo sound buffers retain their existing channels, as OpenAL
does, instead of being averaged to mono. Mono records use the same panner.

The client still outputs through Rodio/CPAL. These results establish decoded
PCM and default stereo source-gain parity; they do not establish bit-identical
final device output. OpenAL resampling, gain ramps, source allocation, clipping,
HRTF and surround configurations have not been reproduced or exhaustively
compared. A wholesale OpenAL backend replacement was not required for these
confirmed corrections.

## Reproduction

With a user-owned legacy resource directory, original launcher libraries, Python,
JDK 8, and the existing RetroMCP workspace:

```powershell
./scripts/Test-LegacyAudioPlayback.ps1 `
  -OggRoot 'D:/Folders/MultiMC/instances/Vanilla 173/.minecraft/resources/newsound' `
  -JavaLibraries 'D:/Folders/MultiMC/libraries'
cargo test --locked --workspace --all-targets
```

Use `-JavaHome` for another JDK 8 location, or `-OpenALDll` to select a local
64-bit 1.15.1 DLL. The script refuses another OpenAL version, decodes the local
Ogg files with Java, checks every Rust PCM sample and length, regenerates the
native panning measurements, and runs the Rust panning regressions. Generated
PCM stays in ignored `.local/audio-investigation`; it is not redistributed.
