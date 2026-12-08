// 12/7 (emergency MVP) Punch list
// *1.  Fix rectangle generation (horizontal aligned bottom, vertical aligned left)
// 2.  Fix the assembler (add shapes to the permiter, add the desired flood fill)
// 3.  call resizer (tile size check after each generation)
// 4.  Implement remover (remove random 25% of image)
// 5.  call coloring fucntion.
// 6.  Stop the drawing from panicing the program if it's too much for the screen (just don't render if it's off the screen)
// 7.  Implement or remove TODO comments.
// 8.  Comment the code (including proper credit)
// 9.  Implement command line parameters.
// 10.  Update the README.md (including properly naming it and removing the old Readme.md)
// 11.  Eliminate warnings.
// 12.  Run cargo fmt.
// 13.  Run cargo clippy.

use std::sync::Arc;
use error_iter::ErrorIter as _;
use log::error;
use std::f32;
use std::collections::HashSet;
use rand;
use pixels::{Error, Pixels, SurfaceTexture};
use winit::dpi::LogicalSize;
use winit::event::{Event, WindowEvent};
use winit::event_loop::EventLoop;
use winit::keyboard::KeyCode;
use winit::window::Window;
use winit_input_helper::WinitInputHelper;
use std::{thread, time};

// TODO: Allocate using with_capacity where practical

/// Shape consts
/// I'm using consts due to problems I ran into picking a random enum value.
/// TODO: Will return to try to get enums working if time.
const SHAPE_SQUARE: usize = 0;
const SHAPE_CIRCLE: usize = 1;
const SHAPE_VERTICAL_RECTANGLE: usize = 2;
const SHAPE_HORIZONTAL_RECTANGLE: usize = 3;
const DEFAULT_ROUNDS: usize = 10;


const WINDOW_WIDTH: usize = 1920;
const WINDOW_HEIGHT: usize = 1080;
const BOX_SIZE: i16 = 64;

const TOP: usize = 0;
const BOTTOM: usize = 1;
const LEFT:usize = 2;
const RIGHT:usize = 3;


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


/// This struct adapted from https://github.com/parasyte/pixels/blob/c681486feaaaf413b2db5c7b57d342677f0dfd87/examples/minimal-winit/src/main.rs
struct World {
    box_x: usize,
    box_y: usize,
    velocity_x: i16,
    velocity_y: i16,
}

impl std::error::Error for ShapdapterError {}

/// This formatter was adpated from Bart Massey's Chomp library skeleton.
impl std::fmt::Display for ShapdapterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidSize { width, height } => {
                write!(f, "Tile size must be square and not have 0 width or height: {width} rows, {height} columns")
            },
            Self::InvalidPoint {} => {
                write!(f, "Invalid coordinates given")
            }
        }
    }
}

/// Initializes a tile with transparent pixels.
/// Hex value 0xFFFFFF00 
/// (NOTE: Default AI response gave me the 0x format for hex values)
fn initialize_tile(width: usize, height: usize) -> Vec<usize> {
    let mut tile = Vec::<usize>::new();
    for i in 0..width*height {
        tile.push (COLOR_WHITE);
    }

    return tile;
}

/// Generate a vertical rectangle
/// NOTE:  width and height represents the tile size.  In the case of the 
/// vertical rectangle it fills in half the columns in the center of the tile 
/// top to bottom.
// TODO: Change i and js to x and ys
fn generate_vertical_rectangle (width: usize, height: usize) -> Vec<usize> {
    
    let mut rectangle = Vec::<usize>::new();

    for y in 0..height {
        for x in 0..width/2 {
            rectangle.push(COLOR_BLACK);
        }

        for x in width/2..width {
            rectangle.push(COLOR_WHITE);
        }
    }
    
    return rectangle;
}

