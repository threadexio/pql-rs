use core::hash::Hash;
use core::iter::FusedIterator;

use std::collections::HashSet;

use super::Query;

///////////////////////////////////////////////////////////////////////////////

/// A query that returns the results of one query that are not returned by
/// another, in an unspecified order.
///
/// This query behaves like [`except`](super::except), except that the order of
/// the results is unspecified and bears no relation to the order in which
/// either query returned them. Duplicates in the first query are retained, and
/// a single equal result in the second query excludes all of them.
///
/// All results of the second query are collected when this query is executed;
/// the results of the first query are consumed lazily as the iterator is
/// advanced. The items must implement [`Eq`] and [`Hash`].
///
/// This query requires the `std` feature.
///
/// # Examples
///
/// ```no_run
/// # use pql::prelude::*;
/// # use std::collections::HashMap;
/// let my_map: HashMap<&str, &str> = HashMap::from_iter([
///   ("app", "serde"),
///   ("serde", "core"),
///   ("tokio", "core"),
///   ("core", "libc")
/// ]);
///
/// // Crates that no other crate depends on, in an unspecified order.
/// let mut results = my_map.query(except_unstable(keys, values)).copied();
/// assert_eq!(results.next(), Some("tokio"));
/// assert_eq!(results.next(), Some("app"));
/// assert_eq!(results.next(), None);
/// ```
#[derive(Debug, Clone)]
#[expect(non_camel_case_types)]
pub struct except_unstable<A, B>(pub A, pub B);

impl<'a, A, B, T> Query<'a, T> for except_unstable<A, B>
where
    T: ?Sized + 'a,
    A: Query<'a, T>,
    B: Query<'a, T>,
    A::Output: IntoIterator,
    B::Output: IntoIterator<Item = <A::Output as IntoIterator>::Item>,
    <A::Output as IntoIterator>::Item: Eq + Hash,
{
    type Output = ExceptUnstable<A::Output, B::Output>;

    fn execute(self, target: &'a T) -> Self::Output {
        ExceptUnstable {
            a: self.0.execute(target).into_iter(),
            b: self.1.execute(target).into_iter().collect(),
        }
    }
}

///////////////////////////////////////////////////////////////////////////////

/// An iterator over the results of a [`except_unstable`] query.
///
/// This `struct` is created by executing a [`except_unstable`] query. See its
/// documentation for more.
#[derive(Debug, Clone)]
pub struct ExceptUnstable<A, B>
where
    A: IntoIterator,
    B: IntoIterator<Item = A::Item>,
    A::Item: Eq + Hash,
{
    a: A::IntoIter,
    b: HashSet<B::Item>,
}

impl<A, B> Iterator for ExceptUnstable<A, B>
where
    A: IntoIterator,
    B: IntoIterator<Item = A::Item>,
    A::Item: Eq + Hash,
{
    type Item = A::Item;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let next = self.a.next()?;
            if !self.b.contains(&next) {
                return Some(next);
            }
        }
    }
}

