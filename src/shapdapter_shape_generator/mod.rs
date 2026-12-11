/// This module is for shape generation.  
/// The only public method is generate shape which takes in a width and height
/// and returns a Result with either an error or the vector representation of
/// a power-of-two shape.

/// For this specific generator we randomly generate a simple shape and return a 
/// vector representation of its color values
use crate::shapdaptercommon;
use crate::shapdaptercommon::ShapdapterError;
use std::collections::HashSet;
use error_iter::ErrorIter as _;
use log::error;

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

const SHAPE_SQUARE: usize = 0;
const SHAPE_CIRCLE: usize = 1;
const SHAPE_VERTICAL_RECTANGLE: usize = 2;
const SHAPE_HORIZONTAL_RECTANGLE: usize = 3;


pub fn generate_shape(width: usize, height: usize) -> Result<Vec<usize>, ShapdapterError> {
    // Error code adapted from Bart Massey's Chomp library skeleton.  
    // https://github.com/pdx-cs-rust/hw-chomp-skeleton
    // tiles must not have a 0 dimension, must be square and must be a multiple of 2
    if width == 0 || height == 0 || width != height || width % 2 != 0 {
        return Err(shapdaptercommon::ShapdapterError::InvalidSize { width, height });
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

    Ok(shape)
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

    rectangle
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

    rectangle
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

    square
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

    let filled_tile = shapdaptercommon::flood_fill(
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

    points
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

    points
}