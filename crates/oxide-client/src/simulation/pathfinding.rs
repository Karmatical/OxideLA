//! Native singleplayer's paths for mobs, as Beta's Pathfinder finds them: A* over cells the
//! mob's size fits, stepping one block up and falling up to three, over a snapshot of the
//! chunks around it (ChunkCache).
use crate::{block, block_update, terrain::Terrain};
use glam::{DVec3, IVec3};
use std::collections::HashMap;

/// PathEntity: the cells to walk through, and how far along the mob is.
pub(crate) struct Path {
    points: Vec<IVec3>,
    index: usize,
}

impl Path {
    pub(crate) fn finished(&self) -> bool {
        self.index >= self.points.len()
    }
    pub(crate) fn advance(&mut self) {
        self.index += 1;
    }
    /// PathEntity.pathLength.
    pub(crate) fn len(&self) -> usize {
        self.points.len()
    }
    /// PathEntity.func_22328_c: the last point.
    pub(crate) fn last(&self) -> IVec3 {
        *self.points.last().expect("a path has points")
    }
    /// The middle of the current cell for a mob `width` wide, at the cell's floor.
    pub(crate) fn position(&self, width: f32) -> DVec3 {
        let p = self.points[self.index];
        let half = f64::from((width + 1.) as i32) * 0.5;
        DVec3::new(f64::from(p.x) + half, f64::from(p.y), f64::from(p.z) + half)
    }
}

/// The chunks World.getPathToEntity and getEntityPathToXYZ cache: outside them, and above or
/// below the world, everything is air.
struct Cache<'a> {
    terrain: &'a Terrain,
    min: (i32, i32),
    max: (i32, i32),
}

impl Cache<'_> {
    fn state(&self, p: IVec3) -> (u8, u8) {
        let (cx, cz) = (p.x >> 4, p.z >> 4);
        if !(0..128).contains(&p.y)
            || cx < self.min.0
            || cx > self.max.0
            || cz < self.min.1
            || cz > self.max.1
        {
            return (0, 0);
        }
        self.terrain.block_state(p)
    }
}

struct Point {
    at: IVec3,
    /// Its place in the open heap, or -1.
    index: i32,
    total: f32,
    next: f32,
    target: f32,
    previous: Option<usize>,
    closed: bool,
}

fn distance(a: IVec3, b: IVec3) -> f32 {
    let d = (b - a).as_vec3();
    (d.x * d.x + d.y * d.y + d.z * d.z).sqrt()
}

/// PathPoint's hash. Different cells can share one, and then the map hands back the first.
fn hash(p: IVec3) -> i32 {
    p.y & 255
        | (p.x & 32767) << 8
        | (p.z & 32767) << 24
        | if p.x < 0 { i32::MIN } else { 0 }
        | if p.z < 0 { 32768 } else { 0 }
}

struct Finder<'a> {
    cache: Cache<'a>,
    points: Vec<Point>,
    map: HashMap<i32, usize>,
    heap: Vec<usize>,
    size: IVec3,
}