/// Generate a horizontal rectangle
/// NOTE:  width and height represents the tile size.  In the case of the 
/// horizontal rectangle it fills in half the columns in the center of the tile 
/// left to right
fn generate_horizontal_rectangle (width: usize, height: usize) -> Vec<usize> {
    let mut rectangle = Vec::<usize>::new();
    
    for y in 0..height/2 {
        for x in 0..width {
            rectangle.push (COLOR_WHITE);
        }        
    }

    for y in height/2..height {
        for x in 0..width {
            rectangle.push (COLOR_BLACK);
        }        
    }

    return rectangle;
}

/// Generate a square by filling the entire width and height with 0 (black)
/// NOTE:  width and height represents the tile size.  In the case of the 
/// square it fills the entire tile but that's not the case for all shapes.
fn generate_square (width: usize, height: usize) -> Vec<usize> {
    let mut square = Vec::<usize>::new();
    for i in 0..height {
        for j in 0..width {
            square.push(COLOR_BLACK);
        }
    }
    
    return square;
}

pub enum FillState {
    Searching,
    PotentialMatch,
    Filling
}

fn in_bounds(x: usize, y:usize, width:usize, height: usize) -> bool {
    if  x < width && y < height {
        return true;
    }

    return false;
}

/// This is a generic flood fill function.  
/// Algorithm description taken from:
/// https://leetcode.com/problems/flood-fill/description/
fn flood_fill(x_pos: usize, y_pos: usize, width: usize, height: usize, grid: &mut Vec<usize>, starting_color: usize, target_color:usize) -> Result<Vec<usize>, ShapdapterError> {
    if x_pos > width && y_pos > height {
        return Err(ShapdapterError::InvalidPoint);
    }
    
    if in_bounds(x_pos, y_pos, width, height) && grid[y_pos*width + x_pos] == starting_color {
        grid[y_pos*width + x_pos] = target_color;
        flood_fill(x_pos, y_pos+1, width, height, grid, starting_color, target_color);
        flood_fill(x_pos, y_pos-1, width, height, grid, starting_color, target_color);
        flood_fill(x_pos+1, y_pos, width, height, grid, starting_color, target_color);
        flood_fill(x_pos-1, y_pos, width, height, grid, starting_color, target_color);
    }

    return Ok(grid.clone());
}

// TODO: This makes too big of a circle, fix later.
fn circle_midpoint (x_center: i32, y_center: i32, radius: i32) -> HashSet<(i32, i32)> {
    let mut x = 0;
    let mut y = radius;
    let mut p = (5 - radius*4)/4;

    let mut points = HashSet::<(i32, i32)>::new();

    // Since these are all even tiles the "midpoint" is 4 pixels not 1
    // populate based on all of the midpoints for an even circle
    points = circle_points (points, x_center, y_center, x, y);
    points = circle_points (points, x_center-1, y_center, x, y);
    points = circle_points (points, x_center, y_center-1, x, y);
    points = circle_points (points, x_center-1, y_center-1, x, y);
    while x < y {
        x += 1;
        if p < 0 {
            p += 2*x+1;
        } else {
            y -= 1;
            p += 2*(x-y)+1;
        }
        points = circle_points (points, x_center, y_center, x, y);
        points = circle_points (points, x_center-1, y_center, x, y);    
        points = circle_points (points, x_center, y_center-1, x, y);
        points = circle_points (points, x_center-1, y_center-1, x, y);
    }

    return points;
}

fn circle_points (mut points:HashSet<(i32, i32)>, x_center: i32, y_center: i32, x: i32, y:i32) -> HashSet<(i32, i32)> {
    
    if x == 0 {
        points.insert ((x_center, y_center + y));
        points.insert ((x_center, y_center - y));
        points.insert ((x_center + y, y_center));
        points.insert ((x_center - y, y_center));
    }
    else if x == y {
        points.insert ((x_center + x, y_center + y));
        points.insert ((x_center - x, y_center + y));
        points.insert ((x_center + x, y_center - y));
        points.insert ((x_center - x, y_center - y));
    }
    else if x < y {
        points.insert ((x_center + x, y_center + y));
        points.insert ((x_center - x, y_center + y));
        points.insert ((x_center + x, y_center - y));
        points.insert ((x_center - x, y_center - y));
        points.insert ((x_center + y, y_center + x));
        points.insert ((x_center - y, y_center + x));
        points.insert ((x_center + y, y_center - x));
        points.insert ((x_center - y, y_center - x));
    }

    return points;
}

