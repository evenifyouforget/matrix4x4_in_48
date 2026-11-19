#[derive(Default)]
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
        let mat = Matrix4x4::<i32>::default();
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
}
