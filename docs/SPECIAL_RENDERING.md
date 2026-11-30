# Special blocks, objects and ambient effects

Implemented on 4 November 2026 against the original Beta 1.7.3 client in the
[isolated RetroMCP workspace](RETROMCP_REFERENCE.md). All exporters verify client
SHA-1 `43db9b498cb67058d2e12d394e6507722e71bb45`. No Java classes or installation
textures are distributed. The existing block exporter and numeric fixture were
preserved locally before being extended.

## Blocks

Visible models no longer inherit selection/collision boxes. `special_blocks.rs`
loads numeric RenderBlocks meshes once and selects by metadata and neighbours.
The table has 5,824 entries and 1,523 distinct meshes for 30 block IDs: beds,
rails (including curves/slopes/power), piston bases/heads, cobwebs, normal and
redstone torches, fire, stairs, wire, crops, doors, ladders, levers, plates,
buttons, cactus, fences, portals, cake, repeaters and trapdoors.

Fence connections follow Beta's fence-only rule, including across chunk edges.
Wire handles same-level power providers, repeater orientation, downward links,
upward links and obstruction above. Fire geometry follows flammable neighbours,
floor support and both coordinate parity rules, including negative coordinates.
Original render-type, normal-block, power-provider and burn-rate flags are
exported too. Portal surfaces share the sorted translucent pass with water.

`TraceVanillaSpecialBlocks.java` separately runs original RenderBlocks with real
neighbour IDs/metadata and normal face culling, rather than reading the baked
table. All 645 scenes match runtime positions/UVs within 8e-6 and uniform-light
colour bytes exactly. Cases include every metadata value for the captured
static blocks, all 16 fence connections, wire slopes/obstructions/glass/repeaters,
negative-coordinate fire, portal orientation and occluded stairs. This caught
and corrected the repeater's suppressed base top/bottom and portal edge faces.

These checks establish geometry, UVs, tested culling and uniform-light colours.
Special-part ambient occlusion and variable-light sampling exceptions remain
partial; this is not complete Java gameplay-frame pixel parity.

## Signs and objects

Boat, minecart and sign cuboids/UVs come from the original model constructors and
TexturedQuad records, with their own model bases rather than living-model pivots.
The asset loader includes boat/cart/sign/arrow/painting/particle textures and
supports their different original image sizes. Existing mob skin selectors
retain their layout; full-image object textures have a separate shader path.

Standing signs use all 16 rotations; wall signs use their original mounting
offsets and omit the post. Packet 130 now retains four lines with Beta's 15 UTF-16
unit limit. Text uses the selected font, centered lines and the original sign
text transform. Text is removed on replacement, chunk unload or dimension change.
Sign editing and placement interaction remain separate work.
Text now uses persistent chunk GPU batches with revision-based invalidation,
view/range culling and a bounded upload budget; see the
[dense sign-text investigation and measurements](SIGN_TEXT_PERFORMANCE.md).

The complete protocol-14 object-spawn renderer roster now has dedicated paths:
boats; ordinary/storage/powered carts; TNT; arrows; snowballs; eggs; fireballs;
falling sand/gravel; and fishing floats. Carts include their cargo and original
rail projection/curve/slope probes. Boats interpolate over seven ticks and carts
over five, following their original network overrides; living entities keep
three ticks. Spawn velocity supplies arrow orientation. All 25 paintings use
their original atlas rectangles and segmented backs/edges. As in `RenderPainting`,
each 16-pixel segment takes the light of the block at its own centre, and its
faces are lit by the entity lights through Beta's normals, whose edge normals
point inward. Dropped items use item/block textures and stack-count copies
instead of coloured cubes. Dropped items of one kind lying within half a block of
each other are drawn as one stack while their total fits (see
[singleplayer](SINGLEPLAYER.md) for merging); the server still tracks each one.

Remaining object differences include hit rocking, exact vehicle simulation,
projectile simulation/embedding/shake, TNT fuse flash/expansion, fishing lines,
and exact dropped-item random phases,
non-cube inventory models and per-item tints. Moving piston tile entities,
spawner previews, lightning and remaining mob special passes are also pending.

## Animated textures and particles

The raw fire/portal atlas slots are placeholders in the original JAR. The GPU
now receives both independent 16x20 fire cellular simulations (tiles 31/47) and
the 32-frame portal swirl (tile 14), at 20 Hz, scaled with nearest-neighbour
sampling for larger atlases. Texture updates preserve fractional tick time.
Fire is warmed before the first visible frame; its stochastic seed is local.

All 32 portal frames match original TexturePortalFX byte for byte, including
Java's seed-100 RNG and MathHelper sine lookup. Eight controlled initial flame
states match original TextureFlamesFX output byte for byte. The one-step flame
oracle isolates the visible rows from Math.random's bottom-row randomness;
independent game sessions are not expected to share the same stochastic flames.

`ambient_particles.rs` implements the original 1,000 triangularly distributed
random-display probes per 50 ms tick near the viewer. Emitters include mounted
torch flame/smoke, lit redstone-torch dust, supported/attached fire smoke and
portal particles. Unlit redstone torches do not emit. Particle sprites, growth,
fade-to-world brightness, smoke buoyancy/drag/collision, portal return curves and
lifetimes follow the inspected reference routines. Random streams are local.
Geometry interpolates between fixed ticks, subtracts the camera in double
precision and draws in a sorted, depth-tested alpha pass without depth writes.
The particle budget is 4,000; unload, respawn and session changes clear stale
effects. Other ambient/weather/combat/explosion emitters remain incomplete.

Focused checks cover emission positions/state, particle lifetime/budget, chunk
unload and identical simulation at 30/60/144 render FPS. GPU captures under
`.local/screenshots/special-rendering/` show the actual textured models and
particles, animated fire and translucent portals. They use local vanilla assets;
they are Rust review captures, not screenshots from a running Java game.

## Reproduce

```powershell
$jdk = '.local/retromcp/tools/jdk8/jdk8u504-b01/bin'
& "$jdk/javac.exe" -d .local/retromcp/trace scripts/BakeVanillaBlockModels.java scripts/TraceVanillaModels.java scripts/BakeVanillaObjectModels.java scripts/TraceVanillaSpecialBlocks.java scripts/TraceVanillaAnimatedTextures.java
$reference = @('.local/retromcp/b1.7.3/jars/minecraft.jar', '.local/retromcp/b1.7.3/libraries', '.local/retromcp/b1.7.3/conf/mappings.tiny')
# Write to ignored outputs first, then compare with the checked-in numeric data.
& "$jdk/java.exe" -cp .local/retromcp/trace BakeVanillaBlockModels @reference .local/reference/blocks.json
& "$jdk/java.exe" -cp .local/retromcp/trace BakeVanillaObjectModels @reference .local/reference/objects.json
& "$jdk/java.exe" -cp .local/retromcp/trace TraceVanillaSpecialBlocks @reference .local/reference/block-scenes.json
& "$jdk/java.exe" -cp .local/retromcp/trace TraceVanillaAnimatedTextures @reference .local/reference/animated-textures.json
cargo test --locked --workspace --all-targets
cargo test --locked -p oxide-client renderer::tests -- --ignored --nocapture --test-threads=1 --skip dense_world_walking_service_timing
```

Validation: 97 regular tests, 17 GPU regressions and the release dense-sign
benchmark passed; fmt and clippy passed with
warnings denied. Live vanilla-server and full Java screenshot acceptance remain
separate from this numeric/GPU verification.
