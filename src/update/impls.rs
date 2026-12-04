use super::Update;

///////////////////////////////////////////////////////////////////////////////

macro_rules! impl_update_tuple {
    ($($T:ident),*) => {
        impl<_Target, $($T),*> Update<_Target> for ($($T,)*)
        where
            _Target: ?Sized + ,
            $( $T: Update<_Target>, )*
        {
            type Output = ( $( <$T as Update< _Target>>::Output, )* );

            fn execute(self, _target: & mut _Target) -> Self::Output {
                #[allow(non_snake_case)]
                let ($($T,)*) = self;

                $(
                    #[allow(non_snake_case)]
                    let $T = Update::< _Target>::execute($T, _target);
                )*


                ( $($T,)* )
            }
        }
    };
}

impl_update_tuple! { Q1 }
impl_update_tuple! { Q1, Q2 }
impl_update_tuple! { Q1, Q2, Q3 }
impl_update_tuple! { Q1, Q2, Q3, Q4 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22, Q23 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22, Q23, Q24 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22, Q23, Q24, Q25 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22, Q23, Q24, Q25, Q26 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22, Q23, Q24, Q25, Q26, Q27 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22, Q23, Q24, Q25, Q26, Q27, Q28 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22, Q23, Q24, Q25, Q26, Q27, Q28, Q29 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22, Q23, Q24, Q25, Q26, Q27, Q28, Q29, Q30 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22, Q23, Q24, Q25, Q26, Q27, Q28, Q29, Q30, Q31 }
impl_update_tuple! { Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8, Q9, Q10, Q11, Q12, Q13, Q14, Q15, Q16, Q17, Q18, Q19, Q20, Q21, Q22, Q23, Q24, Q25, Q26, Q27, Q28, Q29, Q30, Q31, Q32 }

///////////////////////////////////////////////////////////////////////////////

#[cfg(test)]
mod tests {
    use core::cell::Cell;

    use super::*;
    use crate::update::Updatable;
    use crate::update::test_util::*;

    // `impl Update for (U1, ..., Un)` ///////////////////////////////////////////

    #[test]
    fn one_tuple_wraps_output() {
        let mut x = 1;
        let out: (i32,) = x.update((Add(2),));
        assert_eq!(out, (3,));
        assert_eq!(x, 3);
    }

    #[test]
    fn pair_returns_outputs_in_position() {
        let mut x = 1;
        assert_eq!(x.update((Add(1), Mul(10))), (2, 20));
        assert_eq!(x, 20);
    }

    #[test]
    fn elements_execute_left_to_right() {
        let mut a = 3;
        let mut b = 3;
        assert_eq!(a.update((Add(1), Mul(2))), (4, 8));
        assert_eq!(b.update((Mul(2), Add(1))), (6, 7));
    }

    #[test]
    fn each_element_observes_previous_modifications() {
        let mut x = 0;
        let out = x.update((Add(1), Add(1), Add(1), Add(1)));
        assert_eq!(out, (1, 2, 3, 4));
    }

    #[test]
    fn each_element_executes_exactly_once_in_order() {
        let log = &Cell::new(0);
        let mut x = 0;
        x.update((Log(log, 1), Log(log, 2), Log(log, 3), Log(log, 4)));
        assert_eq!(log.get(), 1234);
    }

    #[test]
    fn elements_all_receive_the_same_target() {
        let log = &Cell::new(0);
        let mut x = 0;
        let addr = &x as *const i32 as *const ();
        let (a, b, c) = x.update((Log(log, 1), Log(log, 2), Log(log, 3)));
        assert_eq!((a, b, c), (addr, addr, addr));
    }

    #[test]
    fn elements_may_have_different_output_types() {
        struct Reset;
        impl Update<i32> for Reset {
            type Output = ();
            fn execute(self, target: &mut i32) {
                *target = 0;
            }
        }
        struct IsZero;
        impl Update<i32> for IsZero {
            type Output = bool;
            fn execute(self, target: &mut i32) -> bool {
                *target == 0
            }
        }

        let mut x = 5;
        let out: (bool, (), bool, i32) = x.update((IsZero, Reset, IsZero, Add(7)));
        assert_eq!(out, (false, (), true, 7));
    }

    #[test]
    fn tuples_nest() {
        let mut x = 1;
        let out = x.update(((Add(1), (Mul(3),)), (Add(-1), Mul(2))));
        assert_eq!(out, ((2, (6,)), (5, 10)));
        assert_eq!(x, 10);
    }

    #[test]
    fn nested_tuples_execute_like_flat_tuples() {
        let log = &Cell::new(0);
        let mut x = 0;
        x.update(((Log(log, 1), Log(log, 2)), Log(log, 3), (Log(log, 4),)));
        assert_eq!(log.get(), 1234);
    }

    #[test]
    fn tuple_execute_and_update_are_equivalent() {
        let (mut a, mut b) = (2, 2);
        let u = (Mul(4), Add(1));
        assert_eq!(u.clone().execute(&mut a), b.update(u));
        assert_eq!(a, b);
    }

    #[test]
    fn tuple_can_be_cloned_and_reused() {
        let mut x = 0;
        let u = (Add(1), Mul(2));
        x.update(u.clone());
        x.update(u);
        assert_eq!(x, 6);
    }

    #[test]
    fn tuple_works_on_unsized_target() {
        let log = &Cell::new(0);
        let mut data = [1, 2, 3];
        let slice: &mut [i32] = &mut data;
        let addr = slice.as_ptr() as *const ();
        let (a, b) = slice.update((Log(log, 1), Log(log, 2)));
        assert_eq!((a, b), (addr, addr));
        assert_eq!(log.get(), 12);
    }

    macro_rules! assert_tuple_arity {
        ($($n:tt)*) => {{
            let mut x = 0i32;
            let out = x.update(( $( Add($n), )* ));
            let got = [ $( out.$n, )* ];
            // Each element adds its index, so outputs are triangular numbers.
            let mut expected = [0i32; [$($n,)*].len()];
            let mut acc = 0;
            for (i, e) in expected.iter_mut().enumerate() {
                acc += i as i32;
                *e = acc;
            }
            assert_eq!(got, expected);
            assert_eq!(x, acc);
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
}
