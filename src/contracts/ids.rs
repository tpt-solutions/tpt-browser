// SPDX-License-Identifier: MIT OR Apache-2.0
//! Identity contract (spec.txt §7.1).
//!
//! Three identifier spaces exist: `NodeId`, `BoxId` and `StyleId`. Each is a
//! distinct type, so an id from one space cannot be passed where another is
//! expected. Ids are generational: a removed slot keeps its generation, so a
//! stale id resolves to `None`. Slots are never reused for new values, so an
//! old id can never alias a new entry.

use alloc::vec::Vec;
use core::marker::PhantomData;

/// Common behaviour of the three generational id types.
pub trait ArenaId: Copy + Eq {
    /// Builds an id from its slot index and generation.
    fn from_parts(index: u32, generation: u32) -> Self;
    /// The slot index and generation of this id.
    fn parts(self) -> (u32, u32);
}

macro_rules! define_id {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name {
            index: u32,
            generation: u32,
        }

        impl ArenaId for $name {
            fn from_parts(index: u32, generation: u32) -> Self {
                Self { index, generation }
            }

            fn parts(self) -> (u32, u32) {
                (self.index, self.generation)
            }
        }
    };
}

define_id!(
    /// Document tree identity (`tpt-dom` or AppFront).
    NodeId
);
define_id!(
    /// Layout box identity (`tpt-layout` BoxTree arena).
    BoxId
);
define_id!(
    /// Computed style identity (`tpt-css` arena).
    StyleId
);

/// A generational arena keyed by one id space.
///
/// Insertion always appends a new slot. Removal empties the slot and bumps its
/// generation, and the slot is never reused. Lookup with a stale or foreign id
/// returns `None`.
#[derive(Debug)]
pub struct Arena<I: ArenaId, T> {
    slots: Vec<Slot<T>>,
    live: usize,
    _id: PhantomData<I>,
}

#[derive(Debug)]
struct Slot<T> {
    generation: u32,
    value: Option<T>,
}

impl<I: ArenaId, T> Default for Arena<I, T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<I: ArenaId, T> Arena<I, T> {
    /// An empty arena.
    pub fn new() -> Self {
        Self {
            slots: Vec::new(),
            live: 0,
            _id: PhantomData,
        }
    }

    /// Stores `value` in a new slot and returns its id.
    ///
    /// Panics if more than `u32::MAX` slots would be needed. Slots are never
    /// reused, so this is a hard limit.
    pub fn insert(&mut self, value: T) -> I {
        let index = u32::try_from(self.slots.len()).expect("arena slot index overflow");
        self.slots.push(Slot {
            generation: 0,
            value: Some(value),
        });
        self.live += 1;
        I::from_parts(index, 0)
    }

    /// Removes the value for `id`, returning it. Stale or unknown ids return `None`.
    pub fn remove(&mut self, id: I) -> Option<T> {
        let slot = self.slot_mut(id)?;
        let value = slot.value.take()?;
        slot.generation = slot.generation.wrapping_add(1);
        self.live -= 1;
        Some(value)
    }

    /// Shared access to the value for `id`.
    pub fn get(&self, id: I) -> Option<&T> {
        self.slot(id)?.value.as_ref()
    }

    /// Mutable access to the value for `id`.
    pub fn get_mut(&mut self, id: I) -> Option<&mut T> {
        self.slot_mut(id)?.value.as_mut()
    }

    /// Whether `id` refers to a live value.
    pub fn contains(&self, id: I) -> bool {
        self.get(id).is_some()
    }

    /// Number of live values.
    pub fn len(&self) -> usize {
        self.live
    }

    /// Whether the arena holds no live values.
    pub fn is_empty(&self) -> bool {
        self.live == 0
    }

    fn slot(&self, id: I) -> Option<&Slot<T>> {
        let (index, generation) = id.parts();
        let slot = self.slots.get(index as usize)?;
        (slot.generation == generation).then_some(slot)
    }

    fn slot_mut(&mut self, id: I) -> Option<&mut Slot<T>> {
        let (index, generation) = id.parts();
        let slot = self.slots.get_mut(index as usize)?;
        (slot.generation == generation).then_some(slot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_id_resolves_and_stale_id_resolves_to_none() {
        let mut nodes: Arena<NodeId, &str> = Arena::new();
        let a = nodes.insert("html");
        let b = nodes.insert("body");
        assert_eq!(nodes.get(a), Some(&"html"));
        assert_eq!(nodes.len(), 2);

        assert_eq!(nodes.remove(a), Some("html"));
        assert_eq!(nodes.get(a), None, "stale id must resolve to None");
        assert!(!nodes.contains(a));
        assert_eq!(nodes.get(b), Some(&"body"));
        assert_eq!(nodes.len(), 1);
    }

    #[test]
    fn removed_slot_is_not_reused() {
        let mut boxes: Arena<BoxId, u32> = Arena::new();
        let first = boxes.insert(1);
        boxes.remove(first);
        let second = boxes.insert(2);
        assert_ne!(first, second, "a new value must get a fresh id");
        assert_eq!(boxes.get(first), None);
        assert_eq!(boxes.get(second), Some(&2));
    }

    #[test]
    fn double_remove_returns_none_and_keeps_count() {
        let mut styles: Arena<StyleId, u8> = Arena::new();
        let s = styles.insert(7);
        assert_eq!(styles.remove(s), Some(7));
        assert_eq!(styles.remove(s), None);
        assert_eq!(styles.len(), 0);
        assert!(styles.is_empty());
    }

    #[test]
    fn foreign_index_resolves_to_none() {
        let arena: Arena<NodeId, u8> = Arena::new();
        let forged = NodeId::from_parts(5, 0);
        assert_eq!(arena.get(forged), None);
    }

    #[test]
    fn get_mut_updates_live_value_only() {
        let mut nodes: Arena<NodeId, u32> = Arena::new();
        let id = nodes.insert(1);
        *nodes.get_mut(id).expect("live") = 9;
        assert_eq!(nodes.get(id), Some(&9));
        nodes.remove(id);
        assert!(nodes.get_mut(id).is_none());
    }
}
