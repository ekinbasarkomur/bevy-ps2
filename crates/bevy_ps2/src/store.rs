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
//!
//! One thing more, for what streams in and out in any order (the tiles of a large
//! world, see [`crate::Tiles`]): [`Store::free`] gives back one thing of `later` from the
//! middle. Its place is marked with unload number 0, which no id carries, and the next
//! [`Store::push`] made while reuse is on ([`Store::set_reuse`]) takes it again under a
//! new number. A game that never frees has none of that code.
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
    /// Unloads (and frees) so far (0: none yet). After 32 767 it starts again at 1: an
    /// id kept through that many unloads could be taken for a new one.
    round: u16,
    /// While on (a tile is being loaded), what a push does with a freed place: set by
    /// [`Store::set_reuse`]. A function kept here rather than a flag, so that a game
    /// that never streams links none of it.
    reuse: Option<fn(&mut Store<T>, T) -> u32>,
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
            reuse: None,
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
        if let Some(push_into_free) = self.reuse {
            return push_into_free(self, value);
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
        self.next_round();
    }

    /// [`Store::push`] while reuse is on: into the first place [`Store::free`] gave back
    /// (marked with unload number 0), or at the end if there is none. Reached only
    /// through the function [`Store::set_reuse`] keeps, so a game that never streams
    /// has none of it. (The places are found by looking, not kept in a list: a list
    /// would be one more thing for every store of every game to drop.)
    fn push_into_free(&mut self, value: T) -> u32 {
        let Some(place) = self.later.iter().position(|(round, _)| *round == 0) else {
            assert!(
                self.later.len() <= PLACE as usize,
                "more than 65 536 things loaded since the first unload"
            );
            self.later.push((self.round, value));
            return LATER | (self.round as u32) << 16 | (self.later.len() as u32 - 1);
        };
        self.later[place] = (self.round, value);
        LATER | (self.round as u32) << 16 | place as u32
    }

    /// Whether a push takes a freed place first.
    pub fn set_reuse(&mut self, on: bool) {
        self.reuse = on.then_some(Self::push_into_free as fn(&mut Store<T>, T) -> u32);
    }

    fn next_round(&mut self) {
        self.round = if self.round as u32 == ROUNDS {
            1
        } else {
            self.round + 1
        };
    }

    /// Gives back one thing loaded after the first unload, putting `empty` in its place
    /// (so that what it held is dropped now). Its id, and every copy of it, is stale
    /// from now on. Returns false, and does nothing, for an id that is stale already or
    /// was loaded before the first unload (those go only with [`Store::unload_since`]).
    #[inline]
    pub fn free(&mut self, id: u32, empty: T) -> bool {
        if self.get_later(id).is_none() {
            return false;
        }
        let place = (id & PLACE) as usize;
        self.later[place] = (0, empty);
        // A new number, so that what takes the place next is not this id's.
        self.next_round();
        true
    }

    /// Starts the second list if nothing has been unloaded yet, so that what is pushed
    /// from now on can be freed one by one ([`Store::free`]).
    #[inline]
    pub fn begin_later(&mut self) {
        if self.round == 0 {
            self.round = 1;
        }
    }

    /// Whether the thing with this id can be given back by [`Store::free`].
    #[inline]
    pub fn can_free(&self, id: u32) -> bool {
        self.get_later(id).is_some()
    }

    /// Everything held, oldest first.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.first.iter().chain(
            self.later
                .iter()
                .filter(|(round, _)| *round != 0)
                .map(|(_, value)| value),
        )
    }

    /// How many things are held.
    pub fn len(&self) -> usize {
        self.first.len() + self.later.iter().filter(|(round, _)| *round != 0).count()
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
    fn one_thing_can_be_freed_from_the_middle_and_its_place_taken_again() {
        let mut store = Store::default();
        let kept = store.push('k');
        store.begin_later();
        let (a, b, c) = (store.push('a'), store.push('b'), store.push('c'));
        // Before the first unload: not freed one by one.
        assert!(!store.free(kept, ' '));
        assert!(store.free(b, ' '));
        assert!(!store.free(b, ' '));
        assert_eq!(store.get(b), None);
        assert_eq!(store.len(), 3);
        assert_eq!(store.iter().copied().collect::<Vec<_>>(), ['k', 'a', 'c']);
        // Without reuse a push goes to the end; with it, into the freed place.
        let d = store.push('d');
        assert_ne!(d & PLACE, b & PLACE);
        store.set_reuse(true);
        let e = store.push('e');
        assert_eq!(e & PLACE, b & PLACE);
        assert_ne!(e, b);
        assert_eq!((store.get(b), store.get(e)), (None, Some(&'e')));
        assert_eq!(
            (store.get(a), store.get(c), store.get(d)),
            (Some(&'a'), Some(&'c'), Some(&'d'))
        );
        // An unload past a freed place forgets it.
        let mark = store.mark();
        let f = store.push('f');
        assert!(store.free(f, ' '));
        store.unload_since(mark);
        assert!(store.later.iter().all(|(round, _)| *round != 0));
        assert_eq!(store.len(), 5);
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
