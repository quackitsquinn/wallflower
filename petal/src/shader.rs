use std::{borrow::Cow, sync::Arc};

use crate::{Graphics, slots::ShaderSlots};

#[derive(Clone)]
pub struct ShaderProgram {
    label: Arc<str>,
    module: w::ShaderModule,
    vs_main: Option<Cow<'static, str>>,
    fs_main: Option<Cow<'static, str>>,
}

#[bon::bon]
impl ShaderProgram {
    #[builder]
    pub fn builder<'a>(
        #[builder(finish_fn)] graphics: &Graphics,
        label: &'static str,
        source: w::ShaderSource<'a>,
        vs_main: Option<Cow<'static, str>>,
        fs_main: Option<Cow<'static, str>>,
    ) -> Self {
        let module = graphics
            .device
            .create_shader_module(w::ShaderModuleDescriptor {
                label: Some(label),
                source,
            });
        Self {
            label: label.into(),
            fs_main,
            vs_main,
            module,
        }
    }

    pub fn vtx_state<'a>(
        &'a self,
        buffers: &'a ShaderSlots<w::VertexBufferLayout>,
    ) -> w::VertexState<'a> {
        w::VertexState {
            module: &self.module,
            entry_point: self.vs_main.as_ref().map(|v| v.as_ref()),
            buffers: &buffers.slots,
            compilation_options: Default::default(),
        }
    }

    pub fn frag_state<'a>(
        &'a self,
        targets: &'a ShaderSlots<w::ColorTargetState>,
    ) -> w::FragmentState<'a> {
        w::FragmentState {
            module: &self.module,
            entry_point: self.fs_main.as_ref().map(|v| v.as_ref()),
            targets: &targets.slots,
            compilation_options: Default::default(),
        }
    }
}
