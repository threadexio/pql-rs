use core::iter::FusedIterator;

use alloc::vec::Vec;

use super::Query;

///////////////////////////////////////////////////////////////////////////////

/// A query that returns the Cartesian product of the results of two queries.
///
/// Both queries are executed against the same target. The resulting iterator
/// yields a tuple `(a, b)` for every result `a` of the first query and every
/// result `b` of the second query. The tuples are ordered by `a` first, and by
/// `b` second. If either query returns no results, the product is empty. This
/// is equivalent to `CROSS JOIN` in SQL.
///
/// All results of both queries are collected when this query is executed. Since
/// each result may appear in more than one tuple, the items of both queries
/// must implement [`Clone`].
///
/// This query requires the `alloc` feature.
///
/// # Examples
///
/// ```
/// # use pql::prelude::*;
/// let my_vec: Vec<&str> = vec!["rock", "paper", "scissors"];
///
/// let mut results = my_vec.query(product(all, all)).map(|(a, b)| (*a, *b));
/// assert_eq!(results.next(), Some(("rock", "rock")));
/// assert_eq!(results.next(), Some(("rock", "paper")));
/// assert_eq!(results.next(), Some(("rock", "scissors")));
/// assert_eq!(results.next(), Some(("paper", "rock")));
/// assert_eq!(results.next(), Some(("paper", "paper")));
/// assert_eq!(results.next(), Some(("paper", "scissors")));
/// assert_eq!(results.next(), Some(("scissors", "rock")));
/// assert_eq!(results.next(), Some(("scissors", "paper")));
/// assert_eq!(results.next(), Some(("scissors", "scissors")));
/// assert_eq!(results.next(), None);
/// ```
#[derive(Debug, Clone)]
#[expect(non_camel_case_types)]
pub struct product<A, B>(pub A, pub B);

impl<'a, A, B, T> Query<'a, T> for product<A, B>
where
    T: ?Sized + 'a,
    A: Query<'a, T>,
    B: Query<'a, T>,
    A::Output: IntoIterator,
    B::Output: IntoIterator,
{
    type Output = Product<A::Output, B::Output>;

    fn execute(self, target: &'a T) -> Self::Output {
        Product {
            a: self.0.execute(target).into_iter().collect(),
            b: self.1.execute(target).into_iter().collect(),
            pos: (0, 0),
        }
    }
}

///////////////////////////////////////////////////////////////////////////////

/// An iterator over the results of a [`product`] query.
///
/// This `struct` is created by executing a [`product`] query. See its
/// documentation for more.
#[derive(Debug, Clone)]
pub struct Product<A, B>
where
    A: IntoIterator,
    B: IntoIterator,
{
    a: Vec<A::Item>,
    b: Vec<B::Item>,
    pos: (usize, usize),
}

impl<A, B> Iterator for Product<A, B>
where
    A: IntoIterator,
    B: IntoIterator,
    A::Item: Clone,
    B::Item: Clone,
{
    type Item = (A::Item, B::Item);

    fn next(&mut self) -> Option<Self::Item> {
        let a = self.a.get(self.pos.0)?;
        let b = self.b.get(self.pos.1)?;

        self.pos.1 += 1;
        if self.pos.1 == self.b.len() {
            self.pos.1 = 0;
            self.pos.0 += 1;
        }

        Some((a.clone(), b.clone()))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len(), Some(self.len()))
    }
}

impl<A, B> ExactSizeIterator for Product<A, B>
where
    A: IntoIterator,
    B: IntoIterator,
    A::Item: Clone,
    B::Item: Clone,
{
    fn len(&self) -> usize {
        if self.pos.0 >= self.a.len() {
            return 0;
        }

        (self.b.len() - self.pos.1) + (self.a.len() - self.pos.0).saturating_sub(1) * self.b.len()
    }
}

impl<A, B> FusedIterator for Product<A, B>
where
    A: IntoIterator,
    B: IntoIterator,
    A::Item: Clone,
    B::Item: Clone,
{
}

///////////////////////////////////////////////////////////////////////////////

