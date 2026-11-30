//! Chunk generation off the game thread. ChunkProviderGenerate.provideChunk depends only on
//! the seed and the chunk, so a worker makes chunks ahead of the loading; reading the save,
//! populating and lighting stay on the game thread, in the order they would anyway.
use super::*;
use std::{
    collections::{HashMap, HashSet},
    sync::mpsc::{Receiver, Sender, channel},
};

/// How many chunks the worker is asked for at once, so a moving player's old asks don't pile up.
const IN_FLIGHT: usize = 16;

type Job = (Arc<Generator>, ChunkKey);

pub(super) struct Generating {
    jobs: Sender<Job>,
    made: Receiver<(Job, Arc<Chunk>, Duration)>,
    asked: HashSet<ChunkKey>,
    /// Chunks the worker has made, and the time it spent on them.
    pub(super) made_total: (u64, Duration),
    ready: HashMap<ChunkKey, (Arc<Generator>, Arc<Chunk>)>,
}

impl Generating {
    pub(super) fn new() -> Self {
        let (jobs, inbox) = channel::<Job>();
        let (outbox, made) = channel();
        // Without a worker the sends fail and every chunk is generated on the game thread.
        let _ = std::thread::Builder::new()
            .name("chunk generation".into())
            .spawn(move || {
                for (generator, key) in inbox {
                    let started = Instant::now();
                    let chunk = generator.chunk(key.0, key.1);
                    if outbox
                        .send(((generator, key), chunk, started.elapsed()))
                        .is_err()
                    {
                        break;
                    }
                }
            });
        Self {
            jobs,
            made,
            asked: HashSet::new(),
            made_total: (0, Duration::ZERO),
            ready: HashMap::new(),
        }
    }

    /// Takes in what the worker has made since.
    pub(super) fn collect(&mut self) {
        for ((generator, key), chunk, took) in self.made.try_iter() {
            self.made_total.0 += 1;
            self.made_total.1 += took;
            self.asked.remove(&key);
            self.ready.insert(key, (generator, chunk));
        }
    }

    /// Asks the worker for `key` from `generator`, unless it's already asked for or made, or
    /// enough are. False when there's no worker to ask.
    pub(super) fn ask(&mut self, generator: &Arc<Generator>, key: ChunkKey) -> bool {
        if self.asked.contains(&key) || self.made_by(generator, key) {
            return true;
        }
        if self.asked.len() >= IN_FLIGHT {
            return true;
        }
        if self.jobs.send((generator.clone(), key)).is_err() {
            return false;
        }
        self.asked.insert(key);
        true
    }

    #[cfg(test)]
    pub(super) fn waiting(&self, key: ChunkKey) -> bool {
        self.asked.contains(&key)
    }

    pub(super) fn made_by(&self, generator: &Arc<Generator>, key: ChunkKey) -> bool {
        self.ready
            .get(&key)
            .is_some_and(|(g, _)| Arc::ptr_eq(g, generator))
    }

    /// The chunk the worker made for `key` from `generator`, if it has.
    pub(super) fn take(&mut self, generator: &Arc<Generator>, key: ChunkKey) -> Option<Arc<Chunk>> {
        let (g, chunk) = self.ready.remove(&key)?;
        Arc::ptr_eq(&g, generator).then_some(chunk)
    }

    /// Forgets made chunks `keep` doesn't want.
    pub(super) fn retain(&mut self, keep: impl Fn(ChunkKey) -> bool) {
        self.ready.retain(|&key, _| keep(key));
    }
}

#[cfg(test)]
mod tests;
