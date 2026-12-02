use std::ops::Add;
use std::ops::Mul;
use std::ops::Sub;

use num_traits::Zero;

#[derive(Default, PartialEq, Eq, Debug, Copy, Clone)]
pub struct Matrix4x4<T: Copy> {
    elements: [T; 16],
}

impl<T: Copy> Matrix4x4<T> {
    fn get(&self, y: usize, x: usize) -> &T {
        &self.elements[y * 4 + x]
    }
    fn get_mut(&mut self, y: usize, x: usize) -> &mut T {
        &mut self.elements[y * 4 + x]
    }
}

impl<T: Add<Output = T> + Sub<Output = T> + Mul<Output = T> + Zero + Default + Copy> Matrix4x4<T> {
    pub fn multiply_naive(&self, other: &Matrix4x4<T>) -> Matrix4x4<T> {
        let mut result = Matrix4x4::<T>::default();
        for y in 0..4 {
            for x in 0..4 {
                let mut entry = T::zero();
                for z in 0..4 {
                    entry = entry + *self.get(y, z) * *other.get(z, x);
                }
                *result.get_mut(y, x) = entry;
            }
        }
        result
    }

    pub fn multiply_winograd(&self, other: &Matrix4x4<T>) -> Matrix4x4<T> {
        let mut result = Matrix4x4::<T>::default();
        let mut a_aus = [T::zero(); 4];
        let mut b_aus = [T::zero(); 4];

        for (i, element_a) in a_aus.iter_mut().enumerate() {
            *element_a = *self.get(i, 0) * *self.get(i, 1) + *self.get(i, 2) * *self.get(i, 3);
        }

        for (j, element_b) in b_aus.iter_mut().enumerate() {
            *element_b = *other.get(0, j) * *other.get(1, j) + *other.get(2, j) * *other.get(3, j);
        }

        for (i, element_a) in a_aus.iter().enumerate() {
            for (j, element_b) in b_aus.iter().enumerate() {
                *result.get_mut(i, j) = (*self.get(i, 0) + *other.get(1, j))
                    * (*self.get(i, 1) + *other.get(0, j))
                    + (*self.get(i, 2) + *other.get(3, j)) * (*self.get(i, 3) + *other.get(2, j))
                    - *element_a
                    - *element_b;
            }
        }

        result
    }
}

impl<T: Add<Output = T> + Sub<Output = T> + Mul<Output = T> + Zero + Default + Copy> Zero
    for Matrix4x4<T>
{
    fn zero() -> Self {
        Matrix4x4 {
            elements: [T::zero(); 16],
        }
    }

    fn is_zero(&self) -> bool {
        self.elements.iter().all(|value| value.is_zero())
    }
}

impl<T: Add<Output = T> + Sub<Output = T> + Mul<Output = T> + Zero + Default + Copy> Add
    for Matrix4x4<T>
{
    type Output = Matrix4x4<T>;

    fn add(self, rhs: Self) -> Self::Output {
        let mut result = Matrix4x4::<T>::default();
        for y in 0..4 {
            for x in 0..4 {
                *result.get_mut(y, x) = *self.get(y, x) + *rhs.get(y, x);
            }
        }
        result
    }
}

impl<T: Add<Output = T> + Sub<Output = T> + Mul<Output = T> + Zero + Default + Copy> Sub
    for Matrix4x4<T>
{
    type Output = Matrix4x4<T>;

    fn sub(self, rhs: Self) -> Self::Output {
        let mut result = Matrix4x4::<T>::default();
        for y in 0..4 {
            for x in 0..4 {
                *result.get_mut(y, x) = *self.get(y, x) - *rhs.get(y, x);
            }
        }
        result
    }
}

impl<T: Add<Output = T> + Sub<Output = T> + Mul<Output = T> + Zero + Default + Copy> Mul
    for Matrix4x4<T>
{
    type Output = Matrix4x4<T>;

    fn mul(self, rhs: Self) -> Self::Output {
        self.multiply_winograd(&rhs)
    }
}

#[cfg(test)]
mod tests {
    use std::{
        ops::{Add, Mul, Sub},
        sync::atomic::{AtomicUsize, Ordering},
    };

