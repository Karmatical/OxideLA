//! Tile entities in the world: chests, furnaces, dispensers, note blocks and moving pistons, their
//! ticks, and the container windows the player opens.

use super::*;

impl LocalWorld {
    pub(super) fn insert_tile(&mut self, p: IVec3, tile: Tile) {
        // The client's piston renderer draws moving blocks.
        if let Tile::Piston(m) = tile {
            let moving = crate::pistons::Moving {
                block: m.block,
                metadata: m.meta,
                facing: m.facing,
                extending: m.extending,
                source: m.source,
                started: Instant::now(),
                last: Some(m.last),
            };
            self.terrain.pistons.insert(tile_key(p), moving);
        }
        self.tiles.insert(tile_key(p), tile);
        self.serials.insert(tile_key(p), self.next_serial);
        self.next_serial += 1;
    }

    /// World.getBlockTileEntity: Chunk.getChunkBlockTileEntity makes a container's missing
    /// one (BlockContainer.onBlockAdded).
    pub(super) fn tile(&mut self, p: IVec3) -> Option<&mut Tile> {
        if !self.tiles.contains_key(&tile_key(p))
            && let Some(tile) = Tile::new(self.terrain.block(p))
        {
            self.insert_tile(p, tile);
        }
        self.tiles.get_mut(&tile_key(p))
    }

    /// TileEntityNote.triggerNote: under air, with the instrument of the block beneath.
    pub(super) fn play_note(&mut self, p: IVec3) {
        let Some(&mut Tile::Note(pitch, _)) = self.tile(p) else {
            return;
        };
        if self.terrain.block(p + IVec3::Y) != block::AIR {
            return;
        }
        let instrument = match self.terrain.block(p - IVec3::Y) {
            // Material.rock: bass drum.
            1
            | 4
            | 7
            | 14..=16
            | 21..=24
            | 43..=45
            | 48
            | 49
            | 52
            | 56
            | 61
            | 62
            | 67
            | 70
            | 73
            | 74
            | 87
            | 89 => 1,
            // Material.sand: snare.
            12 | 13 | 88 => 2,
            // Material.glass: clicks.
            20 => 3,
            // Material.wood: bass.
            5 | 17 | 25 | 47 | 53 | 54 | 58 | 63 | 64 | 68 | 72 | 84 | 85 | 95 | 96 => 4,
            _ => 0,
        };
        if self.notes.len() < 64 {
            self.notes.push((p, instrument, pitch));
        }
    }

    /// BlockCake.eatCakeSlice: a hurt player heals 3 and the cake loses a slice.
    pub(super) fn eat_cake(&mut self, p: IVec3) {
        if self.player.health >= 20 {
            return;
        }
        self.heal(3);
        let slices = self.terrain.block_state(p).1 + 1;
        self.blocks(|b| {
            if slices >= 6 {
                b.set_notify(p, block::AIR);
            } else {
                b.set_meta_notify(p, slices);
            }
        });
    }

    /// BlockRedstoneOre.func_320_h: World.rand places six particles, then the ore lights.
    pub(super) fn light_redstone_ore(&mut self, p: IVec3) {
        for _ in 0..18 {
            self.random.float();
        }
        if self.terrain.block(p) == block::REDSTONE_ORE {
            self.set_block(p, block::REDSTONE_ORE_LIT, 0);
        }
    }

    /// BlockChest.blockActivated: not under a full cube, and joined with a chest beside it
    /// (west or north first) into a large chest.
    pub(super) fn open_chest(&mut self, p: IVec3, inventory: &mut Inventory) {
        let normal = |w: &Self, q: IVec3| block_update::normal(w.terrain.block(q));
        let chest = |w: &Self, q: IVec3| w.terrain.block(q) == block::CHEST;
        if normal(self, p + IVec3::Y) {
            return;
        }
        let sides = [IVec3::NEG_X, IVec3::X, IVec3::NEG_Z, IVec3::Z];
        if sides
            .iter()
            .any(|&s| chest(self, p + s) && normal(self, p + s + IVec3::Y))
        {
            return;
        }
        let mut at = vec![p];
        for (i, s) in sides.into_iter().enumerate() {
            if chest(self, p + s) {
                // InventoryLargeChest(west or north, this) or (this, east or south).
                if i % 2 == 0 {
                    at.insert(0, p + s);
                } else {
                    at.push(p + s);
                }
            }
        }
        for &q in &at {
            self.tile(q);
        }
        let title = if at.len() > 1 { "Large chest" } else { "Chest" };
        self.open_window(0, title, at, inventory);
    }

