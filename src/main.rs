// Brian Linton
// Shapdapters
// Rust Programming Fall 2026 - Final Project
use error_iter::ErrorIter as _;
use log::error;
use pixels::{Error, Pixels, SurfaceTexture};
use rand;
use std::collections::HashSet;
use std::env;
use std::num::ParseIntError;
use std::sync::Arc;
use winit::dpi::LogicalSize;
use winit::event::{Event, WindowEvent};
use winit::event_loop::EventLoop;
use winit::keyboard::KeyCode;
use winit::window::Window;
use winit_input_helper::WinitInputHelper;

/// Shape consts
/// I'm using consts due to problems I ran into picking a random enum value.
const SHAPE_SQUARE: usize = 0;
const SHAPE_CIRCLE: usize = 1;
const SHAPE_VERTICAL_RECTANGLE: usize = 2;
const SHAPE_HORIZONTAL_RECTANGLE: usize = 3;

const WINDOW_WIDTH: usize = 1024;
const WINDOW_HEIGHT: usize = 768;

const TOP: usize = 0;
const BOTTOM: usize = 1;
const LEFT: usize = 2;
const RIGHT: usize = 3;

// Top left is not necessary (and gives a warning) because it's the default
const QUADRANT_TOP_RIGHT: usize = 1;
const QUADRANT_BOTTOM_LEFT: usize = 2;
const QUADRANT_BOTTOM_RIGHT: usize = 3;

// Default google AI answers taken for color values
const COLOR_BLACK: usize = 0x000000;
const COLOR_RED: usize = 0xFF0000;
const COLOR_ORANGE: usize = 0xFFA500;
const COLOR_YELLOW: usize = 0xFFFF00;
const COLOR_GREEN: usize = 0x00FF00;
const COLOR_BLUE: usize = 0x0000FF;
const COLOR_INDIGO: usize = 0x4B0082;
const COLOR_VIOLET: usize = 0x7F00FF;
const COLOR_WHITE: usize = 0xFFFFFF;

/// An invalid grid size.
/// This enum was adpated from Bart Massey's Chomp library skeleton.
/// https://github.com/pdx-cs-rust/hw-chomp-skeleton
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapdapterError {
    /// Shapes must not be 0, 0 and must not be generated on a square grid.
    /// Any other size raises this image.
    InvalidSize {
        /// The requested width.
        width: usize,
        /// The requested number of columns.
        height: usize,
    },
    InvalidPoint,
}

/// This struct initially came from https://github.com/parasyte/pixels/blob/c681486feaaaf413b2db5c7b57d342677f0dfd87/examples/minimal-winit/src/main.rs
/// it previously had fields that are unnecessary for my implementation and it is now empty because the adapted implementation is useful.
struct World;

impl std::error::Error for ShapdapterError {}

/// This formatter was adpated from Bart Massey's Chomp library skeleton.
/// https://github.com/pdx-cs-rust/hw-chomp-skeleton
impl std::fmt::Display for ShapdapterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidSize { width, height } => {
                write!(
                    f,
                    "Tile size must be square and not have 0 width or height: {width} rows, {height} columns"
                )
            }
            Self::InvalidPoint {} => {
                write!(f, "Invalid coordinates given")
            }
        }
    }
}

/// (NOTE: Default AI response gave me the 0x format for hex color values)
fn initialize_tile(width: usize, height: usize) -> Vec<usize> {
    let mut tile = Vec::<usize>::new();

    // NOTE:  I don't like using while here but since I'm not using an index variable
    // a for loop is giving me a warning
    let mut count = 0;
    while count < width * height {
        tile.push(COLOR_WHITE);
        count += 1;
    }

    return tile;
}