/// Generate a circle.
/// Uses this algorithm: 
/// https://groups.csail.mit.edu/graphics/classes/6.837/F98/Lecture6/circle.html
fn generate_circle (width: usize, height: usize) -> Vec<usize> {
    let mut tile = Vec::<usize>::new();

    let x_center:i32 = (width/2) as i32;
    let radius: i32 = x_center;
    let y_center: i32 = (height/2) as i32;
        
    let pts = circle_midpoint(x_center, y_center, radius);

    // Populate the tile
    for x in 0..height {
        for y in 0..width {
            let test_value = (x as i32, y as i32);
            if pts.contains(&test_value) {
                tile.push (COLOR_BLACK);
            }
            else {
                tile.push (COLOR_WHITE);
            }
        }
    }

    let mut filled_tile =  flood_fill(x_center as usize, y_center as usize, width, height, &mut tile, COLOR_WHITE, COLOR_BLACK);
    match filled_tile {
        Ok(s) => return s,
        Err(ShapdapterError::InvalidPoint { .. }) => return tile,
        Err(ShapdapterError::InvalidSize { .. }) => return tile,
    }
}

fn generate_shape(width: usize, height: usize) -> Result<Vec<usize>, ShapdapterError> {
    // Error code adapted from Bart Massey's Chomp library skeleton.  tiles 
    // must not have a 0 dimension, must be square and must be a multiple of 2
    if width == 0 || height == 0 || width != height || width % 2 != 0 {
        return Err(ShapdapterError::InvalidSize { width, height });
    }
    
    let random_number = rand::random_range(0..=3);
    let mut shape = Vec::new();

    shape = initialize_tile(width, height);
    
    match random_number {
        SHAPE_SQUARE => { shape = generate_square(width, height); },
        SHAPE_CIRCLE => { shape = generate_circle(width, height); },
        SHAPE_VERTICAL_RECTANGLE => { shape = generate_vertical_rectangle(width, height); },
        SHAPE_HORIZONTAL_RECTANGLE => { shape = generate_horizontal_rectangle(width, height); },
        _ => println! ("Default shape generation needs to be implemented"),
    }

    return Ok(shape);
}

fn print_shape (shape: Vec::<usize>, tile_width: usize, tile_height: usize) {
    if shape.len() > 0 {
        for i in 0..tile_width {
            for j in 0..tile_height {
                if shape[i*tile_height+j] != 0xFFFFFF00 {
                    print!("{}", shape[i*tile_height+j]);
                }
            }
            println!();
        }
    }
} 

/// This is taken from https://github.com/parasyte/pixels/blob/c681486feaaaf413b2db5c7b57d342677f0dfd87/examples/minimal-winit/src/main.rs
fn log_error<E: std::error::Error + 'static>(method_name: &str, err: E) {
    error!("{method_name}() failed: {err}");
    for source in err.sources().skip(1) {
        error!("  Caused by: {source}");
    }
}

/// This is taken from https://github.com/parasyte/pixels/blob/c681486feaaaf413b2db5c7b57d342677f0dfd87/examples/minimal-winit/src/main.rs
impl World {
    /// Create a new `World` instance that can draw a moving box.
    fn new() -> Self {
        Self {
            box_x: 24,
            box_y: 16,
            velocity_x: 1,
            velocity_y: 1,
        }
    }

