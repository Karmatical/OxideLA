# Chat, pickup audio, entity shadows, and lever breaking

Implemented against Beta 1.7.3 on 5 November 2026. Source evidence comes from
RetroMCP's original `EntityRenderer`, `GuiIngame`, `Render`, `RenderManager`,
`NetClientHandler`, `BlockLever`, and `PlayerControllerMP`. The original client
JAR used for numeric checks has SHA-1
`43db9b498cb67058d2e12d394e6507722e71bb45`.

## Drawing order

The frame draws the world and first-person hand/item, then the hotbar and HUD,
then chat, then the active menu/container and its carried stack. Chat remains
visible behind in-world menus, including pause and options, and receives their
background dimming. Inventory geometry is now separate from the HUD so it
cannot be covered by messages. The existing combined mesh methods remain for
renderer fixtures and HUD preparation.

The closed-chat alpha follows GuiIngame's 200-tick lifetime, squared fade over
the final 20 ticks, integer text alpha, and halved integer background alpha.
Open chat retains full text opacity and its expanded message list.

## Pickup sound

The existing event already used the original `random.pop`, volume 0.2 and
`((nextFloat - nextFloat) * 0.7 + 1) * 2` pitch. Paulscode clamps pitch to
0.5–2.0; that behavior is preserved.

The playback fault was below the event layer. Rodio's initially empty sink
queue advertises mono/44100 until it starts a source, and sink speed updates
happen lazily. A mixer can therefore cache the wrong format at the start of a
short effect. Its short control spans also restart fractional resampling.

Effects now cache decoded PCM, set pitch on the source, resample continuously
to the device format before the sink, and prime the queue before attaching it
to the mixer. Priming retains the first sample. Positional stereo also reports
its pending right-channel sample in the span length. Settings and listener
updates continue controlling active effects.

## Entity shadows

`entity_shadows.rs` reproduces Render's block projection, including:

- Renderer-specific radius and opacity, including item opacity 0.75, spider
  radius 1, giant radius 3, and the original fixed slime radius 0.25.
- Entity vertical search offset, including the changing slime height and
  remote-player/object overrides.
- Fancy graphics gating, squared-distance fade to zero at 16 blocks, light
  level greater than 3, and the original brightness multiplier.
- `renderAsNormalBlock` eligibility, which includes glass and leaves but
  excludes slabs, stairs, farmland, fences, and liquids.
- Full-block quad positions, reversed/clamped UVs, packed byte alpha, and
  1/64-block depth separation. Shadows test depth, blend with the world,
  receive fog, and do not write depth.

The original user-owned `misc/shadow.png` is loaded as a dedicated texture
layer. The asset-free preview supplies an approximate fallback mask, as it does
for the other missing game textures. Original texture packs remain necessary
for original artwork.

Distance fading uses the viewer's position independently of the displaced
third-person camera. Geometry is rebased in double precision before GPU float
conversion. Invisible entities and transient pickup-flight effects do not
produce detached shadows. Local third-person shadows use normalized feet
coordinates instead of reproducing the original local player's eye-position
search mismatch. The upper surface lookup tolerates 1e-7 blocks of numerical
round-off, so the camera eye/feet conversion cannot hide a grounded shadow by
placing its feet infinitesimally below a block boundary. The shadow plane,
opacity formula and player collision remain unchanged. A regression exercises
actual player-eye/camera/feet conversion at several heights, jumping and landing,
and excludes surfaces genuinely above the feet. The GPU shadow check also
compares grounded, jumping and landed local-player images with shadows on/off.

## Levers

`BlockLever.onBlockClicked` toggles power when the server handles the initial
dig packet. The controller formerly cancelled mining when that metadata update
arrived, repeatedly restarting the break. Break strength and completion timing
are unchanged.

Doors, trapdoors and buttons have the same `onBlockClicked` toggle, and redstone
ore lights up. `PlayerControllerMP.sendBlockRemoving` compares only the position
and reads the block id every tick, so the controller now does the same: no
update to the targeted block's id or metadata cancels mining. Moving the target
to another block or releasing attack still cancels; a change of tool does not.

## Verification

- 208 regular Rust tests passed.
- `TraceVanillaShadows.java` executes the checksum-verified original JAR. It
  exports renderer properties, normal-block eligibility, and 36 original
  `renderShadowOnBlock` captures using actual packed Tessellator vertices.
  Rust compares position, UV, and alpha against every capture.
- Controller regression checks cover every lever, button, trapdoor and wooden
  door (both halves) orientation, plus redstone ore, through the server's click
  update and a later change back during a held attack.
- Offline audio checks compare the first 2,000 mixed output samples with
  direct continuous resampling at four pitches, including clamp boundaries.
- The local legacy resource check decoded 141 clips for 55 Java sound names.
- The GPU regression passed on NVIDIA Vulkan. It checks visible ground
  shadow blending and exact inventory pixel equality with chat crossing the
  panel. Captures are under `.local/screenshots/chat-shadows/`.

```bash
cargo test --locked -p oxide-client
cargo test --locked -p oxide-client chat_layers_and_shadows_render -- --ignored --nocapture --test-threads=1
cargo test --locked -p oxide-client sound_catalog_decodes -- --ignored --nocapture --test-threads=1
```

To regenerate the numeric fixture, compile `scripts/ExportBetaReference.java`
and `scripts/TraceVanillaShadows.java` together with the reference workspace's
ASM library. Run `TraceVanillaShadows` with the original client and reference
libraries on the classpath, passing the original client JAR, Tiny mappings,
and `data/vanilla-shadows.json` as its three arguments. Java 11 or later is
required by the export helper. No game classes, source, audio, or textures are
included in the numeric fixture.

These are behavior, numeric, waveform, and native GPU regression checks; they
are not a claim of complete frame-for-frame equivalence with the Java client
across every scene or audio backend.
