use super::Query;

///////////////////////////////////////////////////////////////////////////////

/// A query that applies a function to the output of another query.
///
/// This `struct` is created by [`map`] and [`Query::map`]. See their
/// documentation for more.
#[derive(Debug, Clone)]
pub struct Map<Q, F>(Q, F);

/// Creates a query that applies a function to the output of another query.
///
/// When executed, `query` is executed against the target and its output is
/// passed to `f`. The value returned by `f` is the output of the resulting
/// query.
///
/// Unlike [`Iterator::map`], `f` is called exactly once, with the entire output
/// of `query`, rather than once for every item. The output of `query` need not
/// be an iterator.
///
/// # Examples
///
/// ```
/// # use pql::prelude::*;
/// let my_vec: Vec<&str> = vec!["my key1", "rusty", "crab"];
///
/// let longest = |v: &Vec<&str>| v.iter().map(|s| s.len()).max();
///
/// let result = my_vec.query(map(longest, |len| len.unwrap_or(0)));
/// assert_eq!(result, 7);
/// ```
pub fn map<'a, T, Q, F, O>(query: Q, f: F) -> Map<Q, F>
where
    T: ?Sized + 'a,
    Q: Query<'a, T>,
    F: FnOnce(Q::Output) -> O,
{
    Map(query, f)
}

impl<'a, T, Q, F, O> Query<'a, T> for Map<Q, F>
where
    T: ?Sized + 'a,
    Q: Query<'a, T>,
    F: FnOnce(Q::Output) -> O,
{
    type Output = O;

    #[inline]
    fn execute(self, target: &'a T) -> Self::Output {
        (self.1)(self.0.execute(target))
    }
}

///////////////////////////////////////////////////////////////////////////////

#[cfg(test)]
mod tests {
    use core::cell::Cell;
    use core::slice;

    use super::*;
    use crate::query::test_util::*;
    use crate::query::{Queryable, all, union};

    type It<'a> = slice::Iter<'a, i32>;