    /// Update the `World` internal state; bounce the box around the screen.
    /*fn update(&mut self) {
        if self.box_x <= 0 || self.box_x + BOX_SIZE > WINDOW_WIDTH as i16 {
            self.velocity_x *= -1;
        }
        if self.box_y <= 0 || self.box_y + BOX_SIZE > WINDOW_HEIGHT as i16 {
            self.velocity_y *= -1;
        }

        self.box_x += self.velocity_x;
        self.box_y += self.velocity_y;
    }*/

    /// Draw the `World` state to the frame buffer.
    ///
    /// Assumes the default texture format: `wgpu::TextureFormat::Rgba8UnormSrgb`
    fn draw(&self, frame: &mut [u8], current_canvas: Vec<usize>, current_width: usize, current_height: usize) {
            // Get the range in which we draw our pixels.
            let x_start =  (WINDOW_WIDTH - current_width) / 2;
            let y_start = (WINDOW_HEIGHT - current_height) / 2;
            let x_end = x_start + current_width;
            let y_end = y_start + current_height;

            let mut current_canvas_index = 0;
            for (i, pixel) in frame.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let x = i % WINDOW_WIDTH;
                let y = i / WINDOW_WIDTH;

            let have_pixel_to_draw = x >= x_start
                && x < x_end
                && y >= y_start
                && y < y_end;

            //println! ("{} {}", current_width, current_height);

            //println!("{} {} {} {}", x_start, x_end, y_start, y_end);
            let mut rgba = [0xff, 0xff, 0xff, 0xff];

            if have_pixel_to_draw {
                // Algorithm to convert to rgb taken from 
                // https://math.stackexchange.com/questions/1635999/algorithm-to-convert-integer-to-3-variables-rgb
                let blue = current_canvas[current_canvas_index] % 256;
                let green = ((current_canvas[current_canvas_index]-blue)/256) % 256;
                let red = ((current_canvas[current_canvas_index]-blue)/(256*256)) - green/256;
                
                current_canvas_index += 1;
                //println!("{}", current_canvas_index);
                rgba = [red as u8, green as u8, blue as u8, 0xff];
            }

            pixel.copy_from_slice(&rgba);

        }
    }
}

fn double_size_shape(tile_width: usize, tile_height: usize, shape: Vec<usize>) -> Vec<usize> {
    let mut doubled_shape = Vec::new();

    // First double both each entry and line
    for i in 0..tile_height {
        let mut line = Vec::new();
        for j in 0..tile_width {
            line.push (shape[i*tile_width+j]);
            line.push (shape[i*tile_width+j]);

            for k in 0..2 {
                for n in 0..line.len() {
                    doubled_shape.push(line[n]);
                }
            }
        }
    }

    doubled_shape
}

fn is_tile_occupied(current_canvas: Vec<usize>, tile_x: usize, tile_y: usize, current_width: usize, current_height: usize, tile_width: usize, tile_height: usize) -> bool {
    let start_index = (tile_y * tile_height * current_width) + (tile_x * tile_width);

    for i in start_index..tile_height {
        for j in start_index..tile_width { 
            if current_canvas[i * tile_width + j] != COLOR_WHITE {
                return true;
            }
        }
    }

    false
}

fn fill_tile(current_canvas: Vec<usize>, shape_to_add: Vec<usize>, tile_x: usize, tile_y: usize, current_width: usize, current_height: usize, tile_width: usize, tile_height: usize) -> Vec<usize> {
    let mut new_canvas = Vec::new();

    let x_start = (tile_x * tile_width);
    let y_start = (tile_y * tile_height * current_width);
    let x_end = x_start + tile_width;
    let y_end = y_start + tile_height;
    
    let mut new_shape_index = 0;
    for y in 0..current_height {
        for x in 0..current_width {
            if x >= x_start && x < x_end && y >= y_start && y < y_end {
                new_canvas.push(shape_to_add[new_shape_index]);
                new_shape_index+=1;
            }
            else
            {
                new_canvas.push(current_canvas[y*current_width+x])
            }
        }
    }

    new_canvas
}

