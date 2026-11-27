//! Fast, non-cryptographic 64-bit FxHash for internal integer/tuple maps and
//! sets on hot recording and submission paths.
//!
//! Never use this for attacker-controlled keys; it is strictly for internal
//! GPU/CPU address, slot, pointer, and descriptor-word caches where
//! `std::collections::hash_map::RandomState` (SipHash-1-3) adds overhead.

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

const K: u64 = 0x517c_c1b7_2722_0a95;

#[derive(Default, Clone, Copy)]
pub(crate) struct FxHasher {
    hash: u64,
}

impl FxHasher {
    #[inline]
    fn add(&mut self, word: u64) {
        self.hash = (self.hash.rotate_left(5) ^ word).wrapping_mul(K);
    }
}

impl Hasher for FxHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.hash
    }

    #[inline]
    fn write(&mut self, mut bytes: &[u8]) {
        while bytes.len() >= 8 {
            let word = u64::from_ne_bytes([
                bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
            ]);
            self.add(word);
            bytes = &bytes[8..];
        }
        if bytes.len() >= 4 {
            let word = u32::from_ne_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
            self.add(u64::from(word));
            bytes = &bytes[4..];
        }
        if bytes.len() >= 2 {
            let word = u16::from_ne_bytes([bytes[0], bytes[1]]);
            self.add(u64::from(word));
            bytes = &bytes[2..];
        }
        if let Some(&b) = bytes.first() {
            self.add(u64::from(b));
        }
    }

    #[inline]
    fn write_u8(&mut self, i: u8) {
        self.add(u64::from(i));
    }

    #[inline]
    fn write_u16(&mut self, i: u16) {
        self.add(u64::from(i));
    }

    #[inline]
    fn write_u32(&mut self, i: u32) {
        self.add(u64::from(i));
    }

    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.add(i);
    }

    #[inline]
    fn write_u128(&mut self, i: u128) {
        self.add(i as u64);
        self.add((i >> 64) as u64);
    }

    #[inline]
    fn write_usize(&mut self, i: usize) {
        self.add(i as u64);
    }
}

pub(crate) type FxBuildHasher = BuildHasherDefault<FxHasher>;
pub(crate) type FxHashMap<K, V> = HashMap<K, V, FxBuildHasher>;
pub(crate) type FxHashSet<K> = HashSet<K, FxBuildHasher>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::Hash;

    #[test]
    fn hashes_tuples_and_bytes_deterministically() {
        let hash_of = |v: &(u64, u32, bool)| {
            let mut h = FxHasher::default();
            v.hash(&mut h);
            h.finish()
        };
        let a = hash_of(&(0x1000_0000, 64, false));
        let b = hash_of(&(0x1000_0000, 64, true));
        let c = hash_of(&(0x1000_1000, 64, false));
        assert_eq!(a, hash_of(&(0x1000_0000, 64, false)));
        assert_ne!(a, b);
        assert_ne!(a, c);
        assert_ne!(b, c);
    }

    #[test]
    fn map_and_set_basic_ops() {
        let mut m: FxHashMap<(usize, u64), u32> = FxHashMap::default();
        for i in 0u32..500 {
            m.insert((i as usize * 32, u64::from(i) * 4096), i);
        }
        for i in 0u32..500 {
            assert_eq!(m.get(&(i as usize * 32, u64::from(i) * 4096)), Some(&i));
        }
        let mut s: FxHashSet<(usize, usize, usize)> = FxHashSet::default();
        assert!(s.insert((1, 2, 3)));
        assert!(!s.insert((1, 2, 3)));
    }
}