/// Generate a vertical rectangle
/// NOTE:  width and height represents the tile size.  In the case of the
/// vertical rectangle it fills in half the columns in the center of the tile
/// top to bottom.
// TODO: Change i and js to x and ys
fn generate_vertical_rectangle(width: usize, height: usize) -> Vec<usize> {
    let mut rectangle = Vec::<usize>::new();

    // Prefixing rather than rewriting to a while in order to avoid the warning
    // because the x, y structure helps with code understanding
    for _y in 0..height {
        for _x in 0..width / 2 {
            rectangle.push(COLOR_BLACK);
        }

        for _x in width / 2..width {
            rectangle.push(COLOR_WHITE);
        }
    }

    return rectangle;
}

/// Generate a horizontal rectangle
/// NOTE:  width and height represents the tile size.  In the case of the
/// horizontal rectangle it fills in half the columns in the center of the tile
/// left to right
fn generate_horizontal_rectangle(width: usize, height: usize) -> Vec<usize> {
    let mut rectangle = Vec::<usize>::new();

    // Prefixing in this fucntion rather than rewriting to a while in order to avoid the warning
    // because the x, y structure helps with code understanding
    for _y in 0..height / 2 {
        for _x in 0..width {
            rectangle.push(COLOR_WHITE);
        }
    }

    for _y in height / 2..height {
        for _x in 0..width {
            rectangle.push(COLOR_BLACK);
        }
    }

    return rectangle;
}

/// Generate a square by filling the entire width and height with 0 (black)
/// NOTE:  width and height represents the tile size.  In the case of the
/// square it fills the entire tile but that's not the case for all shapes.
fn generate_square(width: usize, height: usize) -> Vec<usize> {
    let mut square = Vec::<usize>::new();
    for _i in 0..height {
        for _j in 0..width {
            square.push(COLOR_BLACK);
        }
    }

    return square;
}

pub enum FillState {
    Searching,
    PotentialMatch,
    Filling,
}

fn in_bounds(x: usize, y: usize, width: usize, height: usize) -> bool {
    if x < width && y < height {
        return true;
    }

    return false;
}

/// Generic flood fill algorithm 
/// Had to shift from recursive for stack overflows
/// Description of the algorithm taken from: https://leetcode.com/problems/flood-fill/description/.
fn flood_fill(
    x_pos: usize,
    y_pos: usize,
    width: usize,
    height: usize,
    grid: Vec<usize>,
    starting_color: usize,
    target_color: usize,
) -> Vec<usize> {
    let mut not_visited = Vec::new();

    let mut new_grid = grid.clone();

    // start with the initial point
    if in_bounds(x_pos, y_pos, width, height) && grid[y_pos * width + x_pos] == starting_color {
        new_grid[y_pos * width + x_pos] = target_color;

        if x_pos > 0 && grid[y_pos * width + x_pos - 1] == starting_color {
            not_visited.push((x_pos - 1, y_pos));
        }

        if y_pos > 0 && grid[(y_pos - 1) * width + x_pos] == starting_color {
            not_visited.push((x_pos, y_pos - 1));
        }

        if x_pos < width - 1 && grid[y_pos * width + x_pos + 1] == starting_color {
            not_visited.push((x_pos + 1, y_pos));
        }

        if y_pos < height - 1 && grid[(y_pos + 1) * width + x_pos] == starting_color {
            not_visited.push((x_pos, y_pos + 1));
        }
    }

    while not_visited.len() > 0 {
        let x_pos = not_visited[0].0;
        let y_pos = not_visited[0].1;

        new_grid[y_pos * width + x_pos] = target_color;

        if x_pos > 0
            && new_grid[y_pos * width + x_pos - 1] == starting_color
            && !not_visited.contains(&(x_pos - 1, y_pos))
        {
            not_visited.push((x_pos - 1, y_pos));
        }

        if y_pos > 0
            && new_grid[(y_pos - 1) * width + x_pos] == starting_color
            && !not_visited.contains(&(x_pos, y_pos - 1))
        {
            not_visited.push((x_pos, y_pos - 1));
        }

        if x_pos < width - 1
            && new_grid[y_pos * width + x_pos + 1] == starting_color
            && !not_visited.contains(&(x_pos + 1, y_pos))
        {
            not_visited.push((x_pos + 1, y_pos));
        }

        if y_pos < height - 1
            && new_grid[(y_pos + 1) * width + x_pos] == starting_color
            && !not_visited.contains(&(x_pos, y_pos + 1))
        {
            not_visited.push((x_pos, y_pos + 1));
        }

        not_visited.remove(0);
    }

    new_grid
}