    /// EntityPlayerSP.displayGUIChest and the others: the GUI over the tile entities' slots.
    pub(super) fn open_window(
        &mut self,
        kind: u8,
        title: &str,
        at: Vec<IVec3>,
        inventory: &mut Inventory,
    ) {
        self.window_id = self.window_id % 100 + 1;
        let id = self.window_id;
        let size = match kind {
            0 => 27 * at.len(),
            2 => 3,
            _ => 9,
        };
        if kind != 1 {
            for &p in &at {
                self.tile(p);
            }
        }
        inventory.open(id, kind, title.into(), size as u8);
        let mut slots: Vec<Option<ItemStack>> = if kind == 1 {
            vec![None; 10]
        } else {
            at.iter()
                .flat_map(|&p| {
                    self.tiles
                        .get(&tile_key(p))
                        .map_or(&[][..], Tile::items)
                        .to_vec()
                })
                .collect()
        };
        slots.extend_from_slice(&inventory.slots[9..45]);
        inventory.set_items(id, &slots);
        let serials = at.iter().map(|p| self.serial(*p)).collect();
        self.open = Some(Open {
            kind,
            at,
            serials,
            cart: None,
        });
        self.must_close = false;
        self.show_window(inventory);
    }

    /// EntityPlayer.displayGUIChest on a chest minecart: its 27 slots, called Minecart.
    pub(super) fn open_cart(&mut self, id: i32, cart: &Entity, inventory: &mut Inventory) {
        let Kind::Minecart(m) = &cart.kind else {
            return;
        };
        self.window_id = self.window_id % 100 + 1;
        let window = self.window_id;
        inventory.open(window, 0, "Minecart".into(), 27);
        let mut slots = m.cargo.clone();
        slots.extend_from_slice(&inventory.slots[9..45]);
        inventory.set_items(window, &slots);
        self.open = Some(Open {
            kind: 0,
            at: Vec::new(),
            serials: Vec::new(),
            cart: Some(id),
        });
        self.must_close = false;
    }

    /// The tile entities behind the open window, as its top shows them, with the furnace's
    /// progress (GuiFurnace reads TileEntityFurnace directly).
    pub(crate) fn show_window(&self, inventory: &mut Inventory) {
        let (Some(open), Some(w)) = (&self.open, &mut inventory.window) else {
            return;
        };
        // A click still waiting to be stored shows what it will make.
        if open.kind == 1 || w.id != self.window_id || w.pending.is_some() {
            return;
        }
        if let Some(cart) = open.cart {
            if let Some(Kind::Minecart(m)) = self.entities.get(&cart).map(|e| &e.kind) {
                for (slot, &stack) in w.slots.iter_mut().zip(&m.cargo) {
                    *slot = stack;
                }
            }
            return;
        }
        let mut index = 0;
        for (p, &serial) in open.at.iter().zip(&open.serials) {
            if let Some(tile) = self.tiles.get(&tile_key(*p))
                && self.serial(*p) == serial
            {
                for &stack in tile.items() {
                    if let Some(slot) = w.slots.get_mut(index) {
                        *slot = stack;
                    }
                    index += 1;
                }
            }
        }
        if let Some(Tile::Furnace(f)) = open.at.first().and_then(|p| self.tiles.get(&tile_key(*p)))
        {
            w.progress = [f.cook, f.burn, f.item_burn].map(|v| v as i16);
        }
    }

    /// After a click the window's top goes back into the tile entities behind it.
    pub(crate) fn store_window(&mut self, inventory: &Inventory) {
        let (Some(open), Some(w)) = (&self.open, &inventory.window) else {
            return;
        };
        if w.id != self.window_id {
            return;
        }
        if let Some(cart) = open.cart {
            if let Some(Kind::Minecart(m)) = self.entities.get_mut(&cart).map(|e| &mut e.kind) {
                for (stack, &slot) in m.cargo.iter_mut().zip(&w.slots) {
                    *stack = slot;
                }
            }
            return;
        }
        // Only into the tile entities it opened on, never one that replaced them.
        let mut index = 0;
        for (p, &serial) in open.at.iter().zip(&open.serials) {
            let own = self.serials.get(&tile_key(*p)) == Some(&serial);
            if let Some(tile) = self.tiles.get_mut(&tile_key(*p))
                && own
            {
                for slot in tile.items_mut() {
                    *slot = w.slots[index];
                    index += 1;
                }
                self.modified.insert(chunk_of(*p));
            }
        }
    }

