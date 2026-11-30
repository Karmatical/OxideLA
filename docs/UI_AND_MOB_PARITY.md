# Inventory, menus, camera, F3 and mob parity

Targets Minecraft Beta 1.7.3. The local Java reference was checked against
RenderItem, RenderBlocks, GuiContainer, GuiSlider, GuiIngame, ModelSlime,
RenderSlime, ModelSquid, RenderSquid and the two entities' animation updates.

- Hotbar, inventory and carried stacks share right-aligned counts and durability
  overlays. Slot hover uses the vanilla translucent white square and includes
  the one-pixel hit border.
- Flat block items use their side-2 icon, including levers and redstone torches.
  Pistons reset inventory orientation and select their normal/sticky top cap.
  Slabs, cactus, stairs, fences, pressure plates, buttons, snow, cake and
  trapdoors use their inventory geometry and cropped texture coordinates.
- Game menus, chat and containers preserve the first-person hand under the UI;
  title screens and their options do not show it. Third person and F1 still
  control hand visibility.
- Right-click picks up half a stack or places one item. Rapid clicks wait for
  protocol-14 transaction acceptance instead of disappearing. Rejection cancels
  queued placements and retains authoritative server corrections.
- Modern drag distribution is an explicitly requested extension to Beta:
  with a carried stack, press and drag across slots, then release. Left drag
  adds an equal share to each eligible slot; right drag adds one per slot.
  Full, incompatible and output slots are excluded. Remaining items stay on
  the cursor. Ordinary right-click packets perform placements sequentially;
  high-latency servers therefore complete a large drag gradually.
- R no longer resets the player/camera. It remains available for custom bindings.
- Sneaking lowers the eye by Beta's 0.08 blocks (`ySize` 0.2 scaled by 0.4 in
  `moveEntity`) for both the rendered camera and the block/entity pick ray, so
  the crosshair and the targeted face agree. Outgoing feet coordinates are unchanged. The outer head skin follows the head's crouching pivot;
  this deliberately corrects Beta's detached headwear pivot.
- Music, Sound and Sensitivity use draggable sliders, including dragging outside
  the track, endpoint clamping, immediate application and saving on release.
- F3 uses Beta's five status lines, separate XYZ/facing lines, right-aligned
  memory text and a 512-frame graph in physical pixels. The first line names the
  joined server's version (Alpha 1.2.6 or Beta 1.1_02) in place of Beta 1.7.3. The Renderer line shows
  the graphics backend in use, including when Auto selects it. The next two
  lines show the CPU model and the active GPU. F3 shows the CPU architecture if
  the OS does not report a model. Unsupported occlusion and hidden counters
  report zero. Native resident
  and allocated process memory replace Java heap use; the denominator is physical
  RAM. Linux uses procfs; Windows uses process/system memory APIs. Windows requires
  an on-device check. The graph's CPU segment measures this client's update work.
- Slimes have the original core, eyes, mouth, alpha shell and size/squish scaling.
  Landing/takeoff are inferred from received motion and terrain support, since
  the server does not transmit the Java squish fields.
- Squids use the original body, eight radial tentacle pivots, local tentacle
  rotations, swimming pulse and body transforms. Animation runs at 20 Hz with
  interpolation. The per-entity pulse rate is seeded locally; Java random state
  and exact server-side swim animation phase are not sent over protocol 14.

## Verification

```bash
cargo test --locked --workspace --all-targets
cargo test --locked -p oxide-client requested_vanilla_ui_and_mob_regressions -- --ignored --nocapture --test-threads=1
OXIDE_TEST_SERVER=127.0.0.1:25566 cargo test --locked -p oxide-client vanilla_chat_drop_crafting_and_armor -- --ignored --nocapture --test-threads=1
```

The GPU check writes `.local/screenshots/vanilla-parity/` images of inventory
icons/counts/highlight, chat, pause, sliders, F3, slime and squid animation frames.
It checks that modal screens retain hand geometry, the slime samples its skin,
and squid frames change. The isolated vanilla-server check exercises both drag
buttons, item conservation, crafting, right-click placement, armor, chat and drops.

Whole-workspace `cargo fmt --check` and strict Clippy also fail on the unchanged
baseline. Baseline Clippy and this change produce the same 19 diagnostics in the
test target (18 in the normal target), including existing settings formatting,
unused test helpers and items after test modules. New code was formatted and
introduces no additional Clippy diagnostics.
