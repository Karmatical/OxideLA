# Water, entity fire and pickup effects

This pass uses the existing RetroMCP Beta 1.7.3 workspace and the official client
with SHA-1 `43db9b498cb67058d2e12d394e6507722e71bb45`.

`scripts/TraceVanillaVisualEffects.java` executes the remapped Java classes. It
captures GL transforms and Tessellator vertices without opening a window and
exports only numeric data to `data/vanilla-visual-effects.json`. The original
water-entry method and bubble update method also execute against isolated world
probes. Movement collision and texture pixels are not replaced in the runtime
client; the probes simply keep the Java numeric checks independent of a running
world and graphics context.

## Water entry

`Entity.onEntityUpdate` emits bubbles and splashes on the transition from dry to
wet, excluding the first update after spawning. Each group contains
`ceil(1 + width * 20)` particles: 13 bubbles and 13 splashes for a player. The
particles spawn at `floor(feet.y) + 1` and inherit the entering entity's velocity.
Local player movement and tracked player/mob water transitions now enqueue these
bursts. Teleport/spawn state is reset, and particle settings and the existing
particle budget still apply.

`EntityBubbleFX` uses sprite 32, adds 0.002 vertical velocity each tick, applies
0.85 drag, and disappears outside a water block. `EntitySplashFX` uses the rain
sprite variants plus one, 0.04 gravity, 0.98 drag, and the original surface/ground
termination behavior. Both use constant particle scale rather than the smoke
growth curve. Bubble motion is checked against ten executed Java ticks.

## Burning entities

Entity metadata index 0, bit 0 controls burning. The previous client discarded
metadata for its own player and did not build the world fire pass. It now retains
the local flag and renders fire for burning players and mobs, including the
local third-person model and inventory portrait.

The world pass follows `Render.renderEntityOnFire`: camera-facing vertical
layers, width multiplied by 1.4, height steps of 0.45, narrowing each layer by
0.9, alternating animated terrain tiles 31 and 47, and the original UV flips
and depth offsets. It is unlit. Original Java vertices and UVs are captured for
player, cow and ghast dimensions at two camera yaws and compared with Rust.

`ItemRenderer.renderFireInFirstPerson` supplies the two first-person quads, their
translations, ten-degree rotations and 0.9 alpha. The hand pass now supports
alpha blending, and this overlay is appended after hand lighting so it remains
unlit. Clearing the metadata bit or respawning clears the effect.

## Item collection and HUD

Packet 22 previously removed the item immediately. It now removes the item from
the active entity map but retains a bounded render-only pickup effect for three
ticks (150 ms), matching `EntityPickupFX`. The item's displacement toward the
moving collector uses squared progress. The collector target uses Java's -0.5
vertical offset; the local player's positional eye offset is accounted for.
Remote collectors and the missing-collector fallback are supported. A following
destroy packet does not cancel the visual, and world/respawn cleanup removes it.

`NetClientHandler.func_20088_a` starts `animationsToGo = 5` only for individual
window-0 hotbar updates that add an item or increase its count. Bulk inventory
sync, unchanged counts, removals and container updates do not create a false
pickup animation. `GuiIngame.renderInventorySlot` scales the icon about
`(x+8,y+12)` for five ticks (250 ms); counts and durability overlays stay fixed.
The captured Java transforms are checked at integer and fractional tick values.

Java's `GuiContainer` does not apply this hotbar squash to the inventory grid;
the grid stays static. The HUD animation, world collection flight, and inventory
player portrait fire are distinct rendering paths.

## Verification

```powershell
./scripts/Test-VisualEffectsParity.ps1
cargo test --locked --workspace --all-targets
cargo test --locked -p oxide-client renderer::tests::blocks::water_fire_and_pickup_effects_render -- --ignored --nocapture --test-threads=1
```

The Java oracle requires JDK 8, the existing RetroMCP workspace and its bundled
ASM/LWJGL libraries. The normal tests require no GPU. The ignored render check
uses the configured local vanilla textures and a graphics device; it captures
water entry, burning entities, first-person/inventory fire, four pickup-flight
frames and the hotbar pop under `.local/screenshots/visual-effects`.

Verified on Windows with the AMD Radeon RX 6900 XT / DirectX 12 backend. The full
normal suite passes 174 tests; the dedicated GPU regression also passes. Numeric
checks compare original Java geometry and update formulas, while rendered
captures check the runtime shader, animated texture and transparency paths.

## Block particles added 2026-11-12

`ambient_particles.rs` now also runs BlockFurnace (smoke and flame at a lit
furnace's mouth), BlockRedstoneOre (dust off the uncovered faces of lit ore) and
BlockFluid's lava spark (EntityLavaFX: thrown up, falling at 0.03 a tick,
trailing smoke, drawn unlit and shrinking). Particles spawned through the world
are dropped beyond 16 blocks of the view entity, as RenderGlobal.spawnParticle
does. Checked by reading the Java and by a unit test, not in a capture.
