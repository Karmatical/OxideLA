# Vehicle, sign, instrument and block parity fixes

Reference: original Beta 1.7.3 client SHA-1
`43db9b498cb67058d2e12d394e6507722e71bb45`, protocol 14, and the local
RetroMCP source names. Game classes and audio are not distributed.

- Mounted players follow the interpolated vehicle seat and send horizontal motion
  using packet 13's `-999` Y/stance sentinel. Ordinary absolute player positions
  must not be sent while riding. Detach and vehicle removal clear the mount and
  place the player above the vehicle. Boats include their yaw-dependent seat offset.
- Newly placed signs open their editor after the server confirms the sign block.
  Four lines, 15 characters per line, Up/Down/Enter navigation, Backspace, Done
  and Escape are supported. Closing sends packet 130 and updates local sign text.
  Existing signs remain read-only, as in Beta. Rejected placements do not open an editor.
- Compass and clock update the shared item texture, including the HUD, hand and
  dropped items, at 20 Hz. The compass uses the server's spawn-point packet, not
  the player's login position. Both use the original damped angular motion and
  spin in the Nether. The clock samples `misc/dial.png` through its original mask.
- Explosion packet 60 retains strength and signed relative block records, removes
  those blocks, relights/invalidates chunks, and emits the explode/smoke pair for
  each record. Primed TNT emits smoke, flashes every five ticks and expands with
  the original fourth-power curve during its last ten ticks. Fuse length is not
  transmitted in protocol 14; newly received TNT starts the vanilla client fuse
  of 80 ticks. The server owns damage, knockback and authoritative TNT position.
- Soul sand renders as a full cube; the vanilla 7/8 collision surface and slowdown
  remain independent of its appearance. Tall-grass planes are 0.9 blocks wide.
  Leaves retain the reference's full-block bounds, checked in a regression test.
- Held levers and redstone torches use their extruded sprite rather than a cube.
  Fences use the dedicated two-post/two-rail inventory model in first and third
  person, independent of world connections.
- Piston extensions collide with the head and shaft. Shafts are centered in all
  six directions; Beta's malformed north/west shaft bounds are deliberately not
  reproduced. Stationary-player tests cover all four horizontal shafts for 100 ticks.
- Chests select front/back texture halves using neighbors on either horizontal
  axis, including across chunk boundaries; solid neighbors select the facing.
- Existing Java-extracted sound mappings, pitch, volume and trigger tests remain
  in force. Positional effects now have equal-power stereo panning and update
  distance gain and camera orientation throughout playback. GUI clicks remain
  unpositioned. Original Ogg resources must be installed locally; missing clips
  cannot be reproduced by texture assets alone. See `AUDIO_PARITY.md`.

## Verification

`cargo test --locked --workspace --all-targets` covers packet framing, sign
serialization, mounted movement sentinels, explosion world changes, mount
removal, piston support, chest halves and foliage geometry.

`TraceVanillaInstruments.java` executes the hash-checked original client with
seeded angular states. `data/vanilla-instruments.json` contains numeric output
for eight compass and eight clock states. The Rust test compares all 1,024
RGBA bytes for every sample, including the preserved clock frame.

```bash
mkdir -p .local/instrument-oracle
javac -d .local/instrument-oracle scripts/BakeVanillaBlockModels.java scripts/TraceVanillaInstruments.java
java -cp .local/instrument-oracle TraceVanillaInstruments /path/to/original-client.jar /path/to/libraries /path/to/mappings.tiny data/vanilla-instruments.json
cargo test --locked -p oxide-client every_instrument_pixel
cargo test --locked -p oxide-client requested_feature_parity_captures -- --ignored --nocapture
```

The GPU check writes review images to `.local/screenshots/requested-parity/`.
The ignored `vanilla_vehicle_riding_motion` test requires an isolated vanilla
server running a copy of the `vehicles` regression fixture. Set `OXIDE_VEHICLE_KIND=10` for the cart or `1` for the boat, with the
fixture player placed near the chosen vehicle. The check mounts, sends riding
motion, verifies boat movement and dismounts. A stationary unpowered cart stays
stationary in vanilla; it needs a push, slope or powered rail.
These checks establish the named properties; they are not a claim that every
possible vehicle/server interaction or every audible mix has been compared.

## Checks run on 2026-11-05

- 201 non-interactive tests passed, including the 16-state original-Java pixel oracle.
- Fresh isolated vanilla servers passed cart mount/dismount, boat steering/dismount,
  and placement of a new sign followed by a server-echoed four-line text update.
  The sign fixture started with an inventory sign to avoid depending on `/give`
  drop collection. No existing server world was used for these tests.
- GPU captures passed on Vulkan, including held items, sign UI, block bounds,
  explosions and TNT flash/scale states. Local Ogg decoding/playback passed.
- The optimized client build succeeded.
- Strict repository-wide formatting and Clippy checks encounter existing issues
  in settings, statistics, chunk streaming and older rendering/tests. Clippy
  passes with those existing lint categories allowed; no global formatting
  rewrite or unrelated lint cleanup is included here.
