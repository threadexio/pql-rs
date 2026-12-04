use core::iter::FusedIterator;

use alloc::collections::BTreeSet;

use super::Query;

///////////////////////////////////////////////////////////////////////////////

/// A query that returns the results of one query that are not returned by
/// another.
///
/// Both queries are executed against the same target. The resulting iterator
/// yields every result of the first query that is not equal to any result of
/// the second query, in the order in which the first query returned them.
///
/// Duplicates in the first query are retained, and a single equal result in the
/// second query excludes all of them. This differs from both `EXCEPT` in SQL,
/// which removes duplicates, and `EXCEPT ALL`, which excludes only as many
/// duplicates as the second query returns.
///
/// All results of the second query are collected when this query is executed;
/// the results of the first query are consumed lazily as the iterator is
/// advanced. The items must implement [`Ord`].
#[cfg_attr(
    feature = "std",
    doc = "For items that implement [`Hash`](core::hash::Hash) but not [`Ord`], see"
)]
#[cfg_attr(feature = "std", doc = "[`except_unstable`](super::except_unstable).")]
///
/// This query requires the `alloc` feature.
///
/// # Examples
///
/// ```
/// # use pql::prelude::*;
/// # use std::collections::BTreeMap;
/// let my_map: BTreeMap<&str, &str> = BTreeMap::from_iter([
///   ("app", "serde"),
///   ("serde", "core"),
///   ("tokio", "core"),
///   ("core", "libc")
/// ]);
///
/// // Crates that no other crate depends on.
/// let mut results = my_map.query(except(keys, values)).copied();
/// assert_eq!(results.next(), Some("app"));
/// assert_eq!(results.next(), Some("tokio"));
/// assert_eq!(results.next(), None);
/// ```
#[derive(Debug, Clone)]
#[expect(non_camel_case_types)]
pub struct except<A, B>(pub A, pub B);

impl<'a, A, B, T> Query<'a, T> for except<A, B>
where
    T: ?Sized + 'a,
    A: Query<'a, T>,
    B: Query<'a, T>,
    A::Output: IntoIterator,
    B::Output: IntoIterator<Item = <A::Output as IntoIterator>::Item>,
    <A::Output as IntoIterator>::Item: Ord,
{
    type Output = Except<A::Output, B::Output>;

    fn execute(self, target: &'a T) -> Self::Output {
        Except {
            a: self.0.execute(target).into_iter(),
            b: self.1.execute(target).into_iter().collect(),
        }
    }
}

///////////////////////////////////////////////////////////////////////////////

/// An iterator over the results of a [`except`] query.
///
/// This `struct` is created by executing a [`except`] query. See its
/// documentation for more.
#[derive(Debug, Clone)]
pub struct Except<A, B>
where
    A: IntoIterator,
    B: IntoIterator<Item = A::Item>,
{
    a: A::IntoIter,
    b: BTreeSet<B::Item>,
}

impl<A, B> Iterator for Except<A, B>
where
    A: IntoIterator,
    B: IntoIterator<Item = A::Item>,
    A::Item: Ord,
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

