# Hydra cosmetics and classic walking

Reference: the supplied Hydra Java jar, SHA-256 `c802a4f55f431cb0ba0c2d684a78152eb96b4d705aab906a296eeba32ac5e6ef`.
Inspected using javap on 2026-11-12; listings and the reflection harness remain
in ignored `.local/hydra-appearance/`. No Java code, jar or textures were added
to the tracked tree.

## Lookup and fallback

The current SkinFix mod defaults to direct PNG endpoints:

- `https://micro.os-mc.net/cosmetics/skin/<username>`
- `https://micro.os-mc.net/cosmetics/cloak/<username>`

Older SkinFix classes also contain os-mc.net query-string endpoints; those are
not used. The current skin endpoint was checked live: Notch returned a PNG,
while absent usernames and a missing Notch cloak returned 404s.

Hydra skin and cloak lookups are independent. A usable Hydra skin overrides the
Mojang skin, while a usable Hydra cloak overrides the Mojang cape. Missing,
failed or invalid components retain the corresponding Mojang component. Public
Mojang username/session/texture APIs and their existing disk cache remain intact.
If no Mojang account exists, Hydra-only cosmetics can use the resource-pack
player skin for the otherwise missing base appearance.

Workers validate names, enforce one-MiB responses, eight-second HTTP deadlines,
PNG allocation/dimension limits, and no redirects. Mojang texture links retain
their strict texture-hash host check; Hydra URLs are fixed service paths. The
Mojang fallback runs in parallel with each worker's Hydra requests. Main-thread
rendering never waits for HTTP. Existing generation checks and slot limits apply.
The resolved result and classic flag have a separate one-hour cache namespace,
`cache/hydra-mojang-v5`; older combined results with incorrect default-skin
layout flags are bypassed without deleting the Mojang cache.
On service errors the current Mojang fallback can use its stale cache. Invalid
Hydra PNGs are discarded, and the base/resource-pack skin is the final fallback.
This final fallback uses the legacy limb layout even when the GPU atlas pads it
to a square, keeping both arms and legs visible during lookup failures.
Old misclassified fallback cache entries could turn the empty left limbs opaque
black when decoded again. The v4 namespace skips those entries in rebuilt clients.

Legacy, modern and high-resolution skin normalization is shared between providers.
Changed Hydra skins use standard-width arms because the endpoint has no slim
metadata; retaining a Mojang skin, or receiving an identical PNG from Hydra,
retains its slim model. Overrides reach remote players,
local third person, the inventory portrait and the first-person hand.

## Classic walk

The profile endpoint `https://micro.os-mc.net/profile_service/perks/of/<username>`
selects the custom walk only for the exact `classic_anim` perk. Perks are refreshed
when a player appearance loads, even when its combined skin cache is fresh. This
includes the local player's third-person and inventory models. Successful perk
results live separately in `cache/osm-perks`; failed requests retain the last
confirmed result, while a successful empty list revokes the animation. Without a
confirmed result the standard Beta gait applies. Turning off Show OSM Cosmetics skips the
lookup and animation. This is independent of cosmetic PNG ownership.

The model's walking behavior uses a phase of limbPhase/3*2, larger loose arm
swings, independent arm rolls, sinusoidal leg motion, head sway and vertical
body bounce. The head, body, overlays, armor and held items use the same pose.
Sneaking and riding retain the reference's conventional pose branch; the idle
arm overlay below the reference movement threshold uses its 1.25 multiplier.
Cloaks follow the classic body pivot offset. Existing cape tilt/cloth motion
remains approximate; full Java cloth physics is outside this change.

`data/hydra-walking.csv` records 48 executed model poses (288 body-part rows),
covering six limb phases, four movement amounts and two attack phases, at age
10 ticks, head yaw 20 degrees and pitch -10 degrees. The reflection harness
invokes the original private walk and idle-overlay methods on fresh model
instances and reads pivots/rotations; Rust compares every component within
2e-6. These numerical values are verified, without declaring full renderer parity.

Tests cover independent overrides, Mojang retention, Hydra-only cloaks/default
skins, invalid PNGs, cache metadata, numeric walking parity, and GPU standard
versus classic poses with cloak and armor. Live customized-account acceptance
is still a separate check.

Validation on 2026-11-12: 382 workspace tests passed; the final appearance and
walking suites passed after the slim-model safeguard. The live Hydra PNG test
passed. GPU checks passed 52/53, including the new classic/standard comparison;
its captures were visually inspected. The remaining failure is the existing
entity-camera retained/rebuilt mesh comparison. Formatting and strict Clippy
still report existing repository issues, with no new Clippy diagnostics.

Case-sensitive Hydra requests retain the server/launch username spelling; only
internal player identity keys are case-insensitive. Changing name casing starts
a new generation, and cache metadata checks the exact lookup name. Cache
subdirectories separate case variants even on case-insensitive Windows paths. The v3 cache
namespace bypasses incorrect v2 results without deleting the Mojang cache.
Cropped 22x17 cloaks (and integer-resolution multiples) are normalized to their
native 22x17 UV rectangle and padded transparently, not stretched across the
64x32 cape atlas. Live worker-to-renderer tests compare pixels against the
exact-case Hydra skin and cloak responses.

Fix validation: 384 workspace tests passed, followed by six focused appearance
tests and the live worker-to-GPU comparison using the exact-case LeowFlow skin
and cropped cloak. The rendered pixels matched direct API uploads. Existing
formatting and strict Clippy findings remain; no assets were added to the tree.

## Clearing the appearance cache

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

Cache-clear validation: 387 workspace tests passed. Final focused checks passed
all eight appearance tests and the menu-button test. The targeted GPU regression
passed, and the clearing/completed cache-clearing captures were visually checked.
Formatting and strict Clippy remain blocked by existing repository findings.