/// Generate a circle.
/// The following three functions (generate_circle, circle_midpoint and circle_points)
/// Uses this algorithm:
/// https://groups.csail.mit.edu/graphics/classes/6.837/F98/Lecture6/circle.html
/// For the most part they are convered from the C code given there.
fn generate_circle(width: usize, height: usize) -> Vec<usize> {
    let mut tile = Vec::<usize>::new();

    let x_center: i32 = (width / 2) as i32;
    let radius: i32 = x_center;
    let y_center: i32 = (height / 2) as i32;

    let pts = circle_midpoint(x_center, y_center, radius);

    // Populate the tile
    for x in 0..height {
        for y in 0..width {
            let test_value = (x as i32, y as i32);
            if pts.contains(&test_value) {
                tile.push(COLOR_BLACK);
            } else {
                tile.push(COLOR_WHITE);
            }
        }
    }

    let filled_tile = flood_fill(
        x_center as usize,
        y_center as usize,
        width,
        height,
        tile.clone(),
        COLOR_WHITE,
        COLOR_BLACK,
    );

    filled_tile
}

/// Since these are all power of 2 tiles the midpoint is actually 4 points.
/// As stated above this is part of:
/// https://groups.csail.mit.edu/graphics/classes/6.837/F98/Lecture6/circle.html
/// For the most part they are convered from the C code given there.
fn circle_midpoint(x_center: i32, y_center: i32, radius: i32) -> HashSet<(i32, i32)> {
    let mut x = 0;
    let mut y = radius;
    let mut p = (5 - radius * 4) / 4;

    let mut points = HashSet::<(i32, i32)>::new();

    // Since these are all even tiles the "midpoint" is 4 pixels not 1
    // populate based on all of the midpoints for an even circle
    points = circle_points(points, x_center, y_center, x, y);
    points = circle_points(points, x_center - 1, y_center, x, y);
    points = circle_points(points, x_center, y_center - 1, x, y);
    points = circle_points(points, x_center - 1, y_center - 1, x, y);
    while x < y {
        x += 1;
        if p < 0 {
            p += 2 * x + 1;
        } else {
            y -= 1;
            p += 2 * (x - y) + 1;
        }
        points = circle_points(points, x_center, y_center, x, y);
        points = circle_points(points, x_center - 1, y_center, x, y);
        points = circle_points(points, x_center, y_center - 1, x, y);
        points = circle_points(points, x_center - 1, y_center - 1, x, y);
    }

    return points;
}

