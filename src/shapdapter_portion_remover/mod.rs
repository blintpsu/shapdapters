/// This is a shapdapter.
/// There is one public function in each shapdapter called adapt_shapew which
/// is meant to do one atomic modification on a shape.
/// In this case we remove a random 25% of the given shape.
/// Top left is not necessary (and gives a warning) because it's the default
const QUADRANT_TOP_RIGHT: usize = 1;
const QUADRANT_BOTTOM_LEFT: usize = 2;
const QUADRANT_BOTTOM_RIGHT: usize = 3;

const COLOR_WHITE: usize = 0xFFFFFF;

/// This particular shapdapter removes a random 25% of a given shape
pub fn adapt_shape(current_shape: Vec<usize>) -> Vec<usize> {
    // since tile sizes are power of two we can derive the width and height
    // sqrt implementation from stack overflow user named Dave Vogt edited by a user named trent
    // (https://stackoverflow.com/questions/25165627/how-do-i-use-stdnumsqrt-to-compute-the-square-root-of-a-number).
    remove_shape_portion(
        current_shape.clone(),
        f64::sqrt(current_shape.len() as f64) as usize,
        f64::sqrt(current_shape.len() as f64) as usize,
    )
}

/// Removes a random 25% from a shape
fn remove_shape_portion(
    current_shape: Vec<usize>,
    current_width: usize,
    current_height: usize,
) -> Vec<usize> {
    let mut new_shape = Vec::new();

    let mut x_start = 0;
    let mut y_start = 0;
    let mut x_end = current_width / 2;
    let mut y_end = current_height / 2;

    let portion_to_remove = rand::random_range(0..4);

    // we only need to handle the top right, bottom left and bottom right
    // quadrants.  the top left is handled by default
    if portion_to_remove == QUADRANT_TOP_RIGHT {
        x_start = current_width / 2;
        x_end = current_width;
    } else if portion_to_remove == QUADRANT_BOTTOM_LEFT {
        y_start = current_height / 2;
        y_end = current_height;
    } else if portion_to_remove == QUADRANT_BOTTOM_RIGHT {
        x_start = current_width / 2;
        x_end = current_width;
        y_start = current_height / 2;
        y_end = current_height;
    }

    for y in 0..current_height {
        for x in 0..current_width {
            if x >= x_start && x < x_end && y >= y_start && y < y_end {
                new_shape.push(COLOR_WHITE);
            } else {
                new_shape.push(current_shape[y * current_width + x]);
            }
        }
    }

    new_shape
}