    fn serial(&self, p: IVec3) -> u64 {
        self.serials.get(&tile_key(p)).copied().unwrap_or(u64::MAX)
    }

    /// Closing the GUI: what it shows is the tile entities' own.
    pub(crate) fn close_window(&mut self, inventory: &Inventory) {
        self.store_window(inventory);
        self.open = None;
        self.must_close = false;
    }

    /// Container.isUsableByPlayer, which EntityPlayer.onUpdate checks each tick: the blocks,
    /// or the very tile entities, are still there, with their centres within 8 blocks of posY
    /// (the eyes).
    pub(super) fn window_usable(&self) -> bool {
        let Some(open) = &self.open else {
            return true;
        };
        let eyes = self.eyes();
        // EntityMinecart.canInteractWith.
        if let Some(cart) = open.cart {
            return self
                .entities
                .get(&cart)
                .is_some_and(|e| !e.dead && eyes.distance_squared(e.position) <= 64.);
        }
        open.at.iter().zip(&open.serials).all(|(&p, &serial)| {
            let there = match open.kind {
                1 => self.terrain.block(p) == block::CRAFTING_TABLE,
                _ => self.serial(p) == serial,
            };
            there && eyes.distance_squared(p.as_dvec3() + DVec3::splat(0.5)) <= 64.
        })
    }

    /// World.updateEntities' TileEntity.updateEntity, in the order the tile entities came:
    /// furnaces burn, and moving blocks move on. Tile entities set meanwhile wait a tick.
    pub(super) fn tick_tiles(&mut self) {
        let mut order: Vec<_> = self
            .tiles
            .iter()
            .filter(|(_, t)| matches!(t, Tile::Furnace(_) | Tile::Piston(_)))
            .filter_map(|(k, _)| self.serials.get(k).map(|&s| (s, *k)))
            .collect();
        order.sort_unstable();
        for (serial, key) in order {
            if self.serials.get(&key) != Some(&serial) {
                continue;
            }
            let p = IVec3::new(key.0, key.1, key.2);
            match self.tiles.get_mut(&key) {
                Some(Tile::Furnace(f)) => {
                    let swap = f.tick();
                    let lit = f.burn > 0;
                    if lit || f.cook > 0 {
                        self.modified.insert(chunk_of(p));
                    }
                    if swap {
                        self.swap_furnace(p, lit);
                    }
                }
                Some(Tile::Piston(_)) => self.tick_piston(p),
                _ => {}
            }
        }
    }

    /// BlockFurnace.updateFurnaceBlockState: a furnace that lights or goes out swaps its
    /// block and keeps its contents.
    fn swap_furnace(&mut self, p: IVec3, lit: bool) {
        let meta = self.terrain.block_state(p).1;
        let tile = self.tiles.remove(&tile_key(p));
        let serial = self.serials.remove(&tile_key(p));
        let id = if lit {
            block::FURNACE_LIT
        } else {
            block::FURNACE
        };
        self.blocks(|b| {
            b.set_notify(p, id);
            b.set_meta_notify(p, meta);
        });
        if let (Some(tile), Some(serial)) = (tile, serial) {
            self.tiles.insert(tile_key(p), tile);
            self.serials.insert(tile_key(p), serial);
        }
    }

    /// TileEntityPiston.updateEntity: half a block a tick, carrying what is in the way while
    /// it pushes, then the block lands a tick after it gets there.
    fn tick_piston(&mut self, p: IVec3) {
        let Some(Tile::Piston(m)) = self.tiles.get_mut(&tile_key(p)) else {
            return;
        };
        m.last = m.progress;
        if m.last < 1. {
            m.progress = (m.progress + 0.5).min(1.);
        }
        let moving = *m;
        if let Some(drawn) = self.terrain.pistons.get_mut(&tile_key(p)) {
            drawn.last = Some(moving.last);
        }
        self.modified.insert(chunk_of(p));
        if moving.last >= 1. {
            self.push_entities_with_piston(p, &moving, 1., 0.25);
            block_update::Level::remove_tile_entity(self, p);
            if self.terrain.block(p) == block::PISTON_MOVING {
                self.blocks(|b| b.set_with_meta_notify(p, moving.block, moving.meta));
            }
        } else if moving.extending {
            let distance = moving.progress - moving.last + 1. / 16.;
            self.push_entities_with_piston(p, &moving, moving.progress, distance);
        }
    }