#[cfg(test)]
#[cfg(feature = "alloc")]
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

    fn evens(t: &[i32]) -> impl Iterator<Item = &i32> + Clone {
        t.iter().filter(|x| **x % 2 == 0)
    }

    fn run(a: &[u8], b: &[u8]) -> Vec<(u8, u8)> {
        let target: Pair = (a, b);
        target
            .query(product(lhs, rhs))
            .map(|(x, y)| (*x, *y))
            .collect()
    }

    /// Reference semantics: row-major nested loop, `a` outer and `b` inner.
    fn reference(a: &[u8], b: &[u8]) -> Vec<(u8, u8)> {
        let mut out = Vec::new();
        for &x in a {
            for &y in b {
                out.push((x, y));
            }
        }
        out
    }

    #[test]
    fn yields_cartesian_product_in_row_major_order() {
        assert_eq!(
            run(&[1, 2], &[3, 4, 5]),
            vec![(1, 3), (1, 4), (1, 5), (2, 3), (2, 4), (2, 5)]
        );
    }

    #[test]
    fn argument_order_determines_tuple_and_iteration_order() {
        assert_eq!(run(&[3, 4], &[1, 2]), vec![(3, 1), (3, 2), (4, 1), (4, 2)]);
        assert_eq!(run(&[1, 2], &[3, 4]), vec![(1, 3), (1, 4), (2, 3), (2, 4)]);
    }

    #[test]
    fn preserves_input_order_of_both_sides() {
        assert_eq!(run(&[2, 1], &[1, 0]), vec![(2, 1), (2, 0), (1, 1), (1, 0)]);
    }

    #[test]
    fn keeps_duplicates() {
        assert_eq!(run(&[1, 1], &[2, 2]), vec![(1, 2); 4]);
    }

    #[test]
    fn single_by_single() {
        assert_eq!(run(&[7], &[8]), vec![(7, 8)]);
    }

    #[test]
    fn single_by_many_and_many_by_single() {
        assert_eq!(run(&[0], &[1, 2, 3]), vec![(0, 1), (0, 2), (0, 3)]);
        assert_eq!(run(&[1, 2, 3], &[0]), vec![(1, 0), (2, 0), (3, 0)]);
    }

    #[test]
    fn empty_left() {
        assert_eq!(run(&[], &[1, 2]), vec![]);
    }

    #[test]
    fn empty_right() {
        assert_eq!(run(&[1, 2], &[]), vec![]);
    }

    #[test]
    fn both_empty() {
        assert_eq!(run(&[], &[]), vec![]);
    }

    #[test]
    fn product_with_self() {
        let data: &[i32] = &[1, 2];
        let out: Vec<_> = data.query(product(items, items)).collect();
        assert_eq!(out, vec![(&1, &1), (&1, &2), (&2, &1), (&2, &2)]);
    }

    #[test]
    fn combines_different_item_types() {
        let data = ([1, 2], ['a', 'b', 'c']);
        let nums = |t: &([i32; 2], [char; 3])| t.0;
        let chars = |t: &([i32; 2], [char; 3])| t.1;
        let out: Vec<(i32, char)> = data.query(product(nums, chars)).collect();
        assert_eq!(
            out,
            vec![(1, 'a'), (1, 'b'), (1, 'c'), (2, 'a'), (2, 'b'), (2, 'c')]
        );
    }

    #[test]
    fn combines_different_query_types() {
        let data: &[i32] = &[1, 2, 3, 4];
        let out: Vec<_> = data
            .query(product(evens, items))
            .map(|(a, b)| (*a, *b))
            .collect();
        assert_eq!(
            out,
            vec![
                (2, 1),
                (2, 2),
                (2, 3),
                (2, 4),
                (4, 1),
                (4, 2),
                (4, 3),
                (4, 4)
            ]
        );
    }

    #[test]
    fn works_with_all() {
        let data = vec![1, 2];
        let out: Vec<_> = data.query(product(all, all)).collect();
        assert_eq!(out, vec![(&1, &1), (&1, &2), (&2, &1), (&2, &2)]);
    }

    #[test]
    fn clones_owned_items() {
        let data = ["x", "y"];
        let strings = |t: &[&str; 2]| t.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let out: Vec<(String, String)> = data.query(product(strings, strings)).collect();
        let expected: Vec<(String, String)> = [("x", "x"), ("x", "y"), ("y", "x"), ("y", "y")]
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect();
        assert_eq!(out, expected);
    }

    #[test]
    fn nested_product_produces_nested_tuples() {
        let data: &[i32] = &[0, 1];
        let out: Vec<_> = data
            .query(product(product(items, items), items))
            .map(|((a, b), c)| (*a, *b, *c))
            .collect();
        let mut expected = Vec::new();
        for a in 0..2 {
            for b in 0..2 {
                for c in 0..2 {
                    expected.push((a, b, c));
                }
            }
        }
        assert_eq!(out, expected);
    }

    #[test]
    fn product_of_union_distributes() {
        for_each_pair(|a, b| {
            let target: Pair = (a, b);
            let lhs_side: Vec<_> = target.query(product(union(lhs, rhs), rhs)).collect();
            let mut rhs_side: Vec<_> = target.query(product(lhs, rhs)).collect();
            rhs_side.extend(target.query(product(rhs, rhs)));
            assert_eq!(lhs_side, rhs_side);
        });
    }

    #[test]
    fn method_and_free_function_are_equivalent() {
        let data: &[i32] = &[1, 2, 3];
        let a: Vec<_> = data.query(product(items, evens)).collect();
        let b: Vec<_> = data.query(items.product(evens)).collect();
        assert_eq!(a, b);
    }

    #[test]
    fn execute_and_query_are_equivalent() {
        let data: &[i32] = &[1, 2, 3];
        let q = product(items, evens);
        assert!(q.clone().execute(data).eq(data.query(q)));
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
            t.to_vec()
        };
        assert_eq!(data.query(product(left, right)).count(), 9);
        assert_eq!(left_calls.get(), 1);
        assert_eq!(right_calls.get(), 1);
    }

    #[test]
    fn both_sides_consumed_once_on_execute() {
        let data: &'static [i32] = &[1, 2, 3];
        let left_pulled = Cell::new(0);
        let right_pulled = Cell::new(0);
        let left = |t: &'static [i32]| t.iter().inspect(|_| left_pulled.set(left_pulled.get() + 1));
        let right = |t: &'static [i32]| {
            t.iter()
                .inspect(|_| right_pulled.set(right_pulled.get() + 1))
        };
        let out = data.query(product(left, right));
        assert_eq!((left_pulled.get(), right_pulled.get()), (3, 3));
        assert_eq!(out.count(), 9);
        assert_eq!((left_pulled.get(), right_pulled.get()), (3, 3));
    }

    #[test]
    fn len_before_iteration() {
        let target: Pair = (&[1, 2, 3], &[4, 5]);
        assert_eq!(target.query(product(lhs, rhs)).len(), 6);
        let target: Pair = (&[], &[4, 5]);
        assert_eq!(target.query(product(lhs, rhs)).len(), 0);
        let target: Pair = (&[1, 2], &[]);
        assert_eq!(target.query(product(lhs, rhs)).len(), 0);
    }

    #[test]
    fn len_is_exact_throughout_iteration() {
        let target: Pair = (&[1, 2], &[3, 4, 5]);
        assert_len_exact(target.query(product(lhs, rhs)));
    }

    #[test]
    fn size_hint_is_exact_throughout_iteration() {
        let target: Pair = (&[1, 2], &[3, 4, 5]);
        assert_size_hint_exact(target.query(product(lhs, rhs)));
    }

    #[test]
    fn size_hint_is_valid_throughout_iteration() {
        let target: Pair = (&[1, 2], &[3, 4, 5]);
        assert_size_hint_valid(target.query(product(lhs, rhs)));
    }

    #[test]
    fn len_is_zero_when_exhausted() {
        let target: Pair = (&[1, 2], &[3]);
        let mut out = target.query(product(lhs, rhs));
        out.by_ref().for_each(drop);
        assert_eq!(out.len(), 0);
        assert_eq!(out.size_hint().1, Some(0));
    }

    #[test]
    fn is_fused() {
        let target: Pair = (&[1], &[2]);
        let mut out = target.query(product(lhs, rhs));
        assert_fused(&out);
        assert_eq!(out.next(), Some((&1, &2)));
        for _ in 0..5 {
            assert_eq!(out.next(), None);
        }

        let target: Pair = (&[1, 2], &[]);
        let mut out = target.query(product(lhs, rhs));
        for _ in 0..5 {
            assert_eq!(out.next(), None);
        }
    }

    #[test]
    fn clone_mid_iteration_yields_same_remainder() {
        let target: Pair = (&[1, 2], &[3, 4]);
        let mut out = target.query(product(lhs, rhs));
        assert_eq!(out.next(), Some((&1, &3)));
        let copy = out.clone();
        let rest = [(&1, &4), (&2, &3), (&2, &4)];
        assert!(copy.eq(rest));
        assert!(out.eq(rest));
    }

    #[test]
    fn exhaustive_against_reference() {
        for_each_pair(|a, b| {
            assert_eq!(run(a, b), reference(a, b), "a = {a:?}, b = {b:?}");
        });
    }

    #[test]
    fn exhaustive_len_and_size_hint() {
        for_each_pair(|a, b| {
            let target: Pair = (a, b);
            assert_len_exact(target.query(product(lhs, rhs)));
            assert_size_hint_exact(target.query(product(lhs, rhs)));
        });
    }
}
