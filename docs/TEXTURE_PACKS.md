# Texture packs

Open **Mods and Texture Packs** from the title, or **Escape > Texture Packs** (beside Options in the pause menu) while playing singleplayer or multiplayer. Selection applies immediately
and is saved. Done refreshes textures and returns to the calling screen; Escape
returns there too. The world and multiplayer connection stay open. Loaded terrain
is remeshed with the new biome colors; stale meshing jobs are invalidated.

Use **Open texture pack folder** to open `%LOCALAPPDATA%/OxideClient/texturepacks`
on Windows (`%APPDATA%` fallback), `~/.local/share/oxide-client/texturepacks`
on Linux, or the native application data directory on macOS. `OXIDE_HOME`
overrides the game-data root. Packs in the
configured installation's texturepacks directory are also listed. Oxide stores
its own selection and never writes the reference installation's options.

## Resources and selection

Only ZIP files are listed, ignoring extension case. Resources use exact,
case-sensitive archive paths at the root, without a containing folder. Missing
images fall back to the base installation/JAR and enabled jar mods. Every selection
starts from that base, so images from the previous pack cannot leak into another.
Empty packs are valid; unreadable ZIPs use base resources. Malformed replacement
images leave the current pack active and report an error.

The first two pack.txt lines supply descriptions, truncated to 34 UTF-16 units.
Windows uses its active ANSI code page as Java's default reader does. pack.png
supplies the thumbnail; missing thumbnails use the base gui/unknown_pack.png.
Default uses the installation's pack.png; absent optional icons use a generated
gray fallback. The 36-pixel scrolling rows, 32-pixel thumbnails, buttons and drag
scrollbar follow Beta. Oxide adds wheel scrolling, stable sorting and a one-second
folder scan, caching metadata by path, size and modification time.

