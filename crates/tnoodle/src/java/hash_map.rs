//! `java.util.HashMap<String, V>` with JDK 17 iteration order.
//!
//! Entries are kept in insertion order together with the table capacity the
//! JDK would have; iteration sorts them stably by bucket index. That equals
//! the JDK order because bucket lists keep insertion order and resize splits
//! keep relative order. Treeified buckets (9+ collisions at capacity >= 64)
//! are not emulated and panic, like `crate::scrambles::java_map_order`.
use crate::scrambles::java_string_hash;

const DEFAULT_INITIAL_CAPACITY: usize = 16;
const TREEIFY_THRESHOLD: usize = 8;
const MIN_TREEIFY_CAPACITY: usize = 64;

#[derive(Clone, Debug)]
pub struct JavaHashMap<V> {
    /// (key, value, spread hash) in insertion order.
    entries: Vec<(String, V, u32)>,
    /// Table length; 0 while the JDK table is still unallocated.
    capacity: usize,
    threshold: usize,
}

impl<V> Default for JavaHashMap<V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<V: PartialEq> PartialEq for JavaHashMap<V> {
    /// Map equality (order-insensitive), like `AbstractMap.equals`.
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().all(|(k, v)| other.get(k) == Some(v))
    }
}

fn spread(key: &str) -> u32 {
    let h = java_string_hash(key) as u32;
    h ^ (h >> 16)
}

/// HashMap.tableSizeFor.
fn table_size_for(cap: usize) -> usize {
    cap.max(1).next_power_of_two()
}

impl<V> JavaHashMap<V> {
    /// `new HashMap<>()`.
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            capacity: 0,
            threshold: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&self, key: &str) -> Option<&V> {
        self.entries
            .iter()
            .find(|(k, _, _)| k == key)
            .map(|(_, v, _)| v)
    }

    pub fn contains_key(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    fn resize(&mut self) {
        let old_cap = self.capacity;
        let old_thr = self.threshold;
        let mut new_thr = 0;
        let new_cap;
        if old_cap > 0 {
            new_cap = old_cap << 1;
            if old_cap >= DEFAULT_INITIAL_CAPACITY {
                new_thr = old_thr << 1;
            }
        } else if old_thr > 0 {
            new_cap = old_thr;
        } else {
            new_cap = DEFAULT_INITIAL_CAPACITY;
            new_thr = DEFAULT_INITIAL_CAPACITY * 3 / 4;
        }
        if new_thr == 0 {
            new_thr = (new_cap as f32 * 0.75) as usize;
        }
        self.capacity = new_cap;
        self.threshold = new_thr;
    }

    fn bucket_len(&self, hash: u32) -> usize {
        let mask = self.capacity as u32 - 1;
        self.entries
            .iter()
            .filter(|(_, _, h)| h & mask == hash & mask)
            .count()
    }

    /// `HashMap.put`; returns the previous value. Replacing keeps the position.
    pub fn put(&mut self, key: impl Into<String>, value: V) -> Option<V> {
        let key = key.into();
        if self.capacity == 0 {
            self.resize();
        }
        if let Some(e) = self.entries.iter_mut().find(|(k, _, _)| *k == key) {
            return Some(std::mem::replace(&mut e.1, value));
        }
        let hash = spread(&key);
        // putVal walks the bucket; binCount >= TREEIFY_THRESHOLD - 1 triggers treeifyBin.
        if self.bucket_len(hash) >= TREEIFY_THRESHOLD {
            assert!(
                self.capacity < MIN_TREEIFY_CAPACITY,
                "Java treeified HashMap bucket is not emulated"
            );
            self.entries.push((key, value, hash));
            self.resize();
        } else {
            self.entries.push((key, value, hash));
        }
        if self.entries.len() > self.threshold {
            self.resize();
        }
        None
    }

    /// `HashMap.remove`.
    pub fn remove(&mut self, key: &str) -> Option<V> {
        let i = self.entries.iter().position(|(k, _, _)| k == key)?;
        Some(self.entries.remove(i).1)
    }

    /// Iteration in JDK order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &V)> {
        let mask = self.capacity.max(1) as u32 - 1;
        let mut order: Vec<&(String, V, u32)> = self.entries.iter().collect();
        order.sort_by_key(|(_, _, h)| h & mask);
        order.into_iter().map(|(k, v, _)| (k.as_str(), v))
    }

    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.iter().map(|(k, _)| k)
    }
}

impl<V: Clone> JavaHashMap<V> {
    /// `new HashMap<>(other)`: pre-sized from the source size, then filled in
    /// the source's iteration order.
    pub fn copy_of(other: &Self) -> Self {
        let mut map = Self::new();
        map.put_all(other);
        map
    }

    /// `HashMap.putAll` (putMapEntries).
    pub fn put_all(&mut self, other: &Self) {
        let s = other.len();
        if s == 0 {
            return;
        }
        if self.capacity == 0 {
            let ft = s as f32 / 0.75f32 + 1.0f32;
            let t = ft as usize;
            if t > self.threshold {
                self.threshold = table_size_for(t);
            }
        } else {
            while s > self.threshold {
                self.resize();
            }
        }
        for (k, v) in other.iter() {
            self.put(k, v.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::JavaHashMap;

    fn keys(m: &JavaHashMap<()>) -> Vec<&str> {
        m.keys().collect()
    }

    #[test]
    fn svg_and_rect_attribute_order() {
        let mut m = JavaHashMap::new();
        for k in ["width", "height", "viewBox", "version", "xmlns"] {
            m.put(k, ());
        }
        assert_eq!(keys(&m), ["xmlns", "viewBox", "width", "version", "height"]);
        let mut m = JavaHashMap::new();
        for k in ["x", "y", "width", "height", "fill", "stroke"] {
            m.put(k, ());
        }
        assert_eq!(keys(&m), ["x", "width", "y", "fill", "stroke", "height"]);
    }

    #[test]
    fn growth_and_copy_capacity() {
        let names: Vec<String> = (0..13).map(|i| format!("k{i}")).collect();
        let mut m = JavaHashMap::new();
        for (i, n) in names.iter().enumerate() {
            m.put(n.clone(), ());
            assert_eq!(m.capacity, if i < 12 { 16 } else { 32 });
        }
        let mut twelve = JavaHashMap::new();
        for n in &names[..12] {
            twelve.put(n.clone(), ());
        }
        assert_eq!(twelve.capacity, 16);
        // 12 / 0.75 + 1 = 17 -> 32 for the copy constructor.
        assert_eq!(JavaHashMap::copy_of(&twelve).capacity, 32);
        assert_eq!(JavaHashMap::copy_of(&JavaHashMap::<()>::new()).capacity, 0);
    }
}
