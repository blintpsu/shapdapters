// Brian Linton
// Shapdapters
// Rust Programming Fall 2026 - Final Project

// Punchlist
use std::env;
use std::num::ParseIntError;

// This program is driven by a series of modules
// Got a basic Rust module structure from reddit https://www.reddit.com/r/rust/comments/4lgb2o/comment/d3n57nh/
// user u/happyPugMonkey

// The common module has functions used by multiple other modules.
mod shapdaptercommon;

// This is the module that generates the initial shape.  Shapes are generated
// in a power of 2 grid (tile)
mod shapdapter_shape_generator;

// These are the shapdapter modules used in this program.  They do exactly
// One operation to the shape.  More, less or different "shapdapters"
// would be valid here.
mod shapdapter_color;
mod shapdapter_double_sizer;
mod shapdapter_portion_remover;

// This is the assembly module that puts the generated shapes together on a
// canvas.
mod shapdapter_shape_assembler;

// This does post assembly operations on the canvas.  This could have been
// done in the assembler but some things are far more efficeint to do on
// the whole canvas.
mod shapdapter_post_assembly;

// This is the module that renders the canvas to the screen.
// The structure for this was taken from the minimal-winit example
// https://github.com/parasyte/pixels/blob/c681486feaaaf413b2db5c7b57d342677f0dfd87/examples/minimal-winit/src/main.r
// from the pixels crate:
// https://crates.io/crates/pixels
// The code has been adapted to fit this program.
mod canvas_renderer;

// Error from the common module.  The error structure and the
// associated formatter was taken/adapted from
// Bart Massey's Chomp library skeleton.
// https://github.com/pdx-cs-rust/hw-chomp-skeleton
use shapdaptercommon::ShapdapterError;

// Default google AI answers taken for color values
const COLOR_BLACK: usize = 0x000000;

/// Main drives the "shapdapter" process.
/// The general process is, for a given number of rounds.:
/// 1. Generate a shape.
/// 2. Perform one or more "shapdaptations"
/// 3. Cumulatively assemble the shapes in some manner.
///
/// Then when the rounds are through running
/// 1.  Perform any post processing steps
/// 2.  Render the shape.
///
///
/// For this particular information:
/// 1.  Generate a simple shape (square, circle, horizontal rectangle, vertical rectangle)
/// 2.  Double the size of the shape.
/// 3.  Remove a random 25% of the shape.
/// 4.  Color the shape with a random rainbow color (ROYGBIV)
/// 5.  Attach the generated shape on the perimiter of the currently accumulated shape.
/// 6.  When the rounds are done running.  Check for enclosed gaps and color them in with another random rainbow color.
/// 7.  Display the result to the screen.
fn main() -> Result<(), ParseIntError> {
    // defaults for the number of rounds and the tile size.
    let mut rounds: usize = 25;
    let mut tile_width: usize = 16;
    let mut tile_height: usize = 16;

    // Two optional arguments (if missing defaults will be used)
    // cargor run number_of_rounds tile_size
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

    // current round count and canvas size
    let mut round_count = 0;
    let mut current_canvas_width = 0;
    let mut current_canvas_height = 0;

    // This loop should work for any valid shapdapter chain that properly follows
    // the rules.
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
                    // sqrt implementation from stack overflow user named Dave Vogt edited by a user named trent
                    // (https://stackoverflow.com/questions/25165627/how-do-i-use-stdnumsqrt-to-compute-the-square-root-of-a-number).
                    current_canvas_width = f64::sqrt(canvas.len() as f64) as usize;
                    current_canvas_height = f64::sqrt(canvas.len() as f64) as usize;
                    continue;
                }

                let current_assembly = shapdapter_shape_assembler::assemble_shape(
                    current_canvas_width,
                    current_canvas_height,
                    canvas.clone(),
                    new_shape.clone(),
                );

                canvas = current_assembly.0;
                current_canvas_width = current_assembly.1;
                current_canvas_height = current_assembly.2;
            }
            Err(ShapdapterError::InvalidSize { .. }) => println!("Shape was of invalid size"),
            Err(ShapdapterError::InvalidPoint {}) => println!("Invalid point was given"),
        }

        round_count += 1;
    }

    // Outside the loop do any post processing and render
    canvas = shapdapter_post_assembly::run_post_assembly_processes(
        canvas.clone(),
        current_canvas_width,
        current_canvas_height,
    );
    canvas_renderer::render(canvas.clone(), current_canvas_width, current_canvas_height);
    Ok(())
}

