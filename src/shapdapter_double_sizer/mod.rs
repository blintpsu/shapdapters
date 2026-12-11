/// This is a shapdapter.
/// There is one public function in each shapdapter called adapt_shapew which
/// is meant to do one atomic modification on a shape. 
/// It takes takes in the vector representation of a shape within a power-of-two tile
//  and returns the modified shape as a vector.

/// This particular shapdapter doubles the size of the shape it's given.

/// Generic adapt shape function
pub fn adapt_shape (current_shape: Vec<usize>) -> Vec<usize> {
    
    // since tile sizes are power of two we can derive the width and height
    double_size_shape(current_shape.clone(), f64::sqrt(current_shape.len() as f64) as usize, f64::sqrt(current_shape.len() as f64) as usize)
}

/// Double the size of a shape by duplicating each pixel.
fn double_size_shape(current_shape: Vec<usize>, width: usize, height: usize) -> Vec<usize> {
    let mut new_shape = Vec::new();

    for y in 0..height {
        let mut line = Vec::new();
        for x in 0..width {
            line.push(current_shape[y * width + x]);
            line.push(current_shape[y * width + x]);
        }

        // prefixing to avoid the warnings for code understanding purproses.
        for _i in 0..2 {
            for j in 0..line.len() {
                new_shape.push(line[j]);
            }
        }
    }

    new_shape
}