/// This is the shapdapter common module
/// It contains functions used by the main program and/or multiple other modules.
use error_iter::ErrorIter as _;
use log::error;

impl std::error::Error for ShapdapterError {}

/// An invalid grid size.
/// This enum was renamed from Bart Massey's Chomp library skeleton.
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

/// This formatter was adpated from Bart Massey's Chomp library skeleton.
/// https://github.com/pdx-cs-rust/hw-chomp-skeleton
impl std::fmt::Display for ShapdapterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidSize { width, height } => {
                write!(
                    f,
                    "Tile size must be a power of 2 for width and height: {width} rows, {height} columns"
                )
            }
            Self::InvalidPoint {} => {
                write!(f, "Invalid coordinates given")
            }
        }
    }
}

/// This is taken from the Pixels crate example
/// https://github.com/parasyte/pixels/blob/c681486feaaaf413b2db5c7b57d342677f0dfd87/examples/minimal-winit/src/main.rs
pub fn log_error<E: std::error::Error + 'static>(method_name: &str, err: E) {
    error!("{method_name}() failed: {err}");
    for source in err.sources().skip(1) {
        error!("  Caused by: {source}");
    }
}

/// Generic flood fill algorithm
/// Had to shift from recursive due to stack overflows.
/// Description of the algorithm taken from: https://leetcode.com/problems/flood-fill/description/.
pub fn flood_fill(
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

    // start with the initial point and poplate the "not visited" vector with
    // adjacent pixels that need to be flood filled.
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

    // color the current pixel we're "visiting" with the target color and add
    // all adjacent pixels that need to be flood filled to the "not visited vector"
    // make sure the adjacent pixel we're adding isn't already in the list and then
    // remove the pixel we're visiting from the list.
    while !not_visited.is_empty() {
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

/// Helper bounds function
fn in_bounds(x: usize, y: usize, width: usize, height: usize) -> bool {
    if x < width && y < height {
        return true;
    }

    false
}
