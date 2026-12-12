use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap},
    hash::Hash,
    mem::DropGuard,
};

/// Minimum heap key state for BinaryHeap
/// Inverts Ord/PartialOrd for the cost field for Dijkstra problems.
#[derive(Clone, PartialEq, Eq)]
pub struct HeapState<K, C>
where
    K: Clone + PartialEq + Eq + Hash,
    C: Copy + PartialOrd + Ord,
{
    pub key: K,
    pub cost: C,
}

impl<K, C> Ord for HeapState<K, C>
where
    K: Clone + PartialEq + Eq + Hash,
    C: Copy + PartialOrd + Ord,
{
    /// Reverse of the Ord impl for min heap
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.cmp(&self.cost)
    }
}

impl<K, C> PartialOrd for HeapState<K, C>
where
    K: Clone + PartialEq + Eq + Hash,
    C: Copy + PartialOrd + Ord,
{
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub struct Dijkstra<K, C>
where
    K: Clone + PartialEq + Eq + Hash,
    C: Copy + PartialOrd + Ord,
{
    heap: BinaryHeap<HeapState<K, C>>,
    distmap: HashMap<K, C>,
}

impl<K, C> Dijkstra<K, C>
where
    K: Clone + PartialEq + Eq + Hash,
    C: Copy + PartialOrd + Ord,
{
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Dijkstra {
            heap: BinaryHeap::new(),
            distmap: HashMap::new(),
        }
    }

    /// Consume the datastructure and return its parts.
    /// May be helpful for reusing existing heap and distance state for some problems.
    pub fn into_inner(self) -> (BinaryHeap<HeapState<K, C>>, HashMap<K, C>) {
        (self.heap, self.distmap)
    }

    pub fn pop(&mut self) -> Option<HeapState<K, C>> {
        self.heap.pop()
    }

    /// see: `push_bool` and `push_equal`
    pub fn push(&mut self, key: K, cost: C) {
        self.push_equal(key, cost);
    }

    /// Attempt to add key with cost to the heap.
    /// If it is a new key and cost, this returns true.
    /// If the key already exists with a higher cost, this returns true.
    /// If the key is already in with the same or lower cost, this will return false.
    ///
    /// If you need to handle equal costs, see `push_equal`
    pub fn push_bool(&mut self, key: K, cost: C) -> bool {
        matches!(self.push_equal(key, cost), Ordering::Less)
    }

    /// This is for weird problems where we need to track equivalent cost
    /// keys reachable for an older key.
    ///
    /// Returns Ordering::Less if the newest key path is lower cost than the old path one.
    /// Returns Ordering::Equal if both the new key path and old key path have the same cost.
    /// Returns Ordering::Greater if the new key path is higher cost.
    pub fn push_equal(&mut self, key: K, cost: C) -> Ordering {
        let mut ord = Ordering::Less;
        let d = DropGuard::new((), {
            let key = key.clone();
            |_| self.heap.push(HeapState { key, cost })
        });
        self.distmap
            .entry(key)
            .and_modify(|old| {
                ord = cost.cmp(old);
                if let Ordering::Less = ord {
                    *old = cost;
                } else {
                    DropGuard::dismiss(d);
                }
            })
            .or_insert(cost);
        ord
    }
}

pub struct DijkstraPath<K, C>
where
    K: Clone + PartialEq + Eq + Hash,
    C: Copy + PartialOrd + Ord,
{
    dij: Dijkstra<K, C>,
    pathmap: HashMap<K, K>,
}

impl<K, C> DijkstraPath<K, C>
where
    K: Clone + PartialEq + Eq + Hash,
    C: Copy + PartialOrd + Ord,
{
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        DijkstraPath {
            dij: Dijkstra::new(),
            pathmap: HashMap::new(),
        }
    }

    pub fn pop(&mut self) -> Option<HeapState<K, C>> {
        self.dij.pop()
    }

    pub fn push(&mut self, key: K, oldkey: K, cost: C) {
        if self.dij.push_bool(key.clone(), cost) {
            self.pathmap.insert(key, oldkey);
        }
    }

    pub fn push_init(&mut self, key: K, cost: C) {
        self.dij.push(key.clone(), cost);
    }

    pub fn path_from<'a>(&'a self, start: &'a K) -> DijkstraPathIter<'a, K> {
        DijkstraPathIter {
            first: true,
            start,
            pathmap: &self.pathmap,
        }
    }
}

pub struct DijkstraPathIter<'a, K>
where
    K: Eq + Hash,
{
    first: bool,
    start: &'a K,
    pathmap: &'a HashMap<K, K>,
}

impl<'a, K> Iterator for DijkstraPathIter<'a, K>
where
    K: Eq + Hash,
{
    type Item = &'a K;

    fn next(&mut self) -> Option<Self::Item> {
        if self.first {
            self.first = false;
            return Some(self.start);
        }
        self.start = self.pathmap.get(self.start)?;
        Some(self.start)
    }
}

#[cfg(test)]
mod test {
    use super::{DijkstraPath, HeapState};

    #[test]
    fn dij_path_test() {
        type Key = (i32, i32);
        type Cost = u32;
        const TARGET: Key = (5, 5);

        let mut dij = DijkstraPath::<Key, Cost>::new();
        dij.push_init((0, 0), 0);
        while let Some(HeapState { key, cost }) = dij.pop() {
            if key == TARGET {
                let path = dij.path_from(&key).copied().collect::<Vec<Key>>();
                assert_eq!(path, vec![(5, 5), (4, 4), (3, 3), (2, 2), (1, 1), (0, 0)]);
                return;
            }

            let (x, y) = key;
            [
                (x - 1, y - 1),
                (x, y - 1),
                (x + 1, y - 1),
                (x - 1, y),
                (x + 1, y),
                (x - 1, y + 1),
                (x, y + 1),
                (x + 1, y + 1),
            ]
            .into_iter()
            .for_each(|xy| dij.push(xy, key, cost + 1));
        }
        unreachable!();
    }
}
