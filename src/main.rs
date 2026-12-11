// Brian Linton
// Shapdapters
// Rust Programming Fall 2026 - Final Project

// Punchlist
// *1.  Get program working with modules.
// 2.  Comment modules properly and update readme (with all credits in there)
// 3.  Add valid tests.
// 4.  Run cargo fmt.
// 5.  Run cargo clippy - eliminate warnings until there are none.
// 6.  Add tests and make sure they all pass.
use error_iter::ErrorIter as _;
use log::error;
use pixels::{Error, Pixels, SurfaceTexture};
use std::collections::HashSet;
use std::env;
use std::num::ParseIntError;

mod shapdaptercommon;
mod shapdapter_shape_generator;
mod shapdapter_double_sizer;
mod shapdapter_portion_remover;
mod shapdapter_color;
mod shapdapter_shape_assembler;
mod shapdapter_post_assembly;
mod canvas_renderer;

use shapdaptercommon::ShapdapterError;

/// Shape consts
/// I'm using consts due to problems I ran into picking a random enum value.
const SHAPE_SQUARE: usize = 0;
const SHAPE_CIRCLE: usize = 1;
const SHAPE_VERTICAL_RECTANGLE: usize = 2;
const SHAPE_HORIZONTAL_RECTANGLE: usize = 3;

const TOP: usize = 0;
const BOTTOM: usize = 1;
const LEFT: usize = 2;
const RIGHT: usize = 3;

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


/// Main drives the "shapdapter" process. 
/// The general process is":
/// 1. Generate a shape.
    // 2. Perform one or more "shapdaptations"
    // 3. Cumulatively assemble the shapes in some manner.
    //
    // Then when the rounds are through running 
    // 1.  Perform any post processing steps
    // 2.  Render the shape.

fn main() -> Result<(), ParseIntError> {
    // defaults for the number of rounds and the tile size.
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
    
    let mut round_count = 0;

    let mut current_canvas_width = 0;
    let mut current_canvas_height = 0;

    // This loop should work for any valid shapdapter chain that properly follows
    // the rules (see README.md).
    while round_count < rounds {    
        // Generate step
        let shape = shapdapter_shape_generator::generate_shape(tile_width, tile_height);        

        // Shapdapter steps - pass the shape in and call the public adapt shape
        // which will in turn call the module's custom code.
        match shape {
            Ok(s) => {
                let mut new_shape = shapdapter_double_sizer::adapt_shape(s.clone());
                new_shape = shapdapter_portion_remover::adapt_shape(new_shape.clone());
                new_shape = shapdapter_color::adapt_shape(new_shape.clone());

                // If this is the first shape generated the canvas needs to 
                // be established with said shape.
                if canvas.len() == 0 {                    
                    canvas = new_shape.clone();
                    current_canvas_width = f64::sqrt(canvas.len() as f64) as usize;
                    current_canvas_height = f64::sqrt(canvas.len() as f64) as usize;
                    continue;
                }

                let current_assembly = shapdapter_shape_assembler::assemble_shape (current_canvas_width, current_canvas_height, canvas.clone(), new_shape.clone());

                canvas = current_assembly.0;
                current_canvas_width = current_assembly.1;
                current_canvas_height = current_assembly.2;
                        println! ("{}", canvas.len());
            },
            Err(ShapdapterError::InvalidSize { .. }) => println!("Shape was of invalid size"),
            Err(ShapdapterError::InvalidPoint {}) => println!("Invalid point was given"),
        }


        round_count += 1;
    }

    // Outside the loop do any post processing and render
    canvas = shapdapter_post_assembly::run_post_assembly_processes (canvas.clone(), current_canvas_width ,current_canvas_height);
    canvas_renderer::render(canvas.clone(), current_canvas_width, current_canvas_height);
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