/// Which points represent our circle.
/// As stated above this is part of:
/// https://groups.csail.mit.edu/graphics/classes/6.837/F98/Lecture6/circle.html
/// For the most part they are convered from the C code given there.
fn circle_points(
    mut points: HashSet<(i32, i32)>,
    x_center: i32,
    y_center: i32,
    x: i32,
    y: i32,
) -> HashSet<(i32, i32)> {
    if x == 0 {
        points.insert((x_center, y_center + y));
        points.insert((x_center, y_center - y));
        points.insert((x_center + y, y_center));
        points.insert((x_center - y, y_center));
    } else if x == y {
        points.insert((x_center + x, y_center + y));
        points.insert((x_center - x, y_center + y));
        points.insert((x_center + x, y_center - y));
        points.insert((x_center - x, y_center - y));
    } else if x < y {
        points.insert((x_center + x, y_center + y));
        points.insert((x_center - x, y_center + y));
        points.insert((x_center + x, y_center - y));
        points.insert((x_center - x, y_center - y));
        points.insert((x_center + y, y_center + x));
        points.insert((x_center - y, y_center + x));
        points.insert((x_center + y, y_center - x));
        points.insert((x_center - y, y_center - x));
    }

    return points;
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

/// Generate a random shape (squares, circles, veritcal rectangles, horizontal rectangles)
fn generate_shape(width: usize, height: usize) -> Result<Vec<usize>, ShapdapterError> {
    // Error code adapted from Bart Massey's Chomp library skeleton.  
    // https://github.com/pdx-cs-rust/hw-chomp-skeleton
    // tiles must not have a 0 dimension, must be square and must be a multiple of 2
    if width == 0 || height == 0 || width != height || width % 2 != 0 {
        return Err(ShapdapterError::InvalidSize { width, height });
    }

    let random_number = rand::random_range(0..=3);
    let mut shape = Vec::new();

    match random_number {
        SHAPE_SQUARE => {
            shape = generate_square(width, height);
        }
        SHAPE_CIRCLE => {
            shape = generate_circle(width, height);
        }
        SHAPE_VERTICAL_RECTANGLE => {
            shape = generate_vertical_rectangle(width, height);
        }
        SHAPE_HORIZONTAL_RECTANGLE => {
            shape = generate_horizontal_rectangle(width, height);
        }
        _ => println!("Default shape generation needs to be implemented"),
    }

    return Ok(shape);
}

/// This is taken from the Pixels crate example
/// https://github.com/parasyte/pixels/blob/c681486feaaaf413b2db5c7b57d342677f0dfd87/examples/minimal-winit/src/main.rs
fn log_error<E: std::error::Error + 'static>(method_name: &str, err: E) {
    error!("{method_name}() failed: {err}");
    for source in err.sources().skip(1) {
        error!("  Caused by: {source}");
    }
}

/// This implementation is adapted from the pixels crate example:
/// https://github.com/parasyte/pixels/blob/c681486feaaaf413b2db5c7b57d342677f0dfd87/examples/minimal-winit/src/main.rs
/// code is mostly from the link with some edits for this specific program.
impl World {
    /// Create a new `World` instance that can draw a moving box.
    /// empty struct implementation https://stackoverflow.com/questions/71239203/when-to-use-impl-on-an-empty-struct
    /// Answer given by a user named Locke and edited by a user named William Pursell
    fn new() -> Self {
        World
    }

    /// Draw the `World` state to the frame buffer.
    ///
    /// Assumes the default texture format: `wgpu::TextureFormat::Rgba8UnormSrgb`
    fn draw(
        &self,
        frame: &mut [u8],
        current_canvas: Vec<usize>,
        current_width: usize,
        current_height: usize,
    ) {
        // Get the range in which we draw our pixels.
        
        // Can't draw off the screen.
        if current_width > WINDOW_WIDTH || current_height > WINDOW_HEIGHT {
            return;
        }

        let x_start = (WINDOW_WIDTH - current_width) / 2;
        let y_start = (WINDOW_HEIGHT - current_height) / 2;
        let x_end = x_start + current_width;
        let y_end = y_start + current_height;

        let mut current_canvas_index = 0;
        for (i, pixel) in frame.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let x = i % WINDOW_WIDTH;
            let y = i / WINDOW_WIDTH;

            let have_pixel_to_draw = x >= x_start && x < x_end && y >= y_start && y < y_end && x < WINDOW_WIDTH && y < WINDOW_HEIGHT;

            let mut rgba = [0xff, 0xff, 0xff, 0xff];

            if have_pixel_to_draw {
                // Algorithm to convert to rgb taken from
                // https://math.stackexchange.com/questions/1635999/algorithm-to-convert-integer-to-3-variables-rgb
                // (answer given by a user named terrygarcia)
                let blue = current_canvas[current_canvas_index] % 256;
                let green = ((current_canvas[current_canvas_index] - blue) / 256) % 256;
                let red =
                    ((current_canvas[current_canvas_index] - blue) / (256 * 256)) - green / 256;

                current_canvas_index += 1;
                rgba = [red as u8, green as u8, blue as u8, 0xff];
            }

            pixel.copy_from_slice(&rgba);
        }
    }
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

