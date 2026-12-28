//! Headless list operations. No egui types, per-record clones or implicit reordering.
use std::{cmp::Ordering, ops::Range};

/// A column may be absent from the sort, ascending or descending.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Direction {
    Ascending,
    Descending,
}

/// Sort priority is the position in this list. Equal rows retain input order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sort<K>(Vec<(K, Direction)>);

impl<K> Default for Sort<K> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<K: Eq> Sort<K> {
    pub fn columns(&self) -> &[(K, Direction)] {
        &self.0
    }

    pub fn direction(&self, key: &K) -> Option<Direction> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, d)| *d)
    }

    /// Set a column's direction explicitly. Existing priorities are preserved.
    pub fn set(&mut self, key: K, direction: Option<Direction>) {
        let at = self.0.iter().position(|(k, _)| *k == key);
        match (at, direction) {
            (Some(i), Some(d)) => self.0[i].1 = d,
            (None, Some(d)) => self.0.push((key, d)),
            (Some(i), None) => {
                self.0.remove(i);
            }
            _ => {}
        }
    }

    /// Cycle through ascending, descending and source order. Extend keeps the other keys.
    pub fn cycle(&mut self, key: K, extend: bool) {
        let next = match self.direction(&key) {
            None => Some(Direction::Ascending),
            Some(Direction::Ascending) => Some(Direction::Descending),
            Some(Direction::Descending) => None,
        };
        if !extend {
            self.0.clear();
        }
        self.set(key, next);
    }

    /// Filter first, then apply stable ordering. Cache this result between changes for large lists.
    pub fn rows<'a, T>(
        &self,
        source: &'a [T],
        mut include: impl FnMut(&T) -> bool,
        mut compare: impl FnMut(&K, &T, &T) -> Ordering,
    ) -> Vec<&'a T> {
        let mut rows: Vec<_> = source.iter().filter(|row| include(row)).collect();
        if !self.0.is_empty() {
            rows.sort_by(|a, b| {
                for (key, direction) in &self.0 {
                    let order = compare(key, a, b);
                    if !order.is_eq() {
                        return if *direction == Direction::Descending {
                            order.reverse()
                        } else {
                            order
                        };
                    }
                }
                Ordering::Equal
            });
        }
        rows
    }
}

/// Zero-based pagination. The empty set has no pages and uses 0..0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Page {
    index: usize,
    size: usize,
}
impl Page {
    pub fn new(size: usize) -> Self {
        Self {
            index: 0,
            size: size.max(1),
        }
    }
    pub fn index(self) -> usize {
        self.index
    }
    pub fn size(self) -> usize {
        self.size
    }
    pub fn count(self, total: usize) -> usize {
        total.div_ceil(self.size)
    }
    pub fn reset(&mut self) {
        self.index = 0;
    }
    pub fn go_to(&mut self, index: usize, total: usize) {
        self.index = index.min(self.count(total).saturating_sub(1));
    }
    /// Keep the previous first record on screen when the page size changes.
    pub fn resize(&mut self, size: usize, total: usize) {
        let first = self.index.saturating_mul(self.size);
        self.size = size.max(1);
        self.go_to(first / self.size, total);
    }
    pub fn range(&mut self, total: usize) -> Range<usize> {
        self.go_to(self.index, total);
        let start = self.index * self.size;
        start..start.saturating_add(self.size).min(total)
    }
    pub fn slice<'a, T>(&mut self, rows: &'a [T]) -> &'a [T] {
        &rows[self.range(rows.len())]
    }
}
