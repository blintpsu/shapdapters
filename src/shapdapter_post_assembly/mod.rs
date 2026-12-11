/// This is the post assembly processor included for efficiency
/// As it's often more efficient to work on the entire canvas than to do it
/// at each asembly step.
/// In this case I want to find the blank (white) spaces that are completely
/// enclosed by other shapes and color them in with a random rainbow color (ROYGBIV)
/// The easiest way to do that is to first flood fill every white space black.  
/// Then to flood fill only the perimeter back to white which leaves the only black spaces
///  enclosed spaces so that when I find one I can color it in.
use crate::shapdaptercommon;

const COLOR_BLACK: usize = 0x000000;
const COLOR_RED: usize = 0xFF0000;
const COLOR_ORANGE: usize = 0xFFA500;
const COLOR_YELLOW: usize = 0xFFFF00;
const COLOR_GREEN: usize = 0x00FF00;
const COLOR_BLUE: usize = 0x0000FF;
const COLOR_INDIGO: usize = 0x4B0082;
const COLOR_VIOLET: usize = 0x7F00FF;
const COLOR_WHITE: usize = 0xFFFFFF;

pub fn run_post_assembly_processes(
    current_canvas: Vec<usize>,
    current_width: usize,
    current_height: usize,
) -> Vec<usize> {
    flood_fill_canvas(current_canvas.clone(), current_width, current_height)
}

/// Flood fills a canvas by keeping a list of pixels that need to be visited
fn flood_fill_canvas(
    current_canvas: Vec<usize>,
    current_width: usize,
    current_height: usize,
) -> Vec<usize> {
    let mut new_canvas = current_canvas.clone();

    // find the first white pixels and flood fill them black
    for y in 0..current_height {
        for x in 0..current_width {
            if new_canvas[y * current_width + x] == COLOR_WHITE {
                new_canvas = shapdaptercommon::flood_fill(
                    x,
                    y,
                    current_width,
                    current_height,
                    new_canvas.clone(),
                    COLOR_WHITE,
                    COLOR_BLACK,
                );
            }
        }
    }

    // Next find black pixels only on the edges and fill them in white
    for y in 0..current_height {
        for x in 0..current_width {
            if x == 0 || x == current_width - 1 || y == 0 || y == current_height - 1 {
                if new_canvas[y * current_width + x] == COLOR_BLACK {
                    new_canvas = shapdaptercommon::flood_fill(
                        x,
                        y,
                        current_width,
                        current_height,
                        new_canvas.clone(),
                        COLOR_BLACK,
                        COLOR_WHITE,
                    );
                }
            }
        }
    }

    // Now if we have black pixels they're interior pixels pick and random target color and fill them.
    for y in 0..current_height {
        for x in 0..current_width {
            if new_canvas[y * current_width + x] == COLOR_BLACK {
                let color = rand::random_range(0..7);
                let mut target_color = COLOR_BLACK;
                match color {
                    0 => target_color = COLOR_RED,
                    1 => target_color = COLOR_ORANGE,
                    2 => target_color = COLOR_YELLOW,
                    3 => target_color = COLOR_GREEN,
                    4 => target_color = COLOR_BLUE,
                    5 => target_color = COLOR_INDIGO,
                    6 => target_color = COLOR_VIOLET,
                    _ => println!("Invalid color - shouldn't happen"),
                }

                new_canvas = shapdaptercommon::flood_fill(
                    x,
                    y,
                    current_width,
                    current_height,
                    new_canvas.clone(),
                    COLOR_BLACK,
                    target_color,
                );
            }
        }
    }

    new_canvas
}