    use super::*;
    use approx::assert_relative_eq;
    use num_traits::Zero;
    use rand::{RngExt, SeedableRng, rngs::ChaCha8Rng};

    #[derive(Default, Copy, Clone, Debug)]
    struct MulCount<'a, T> {
        count: Option<&'a AtomicUsize>,
        value: T,
    }

    impl<T> From<T> for MulCount<'_, T> {
        fn from(value: T) -> Self {
            Self { count: None, value }
        }
    }

    impl<'a, T: PartialEq> PartialEq for MulCount<'a, T> {
        fn eq(&self, other: &Self) -> bool {
            self.value == other.value
        }
    }

    impl<'a, T: Zero> Zero for MulCount<'a, T> {
        fn zero() -> Self {
            T::zero().into()
        }

        fn is_zero(&self) -> bool {
            self.value.is_zero()
        }
    }

    impl<'a, T: Add<Output = T>> Add for MulCount<'a, T> {
        type Output = MulCount<'a, T>;

        fn add(self, rhs: Self) -> Self::Output {
            MulCount {
                count: self.count,
                value: self.value + rhs.value,
            }
        }
    }

    impl<'a, T: Sub<Output = T>> Sub for MulCount<'a, T> {
        type Output = MulCount<'a, T>;

        fn sub(self, rhs: Self) -> Self::Output {
            MulCount {
                count: self.count,
                value: self.value - rhs.value,
            }
        }
    }

    impl<'a, T: Mul<Output = T>> Mul for MulCount<'a, T> {
        type Output = MulCount<'a, T>;

        fn mul(self, rhs: Self) -> Self::Output {
            self.count.unwrap().fetch_add(1, Ordering::Relaxed); // panic is intentional
            MulCount {
                count: self.count,
                value: self.value * rhs.value,
            }
        }
    }

    fn make_identity() -> Matrix4x4<i32> {
        let mut mat = Matrix4x4::<i32>::default();
        for y in 0..4 {
            *mat.get_mut(y, y) = 1;
        }
        return mat;
    }

    fn make_example_matrix() -> Matrix4x4<i32> {
        let mut mat = Matrix4x4::<i32>::default();
        for y in 0..4 {
            for x in 0..4 {
                let some_value = (x * 10 + y + 100) as i32;
                *mat.get_mut(y, x) = some_value;
            }
        }
        return mat;
    }

    fn make_example_matrix_2() -> Matrix4x4<i32> {
        let mut mat = Matrix4x4::<i32>::default();
        for y in 0..4 {
            for x in 0..4 {
                let some_value = (y * 5 + x) as i32 - 9;
                *mat.get_mut(y, x) = some_value;
            }
        }
        return mat;
    }

    fn make_random_matrix_seeded_i64(seed: u64) -> Matrix4x4<i64> {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let mut mat = Matrix4x4::<i64>::default();
        for y in 0..4 {
            for x in 0..4 {
                // this should not overflow
                let some_value = rng.random_range(-759250124..759250124);
                *mat.get_mut(y, x) = some_value;
            }
        }
        mat
    }

    fn into_mul_counting<'a, T: Add + Sub + Mul + Zero + Copy>(
        count: &'a AtomicUsize,
        original: Matrix4x4<T>,
    ) -> Matrix4x4<MulCount<'a, T>> {
        Matrix4x4 {
            elements: original.elements.map(|value| MulCount {
                count: Some(count),
                value,
            }),
        }
    }

    fn make_random_matrix_seeded_f64(seed: u64) -> Matrix4x4<f64> {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let mut mat = Matrix4x4::<f64>::default();
        for y in 0..4 {
            for x in 0..4 {
                // this should not overflow
                let some_value = rng.random_range(-1e100..1e100);
                *mat.get_mut(y, x) = some_value;
            }
        }
        mat
    }

    #[test]
    fn create_matrix() {
        let _mat = Matrix4x4::<i32>::default();
    }

    #[test]
    fn default_is_zero() {
        let mat = Matrix4x4::<i32>::default();
        for y in 0..4 {
            for x in 0..4 {
                assert_eq!(*mat.get(y, x), 0);
            }
        }
    }

    #[test]
    fn set_get() {
        let mut mat = Matrix4x4::<usize>::default();
        for y in 0..4 {
            for x in 0..4 {
                let some_value = x * 10 + y + 100;
                *mat.get_mut(y, x) = some_value;
                assert_eq!(*mat.get(y, x), some_value);
            }
        }
    }

    #[test]
    fn set_get_i32() {
        let mut mat = Matrix4x4::<i32>::default();
        for y in 0..4 {
            for x in 0..4 {
                let some_value = (x * 10 + y + 100) as i32;
                *mat.get_mut(y, x) = some_value;
                assert_eq!(*mat.get(y, x), some_value);
            }
        }
    }

    #[test]
    fn equals() {
        let all_zero = Matrix4x4::<i32>::default();
        let mut mat = Matrix4x4::<i32>::default();
        assert_eq!(mat, all_zero);
        *mat.get_mut(1, 1) = 1;
        assert_ne!(mat, all_zero);
    }

    #[test]
    fn zero_times_something() {
        let all_zero = Matrix4x4::<i32>::default();
        let mat = make_example_matrix();
        let mul_result = all_zero.multiply_naive(&mat);
        assert_eq!(mul_result, all_zero);
    }

    #[test]
    fn something_times_zero() {
        let all_zero = Matrix4x4::<i32>::default();
        let mat = make_example_matrix();
        let mul_result = mat.multiply_naive(&all_zero);
        assert_eq!(mul_result, all_zero);
    }

    #[test]
    fn identity_times_something() {
        let identity = make_identity();
        let mat = make_example_matrix();
        let mul_result = identity.multiply_naive(&mat);
        assert_eq!(mul_result, mat);
    }

    #[test]
    fn something_times_identity() {
        let identity = make_identity();
        let mat = make_example_matrix();
        let mul_result = mat.multiply_naive(&identity);
        assert_eq!(mul_result, mat);
    }

    #[test]
    fn not_commutative() {
        let mat_1 = make_example_matrix();
        let mat_2 = make_example_matrix_2();
        let mul_result_1 = mat_1.multiply_naive(&mat_2);
        let mul_result_2 = mat_2.multiply_naive(&mat_1);
        assert_ne!(mul_result_1, mul_result_2);
    }

    #[test]
    fn specific_matrices() {
        // Input matrices were randomly generated with numpy.random and multiplied with numpy
        let mat_1 = Matrix4x4 {
            elements: [0, 9, -5, -5, -4, 7, -6, 4, -8, -5, -5, 9, -4, 6, -3, 2],
        };
        let mat_2 = Matrix4x4 {
            elements: [-8, 9, -6, 3, 2, 2, -10, 6, -7, -10, -9, 6, 3, -9, -5, -2],
        };
        let mat_expected_1_2 = Matrix4x4 {
            elements: [
                38, 113, -20, 34, 100, 2, -12, -14, 116, -113, 98, -102, 71, -12, -19, 2,
            ],
        };
        let mat_expected_2_1 = Matrix4x4 {
            elements: [
                0, 39, 7, 28, 48, 118, 10, -80, 88, -52, 122, -74, 84, -23, 70, -100,
            ],
        };
        let mul_result_1_2 = mat_1.multiply_naive(&mat_2);
        let mul_result_2_1 = mat_2.multiply_naive(&mat_1);
        assert_eq!(mul_result_1_2, mat_expected_1_2);
        assert_eq!(mul_result_2_1, mat_expected_2_1);
    }

    #[test]
    fn zero_times_something_winograd() {
        let all_zero = Matrix4x4::<i32>::default();
        let mat = make_example_matrix();
        let mul_result = all_zero.multiply_winograd(&mat);
        assert_eq!(mul_result, all_zero);
    }

    #[test]
    fn something_times_zero_winograd() {
        let all_zero = Matrix4x4::<i32>::default();
        let mat = make_example_matrix();
        let mul_result = mat.multiply_winograd(&all_zero);
        assert_eq!(mul_result, all_zero);
    }

    #[test]
    fn identity_times_something_winograd() {
        let identity = make_identity();
        let mat = make_example_matrix();
        let mul_result = identity.multiply_winograd(&mat);
        assert_eq!(mul_result, mat);
    }

    #[test]
    fn something_times_identity_winograd() {
        let identity = make_identity();
        let mat = make_example_matrix();
        let mul_result = mat.multiply_winograd(&identity);
        assert_eq!(mul_result, mat);
    }

    #[test]
    fn not_commutative_winograd() {
        let mat_1 = make_example_matrix();
        let mat_2 = make_example_matrix_2();
        let mul_result_1 = mat_1.multiply_winograd(&mat_2);
        let mul_result_2 = mat_2.multiply_winograd(&mat_1);
        assert_ne!(mul_result_1, mul_result_2);
    }

    #[test]
    fn specific_matrices_winograd() {
        // Input matrices were randomly generated with numpy.random and multiplied with numpy
        let mat_1 = Matrix4x4 {
            elements: [0, 9, -5, -5, -4, 7, -6, 4, -8, -5, -5, 9, -4, 6, -3, 2],
        };
        let mat_2 = Matrix4x4 {
            elements: [-8, 9, -6, 3, 2, 2, -10, 6, -7, -10, -9, 6, 3, -9, -5, -2],
        };
        let mat_expected_1_2 = Matrix4x4 {
            elements: [
                38, 113, -20, 34, 100, 2, -12, -14, 116, -113, 98, -102, 71, -12, -19, 2,
            ],
        };
        let mat_expected_2_1 = Matrix4x4 {
            elements: [
                0, 39, 7, 28, 48, 118, 10, -80, 88, -52, 122, -74, 84, -23, 70, -100,
            ],
        };
        let mul_result_1_2 = mat_1.multiply_winograd(&mat_2);
        let mul_result_2_1 = mat_2.multiply_winograd(&mat_1);
        assert_eq!(mul_result_1_2, mat_expected_1_2);
        assert_eq!(mul_result_2_1, mat_expected_2_1);
    }

    #[test]
    fn random_matrices_i64_compare() {
        for seed in 10..100 {
            let mat_1 = make_random_matrix_seeded_i64(seed);
            let mat_2 = make_random_matrix_seeded_i64(seed + 1000);
            let mat_1_2_naive = mat_1.multiply_naive(&mat_2);
            let mat_1_2_winograd = mat_1.multiply_winograd(&mat_2);
            assert_eq!(mat_1_2_winograd, mat_1_2_naive);
        }
    }

    #[test]
    fn random_matrices_f64_compare() {
        for seed in 10..100 {
            let mat_1 = make_random_matrix_seeded_f64(seed);
            let mat_2 = make_random_matrix_seeded_f64(seed + 1000);
            let mat_1_2_naive = mat_1.multiply_naive(&mat_2);
            let mat_1_2_winograd = mat_1.multiply_winograd(&mat_2);
            for i in 0..4 {
                for j in 0..4 {
                    assert_relative_eq!(
                        *mat_1_2_winograd.get(i, j),
                        *mat_1_2_naive.get(i, j),
                        max_relative = 1e-13
                    );
                }
            }
        }
    }

    #[test]
    fn naive_uses_64_mul() {
        let count = AtomicUsize::new(0);
        let mat_1 = into_mul_counting(&count, make_example_matrix());
        let mat_2 = into_mul_counting(&count, make_example_matrix_2());
        let _ = mat_1.multiply_naive(&mat_2);
        assert_eq!(count.load(Ordering::Relaxed), 64);
    }

    #[test]
    fn winograd_uses_48_mul() {
        let count = AtomicUsize::new(0);
        let mat_1 = into_mul_counting(&count, make_example_matrix());
        let mat_2 = into_mul_counting(&count, make_example_matrix_2());
        let _ = mat_1.multiply_winograd(&mat_2);
        assert_eq!(count.load(Ordering::Relaxed), 48);
    }

    #[test]
    fn multiply_matrix_of_matrix() {
        let mat_1 = Matrix4x4::<Matrix4x4<i32>>::zero();
        let mat_2 = Matrix4x4::<Matrix4x4<i32>>::zero();
        let mul_result = mat_1 * mat_2;
        assert!(mul_result.is_zero());
    }
}
