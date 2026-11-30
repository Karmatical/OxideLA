# Player appearances

Hydra skin/cloak overrides and the `classic_anim` walk were added from the
supplied Java jar reference. See [Hydra appearance parity](HYDRA_APPEARANCE.md).

Multiplayer player names come from the protocol 14 named-player spawn packet.
Oxide resolves valid Minecraft names through the public Mojang username API,
then reads the UUID's session profile for SKIN and optional CAPE textures.
Downloads accept only HTTPS textures.minecraft.net texture hashes; legacy HTTP
texture links returned by Mojang are upgraded to HTTPS. No account credentials
or access tokens are required or stored. These public lookups do not authenticate
the player or enable online-mode login; offline servers can supply arbitrary names.

Two background workers handle HTTP, decoding, and disk cache access. Each may
run one parallel Mojang fallback task while looking up Hydra cosmetics. Requests
have eight-second deadlines and one-MiB response limits; PNG decoding is bounded.
The client data directory's `cache/mojang` retains Mojang appearances for an hour and
provides stale textures when the service is unavailable. A missing profile or
failed skin lookup keeps the bundled default player appearance. Missing or failed
capes do not prevent skins from loading. Mojang-only failures retry on player re-entry; a valid combined fallback is
cached for up to an hour.
Up to 64 distinct active names have texture slots; additional players use the default.
Generation checks discard downloads for players that left or slots that were reused.
The combined Hydra/Mojang result uses a separate `cache/hydra-mojang-v5`
namespace (also one hour), bypassing older combined results with incorrect default
skin layout flags while retaining the Mojang cache.
Hydra skin and cloak PNGs override each component independently; absent, invalid
or failed Hydra components use the Mojang component. Hydra-only players can use
the bundled/resource-pack skin when there is no Mojang profile.

The bundled/resource-pack `mob/char.png` fallback always uses the legacy limb
layout. Its square GPU atlas includes padding, not separate modern left limbs;
classifying that padding as a modern skin made the left arm and leg invisible
when both providers failed. This also applies to higher-resolution resource packs.
Reloading an affected old cache entry made those empty limbs opaque black during
PNG normalization. The current cache bypasses these entries; run a rebuilt client to
use the new namespace, since an already-running executable keeps its original code.
Valid Mojang skins, including modern/slim models, still load when Hydra is unavailable.

Legacy 64x32 skins, modern 64x64 skins, slim arms, and transparent outer layers
are supported. Higher-resolution textures with the same proportions are reduced
to their 64-pixel layout. The local hand and inventory portrait use the downloaded
skin too. The inventory portrait and third-person player share the world renderer's
modern left limbs, slim arms and transparent outer layers. The first-person hand
uses the matching arm width and skin UVs. The portrait turns its body and head toward the
cursor using Beta's original `GuiInventory` transforms. See [camera and inventory
verification](CAMERA_AND_INVENTORY.md).

Remote players have camera-facing usernames above their heads. Ordinary labels
have a 64-block range, a faint pass through walls, and a bright depth-tested pass.
Sneaking labels have a 32-block range and are faint and depth-tested. Invisible
players and the local player have no label. F1 hides labels along with the HUD.
The depth-tested glyph pass writes depth for both normal and sneaking names,
so later clouds behind a name cannot paint over its letters. Backgrounds and
the ordinary through-wall pass do not write depth; transparent font texels
leave holes. Clouds in front of a name still blend over it.

The local RetroMCP Beta 1.7.3 reference's `RenderPlayer` and `ModelBiped` were used
for cape box dimensions, texture layout, resting rotation, sneaking tilt, label
scale, heights, distances, and depth behavior. Cape gait animation is approximate;
the original chasing-position cloth motion is not implemented. Modern skin
layers and slim arms extend Beta's original model support.

Validation includes bounded input/PNG/cache tests, label visibility rules, an
opt-in live Mojang lookup, and a GPU test covering downloaded texture layers,
cape visibility, nameplate glyphs, and wall occlusion. GPU review captures are
written under `.local/screenshots/players`.
The `nameplates_keep_depth_against_clouds` GPU regression checks normal and
sneaking glyphs against nearer and farther clouds in Fast and Fancy modes,
including background/font holes. The test uses digits from the preview font
so it can run without an installed font. Its captures go under
`.local/screenshots/nameplate-clouds`. The depth-mask behavior was checked in
the local vanilla Beta Java `RenderLiving.renderLivingLabel` and
`RenderPlayer.renderName` sources.

The service-failure regression covers rectangular and square-padded defaults,
including higher resolutions. A GPU test compares the resolved fallback against
the complete default player pixel for pixel from the front and back, both before
and after fresh/stale disk-cache reloads, without contacting either service.
Its captures are in `.local/screenshots/skin-fallback`.

```powershell
cargo test --locked -p oxide-client
cargo test --locked -p oxide-client live_mojang_skin_lookup -- --ignored
cargo test --locked -p oxide-client downloaded_players_render -- --ignored
cargo test --locked -p oxide-client offline_services_render_default_player -- --ignored
```

Hydra `classic_anim` profile perks select the loose-arm walking animation for
both local and remote players. Players without the perk keep Beta's normal gait.
Perks refresh independently of cached skin/cape results on appearance load, so a
cached `classic: false` cannot suppress a newly enabled local perk. Successful
results are retained separately in `cache/osm-perks` for service outages; cache
clearing also removes these saved perk results.
The inventory portrait, held equipment, armor and modern skin overlays use the
same pose. The local first-person skin override is applied through the existing
hand texture remapping. Mojang's model metadata identifies Alex skins. For Hydra
PNGs, both unused arm strips must be transparent in a modern skin before slim
arms are inferred. Fully opaque overrides use wide arms unless they match a
Mojang slim skin. Older resolved caches are rebuilt with model detection.

Case-sensitive Hydra requests retain the server/launch username spelling; only
internal player identity keys are case-insensitive. Changing name casing starts
a new generation, and cache metadata checks the exact lookup name. The v4 cache
namespace bypasses incorrect v2/v3 results without deleting the Mojang cache.
Cropped 22x17 cloaks (and integer-resolution multiples) are normalized to their
native 22x17 UV rectangle and padded transparently, not stretched across the
64x32 cape atlas. Live worker-to-renderer tests compare pixels against the
exact-case Hydra skin and cloak responses.

## Clearing the appearance cache

Multiplayer Settings offers **Show OSM Cosmetics** (ON by default). Turning it
off skips Hydra skin, cloak and profile-perk requests and bypasses combined Hydra
cache entries. Mojang skins/capes and the default fallback remain available.
Switching either way reloads active appearances without deleting disk caches;
generation checks reject old replies. The setting persists across restarts.

Options > Multiplayer Settings > Clear Skin/Cloak Cache removes both Mojang and Hydra
skin/cloak disk caches, including the legacy combined cache, and reloads currently
loaded players. The button displays progress, is disabled while clearing, and
shows success or an error. No restart is required. Cached skins normally expire
after an hour, but do not periodically refresh for players who remain loaded.

Deletion runs on a background thread. A cache epoch and disk lock prevent old
queued/in-flight downloads from repopulating cleared files; completed old replies
cannot replace newly loaded appearances. Active GPU appearance references are
invalidated on success, while generation counters continue increasing. Fresh
textures load asynchronously, so default skins may appear briefly. Saves,
settings, server icons and unrelated caches are left in place. Linked or
unexpected cache directories are rejected rather than followed.