fn increase_canvas(dir: usize, current_canvas: Vec<usize>, current_width: usize, current_height: usize, tile_width: usize, tile_height: usize) -> Vec<usize> {
    let mut new_canvas = Vec::new();

    match dir {
        TOP => {
            // Add a row of white to the top
            for y in 0..tile_width {
                for x in 0..current_width {                
                    new_canvas.push(COLOR_WHITE);
                }
            }

            for i in 0..current_canvas.len() {
                new_canvas.push(current_canvas[i]);
            }

            println!("{}", new_canvas.len());
        },
        BOTTOM => {
            for i in 0..current_canvas.len() {
                new_canvas.push(current_canvas[i]);
            }

            // Add a row of white to the bottom
            for i in 0..current_width {
                new_canvas.push(COLOR_WHITE);
            }
        },
        LEFT => {
            for y in 0..current_height {
                new_canvas.push (COLOR_WHITE);  // add one to the left for every row 
                for x in 0..current_width {
                    new_canvas.push(current_canvas[y*current_width+x]);
                }
            }
        },
        RIGHT => {
            for y in 0..current_height {
                for x in 0..current_width {
                    new_canvas.push(current_canvas[y*current_width+x]);
                }
                new_canvas.push (COLOR_WHITE); // add one to the right for every row.
            }        
        },
        _ => println! ("Invalid direction"),
    }

    new_canvas
} 

fn add_to_top(current_canvas: Vec<usize>, shape_to_add: Vec<usize>, current_width: usize, current_height: usize, tile_width: usize, tile_height: usize) -> Vec<usize> {
    let mut new_canvas = Vec::new();

    let mut potential_slots = Vec::new();
    let num_horizontal_tiles = current_width/tile_width;
    let num_vertical_tiles = current_height/tile_height;

    // we need to check every occupied tile.  If the occupied tile doesn't have
    // something on top of it then it is a valid option
    for y in 0..num_vertical_tiles {
        for x in 0..num_horizontal_tiles {
            if is_tile_occupied(current_canvas.clone(), x, y, current_width, current_height, tile_width, tile_height) && 
            (y == 0 || !is_tile_occupied(current_canvas.clone(), x, y-1, current_width, current_height, tile_width, tile_height)) {
                // potential represent the tiles that are occupied that we can fill in above.
                potential_slots.push ((x, y));
            }
        }
    }


    println! ("{}", current_canvas.len());
    let slot_selection = rand::random_range(0..potential_slots.len());
    let target_tile = potential_slots[slot_selection];
   
    if target_tile.1 == 0 {
        println!("Yes we need to increase");
        // if we're trying to add to the top of our current top row then we need to add a blank row.
        new_canvas = increase_canvas(TOP, current_canvas.clone(), current_width, current_height, tile_width, tile_height); 
        new_canvas = fill_tile (new_canvas.clone(), shape_to_add, target_tile.0, target_tile.1, current_width, current_height+1, tile_width, tile_height);
    }
    else {
        new_canvas = fill_tile (new_canvas.clone(), shape_to_add, target_tile.0, target_tile.1, current_width, current_height, tile_width, tile_height);
    }

    println! ("{}", new_canvas.len());
    new_canvas
}

