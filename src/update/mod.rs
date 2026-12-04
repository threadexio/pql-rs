///////////////////////////////////////////////////////////////////////////////

/// An update that can be executed against a target of type `T`.
///
/// An update describes how to modify a target. It is executed with
/// [`execute`](Update::execute), or with [`Updatable::update`] on the target.
/// Unlike a [`Query`](crate::Query), an update has exclusive access to the
/// target and may modify it. It may also return a value, its output.
///
/// Updates are consumed when executed. To execute an update more than once,
/// clone it first.
///
/// # Implementors
///
/// `pql` implements `Update` for tuples of 1 to 32 updates. A tuple executes
/// each of its updates in order and returns a tuple of their outputs. Each
/// update observes the modifications made by the updates before it.
///
/// # Examples
///
/// Implementing `Update`:
///
/// ```
/// # use pql::prelude::*;
/// struct Push(i32);
///
/// impl Update<Vec<i32>> for Push {
///     type Output = ();
///
///     fn execute(self, target: &mut Vec<i32>) -> Self::Output {
///         target.push(self.0);
///     }
/// }
///
/// struct Pop;
///
/// impl Update<Vec<i32>> for Pop {
///     type Output = Option<i32>;
///
///     fn execute(self, target: &mut Vec<i32>) -> Self::Output {
///         target.pop()
///     }
/// }
///
/// let mut my_vec: Vec<i32> = vec![1, 2, 3];
///
/// my_vec.update(Push(4));
/// assert_eq!(my_vec, [1, 2, 3, 4]);
///
/// let popped = my_vec.update(Pop);
/// assert_eq!(popped, Some(4));
/// assert_eq!(my_vec, [1, 2, 3]);
/// ```
///
/// Executing several updates with a tuple:
///
/// ```
/// # use pql::prelude::*;
/// # struct Push(i32);
/// #
/// # impl Update<Vec<i32>> for Push {
/// #     type Output = ();
/// #
/// #     fn execute(self, target: &mut Vec<i32>) -> Self::Output {
/// #         target.push(self.0);
/// #     }
/// # }
/// #
/// # struct Pop;
/// #
/// # impl Update<Vec<i32>> for Pop {
/// #     type Output = Option<i32>;
/// #
/// #     fn execute(self, target: &mut Vec<i32>) -> Self::Output {
/// #         target.pop()
/// #     }
/// # }
/// let mut my_vec: Vec<i32> = vec![1, 2, 3];
///
/// let ((), first, second) = my_vec.update((Push(4), Pop, Pop));
/// assert_eq!(first, Some(4));
/// assert_eq!(second, Some(3));
/// assert_eq!(my_vec, [1, 2]);
/// ```
pub trait Update<T>
where
    T: ?Sized,
{
    /// The type of the value returned when the update is executed.
    type Output;

    /// Executes the update against `target`, returning its output.
    ///
    /// This is equivalent to [`target.update(self)`](Updatable::update).
    ///
    /// # Examples
    ///
    /// ```
    /// # use pql::prelude::*;
    /// # struct Push(i32);
    /// #
    /// # impl Update<Vec<i32>> for Push {
    /// #     type Output = ();
    /// #
    /// #     fn execute(self, target: &mut Vec<i32>) -> Self::Output {
    /// #         target.push(self.0);
    /// #     }
    /// # }
    /// #
    /// # struct Pop;
    /// #
    /// # impl Update<Vec<i32>> for Pop {
    /// #     type Output = Option<i32>;
    /// #
    /// #     fn execute(self, target: &mut Vec<i32>) -> Self::Output {
    /// #         target.pop()
    /// #     }
    /// # }
    /// let mut my_vec: Vec<i32> = vec![1, 2, 3];
    ///
    /// let popped = Pop.execute(&mut my_vec);
    /// assert_eq!(popped, Some(3));
    /// assert_eq!(my_vec, [1, 2]);
    /// ```
    fn execute(self, target: &mut T) -> Self::Output;
}

///////////////////////////////////////////////////////////////////////////////