impl<A, B> FusedIterator for Except<A, B>
where
    A: IntoIterator,
    B: IntoIterator<Item = A::Item>,
    A::Item: Ord,
    A::IntoIter: FusedIterator,
    B::IntoIter: FusedIterator,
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
    use crate::query::{Queryable, all, intersect, union};

    fn items(t: &[i32]) -> slice::Iter<'_, i32> {
        t.iter()
    }

    fn evens(t: &[i32]) -> impl Iterator<Item = &i32> + Clone {
        t.iter().filter(|x| **x % 2 == 0)
    }

    fn run(a: &[u8], b: &[u8]) -> Vec<u8> {
        let target: Pair = (a, b);
        target.query(except(lhs, rhs)).copied().collect()
    }

    /// Reference semantics: every element of `a` (in order, with
    /// multiplicity) that does not occur anywhere in `b`.
    fn reference(a: &[u8], b: &[u8]) -> Vec<u8> {
        a.iter().copied().filter(|x| !b.contains(x)).collect()
    }

    #[test]
    fn removes_elements_present_in_right() {
        assert_eq!(run(&[1, 2, 3, 4], &[2, 4]), vec![1, 3]);
    }

    #[test]
    fn preserves_left_order() {
        assert_eq!(run(&[5, 1, 4, 2, 3], &[4]), vec![5, 1, 2, 3]);
        assert_eq!(run(&[9, 8, 7, 6], &[]), vec![9, 8, 7, 6]);
    }

    #[test]
    fn keeps_duplicates_from_left_that_are_not_in_right() {
        assert_eq!(run(&[1, 2, 1, 3, 1], &[2]), vec![1, 1, 3, 1]);
    }

    #[test]
    fn removes_every_occurrence_of_a_matching_element() {
        // Not multiset subtraction: one occurrence in `b` removes all in `a`.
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
    fn empty_right_returns_left_unchanged() {
        assert_eq!(run(&[3, 1, 3], &[]), vec![3, 1, 3]);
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
        assert_eq!(data.query(except(items, items)).count(), 0);
    }

    #[test]
    fn is_not_commutative() {
        assert_eq!(run(&[1, 2], &[2, 3]), vec![1]);
        assert_eq!(run(&[2, 3], &[1, 2]), vec![3]);
    }

    #[test]
    fn combines_different_query_types() {
        let data: &[i32] = &[1, 2, 3, 4, 5, 6];
        let out: Vec<_> = data.query(except(items, evens)).copied().collect();
        assert_eq!(out, vec![1, 3, 5]);
    }

    #[test]
    fn works_with_all() {
        let data = vec![1, 2, 3];
        #[allow(clippy::ptr_arg)] // `all` needs a `Vec` target here
        fn last(t: &Vec<i32>) -> Option<&i32> {
            t.last()
        }
        let out: Vec<_> = data.query(except(all, last)).collect();
        assert_eq!(out, vec![&1, &2]);
    }

    #[test]
    fn works_with_owned_strings() {
        let data = ["x", "y", "z", "y"];
        let strings = |t: &[&str; 4]| t.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let banned = |_: &[&str; 4]| vec!["y".to_string()];
        let out: Vec<String> = data.query(except(strings, banned)).collect();
        assert_eq!(out, vec!["x", "z"]);
    }

    #[test]
    fn method_and_free_function_are_equivalent() {
        let data: &[i32] = &[1, 2, 3, 4];
        let a: Vec<_> = data.query(except(items, evens)).collect();
        let b: Vec<_> = data.query(items.except(evens)).collect();
        assert_eq!(a, b);
    }

    #[test]
    fn execute_and_query_are_equivalent() {
        let data: &[i32] = &[1, 2, 3, 4];
        let q = except(items, evens);
        assert!(q.clone().execute(data).eq(data.query(q)));
    }

    #[test]
    fn chained_except_equals_except_of_union() {
        for_each_pair(|a, b| {
            let target: Pair = (a, b);
            let chained: Vec<_> = target.query(except(except(lhs, rhs), rhs)).collect();
            let single: Vec<_> = target.query(except(lhs, rhs)).collect();
            assert_eq!(chained, single);

            let via_union: Vec<_> = target.query(except(lhs, union(rhs, rhs))).collect();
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
        let out: Vec<_> = data.query(except(left, right)).collect();
        assert_eq!(out, vec![1, 3]);
        assert_eq!(left_calls.get(), 1);
        assert_eq!(right_calls.get(), 1);
    }

    #[test]
    fn right_is_consumed_eagerly_and_left_lazily() {
        let data: &'static [i32] = &[1, 2, 3, 4];
        let left_pulled = Cell::new(0);
        let right_pulled = Cell::new(0);
        let left = |t: &'static [i32]| t.iter().inspect(|_| left_pulled.set(left_pulled.get() + 1));
        let right =
            |t: &'static [i32]| t[..1].iter().inspect(|_| right_pulled.set(right_pulled.get() + 1));

        let mut out = data.query(except(left, right));
        assert_eq!(right_pulled.get(), 1);
        assert_eq!(left_pulled.get(), 0);

        assert_eq!(out.next(), Some(&2));
        assert_eq!(left_pulled.get(), 2); // skipped `1`, yielded `2`
        assert_eq!(out.count(), 2);
        assert_eq!(left_pulled.get(), 4);
        assert_eq!(right_pulled.get(), 1);
    }

    #[test]
    fn size_hint_is_valid_throughout_iteration() {
        for_each_pair(|a, b| {
            let target: Pair = (a, b);
            assert_size_hint_valid(target.query(except(lhs, rhs)));
        });
    }

    #[test]
    fn is_fused() {
        let target: Pair = (&[1, 2], &[2]);
        let mut out = target.query(except(lhs, rhs));
        assert_fused(&out);
        assert_eq!(out.next(), Some(&1));
        for _ in 0..5 {
            assert_eq!(out.next(), None);
        }
    }

    #[test]
    fn clone_mid_iteration_yields_same_remainder() {
        let target: Pair = (&[1, 2, 3, 4, 5], &[2, 4]);
        let mut out = target.query(except(lhs, rhs));
        assert_eq!(out.next(), Some(&1));
        let copy = out.clone();
        assert!(copy.eq(&[3, 5]));
        assert!(out.eq(&[3, 5]));
    }

    #[test]
    fn exhaustive_against_reference() {
        for_each_pair(|a, b| {
            assert_eq!(run(a, b), reference(a, b), "a = {a:?}, b = {b:?}");
        });
    }

    #[test]
    fn exhaustive_partition_with_intersect() {
        // Every element of `a` ends up in exactly one of `a - b` and `a ∩ b`.
        for_each_pair(|a, b| {
            let target: Pair = (a, b);
            let mut minus: Vec<_> = target.query(except(lhs, rhs)).copied().collect();
            let mut inter: Vec<_> = target.query(intersect(lhs, rhs)).copied().collect();
            assert_eq!(minus.len() + inter.len(), a.len());
            assert!(minus.iter().all(|x| !inter.contains(x)));
            minus.append(&mut inter);
            minus.sort();
            let mut expected = a.to_vec();
            expected.sort();
            assert_eq!(minus, expected);
        });
    }
}