impl<A, B> FusedIterator for ExceptUnstable<A, B>
where
    A: IntoIterator,
    B: IntoIterator<Item = A::Item>,
    A::IntoIter: FusedIterator,
    B::IntoIter: FusedIterator,
    A::Item: Eq + Hash,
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
    use crate::query::{Queryable, all, except, intersect_unstable, union};

    fn items(t: &[i32]) -> slice::Iter<'_, i32> {
        t.iter()
    }

    fn evens(t: &[i32]) -> impl Iterator<Item = &i32> + Clone {
        t.iter().filter(|x| **x % 2 == 0)
    }

    /// Output order is unspecified, so results are sorted before comparison.
    fn sorted<T: Ord>(iter: impl IntoIterator<Item = T>) -> Vec<T> {
        let mut v: Vec<T> = iter.into_iter().collect();
        v.sort();
        v
    }

    fn run(a: &[u8], b: &[u8]) -> Vec<u8> {
        let target: Pair = (a, b);
        sorted(target.query(except_unstable(lhs, rhs)).copied())
    }

    /// Reference semantics (as a multiset): every element of `a`, with
    /// multiplicity, that does not occur anywhere in `b`.
    fn reference(a: &[u8], b: &[u8]) -> Vec<u8> {
        sorted(a.iter().copied().filter(|x| !b.contains(x)))
    }

    #[test]
    fn removes_elements_present_in_right() {
        assert_eq!(run(&[1, 2, 3, 4], &[2, 4]), vec![1, 3]);
    }

    #[test]
    fn keeps_duplicates_from_left_that_are_not_in_right() {
        assert_eq!(run(&[1, 2, 1, 3, 1], &[2]), vec![1, 1, 1, 3]);
    }

    #[test]
    fn removes_every_occurrence_of_a_matching_element() {
        assert_eq!(run(&[1, 1, 1, 2], &[1]), vec![2]);
    }

    #[test]
    fn duplicates_in_right_do_not_matter() {
        assert_eq!(run(&[1, 2, 3], &[2, 2, 2]), run(&[1, 2, 3], &[2]));
    }

    #[test]
    fn elements_only_in_right_are_ignored() {
        assert_eq!(run(&[1, 2], &[3, 4, 5]), vec![1, 2]);
    }

    #[test]
    fn empty_left() {
        assert_eq!(run(&[], &[1, 2]), vec![]);
    }

    #[test]
    fn empty_right_returns_all_of_left() {
        assert_eq!(run(&[3, 1, 3], &[]), vec![1, 3, 3]);
    }

    #[test]
    fn both_empty() {
        assert_eq!(run(&[], &[]), vec![]);
    }

    #[test]
    fn right_superset_of_left_yields_nothing() {
        assert_eq!(run(&[1, 2, 2], &[0, 1, 2, 3]), vec![]);
    }

    #[test]
    fn except_self_is_empty() {
        let data: &[i32] = &[1, 2, 2, 3];
        assert_eq!(data.query(except_unstable(items, items)).count(), 0);
    }

    #[test]
    fn is_not_commutative() {
        assert_eq!(run(&[1, 2], &[2, 3]), vec![1]);
        assert_eq!(run(&[2, 3], &[1, 2]), vec![3]);
    }

    #[test]
    fn result_is_independent_of_input_order() {
        assert_eq!(run(&[1, 2, 3, 1], &[2]), run(&[1, 3, 1, 2], &[2]));
        assert_eq!(run(&[1, 2, 3], &[3, 2]), run(&[1, 2, 3], &[2, 3]));
    }

    #[test]
    fn combines_different_query_types() {
        let data: &[i32] = &[1, 2, 3, 4, 5, 6];
        let out = sorted(data.query(except_unstable(items, evens)).copied());
        assert_eq!(out, vec![1, 3, 5]);
    }

    #[test]
    fn works_with_all() {
        let data = vec![1, 2, 3];
        #[allow(clippy::ptr_arg)] // `all` needs a `Vec` target here
        fn last(t: &Vec<i32>) -> Option<&i32> {
            t.last()
        }
        assert_eq!(sorted(data.query(except_unstable(all, last))), vec![&1, &2]);
    }

    #[test]
    fn works_with_owned_strings() {
        let data = ["x", "y", "z", "y"];
        let strings = |t: &[&str; 4]| t.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let banned = |_: &[&str; 4]| vec!["y".to_string()];
        let out: Vec<String> = sorted(data.query(except_unstable(strings, banned)));
        assert_eq!(out, vec!["x", "z"]);
    }

    #[test]
    fn works_with_hash_only_types() {
        // Implements `Eq + Hash` but not `Ord`.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        struct Id(u8);
        let data = [Id(1), Id(2), Id(3), Id(2)];
        let right = |_: &[Id; 4]| [Id(2)];
        let out: Vec<Id> = data.query(except_unstable(|t: &[Id; 4]| *t, right)).collect();
        assert_eq!(out.len(), 2);
        assert!(out.contains(&Id(1)));
        assert!(out.contains(&Id(3)));
    }

    #[test]
    fn method_and_free_function_are_equivalent() {
        let data: &[i32] = &[1, 2, 3, 4];
        let a = sorted(data.query(except_unstable(items, evens)));
        let b = sorted(data.query(items.except_unstable(evens)));
        assert_eq!(a, b);
    }

    #[test]
    fn execute_and_query_are_equivalent() {
        let data: &[i32] = &[1, 2, 3, 4];
        let q = except_unstable(items, evens);
        assert_eq!(sorted(q.clone().execute(data)), sorted(data.query(q)));
    }

    #[test]
    fn matches_stable_except_as_a_multiset() {
        for_each_pair(|a, b| {
            let target: Pair = (a, b);
            let stable = sorted(target.query(except(lhs, rhs)));
            let unstable = sorted(target.query(except_unstable(lhs, rhs)));
            assert_eq!(stable, unstable);
        });
    }

    #[test]
    fn chained_except_equals_except_of_union() {
        for_each_pair(|a, b| {
            let target: Pair = (a, b);
            let single = sorted(target.query(except_unstable(lhs, rhs)));
            let chained = sorted(target.query(except_unstable(except_unstable(lhs, rhs), rhs)));
            let via_union = sorted(target.query(except_unstable(lhs, union(rhs, rhs))));
            assert_eq!(chained, single);
            assert_eq!(via_union, single);
        });
    }

    #[test]
    fn each_side_executed_exactly_once() {
        let data: &[i32] = &[1, 2, 3];
        let left_calls = Cell::new(0);
        let right_calls = Cell::new(0);
        let left = |t: &[i32]| {
            left_calls.set(left_calls.get() + 1);
            t.to_vec()
        };
        let right = |t: &[i32]| {
            right_calls.set(right_calls.get() + 1);
            t[1..2].to_vec()
        };
        assert_eq!(sorted(data.query(except_unstable(left, right))), vec![1, 3]);
        assert_eq!(left_calls.get(), 1);
        assert_eq!(right_calls.get(), 1);
    }

    #[test]
    fn right_is_consumed_on_execute() {
        let data: &'static [i32] = &[1, 2, 3, 4];
        let right_pulled = Cell::new(0);
        let right =
            |t: &'static [i32]| t[..1].iter().inspect(|_| right_pulled.set(right_pulled.get() + 1));
        let out = data.query(except_unstable(items, right));
        assert_eq!(right_pulled.get(), 1);
        assert_eq!(out.count(), 3);
        assert_eq!(right_pulled.get(), 1);
    }

    #[test]
    fn size_hint_is_valid_throughout_iteration() {
        for_each_pair(|a, b| {
            let target: Pair = (a, b);
            assert_size_hint_valid(target.query(except_unstable(lhs, rhs)));
        });
    }

    #[test]
    fn is_fused() {
        let target: Pair = (&[1, 2], &[2]);
        let mut out = target.query(except_unstable(lhs, rhs));
        assert_fused(&out);
        assert_eq!(out.next(), Some(&1));
        for _ in 0..5 {
            assert_eq!(out.next(), None);
        }
    }

    #[test]
    fn clone_mid_iteration_yields_same_remainder() {
        let target: Pair = (&[1, 2, 3, 4, 5], &[2, 4]);
        let mut out = target.query(except_unstable(lhs, rhs));
        let first = *out.next().unwrap();
        let copy = out.clone();
        let rest: Vec<_> = out.copied().collect();
        assert_eq!(copy.copied().collect::<Vec<_>>(), rest);
        let mut all_items = rest;
        all_items.push(first);
        assert_eq!(sorted(all_items), vec![1, 3, 5]);
    }

    #[test]
    fn exhaustive_against_reference() {
        for_each_pair(|a, b| {
            assert_eq!(run(a, b), reference(a, b), "a = {a:?}, b = {b:?}");
        });
    }

    #[test]
    fn exhaustive_partition_with_intersect_unstable() {
        for_each_pair(|a, b| {
            let target: Pair = (a, b);
            let mut minus: Vec<_> = target.query(except_unstable(lhs, rhs)).copied().collect();
            let mut inter: Vec<_> =
                target.query(intersect_unstable(lhs, rhs)).copied().collect();
            assert_eq!(minus.len() + inter.len(), a.len());
            assert!(minus.iter().all(|x| !inter.contains(x)));
            minus.append(&mut inter);
            assert_eq!(sorted(minus), sorted(a.iter().copied()));
        });
    }
}
