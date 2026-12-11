/// This is the shapdapter assembler which takes a generated shape.
/// and attaches it to all generated shapes  we have.  It has one public function
/// called assemble shape.
/// In this case we find a spot above, below left or right of a currently placed shape
/// and place the new shape there.
const COLOR_WHITE: usize = 0xFFFFFF;

const TOP: usize = 0;
const BOTTOM: usize = 1;
const LEFT: usize = 2;
const RIGHT: usize = 3;

pub fn assemble_shape(
    current_canvas_width: usize,
    current_canvas_height: usize,
    current_canvas: Vec<usize>,
    shape_to_add: Vec<usize>,
) -> (Vec<usize>, usize, usize) {
    // since tile sizes are power of two we can derive the width and height
    // sqrt implementation from stack overflow user named Dave Vogt edited by a user named trent
    // (https://stackoverflow.com/questions/25165627/how-do-i-use-stdnumsqrt-to-compute-the-square-root-of-a-number).
    place_shape(
        f64::sqrt(shape_to_add.len() as f64) as usize,
        f64::sqrt(shape_to_add.len() as f64) as usize,
        current_canvas_width,
        current_canvas_height,
        current_canvas.clone(),
        shape_to_add,
    )
}

/// Assembles the given shape by adding it to the current canvas in an adjacent position.
fn place_shape(
    tile_width: usize,
    tile_height: usize,
    current_canvas_width: usize,
    current_canvas_height: usize,
    current_canvas: Vec<usize>,
    shape_to_add: Vec<usize>,
) -> (Vec<usize>, usize, usize) {
    let mut new_canvas = current_canvas.clone();

    let mut new_canvas_width = current_canvas_width;
    let mut new_canvas_height = current_canvas_height;
    let current_canvas_size = current_canvas.len();
    let shape_placement = rand::random_range(0..=3);

    match shape_placement {
        TOP => {
            new_canvas = add_shape(
                TOP,
                new_canvas,
                shape_to_add,
                current_canvas_width,
                current_canvas_height,
                tile_width,
                tile_height,
            );
        }
        LEFT => {
            new_canvas = add_shape(
                LEFT,
                new_canvas,
                shape_to_add,
                current_canvas_width,
                current_canvas_height,
                tile_width,
                tile_height,
            );
        }
        RIGHT => {
            new_canvas = add_shape(
                RIGHT,
                new_canvas,
                shape_to_add,
                current_canvas_width,
                current_canvas_height,
                tile_width,
                tile_height,
            );
        }
        BOTTOM => {
            new_canvas = add_shape(
                BOTTOM,
                new_canvas,
                shape_to_add,
                current_canvas_width,
                current_canvas_height,
                tile_width,
                tile_height,
            );
        }
        _ => println!("Invalid placement"),
    }

    // check if the canvas size was increased, if so it always increases by
    // 2x tile size in each direction.  Otherwise the variables are set to
    // the current tile size and we can just return them.
    let new_canvas_size = new_canvas.len();
    if new_canvas_size > current_canvas_size {
        new_canvas_width = current_canvas_width + tile_width * 2;
        new_canvas_height = current_canvas_height + tile_height * 2;
    }

    (new_canvas, new_canvas_width, new_canvas_height)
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
