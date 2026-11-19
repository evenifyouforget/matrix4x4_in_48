#[derive(Default, PartialEq, Eq, Debug)]
struct Matrix4x4<T> {
    elements: [T;16]
}

impl <T> Matrix4x4<T> {
    fn get(&self, y: usize, x: usize) -> &T {
        &self.elements[y * 4 + x]
    }
    fn get_mut(&mut self, y: usize, x: usize) -> &mut T {
        &mut self.elements[y * 4 + x]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_matrix() {
        let _mat = Matrix4x4::<i32>::default();
    }

    #[test]
    fn default_is_zero() {
        let mat = Matrix4x4::<i32>::default();
        for y in 0..4 {
            for x in 0..4 {
                assert_eq!(*mat.get(y,x), 0);
            }
        }
    }

    #[test]
    fn set_get() {
        let mut mat = Matrix4x4::<usize>::default();
        for y in 0..4 {
            for x in 0..4 {
                let some_value = x * 10 + y + 100;
                *mat.get_mut(y,x) = some_value;
                assert_eq!(*mat.get(y,x), some_value);
            }
        }
    }

    #[test]
    fn set_get_i32() {
        let mut mat = Matrix4x4::<i32>::default();
        for y in 0..4 {
            for x in 0..4 {
                let some_value = (x * 10 + y + 100) as i32;
                *mat.get_mut(y,x) = some_value;
                assert_eq!(*mat.get(y,x), some_value);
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
}
