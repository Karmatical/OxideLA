# Third-person camera and inventory character

F5 cycles first person, rear third person, front third person, then first person.
The mouse rotates the player's look direction in every view. Movement, block and
entity picking, interaction reach and outgoing protocol poses use the player's
eye and facing. Rendering uses a separate camera, including environment effects,
particles, labels, sign culling and F2 screenshots.

Both third-person views start four blocks from the eye and move inward when
blocks obstruct the camera. The local player uses the existing animated biped,
downloaded skin, modern/slim layers, cape and inventory armor. First-person hand
rendering is suppressed in third person. F1 continues to hide HUD elements while
the third-person character remains visible.

## RetroMCP reference

The local Beta 1.7.3 sources under
`.local/retromcp/b1.7.3/minecraft/src_original/` were inspected:

- `net/minecraft/src/EntityRenderer.java`, `orientCamera`: four-block distance,
  eight rays offset by +/-0.1 blocks, nearest-hit distance measured from the eye,
  and the original extra X endpoint offset. Fluids do not obstruct these rays.
- `net/minecraft/client/Minecraft.java`, `runTick`: F5 toggles the rear view.
  Front third person is a requested extension; original Beta has a boolean
  third-person setting. The extension reverses the view direction and uses the
  same obstruction logic in front of the player.
- `net/minecraft/src/GuiInventory.java`: model origin `(left+51, top+75)`, scale
  30, cursor reference `(left+51, top+25)`, body yaw `atan(dx/40)*20` degrees,
  head yaw `atan(dx/40)*40` degrees, and both model tilt and head pitch
  `-atan(dy/40)*20` degrees. The portrait uses these values in scaled GUI pixels.

The inventory portrait shares the world biped geometry and local appearance
material, including independent modern left limbs, slim arms and outer layers.
Its material survives the final `replace_ui` upload; the earlier path remapped
only an intermediate HUD mesh that the live window subsequently replaced.
The original geometry and fixed portrait rotation have been replaced. Armor
head rotation follows the same cursor pose. As `renderEntityWithPosYaw` draws
`thePlayer` itself, the portrait is the local player's own entity: it walks,
swings, sneaks, sits when riding, flashes red when hurt and holds the held item
(a stick while a fishing hook is out), only turned toward the cursor.

## Verification

```powershell
cargo test --locked --workspace --all-targets
cargo clippy --locked -p oxide-client --all-targets --no-deps -- -D warnings
cargo test --locked -p oxide-client third_person_and_cursor_skin_render -- --ignored --nocapture --test-threads=1
cargo build --release --locked -p oxide-client
```

Focused CPU tests check the three-view cycle, player pose preservation, reversed
front direction including pitch, obstruction on both sides, corner probes that
the center ray misses, liquid transparency, local movement/sneaking/teleport/name
changes, cursor-facing head normals and modern/slim geometry.

The GPU regression renders the actual local-player world path with an asymmetric
skin and verifies distinct front/back face colours. It exercises the final live
inventory upload with cursor positions at the center, left, right, above and
below the portrait, checks that the skin remains present and the rendered pose
changes, and checks hand suppression while retaining the crosshair. When the
local reference installation is available, it also captures the original Beta
inventory textures and fallback skin. Captures are saved under
`.local/screenshots/third-person/`.

These checks establish the implemented transforms and rendering paths. Full Java
screenshot equivalence, third-person held equipment/riding/death poses, the
original cape cloth motion, and complete camera effects remain separate work.
The first-person hand retains its classic arm geometry.

Player attack swings, local model position latency, FOV, default mouse feel and
walking camera motion are now covered by the additional [combat/camera parity
checks](COMBAT_CAMERA_PARITY.md).