// TODO: This probably doesn't need to be 2 functions.
fn add_to_bottom(current_canvas: Vec<usize>, shape_to_add: Vec<usize>, current_width: usize, current_height: usize, tile_width: usize, tile_height: usize) -> Vec<usize> {
    let mut new_canvas = Vec::new();

    let mut potential_slots = Vec::new();
    let num_horizontal_tiles = current_width/tile_width;
    let num_vertical_tiles = current_height/tile_height;

    // we need to check every occupied tile.  If the occupied tile doesn't have
    // something on top of it then it is a valid option
    for y in 0..num_vertical_tiles {
        for x in 0..num_horizontal_tiles {
            if is_tile_occupied(current_canvas.clone(), x, y, current_width, current_height, tile_width, tile_height) && 
            (y == num_vertical_tiles-1 || !is_tile_occupied(current_canvas.clone(), x, y+1, current_width, current_height, tile_width, tile_height)) {
                potential_slots.push ((x, y));
            }
        }
    }

    let slot_selection = rand::random_range(0..potential_slots.len());
    let tile_to_fill = potential_slots[slot_selection];
   
    if tile_to_fill.1 == num_vertical_tiles-1 {
        // if we're trying to add to the top of our current top row then we need to add a blank row.
        new_canvas = increase_canvas(BOTTOM, current_canvas.clone(), current_width, current_height, tile_width, tile_height); 
        new_canvas = fill_tile (new_canvas.clone(), shape_to_add, tile_to_fill.0, tile_to_fill.1, current_width, current_height+tile_height, tile_width, tile_height);
    }
    else {
        new_canvas = fill_tile (new_canvas.clone(), shape_to_add, tile_to_fill.0, tile_to_fill.1, current_width, current_height, tile_width, tile_height);
    }

    new_canvas
} 

// TODO: This probably doesn't need to be 2 functions.
// TODO: Probably do need more error checking.
fn add_to_left(current_canvas: Vec<usize>, shape_to_add: Vec<usize>, current_width: usize, current_height: usize, tile_width: usize, tile_height: usize) -> Vec<usize> {
    let mut new_canvas = Vec::new();

    let mut potential_slots = Vec::new();
    let num_horizontal_tiles = current_width/tile_width;
    let num_vertical_tiles = current_height/tile_height;

    // we need to check every occupied tile.  If the occupied tile doesn't have
    // something on top of it then it is a valid option
    for y in 0..num_vertical_tiles {
        for x in 0..num_horizontal_tiles {
            if is_tile_occupied(current_canvas.clone(), x, y, current_width, current_height, tile_width, tile_height) && 
            (x == 0 || !is_tile_occupied(current_canvas.clone(), x-1, y, current_width, current_height, tile_width, tile_height)) {
                potential_slots.push ((x, y));
            }
        }
    }

    let slot_selection = rand::random_range(0..potential_slots.len());
    let tile_to_fill = potential_slots[slot_selection];
   
    if tile_to_fill.0 == 0 {
        // if we're trying to add to the top of our current top row then we need to add a blank row.
        new_canvas = increase_canvas(LEFT, current_canvas.clone(), current_width, current_height, tile_width, tile_height); 
        new_canvas = fill_tile (new_canvas.clone(), shape_to_add, tile_to_fill.0, tile_to_fill.1, current_width+1, current_height, tile_width, tile_height);
    }
    else {
        new_canvas = fill_tile (new_canvas.clone(), shape_to_add, tile_to_fill.0, tile_to_fill.1, current_width, current_height, tile_width, tile_height);
    }    

    new_canvas
}

// TODO: This probably doesn't need to be 2 functions.
// TODO: Probably do need more error checking.
fn add_to_right(current_canvas: Vec<usize>, shape_to_add: Vec<usize>, current_width: usize, current_height: usize, tile_width: usize, tile_height: usize) -> Vec<usize> {
    let mut new_canvas = Vec::new();

    let mut potential_slots = Vec::new();
    let num_horizontal_tiles = current_width/tile_width;
    let num_vertical_tiles = current_height/tile_height;

    // we need to check every occupied tile.  If the occupied tile doesn't have
    // something on top of it then it is a valid option
    for y in 0..num_vertical_tiles {
        for x in 0..num_horizontal_tiles {
            if is_tile_occupied(current_canvas.clone(), x, y, current_width, current_height, tile_width, tile_height) && 
            (x == num_horizontal_tiles-1 || !is_tile_occupied(current_canvas.clone(), x+1, y, current_width, current_height, tile_width, tile_height)) {
                potential_slots.push ((x, y));
            }
        }
    }

    let slot_selection = rand::random_range(0..potential_slots.len());
    let tile_to_fill = potential_slots[slot_selection];
   
    if tile_to_fill.0 == 0 {
        // if we're trying to add to the top of our current top row then we need to add a blank row.
        new_canvas = increase_canvas(RIGHT, current_canvas.clone(), current_width, current_height, tile_width, tile_height); 
        new_canvas = fill_tile (new_canvas.clone(), shape_to_add, tile_to_fill.0, tile_to_fill.1, current_width+1, current_height, tile_width, tile_height);
    }
    else {
        new_canvas = fill_tile (new_canvas.clone(), shape_to_add, tile_to_fill.0, tile_to_fill.1, current_width, current_height, tile_width, tile_height);
    }

    new_canvas
}

