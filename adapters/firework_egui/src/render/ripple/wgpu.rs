// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use super::RippleUniforms;
use eframe::{egui, egui_wgpu, wgpu};

const RIPPLE_WGSL_SHADER: &str = include_str!("../../shaders/ripple.wgsl");

impl RippleUniforms {
    fn to_wgsl_bytes(&self) -> [u8; 160] {
        let floats: [f32; 40] = [
            self.rect_ndc[0],
            self.rect_ndc[1],
            self.rect_ndc[2],
            self.rect_ndc[3],
            self.rect_size[0],
            self.rect_size[1],
            self.center[0],
            self.center[1],
            self.rounding[0],
            self.rounding[1],
            self.rounding[2],
            self.rounding[3],
            self.color[0],
            self.color[1],
            self.color[2],
            self.color[3],
            self.composite_1[0],
            self.composite_1[1],
            self.composite_1[2],
            self.composite_1[3],
            self.max_radius,
            self.noise_phase,
            self.resolution_scale[0],
            self.resolution_scale[1],
            self.noise_scale[0],
            self.noise_scale[1],
            self.circle1[0],
            self.circle1[1],
            self.circle2[0],
            self.circle2[1],
            self.circle3[0],
            self.circle3[1],
            self.rotation1[0],
            self.rotation1[1],
            self.rotation2[0],
            self.rotation2[1],
            self.rotation3[0],
            self.rotation3[1],
            0.0,
            0.0,
        ];
        let mut out = [0u8; 160];
        for (idx, val) in floats.iter().enumerate() {
            out[idx * 4..(idx + 1) * 4].copy_from_slice(&val.to_ne_bytes());
        }
        out
    }
}

struct RippleWgpuSlot {
    buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

pub(crate) struct RippleWgpuResources {
    pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    slots: Vec<RippleWgpuSlot>,
}

impl RippleWgpuResources {
    fn new(device: &wgpu::Device, target_format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ripple_wgsl"),
            source: wgpu::ShaderSource::Wgsl(RIPPLE_WGSL_SHADER.into()),
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ripple_bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ripple_pl"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ripple_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
        });

        Self {
            pipeline,
            bind_group_layout,
            slots: Vec::new(),
        }
    }

    fn ensure_slot(&mut self, device: &wgpu::Device, idx: usize) {
        while self.slots.len() <= idx {
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("ripple_uniform"),
                size: 160,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("ripple_bg"),
                layout: &self.bind_group_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            });
            self.slots.push(RippleWgpuSlot { buffer, bind_group });
        }
    }
}

struct RippleWgpuCallback {
    slot_idx: usize,
    uniform_bytes: [u8; 160],
}

impl egui_wgpu::CallbackTrait for RippleWgpuCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen_descriptor: &egui_wgpu::ScreenDescriptor,
        _egui_encoder: &mut wgpu::CommandEncoder,
        callback_resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if let Some(res) = callback_resources.get_mut::<RippleWgpuResources>() {
            res.ensure_slot(device, self.slot_idx);
            queue.write_buffer(&res.slots[self.slot_idx].buffer, 0, &self.uniform_bytes);
        }
        Vec::new()
    }

    fn paint<'a>(
        &'a self,
        _info: egui::PaintCallbackInfo,
        render_pass: &mut wgpu::RenderPass<'a>,
        callback_resources: &'a egui_wgpu::CallbackResources,
    ) {
        if let Some(res) = callback_resources.get::<RippleWgpuResources>() {
            render_pass.set_pipeline(&res.pipeline);
            render_pass.set_bind_group(0, &res.slots[self.slot_idx].bind_group, &[]);
            render_pass.draw(0..4, 0..1);
        }
    }
}

pub(super) fn init_resources(wgpu_render_state: &egui_wgpu::RenderState) {
    let resources =
        RippleWgpuResources::new(&wgpu_render_state.device, wgpu_render_state.target_format);
    wgpu_render_state
        .renderer
        .write()
        .callback_resources
        .insert(resources);
}

pub(super) fn add_callback(
    painter: &egui::Painter,
    rect: egui::Rect,
    u: &RippleUniforms,
    wgpu_slot_counter: &mut usize,
) {
    let slot_idx = *wgpu_slot_counter;
    *wgpu_slot_counter += 1;
    painter.add(egui_wgpu::Callback::new_paint_callback(
        rect,
        RippleWgpuCallback {
            slot_idx,
            uniform_bytes: u.to_wgsl_bytes(),
        },
    ));
}
