# Entity lighting, depth and animation

The cuboid builder transforms eight shared corners per animated part before
expanding faces for UVs and flat lighting. Normal batches skip additive index
extraction when they contain no glow. The 23 November release audit measures
these paths in a native scene with roughly 170–200 visible sheep.
[Performance measurements](PERFORMANCE.md#november-2026-release-audit).

Compared on 4 November 2026 with the original Beta 1.7.3 client through the
[isolated RetroMCP workspace](RETROMCP_REFERENCE.md). Client SHA-1:
`43db9b498cb67058d2e12d394e6507722e71bb45`.

## Corrections

- The own player's third-person body follows MobDisguise's server chat confirmations
  for Beta mobs (including pig, cow, sheep, chicken, wolf and Steve). The existing
  mob model, texture, gait and shadow follow the local pose. The separate player
  armor overlay is hidden; camera height, movement, collision, first-person hands
  and inventory portrait retain player behavior. Remote entity handling is unchanged.
  Typing `/md pig` alone does not change the body: an exact `[MobDisguise]` success
  message must arrive. Confirmed `/md` restores player cosmetics; `/md stats` replies
  also synchronize the body. Respawn, dimension change and disconnect clear it.
  If the server retains disguises across respawn, `/md stats` synchronizes again.
  Custom/localized messages and player-name disguises are not supported for self
  display. A confirmed player-name disguise clears the mob body; post-Beta mob
  confirmations are ignored. Message patterns and IDs were checked against the
  public [MobDisguise command source](https://github.com/itscainnotkain/MobDisguise/blob/master/src/me/desmin88/mobdisguise/commands/MDCommand.java)
  and its MobIdEnum. PacketUtils excludes the owner from disguise spawn packets.
  This is plugin compatibility, not a vanilla parity claim or live-server verification
  of every fork. Tests cover server confirmation, rejected commands, colored messages,
  respawn, pig geometry, movement, armor suppression and player cosmetic restoration.

- Generic living mobs (`Mob`, ID 48) and monsters (`Monster`, ID 49, used by
  MobDisguise's Steve disguise) use the standard biped and resource-pack
  `mob/char.png`, with normal arm gait, a 0.5 shadow radius and a 0.6 by 1.8
  targeting box. They do not use downloaded player cosmetics. These IDs were
  previously drawn as purple unknown-mob boxes. Checked against the local Java
  reference's `EntityList`, `EntityLiving`, `Entity`, and `RenderManager`:
  the generic living renderer is inherited by `EntityMob`. Server entity-ID
  replacement and restoration retain the same protocol handling.

- Living models sample world brightness once, at the simulation position plus
  66% of bounding-box height. That brightness applies to the whole model and its
  outer layers. Terrain corner lighting no longer creates diagonal gradients
  across rigid model faces. Directional model lighting follows RenderHelper's
  two normalized lights, 0.4 ambient and 0.6 diffuse, with flat face normals.
  Material brightness is multiplied before clamping.
- RenderManager subtracts its camera origin before submitting Java model parts.
  Rust now does that subtraction in double precision before converting model
  vertices to floats. Model normals are calculated before adding the origin.
  The renderer uses a camera-relative matrix and reversed floating-point depth
  for world geometry, model layers, effects and the separate hand pass. This
  prevents distant hat/fleece surfaces from competing for depth values.
  Living models also follow RenderLiving's disabled back-face culling.
  The GPU camera-origin and occlusion comparisons use a fixed sky background
  so cloud scrolling cannot change the pixels between captures.
- Protocol rotation bytes are signed. An upward pitch encoded as 255 is
  -1.40625 degrees; treating it as 358.59375 degrees caused the visible full turn.
- Network targets advance over three 50 ms simulation ticks, matching
  EntityLiving/EntityOtherPlayerMP. RenderLiving's previous/current interpolation
  blends position, body yaw, relative head yaw, pitch and walking phase each
  render frame. Look-only packets refresh the position target too; move-only
  packets retain current rotation, as in NetClientHandler.
- Body following uses the original 0.3 smoothing, 75 degree head limit and
  additional 0.2 adjustment past 50 degrees. Yaw interpolation always takes the
  wrapped short path. Walking intensity approaches horizontal distance times
  four with the original 0.4 smoothing. Walking and idle poses use the original
  65,536-entry MathHelper sine/cosine lookup.
- Biped walking arm amplitude and creeper leg rotation direction/pivots are
  corrected against the original model classes.

## Evidence and scope

`scripts/TraceVanillaEntityAnimation.java` verifies the original JAR hash, then
runs its interpolation/body-following bytecode and player gait epilogue. The
harness isolates world, physics and AI callbacks; it does not claim to reproduce
them. It also calls original model setRotationAngles methods without OpenGL.
Only numeric facts are exported; Java code, assets and binaries stay local.

- `data/vanilla-entity-animation.csv`: 108 original ticks across angle wraps in
  both directions, signed pitch, movement, stopping, stationary turns and
  replacement targets. Rust positions match within 1e-10, angle/gait values
  within 2e-6, and render partial-tick angles within 3e-6 radians.
- `data/vanilla-model-animation.csv`: 280 original bone poses for biped, pig,
  sheep, sheep fleece, cow, creeper, spider and grounded chicken. Two independent
  rendered face normals per bone match within 2e-6. These check five walking
  phase/intensity combinations, including idle biped arm motion.
- Identical motion input at 30, 60 and 144 render FPS produces identical final
  animation state. Entity world-light tests verify one brightness sample and
  constant lighting across all four vertices of each face.
- GPU tests compare both triangle draw orders for sheep/player layers at 4,
  16, 64 and 128 blocks and world offsets 0, 16,384, 1,048,576 and 30,000,000.
  Images agree exactly with both draw order and translation changed. Separate
  checks cover entity/world occlusion and camera movement after a mesh upload.

This establishes the common network motion, walking and head-turn paths.
Remaining mob combat/riding/death poses, flying/swimming/slime motion, airborne chicken wing
state and wolf special-event animations still have separate incomplete paths.
The test captures are deterministic Rust fixtures using Vanilla 173 assets,
not a claim of pixel equality for a complete Java gameplay frame.

Local review images are in `.local/screenshots/entity-rendering/`: near/far
sheep and player, a sheep in front of a stone wall, and six walking frames at
25 ms intervals. Validation: 86 regular tests, 14 GPU tests, fmt and clippy
with warnings denied.

## Reproduce

```powershell
$jdk = '.local/retromcp/tools/jdk8/jdk8u504-b01/bin'
$traceCp = (Get-ChildItem '.local/retromcp/b1.7.3/libraries/org/ow2/asm' -Filter '*.jar' -Recurse).FullName -join ';'
& "$jdk/javac.exe" -cp $traceCp -d .local/retromcp/trace scripts/TraceVanillaEntityAnimation.java
& "$jdk/java.exe" -cp ".local/retromcp/trace;$traceCp" TraceVanillaEntityAnimation `
    .local/retromcp/b1.7.3/jars/minecraft.jar `
    .local/retromcp/b1.7.3/libraries `
    data/vanilla-entity-animation.csv data/vanilla-model-animation.csv
cargo test --locked -p oxide-client entities::tests
cargo test --locked -p oxide-client renderer::tests -- --ignored --nocapture --test-threads=1 --skip dense_world_walking_service_timing
```

Player attack swings now include the original torso twist, moving shoulder pivots
and eased arm motion, verified against 294 original Java bone records. Incoming
swing packets drive remote players; local attacks drive both third-person views.
Local armor and modern skin layers use the same pose. See [combat/camera
verification](COMBAT_CAMERA_PARITY.md) for evidence, captures and remaining scope.

## Remote held items and armour (5 November 2026)

Equipment packet 5 previously consumed its ten bytes without retaining them;
player-spawn packet 20 also discarded its held-item ID. Both now populate the
entity's five protocol slots: hand, boots, leggings, chestplate, helmet. Updates
preserve damage/metadata, empty IDs clear a slot, and replacement entities start
with fresh equipment. Skeletons default to a bow (261), zombie pigmen to a gold
sword (283), matching their original `getHeldItem` implementations.

Remote players and biped mobs draw the selected armour materials and leggings
layer with the body's animated pose. Held items attach to the right arm's current
pivot and rotation, including walking, attack swings and sneaking. Players use
Beta's held-arm bend. Block helmets attach to the head. The item path handles
3D blocks and extruded sprites; block/full-3D/ordinary item transforms follow
RetroMCP `RenderPlayer.renderSpecials`, `RenderBiped.renderEquippedItems` and
`ItemRenderer.renderItem`. Full-3D and rotation flags in
`data/vanilla-equipment.json` were extracted from the SHA-1 checked original JAR
by `scripts/TraceVanillaEquipment.java`. The numeric flags are source evidence,
not a full renderer parity claim. Biped mob equipment updates are supported for
server implementations that send them, beyond the vanilla default held items.

Validation: 135 regular tests passed. Packet tests cover initial held items,
all five slots, damage and clearing; model tests cover default bows, mob armour,
replacement meshes, blocks, tools and flat items. The dedicated Vulkan test
`remote_equipment_renders_and_clears` passed on the RX 6900 XT and saved
`.local/screenshots/equipment/{equipped,swinging,unequipped}.png`; captures were
visually inspected. The optimized build uses
`.local/drop-build/release/oxide-client.exe` because the normal release executable
was locked in the preceding task. Remaining local third-person equipment,
headwear edge cases, fishing substitutions and full Java screenshot comparisons
remain separate work.

```powershell
cargo test --locked -p oxide-client
cargo test --locked -p oxide-client remote_equipment_renders_and_clears -- --ignored --nocapture --test-threads=1
```

## Death, damage and local held items (5 November 2026)

The death-pose lifecycle, particle effects, damage blend and selected-item sync
for both local third-person views are now implemented. See
[DEATH_PARTICLES_AND_SWING.md](DEATH_PARTICLES_AND_SWING.md) for the original-Java
traces, GPU checks and exact evidence scope. This supersedes the earlier note
that local third-person equipment and generic death poses were pending.

## 2026-11-12 corrections

- Another player's sneak is drawn 0.125 lower (RenderPlayer.renderPlayer), and
  the sneaking name tag sits 2.3 above that. Faint name text is an eighth of
  full alpha (colour 0x20FFFFFF).
- Spider eyes are unlit and blended at `(1 - brightness) * 0.5`, so they show in
  the dark and vanish in daylight.
- Zombie arms are turned 0.1 rad inward as ModelZombie sets them.
- Water draws no face against ice and keeps its top face under a solid block;
  fluid faces take the brighter of a cell and the one above it.


With compatible Prism terrain attachments, Oxide submits native entity meshes
alongside opaque terrain before the pack's water pass. The pack uses their opaque
depth and color for the same fog and refraction applied to terrain. The bridge
uses native skins and Beta light inputs. Pack-specific entity programs and
entity shadow casting remain open.
[Gameplay shader scope](DEBUG_SHADERS.md#seus-v11-gameplay-terrain).
