use core::hash::Hash;
use core::iter::FusedIterator;

use std::collections::hash_set::{self, HashSet};

use super::Query;

///////////////////////////////////////////////////////////////////////////////

/// A query that returns the distinct results of another query, in an
/// unspecified order.
///
/// This is equivalent to `SELECT DISTINCT` in SQL. Unlike
/// [`dedup`](super::dedup), the order of the results is unspecified and bears
/// no relation to the order in which the inner query returned them. If several
/// results compare equal, it is unspecified which one is retained.
///
/// All results of the inner query are collected when this query is executed.
/// The items must implement [`Eq`] and [`Hash`].
///
/// This query requires the `std` feature.
///
/// # Examples
///
/// ```no_run
/// # use pql::prelude::*;
/// let my_vec: Vec<&str> = vec!["rusty", "crab", "rusty", "ferris", "crab"];
///
/// // The order of the results is unspecified.
/// let mut results = my_vec.query(dedup_unstable(all)).copied();
/// assert_eq!(results.next(), Some("ferris"));
/// assert_eq!(results.next(), Some("rusty"));
/// assert_eq!(results.next(), Some("crab"));
/// assert_eq!(results.next(), None);
/// ```
#[derive(Debug, Clone)]
#[expect(non_camel_case_types)]
pub struct dedup_unstable<Q>(pub Q);

impl<'a, Q, T> Query<'a, T> for dedup_unstable<Q>
where
    T: ?Sized + 'a,
    Q: Query<'a, T>,
    Q::Output: IntoIterator,
    <Q::Output as IntoIterator>::Item: Eq + Hash,
{
    type Output = DedupUnstable<Q::Output>;

    fn execute(self, target: &'a T) -> Self::Output {
        let elements: HashSet<_> = self.0.execute(target).into_iter().collect();
        DedupUnstable(elements.into_iter())
    }
}

///////////////////////////////////////////////////////////////////////////////

/// An iterator over the results of a [`dedup_unstable`] query.
///
/// This `struct` is created by executing a [`dedup_unstable`] query. See its
/// documentation for more.
#[derive(Debug)]
pub struct DedupUnstable<Q>(hash_set::IntoIter<Q::Item>)
where
    Q: IntoIterator;

