use wallflower_bg::{
    Wallflower,
    runner::{self, FloatingWindow, WindowRunConfig},
};
use winit::event_loop::{ControlFlow, EventLoop};

fn main() {
    env_logger::init();

    cfg_select! {
        target_os = "linux" => {
            runner::run_wayland().unwrap()
        }
        target_os = "macos" => {
            runner::run_windowed(WindowRunConfig::backgrounded()).unwrap()
        }
        _ => {
             runner::run_windowed(WindowRunConfig::floating(None)).unwrap()
        }
    }
}