// tests
#[test]
fn shape_test() {
    let mut test_pass = true;

    let shape = shapdapter_shape_generator::generate_shape(16, 16);
    match shape {
        Ok(s) => {
            // the entire shape should be black for a square.
            let mut square_valid = true;
            for i in 0..s.len() {
                if s[i] != COLOR_BLACK {
                    square_valid = false;
                }
            }

            // half the shape should be black for a rectangle.
            let mut rect_valid = true;
            let mut color_count = 0;
            for i in 0..s.len() {
                if s[i] != COLOR_BLACK {
                    color_count += 1;
                }
            }
            rect_valid = color_count == s.len() / 2;

            // only 24 pixels should be non-black for a circle.
            let mut circle_valid = true;
            let mut color_count = 0;
            for i in 0..s.len() {
                if s[i] != COLOR_BLACK {
                    color_count += 1;
                }
            }
            circle_valid = color_count == 24;

            test_pass = square_valid || rect_valid || circle_valid;
        }
        Err(ShapdapterError::InvalidSize { .. }) => test_pass = false,
        Err(ShapdapterError::InvalidPoint {}) => test_pass = false,
    }

    assert!(test_pass);
}

#[test]
fn double_test() {
    let mut test_pass = true;

    let shape = shapdapter_shape_generator::generate_shape(16, 16);
    match shape {
        Ok(s) => {
            // tile should now be 32x32 for 1024
            let new_shape = shapdapter_double_sizer::adapt_shape(s);
            test_pass = new_shape.len() == 1024;
        }
        Err(ShapdapterError::InvalidSize { .. }) => test_pass = false,
        Err(ShapdapterError::InvalidPoint {}) => test_pass = false,
    }

    assert!(test_pass);
}

#[test]
fn remove_test() {
    let mut test_pass = true;

    let shape = shapdapter_shape_generator::generate_shape(16, 16);
    match shape {
        Ok(s) => {
            let mut black_count_orig = 0;
            for i in 0..s.len() {
                if s[i] == COLOR_BLACK {
                    black_count_orig += 1;
                }
            }

            let new_shape = shapdapter_portion_remover::adapt_shape(s.clone());

            let mut black_count_modified = 0;
            for i in 0..new_shape.len() {
                if new_shape[i] == COLOR_BLACK {
                    black_count_modified += 1;
                }
            }

            // black pixels after should be less than before
            test_pass = black_count_orig > black_count_modified;
        }
        Err(ShapdapterError::InvalidSize { .. }) => test_pass = false,
        Err(ShapdapterError::InvalidPoint {}) => test_pass = false,
    }

    assert!(test_pass);
}

#[test]
fn color_test() {
    let mut test_pass = true;

    let shape = shapdapter_shape_generator::generate_shape(16, 16);
    match shape {
        Ok(s) => {
            let new_shape = shapdapter_color::adapt_shape(s.clone());

            // should be no black pixels after coloring
            for i in 0..new_shape.len() {
                if new_shape[i] == COLOR_BLACK {
                    test_pass = false;
                }
            }
        }
        Err(ShapdapterError::InvalidSize { .. }) => test_pass = false,
        Err(ShapdapterError::InvalidPoint {}) => test_pass = false,
    }

    assert!(test_pass);
}