/// An extension trait for executing updates with method syntax.
///
/// This trait is implemented for every type `T` and every update `U` that can
/// be executed against `T`. It cannot be, and need not be, implemented
/// manually.
///
/// For any target and update, `target.update(update)` is equivalent to
/// [`update.execute(&mut target)`](Update::execute).
///
/// # Examples
///
/// ```
/// # use pql::prelude::*;
/// # struct Push(i32);
/// #
/// # impl Update<Vec<i32>> for Push {
/// #     type Output = ();
/// #
/// #     fn execute(self, target: &mut Vec<i32>) -> Self::Output {
/// #         target.push(self.0);
/// #     }
/// # }
/// #
/// # struct Pop;
/// #
/// # impl Update<Vec<i32>> for Pop {
/// #     type Output = Option<i32>;
/// #
/// #     fn execute(self, target: &mut Vec<i32>) -> Self::Output {
/// #         target.pop()
/// #     }
/// # }
/// let mut my_vec: Vec<i32> = vec![1, 2, 3];
///
/// let popped = my_vec.update(Pop);
/// assert_eq!(popped, Some(3));
/// assert_eq!(my_vec, [1, 2]);
/// ```
pub trait Updatable<U>
where
    U: Update<Self>,
{
    /// Executes `update` against `self`, returning its output.
    ///
    /// This is equivalent to [`update.execute(self)`](Update::execute).
    ///
    /// # Examples
    ///
    /// ```
    /// # use pql::prelude::*;
    /// # struct Push(i32);
    /// #
    /// # impl Update<Vec<i32>> for Push {
    /// #     type Output = ();
    /// #
    /// #     fn execute(self, target: &mut Vec<i32>) -> Self::Output {
    /// #         target.push(self.0);
    /// #     }
    /// # }
    /// #
    /// # struct Pop;
    /// #
    /// # impl Update<Vec<i32>> for Pop {
    /// #     type Output = Option<i32>;
    /// #
    /// #     fn execute(self, target: &mut Vec<i32>) -> Self::Output {
    /// #         target.pop()
    /// #     }
    /// # }
    /// let mut my_vec: Vec<i32> = vec![1, 2, 3];
    ///
    /// my_vec.update(Push(4));
    /// assert_eq!(my_vec, [1, 2, 3, 4]);
    /// ```
    #[inline]
    fn update(&mut self, update: U) -> U::Output {
        update.execute(self)
    }
}

impl<T, U> Updatable<U> for T
where
    T: ?Sized,
    U: Update<T>,
{
}

///////////////////////////////////////////////////////////////////////////////

mod impls;

///////////////////////////////////////////////////////////////////////////////

/// Updates shared by the update test modules.
#[cfg(test)]
pub(crate) mod test_util {
    use core::cell::Cell;

    use super::Update;

    /// Adds a value to the target and returns the new value.
    #[derive(Debug, Clone)]
    pub struct Add(pub i32);

    impl Update<i32> for Add {
        type Output = i32;

        fn execute(self, target: &mut i32) -> Self::Output {
            *target += self.0;
            *target
        }
    }

    /// Multiplies the target by a value and returns the new value.
    #[derive(Debug, Clone)]
    pub struct Mul(pub i32);

    impl Update<i32> for Mul {
        type Output = i32;

        fn execute(self, target: &mut i32) -> Self::Output {
            *target *= self.0;
            *target
        }
    }

    /// Records the order in which it was executed into a shared log, and
    /// returns the address of the target it was executed against.
    #[derive(Debug, Clone, Copy)]
    pub struct Log<'c>(pub &'c Cell<u64>, pub u64);

    impl<T: ?Sized> Update<T> for Log<'_> {
        type Output = *const ();

        fn execute(self, target: &mut T) -> Self::Output {
            self.0.set(self.0.get() * 10 + self.1);
            target as *const T as *const ()
        }
    }
}

#[cfg(test)]
mod tests {
    use core::cell::Cell;

    use super::test_util::*;
    use super::*;

    #[test]
    fn execute_modifies_target_and_returns_output() {
        let mut x = 1;
        assert_eq!(Add(2).execute(&mut x), 3);
        assert_eq!(x, 3);
    }

    #[test]
    fn update_modifies_target_and_returns_output() {
        let mut x = 1;
        assert_eq!(x.update(Add(2)), 3);
        assert_eq!(x, 3);
    }

    #[test]
    fn update_and_execute_are_equivalent() {
        let (mut a, mut b) = (5, 5);
        assert_eq!(a.update(Mul(3)), Mul(3).execute(&mut b));
        assert_eq!(a, b);
    }

    #[test]
    fn update_executes_exactly_once() {
        let log = Cell::new(0);
        let mut x = 0;
        x.update(Log(&log, 1));
        assert_eq!(log.get(), 1);
    }

    #[test]
    fn update_receives_the_target_itself() {
        let log = Cell::new(0);
        let mut x = 0;
        let addr = x.update(Log(&log, 1));
        assert_eq!(addr, &x as *const i32 as *const ());
    }

