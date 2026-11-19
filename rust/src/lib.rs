pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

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
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }

    #[test]
    fn create_matrix() {
        let mat = Matrix4x4::<i32>::default();
    }
}
