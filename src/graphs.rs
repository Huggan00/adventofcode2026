//! Breadth-first traversal of graphs defined by their outgoing neighbors.

use std::collections::{HashSet, VecDeque};
use std::hash::Hash;

/// An iterator over nodes in breadth-first order, visiting each node once.
pub struct BreadthFirst<N, F> {
    queue: VecDeque<N>,
    seen: HashSet<N>,
    neighbors: F,
}

/// Traverses nodes reachable from `start`, including `start` itself.
///
/// `neighbors` supplies outgoing nodes for each visited node. Each returned
/// neighbor iterator must be finite. Nodes at the same distance are visited in
/// the order supplied by `neighbors`.
///
/// Traversal is lazy, but retains all discovered nodes to avoid revisiting them.
/// Collecting the entire traversal only terminates if the reachable graph is
/// finite; use iterator methods such as `take` for an unbounded graph.
///
/// ```
/// use advent_of_code_2026::graphs::breadth_first;
///
/// let reachable: Vec<_> = breadth_first(0, |&node| match node {
///     0 => vec![1, 2],
///     1 => vec![2, 3],
///     _ => vec![],
/// }).collect();
/// assert_eq!(reachable, vec![0, 1, 2, 3]);
/// ```
pub fn breadth_first<N, F, I>(start: N, neighbors: F) -> BreadthFirst<N, F>
where
    N: Clone + Eq + Hash,
    F: FnMut(&N) -> I,
    I: IntoIterator<Item = N>,
{
    BreadthFirst {
        queue: VecDeque::from([start.clone()]),
        seen: HashSet::from([start]),
        neighbors,
    }
}

impl<N, F, I> Iterator for BreadthFirst<N, F>
where
    N: Clone + Eq + Hash,
    F: FnMut(&N) -> I,
    I: IntoIterator<Item = N>,
{
    type Item = N;

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.queue.pop_front()?;
        for neighbor in (self.neighbors)(&node) {
            if self.seen.insert(neighbor.clone()) {
                self.queue.push_back(neighbor);
            }
        }
        Some(node)
    }
}

#[cfg(test)]
mod tests {
    use super::breadth_first;

    #[test]
    fn visits_in_breadth_first_order_without_repeating_nodes() {
        let nodes: Vec<_> = breadth_first(0, |&node| match node {
            0 => vec![1, 2, 1],
            1 => vec![3, 0],
            2 => vec![3, 4],
            3 => vec![4],
            _ => vec![],
        })
        .collect();

        assert_eq!(nodes, vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn includes_an_isolated_start() {
        let nodes: Vec<_> = breadth_first(7, |_| Vec::<i32>::new()).collect();
        assert_eq!(nodes, vec![7]);
    }

    #[test]
    fn supports_partial_traversal_of_an_unbounded_graph() {
        let nodes: Vec<_> = breadth_first(0, |&node| [node + 1]).take(5).collect();
        assert_eq!(nodes, vec![0, 1, 2, 3, 4]);
    }
}
