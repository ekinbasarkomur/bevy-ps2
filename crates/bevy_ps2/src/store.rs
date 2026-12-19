//! Numbered things that can be unloaded: what is behind [`MeshId`](crate::MeshId),
//! [`TextureId`](crate::TextureId), [`FontId`](crate::FontId) and
//! [`SceneId`](crate::SceneId).
//!
//! Unloading follows one rule everywhere, the one video memory needs: take a mark, load
//! things, and later give back *everything loaded since the mark* at once.
//!
//! An id must not come to mean something else. Looking one up must also cost nothing
//! more than before in a game that never unloads, because the renderer does it for every
//! mesh, every frame. Both are had with two lists:
//!
//! - Until the first unload, things go into `first` and an id is simply the place in
//!   that list, as it always was. A lookup is one bounds-checked index.
//! - The first unload cuts `first` back to the mark, and from then on it never grows
//!   again: an id of something cut off is past its end for good.
//! - Everything loaded after that goes into `later`. Its ids have the top bit set (so
//!   they are past the end of `first` too, and only then is the second list looked at)
//!   and carry the number of the unload they were loaded after. Places in `later` are
//!   used again, but an id whose number does not match what is there now is stale.
//!
//! A stale id gets `None`: the renderer draws nothing for it.
use alloc::vec::Vec;

/// Set in the ids of things loaded after the first unload.
const LATER: u32 = 1 << 31;
/// The low bits of such an id: the place in `later`.
const PLACE: u32 = 0xFFFF;
/// The bits in between: which unload it was loaded after, 1..=32767.
const ROUNDS: u32 = 0x7FFF;

pub(crate) struct Store<T> {
    first: Vec<T>,
    /// Each with the number of the unload it was loaded after.
    later: Vec<(u16, T)>,
    /// Unloads so far (0: none yet). After 32 767 it starts again at 1: an id kept
    /// through that many unloads could be taken for a new one.
    round: u16,
}

/// What a [`Store`] held at some moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StoreMark {
    first: u32,
    later: u32,
}

impl<T> Default for Store<T> {
    fn default() -> Self {
        Store {
            first: Vec::new(),
            later: Vec::new(),
            round: 0,
        }
    }
}

impl<T> Store<T> {
    /// Keeps `value` and returns its id.
    pub fn push(&mut self, value: T) -> u32 {
        if self.round == 0 {
            self.first.push(value);
            return self.first.len() as u32 - 1;
        }
        assert!(
            self.later.len() <= PLACE as usize,
            "more than 65 536 things loaded since the first unload"
        );
        self.later.push((self.round, value));
        LATER | (self.round as u32) << 16 | (self.later.len() as u32 - 1)
    }

    /// The thing with this id, or `None` if it has been unloaded.
    #[inline]
    pub fn get(&self, id: u32) -> Option<&T> {
        match self.first.get(id as usize) {
            Some(value) => Some(value),
            None => self.get_later(id),
        }
    }

    #[inline]
    pub fn get_mut(&mut self, id: u32) -> Option<&mut T> {
        match self.first.get_mut(id as usize) {
            Some(value) => Some(value),
            None => self.later_mut(id),
        }
    }

    #[inline(never)]
    fn get_later(&self, id: u32) -> Option<&T> {
        if id & LATER == 0 {
            return None;
        }
        let (round, value) = self.later.get((id & PLACE) as usize)?;
        (*round as u32 == id >> 16 & ROUNDS).then_some(value)
    }

    #[inline(never)]
    fn later_mut(&mut self, id: u32) -> Option<&mut T> {
        if id & LATER == 0 {
            return None;
        }
        let (round, value) = self.later.get_mut((id & PLACE) as usize)?;
        (*round as u32 == id >> 16 & ROUNDS).then_some(value)
    }

    /// What is held now, for [`Store::unload_since`].
    pub fn mark(&self) -> StoreMark {
        StoreMark {
            first: self.first.len() as u32,
            later: self.later.len() as u32,
        }
    }

    /// Drops everything pushed since `mark` was taken. Their ids are stale from now on.
    pub fn unload_since(&mut self, mark: StoreMark) {
        self.first.truncate(mark.first as usize);
        self.later.truncate(mark.later as usize);
        self.round = if self.round as u32 == ROUNDS {
            1
        } else {
            self.round + 1
        };
    }

    /// Everything held, oldest first.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.first
            .iter()
            .chain(self.later.iter().map(|(_, value)| value))
    }

    /// How many things are held.
    pub fn len(&self) -> usize {
        self.first.len() + self.later.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn before_any_unload_an_id_is_the_place_in_the_list() {
        let mut store = Store::default();
        assert_eq!(store.push('a'), 0);
        assert_eq!(store.push('b'), 1);
        assert_eq!(store.get(1), Some(&'b'));
        assert_eq!(store.get(2), None);
        assert_eq!(store.len(), 2);
    }

    #[test]
    fn what_was_loaded_since_the_mark_goes_and_the_rest_stays() {
        let mut store = Store::default();
        let kept = store.push('k');
        let mark = store.mark();
        let (a, b) = (store.push('a'), store.push('b'));
        store.unload_since(mark);
        assert_eq!(store.get(kept), Some(&'k'));
        assert_eq!((store.get(a), store.get(b)), (None, None));
        assert_eq!(store.len(), 1);
    }

    #[test]
    fn a_stale_id_never_names_what_was_loaded_in_its_place() {
        let mut store = Store::default();
        let mark = store.mark();
        let old = store.push('a');
        store.unload_since(mark);
        // The first thing after the first unload: the old id still finds nothing.
        let new = store.push('b');
        assert_ne!(old, new);
        assert_eq!((store.get(old), store.get(new)), (None, Some(&'b')));
        // And again: the place in the second list is used again, under another number.
        let mark = store.mark();
        let second = store.push('c');
        store.unload_since(mark);
        let third = store.push('d');
        assert_eq!(second & PLACE, third & PLACE);
        assert_eq!((store.get(second), store.get(third)), (None, Some(&'d')));
        assert_eq!(store.get(new), Some(&'b'));
        *store.get_mut(third).unwrap() = 'e';
        assert_eq!(store.get(third), Some(&'e'));
        assert_eq!(store.get_mut(second), None);
    }

    #[test]
    fn marks_nest_like_a_stack() {
        let mut store = Store::default();
        let outer = store.mark();
        let a = store.push(1);
        let inner = store.mark();
        let b = store.push(2);
        store.unload_since(inner);
        assert_eq!((store.get(a), store.get(b)), (Some(&1), None));
        let c = store.push(3);
        assert_eq!(store.get(c), Some(&3));
        store.unload_since(outer);
        assert_eq!((store.get(a), store.get(c)), (None, None));
        assert_eq!(store.len(), 0);
    }

    #[test]
    fn the_unload_count_starts_again_without_reaching_zero() {
        let mut store = Store::default();
        let mark = store.mark();
        for _ in 0..40_000 {
            store.unload_since(mark);
        }
        assert!(store.round >= 1);
        // Still in the second list: an id from before the first unload stays stale.
        let id = store.push('x');
        assert!(id & LATER != 0);
        assert_eq!(store.get(0), None);
        assert_eq!(store.get(id), Some(&'x'));
    }
}
