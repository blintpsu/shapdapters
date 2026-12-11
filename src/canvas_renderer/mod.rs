use crate::shapdaptercommon;
use pixels::{Error, Pixels, SurfaceTexture};
use std::sync::Arc;
use winit::dpi::LogicalSize;
use winit::event::{Event, WindowEvent};
use winit::event_loop::EventLoop;
use winit::keyboard::KeyCode;
use winit::window::Window;
use winit_input_helper::WinitInputHelper;

const WINDOW_WIDTH: usize = 1024;
const WINDOW_HEIGHT: usize = 768;

/// This struct initially came from https://github.com/parasyte/pixels/blob/c681486feaaaf413b2db5c7b57d342677f0dfd87/examples/minimal-winit/src/main.rs
/// it previously had fields that are unnecessary for my implementation and it is now empty because the adapted implementation is useful.
struct World;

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

            let have_pixel_to_draw = x >= x_start
                && x < x_end
                && y >= y_start
                && y < y_end
                && x < WINDOW_WIDTH
                && y < WINDOW_HEIGHT;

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

/// This is taken/adapted from the pixels crate example
/// https://github.com/parasyte/pixels/blob/c681486feaaaf413b2db5c7b57d342677f0dfd87/examples/minimal-winit/src/main.rs
pub fn render(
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
                        shapdaptercommon::log_error("pixels.resize_surface", err);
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
                        shapdaptercommon::log_error("pixels.render", err);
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