impl<Q> Iterator for DedupUnstable<Q>
where
    Q: IntoIterator,
    // HashSet requirement
    Q::Item: Eq + Hash,
{
    type Item = Q::Item;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

impl<Q> ExactSizeIterator for DedupUnstable<Q>
where
    Q: IntoIterator,
    Q::Item: Eq + Hash,
    Q::IntoIter: FusedIterator,
{
    #[inline]
    fn len(&self) -> usize {
        self.0.len()
    }
}

impl<Q> FusedIterator for DedupUnstable<Q>
where
    Q: IntoIterator,
    Q::Item: Eq + Hash,
    Q::IntoIter: FusedIterator,
{
}

///////////////////////////////////////////////////////////////////////////////

#[cfg(test)]
mod tests {
    use core::cell::Cell;
    use core::slice;

    use alloc::string::{String, ToString};
    use alloc::vec;
    use alloc::vec::Vec;

    use super::*;
    use crate::query::test_util::*;
    use crate::query::{Queryable, all, union};

    fn items(t: &[i32]) -> slice::Iter<'_, i32> {
        t.iter()
    }

    fn owned(t: &[i32]) -> impl Iterator<Item = i32> {
        t.iter().copied()
    }

    /// Output order is unspecified, so results are sorted before comparison.
    fn sorted<T: Ord>(iter: impl IntoIterator<Item = T>) -> Vec<T> {
        let mut v: Vec<T> = iter.into_iter().collect();
        v.sort();
        v
    }

    fn run(data: &[i32]) -> Vec<i32> {
        sorted(data.query(dedup_unstable(owned)))
    }

    /// Reference semantics: the set of distinct elements.
    fn reference<T: Ord + Clone>(data: &[T]) -> Vec<T> {
        let mut v = data.to_vec();
        v.sort();
        v.dedup();
        v
    }

    #[test]
    fn removes_duplicates() {
        assert_eq!(run(&[1, 2, 1, 3, 2, 1]), vec![1, 2, 3]);
    }

    #[test]
    fn output_contains_no_duplicates() {
        let data: Vec<i32> = (0..200).map(|i| i % 17).collect();
        let out: Vec<i32> = data
            .query(dedup_unstable(|t: &Vec<i32>| t.clone()))
            .collect();
        assert_eq!(out.len(), 17);
        assert_eq!(sorted(out), (0..17).collect::<Vec<_>>());
    }

    #[test]
    fn result_set_is_independent_of_input_order() {
        assert_eq!(run(&[1, 2, 3, 3]), run(&[3, 3, 2, 1]));
        assert_eq!(run(&[1, 2, 3, 3]), run(&[2, 3, 1, 3]));
    }

    #[test]
    fn empty_input() {
        assert_eq!(run(&[]), Vec::<i32>::new());
    }

    #[test]
    fn single_element() {
        assert_eq!(run(&[7]), vec![7]);
    }

    #[test]
    fn all_equal_collapses_to_one() {
        assert_eq!(run(&[4; 100]), vec![4]);
    }

    #[test]
    fn already_unique_keeps_every_element() {
        assert_eq!(run(&[4, 2, 3, 1]), vec![1, 2, 3, 4]);
    }

    #[test]
    fn handles_extreme_values() {
        let data = [i32::MAX, 0, i32::MIN, -1, i32::MAX, i32::MIN];
        assert_eq!(run(&data), vec![i32::MIN, -1, 0, i32::MAX]);
    }

    #[test]
    fn works_with_borrowed_items() {
        let data: &[i32] = &[2, 1, 2];
        assert_eq!(sorted(data.query(dedup_unstable(items))), vec![&1, &2]);
    }

    #[test]
    fn works_with_all() {
        let data = vec![3, 3, 1];
        assert_eq!(sorted(data.query(dedup_unstable(all))), vec![&1, &3]);
    }

    #[test]
    fn works_with_owned_strings() {
        let data = ["b", "a", "b", "c", "a"];
        let to_strings = |t: &[&str; 5]| t.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let out: Vec<String> = sorted(data.query(dedup_unstable(to_strings)));
        assert_eq!(out, vec!["a", "b", "c"]);
    }

    #[test]
    fn works_with_tuples() {
        let data = [(2, 'a'), (1, 'b'), (1, 'a'), (2, 'a'), (1, 'b')];
        let out = sorted(data.query(dedup_unstable(|t: &[(i32, char); 5]| *t)));
        assert_eq!(out, vec![(1, 'a'), (1, 'b'), (2, 'a')]);
    }

    #[test]
    fn works_with_hash_only_types() {
        // Implements `Eq + Hash` but not `Ord`.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        struct Id(u8);
        let data = [Id(1), Id(2), Id(1)];
        let out: Vec<Id> = data.query(dedup_unstable(|t: &[Id; 3]| *t)).collect();
        assert_eq!(out.len(), 2);
        assert!(out.contains(&Id(1)));
        assert!(out.contains(&Id(2)));
    }

    #[test]
    fn works_with_non_iterator_into_iterator_output() {
        let data = [1, 1];
        let out: Vec<_> = data.query(dedup_unstable(|t: &[i32; 2]| *t)).collect();
        assert_eq!(out, vec![1]);
        let out: Vec<_> = data
            .query(dedup_unstable(|t: &[i32; 2]| Some(t[0])))
            .collect();
        assert_eq!(out, vec![1]);
    }

    #[test]
    fn method_and_free_function_are_equivalent() {
        let data: &[i32] = &[3, 1, 3];
        let a = sorted(data.query(dedup_unstable(items)));
        let b = sorted(data.query(items.dedup_unstable()));
        assert_eq!(a, b);
    }

    #[test]
    fn execute_and_query_are_equivalent() {
        let data: &[i32] = &[3, 1, 3];
        let q = dedup_unstable(items);
        assert_eq!(sorted(q.clone().execute(data)), sorted(data.query(q)));
    }

    #[test]
    fn is_idempotent() {
        let data: &[i32] = &[5, 1, 5, 2, 1];
        let once = sorted(data.query(dedup_unstable(items)));
        let twice = sorted(data.query(dedup_unstable(dedup_unstable(items))));
        assert_eq!(once, twice);
    }

    #[test]
    fn matches_stable_dedup_as_a_set() {
        let data: &[i32] = &[5, 1, 5, 2, 1, 9, 0, 9];
        let stable: Vec<_> = data.query(crate::query::dedup(items)).collect();
        assert_eq!(sorted(data.query(dedup_unstable(items))), stable);
    }

    #[test]
    fn dedup_of_union_is_set_union() {
        let target: Pair = (&[2, 0, 2], &[1, 0]);
        let out = sorted(target.query(dedup_unstable(union(lhs, rhs))).copied());
        assert_eq!(out, vec![0, 1, 2]);
    }

    #[test]
    fn inner_query_executed_exactly_once() {
        let calls = Cell::new(0);
        let data: &[i32] = &[1, 1, 2];
        let q = |t: &[i32]| {
            calls.set(calls.get() + 1);
            t.to_vec()
        };
        assert_eq!(sorted(data.query(dedup_unstable(q))), vec![1, 2]);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn input_is_consumed_eagerly_on_execute() {
        let pulled = Cell::new(0);
        let data: &'static [i32] = &[1, 2, 3];
        let q = |t: &'static [i32]| t.iter().inspect(|_| pulled.set(pulled.get() + 1));
        let out = data.query(dedup_unstable(q));
        assert_eq!(pulled.get(), 3);
        assert_eq!(out.count(), 3);
        assert_eq!(pulled.get(), 3);
    }

    #[test]
    fn size_hint_is_exact() {
        let data: &[i32] = &[3, 1, 3, 2, 1];
        let out = data.query(dedup_unstable(items));
        assert_eq!(out.size_hint(), (3, Some(3)));
        assert_size_hint_exact_for_len(out, 3);
    }

    #[test]
    fn is_fused() {
        let data: &[i32] = &[1, 1];
        let mut out = data.query(dedup_unstable(items));
        assert_fused(&out);
        assert_eq!(out.next(), Some(&1));
        for _ in 0..5 {
            assert_eq!(out.next(), None);
        }
    }

    #[test]
    fn exhaustive_against_reference() {
        for_each_pair(|a, b| {
            let target: Pair = (a, b);
            let out = sorted(target.query(dedup_unstable(lhs)).copied());
            assert_eq!(out, reference(a));
            assert_size_hint_exact_for_len(target.query(dedup_unstable(lhs)), out.len());

            let mut both = a.to_vec();
            both.extend_from_slice(b);
            let out = sorted(target.query(dedup_unstable(union(lhs, rhs))).copied());
            assert_eq!(out, reference(&both));
        });
    }
}
