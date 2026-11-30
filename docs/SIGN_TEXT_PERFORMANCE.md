# Dense sign text performance

Fixed on 4 November 2026. The original Rust sign-text path walked every loaded
sign on every frame, measured and rebuilt all four lines, transformed every
glyph into camera-relative coordinates, appended the text to the dynamic entity
mesh and uploaded it again. A stationary camera paid this cost too.

RetroMCP confirms why dense signs are expensive in the reference renderer:
`TileEntitySignRenderer` repeats matrix/state work and four centered string draws
for every sign. `FontRenderer.renderString` binds the font, constructs its list
buffer and submits the string's character display lists each time. Characters
already use display lists in Java; the issue is repeated work and submissions
across many signs. `TileEntityRenderer.renderTileEntity` limits these tile
entities to a squared distance of 4,096. The Rust text path had omitted that
64-block limit as well as geometry caching.

## Patch

- Text lives in persistent GPU batches grouped by chunk. The render loop does
  not rebuild strings, transform glyph vertices or upload glyph buffers when
  text and metadata are unchanged. Movement updates small origin uniforms.
- Per-chunk revisions cover server text, orientation, block replacement, region
  updates and unload/reload. Repeated identical text packets and unrelated
  block changes do not invalidate text. Font-metric changes rebuild the cache.
- Chunk bounds are culled against the view frustum. The vertex shader applies
  the original 64-block text range using one shared block-center anchor for
  every vertex of a sign, and back faces are culled before shading.
  World depth still hides text behind boards and walls; text does not write
  depth, matching the original sign renderer.
- Origins are subtracted in double precision before upload. Glyphs retain
  chunk-local coordinates, preserving text precision at large world positions.
- Dirty batches are rebuilt nearest first, at most two chunks per frame.
  Obsolete text is removed immediately. The cache drops unloaded or distant
  batches and clears on a world reset.
- F3 reports visible text batches, preparation time and glyph upload KB. A
  warmed, unchanged scene reports zero glyph uploads while walking or turning.

## Measured regression fixture

The fixture has 81 loaded chunks, 5,184 signs, four 15-character lines per sign
and 311,040 glyphs. Unlike the older water benchmark, it supplies actual text.
Sixteen walking samples compare both Rust preparation paths in one optimized
process on the Radeon RX 6900 XT/Vulkan machine:

| CPU text preparation | Median | p95 |
| --- | ---: | ---: |
| Former per-frame text layout | 27.177 ms | 29.715 ms |
| Cached batch preparation | 0.046 ms | 0.245 ms |

The former mesh contained 62,208,000 bytes (59.3 MiB) of glyph vertices and
indices that the entity path uploaded each frame. Cached steady frames upload
zero glyph bytes; only small batch-origin uniforms change. The baseline timing
above excludes that former bulk GPU upload, so it is conservative about the
work removed. These are CPU preparation measurements, not total frame times,
Java FPS measurements or a promise of the same speedup on every machine. A
first visit or a large update burst still builds and uploads bounded batches.

The GPU regression compares cached and uncached visible text pixels (at most
16 raster-edge pixels of tolerance), checks unchanged buffer identities, text
and orientation updates, font changes, distance/frustum culling and unload/reset.
Text-only images are exactly invariant under world translations of 16,384,
1,048,576 and 30,000,000 blocks.

```powershell
cargo test --release --locked -p oxide-client renderer::tests::terrain::dense_sign_text_cache_service_timing -- --ignored --nocapture --test-threads=1
cargo test --locked -p oxide-client renderer::tests::terrain::cached_sign_text_matches_pixels -- --ignored --nocapture --test-threads=1
```

The benchmark writes `.local/reference/dense-sign-text.json`. Java binaries and
mapped sources remain in the ignored [RetroMCP workspace](RETROMCP_REFERENCE.md).

## Range-boundary line regression

The initial cache shader tested each glyph vertex separately against 64 blocks
and moved rejected corners to a fixed clip-space point. A glyph straddling the
cutoff could become a long triangle with incorrect depth, producing coloured
lines over solid walls. The shader now uses the sign block center for every
vertex, matching TileEntity.getDistanceFrom. Entire signs are rejected together;
glyphs that remain visible retain their original geometry and depth. The anchor
is packed into the existing, otherwise unused font tile field, retaining the
GPU cache and its buffer format.

A GPU regression sweeps glyphs across the cutoff in both orientations behind
an opaque wall. It reproduced a 32-pixel leak before the fix and has zero leaked
pixels after it. Cached-text pixel/invalidation and large-coordinate checks also
pass.
