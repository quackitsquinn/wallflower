use crate::{Graphics, shader::ShaderProgram, slots::ShaderSlots};

pub struct RenderPipeline {
    pub inner_layout: w::PipelineLayout,
    pub inner: w::RenderPipeline,
}

#[bon::bon]
impl RenderPipeline {
    #[builder]
    pub fn builder<'a>(
        #[builder(finish_fn)] graphics: &Graphics,
        label: &str,
        shader: ShaderProgram,
        vertex_buffers: Option<ShaderSlots<w::VertexBufferLayout<'a>>>,
        color_targets: Option<ShaderSlots<w::ColorTargetState>>,
        mut bind_groups: Option<ShaderSlots<&w::BindGroupLayout>>,
        primitive_state: Option<w::PrimitiveState>,
        depth_state: Option<w::DepthStencilState>,
        immediate_size: Option<u32>,
    ) -> RenderPipeline {
        let layout = graphics
            .device
            .create_pipeline_layout(&w::PipelineLayoutDescriptor {
                label: Some(&format!("{label}_layout")),
                bind_group_layouts: &bind_groups.take().unwrap_or_default().slots,
                immediate_size: immediate_size.unwrap_or(0),
            });

        let vertex_buffers = vertex_buffers.unwrap_or_default();
        let color_targets = color_targets.unwrap_or_default();

        let pipeline = graphics
            .device
            .create_render_pipeline(&w::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: shader.vtx_state(&vertex_buffers),
                primitive: primitive_state.unwrap_or_default(),
                depth_stencil: depth_state,
                multisample: Default::default(),
                fragment: Some(shader.frag_state(&color_targets)),
                multiview_mask: None,
                cache: None,
            });

        Self {
            inner_layout: layout,
            inner: pipeline,
        }
    }
}
