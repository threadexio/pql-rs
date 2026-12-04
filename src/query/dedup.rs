use core::iter::FusedIterator;

use alloc::collections::btree_set::{self, BTreeSet};

use super::Query;

///////////////////////////////////////////////////////////////////////////////

/// A query that returns the distinct results of another query.
///
/// This is equivalent to `SELECT DISTINCT` in SQL. The results are yielded in
/// ascending order, as defined by their [`Ord`] implementation, irrespective of
/// the order in which the inner query returned them. If several results compare
/// equal, it is unspecified which one is retained.
///
/// All results of the inner query are collected when this query is executed.
/// The items must implement [`Ord`].
#[cfg_attr(
    feature = "std",
    doc = "For items that implement [`Hash`](core::hash::Hash) but not [`Ord`], see"
)]
#[cfg_attr(feature = "std", doc = "[`dedup_unstable`](super::dedup_unstable).")]
///
/// This query requires the `alloc` feature.
///
/// # Examples
///
/// ```
/// # use pql::prelude::*;
/// let my_vec: Vec<&str> = vec!["rusty", "crab", "rusty", "ferris", "crab"];
///
/// let mut results = my_vec.query(dedup(all)).copied();
/// assert_eq!(results.next(), Some("crab"));
/// assert_eq!(results.next(), Some("ferris"));
/// assert_eq!(results.next(), Some("rusty"));
/// assert_eq!(results.next(), None);
/// ```
#[derive(Debug, Clone)]
#[expect(non_camel_case_types)]
pub struct dedup<Q>(pub Q);

impl<'a, Q, T> Query<'a, T> for dedup<Q>
where
    T: ?Sized + 'a,
    Q: Query<'a, T>,
    Q::Output: IntoIterator,
    <Q::Output as IntoIterator>::Item: Ord,
{
    type Output = Dedup<Q::Output>;

    fn execute(self, target: &'a T) -> Self::Output {
        let elements: BTreeSet<_> = self.0.execute(target).into_iter().collect();
        Dedup(elements.into_iter())
    }
}

///////////////////////////////////////////////////////////////////////////////

/// An iterator over the results of a [`dedup`] query.
///
/// This `struct` is created by executing a [`dedup`] query. See its
/// documentation for more.
#[derive(Debug)]
pub struct Dedup<Q>(btree_set::IntoIter<Q::Item>)
where
    Q: IntoIterator;

impl<Q> Iterator for Dedup<Q>
where
    Q: IntoIterator,
    Q::Item: Ord,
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

impl<Q> ExactSizeIterator for Dedup<Q>
where
    Q: IntoIterator,
    Q::Item: Ord,
    Q::IntoIter: FusedIterator,
{
    #[inline]
    fn len(&self) -> usize {
        self.0.len()
    }
}

impl<Q> FusedIterator for Dedup<Q>
where
    Q: IntoIterator,
    Q::Item: Ord,
    Q::IntoIter: FusedIterator,
{
}

///////////////////////////////////////////////////////////////////////////////

#[cfg(test)]
mod tests {
    use core::cell::Cell;
    use core::cmp::Reverse;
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

    fn run(data: &[i32]) -> Vec<i32> {
        data.query(dedup(owned)).collect()
    }

    /// Reference semantics: sorted, without duplicates.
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
    fn yields_elements_in_ascending_order() {
        assert_eq!(run(&[3, 1, 2]), vec![1, 2, 3]);
        assert_eq!(run(&[5, 4, 3, 2, 1]), vec![1, 2, 3, 4, 5]);
        assert_eq!(run(&[2, 3, 2, 1, 3]), vec![1, 2, 3]);
    }

