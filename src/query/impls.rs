use super::Query;

///////////////////////////////////////////////////////////////////////////////

/// A query that returns all items of a target.
///
/// This type carries no meaning on its own; the results it returns are defined
/// by each implementation of [`Query`] for it.
///
/// `pql` provides implementations for the standard collections. The results of
/// these implementations correspond to those of the `iter` method of the
/// respective collection.
///
/// # Examples
///
/// ```
/// # use pql::prelude::*;
/// let my_vec: Vec<&str> = vec!["my key1", "rusty", "crab"];
///
/// let mut results = my_vec.query(all).copied();
/// assert_eq!(results.next(), Some("my key1"));
/// assert_eq!(results.next(), Some("rusty"));
/// assert_eq!(results.next(), Some("crab"));
/// assert_eq!(results.next(), None);
/// ```
#[derive(Debug, Default, Clone, Copy)]
#[expect(non_camel_case_types)]
pub struct all;

/// A query that returns the keys of a target.
///
/// This type carries no meaning on its own; the results it returns are defined
/// by each implementation of [`Query`] for it.
///
/// `pql` provides implementations for the standard collections. The results of
/// these implementations correspond to those of the `keys` method of the
/// respective collection.
///
/// # Examples
///
/// ```no_run
/// # use pql::prelude::*;
/// # use std::collections::HashMap;
/// let my_map: HashMap<&str, i32> = HashMap::from_iter([
///   ("my key1", 42),
///   ("rusty", 0),
///   ("crab", -1)
/// ]);
///
/// // The order of the results is unspecified.
/// let mut results = my_map.query(keys).copied();
/// assert_eq!(results.next(), Some("rusty"));
/// assert_eq!(results.next(), Some("crab"));
/// assert_eq!(results.next(), Some("my key1"));
/// assert_eq!(results.next(), None);
/// ```
#[derive(Debug, Default, Clone, Copy)]
#[expect(non_camel_case_types)]
pub struct keys;

/// A query that returns the values of a target.
///
/// This type carries no meaning on its own; the results it returns are defined
/// by each implementation of [`Query`] for it.
///
/// `pql` provides implementations for the standard collections. The results of
/// these implementations correspond to those of the `values` method of the
/// respective collection.
///
/// # Examples
///
/// ```no_run
/// # use pql::prelude::*;
/// # use std::collections::HashMap;
/// let my_map: HashMap<&str, i32> = HashMap::from_iter([
///   ("my key1", 42),
///   ("rusty", 0),
///   ("crab", -1)
/// ]);
///
/// // The order of the results is unspecified.
/// let mut results = my_map.query(values).copied();
/// assert_eq!(results.next(), Some(0));
/// assert_eq!(results.next(), Some(-1));
/// assert_eq!(results.next(), Some(42));
/// assert_eq!(results.next(), None);
/// ```
#[derive(Debug, Default, Clone, Copy)]
#[expect(non_camel_case_types)]
pub struct values;

///////////////////////////////////////////////////////////////////////////////