Terrain, items, GUI, mobs/armor, particles, paintings, weather, sky, overlays and
biome maps reload on selection. HowManyItems' recipe viewer keeps the mod's own frame
art, which packs don't replace (see
[HowManyItems](HOWMANYITEMS_AND_SPC.md#using-it)). Sounds are independent. A pack's font/default.png
replaces the font in menus, chat, HUD and signs, including advance widths measured
from native-resolution alpha. This includes black and colored HD glyphs. Only
texels the font shader draws (alpha 26/255 and up) count, so faint fringes such as
PureBDCraft's keep vanilla widths and server-wrapped chat lines intact. Missing
fonts and Default restore the base image and widths. Font replacement intentionally
extends unmodified Beta's classpath-only font rule. Compass/watch source sprites
and the watch dial still come from the base classpath.

## Resolutions and parity scope

Terrain is a square 16-by-16 atlas, 256-4096 pixels per side. UI/item layers retain
HD detail; array layers share the largest loaded side with nearest scaling.
Held sprite side walls follow the native item/terrain tile dimensions, and Fancy
cloud side walls follow the native cloud texture dimensions. HD silhouettes thus
retain their thickness instead of leaving gaps between vanilla-sized slices.
Native dimensions survive partial overrides and array upscaling; switching back
to Default restores its slice density. Model thickness, cloud scale and Fast
cloud geometry retain their existing dimensions.
Mob/armor resources accept square or classic 2:1 sheets through 4096 pixels;
paintings and particles retain their own native GPU sizes. A 4096-pixel painting
sheet no longer fails the former 1024-pixel skin limit or forces every mob/armor
array layer to 4096 pixels.

Legacy MCPatcher `custom_water_still`, `custom_water_flowing`, `custom_lava_still`,
`custom_lava_flowing`, `custom_fire_n_s`, `custom_fire_e_w`, `custom_portal`,
`custom_terrain_N` and `custom_item_N` PNG strips are supported at the ZIP root or
under `anim/` (the latter wins). Strips contain square frames stacked vertically,
advance one frame per 20 Hz tick, loop, and scale to the destination tile size at
load time. Flowing textures fill all four atlas tiles. Explicit numbered tiles
override named animations. Pack animation overrides suppress procedural uploads
to those tiles, including compass/watch overrides. The Animations setting freezes
strips too. Selecting Default removes overrides; reselecting a pack resets its
strips to frame zero. Missing strips keep the existing procedural effects.

The supplied Sphax PureBDCraft ZIP has a 2048-pixel terrain/item atlas, 4096-pixel
paintings, 2048-pixel particles, and six strips (water still/flowing, lava still,
both fire faces, terrain tile 61). All are loaded through the normal pack picker.
Its 256-pixel animation frames are scaled to its 128-pixel atlas tiles. Unprovided
flowing lava and portal strips use procedural animation.

In-game selection, pack fonts, wheel scrolling and HD scaling are Oxide extensions.
CTM, random mobs, arbitrary `.properties` animation destinations/frame timings,
font/color property files (including the pack's `color.properties`) and modern
resource-pack formats are not implemented. Updated/deleted active files safely
reload/fall back; Java can retain stale images until another refresh.

## Reference and checks

Reference: original Beta 1.7.3 client SHA-1
43db9b498cb67058d2e12d394e6507722e71bb45 in the ignored
[RetroMCP workspace](RETROMCP_REFERENCE.md). Inspected sources include the four
texture-pack classes, pack GUI/list, GuiSlot, RenderEngine, FontRenderer,
TextureCompassFX, TextureWatchFX and color-map initialization.

Run scripts/Test-TexturePackParity.ps1 or `sh scripts/Test-TexturePackParity.sh`.
The wrappers accept -JavaHome / JAVA_HOME; otherwise the tracer finds a portable
JDK, Windows Adoptium JDK 8 or Java on PATH. The original pack classes execute
with inert render stubs and synthetic ZIPs. Results are checked against
data/vanilla-texture-packs.json: discovery, descriptions, thumbnails, exact/default
lookup, selection saves, cache identities and removed selections. All generated
reference sources, classes and images remain ignored under .local.

Rust tests cover loading, fallback, native glyph widths and caller navigation.
`renderer::tests::texture_packs::hd_sprite_and_cloud_side_walls` uses narrow synthetic alpha
stripes that coarse slices miss, checks the rendered side walls on the GPU and
checks Default restoration. The optional PureBDCraft test also captures its golden
shovel and Fancy clouds with coarse and native slice spacing for comparison.
GPU tests verify actual pack-font pixels, default restoration, retained world
geometry, HD detail and an overflowing scrolling list. Captures are under
.local/screenshots/texture-packs. These are focused synthetic checks, not exhaustive
side-by-side acceptance of every third-party pack. Previous checks identified
pre-existing repository formatting/Clippy failures and an entity camera-origin
GPU assertion that also fails on the starting checkout.

The in-game switching checks passed 403 workspace tests (79 ignored) and 55 GPU
tests, including retained geometry across pack reloads. The previously confirmed
entity camera-origin assertion is the only GPU failure. Existing repository
formatting/Clippy failures remain unchanged. The Options capture was visually
checked with the new texture-pack button over the loaded world.

### PureBDCraft acceptance

The ignored GPU test
`renderer::tests::texture_packs::purebdcraft_pack_round_trip`
uses the user-owned `Sphax PureBDCraft.zip` in the normal texturepacks folder.
Set `OXIDE_TEST_TEXTURE_PACK` for a different location. If absent, this optional
check reports a skip; no third-party pack assets are added to the repository.
It checks exact native painting/particle pixels, all six initial animation tiles,
advancing animation, Default restoration, reselection and the real picker.
Captures are saved to `.local/screenshots/texture-packs/purebdcraft-*.png`.

The supplied pack passed the native Vulkan GPU acceptance test, including the
Animations toggle, and the optimized client was rebuilt. A separate release
executable smoke check loaded the real ZIP through a saved selection, rendered
terrain plus 12 preview entities, and saved `purebdcraft-world.png`. Its isolated
`OXIDE_HOME` was under `.local/`; the user's options and saves were not changed. The full renderer run
also exposed the existing entity-camera and nametag/cloud assertions, reproduced
on the unchanged starting revision. The chat/shadow fixture now timestamps its
message after the earlier captures so a busy GPU cannot expire it before the
chat check; that focused check passes. Repository-wide formatting and strict
Clippy still report existing findings outside the added lines.

Final workspace validation: 420 tests passed, 83 ignored. PureBDCraft GPU and the
corrected chat/shadow GPU checks passed separately. `cargo build --locked
--release -p oxide-client` passed; `git diff --check` passed. Full formatting and
strict Clippy remain blocked by existing repository findings; strict Clippy
reported no diagnostics on added lines.

HD extrusion validation: 435 workspace tests passed (83 ignored), and the added
native-dimension/partial-override test passed separately. The thin-alpha side-wall
GPU regression and the real PureBDCraft golden-shovel/cloud captures passed on
Vulkan. The release client was rebuilt. The broader GPU run still reproduces the
existing entity camera-origin and missing-nametag-pixel assertions; formatting
and strict Clippy still report existing findings. Clippy reported no diagnostics
on changed lines.