/// is a tile in our current image occupied by a shape.
fn is_tile_occupied(
    current_canvas: Vec<usize>,
    tile_x: usize,
    tile_y: usize,
    current_width: usize,
    current_height: usize,
    tile_width: usize,
    tile_height: usize,
) -> bool {
    let x_start = tile_x * tile_width;
    let y_start = tile_y * tile_height * current_width;
    let x_end = x_start + tile_width;
    let y_end = y_start + tile_height * current_width;

    for y in 0..current_height {
        for x in 0..current_width {
            //println! ("x {} y index {} x_start {} y_start {} x_end {} y_end {}", x, y*current_width+x, x_start, y_start, x_end, y_end);
            //thread::sleep(time::Duration::from_millis(10));
            if x >= x_start
                && x < x_end
                && y * current_width >= y_start
                && y * current_width < y_end
            {
                if current_canvas[y * current_width + x] != COLOR_WHITE {
                    return true;
                }
            }
        }
    }

    false
}

/// This method checks the given direction to determine which open tiles
/// can be used to place the next shape.
fn find_potential_slots(
    dir: usize,
    current_canvas: Vec<usize>,
    current_width: usize,
    current_height: usize,
    tile_width: usize,
    tile_height: usize,
) -> Vec<(usize, usize)> {
    let mut potential_slots = Vec::new();

    let num_horizontal_tiles = current_width / tile_width;
    let num_vertical_tiles = current_height / tile_height;

    for y in 0..num_vertical_tiles {
        for x in 0..num_horizontal_tiles {
            // for us to a have a potential slot to fill in, then first the current tile needs to be occupied
            if is_tile_occupied(
                current_canvas.clone(),
                x,
                y,
                current_width,
                current_height,
                tile_width,
                tile_height,
            ) {
                // Now the criteira changes slightly depending on direction.  But if we're either on the extreme of the direction or the
                // tile immediately adjectent in the given direction isn't occupied then this can be used in our random selection.
                match dir {
                    TOP => {
                        if y == 0
                            || !is_tile_occupied(
                                current_canvas.clone(),
                                x,
                                y - 1,
                                current_width,
                                current_height,
                                tile_width,
                                tile_height,
                            )
                        {
                            potential_slots.push((x, y));
                        }
                    }
                    BOTTOM => {
                        if y == num_vertical_tiles - 1
                            || !is_tile_occupied(
                                current_canvas.clone(),
                                x,
                                y + 1,
                                current_width,
                                current_height,
                                tile_width,
                                tile_height,
                            )
                        {
                            potential_slots.push((x, y));
                        }
                    }
                    LEFT => {
                        if x == 0
                            || !is_tile_occupied(
                                current_canvas.clone(),
                                x - 1,
                                y,
                                current_width,
                                current_height,
                                tile_width,
                                tile_height,
                            )
                        {
                            potential_slots.push((x, y));
                        }
                    }
                    RIGHT => {
                        if x == num_horizontal_tiles - 1
                            || !is_tile_occupied(
                                current_canvas.clone(),
                                x + 1,
                                y,
                                current_width,
                                current_height,
                                tile_width,
                                tile_height,
                            )
                        {
                            potential_slots.push((x, y));
                        }
                    }
                    _ => println!("Invalid direction given - should not happen"),
                }
            }
        }
    }

    potential_slots
}

/// Function to expand the canvas
/// If we need to expand in any direction we expand the canvas by 1 tile in all directions.
fn expand_canvas(
    current_canvas: Vec<usize>,
    current_width: usize,
    current_height: usize,
    tile_width: usize,
    tile_height: usize,
) -> Vec<usize> {
    let mut new_canvas = Vec::new();

    let mut new_canvas_width = current_width;
    let mut new_canvas_height = current_height;

    new_canvas_width += tile_width * 2;
    new_canvas_height += tile_height * 2;

    let x_start = tile_width;
    let y_start = tile_height;
    let x_end = new_canvas_width - tile_width;
    let y_end = new_canvas_height - tile_height;
    let mut old_canvas_index = 0;
    for y in 0..new_canvas_height {
        for x in 0..new_canvas_width {
            if x >= x_start && x < x_end && y >= y_start && y < y_end {
                new_canvas.push(current_canvas[old_canvas_index]);
                old_canvas_index += 1;
            } else {
                new_canvas.push(COLOR_WHITE);
            }
        }
    }

    new_canvas
}

