# Poses, camera overlays, transparency, and FOV

Implemented and checked on 6 November 2026 against the local RetroMCP Beta 1.7.3
`ModelBiped`, `RenderLiving`, `RenderPlayer`, `RenderSpider`, `RenderSquid`,
`EntityPlayer`, `EntityRenderer`, `ItemRenderer`, `World`, and `GuiSleepMP`.

## Player and entity poses

Mount attachments reach local and remote biped models, including their armor and
equipment. Mounted players bend and spread their legs and lower their arms using
the original ModelBiped angles. Remote riders follow their vehicle between
position packets; local and remote seating use the same boat, minecart, and
living-vehicle offsets. Removing a vehicle clears its rider attachment.

Sleep packets position remote players at the bed and activate the sleeping model
transform. Bed direction controls translation and rotation for both the body and
equipment. RenderPlayer's 0.2-block sleeping eye-offset subtraction is retained.
The local player's own body is not drawn while sleeping: Java passes it to the
entity renderer, but its 0.2-block sleeping box lies below the bed camera's view
and fails the frustum check. The bed camera sits 0.175 lower than where the
player is laid, where the sleeper's box comes to rest on the bed.
Sleeping-model lighting and remote nameplate height use the sleeping state.

The existing generic death roll, spider's 180-degree maximum, and squid's own
orientation without the generic roll remain active. The shared player/armor
frame now carries the appropriate sleeping or death transform. Existing original
Java death-rotation fixtures continue passing.

## Camera and bed controls

The sleeping camera uses the bed's direction and the original camera translations,
independently of the standing mouse-look angles. First-person rendering also
includes EntityRenderer's 0.1-block camera translation, which puts the camera 0.1 behind
the eye. These render-only
changes leave the underlying movement/picking aim intact.

The sleep screen shows a **Leave Bed** button at the original bottom-center
position and permits chat. Clicking the button or pressing Escape sends protocol
14 entity action 3. Sleep ends when the server sends the wake animation; the
client does not prematurely clear the sleeping state on the button press.

Java does not automatically change the selected perspective inside a block.
Rust retains that behavior: third-person camera rays clip against terrain, and
first-person mode uses the opaque-block overlay. There is no new automatic F5
switch or arbitrary distance-based local-player hiding rule.

## Environmental overlays

First-person water uses the existing embedded `misc/water.png`, with repeated
UVs offset by yaw/pitch, entity brightness, and half opacity. Opaque-block
coverage uses the original eight eye probes and fallback texture selection.
The block overlay preserves ItemRenderer's unusual atlas UV calculation and its
unblended dark texture result. Opaque-normal eligibility is exported from the
original material and render-type methods: spawners qualify; leaves, glass, and
ice do not.

Environmental overlays draw after the hand/fire and before HUD, chat, and menus,
and are suppressed in third person and while sleeping. Water also uses the
original exponential fog density and color. GUI hiding does not suppress the new
water/inside-block overlays.

## Transparent terrain and clouds

Ice preserves texture alpha and shares the sorted translucent batch with water.
Glass remains in the depth-writing cutout pass: transparent holes show surfaces
behind it while its visible pixels occlude them.

World ordering follows EntityRenderer: opaque/cutout terrain, entities and their
labels, particles, underwater selection/breaking feedback, translucent terrain,
above-water feedback, weather, then clouds. Fancy translucent terrain uses a
color-masked depth pass followed by its blended color pass. Fast terrain blends
in sorted order with depth writes. Fancy clouds use their depth/color passes;
Fast clouds use one color pass. These prevent late clouds painting over nearer
water or ice. Triangle sorting is the native renderer's implementation rather
than Java's chunk display-list traversal.
Depth-tested nametag glyphs also write depth before clouds, while their
backgrounds and through-wall pass leave depth unchanged. This keeps distant
clouds behind nearer letters without blocking clouds through font holes.

## FOV slider

Options has the saved world **FOV** slider. Options > Video Settings has the
separate **Playermodel FOV** slider. Both range from 30 to 110 degrees,
both defaulting to 70. At 110, the world slider reads `FOV: Quake Pro`. FOV controls the world and sky; Arm FOV controls the
first-person arm and held item. Underwater subtracts 10 degrees from both and
death applies the original FOV multiplier to both. These sliders are client
extensions; Beta 1.7.3 itself has a fixed normal 70-degree FOV. Older option
files without `hand_fov` receive the default 70-degree arm FOV.

## Camera zoom

Hold **Left Ctrl** during gameplay to magnify the view. While holding it,
scroll up to zoom in and down to zoom out in 1× steps from 2× to 10×.
Zoom takes priority over hotbar and flight-speed scrolling. The selected
magnification starts at 10× and is remembered until the client closes.
Releasing the key, opening a menu, or losing mouse capture returns to the
normal view. Rebind **Zoom** in **Options > Controls**.

**Options > Video Settings > Smooth Zoom** eases mouse-driven camera turning
over time at any frame cap. Zoom uses one quarter of the normal mouse
sensitivity and hides the first-person hand and block highlights while
magnified.

The hold behavior and projection scaling were checked against the local
Hydra Java sources at commit `9c1a795`. Zoom scales the world and sky
projections around the center, preserving the configured FOV, depth range,
and targeting rules.

## Verification

- 224 regular Rust tests pass.
- `TraceVanillaPoses.java` executes the SHA-1 checked original client through the
  existing headless GL capture adapter. `data/vanilla-poses.json` records four
  sleeping-camera matrices, four sleeping-model root transforms, 42 mounted
  bones, and 44 opaque-normal block IDs. Rust compares against those values.
- Six GPU regressions passed on AMD Radeon RX 6900 XT / DirectX 12:
  `transparent_surfaces_and_overlays`,
  `riding_sleeping_death_and_fov_review`, `clouds_and_stars_render`,
  `water_and_culling_match_reference`,
  `mob_death_and_damage_render`, and
  `third_person_and_cursor_skin_render`.
- Pixel assertions cover ice alpha, distinct Fast/Fancy overlapping water/ice
  results, clouds behind ice and through glass holes, environmental overlays
  below the HUD, and changes to projection across the FOV range. Pose, bed
  camera/button, and FOV-menu captures were visually inspected under
  `.local/screenshots/pose-environment/`.

These checks validate the specified paths, not complete frame-for-frame Java
equivalence across all scenes or full mount/bed gameplay mechanics. No new live
server or multiplayer latency benchmark was run for this rendering change.
