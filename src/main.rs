extern crate gl;
extern crate glfw;

use glfw::{Action, Context, Key};
use std::ffi::c_void;

fn main() {
    println!("Starting Rust OpenGL..");

    let mut glfw = glfw::init(glfw::fail_on_errors).unwrap();

    let (mut window, events) = glfw
        .create_window(800, 600, "OpenGL Window", glfw::WindowMode::Windowed)
        .expect("Failed to create GLFW window");

    window.make_current();
    window.set_key_polling(true);

    // Load OpenGL functions
    gl::load_with(|symbol| {
        window
            .get_proc_address(symbol)
            .map(|f| f as *const c_void)
            .unwrap_or(std::ptr::null())
    });

    // Main loop
    while !window.should_close() {
        unsafe {
            gl::ClearColor(0.1, 0.2, 0.3, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT);
        }

        window.swap_buffers();
        glfw.poll_events();

        for (_, event) in glfw::flush_messages(&events) {
            match event {
                glfw::WindowEvent::Key(Key::Escape, _, Action::Press, _) => {
                    window.set_should_close(true)
                }
                _ => {}
            }
        }
    }
}
