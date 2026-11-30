# Model texture mapping

Fixed on 4 November 2026 using the original Beta 1.7.3 client and the
[isolated RetroMCP workspace](RETROMCP_REFERENCE.md).

The lighting pass changed the shared terrain face-corner ordering. Entity
skins, the first-person arm and several cube-icon paths assigned UVs by corner
index, so those consumers rotated or inverted textures when the order changed.
The cow's front texture moved onto the top; sleeves moved down player arms.

`model_box.rs` now constructs skinned cuboids independently of terrain faces.
It follows `ModelRenderer.addBox` and `TexturedQuad`: all six rectangle offsets,
face vertex order, mirrored X bounds, reversed mirrored winding, inflation and
the original 0.1-pixel UV inset. World models and inventory portraits use the
same cuboids. The first-person hand uses their original Java coordinates and
the right-arm pivot/idle rotation from `RenderPlayer.drawFirstPersonHand`.

Living models now apply both axis reversals from `RenderLiving`'s
`glScalef(-1,-1,1)`. Head yaw uses the corresponding original relative-yaw sign.
Rotation remains translation followed by Z, Y and X rotations; the oracle checks
the resulting positions as well as UVs. Existing animation timing is retained.

Block UVs are derived from face axes through `mesh::face_uv`, including the
correct underside orientation. Terrain, held blocks, inventory block icons,
the block logo and cube effects use this mapping rather than a starting-corner
assumption. Lighting face order and AO triangle diagonals remain intact.

The complete verification pass succeeded: 81 regular tests, 12 GPU tests,
formatting and clippy with warnings denied. The optimized release executable
and the earlier `rust173-lighting.exe` copy both contain the correction.

## Evidence

`scripts/TraceVanillaModels.java` first verifies client SHA-1
`43db9b498cb67058d2e12d394e6507722e71bb45`. It invokes the original `ModelRenderer`
bytecode and reads the resulting `TexturedQuad`/`PositionTextureVertex` values.
No GL context, game launch, or installation changes are required. The exported
numeric fixture contains no game textures or classes.

`data/vanilla-model-boxes.json` contains 144 cuboids and 3,456 vertex/UV pairs:
eight dimension/texture layouts, normal and mirrored limbs, three inflation
values and three poses. Layouts include player heads/arms, cow heads/bodies,
thin limbs, sheep bodies, chicken parts and an asymmetric box. Raw positions
match within 1e-6, normalized skin UVs within 1e-7, and rotated living-model
positions within 1e-5. Rotation references apply the matrix order inspected in
RetroMCP using Java double arithmetic; they are not captured GL matrices.

The fixture also executes the original flat `RenderBlocks` routine and records
36 block-face vertices. Tests check all six face orientations. A GPU comparison
renders four original cuboid cases from all six sides with an asymmetric
coordinate-colour skin, comparing them against meshes made directly from the
Java UV/position records. A separate test checks body yaw, relative head yaw and
pitch against the expected front-face normal.

Local review captures are under `.local/screenshots/model-mapping/`: cow/player
front, back and both sides, plain/armoured inventory portraits, bare hand and
held workbench. They use the read-only Vanilla 173 assets. The generic mapping
checks apply to every cuboid using this path; they do not establish complete
geometry, special render-pass or animation parity for placeholder entity models.

The subsequent [entity rendering investigation](ENTITY_RENDERING.md) covers
flat entity lighting, distant layer depth, signed rotation bytes, network
interpolation and original walking bone-pose comparisons.

```powershell
$jdk = '.local/retromcp/tools/jdk8/jdk8u504-b01/bin'
& "$jdk/javac.exe" -d .local/retromcp/trace scripts/TraceVanillaModels.java
& "$jdk/java.exe" -cp .local/retromcp/trace TraceVanillaModels `
    .local/retromcp/b1.7.3/jars/minecraft.jar `
    .local/retromcp/b1.7.3/libraries data/vanilla-model-boxes.json
cargo test --locked -p oxide-client original_
cargo test --locked -p oxide-client block_face_orientation
cargo test --locked -p oxide-client model_ -- --ignored --nocapture --test-threads=1
```
