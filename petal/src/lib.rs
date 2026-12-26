use std::{
    borrow::Cow,
    cell::RefCell,
    mem::MaybeUninit,
    num::NonZeroU32,
    ops::{Deref, Range},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

use anyhow::Context;

pub use w::{self, rwh};

pub mod display_surface;
pub use display_surface::DisplaySurface;

pub mod img;
pub use crate::img::LoadedImage;
use crate::pipeline::RenderPipeline;
pub mod pipeline;
pub mod shader;
pub mod slots;

#[derive(Clone)]
pub struct Graphics {
    pub instance: w::Instance,
    pub adapter: w::Adapter,
    pub device: w::Device,
    pub queue: w::Queue,
    pub display_surface: RefCell<DisplaySurface>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FrameInfo {
    pub frame: u64,
}

impl Graphics {
    pub fn create_encoder(&self, label: &str) -> Encoder {
        Encoder::new(&self.device, label)
    }
}

pub struct Encoder {
    encoder: w::CommandEncoder,
}

impl Encoder {
    fn new(device: &w::Device, label: &str) -> Self {
        let encoder =
            device.create_command_encoder(&w::CommandEncoderDescriptor { label: Some(label) });
        Self { encoder }
    }

    pub fn begin_pass<'a>(&'a mut self, label: &str, cfg: &RenderPassConfig<'a>) -> RenderPass<'a> {
        let render_pass = self.encoder.begin_render_pass(&cfg.build_descriptor(label));
        RenderPass { render_pass }
    }

    pub fn begin_clear_pass<'a>(
        &'a mut self,
        label: &str,
        view: &'a w::TextureView,
        color: w::Color,
    ) -> RenderPass<'a> {
        let color_attachment = w::RenderPassColorAttachment {
            view,
            resolve_target: None,
            ops: w::Operations {
                load: w::LoadOp::Clear(color),
                store: w::StoreOp::Store,
            },
            depth_slice: None,
        };

        self.begin_pass(
            label,
            &RenderPassConfig {
                color_attachments: vec![Some(color_attachment)],
                ..Default::default()
            },
        )
    }

    pub fn finish(self) -> w::CommandBuffer {
        self.encoder.finish()
    }
}

pub struct RenderPass<'a> {
    pub render_pass: w::RenderPass<'a>,
}

impl<'a> RenderPass<'a> {
    pub fn enter_pipeline<'controller>(
        &'controller mut self,
        pipeline: &RenderPipeline,
    ) -> PipelineController<'controller, 'a> {
        self.render_pass.set_pipeline(&pipeline.inner);
        PipelineController {
            pass: &mut self.render_pass,
        }
    }
}

pub struct PipelineController<'a, 'b> {
    pass: &'a mut w::RenderPass<'b>,
}

impl<'a, 'b> PipelineController<'a, 'b> {
    pub fn draw(&mut self, vertices: Range<u32>, instances: Range<u32>) {
        self.pass.draw(vertices, instances);
    }
}

#[derive(Debug, Clone, Default)]
pub struct RenderPassConfig<'a> {
    pub color_attachments: Vec<Option<w::RenderPassColorAttachment<'a>>>,
    pub depth_stencil_attachment: Option<w::RenderPassDepthStencilAttachment<'a>>,
    pub occlusion_query_set: Option<&'a w::QuerySet>,
    pub timestamp_writes: Option<w::RenderPassTimestampWrites<'a>>,
    pub multiview_mask: Option<NonZeroU32>,
}

impl<'a> RenderPassConfig<'a> {
    pub fn build_descriptor(&'a self, label: &'a str) -> w::RenderPassDescriptor<'a> {
        w::RenderPassDescriptor {
            label: Some(label),
            color_attachments: &self.color_attachments,
            depth_stencil_attachment: self.depth_stencil_attachment.clone(),
            occlusion_query_set: self.occlusion_query_set,
            timestamp_writes: self.timestamp_writes.clone(),
            multiview_mask: self.multiview_mask,
        }
    }
}

pub fn init_graphics(
    target: impl Into<w::SurfaceTarget<'static>>,
    window_size: (u32, u32),
) -> anyhow::Result<Graphics> {
    // TODO: display handle will be important for multiple displays, but for now we can just use the default display.
    let instance = w::Instance::new(w::InstanceDescriptor::new_without_display_handle());
    let surface = instance
        .create_surface(target)
        .with_context(|| "failed to create surface")?;

    let adapter = instance.request_adapter(&w::RequestAdapterOptions {
        power_preference: w::PowerPreference::LowPower,
        compatible_surface: Some(&surface),
        ..Default::default()
    });
    let adapter = smol::block_on(adapter).with_context(|| "failed to request adapter")?;

    let device = adapter.request_device(&w::DeviceDescriptor::default());
    let (device, queue) = smol::block_on(device).with_context(|| "failed to request device")?;

    let display_surface = DisplaySurface::init(&adapter, device.clone(), surface, window_size)
        .with_context(|| "failed to initialize display surface")?;

    let gfx = Graphics {
        instance,
        adapter,
        device,
        queue,
        display_surface: RefCell::new(display_surface),
    };

    Ok(gfx)
}

/// Initializes graphics using wgpu's unsafe surface creation. Used for Wayland layer support.
///
/// # Safety
/// - See respective [`w::SurfaceTargetUnsafe`] variants for safety requirements.
pub unsafe fn init_graphics_raw(
    target: w::SurfaceTargetUnsafe,
    surface_size: (u32, u32),
) -> anyhow::Result<Graphics> {
    // TODO: display handle will be important for multiple displays, but for now we can just use the default display.
    let instance = w::Instance::new(w::InstanceDescriptor::new_without_display_handle());
    let surface = unsafe { instance.create_surface_unsafe(target) }
        .with_context(|| "failed to create surface")?;

    let adapter = instance.request_adapter(&w::RequestAdapterOptions {
        power_preference: w::PowerPreference::LowPower,
        compatible_surface: Some(&surface),
        ..Default::default()
    });
    let adapter = smol::block_on(adapter).with_context(|| "failed to request adapter")?;

    let device = adapter.request_device(&w::DeviceDescriptor::default());
    let (device, queue) = smol::block_on(device).with_context(|| "failed to request device")?;

    let display_surface = DisplaySurface::init(&adapter, device.clone(), surface, surface_size)
        .with_context(|| "failed to initialize display surface")?;

    let gfx = Graphics {
        instance,
        adapter,
        device,
        queue,
        display_surface: RefCell::new(display_surface),
    };

    Ok(gfx)
}