impl<'a, Target, F, O> Query<'a, Target> for F
where
    Target: ?Sized + 'a,
    F: FnOnce(&'a Target) -> O,
{
    type Output = O;

    #[inline]
    fn execute(self, target: &'a Target) -> Self::Output {
        (self)(target)
    }
}

macro_rules! impl_query_tuple {
    ($($T:ident),*) => {
        impl<'a, _Target, $($T),*> Query<'a, _Target> for ($($T,)*)
        where
            _Target: ?Sized + 'a,
            $( $T: Query<'a, _Target>, )*
        {
            type Output = ( $( <$T as Query<'a, _Target>>::Output, )* );

            #[allow(clippy::unused_unit)]
            fn execute(self, _target: &'a _Target) -> Self::Output {
                #[allow(non_snake_case)]
                let ($($T,)*) = self;
                ( $( Query::<'a, _Target>::execute($T, _target), )* )
            }
        }
    };
}

impl_query_tuple! {}
impl_query_tuple! { Q1 }
impl_query_tuple! { Q1, Q2 }
impl_query_tuple! { Q1, Q2, Q3 }
impl_query_tuple! { Q1, Q2, Q3, Q4 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22, Q23 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22, Q23, Q24 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22, Q23, Q24, Q25 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22, Q23, Q24, Q25, Q26 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22, Q23, Q24, Q25, Q26, Q27 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22, Q23, Q24, Q25, Q26, Q27, Q28 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22, Q23, Q24, Q25, Q26, Q27, Q28, Q29 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22, Q23, Q24, Q25, Q26, Q27, Q28, Q29, Q30 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22, Q23, Q24, Q25, Q26, Q27, Q28, Q29, Q30, Q31 }
impl_query_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22, Q23, Q24, Q25, Q26, Q27, Q28, Q29, Q30, Q31, Q32 }

///////////////////////////////////////////////////////////////////////////////

mod _core {
    use super::*;

    impl<'a, T, Q> Query<'a, T> for Option<Q>
    where
        T: ?Sized + 'a,
        Q: Query<'a, T>,
    {
        type Output = Option<Q::Output>;

        fn execute(self, target: &'a T) -> Self::Output {
            self.map(|x| x.execute(target))
        }
    }

    impl<'a, T> Query<'a, [T]> for all
    where
        T: 'a,
    {
        type Output = core::slice::Iter<'a, T>;

        #[inline]
        fn execute(self, target: &'a [T]) -> Self::Output {
            target.iter()
        }
    }

    impl<'a, T, const N: usize> Query<'a, [T; N]> for all
    where
        T: 'a,
    {
        type Output = core::slice::Iter<'a, T>;

        #[inline]
        fn execute(self, target: &'a [T; N]) -> Self::Output {
            target.iter()
        }
    }
}

#[cfg(feature = "alloc")]
mod _alloc {
    use super::*;

    impl<'a, T> Query<'a, alloc::vec::Vec<T>> for all
    where
        T: 'a,
    {
        type Output = core::slice::Iter<'a, T>;

        #[inline]
        fn execute(self, target: &'a alloc::vec::Vec<T>) -> Self::Output {
            target.iter()
        }
    }

    impl<'a, T> Query<'a, alloc::collections::VecDeque<T>> for all
    where
        T: 'a,
    {
        type Output = alloc::collections::vec_deque::Iter<'a, T>;

        #[inline]
        fn execute(self, target: &'a alloc::collections::VecDeque<T>) -> Self::Output {
            target.iter()
        }
    }

    impl<'a, T> Query<'a, alloc::collections::LinkedList<T>> for all
    where
        T: 'a,
    {
        type Output = alloc::collections::linked_list::Iter<'a, T>;

        #[inline]
        fn execute(self, target: &'a alloc::collections::LinkedList<T>) -> Self::Output {
            target.iter()
        }
    }

    impl<'a, T> Query<'a, alloc::collections::BinaryHeap<T>> for all
    where
        T: 'a,
    {
        type Output = alloc::collections::binary_heap::Iter<'a, T>;

        #[inline]
        fn execute(self, target: &'a alloc::collections::BinaryHeap<T>) -> Self::Output {
            target.iter()
        }
    }

    impl<'a, K, V> Query<'a, alloc::collections::BTreeMap<K, V>> for all
    where
        K: 'a,
        V: 'a,
    {
        type Output = alloc::collections::btree_map::Iter<'a, K, V>;

        #[inline]
        fn execute(self, target: &'a alloc::collections::BTreeMap<K, V>) -> Self::Output {
            target.iter()
        }
    }

    impl<'a, K, V> Query<'a, alloc::collections::BTreeMap<K, V>> for keys
    where
        K: 'a,
        V: 'a,
    {
        type Output = alloc::collections::btree_map::Keys<'a, K, V>;

        #[inline]
        fn execute(self, target: &'a alloc::collections::BTreeMap<K, V>) -> Self::Output {
            target.keys()
        }
    }

    impl<'a, K, V> Query<'a, alloc::collections::BTreeMap<K, V>> for values
    where
        K: 'a,
        V: 'a,
    {
        type Output = alloc::collections::btree_map::Values<'a, K, V>;

        #[inline]
        fn execute(self, target: &'a alloc::collections::BTreeMap<K, V>) -> Self::Output {
            target.values()
        }
    }

    impl<'a, T> Query<'a, alloc::collections::BTreeSet<T>> for all
    where
        T: 'a,
    {
        type Output = alloc::collections::btree_set::Iter<'a, T>;

        #[inline]
        fn execute(self, target: &'a alloc::collections::BTreeSet<T>) -> Self::Output {
            target.iter()
        }
    }
}

#[cfg(feature = "std")]
mod _std {
    use super::*;

    impl<'a, K, V, S> Query<'a, std::collections::HashMap<K, V, S>> for all
    where
        K: 'a,
        V: 'a,
        S: 'a,
    {
        type Output = std::collections::hash_map::Iter<'a, K, V>;

        #[inline]
        fn execute(self, target: &'a std::collections::HashMap<K, V, S>) -> Self::Output {
            target.iter()
        }
    }

    impl<'a, K, V, S> Query<'a, std::collections::HashMap<K, V, S>> for keys
    where
        K: 'a,
        V: 'a,
        S: 'a,
    {
        type Output = std::collections::hash_map::Keys<'a, K, V>;

        #[inline]
        fn execute(self, target: &'a std::collections::HashMap<K, V, S>) -> Self::Output {
            target.keys()
        }
    }

    impl<'a, K, V, S> Query<'a, std::collections::HashMap<K, V, S>> for values
    where
        K: 'a,
        V: 'a,
        S: 'a,
    {
        type Output = std::collections::hash_map::Values<'a, K, V>;

        #[inline]
        fn execute(self, target: &'a std::collections::HashMap<K, V, S>) -> Self::Output {
            target.values()
        }
    }

    impl<'a, T, S> Query<'a, std::collections::HashSet<T, S>> for all
    where
        T: 'a,
        S: 'a,
    {
        type Output = std::collections::hash_set::Iter<'a, T>;

        #[inline]
        fn execute(self, target: &'a std::collections::HashSet<T, S>) -> Self::Output {
            target.iter()
        }
    }
}

///////////////////////////////////////////////////////////////////////////////

#[cfg(test)]
mod tests {
    use core::cell::Cell;

    use super::*;
    use crate::query::Queryable;

    // Tests for the top-level impls (`FnOnce` and tuples) live directly in this
    // module; the `_core`, `_alloc` and `_std` submodules mirror the
    // corresponding implementation submodules.

    #[test]
    fn marker_queries_are_copy_default_and_debug() {
        fn assert_traits<T: Copy + Default + core::fmt::Debug>() {}
        assert_traits::<all>();
        assert_traits::<keys>();
        assert_traits::<values>();

        let mut buf = [0u8; 16];
        let mut w = Buf(&mut buf, 0);
        core::fmt::write(&mut w, format_args!("{:?} {:?} {:?}", all, keys, values)).unwrap();
        assert_eq!(w.as_str(), "all keys values");
    }

    /// Minimal `fmt::Write` sink so the test works without `alloc`.
    struct Buf<'a>(&'a mut [u8], usize);

    impl Buf<'_> {
        fn as_str(&self) -> &str {
            core::str::from_utf8(&self.0[..self.1]).unwrap()
        }
    }

    impl core::fmt::Write for Buf<'_> {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            let end = self.1 + s.len();
            self.0
                .get_mut(self.1..end)
                .ok_or(core::fmt::Error)?
                .copy_from_slice(s.as_bytes());
            self.1 = end;
            Ok(())
        }
    }

    // `impl Query for F where F: FnOnce(&Target) -> O` ////////////////////////

    #[test]
    fn fn_item_is_a_query() {
        fn double(t: &i32) -> i32 {
            *t * 2
        }
        assert_eq!(21.query(double), 42);
        assert_eq!(double.execute(&21), 42);
    }

    #[test]
    fn closure_is_a_query() {
        let data = [1, 2, 3];
        assert_eq!(data.query(|t: &[i32; 3]| t.len()), 3);
    }

    #[test]
    fn closure_can_capture_environment() {
        let offset = 10;
        assert_eq!(5.query(|t: &i32| *t + offset), 15);
    }

    #[test]
    fn fn_once_closure_is_a_query() {
        struct NotClone(i32);
        let captured = NotClone(7);
        let q = move |t: &i32| {
            let owned = captured;
            owned.0 * *t
        };
        assert_eq!(6.query(q), 42);
    }

    #[test]
    fn closure_called_exactly_once_and_only_on_execute() {
        let calls = Cell::new(0);
        let q = |_: &()| calls.set(calls.get() + 1);
        assert_eq!(calls.get(), 0);
        ().query(q);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn fn_item_can_return_borrow_of_target() {
        fn first(t: &[i32]) -> &i32 {
            &t[0]
        }
        let data: &[i32] = &[7, 8];
        let out = data.query(first);
        assert!(core::ptr::eq(out, &data[0]));
    }

    #[test]
    fn closure_works_on_unsized_targets() {
        fn str_len(t: &str) -> usize {
            t.len()
        }
        fn slice_sum(t: &[i32]) -> i32 {
            t.iter().sum()
        }
        assert_eq!("hello".query(str_len), 5);
        let data: &[i32] = &[1, 2, 3];
        assert_eq!(data.query(slice_sum), 6);
    }

    #[test]
    fn closure_works_on_trait_object_targets() {
        fn show(t: &dyn core::fmt::Display) -> usize {
            let mut buf = [0u8; 8];
            let mut w = Buf(&mut buf, 0);
            core::fmt::write(&mut w, format_args!("{t}")).unwrap();
            w.1
        }
        let value: &dyn core::fmt::Display = &12345;
        assert_eq!(value.query(show), 5);
    }

    #[test]
    fn closure_output_can_be_unit() {
        let out: () = 1.query(|_: &i32| ());
        assert_eq!(out, ());
    }

    // `impl Query for (Q1, ..., Qn)` ////////////////////////////////////////////

    #[test]
    fn empty_tuple_returns_empty_tuple() {
        let out: () = 5.query(());
        assert_eq!(out, ());
        let out: () = "str".query(());
        assert_eq!(out, ());
    }

    #[test]
    fn one_tuple_wraps_output() {
        let out: (i32,) = 5.query((|t: &i32| *t + 1,));
        assert_eq!(out, (6,));
    }

    #[test]
    fn pair_returns_outputs_in_position() {
        let out = 5.query((|t: &i32| *t + 1, |t: &i32| *t * 2));
        assert_eq!(out, (6, 10));
    }

    #[test]
    fn tuple_elements_may_have_different_output_types() {
        let data: &[i32] = &[1, 2, 3];
        fn len(t: &[i32]) -> usize {
            t.len()
        }
        fn first(t: &[i32]) -> Option<&i32> {
            t.first()
        }
        fn is_empty(t: &[i32]) -> bool {
            t.is_empty()
        }
        let (n, f, e) = data.query((len, first, is_empty));
        assert_eq!((n, f, e), (3, Some(&1), false));
    }

    #[test]
    fn tuple_elements_all_see_the_same_target() {
        fn addr(t: &[i32]) -> *const i32 {
            t.as_ptr()
        }
        let data: &[i32] = &[1, 2];
        let (a, b, c) = data.query((addr, addr, addr));
        assert_eq!(a, data.as_ptr());
        assert_eq!(a, b);
        assert_eq!(b, c);
    }

    #[test]
    fn tuple_elements_execute_left_to_right_exactly_once() {
        let log = &Cell::new(0u32);
        let step = |n: u32| move |_: &()| log.set(log.get() * 10 + n);
        ().query((step(1), step(2), step(3), step(4)));
        assert_eq!(log.get(), 1234);
    }

    #[test]
    fn tuples_nest() {
        let out = 3.query(((|t: &i32| *t, (|t: &i32| *t + 1,)), ((), |t: &i32| *t + 2)));
        assert_eq!(out, ((3, (4,)), ((), 5)));
    }

    #[test]
    fn tuple_can_contain_other_query_kinds() {
        let data = [1, 2, 3];
        let (it, opt, unit) = data.query((all, Some(|t: &[i32; 3]| t[2]), ()));
        assert!(it.eq(&[1, 2, 3]));
        assert_eq!(opt, Some(3));
        assert_eq!(unit, ());
    }

    #[test]
    fn tuple_execute_and_query_are_equivalent() {
        let q = (|t: &i32| *t + 1, |t: &i32| *t - 1);
        assert_eq!(q.execute(&10), 10.query(q));
    }

    macro_rules! assert_tuple_arity {
        ($($n:tt)*) => {{
            let base = 100i32;
            let out = base.query(( $( move |t: &i32| *t + $n, )* ));
            let got = [ $( out.$n, )* ];
            let mut expected = [0i32; [$($n,)*].len()];
            for (i, e) in expected.iter_mut().enumerate() {
                *e = base + i as i32;
            }
            assert_eq!(got, expected);
        }};
    }

    #[test]
    fn every_supported_tuple_arity_works() {
        assert_tuple_arity!(0);
        assert_tuple_arity!(0 1);
        assert_tuple_arity!(0 1 2);
        assert_tuple_arity!(0 1 2 3 4 5 6 7);
        assert_tuple_arity!(0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15);
        assert_tuple_arity!(0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30);
    }

    #[test]
    fn maximum_tuple_arity_of_32_works() {
        assert_tuple_arity!(
            0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15
            16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31
        );
    }

    ///////////////////////////////////////////////////////////////////////////

    mod _core {
        use super::*;

        // `impl Query for Option<Q>` //////////////////////////////////////////

        #[test]
        fn some_executes_inner_query() {
            assert_eq!(5.query(Some(|t: &i32| *t * 2)), Some(10));
        }

        #[test]
        fn none_returns_none() {
            assert_eq!(5.query(None::<fn(&i32) -> i32>), None);
        }

        #[test]
        fn none_does_not_execute_anything() {
            let calls = Cell::new(0);
            let q = |_: &i32| calls.set(calls.get() + 1);
            let mut opt = Some(q);
            opt = opt.filter(|_| false);
            assert_eq!(1.query(opt), None);
            assert_eq!(calls.get(), 0);
        }

        #[test]
        fn some_executes_inner_query_exactly_once() {
            let calls = Cell::new(0);
            1.query(Some(|_: &i32| calls.set(calls.get() + 1)));
            assert_eq!(calls.get(), 1);
        }

        #[test]
        fn nested_options() {
            let q = |t: &i32| *t;
            assert_eq!(1.query(Some(Some(q))), Some(Some(1)));
            assert_eq!(1.query(Some(None::<fn(&i32) -> i32>)), Some(None));
            assert_eq!(1.query(None::<Option<fn(&i32) -> i32>>), None);
        }

        #[test]
        fn option_of_tuple_and_tuple_of_options() {
            let a = |t: &i32| *t + 1;
            let b = |t: &i32| *t + 2;
            assert_eq!(1.query(Some((a, b))), Some((2, 3)));
            assert_eq!(1.query((Some(a), None::<fn(&i32) -> i32>)), (Some(2), None));
        }

        #[test]
        fn option_wraps_inner_output_type_unchanged() {
            let data = [1, 2];
            let out: Option<core::slice::Iter<'_, i32>> = data.query(Some(all));
            assert!(out.unwrap().eq(&[1, 2]));
        }

        // `impl Query<[T]> for all` ///////////////////////////////////////////

        #[test]
        fn all_on_slice_yields_every_element_in_order() {
            let data: &[i32] = &[3, 1, 2];
            assert!(data.query(all).eq(&[3, 1, 2]));
        }

        #[test]
        fn all_on_empty_slice_is_empty() {
            let data: &[i32] = &[];
            assert_eq!(data.query(all).next(), None);
        }

        #[test]
        fn all_on_slice_yields_references_into_target() {
            let data: &[i32] = &[1, 2, 3];
            for (item, original) in data.query(all).zip(data) {
                assert!(core::ptr::eq(item, original));
            }
        }

        #[test]
        fn all_on_slice_is_exact_size_and_double_ended() {
            let data: &[i32] = &[1, 2, 3, 4];
            let mut it = data.query(all);
            assert_eq!(it.len(), 4);
            assert_eq!(it.next_back(), Some(&4));
            assert_eq!(it.next(), Some(&1));
            assert_eq!(it.len(), 2);
        }

        #[test]
        fn all_on_subslice_respects_bounds() {
            let data = [1, 2, 3, 4, 5];
            let sub: &[i32] = &data[1..4];
            assert!(sub.query(all).eq(&[2, 3, 4]));
        }

        #[test]
        fn all_on_slice_of_zero_sized_type() {
            let data: &[()] = &[(); 5];
            assert_eq!(data.query(all).count(), 5);
        }

        #[test]
        fn all_on_slice_of_unsized_references() {
            let data: &[&str] = &["a", "bc"];
            assert!(data.query(all).eq(&["a", "bc"]));
        }

        #[test]
        fn all_execute_on_slice() {
            let data: &[i32] = &[1, 2];
            assert!(all.execute(data).eq(&[1, 2]));
        }

        // `impl Query<[T; N]> for all` ////////////////////////////////////////

        #[test]
        fn all_on_array_yields_every_element_in_order() {
            let data = [3, 1, 2];
            assert!(data.query(all).eq(&[3, 1, 2]));
        }

        #[test]
        fn all_on_zero_length_array_is_empty() {
            let data: [i32; 0] = [];
            assert_eq!(data.query(all).len(), 0);
        }

        #[test]
        fn all_on_array_yields_references_into_target() {
            let data = [1, 2, 3];
            for (item, original) in data.query(all).zip(&data) {
                assert!(core::ptr::eq(item, original));
            }
        }

        #[test]
        fn all_on_array_matches_all_on_slice() {
            let data = [5, 4, 3, 2, 1];
            let slice: &[i32] = &data;
            assert!(data.query(all).eq(slice.query(all)));
            assert_eq!(data.query(all).len(), 5);
        }

        #[test]
        fn all_on_large_array() {
            let data = [7u8; 1024];
            assert_eq!(data.query(all).count(), 1024);
            assert!(data.query(all).all(|&x| x == 7));
        }

        #[test]
        fn all_on_nested_array_yields_inner_arrays() {
            let data = [[1, 2], [3, 4]];
            assert!(data.query(all).eq(&[[1, 2], [3, 4]]));
        }
    }

    ///////////////////////////////////////////////////////////////////////////

    #[cfg(feature = "alloc")]
    mod _alloc {
        use alloc::collections::{BTreeMap, BTreeSet, BinaryHeap, LinkedList, VecDeque};
        use alloc::string::{String, ToString};
        use alloc::vec;
        use alloc::vec::Vec;

        use super::*;

        fn sample_map() -> BTreeMap<i32, char> {
            [(3, 'c'), (1, 'a'), (2, 'b')].into_iter().collect()
        }

        // `impl Query<Vec<T>> for all` ////////////////////////////////////////

        #[test]
        fn all_on_vec_yields_every_element_in_order() {
            let data = vec![3, 1, 2];
            assert!(data.query(all).eq(&[3, 1, 2]));
        }

        #[test]
        fn all_on_empty_vec_is_empty() {
            let data: Vec<i32> = Vec::new();
            assert_eq!(data.query(all).len(), 0);
        }

        #[test]
        fn all_on_vec_yields_references_into_target() {
            let data = vec![1, 2, 3];
            for (item, original) in data.query(all).zip(&data) {
                assert!(core::ptr::eq(item, original));
            }
        }

        #[test]
        fn all_on_vec_ignores_spare_capacity() {
            let mut data = Vec::with_capacity(100);
            data.extend([1, 2]);
            assert_eq!(data.query(all).len(), 2);
        }

        #[test]
        fn all_on_vec_of_owned_strings() {
            let data = vec!["x".to_string(), "y".to_string()];
            let out: Vec<&String> = data.query(all).collect();
            assert_eq!(out, ["x", "y"]);
        }

        #[test]
        fn all_on_vec_matches_all_on_slice() {
            let data = vec![4, 5, 6];
            assert!(data.query(all).eq(data.as_slice().query(all)));
        }

        // `impl Query<VecDeque<T>> for all` ///////////////////////////////////

        #[test]
        fn all_on_vec_deque_yields_front_to_back() {
            let mut data = VecDeque::new();
            data.push_back(2);
            data.push_back(3);
            data.push_front(1);
            data.push_front(0);
            assert!(data.query(all).eq(&[0, 1, 2, 3]));
        }

        #[test]
        fn all_on_wrapped_vec_deque_yields_logical_order() {
            let mut data: VecDeque<i32> = VecDeque::with_capacity(4);
            data.extend([0, 1, 2, 3]);
            data.pop_front();
            data.pop_front();
            data.push_back(4);
            data.push_back(5); // storage now wraps around
            assert!(data.query(all).eq(&[2, 3, 4, 5]));
        }

        #[test]
        fn all_on_empty_vec_deque_is_empty() {
            let data: VecDeque<i32> = VecDeque::new();
            assert_eq!(data.query(all).len(), 0);
        }

        // `impl Query<LinkedList<T>> for all` /////////////////////////////////

        #[test]
        fn all_on_linked_list_yields_front_to_back() {
            let mut data = LinkedList::new();
            data.push_back(2);
            data.push_front(1);
            data.push_back(3);
            assert!(data.query(all).eq(&[1, 2, 3]));
        }

        #[test]
        fn all_on_empty_linked_list_is_empty() {
            let data: LinkedList<i32> = LinkedList::new();
            assert_eq!(data.query(all).len(), 0);
        }

        // `impl Query<BinaryHeap<T>> for all` /////////////////////////////////

        #[test]
        fn all_on_binary_heap_yields_every_element() {
            let data: BinaryHeap<i32> = [5, 1, 4, 1, 3].into_iter().collect();
            let mut out: Vec<i32> = data.query(all).copied().collect();
            out.sort();
            assert_eq!(out, [1, 1, 3, 4, 5]);
            assert_eq!(data.query(all).len(), 5);
        }

        #[test]
        fn all_on_binary_heap_yields_max_first() {
            // `BinaryHeap::iter` visits the underlying vector, whose first
            // element is always the maximum.
            let data: BinaryHeap<i32> = [2, 9, 4].into_iter().collect();
            assert_eq!(data.query(all).next(), Some(&9));
        }

        #[test]
        fn all_on_empty_binary_heap_is_empty() {
            let data: BinaryHeap<i32> = BinaryHeap::new();
            assert_eq!(data.query(all).len(), 0);
        }

        // `impl Query<BTreeMap<K, V>> for all / keys / values` ////////////////

        #[test]
        fn all_on_btree_map_yields_pairs_in_key_order() {
            let data = sample_map();
            assert!(data.query(all).eq([(&1, &'a'), (&2, &'b'), (&3, &'c')]));
        }

        #[test]
        fn keys_on_btree_map_yields_keys_in_order() {
            let data = sample_map();
            assert!(data.query(keys).eq(&[1, 2, 3]));
        }

        #[test]
        fn values_on_btree_map_yields_values_in_key_order() {
            let data = sample_map();
            assert!(data.query(values).eq(&['a', 'b', 'c']));
        }

        #[test]
        fn keys_and_values_align_with_all() {
            let data: BTreeMap<String, usize> = ["delta", "alpha", "charlie", "bravo"]
                .iter()
                .map(|s| (s.to_string(), s.len()))
                .collect();
            let (ks, vs, pairs) = data.query((keys, values, all));
            assert!(ks.zip(vs).eq(pairs));
        }

        #[test]
        fn btree_map_queries_on_empty_map() {
            let data: BTreeMap<i32, i32> = BTreeMap::new();
            let (a, k, v) = data.query((all, keys, values));
            assert_eq!((a.len(), k.len(), v.len()), (0, 0, 0));
        }

        #[test]
        fn btree_map_queries_yield_references_into_target() {
            let data = sample_map();
            let (k, v) = data.query(all).next().unwrap();
            let (k2, v2) = data.first_key_value().unwrap();
            assert!(core::ptr::eq(k, k2));
            assert!(core::ptr::eq(v, v2));
            assert!(core::ptr::eq(data.query(keys).next().unwrap(), k2));
            assert!(core::ptr::eq(data.query(values).next().unwrap(), v2));
        }

        #[test]
        fn btree_map_queries_are_exact_size_and_double_ended() {
            let data = sample_map();
            let (mut a, mut k, mut v) = data.query((all, keys, values));
            assert_eq!((a.len(), k.len(), v.len()), (3, 3, 3));
            assert_eq!(a.next_back(), Some((&3, &'c')));
            assert_eq!(k.next_back(), Some(&3));
            assert_eq!(v.next_back(), Some(&'c'));
        }

        // `impl Query<BTreeSet<T>> for all` ///////////////////////////////////

        #[test]
        fn all_on_btree_set_yields_sorted_unique_elements() {
            let data: BTreeSet<i32> = [3, 1, 2, 3, 1].into_iter().collect();
            assert!(data.query(all).eq(&[1, 2, 3]));
        }

        #[test]
        fn all_on_empty_btree_set_is_empty() {
            let data: BTreeSet<i32> = BTreeSet::new();
            assert_eq!(data.query(all).len(), 0);
        }

        // interplay with combinators ///////////////////////////////////////////

        #[test]
        fn collection_queries_compose_with_combinators() {
            use crate::query::{except, intersect, union};

            let map = sample_map();
            let set: BTreeSet<i32> = [2, 3, 4].into_iter().collect();
            let target = (map, set);

            fn map_keys(t: &(BTreeMap<i32, char>, BTreeSet<i32>)) -> impl Iterator<Item = &i32> {
                t.0.query(keys)
            }
            fn set_all(t: &(BTreeMap<i32, char>, BTreeSet<i32>)) -> impl Iterator<Item = &i32> {
                t.1.query(all)
            }

            let both: Vec<_> = target
                .query(intersect(map_keys, set_all))
                .copied()
                .collect();
            let only_map: Vec<_> = target.query(except(map_keys, set_all)).copied().collect();
            let joined: Vec<_> = target.query(union(map_keys, set_all)).copied().collect();
            assert_eq!(both, [2, 3]);
            assert_eq!(only_map, [1]);
            assert_eq!(joined, [1, 2, 3, 2, 3, 4]);
        }
    }

    ///////////////////////////////////////////////////////////////////////////

    #[cfg(feature = "std")]
    mod _std {
        use core::hash::BuildHasherDefault;

        use alloc::vec::Vec;

        use std::collections::{HashMap, HashSet};
        use std::hash::DefaultHasher;

        use super::*;

        type FixedState = BuildHasherDefault<DefaultHasher>;

        fn sorted<T: Ord>(iter: impl IntoIterator<Item = T>) -> Vec<T> {
            let mut v: Vec<T> = iter.into_iter().collect();
            v.sort();
            v
        }

        fn sample_map() -> HashMap<i32, char> {
            [(3, 'c'), (1, 'a'), (2, 'b')].into_iter().collect()
        }

        // `impl Query<HashMap<K, V, S>> for all / keys / values` //////////////

        #[test]
        fn all_on_hash_map_yields_every_pair() {
            let data = sample_map();
            assert_eq!(
                sorted(data.query(all)),
                [(&1, &'a'), (&2, &'b'), (&3, &'c')]
            );
            for (k, v) in data.query(all) {
                assert_eq!(data[k], *v);
            }
        }

        #[test]
        fn keys_on_hash_map_yields_every_key() {
            let data = sample_map();
            assert_eq!(sorted(data.query(keys)), [&1, &2, &3]);
        }

        #[test]
        fn values_on_hash_map_yields_every_value() {
            let data = sample_map();
            assert_eq!(sorted(data.query(values)), [&'a', &'b', &'c']);
        }

        #[test]
        fn values_on_hash_map_keeps_duplicate_values() {
            let data: HashMap<i32, i32> = [(1, 0), (2, 0), (3, 1)].into_iter().collect();
            assert_eq!(sorted(data.query(values)), [&0, &0, &1]);
        }

        #[test]
        fn hash_map_queries_on_empty_map() {
            let data: HashMap<i32, i32> = HashMap::new();
            let (a, k, v) = data.query((all, keys, values));
            assert_eq!((a.len(), k.len(), v.len()), (0, 0, 0));
        }

        #[test]
        fn hash_map_queries_are_exact_size() {
            let data = sample_map();
            let (a, k, v) = data.query((all, keys, values));
            assert_eq!((a.len(), k.len(), v.len()), (3, 3, 3));
        }

        #[test]
        fn hash_map_queries_yield_references_into_target() {
            let data = sample_map();
            for (k, v) in data.query(all) {
                let (k2, v2) = data.get_key_value(k).unwrap();
                assert!(core::ptr::eq(k, k2));
                assert!(core::ptr::eq(v, v2));
            }
            for k in data.query(keys) {
                assert!(core::ptr::eq(k, data.get_key_value(k).unwrap().0));
            }
        }

        #[test]
        fn hash_map_queries_support_custom_hasher() {
            let mut data: HashMap<&str, i32, FixedState> = HashMap::default();
            data.insert("one", 1);
            data.insert("two", 2);
            let (a, k, v) = data.query((all, keys, values));
            assert_eq!(sorted(a), [(&"one", &1), (&"two", &2)]);
            assert_eq!(sorted(k), [&"one", &"two"]);
            assert_eq!(sorted(v), [&1, &2]);
        }

        // `impl Query<HashSet<T, S>> for all` /////////////////////////////////

        #[test]
        fn all_on_hash_set_yields_every_element_once() {
            let data: HashSet<i32> = [3, 1, 2, 3, 1].into_iter().collect();
            assert_eq!(sorted(data.query(all)), [&1, &2, &3]);
        }

        #[test]
        fn all_on_empty_hash_set_is_empty() {
            let data: HashSet<i32> = HashSet::new();
            assert_eq!(data.query(all).len(), 0);
        }

        #[test]
        fn all_on_hash_set_yields_references_into_target() {
            let data: HashSet<i32> = [1, 2].into_iter().collect();
            for x in data.query(all) {
                assert!(core::ptr::eq(x, data.get(x).unwrap()));
            }
        }

        #[test]
        fn all_on_hash_set_supports_custom_hasher() {
            let mut data: HashSet<i32, FixedState> = HashSet::default();
            data.extend([5, 6]);
            assert_eq!(sorted(data.query(all)), [&5, &6]);
        }

        // interplay with combinators ///////////////////////////////////////////

        #[test]
        fn collection_queries_compose_with_unstable_combinators() {
            use crate::query::{except_unstable, intersect_unstable};

            type Target = (HashMap<i32, char>, HashSet<i32>);
            fn map_keys(t: &Target) -> impl Iterator<Item = &i32> {
                t.0.query(keys)
            }
            fn set_all(t: &Target) -> impl Iterator<Item = &i32> {
                t.1.query(all)
            }

            let target: Target = (sample_map(), [2, 3, 4].into_iter().collect());
            assert_eq!(
                sorted(target.query(intersect_unstable(map_keys, set_all))),
                [&2, &3]
            );
            assert_eq!(
                sorted(target.query(except_unstable(map_keys, set_all))),
                [&1]
            );
        }
    }
}
