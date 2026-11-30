# Breaking overlays, grass icons, chat colours, and shadow verification

Checked against the local RetroMCP Beta 1.7.3 sources on 5 November 2026:
`RenderGlobal.drawBlockBreaking`, `RenderBlocks.renderBlockUsingTexture`,
`PlayerControllerMP`, `FontRenderer`, and `Render`.

Breaking now redraws captured special-block geometry, including connected fence
rails and powered/unpowered levers, with the selected crack texture. Ordinary
block faces crop their UVs to the actual block bounds. Selection outlines retain
their own geometry. The crack pass uses Java's destination-colour/source-colour
blend, alpha test with global alpha 0.5, disabled vertex colours, and polygon
offset (positive for this renderer's reversed depth). It no longer inflates the
selection box, avoiding overlap and angle-dependent texture interference.
The ten crack stages interpolate between controller ticks, independently of dig
packet timing. Special-block UVs are rebased from atlas coordinates to the crack
tile. This reuses the normal-model captures; it is not a separately executed Java
override-texture capture for every special renderer.

Standing and wall signs receive cracks on their actual board and stick models.
This is an intentional extension: Java's RenderBlocks dispatcher does not render
the sign tile-entity model during its block-breaking pass. Each sign face uses a
full crack tile; sign text remains a separate draw.

Grass side-overlay tint now matches the green top tint in both GUI icons and
held cubes. Base dirt shading remains independent of the tinted overlay.
World grass still receives its biome tint through the terrain lighting path.

Font formatting now matches all sixteen Java colours and their sixteen shadow
display lists. Gold (`&6` after server conversion to section-sign formatting) is
RGB `FFAA00`. Its original shadow is `2A2A00`; Java only applies the extra red to
the foreground list. Shadow channels use integer division, and invalid format
codes select white as in FontRenderer.

The pre-existing shadow implementation passed both the executed-Java numeric
fixture and an expanded GPU regression with actual player, zombie, cow, and
spider models present. No further shadow-rendering defect was reproduced in
these scenes. Fancy graphics, distance, light level, and eligible receiving
blocks retain Java's gating; Fast graphics disables entity shadows.

Verification:

- 212 regular tests pass.
- GPU checks pass on AMD Radeon RX 6900 XT / DirectX 12:
  `breaking_models_render_from_all_angles` (five models, eight angles),
  `chat_layers_and_shadows_render`, and
  `interaction_feedback_and_container_render`.
- Regression tests cover ten stages, model geometry, connected fences, lever
  power states, sign orientations, grass icon/held tint, all 32 font colours,
  and stage transitions between mining ticks.
- Local captures are in `.local/screenshots/breaking-parity/` and
  `.local/screenshots/chat-shadows/`. Chest/lever and player-shadow captures were
  visually inspected. These checks do not establish full frame-for-frame parity
  for every renderer, texture pack, coordinate, or graphics backend.

Run the GPU checks explicitly with `cargo test --locked -p oxide-client TEST_NAME
-- --ignored --nocapture --test-threads=1`. The release executable is rebuilt with
`cargo build --release --locked -p oxide-client`.
