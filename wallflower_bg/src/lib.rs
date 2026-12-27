use std::{borrow::Cow, f64::consts::PI, time::Duration};

use anyhow::Context;
use petal::{
    Graphics, RenderPass,
    pipeline::RenderPipeline,
    shader::ShaderProgram,
    slots::ShaderSlots,
    w::{self, SurfaceTarget, SurfaceTargetUnsafe},
};

use crate::frame::FrameData;

mod db;
mod frame;
mod gui;
mod plat;
pub mod runner;
mod scene;

pub struct Wallflower {
    gfx: Graphics,
    frame_data: FrameData,
    main_pipeline: RenderPipeline,
    color: w::Color,
}

impl Wallflower {
    pub fn new<S>(target: S) -> anyhow::Result<Self>
    where
        S: Into<SurfaceTarget<'static>>,
    {
        let gfx = petal::init_graphics(target, (1000, 1000))?;

        Ok(Self {
            main_pipeline: Self::create_pipeline(&gfx),
            gfx,
            frame_data: FrameData::new(),
            color: w::Color::BLACK,
        })
    }

    fn create_pipeline(gfx: &Graphics) -> RenderPipeline {
        let shader = ShaderProgram::builder()
            .label("test shader")
            .source(w::ShaderSource::Wgsl(Cow::Borrowed(include_str!(
                "../../shader/unit_rect.wgsl"
            ))))
            .build(gfx);
        RenderPipeline::builder()
            .label("test pipeline")
            .shader(shader)
            .color_targets(ShaderSlots::single(
                0,
                w::ColorTargetState {
                    format: gfx.display_surface.borrow().texture_format(),
                    blend: Some(w::BlendState {
                        color: w::BlendComponent::REPLACE,
                        alpha: w::BlendComponent::REPLACE,
                    }),
                    write_mask: w::ColorWrites::ALL,
                },
            ))
            .build(&gfx)
    }

    /// Creates a new Wallflower from the given unsafe surface target.
    ///
    /// # Safety
    ///
    /// `target` must be valid for the current platform.
    pub unsafe fn new_unsafe_surface(target: SurfaceTargetUnsafe) -> anyhow::Result<Self> {
        let gfx = unsafe { petal::init_graphics_raw(target, (1000, 1000)) }?;
        Ok(Self {
            main_pipeline: Self::create_pipeline(&gfx),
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
        {
            let mut pass = enc.begin_clear_pass("clear pass", &view, self.color);
            let mut exec = pass.enter_pipeline(&self.main_pipeline);
            exec.draw(0..6, 0..1)
        };

        self.gfx.queue.submit(Some(enc.finish()));
        self.gfx.queue.present(surf_txt);

        Ok(())
    }
}