    #[test]
    fn order_is_independent_of_input_order() {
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
    fn already_unique_and_sorted_is_unchanged() {
        assert_eq!(run(&[1, 2, 3, 4]), vec![1, 2, 3, 4]);
    }

    #[test]
    fn handles_extreme_values() {
        let data = [i32::MAX, 0, i32::MIN, -1, i32::MAX, i32::MIN];
        assert_eq!(run(&data), vec![i32::MIN, -1, 0, i32::MAX]);
    }

    #[test]
    fn works_with_borrowed_items() {
        let data: &[i32] = &[2, 1, 2];
        let out: Vec<&i32> = data.query(dedup(items)).collect();
        assert_eq!(out, vec![&1, &2]);
    }

    #[test]
    fn works_with_all() {
        let data = vec![3, 3, 1];
        let out: Vec<&i32> = data.query(dedup(all)).collect();
        assert_eq!(out, vec![&1, &3]);
    }

    #[test]
    fn works_with_owned_strings() {
        let data = ["b", "a", "b", "c", "a"];
        let to_strings = |t: &[&str; 5]| t.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let out: Vec<String> = data.query(dedup(to_strings)).collect();
        assert_eq!(out, vec!["a", "b", "c"]);
    }

    #[test]
    fn works_with_tuples_using_lexicographic_order() {
        let data = [(2, 'a'), (1, 'b'), (1, 'a'), (2, 'a'), (1, 'b')];
        let out: Vec<_> = data.query(dedup(|t: &[(i32, char); 5]| *t)).collect();
        assert_eq!(out, vec![(1, 'a'), (1, 'b'), (2, 'a')]);
    }

    #[test]
    fn respects_custom_ord() {
        let data: &[i32] = &[1, 3, 2, 3];
        let rev = |t: &[i32]| t.iter().map(|&x| Reverse(x)).collect::<Vec<_>>();
        let out: Vec<i32> = data.query(dedup(rev)).map(|Reverse(x)| x).collect();
        assert_eq!(out, vec![3, 2, 1]);
    }

    #[test]
    fn works_with_non_iterator_into_iterator_output() {
        let data = [1, 1];
        let out: Vec<_> = data.query(dedup(|t: &[i32; 2]| *t)).collect();
        assert_eq!(out, vec![1]);
        let out: Vec<_> = data.query(dedup(|t: &[i32; 2]| Some(t[0]))).collect();
        assert_eq!(out, vec![1]);
    }

    #[test]
    fn method_and_free_function_are_equivalent() {
        let data: &[i32] = &[3, 1, 3];
        let a: Vec<_> = data.query(dedup(items)).collect();
        let b: Vec<_> = data.query(items.dedup()).collect();
        assert_eq!(a, b);
    }

    #[test]
    fn execute_and_query_are_equivalent() {
        let data: &[i32] = &[3, 1, 3];
        let q = dedup(items);
        let a: Vec<_> = q.clone().execute(data).collect();
        let b: Vec<_> = data.query(q).collect();
        assert_eq!(a, b);
    }

    #[test]
    fn is_idempotent() {
        let data: &[i32] = &[5, 1, 5, 2, 1];
        let once: Vec<_> = data.query(dedup(items)).collect();
        let twice: Vec<_> = data.query(dedup(dedup(items))).collect();
        assert_eq!(once, twice);
    }

    #[test]
    fn dedup_of_union_is_set_union() {
        let target: Pair = (&[2, 0, 2], &[1, 0]);
        let out: Vec<_> = target.query(dedup(union(lhs, rhs))).copied().collect();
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
        let out: Vec<_> = data.query(dedup(q)).collect();
        assert_eq!(out, vec![1, 2]);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn input_is_consumed_eagerly_on_execute() {
        let pulled = Cell::new(0);
        let data: &'static [i32] = &[1, 2, 3];
        let q = |t: &'static [i32]| t.iter().inspect(|_| pulled.set(pulled.get() + 1));
        let out = data.query(dedup(q));
        assert_eq!(pulled.get(), 3);
        assert_eq!(out.count(), 3);
        assert_eq!(pulled.get(), 3);
    }

    #[test]
    fn size_hint_is_exact() {
        let data: &[i32] = &[3, 1, 3, 2, 1];
        let out = data.query(dedup(items));
        assert_eq!(out.size_hint(), (3, Some(3)));
        assert_size_hint_exact_for_len(out, 3);
    }

    #[test]
    fn is_fused() {
        let data: &[i32] = &[1, 1];
        let mut out = data.query(dedup(items));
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
            let out: Vec<u8> = target.query(dedup(lhs)).copied().collect();
            assert_eq!(out, reference(a));
            assert_size_hint_exact_for_len(target.query(dedup(lhs)), out.len());

            let mut both = a.to_vec();
            both.extend_from_slice(b);
            let out: Vec<u8> = target.query(dedup(union(lhs, rhs))).copied().collect();
            assert_eq!(out, reference(&both));
        });
    }
}
