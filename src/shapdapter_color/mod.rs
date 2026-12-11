/// This is a shapdapter.
/// There is one public function in each shapdapter called adapt_shapew which
/// is meant to do one atomic modification on a shape.
/// It takes takes in the vector representation of a shape within a power-of-two tile
///  and returns the modified shape as a vector.
/// This particular shapdapter selects a random rainbow color (ROYGBIV)
/// and changes the color of the given shape to that color
/// Google's default AI response was used for the color values
const COLOR_RED: usize = 0xFF0000;
const COLOR_ORANGE: usize = 0xFFA500;
const COLOR_YELLOW: usize = 0xFFFF00;
const COLOR_GREEN: usize = 0x00FF00;
const COLOR_BLUE: usize = 0x0000FF;
const COLOR_INDIGO: usize = 0x4B0082;
const COLOR_VIOLET: usize = 0x7F00FF;
const COLOR_WHITE: usize = 0xFFFFFF;

/// Generic adapt shape function
/// This specific shapdapter colors the shape a random rainbow (ROYGBIV) color.
pub fn adapt_shape(current_shape: Vec<usize>) -> Vec<usize> {
    let color = rand::random_range(0..7);

    let mut new_shape = Vec::new();

    match color {
        0 => new_shape = color_shape(current_shape.clone(), COLOR_RED),
        1 => new_shape = color_shape(current_shape.clone(), COLOR_ORANGE),
        2 => new_shape = color_shape(current_shape.clone(), COLOR_YELLOW),
        3 => new_shape = color_shape(current_shape.clone(), COLOR_GREEN),
        4 => new_shape = color_shape(current_shape.clone(), COLOR_BLUE),
        5 => new_shape = color_shape(current_shape.clone(), COLOR_INDIGO),
        6 => new_shape = color_shape(current_shape.clone(), COLOR_VIOLET),
        _ => println!("Invalid color - shouldn't happen"),
    }

    new_shape
}

/// colors a specific shape with a given color (rainbow in this program)
/// black is the default color for shapes and white is the background color.
fn color_shape(shape: Vec<usize>, target_color: usize) -> Vec<usize> {
    let mut new_shape = Vec::new();

    for i in 0..shape.len() {
        if shape[i] != COLOR_WHITE {
            new_shape.push(target_color);
        } else {
            new_shape.push(COLOR_WHITE);
        }
    }

    new_shape
}