    /// Like `all`, but with a fixed target type so `T` can always be inferred.
    fn items(t: &[i32]) -> It<'_> {
        t.iter()
    }

    #[test]
    fn applies_function_to_query_output() {
        let data: &[i32] = &[1, 2, 3, 4];
        let sum = data.query(items.map(|it| it.sum::<i32>()));
        assert_eq!(sum, 10);
    }

    #[test]
    fn free_function_and_method_are_equivalent() {
        let data: &[i32] = &[1, 2, 3, 4];
        let a = data.query(map(items, |it| it.copied().max()));
        let b = data.query(items.map(|it| it.copied().max()));
        assert_eq!(a, b);
        assert_eq!(a, Some(4));
    }

    #[test]
    fn works_with_all_when_target_is_specified() {
        let data = [1, 2, 3, 4];
        let q = <all as Query<[i32; 4]>>::map(all, |it| it.count());
        assert_eq!(data.query(q), 4);
        let q = map::<[i32; 4], _, _, _>(all, |it| it.count());
        assert_eq!(data.query(q), 4);
    }

    #[test]
    fn execute_and_query_are_equivalent() {
        let data: &[i32] = &[5, 6];
        let q = items.map(|it| it.count());
        assert_eq!(q.clone().execute(data), data.query(q));
    }

    #[test]
    fn identity_map_returns_inner_output() {
        let data: &[i32] = &[3, 1, 2];
        let out = data.query(items.map(|it| it));
        assert!(out.eq(data.iter()));
    }

    #[test]
    fn identity_map_on_empty_target() {
        let data: &[i32] = &[];
        let mut out = data.query(items.map(|it| it));
        assert_eq!(out.next(), None);
    }

    #[test]
    fn can_change_output_type() {
        let data: &[i32] = &[1, 2, 3];
        let len: usize = data.query(items.map(|it| it.len()));
        let any_even: bool = data.query(items.map(|mut it| it.any(|x| x % 2 == 0)));
        let bounds: (i32, i32) = data.query(
            items.map(|it| it.fold((i32::MAX, i32::MIN), |(lo, hi), &x| (lo.min(x), hi.max(x)))),
        );
        let unit: () = data.query(items.map(|_| ()));
        assert_eq!(len, 3);
        assert!(any_even);
        assert_eq!(bounds, (1, 3));
        assert_eq!(unit, ());
    }

    #[test]
    fn can_return_lazy_iterator_adapters() {
        let data: &[i32] = &[1, 2, 3, 4, 5, 6];
        let evens = data.query(items.map(|it| it.copied().filter(|x| x % 2 == 0)));
        assert!(evens.eq([2, 4, 6]));
    }

    #[test]
    fn chained_maps_apply_in_order() {
        let data: &[i32] = &[1, 2, 3];
        let add_then_mul = data.query(
            items
                .map(|it| it.sum::<i32>())
                .map(|s| s + 1)
                .map(|s| s * 2),
        );
        let mul_then_add = data.query(
            items
                .map(|it| it.sum::<i32>())
                .map(|s| s * 2)
                .map(|s| s + 1),
        );
        assert_eq!(add_then_mul, (6 + 1) * 2);
        assert_eq!(mul_then_add, 6 * 2 + 1);
    }

    #[test]
    fn function_and_inner_query_called_exactly_once() {
        let data: &[i32] = &[1, 2, 3];
        let query_calls = Cell::new(0);
        let map_calls = Cell::new(0);

        let inner = |t: &[i32]| {
            query_calls.set(query_calls.get() + 1);
            t.len()
        };
        let out = data.query(inner.map(|n| {
            map_calls.set(map_calls.get() + 1);
            n * 10
        }));

        assert_eq!(out, 30);
        assert_eq!(query_calls.get(), 1);
        assert_eq!(map_calls.get(), 1);
    }

    #[test]
    fn inner_query_runs_before_function() {
        let data: &[i32] = &[];
        let step = Cell::new(0);
        let inner = |_: &[i32]| {
            assert_eq!(step.get(), 0);
            step.set(1);
        };
        data.query(inner.map(|()| {
            assert_eq!(step.get(), 1);
            step.set(2);
        }));
        assert_eq!(step.get(), 2);
    }

    #[test]
    fn nothing_runs_until_executed() {
        let calls = Cell::new(0);
        let q = (|_: &[i32]| calls.set(calls.get() + 1)).map(|()| calls.set(calls.get() + 1));
        assert_eq!(calls.get(), 0);
        let data: &[i32] = &[];
        data.query(q);
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn accepts_fn_once_closure_moving_captured_state() {
        struct NotClone(i32);
        let captured = NotClone(100);
        let data: &[i32] = &[1, 2];
        let out = data.query(items.map(move |it| {
            let owned = captured; // moves out: closure is only FnOnce
            owned.0 + it.sum::<i32>()
        }));
        assert_eq!(out, 103);
    }

    #[test]
    fn works_with_closure_query() {
        let data = [10, 20, 30];
        let first = |t: &[i32; 3]| t[0];
        assert_eq!(data.query(first.map(|x| x + 1)), 11);
    }

    #[test]
    fn works_with_tuple_query() {
        let data: &[i32] = &[1, 2, 3];
        let q = (items, items).map(|(a, b)| a.zip(b.rev()).map(|(x, y)| x * y).sum::<i32>());
        assert_eq!(data.query(q), 3 + 2 * 2 + 3);
    }

    #[test]
    fn works_with_unit_query() {
        let data = [1];
        assert_eq!(data.query(map::<[i32; 1], _, _, _>((), |()| 42)), 42);
    }

    #[test]
    fn works_with_option_query() {
        let data: &[i32] = &[1, 2, 3];
        let some = data.query(map(Some(items), |o| o.map(|it| it.count())));
        let none = data.query(map(None::<fn(&[i32]) -> It>, |o| o.map(|it| it.count())));
        assert_eq!(some, Some(3));
        assert_eq!(none, None);
    }

    #[test]
    fn output_feeds_other_combinators() {
        let data: &[i32] = &[1, 2, 3, 4];
        let evens = items.map(|it| it.filter(|x| **x % 2 == 0));
        let odds = items.map(|it| it.filter(|x| **x % 2 == 1));
        let out = data.query(union(evens, odds));
        assert!(out.eq(&[2, 4, 1, 3]));
    }

    #[test]
    fn maps_combinator_output() {
        let data: &[i32] = &[1, 2, 3];
        let n = data.query(map(union(items, items), |it| it.count()));
        assert_eq!(n, 6);
    }

    #[test]
    fn cloned_query_produces_same_result() {
        let data: &[i32] = &[7, 8, 9];
        let q = items.map(|it| it.copied().fold(0, |acc, x| acc * 10 + x));
        let a = data.query(q.clone());
        let b = data.query(q);
        assert_eq!(a, 789);
        assert_eq!(a, b);
    }

    #[test]
    fn exhaustive_against_direct_application() {
        let f = |it: slice::Iter<u8>| it.fold(0u32, |acc, &x| acc * 7 + x as u32 + 1);
        for_each_pair(|a, b| {
            let target: Pair = (a, b);
            assert_eq!(target.query(map(lhs, f)), f(a.iter()));
            assert_eq!(target.query(map(rhs, f)), f(b.iter()));
        });
    }
}
