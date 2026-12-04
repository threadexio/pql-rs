use core::iter::{Chain, FusedIterator, chain};

use super::Query;

///////////////////////////////////////////////////////////////////////////////

/// A query that returns the results of two queries in sequence.
///
/// Both queries are executed against the same target. The resulting iterator
/// first yields every result of the first query, followed by every result of
/// the second query. Duplicates are retained; this is equivalent to `UNION ALL`
/// in SQL.
#[cfg_attr(
    feature = "std",
    doc = "To remove duplicates, wrap the query in [`dedup`](super::dedup) or"
)]
#[cfg_attr(feature = "std", doc = "[`dedup_unstable`](super::dedup_unstable).")]
#[cfg_attr(
    all(feature = "alloc", not(feature = "std")),
    doc = "To remove duplicates, wrap the query in [`dedup`](super::dedup)."
)]
///
/// Both queries must return an [`IntoIterator`] with the same item type.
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
/// let mut results = my_map.query(union(keys, values)).copied();
/// assert_eq!(results.next(), Some("app"));
/// assert_eq!(results.next(), Some("core"));
/// assert_eq!(results.next(), Some("serde"));
/// assert_eq!(results.next(), Some("tokio"));
/// assert_eq!(results.next(), Some("serde"));
/// assert_eq!(results.next(), Some("libc"));
/// assert_eq!(results.next(), Some("core"));
/// assert_eq!(results.next(), Some("core"));
/// assert_eq!(results.next(), None);
/// ```
#[derive(Debug, Clone)]
#[expect(non_camel_case_types)]
pub struct union<A, B>(pub A, pub B);

impl<'a, A, B, T> Query<'a, T> for union<A, B>
where
    T: ?Sized + 'a,
    A: Query<'a, T>,
    B: Query<'a, T>,
    A::Output: IntoIterator,
    B::Output: IntoIterator<Item = <A::Output as IntoIterator>::Item>,
{
    type Output = Union<A::Output, B::Output>;

    fn execute(self, target: &'a T) -> Self::Output {
        Union(chain(self.0.execute(target), self.1.execute(target)))
    }
}

///////////////////////////////////////////////////////////////////////////////

/// An iterator over the results of a [`union`] query.
///
/// This `struct` is created by executing a [`union`] query. See its
/// documentation for more.
#[derive(Debug, Clone)]
pub struct Union<A, B>(Chain<A::IntoIter, B::IntoIter>)
where
    A: IntoIterator,
    B: IntoIterator<Item = A::Item>;

