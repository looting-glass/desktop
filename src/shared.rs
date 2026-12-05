//! A value many threads read and a few change, such as the live config: readers take the value as
//! it is, an `Arc` that's cheap to clone and doesn't change under them, and a change swaps in a
//! new one. The lock is held only to swap, never while a reader uses what it took.

use std::sync::{Arc, RwLock};

pub struct Shared<T>(RwLock<Arc<T>>);

impl<T: Clone> Shared<T> {
    pub fn new(value: T) -> Shared<T> {
        Shared(RwLock::new(Arc::new(value)))
    }

    /// The value as it is now.
    pub fn get(&self) -> Arc<T> {
        self.0.read().unwrap().clone()
    }

    /// Change the value and return it changed. Readers who took it before keep the old one; it's
    /// copied only while one of them still holds it.
    pub fn update(&self, change: impl FnOnce(&mut T)) -> Arc<T> {
        let mut live = self.0.write().unwrap();
        change(Arc::make_mut(&mut live));
        live.clone()
    }

    /// Put the value `next` makes from the current one in its place. Both happen under the lock,
    /// so no change made meanwhile is lost. Returns what it replaced, for `undo`.
    pub fn replace(&self, next: impl FnOnce(&T) -> T) -> Replaced<T> {
        let mut live = self.0.write().unwrap();
        let next = Arc::new(next(&live));
        Replaced { previous: std::mem::replace(&mut *live, next.clone()), next }
    }

    /// Put back what `replaced` replaced, unless the value was changed since: that change was
    /// made to the new value and would be lost.
    pub fn undo(&self, replaced: Replaced<T>) {
        let mut live = self.0.write().unwrap();
        if Arc::ptr_eq(&live, &replaced.next) {
            *live = replaced.previous;
        }
    }
}

/// A `Shared::replace`: the value it put in, and the one it replaced.
pub struct Replaced<T> {
    pub next: Arc<T>,
    previous: Arc<T>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reader_keeps_what_it_took_while_a_change_lands() {
        let live = Shared::new(vec![1]);
        let before = live.get();
        let after = live.update(|v| v.push(2));
        assert_eq!(*before, [1], "taken before the change: still as it was");
        assert_eq!(*after, [1, 2]);
        assert_eq!(*live.get(), [1, 2]);
    }

    #[test]
    fn a_replaced_value_can_be_put_back() {
        let live = Shared::new(1);
        let replaced = live.replace(|old| old + 1);
        assert_eq!((*replaced.next, *live.get()), (2, 2));
        live.undo(replaced);
        assert_eq!(*live.get(), 1);
    }

    #[test]
    fn a_change_made_since_isnt_undone() {
        let live = Shared::new(vec![1]);
        let replaced = live.replace(|_| vec![2]);
        live.update(|v| v.push(3));
        live.undo(replaced);
        assert_eq!(*live.get(), [2, 3]);
    }
}