/// Fills a specific tile in with a specific shape.
fn fill_tile(
    current_canvas: Vec<usize>,
    shape_to_add: Vec<usize>,
    tile_x: usize,
    tile_y: usize,
    current_width: usize,
    current_height: usize,
    tile_width: usize,
    tile_height: usize,
) -> Vec<usize> {
    let mut new_canvas = Vec::new();

    let x_start = tile_x * tile_width;
    let y_start = tile_y * tile_height * current_width;
    let x_end = x_start + tile_width;
    let y_end = y_start + tile_height * current_width;

    let mut new_shape_index = 0;
    for y in 0..current_height {
        for x in 0..current_width {
            if x >= x_start
                && x < x_end
                && y * current_width >= y_start
                && y * current_width < y_end
            {
                new_canvas.push(shape_to_add[new_shape_index]);
                new_shape_index += 1;
            } else {
                new_canvas.push(current_canvas[y * current_width + x])
            }
        }
    }

    new_canvas
}

/// Adds a the given shape to the current canvas.   Shapes are added on the top, bottom, left or right of a given shape.
/// This code works by finding which tiles have an empty tile in the given direction.  Tiles at the edges (the very top, the very bottom, the left edge and the right edge)
/// can always be added to by expanding the canvas.
fn add_shape(
    dir: usize,
    current_canvas: Vec<usize>,
    shape_to_add: Vec<usize>,
    current_width: usize,
    current_height: usize,
    tile_width: usize,
    tile_height: usize,
) -> Vec<usize> {
    let mut new_canvas = Vec::new();

    let potential_tiles = find_potential_slots(
        dir,
        current_canvas.clone(),
        current_width,
        current_height,
        tile_width,
        tile_height,
    );

    // select one of the potential tiles to fill at random
    let tile_selection = rand::random_range(0..potential_tiles.len());
    let source_tile = potential_tiles[tile_selection];

    // If the target tile is on any extreme then we need to expand the canvas
    let num_horizontal_tiles = current_width / tile_width;
    let num_vertical_tiles = current_height / tile_height;

    let mut new_canvas_width = current_width;
    let mut new_canvas_height = current_height;

    let mut source_tile_x = source_tile.0;
    let mut source_tile_y = source_tile.1;

    if source_tile.0 == 0
        || source_tile.0 == num_horizontal_tiles - 1
        || source_tile.1 == 0
        || source_tile.1 == num_vertical_tiles - 1
    {
        new_canvas = expand_canvas(
            current_canvas.clone(),
            current_width,
            current_height,
            tile_width,
            tile_height,
        );

        new_canvas_width += tile_width * 2;
        new_canvas_height += tile_height * 2;
        source_tile_x += 1;
        source_tile_y += 1;
    } else {
        new_canvas = current_canvas.clone();
    }

    let mut dest_tile_x = source_tile_x;
    let mut dest_tile_y = source_tile_y;

    match dir {
        TOP => {
            dest_tile_y -= 1;
        }
        LEFT => {
            dest_tile_x -= 1;
        }
        RIGHT => dest_tile_x += 1,
        BOTTOM => dest_tile_y += 1,
        _ => println!("Invalid placement.  Should not happen"),
    }

    new_canvas = fill_tile(
        new_canvas.clone(),
        shape_to_add,
        dest_tile_x,
        dest_tile_y,
        new_canvas_width,
        new_canvas_height,
        tile_width,
        tile_height,
    );
    new_canvas
}