impl Finder<'_> {
    fn open(&mut self, at: IVec3) -> usize {
        *self.map.entry(hash(at)).or_insert_with(|| {
            self.points.push(Point {
                at,
                index: -1,
                total: 0.,
                next: 0.,
                target: 0.,
                previous: None,
                closed: false,
            });
            self.points.len() - 1
        })
    }

    // Path: a binary heap on the distance to the target.
    fn add(&mut self, p: usize) {
        self.heap.push(p);
        self.points[p].index = self.heap.len() as i32 - 1;
        self.sort_back(self.heap.len() - 1);
    }
    fn dequeue(&mut self) -> usize {
        let first = self.heap[0];
        let last = self.heap.pop().expect("not empty");
        if !self.heap.is_empty() {
            self.heap[0] = last;
            self.sort_forward(0);
        }
        self.points[first].index = -1;
        first
    }
    fn change(&mut self, p: usize, target: f32) {
        let old = self.points[p].target;
        self.points[p].target = target;
        let index = self.points[p].index as usize;
        if target < old {
            self.sort_back(index);
        } else {
            self.sort_forward(index);
        }
    }
    fn place(&mut self, at: usize, p: usize) {
        self.heap[at] = p;
        self.points[p].index = at as i32;
    }
    fn sort_back(&mut self, mut i: usize) {
        let p = self.heap[i];
        let target = self.points[p].target;
        while i > 0 {
            let parent = (i - 1) >> 1;
            let q = self.heap[parent];
            if target >= self.points[q].target {
                break;
            }
            self.place(i, q);
            i = parent;
        }
        self.place(i, p);
    }
    fn sort_forward(&mut self, mut i: usize) {
        let p = self.heap[i];
        let target = self.points[p].target;
        loop {
            let left = 1 + (i << 1);
            let right = left + 1;
            if left >= self.heap.len() {
                break;
            }
            let l = self.heap[left];
            let left_target = self.points[l].target;
            let (r, right_target) = match self.heap.get(right) {
                Some(&r) => (Some(r), self.points[r].target),
                None => (None, f32::INFINITY),
            };
            if left_target < right_target {
                if left_target >= target {
                    break;
                }
                self.place(i, l);
                i = left;
            } else {
                if right_target >= target {
                    break;
                }
                self.place(i, r.expect("finite"));
                i = right;
            }
        }
        self.place(i, p);
    }

    /// Pathfinder.getVerticalOffset: 1 for a free box, 0 if something solid or a closed door
    /// is in it, -1 for water and -2 for lava.
    fn free(&self, p: IVec3) -> i32 {
        for x in p.x..p.x + self.size.x {
            for y in p.y..p.y + self.size.y {
                for z in p.z..p.z + self.size.z {
                    let (id, meta) = self.cache.state(IVec3::new(x, y, z));
                    if id == 0 {
                        continue;
                    }
                    if matches!(id, block::WOOD_DOOR | block::IRON_DOOR) {
                        if meta & 4 == 0 {
                            return 0;
                        }
                    } else if block_update::solid(id) {
                        return 0;
                    } else if block_update::water(id) {
                        return -1;
                    } else if block_update::lava(id) {
                        return -2;
                    }
                }
            }
        }
        1
    }

    /// Pathfinder.getSafePoint: the cell beside, or `up` above it, then down to the ground
    /// unless that is more than three blocks or lava.
    fn safe(&mut self, mut p: IVec3, up: i32) -> Option<usize> {
        let mut point = None;
        if self.free(p) == 1 {
            point = Some(self.open(p));
        }
        if point.is_none() && up > 0 && self.free(p + IVec3::Y * up) == 1 {
            p.y += up;
            point = Some(self.open(p));
        }
        point?;
        let mut fell = 0;
        let mut below = 0;
        while p.y > 0 {
            below = self.free(p - IVec3::Y);
            if below != 1 {
                break;
            }
            fell += 1;
            if fell >= 4 {
                return None;
            }
            p.y -= 1;
            if p.y > 0 {
                point = Some(self.open(p));
            }
        }
        if below == -2 {
            return None;
        }
        point
    }

    fn options(&mut self, from: usize, end: usize, reach: f32) -> Vec<usize> {
        let at = self.points[from].at;
        let up = i32::from(self.free(at + IVec3::Y) == 1);
        let sides = [IVec3::Z, IVec3::NEG_X, IVec3::X, IVec3::NEG_Z];
        let found: Vec<Option<usize>> = sides.iter().map(|&s| self.safe(at + s, up)).collect();
        let target = self.points[end].at;
        found
            .into_iter()
            .flatten()
            .filter(|&p| !self.points[p].closed && distance(self.points[p].at, target) < reach)
            .collect()
    }

    fn search(&mut self, start: usize, end: usize, reach: f32) -> Option<Path> {
        let target = self.points[end].at;
        let d = distance(self.points[start].at, target);
        self.points[start].total = 0.;
        self.points[start].next = d;
        self.points[start].target = d;
        self.heap.clear();
        self.add(start);
        let mut nearest = start;
        while !self.heap.is_empty() {
            let current = self.dequeue();
            if self.points[current].at == target {
                return Some(self.path(current));
            }
            if distance(self.points[current].at, target) < distance(self.points[nearest].at, target)
            {
                nearest = current;
            }
            self.points[current].closed = true;
            for option in self.options(current, end, reach) {
                let total = self.points[current].total
                    + distance(self.points[current].at, self.points[option].at);
                let assigned = self.points[option].index >= 0;
                if !assigned || total < self.points[option].total {
                    let next = distance(self.points[option].at, target);
                    let point = &mut self.points[option];
                    point.previous = Some(current);
                    point.total = total;
                    point.next = next;
                    if assigned {
                        self.change(option, total + next);
                    } else {
                        self.points[option].target = total + next;
                        self.add(option);
                    }
                }
            }
        }
        (nearest != start).then(|| self.path(nearest))
    }

    fn path(&self, end: usize) -> Path {
        let mut points = vec![self.points[end].at];
        let mut p = end;
        while let Some(previous) = self.points[p].previous {
            points.push(self.points[previous].at);
            p = previous;
        }
        points.reverse();
        Path { points, index: 0 }
    }
}

/// World.getPathToEntity (`around` 16) and getEntityPathToXYZ (8): a path for the mob whose
/// box starts at `min` toward `to` (its x and z, and the bottom), no further than `reach`
/// from it.
pub(crate) fn find(
    terrain: &Terrain,
    position: DVec3,
    min: DVec3,
    (width, height): (f32, f32),
    to: DVec3,
    reach: f32,
    around: f32,
) -> Option<Path> {
    let centre = position.floor().as_ivec3();
    let r = (reach + around) as i32;
    let cache = Cache {
        terrain,
        min: ((centre.x - r) >> 4, (centre.z - r) >> 4),
        max: ((centre.x + r) >> 4, (centre.z + r) >> 4),
    };
    let size = IVec3::new(
        (width + 1.).floor() as i32,
        (height + 1.).floor() as i32,
        (width + 1.).floor() as i32,
    );
    let mut finder = Finder {
        cache,
        points: Vec::new(),
        map: HashMap::new(),
        heap: Vec::new(),
        size,
    };
    let start = finder.open(min.floor().as_ivec3());
    let half = f64::from(width / 2.);
    let end = finder.open(IVec3::new(
        (to.x - half).floor() as i32,
        to.y.floor() as i32,
        (to.z - half).floor() as i32,
    ));
    finder.search(start, end, reach)
}

#[cfg(test)]
mod tests;