    #[test]
    fn successive_updates_observe_previous_modifications() {
        let mut x = 1;
        x.update(Add(1));
        x.update(Mul(5));
        x.update(Add(-3));
        assert_eq!(x, 7);
    }

    #[test]
    fn cloned_update_can_be_executed_again() {
        let mut x = 0;
        let u = Add(4);
        x.update(u.clone());
        x.update(u);
        assert_eq!(x, 8);
    }

    #[test]
    fn update_can_move_owned_data_into_target() {
        struct NotClone(i32);
        struct Replace(NotClone);
        impl Update<Option<NotClone>> for Replace {
            type Output = Option<NotClone>;
            fn execute(self, target: &mut Option<NotClone>) -> Self::Output {
                target.replace(self.0)
            }
        }

        let mut slot = None;
        assert!(slot.update(Replace(NotClone(1))).is_none());
        let old = slot.update(Replace(NotClone(2)));
        assert_eq!(old.map(|n| n.0), Some(1));
        assert_eq!(slot.map(|n| n.0), Some(2));
    }

    #[test]
    fn update_output_can_be_unit() {
        struct Clear;
        impl Update<i32> for Clear {
            type Output = ();
            fn execute(self, target: &mut i32) {
                *target = 0;
            }
        }
        let mut x = 9;
        let out: () = x.update(Clear);
        assert_eq!(out, ());
        assert_eq!(x, 0);
    }

    #[test]
    fn works_on_unsized_slice_target() {
        struct Reverse;
        impl Update<[i32]> for Reverse {
            type Output = usize;
            fn execute(self, target: &mut [i32]) -> usize {
                target.reverse();
                target.len()
            }
        }
        let mut data = [1, 2, 3];
        let slice: &mut [i32] = &mut data;
        assert_eq!(slice.update(Reverse), 3);
        assert_eq!(data, [3, 2, 1]);
    }

    #[test]
    fn works_on_unsized_str_target() {
        struct Upper;
        impl Update<str> for Upper {
            type Output = ();
            fn execute(self, target: &mut str) {
                target.make_ascii_uppercase();
            }
        }
        let mut buf = *b"crab";
        let s: &mut str = core::str::from_utf8_mut(&mut buf).unwrap();
        s.update(Upper);
        assert_eq!(&buf, b"CRAB");
    }

    #[test]
    fn works_on_trait_object_target() {
        trait Counter {
            fn bump(&mut self) -> u32;
        }
        struct Simple(u32);
        impl Counter for Simple {
            fn bump(&mut self) -> u32 {
                self.0 += 1;
                self.0
            }
        }
        struct Bump;
        impl Update<dyn Counter> for Bump {
            type Output = u32;
            fn execute(self, target: &mut (dyn Counter + 'static)) -> u32 {
                target.bump()
            }
        }

        let mut counter = Simple(0);
        let target: &mut (dyn Counter + 'static) = &mut counter;
        assert_eq!(target.update(Bump), 1);
        assert_eq!(target.update(Bump), 2);
        assert_eq!(counter.0, 2);
    }

    #[test]
    fn one_update_type_can_target_several_types() {
        struct Double;
        impl Update<i32> for Double {
            type Output = ();
            fn execute(self, target: &mut i32) {
                *target *= 2;
            }
        }
        impl Update<f64> for Double {
            type Output = ();
            fn execute(self, target: &mut f64) {
                *target *= 2.0;
            }
        }
        let (mut i, mut f) = (3, 1.5);
        i.update(Double);
        f.update(Double);
        assert_eq!((i, f), (6, 3.0));
    }

    #[test]
    fn generic_update_works_for_any_target() {
        let log = Cell::new(0);
        let mut a = 0u8;
        let mut b = [0u16; 3];
        let mut c = ();
        a.update(Log(&log, 1));
        b.update(Log(&log, 2));
        c.update(Log(&log, 3));
        assert_eq!(log.get(), 123);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn works_on_collections() {
        use alloc::vec;
        use alloc::vec::Vec;

        struct Push(i32);
        impl Update<Vec<i32>> for Push {
            type Output = usize;
            fn execute(self, target: &mut Vec<i32>) -> usize {
                target.push(self.0);
                target.len()
            }
        }

        let mut v = vec![1];
        assert_eq!(v.update(Push(2)), 2);
        assert_eq!(v.update((Push(3), Push(4))), (3, 4));
        assert_eq!(v, [1, 2, 3, 4]);
    }
}