/// Assembles the given shape by adding it to the current canvas in an adjacent position.
fn assemble_shape(
    tile_width: usize,
    tile_height: usize,
    current_width: usize,
    current_height: usize,
    current_canvas: Vec<usize>,
    shape_to_add: Vec<usize>,
    shape_placement: usize,
) -> Vec<usize> {
    let mut new_canvas = current_canvas.clone();

    match shape_placement {
        TOP => {
            new_canvas = add_shape(
                TOP,
                new_canvas,
                shape_to_add,
                current_width,
                current_height,
                tile_width,
                tile_height,
            );
        }
        LEFT => {
            new_canvas = add_shape(
                LEFT,
                new_canvas,
                shape_to_add,
                current_width,
                current_height,
                tile_width,
                tile_height,
            );
        }
        RIGHT => {
            new_canvas = add_shape(
                RIGHT,
                new_canvas,
                shape_to_add,
                current_width,
                current_height,
                tile_width,
                tile_height,
            );
        }
        BOTTOM => {
            new_canvas = add_shape(
                BOTTOM,
                new_canvas,
                shape_to_add,
                current_width,
                current_height,
                tile_width,
                tile_height,
            );
        }
        _ => println!("Invalid placement"),
    }

    new_canvas
}

/// colors a specific shape with a given color (rainbow in this program)
/// black is the default shape for colors and white is the background color.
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
                new_canvas = flood_fill(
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
                    new_canvas = flood_fill(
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

                new_canvas = flood_fill(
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

/// This is adapted from the pixels crate example
/// https://github.com/parasyte/pixels/blob/c681486feaaaf413b2db5c7b57d342677f0dfd87/examples/minimal-winit/src/main.rs
fn render_shape(
    current_canvas: Vec<usize>,
    current_width: usize,
    current_height: usize,
) -> std::result::Result<(), pixels::Error> {
    env_logger::init();
    let event_loop = EventLoop::new().unwrap();
    let mut input = WinitInputHelper::new();
    let window = {
        let size = LogicalSize::new(WINDOW_WIDTH as f64, WINDOW_HEIGHT as f64);
        #[allow(deprecated)]
        Arc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_title("Hello Pixels")
                        .with_inner_size(size)
                        .with_min_inner_size(size),
                )
                .unwrap(),
        )
    };

    let mut pixels = {
        let window_size = window.inner_size();
        let surface_texture = SurfaceTexture::new(window_size.width, window_size.height, &window);
        Pixels::new(WINDOW_WIDTH as u32, WINDOW_HEIGHT as u32, surface_texture)?
    };
    let world = World::new();

    #[allow(deprecated)]
    let res = event_loop.run(|event, elwt| {
        match event {
            Event::Resumed => {}
            Event::NewEvents(_) => input.step(),
            Event::AboutToWait => input.end_step(),
            Event::DeviceEvent { event, .. } => {
                input.process_device_event(&event);
            }
            Event::WindowEvent { event, .. } => {
                // Handle input events
                if input.process_window_event(&event) {
                    // Close events
                    if input.key_pressed(KeyCode::Escape) || input.close_requested() {
                        elwt.exit();
                        return;
                    }

                    // Resize the window
                    if let Some(size) = input.window_resized()
                        && size.width > 0
                        && size.height > 0
                        && let Err(err) = pixels.resize_surface(size.width, size.height)
                    {
                        log_error("pixels.resize_surface", err);
                        elwt.exit();
                        return;
                    }
                }

                // Draw the current frame
                if event == WindowEvent::RedrawRequested {
                    world.draw(
                        pixels.frame_mut(),
                        current_canvas.clone(),
                        current_width,
                        current_height,
                    );
                    if let Err(err) = pixels.render() {
                        log_error("pixels.render", err);
                        elwt.exit();
                        return;
                    }

                    // Update internal state and request a redraw
                    //world.update();
                    window.request_redraw();
                }
            }
            _ => {}
        }
    });
    res.map_err(|e| Error::UserDefined(Box::new(e)))
}

fn main() -> Result<(), ParseIntError> {
    let mut rounds: usize = 25;
    let mut tile_width: usize = 16;
    let mut tile_height: usize = 16;

    if env::args().len() > 1 {
        let args: Vec<String> = env::args().collect();
        rounds = args[1].parse()?;
        if args.len() > 2 {
            tile_width = args[2].parse()?;
            tile_height = tile_width;
        }
    }

    // Final canvas
    let mut canvas = Vec::new();

    let mut current_width = 0;
    let mut current_height = 0;

    let mut round_count = 0;
    while round_count < rounds {
        let mut working_tile_width: usize = tile_width;
        let mut working_tile_height: usize = tile_height;
        let shape = generate_shape(tile_width, tile_height);

        match shape {
            Ok(s) => {
                let mut new_shape =
                    double_size_shape(s.clone(), working_tile_width, working_tile_height);

                working_tile_width *= 2;
                working_tile_height *= 2;

                new_shape = remove_shape_portion(
                    new_shape.clone(),
                    working_tile_width,
                    working_tile_height,
                );

                let color = rand::random_range(0..7);
                match color {
                    0 => new_shape = color_shape(new_shape.clone(), COLOR_RED),
                    1 => new_shape = color_shape(new_shape.clone(), COLOR_ORANGE),
                    2 => new_shape = color_shape(new_shape.clone(), COLOR_YELLOW),
                    3 => new_shape = color_shape(new_shape.clone(), COLOR_GREEN),
                    4 => new_shape = color_shape(new_shape.clone(), COLOR_BLUE),
                    5 => new_shape = color_shape(new_shape.clone(), COLOR_INDIGO),
                    6 => new_shape = color_shape(new_shape.clone(), COLOR_VIOLET),
                    _ => println!("Invalid color - shouldn't happen"),
                }

                if canvas.len() == 0 {
                    canvas = new_shape.clone();
                    current_width = working_tile_width;
                    current_height = working_tile_height;
                    continue;
                }

                let shape_placement = rand::random_range(0..=3);
                let current_canvas_size = canvas.len();
                //println! ("Crash check 3");
                canvas = assemble_shape(
                    working_tile_width,
                    working_tile_height,
                    current_width,
                    current_height,
                    canvas.clone(),
                    new_shape.clone(),
                    shape_placement,
                );
                //println! ("Crash check 4");

                let new_canvas_size = canvas.len();

                // TODO: This is hacky - fix pls.
                if new_canvas_size != current_canvas_size {
                    current_height += working_tile_height * 2;
                    current_width += working_tile_width * 2;
                }
            }
            Err(ShapdapterError::InvalidSize { .. }) => println!("Shape was of invalid size"),
            Err(ShapdapterError::InvalidPoint {}) => println!("Invalid point was given"),
        }

        round_count += 1;
    }

    canvas = flood_fill_canvas(canvas.clone(), current_width, current_height);
    render_shape(canvas.clone(), current_width, current_height);
    Ok(())
}

#[test]
fn generate_square_test() {
    let test_square = generate_square(16, 16);

    let mut valid = true;
    for i in 0..test_square.len() {
        if test_square[i] != COLOR_BLACK {
            valid = false;
        }
    }
    assert!(valid);
}

#[test]
fn generate_horizontal_rectangle_test() {
    let test_rectangle = generate_horizontal_rectangle(16, 16);

    let mut valid = true;
    let mut color_count = 0;
    for i in 0..test_rectangle.len() {
        if test_rectangle[i] != COLOR_BLACK {
            color_count+= 1;
        }
    }
    assert!(color_count == test_rectangle.len()/2);
}

#[test]
fn generate_vertical_rectangle_test() {
    let test_rectangle = generate_vertical_rectangle(16, 16);

    let mut valid = true;
    let mut color_count = 0;
    for i in 0..test_rectangle.len() {
        if test_rectangle[i] != COLOR_BLACK {
            color_count+= 1;
        }
    }
    assert!(color_count == test_rectangle.len()/2);
}

#[test]
fn generate_circle_rectangle_test() {
    let test_circle = generate_circle(16, 16);

    let mut valid = true;
    let mut color_count = 0;
    for i in 0..test_circle.len() {
        if test_circle[i] != COLOR_BLACK {
            color_count+= 1;
        }
    }

    assert!(color_count == 24);
}