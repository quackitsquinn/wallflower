use std::{f64::consts::PI, time::Duration};

use anyhow::Context;
use petal::{
    Graphics,
    w::{self, SurfaceTarget, SurfaceTargetUnsafe},
};

use crate::frame::FrameData;

mod frame;
mod plat;
pub mod runner;

pub struct Wallflower {
    gfx: Graphics,
    frame_data: FrameData,
    color: w::Color,
}

impl Wallflower {
    pub fn new<S>(target: S) -> anyhow::Result<Self>
    where
        S: Into<SurfaceTarget<'static>>,
    {
        let gfx = petal::init_graphics(target, (1000, 1000))?;
        Ok(Self {
            gfx,
            frame_data: FrameData::new(),
            color: w::Color::BLACK,
        })
    }

    /// Creates a new Wallflower from the given unsafe surface target.
    ///
    /// # Safety
    ///
    /// `target` must be valid for the current platform.
    pub unsafe fn new_unsafe_surface(target: SurfaceTargetUnsafe) -> anyhow::Result<Self> {
        let gfx = unsafe { petal::init_graphics_raw(target, (1000, 1000)) }?;
        Ok(Self {
            gfx,
            frame_data: FrameData::new(),
            color: w::Color::BLACK,
        })
    }

    pub fn update(&mut self) {
        self.frame_data.begin_frame();
        let r = 0.5 + (((self.frame_data.full_time().as_secs_f64() + (PI / 3.00)).sin()) * 0.3);
        let b = 0.8 + (self.frame_data.full_time().as_secs_f64().sin() * 0.2);
        self.color.r = r;
        self.color.b = b;
    }

    pub fn render(&self) -> anyhow::Result<()> {
        let surf = self.gfx.display_surface.borrow();
        let (surf_txt, view) = match surf
            .current_texture_view()
            .with_context(|| "failed to get view")?
        {
            Some(v) => v,
            None => {
                surf.reconfigure();
                return Ok(());
            }
        };
        let mut enc = self.gfx.create_encoder("main enc");
        drop(enc.begin_clear_pass("clear pass", &view, self.color));

        self.gfx.queue.submit(Some(enc.finish()));
        self.gfx.queue.present(surf_txt);

        Ok(())
    }
}
