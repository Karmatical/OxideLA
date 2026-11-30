# Lava, furnace GUI and activation/hurt sounds

The reference is the existing RetroMCP Beta 1.7.3 workspace and the official
client with SHA-1 `43db9b498cb67058d2e12d394e6507722e71bb45`.
`TraceVanillaLavaFurnace.java` executes the remapped Java methods and exports
numeric results to `data/vanilla-lava-furnace.json`. No game classes or textures
are included in that export.

## Lava

Lava previously used a solid orange material and full cubes. It now uses the
original `TextureLavaFX` and `TextureLavaFlowFX` cellular update formulas, colour
curve, sine offsets, in-loop heat updates and flowing-texture scroll. Both
animations update at 20 Hz. Tile 237 holds still lava; flowing tile 238 is
repeated across tiles 238/239/254/255, as in `RenderEngine`.

Texture output is checked byte-for-byte against eight executed Java states,
including flowing scroll offsets. Random impulses use a local Java RNG; live
patterns are not expected to share the same random sequence as another client.
Pixels scale to higher-resolution atlases and follow the Animations setting.

Lava now uses the fluid surface heights and flow direction instead of full
cubes. Neighbouring lava faces are hidden, flowing top UVs wrap across the
repeated tile, and lava remains in the opaque depth-writing pass. Its lighting
retains lava's emission and the original face-direction shading.

## Door, trapdoor and hurt sounds

`BlockDoor` and `BlockTrapDoor` call effect 1003 locally on both activation and
the initial left click. Those local calls were missing: the old client only
handled the server effect packet, which the server can exclude for the acting
player. Upper-half wooden door clicks now target the lower half; manual iron
door clicks remain silent. Server/redstone effect 1003 handling is retained.

Beta's `RenderGlobal` randomly chooses `random.door_open` or `random.door_close`
and uses pitch 0.9–1.0; it does not select the clip from the open bit. This
behavior is preserved. Java callbacks are executed for wooden doors, iron doors
and trapdoors, with both mouse paths and four metadata values.

Entity status packets 2 and 3 already played remote mob/player sounds, but the
local player was skipped because it is absent from the remote entity map. The
same Java sound rule now handles the player's own entity ID and position.
Executed `EntityLiving.handleHealthUpdate` checks verify the sound, volume and
pitch. Health synchronization alone does not emit a second hurt sound, and
animation packet 18 retains Java's silent hurt-animation behavior.

## Furnace

The GUI now draws the original furnace texture sprites rather than solid-colour
placeholder progress bars. It uses integer cooking/burning progress, the
200-tick denominator fallback, the original flame crop and the arrow's extra
pixel. The input/fuel/output slots use Java's Y coordinates 17/53/35; icons and
mouse hit targets share these positions. The title is the vanilla `Furnace`.

The fuel whitelist was also incorrect: Beta uses an unrestricted `Slot` for
both input and fuel, and only the output `SlotFurnace` rejects placement. The
server decides whether a fuel item burns. Shift-click now follows
`ContainerFurnace`: player storage transfers to the hotbar and vice versa;
input/fuel transfers start at player storage, while output transfers in reverse
order. Slot acceptance and five transfer scenarios are compared with executed
Java container results. Window progress packets are checked for the correct
window ID and property routing.

## Verification

```powershell
./scripts/Test-LavaFurnaceParity.ps1
cargo test --locked --workspace --all-targets
cargo test --locked -p oxide-client renderer::tests::blocks::lava_and_furnace_render -- --ignored --nocapture --test-threads=1
```

The Java oracle requires JDK 8 and the local RetroMCP workspace. The normal
suite passes 181 tests. The dedicated Windows / DirectX 12 GPU regression
captures still and flowing lava at two animation times and the furnace at idle,
half progress and nearly complete. Images are saved under
`.local/screenshots/lava-furnace` and were inspected for texture sampling,
progress sprites, text, slot alignment and transparency.
