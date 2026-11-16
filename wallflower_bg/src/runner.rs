#[cfg(target_os = "linux")]
pub mod wayland;
pub mod window;

#[cfg(target_os = "linux")]
pub use wayland::*;
pub use window::*;