    /// TileEntityPiston.func_31010_a: whatever is inside the block's box `progress` along is
    /// moved `distance` with it (Entity.moveEntity: mobs and the player step up half a block).
    fn push_entities_with_piston(
        &mut self,
        p: IVec3,
        moving: &Piston,
        progress: f32,
        distance: f32,
    ) {
        if matches!(moving.block, block::AIR | block::PISTON_MOVING) {
            return;
        }
        let back = if moving.extending {
            1. - progress
        } else {
            progress - 1.
        };
        let step = delta(moving.facing).as_vec3();
        // BlockPistonMoving.func_31035_a: the block's collision box, moved back.
        let boxes: Vec<BoundingBox> = if moving.block == block::PISTON_EXT {
            vec![BoundingBox::CUBE.offset(p.as_dvec3())]
        } else {
            crate::shapes::collision(p, moving.block, moving.meta).collect()
        };
        let Some(bb) = boxes.into_iter().reduce(|a, b| BoundingBox {
            min: a.min.min(b.min),
            max: a.max.max(b.max),
        }) else {
            return;
        };
        let bb = bb.offset(-(step * back).as_dvec3());
        let shift = (step * distance).as_dvec3();
        let inside: Vec<i32> = self
            .entities
            .iter()
            .filter(|(_, e)| !e.dead && e.bounds().intersects(bb))
            .map(|(&id, _)| id)
            .collect();
        for id in inside {
            let Some(mut entity) = self.entities.remove(&id) else {
                continue;
            };
            if entity.living().is_some() {
                entity.move_entity(shift, self);
            } else if matches!(entity.kind, Kind::Painting { .. }) {
                // EntityPainting.moveEntity: it comes off.
                self.drop_painting(&mut entity);
            } else {
                let from = entity.bounds();
                let boxes = crate::world_mobs::colliders(&self.terrain, from.expand(shift));
                let (_, moved) = crate::player::clip(from, shift, &boxes);
                entity.position += moved;
            }
            self.entities.insert(id, entity);
        }
        let body = self.player_box();
        if body.intersects(bb) {
            let boxes = crate::world_mobs::colliders(&self.terrain, body.expand(shift));
            let (_, mut moved) = crate::player::clip(body, shift, &boxes);
            // A step up, as the player's own move takes, once the last has settled.
            if self.on_ground && self.y_size < 0.05 && (moved.x != shift.x || moved.z != shift.z) {
                let up = DVec3::new(shift.x, 0.5, shift.z);
                let boxes = crate::world_mobs::colliders(&self.terrain, body.expand(up));
                let (raised, step) = crate::player::clip(body, up, &boxes);
                let down = boxes
                    .iter()
                    .fold(-0.5, |down, b| b.calc_y_delta(raised, down));
                if moved.x * moved.x + moved.z * moved.z < step.x * step.x + step.z * step.z {
                    moved = DVec3::new(step.x, step.y + down, step.z);
                }
            }
            self.player.feet += moved;
            self.shove += moved;
        }
    }

    /// BlockChest, BlockFurnace and BlockDispenser.onBlockRemoval: each stack splits into
    /// piles of 10 to 30 that pop out of the block.
    pub(super) fn scatter_contents(&mut self, p: IVec3, items: &[Option<ItemStack>]) {
        for stack in items.iter().flatten() {
            let r = &mut self.block_random;
            let mut offset = || r.float() * 0.8 + 0.1;
            let at = DVec3::new(
                f64::from(p.x as f32 + offset()),
                f64::from(p.y as f32 + offset()),
                f64::from(p.z as f32 + offset()),
            );
            let mut left = stack.count;
            while left > 0 {
                let r = &mut self.block_random;
                let n = (r.int(21) as u8 + 10).min(left);
                left -= n;
                let motion = DVec3::new(
                    f64::from(r.gaussian() as f32 * 0.05),
                    f64::from(r.gaussian() as f32 * 0.05 + 0.2),
                    f64::from(r.gaussian() as f32 * 0.05),
                );
                // A plain EntityItem: no pickup delay.
                let pile = ItemStack { count: n, ..*stack };
                self.new_item(at, pile, Some(motion), 0);
            }
        }
    }
}