// TODO: Remove debugging
fn assemble_shape(tile_width: usize, tile_height: usize, current_width: usize, current_height: usize, current_canvas: Vec<usize>, shape_to_add: Vec<usize>, shape_placement: usize) -> Vec<usize> {
    let mut new_canvas = current_canvas.clone();

    match shape_placement {
        TOP => { new_canvas = add_to_top(new_canvas, shape_to_add, current_width, current_height, tile_width, tile_height); },
        LEFT => { new_canvas = add_to_top(new_canvas, shape_to_add, current_width, current_height, tile_width, tile_height); },
        RIGHT => { new_canvas = add_to_top(new_canvas, shape_to_add, current_width, current_height, tile_width, tile_height); } ,
        BOTTOM => { new_canvas = add_to_top(new_canvas, shape_to_add, current_width, current_height, tile_width, tile_height); },
        _ => println!("Invalid placement"),
    }

    new_canvas
}

fn color_shape (shape: Vec<usize>, target_color: usize) -> Vec<usize> {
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

/// This is adapted from 
/// https://github.com/parasyte/pixels/blob/c681486feaaaf413b2db5c7b57d342677f0dfd87/examples/minimal-winit/src/main.rs
fn render_shape(current_canvas: Vec<usize>, current_width: usize, current_height: usize) -> std::result::Result<(), pixels::Error> {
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
    let mut world = World::new();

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
                    world.draw(pixels.frame_mut(), current_canvas.clone(), current_width, current_height);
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

fn main() {
    let mut tile_width: usize = 16;
    let mut tile_height: usize = 16;

    let rounds = 2;
    // Final canvas
    let mut canvas = Vec::new();

    let mut current_width = 0;
    let mut current_height = 0;

    let mut perimiter_width = 0;
    let mut perimeter_height = 0;

    for i in 0..rounds {
        let mut shape = generate_shape(tile_width, tile_height);
        

        match shape {
            Ok(s) => {

                if canvas.len() == 0 {
                    canvas = s.clone();
                    current_width = tile_width;
                    current_height = tile_height;
                    continue;
                }                

                //println! ("{} {} {}", s.len(), current_width, current_height);
                //print_shape(s.clone(), tile_width, tile_height);

                let shape_placement = rand::random_range(0..=3);
                canvas = assemble_shape(tile_width, tile_height, current_width, current_height, canvas.clone(), s, shape_placement);            

                match shape_placement {
                    TOP => current_height += tile_height,
                    BOTTOM => current_height += tile_height,
                    LEFT => current_height += tile_height/*current_width += tile_width*/,
                    RIGHT => current_height += tile_height/*current_width += tile_width*/,
                    _ => println! ("Invalid placement"),
                }
            }
            Err(ShapdapterError::InvalidSize { .. }) => println!("Shape was of invalid size"),
            Err(ShapdapterError::InvalidPoint {}) => println! ("Invalid point was given")
        }   
        //shape = double_size_shape(tile_width, tile_height, shape);
    }
    render_shape(canvas.clone(), current_width, current_height);
}
