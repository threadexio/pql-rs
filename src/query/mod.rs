///////////////////////////////////////////////////////////////////////////////

/// A query that can be executed against a target of type `T`.
///
/// A query describes how to obtain a value, its output, from a target. It is
/// executed with [`execute`](Query::execute), or with [`Queryable::query`] on
/// the target. The lifetime `'a` is the lifetime of the borrow of the target,
/// which allows the output to borrow from it.
///
/// Queries are consumed when executed. To execute a query more than once, clone
/// it first.
///
/// Queries can be combined with the provided methods, such as
/// [`union`](Query::union) and [`map`](Query::map), to build more complex
/// queries.
///
/// # Implementors
///
/// `pql` implements `Query` for:
///
/// - [`all`], [`keys`] and [`values`], for the standard collections.
/// - Closures and functions that take a `&T`, which are called with the target.
/// - [`Option<Q>`], which executes the inner query if it is [`Some`].
/// - Tuples of up to 32 queries, which execute each query in order and return a
///   tuple of their outputs.
/// - The combinators in this module, such as [`union`] and [`Map`].
///
/// # Examples
///
/// Basic usage:
///
/// ```
/// # use pql::prelude::*;
/// let my_vec: Vec<&str> = vec!["my key1", "rusty", "crab"];
///
/// let mut results = all.execute(&my_vec).copied();
/// assert_eq!(results.next(), Some("my key1"));
/// assert_eq!(results.next(), Some("rusty"));
/// assert_eq!(results.next(), Some("crab"));
/// assert_eq!(results.next(), None);
/// ```
///
/// Closures and tuples:
///
/// ```
/// # use pql::prelude::*;
/// # use std::collections::BTreeMap;
/// let my_map: BTreeMap<&str, i32> = BTreeMap::from_iter([
///   ("my key1", 42),
///   ("rusty", 0),
///   ("crab", -1)
/// ]);
///
/// let total = |m: &BTreeMap<&str, i32>| m.values().sum::<i32>();
///
/// let (mut names, total) = my_map.query((keys, total));
/// assert_eq!(names.next(), Some(&"crab"));
/// assert_eq!(names.next(), Some(&"my key1"));
/// assert_eq!(names.next(), Some(&"rusty"));
/// assert_eq!(names.next(), None);
/// assert_eq!(total, 41);
/// ```
///
/// Implementing `Query` for a custom type:
///
/// ```
/// # use pql::prelude::*;
/// struct Playlist {
///     songs: Vec<&'static str>,
/// }
///
/// impl<'a> Query<'a, Playlist> for all {
///     type Output = std::slice::Iter<'a, &'static str>;
///
///     fn execute(self, target: &'a Playlist) -> Self::Output {
///         target.songs.iter()
///     }
/// }
///
/// let playlist = Playlist {
///     songs: vec!["crab rave", "rusty", "crab rave"],
/// };
///
/// let mut results = playlist.query(dedup(all)).copied();
/// assert_eq!(results.next(), Some("crab rave"));
/// assert_eq!(results.next(), Some("rusty"));
/// assert_eq!(results.next(), None);
/// ```
pub trait Query<'a, T>
where
    T: ?Sized + 'a,
{
    /// The type of the value returned when the query is executed.
    type Output;

    /// Executes the query against `target`, returning its output.
    ///
    /// This is equivalent to [`target.query(self)`](Queryable::query).
    ///
    /// # Examples
    ///
    /// ```
    /// # use pql::prelude::*;
    /// let my_vec: Vec<&str> = vec!["my key1", "rusty", "crab"];
    ///
    /// let mut results = all.execute(&my_vec).copied();
    /// assert_eq!(results.next(), Some("my key1"));
    /// assert_eq!(results.next(), Some("rusty"));
    /// assert_eq!(results.next(), Some("crab"));
    /// assert_eq!(results.next(), None);
    /// ```
    fn execute(self, target: &'a T) -> Self::Output;

    cfg_alloc! {
        /// Creates a query that returns the distinct results of this query.
        ///
        /// This is equivalent to [`dedup(self)`](dedup). See its documentation
        /// for more.
        #[inline]
        fn dedup(self) -> dedup<Self>
        where
            Self: Sized,
        {
            dedup(self)
        }
    }

    cfg_std! {
        /// Creates a query that returns the distinct results of this query, in
        /// an unspecified order.
        ///
        /// This is equivalent to [`dedup_unstable(self)`](dedup_unstable). See
        /// its documentation for more.
        #[inline]
        fn dedup_unstable(self) -> dedup_unstable<Self>
        where
            Self: Sized,
        {
            dedup_unstable(self)
        }
    }

    cfg_alloc! {
        /// Creates a query that returns the results of this query that are not
        /// returned by `other`.
        ///
        /// This is equivalent to [`except(self, other)`](except). See its
        /// documentation for more.
        #[inline]
        fn except<Q>(self, other: Q) -> except<Self, Q>
        where
            Self: Sized,
        {
            except(self, other)
        }
    }

    cfg_std! {
        /// Creates a query that returns the results of this query that are not
        /// returned by `other`, in an unspecified order.
        ///
        /// This is equivalent to [`except_unstable(self,
        /// other)`](except_unstable). See its documentation for more.
        #[inline]
        fn except_unstable<Q>(self, other: Q) -> except_unstable<Self, Q>
        where
            Self: Sized,
        {
            except_unstable(self, other)
        }
    }

    cfg_alloc! {
        /// Creates a query that returns the results of this query that are also
        /// returned by `other`.
        ///
        /// This is equivalent to [`intersect(self, other)`](intersect). See its
        /// documentation for more.
        #[inline]
        fn intersect<Q>(self, other: Q) -> intersect<Self, Q>
        where
            Self: Sized,
        {
            intersect(self, other)
        }
    }

    cfg_std! {
        /// Creates a query that returns the results of this query that are also
        /// returned by `other`, in an unspecified order.
        ///
        /// This is equivalent to [`intersect_unstable(self,
        /// other)`](intersect_unstable). See its documentation for more.
        #[inline]
        fn intersect_unstable<Q>(self, other: Q) -> intersect_unstable<Self, Q>
        where
            Self: Sized,
        {
            intersect_unstable(self, other)
        }
    }

    cfg_alloc! {
        /// Creates a query that returns the Cartesian product of the results of
        /// this query and `other`.
        ///
        /// This is equivalent to [`product(self, other)`](product). See its
        /// documentation for more.
        #[inline]
        fn product<Q>(self, other: Q) -> product<Self, Q>
        where
            Self: Sized,
        {
            product(self, other)
        }
    }

    /// Creates a query that applies `f` to the output of this query.
    ///
    /// This is equivalent to [`map(self, f)`](map). See its documentation for
    /// more.
    #[inline]
    fn map<O, F>(self, f: F) -> Map<Self, F>
    where
        F: FnOnce(Self::Output) -> O,
        Self: Sized,
    {
        map(self, f)
    }

    /// Creates a query that returns the results of this query, followed by the
    /// results of `other`.
    ///
    /// This is equivalent to [`union(self, other)`](union). See its
    /// documentation for more.
    #[inline]
    fn union<Q>(self, other: Q) -> union<Self, Q>
    where
        Self: Sized,
    {
        union(self, other)
    }
}

///////////////////////////////////////////////////////////////////////////////

/// An extension trait for executing queries with method syntax.
///
/// This trait is implemented for every type `T` and every query `Q` that can be
/// executed against `T`. It cannot be, and need not be, implemented manually.
///
/// For any target and query, `target.query(query)` is equivalent to
/// [`query.execute(&target)`](Query::execute).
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
pub trait Queryable<'a, Q>: 'a
where
    Q: Query<'a, Self>,
{
    /// Executes `query` against `self`, returning its output.
    ///
    /// This is equivalent to [`query.execute(self)`](Query::execute).
    ///
    /// # Examples
    ///
    /// ```
    /// # use pql::prelude::*;
    /// let my_vec: Vec<&str> = vec!["my key1", "rusty", "crab"];
    ///
    /// let (mut results, count) = my_vec.query((all, |v: &Vec<&str>| v.len()));
    /// assert_eq!(results.next(), Some(&"my key1"));
    /// assert_eq!(results.next(), Some(&"rusty"));
    /// assert_eq!(results.next(), Some(&"crab"));
    /// assert_eq!(results.next(), None);
    /// assert_eq!(count, 3);
    /// ```
    #[inline]
    fn query(&'a self, query: Q) -> Q::Output {
        query.execute(self)
    }
}

impl<'a, T, Q> Queryable<'a, Q> for T
where
    T: ?Sized + 'a,
    Q: Query<'a, Self>,
{
}

///////////////////////////////////////////////////////////////////////////////

mod impls;
pub use self::impls::{all, keys, values};

cfg_alloc! {
    #[path = "dedup.rs"]
    mod _dedup;
    pub use self::_dedup::{Dedup, dedup};
}

cfg_std! {
    #[path = "dedup_unstable.rs"]
    mod _dedup_unstable;
    pub use self::_dedup_unstable::{DedupUnstable, dedup_unstable};
}

cfg_alloc! {
    #[path = "except.rs"]
    mod _except;
    pub use self::_except::{Except, except};
}

cfg_std! {
    #[path = "except_unstable.rs"]
    mod _except_unstable;
    pub use self::_except_unstable::{ExceptUnstable, except_unstable};
}

cfg_alloc! {
    #[path = "intersect.rs"]
    mod _intersect;
    pub use self::_intersect::{Intersect, intersect};
}

cfg_std! {
    #[path = "intersect_unstable.rs"]
    mod _intersect_unstable;
    pub use self::_intersect_unstable::{IntersectUnstable, intersect_unstable};
}

cfg_alloc! {
    #[path = "product.rs"]
    mod _product;
    pub use self::_product::{Product, product};
}

#[path = "map.rs"]
mod _map;
pub use self::_map::{Map, map};

#[path = "union.rs"]
mod _union;
pub use self::_union::{Union, union};

///////////////////////////////////////////////////////////////////////////////

/// Helpers shared by the combinator test modules.
#[cfg(test)]
#[allow(dead_code)] // not every helper is used under every feature set
pub(crate) mod test_util {
    use core::iter::FusedIterator;

    /// Alphabet used for exhaustive enumeration of small inputs.
    pub const ALPHABET: u8 = 3;
    /// Longest sequence produced by [`for_each_seq`].
    pub const MAX_LEN: usize = 4;

    /// A target holding two independent sequences, so binary combinators can
    /// be exercised with arbitrary left/right inputs against a single target.
    pub type Pair<'x> = (&'x [u8], &'x [u8]);

    pub fn lhs<'x>(t: &Pair<'x>) -> core::slice::Iter<'x, u8> {
        t.0.iter()
    }

    pub fn rhs<'x>(t: &Pair<'x>) -> core::slice::Iter<'x, u8> {
        t.1.iter()
    }

    /// Calls `f` with every sequence of length `0..=MAX_LEN` over `0..ALPHABET`.
    pub fn for_each_seq(mut f: impl FnMut(&[u8])) {
        for len in 0..=MAX_LEN {
            let count = (ALPHABET as usize).pow(len as u32);
            for mut n in 0..count {
                let mut buf = [0u8; MAX_LEN];
                for slot in buf.iter_mut().take(len) {
                    *slot = (n % ALPHABET as usize) as u8;
                    n /= ALPHABET as usize;
                }
                f(&buf[..len]);
            }
        }
    }

    /// Calls `f` with every pair of sequences produced by [`for_each_seq`].
    pub fn for_each_pair(mut f: impl FnMut(&[u8], &[u8])) {
        for_each_seq(|a| for_each_seq(|b| f(a, b)));
    }

    /// Statically asserts that an iterator implements [`FusedIterator`].
    pub fn assert_fused<I: FusedIterator>(_: &I) {}

    /// Drains `iter`, checking at every step that `size_hint` is consistent
    /// with the number of items actually remaining, and that the iterator
    /// keeps returning `None` once exhausted.
    pub fn assert_size_hint_valid<I>(mut iter: I)
    where
        I: Iterator + Clone,
    {
        loop {
            let remaining = iter.clone().count();
            let (lo, hi) = iter.size_hint();
            assert!(lo <= remaining, "lower bound {lo} > remaining {remaining}");
            if let Some(hi) = hi {
                assert!(remaining <= hi, "upper bound {hi} < remaining {remaining}");
            }
            if iter.next().is_none() {
                assert_eq!(remaining, 0);
                break;
            }
        }
        for _ in 0..3 {
            assert!(iter.next().is_none());
        }
    }

    /// Like [`assert_size_hint_valid`], but requires `size_hint` (and `len`
    /// for [`ExactSizeIterator`]s) to be exact at every step.
    pub fn assert_size_hint_exact<I>(mut iter: I)
    where
        I: Iterator + Clone,
    {
        loop {
            let remaining = iter.clone().count();
            assert_eq!(iter.size_hint(), (remaining, Some(remaining)));
            if iter.next().is_none() {
                break;
            }
        }
    }

    /// Drains `iter`, which must yield exactly `len` items, checking that
    /// `size_hint` is exact at every step. Works for non-`Clone` iterators.
    pub fn assert_size_hint_exact_for_len<I: Iterator>(mut iter: I, len: usize) {
        for remaining in (0..=len).rev() {
            assert_eq!(iter.size_hint(), (remaining, Some(remaining)));
            assert_eq!(iter.next().is_some(), remaining > 0);
        }
        assert!(iter.next().is_none());
    }

    /// Asserts `ExactSizeIterator::len` matches the true remaining count at
    /// every step of iteration.
    pub fn assert_len_exact<I>(mut iter: I)
    where
        I: ExactSizeIterator + Clone,
    {
        loop {
            let remaining = iter.clone().count();
            assert_eq!(iter.len(), remaining);
            if iter.next().is_none() {
                break;
            }
        }
    }
}
