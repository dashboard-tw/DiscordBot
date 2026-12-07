//! A small in-memory cache with a lifetime per entry and a limit on total size.
//!
//! Used for things that are cheap to keep and costly to redo, such as rendered charts and
//! downloaded images. Entries expire after `ttl`; when the size limit is reached the oldest
//! entries go first.

use std::{
    collections::HashMap,
    hash::Hash,
    sync::{Mutex, MutexGuard},
    time::{Duration, Instant},
};

struct Slot<V> {
    value: V,
    size: usize,
    stored: Instant,
}

pub struct TtlCache<K, V> {
    ttl: Duration,
    max_bytes: usize,
    slots: Mutex<HashMap<K, Slot<V>>>,
}

impl<K: Eq + Hash + Clone, V: Clone> TtlCache<K, V> {
    /// A cache whose entries live for `ttl` and take at most `max_bytes` together.
    pub fn new(ttl: Duration, max_bytes: usize) -> Self {
        Self {
            ttl,
            max_bytes,
            slots: Mutex::new(HashMap::new()),
        }
    }

    /// The value stored under `key`, if it has not expired.
    pub fn get(&self, key: &K) -> Option<V> {
        let mut slots = self.lock();
        match slots.get(key) {
            Some(slot) if slot.stored.elapsed() < self.ttl => Some(slot.value.clone()),
            Some(_) => {
                slots.remove(key);
                None
            }
            None => None,
        }
    }

    /// Stores `value`, which takes about `size` bytes. A value larger than the whole cache is
    /// not stored.
    pub fn insert(&self, key: K, value: V, size: usize) {
        if size > self.max_bytes {
            return;
        }
        let mut slots = self.lock();
        slots.remove(&key);
        slots.retain(|_, slot| slot.stored.elapsed() < self.ttl);
        let mut total: usize = slots.values().map(|slot| slot.size).sum();
        while total + size > self.max_bytes {
            let Some(oldest) = slots
                .iter()
                .min_by_key(|(_, slot)| slot.stored)
                .map(|(key, _)| key.clone())
            else {
                break;
            };
            if let Some(slot) = slots.remove(&oldest) {
                total -= slot.size;
            }
        }
        slots.insert(
            key,
            Slot {
                value,
                size,
                stored: Instant::now(),
            },
        );
    }

    /// How many entries are stored, expired ones included.
    pub fn len(&self) -> usize {
        self.lock().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<K, Slot<V>>> {
        // Nothing here can leave the map half-updated, so a poisoned lock is still usable.
        self.slots.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::TtlCache;
    use std::time::Duration;

    #[test]
    fn values_are_returned_until_they_expire() {
        let cache = TtlCache::new(Duration::from_millis(50), 100);
        cache.insert("a", 1, 10);
        assert_eq!(cache.get(&"a"), Some(1));
        assert_eq!(cache.get(&"b"), None);
        std::thread::sleep(Duration::from_millis(60));
        assert_eq!(cache.get(&"a"), None);
        assert!(cache.is_empty(), "expired entries are dropped when read");
    }

    #[test]
    fn the_oldest_entries_make_room_for_new_ones() {
        let cache = TtlCache::new(Duration::from_secs(60), 100);
        cache.insert("a", 1, 40);
        std::thread::sleep(Duration::from_millis(2));
        cache.insert("b", 2, 40);
        std::thread::sleep(Duration::from_millis(2));
        cache.insert("c", 3, 40);
        assert_eq!(cache.get(&"a"), None, "oldest goes first");
        assert_eq!(cache.get(&"b"), Some(2));
        assert_eq!(cache.get(&"c"), Some(3));
        // Replacing a key does not count its old size twice.
        cache.insert("c", 4, 40);
        assert_eq!(cache.get(&"b"), Some(2));
        assert_eq!(cache.get(&"c"), Some(4));
    }

    #[test]
    fn values_larger_than_the_cache_are_not_stored() {
        let cache = TtlCache::new(Duration::from_secs(60), 100);
        cache.insert("a", 1, 10);
        cache.insert("big", 2, 101);
        assert_eq!(cache.get(&"big"), None);
        assert_eq!(cache.get(&"a"), Some(1));
    }
}