impl<A, B> Iterator for Union<A, B>
where
    A: IntoIterator,
    B: IntoIterator<Item = A::Item>,
{
    type Item = A::Item;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

impl<A, B> FusedIterator for Union<A, B>
where
    A: IntoIterator,
    B: IntoIterator<Item = A::Item>,
    A::IntoIter: FusedIterator,
    B::IntoIter: FusedIterator<Item = A::Item>,
{
}

///////////////////////////////////////////////////////////////////////////////

#[cfg(test)]
mod tests {
    use core::cell::Cell;
    use core::slice;

    use super::*;
    use crate::query::test_util::*;
    use crate::query::{Queryable, all};

    type It<'a> = slice::Iter<'a, i32>;

    fn items(t: &[i32]) -> It<'_> {
        t.iter()
    }

    fn evens(t: &[i32]) -> impl Iterator<Item = &i32> + Clone {
        t.iter().filter(|x| **x % 2 == 0)
    }

    fn odds(t: &[i32]) -> impl Iterator<Item = &i32> + Clone {
        t.iter().filter(|x| **x % 2 != 0)
    }

    #[test]
    fn yields_left_then_right_in_order() {
        let target: Pair = (&[1, 2, 3], &[4, 5]);
        let out = target.query(union(lhs, rhs));
        assert!(out.eq(&[1, 2, 3, 4, 5]));
    }

    #[test]
    fn argument_order_determines_output_order() {
        let target: Pair = (&[1, 2], &[3, 4]);
        assert!(target.query(union(rhs, lhs)).eq(&[3, 4, 1, 2]));
    }

    #[test]
    fn preserves_order_within_each_side() {
        let target: Pair = (&[2, 0, 1], &[1, 0, 2]);
        assert!(target.query(union(lhs, rhs)).eq(&[2, 0, 1, 1, 0, 2]));
    }

    #[test]
    fn keeps_duplicates_within_and_across_sides() {
        let target: Pair = (&[1, 1, 2], &[2, 1, 1]);
        assert!(target.query(union(lhs, rhs)).eq(&[1, 1, 2, 2, 1, 1]));
    }

    #[test]
    fn empty_left() {
        let target: Pair = (&[], &[1, 2]);
        assert!(target.query(union(lhs, rhs)).eq(&[1, 2]));
    }

    #[test]
    fn empty_right() {
        let target: Pair = (&[1, 2], &[]);
        assert!(target.query(union(lhs, rhs)).eq(&[1, 2]));
    }

    #[test]
    fn both_empty() {
        let target: Pair = (&[], &[]);
        assert_eq!(target.query(union(lhs, rhs)).next(), None);
    }

    #[test]
    fn self_union_repeats_input() {
        let data: &[i32] = &[1, 2, 3];
        assert!(data.query(union(items, items)).eq(&[1, 2, 3, 1, 2, 3]));
    }

    #[test]
    fn method_and_free_function_are_equivalent() {
        let data: &[i32] = &[1, 2, 3];
        let a = data.query(union(items, evens));
        let b = data.query(items.union(evens));
        assert!(a.eq(b));
    }

    #[test]
    fn execute_and_query_are_equivalent() {
        let data: &[i32] = &[4, 5];
        let q = union(items, items);
        assert!(q.clone().execute(data).eq(data.query(q)));
    }

    #[test]
    fn combines_different_query_types() {
        let data: &[i32] = &[1, 2, 3, 4, 5];
        let out = data.query(union(evens, odds));
        assert!(out.eq(&[2, 4, 1, 3, 5]));
    }

    #[test]
    fn works_with_all() {
        let data = [1, 2];
        let out = data.query(union(all, all));
        assert!(out.eq(&[1, 2, 1, 2]));
    }

    #[test]
    fn works_with_owned_items() {
        let data: &[i32] = &[1, 2, 3];
        fn doubled(t: &[i32]) -> impl Iterator<Item = i32> {
            t.iter().map(|x| x * 2)
        }
        fn negated(t: &[i32]) -> impl Iterator<Item = i32> {
            t.iter().map(|x| -x)
        }
        assert!(
            data.query(union(doubled, negated))
                .eq([2, 4, 6, -1, -2, -3])
        );
    }

    #[test]
    fn works_with_non_iterator_into_iterator_outputs() {
        let data = [1, 2, 3];
        let first_two = |t: &[i32; 3]| [t[0], t[1]];
        let last = |t: &[i32; 3]| Some(t[2]);
        assert!(data.query(union(first_two, last)).eq([1, 2, 3]));
    }

    #[test]
    fn nested_unions_are_associative() {
        let data: &[i32] = &[1, 2, 3, 4];
        let left = data.query(union(union(items, evens), odds));
        let right = data.query(union(items, union(evens, odds)));
        assert!(left.eq(right));
        assert!(
            data.query(union(union(items, evens), odds))
                .eq(&[1, 2, 3, 4, 2, 4, 1, 3])
        );
    }

    #[test]
    fn each_side_executed_exactly_once() {
        let data: &[i32] = &[1, 2];
        let left_calls = Cell::new(0);
        let right_calls = Cell::new(0);
        let left = |t: &[i32]| {
            left_calls.set(left_calls.get() + 1);
            t.len()..t.len() + 1
        };
        let right = |t: &[i32]| {
            right_calls.set(right_calls.get() + 1);
            0..t.len()
        };
        let out = data.query(union(left, right));
        assert!(out.eq([2, 0, 1]));
        assert_eq!(left_calls.get(), 1);
        assert_eq!(right_calls.get(), 1);
    }

    #[test]
    fn right_iterator_not_polled_until_left_exhausted() {
        let data: &'static [i32] = &[1, 2];
        let polled = Cell::new(false);
        let right = |t: &'static [i32]| t.iter().inspect(|_| polled.set(true));
        let mut out = data.query(union(items, right));
        assert_eq!(out.next(), Some(&1));
        assert_eq!(out.next(), Some(&2));
        assert!(!polled.get());
        assert_eq!(out.next(), Some(&1));
        assert!(polled.get());
    }

    #[test]
    fn size_hint_is_exact_for_exact_inputs() {
        let target: Pair = (&[1, 2, 3], &[4, 5]);
        let out = target.query(union(lhs, rhs));
        assert_eq!(out.size_hint(), (5, Some(5)));
        assert_size_hint_exact(out);
    }

    #[test]
    fn size_hint_is_valid_for_inexact_inputs() {
        let data: &[i32] = &[1, 2, 3, 4, 5];
        let out = data.query(union(evens, items));
        assert_eq!(out.size_hint(), (5, Some(10)));
        let out = data.query(union(evens, odds));
        assert_eq!(out.size_hint(), (0, Some(10)));
    }

    #[test]
    fn size_hint_is_valid_throughout_iteration() {
        let data: &[i32] = &[1, 2, 3, 4, 5];
        assert_size_hint_valid(data.query(union(evens, odds)));
        assert_size_hint_valid(data.query(union(items, odds)));
        assert_size_hint_valid(data.query(union(evens, items)));
    }

    #[test]
    fn is_fused_when_inputs_are_fused() {
        let target: Pair = (&[1], &[2]);
        let mut out = target.query(union(lhs, rhs));
        assert_fused(&out);
        assert_eq!(out.by_ref().count(), 2);
        for _ in 0..5 {
            assert_eq!(out.next(), None);
        }
    }

    #[test]
    fn clone_mid_iteration_yields_same_remainder() {
        let target: Pair = (&[1, 2], &[3, 4]);
        let mut out = target.query(union(lhs, rhs));
        out.next();
        let copy = out.clone();
        assert!(out.eq(copy));

        let mut out = target.query(union(lhs, rhs));
        out.nth(2);
        assert!(out.clone().eq(&[4]));
        assert!(out.eq(&[4]));
    }

    #[test]
    fn exhaustive_against_chain() {
        for_each_pair(|a, b| {
            let target: Pair = (a, b);
            let out = target.query(union(lhs, rhs));
            assert_eq!(
                out.size_hint(),
                (a.len() + b.len(), Some(a.len() + b.len()))
            );
            assert!(out.clone().eq(a.iter().chain(b)));
            assert_size_hint_exact(out);
        });
    }
}
