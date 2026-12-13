// [AI GEN ADAPTER EXAMPLE FOR TEST]

#![allow(unexpected_cfgs)]

use eframe::egui;
#[cfg(any(not(feature = "wgpu"), feature = "glow"))]
use eframe::egui_glow;
#[cfg(any(not(feature = "wgpu"), feature = "glow"))]
use eframe::glow::{self, HasContext};
#[cfg(feature = "wgpu")]
use eframe::{egui_wgpu, wgpu};
use egui::epaint::Shadow;
use firework_ui::{
    AdapterClickPhase, AdapterCommand, AdapterEvent, AdapterResult, RippleParams, ShaderLanguage,
};
#[cfg(any(not(feature = "wgpu"), feature = "glow"))]
use std::sync::Arc;
use std::sync::Mutex;

const MAX_OBJECTS: usize = 4096;

#[derive(Clone)]
struct ActiveRipple {
    params: RippleParams,
    elapsed_secs: f32,
    duration_secs: f32,
}

#[derive(Clone)]
struct RenderObject {
    alive: bool,
    pos: (i32, i32),
    size: (i32, i32),
    color: (u8, u8, u8, u8),
    z_index: i16,
    visible: bool,
    hit_group: u16,
    is_text: bool,
    text_segments: Vec<(String, u8)>,
    text_align: u8,
    text_wrap_width: u32,
    corner_radius: (u16, u16, u16, u16),
    border_width: u16,
    border_color: (u8, u8, u8, u8),
    font_size: u16,
    clip_to: Option<usize>,
    vcanvas: (i32, i32, i32, i32),
    vcanvas_ref: Option<usize>,
    shadow_offset: (i16, i16),
    shadow_blur: u16,
    shadow_color: (u8, u8, u8, u8),
    ripples: Vec<ActiveRipple>,
}

impl Default for RenderObject {
    fn default() -> Self {
        Self {
            alive: false,
            pos: (0, 0),
            size: (0, 0),
            color: (255, 255, 255, 255),
            z_index: 0,
            visible: true,
            hit_group: 0,
            is_text: false,
            text_segments: Vec::new(),
            text_align: 0,
            text_wrap_width: 0,
            corner_radius: (0, 0, 0, 0),
            border_width: 0,
            border_color: (0, 0, 0, 0),
            font_size: 14,
            clip_to: None,
            vcanvas: (0, 0, 0, 0),
            vcanvas_ref: None,
            shadow_offset: (0, 0),
            shadow_blur: 0,
            shadow_color: (0, 0, 0, 0),
            ripples: Vec::new(),
        }
    }
}

impl RenderObject {
    const fn empty() -> Self {
        Self {
            alive: false,
            pos: (0, 0),
            size: (0, 0),
            color: (0, 0, 0, 0),
            z_index: 0,
            visible: false,
            hit_group: 0,
            is_text: false,
            text_segments: Vec::new(),
            text_align: 0,
            text_wrap_width: 0,
            corner_radius: (0, 0, 0, 0),
            border_width: 0,
            border_color: (0, 0, 0, 0),
            font_size: 14,
            clip_to: None,
            vcanvas: (0, 0, 0, 0),
            vcanvas_ref: None,
            shadow_offset: (0, 0),
            shadow_blur: 0,
            shadow_color: (0, 0, 0, 0),
            ripples: Vec::new(),
        }
    }
}

struct AdapterState {
    objects: [RenderObject; MAX_OBJECTS],
    listener: Option<fn(AdapterEvent)>,
    dirty: bool,
    // [FIX] Закэшированный z-порядок (индексы живых объектов, отсортированные по z).
    draw_order: Vec<usize>,
    ctx: Option<egui::Context>,
    shader_lang: ShaderLanguage,
    viewport: (u32, u32),

    // [FIX] Pointer capture.
    // Основная кнопка сейчас зажата.
    pointer_down: bool,
    // Идёт обработка Began: ResolveHit запоминает, какой элемент «захватил» указатель.
    capture_armed: bool,
    // hit_group -> элемент, найденный в момент нажатия.
    captures: Vec<(u16, usize)>,

    background_color: (u8, u8, u8, u8),
}

static ADAPTER_STATE: Mutex<AdapterState> = Mutex::new(AdapterState {
    objects: [const { RenderObject::empty() }; MAX_OBJECTS],
    listener: None,
    dirty: false,
    draw_order: Vec::new(),
    ctx: None,
    shader_lang: ShaderLanguage::Software,
    viewport: (0, 0),
    pointer_down: false,
    capture_armed: false,
    captures: Vec::new(),
    background_color: (0, 0, 0, 0),
});

#[cfg(any(not(feature = "wgpu"), feature = "glow"))]
const RIPPLE_VERT_SHADER: &str = include_str!("shaders/ripple.vert");
#[cfg(any(not(feature = "wgpu"), feature = "glow"))]
const RIPPLE_FRAG_SHADER: &str = include_str!("shaders/ripple.frag");
#[cfg(feature = "wgpu")]
const RIPPLE_WGSL_SHADER: &str = include_str!("shaders/ripple.wgsl");

#[cfg(any(not(feature = "wgpu"), feature = "glow"))]
struct RippleGlRenderer {
    program: glow::Program,
    vao: glow::VertexArray,
    u_rect_ndc: Option<glow::UniformLocation>,
    u_rect_size: Option<glow::UniformLocation>,
    u_rounding: Option<glow::UniformLocation>,
    u_color: Option<glow::UniformLocation>,
    u_composite_1: Option<glow::UniformLocation>,
    u_center: Option<glow::UniformLocation>,
    u_max_radius: Option<glow::UniformLocation>,
    u_resolution_scale: Option<glow::UniformLocation>,
    u_noise_scale: Option<glow::UniformLocation>,
    u_noise_phase: Option<glow::UniformLocation>,
    u_circle1: Option<glow::UniformLocation>,
    u_circle2: Option<glow::UniformLocation>,
    u_circle3: Option<glow::UniformLocation>,
    u_rotation1: Option<glow::UniformLocation>,
    u_rotation2: Option<glow::UniformLocation>,
    u_rotation3: Option<glow::UniformLocation>,
}

#[cfg(any(not(feature = "wgpu"), feature = "glow"))]
static RIPPLE_GL: Mutex<Option<RippleGlRenderer>> = Mutex::new(None);

#[cfg(any(not(feature = "wgpu"), feature = "glow"))]
impl RippleGlRenderer {
    unsafe fn compile_shader(gl: &glow::Context, ty: u32, src: &str) -> glow::Shader {
        unsafe {
            let shader = gl.create_shader(ty).expect("create_shader");
            gl.shader_source(shader, src);
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                panic!(
                    "Ripple shader compile error: {}",
                    gl.get_shader_info_log(shader)
                );
            }
            shader
        }
    }

    unsafe fn new(gl: &glow::Context) -> Self {
        unsafe {
            let vs = Self::compile_shader(gl, glow::VERTEX_SHADER, RIPPLE_VERT_SHADER);
            let fs = Self::compile_shader(gl, glow::FRAGMENT_SHADER, RIPPLE_FRAG_SHADER);
            let program = gl.create_program().expect("create_program");
            gl.attach_shader(program, vs);
            gl.attach_shader(program, fs);
            gl.bind_attrib_location(program, 0, "a_unit");
            gl.link_program(program);
            if !gl.get_program_link_status(program) {
                panic!(
                    "Ripple shader link error: {}",
                    gl.get_program_info_log(program)
                );
            }
            gl.delete_shader(vs);
            gl.delete_shader(fs);

            let quad: [f32; 8] = [0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0];
            let mut quad_bytes = [0u8; 32];
            for (i, v) in quad.iter().enumerate() {
                quad_bytes[i * 4..(i + 1) * 4].copy_from_slice(&v.to_ne_bytes());
            }

            let vao = gl.create_vertex_array().expect("create_vertex_array");
            let vbo = gl.create_buffer().expect("create_buffer");

            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &quad_bytes, glow::STATIC_DRAW);
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 8, 0);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            gl.bind_vertex_array(None);

            Self {
                u_rect_ndc: gl.get_uniform_location(program, "u_rect_ndc"),
                u_rect_size: gl.get_uniform_location(program, "u_rect_size"),
                u_rounding: gl.get_uniform_location(program, "u_rounding"),
                u_color: gl.get_uniform_location(program, "u_color"),
                u_composite_1: gl.get_uniform_location(program, "u_composite_1"),
                u_center: gl.get_uniform_location(program, "u_center"),
                u_max_radius: gl.get_uniform_location(program, "u_max_radius"),
                u_resolution_scale: gl.get_uniform_location(program, "u_resolution_scale"),
                u_noise_scale: gl.get_uniform_location(program, "u_noise_scale"),
                u_noise_phase: gl.get_uniform_location(program, "u_noise_phase"),
                u_circle1: gl.get_uniform_location(program, "u_circle1"),
                u_circle2: gl.get_uniform_location(program, "u_circle2"),
                u_circle3: gl.get_uniform_location(program, "u_circle3"),
                u_rotation1: gl.get_uniform_location(program, "u_rotation1"),
                u_rotation2: gl.get_uniform_location(program, "u_rotation2"),
                u_rotation3: gl.get_uniform_location(program, "u_rotation3"),
                program,
                vao,
            }
        }
    }
}

#[cfg(feature = "wgpu")]
struct RippleWgpuSlot {
    buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

#[cfg(feature = "wgpu")]
struct RippleWgpuResources {
    pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    slots: Vec<RippleWgpuSlot>,
}

#[cfg(feature = "wgpu")]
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

#[cfg(feature = "wgpu")]
struct RippleWgpuCallback {
    slot_idx: usize,
    uniform_bytes: [u8; 160],
}

#[cfg(feature = "wgpu")]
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

struct RippleUniforms {
    rect_ndc: [f32; 4],
    rect_size: [f32; 2],
    rounding: [f32; 4],
    color: [f32; 4],
    composite_1: [f32; 4],
    center: [f32; 2],
    max_radius: f32,
    resolution_scale: [f32; 2],
    noise_scale: [f32; 2],
    noise_phase: f32,
    circle1: [f32; 2],
    circle2: [f32; 2],
    circle3: [f32; 2],
    rotation1: [f32; 2],
    rotation2: [f32; 2],
    rotation3: [f32; 2],
}

impl RippleUniforms {
    #[cfg(feature = "wgpu")]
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

fn compute_ripple_uniforms(
    obj: &RenderObject,
    rect: egui::Rect,
    _screen_rect: egui::Rect,
    ripple: &ActiveRipple,
) -> RippleUniforms {
    let w = rect.width().max(1.0);
    let h = rect.height().max(1.0);

    let t = (ripple.elapsed_secs / ripple.duration_secs.max(0.001)).clamp(0.0, 1.0);

    let r_t = (t / 0.65).min(1.0);
    let radius_scale = 1.0 - (1.0 - r_t).powi(3);

    let fade_in = (t / 0.15).min(1.0);
    let fade_out = if t > 0.55 {
        1.0 - ((t - 0.55) / 0.45)
    } else {
        1.0
    };
    let u_alpha = (fade_in * fade_out).clamp(0.0, 1.0);

    let base_a = ripple.params.color.3 as f32 / 255.0;
    let sparkle_alpha = if ripple.params.sparkle {
        let sp_in = (t / 0.18).min(1.0);
        let sp_out = if t > 0.35 {
            (1.0 - (t - 0.35) / 0.50).max(0.0)
        } else {
            1.0
        };
        sp_in * sp_out * base_a * 0.45
    } else {
        0.0
    };

    let u_blur = 0.28 + 0.45 * (1.0 - radius_scale);

    let center_local = match ripple.params.center {
        Some((cx, cy)) => [(cx as f32) - rect.min.x, (cy as f32) - rect.min.y],
        None => [w * 0.5, h * 0.5],
    };

    let max_radius = if ripple.params.max_radius > 0 {
        ripple.params.max_radius as f32
    } else {
        let dx = center_local[0].max(w - center_local[0]);
        let dy = center_local[1].max(h - center_local[1]);
        (dx * dx + dy * dy).sqrt().max(1.0)
    };

    let a1 = t * 0.6;
    let a2 = -t * 0.45;
    let a3 = t * 0.3;

    RippleUniforms {
        rect_ndc: [-1.0, 1.0, 1.0, -1.0],
        rect_size: [w, h],
        rounding: [
            obj.corner_radius.0 as f32,
            obj.corner_radius.1 as f32,
            obj.corner_radius.2 as f32,
            obj.corner_radius.3 as f32,
        ],
        color: [
            ripple.params.color.0 as f32 / 255.0,
            ripple.params.color.1 as f32 / 255.0,
            ripple.params.color.2 as f32 / 255.0,
            base_a,
        ],
        composite_1: [u_alpha, sparkle_alpha, u_blur, radius_scale],
        center: center_local,
        max_radius,
        resolution_scale: [1.0 / w, 1.0 / h],
        noise_scale: [4.0, 4.0],
        noise_phase: t,
        circle1: [0.2 + 0.15 * t, 0.3 - 0.1 * t],
        circle2: [0.7 - 0.1 * t, 0.6 + 0.15 * t],
        circle3: [0.5 + 0.1 * t, 0.2 + 0.2 * t],
        rotation1: [a1.cos(), a1.sin()],
        rotation2: [a2.cos(), a2.sin()],
        rotation3: [a3.cos(), a3.sin()],
    }
}

fn draw_ripple_software(
    painter: &egui::Painter,
    rect: egui::Rect,
    ripple: &ActiveRipple,
    u: &RippleUniforms,
) {
    let alpha = (u.composite_1[0] * u.color[3] * 255.0)
        .round()
        .clamp(0.0, 255.0) as u8;
    if alpha > 0 {
        let clipped = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
        let center_pos = egui::pos2(rect.min.x + u.center[0], rect.min.y + u.center[1]);
        let radius = u.max_radius * u.composite_1[3];
        let fill = egui::Color32::from_rgba_unmultiplied(
            ripple.params.color.0,
            ripple.params.color.1,
            ripple.params.color.2,
            alpha,
        );
        clipped.circle_filled(center_pos, radius, fill);
    }
}

#[allow(unused_variables)]
fn draw_ripple(
    painter: &egui::Painter,
    obj: &RenderObject,
    rect: egui::Rect,
    screen_rect: egui::Rect,
    ripple: &ActiveRipple,
    shader_lang: ShaderLanguage,
    wgpu_slot_counter: &mut usize,
) {
    let u = compute_ripple_uniforms(obj, rect, screen_rect, ripple);

    match shader_lang {
        #[cfg(any(not(feature = "wgpu"), feature = "glow"))]
        ShaderLanguage::Glsl => {
            let cb = egui_glow::CallbackFn::new(move |_info, gl_painter| {
                let gl = gl_painter.gl();
                let mut guard = RIPPLE_GL.lock().unwrap();
                let renderer = guard.get_or_insert_with(|| unsafe { RippleGlRenderer::new(gl) });

                unsafe {
                    gl.disable(glow::DEPTH_TEST);
                    gl.disable(glow::CULL_FACE);
                    gl.enable(glow::BLEND);
                    gl.blend_func_separate(
                        glow::ONE,
                        glow::ONE_MINUS_SRC_ALPHA,
                        glow::ONE_MINUS_DST_ALPHA,
                        glow::ONE,
                    );

                    gl.use_program(Some(renderer.program));
                    gl.bind_vertex_array(Some(renderer.vao));

                    gl.uniform_4_f32(
                        renderer.u_rect_ndc.as_ref(),
                        u.rect_ndc[0],
                        u.rect_ndc[1],
                        u.rect_ndc[2],
                        u.rect_ndc[3],
                    );
                    gl.uniform_2_f32(
                        renderer.u_rect_size.as_ref(),
                        u.rect_size[0],
                        u.rect_size[1],
                    );
                    gl.uniform_4_f32(
                        renderer.u_rounding.as_ref(),
                        u.rounding[0],
                        u.rounding[1],
                        u.rounding[2],
                        u.rounding[3],
                    );
                    gl.uniform_4_f32(
                        renderer.u_color.as_ref(),
                        u.color[0],
                        u.color[1],
                        u.color[2],
                        u.color[3],
                    );
                    gl.uniform_4_f32(
                        renderer.u_composite_1.as_ref(),
                        u.composite_1[0],
                        u.composite_1[1],
                        u.composite_1[2],
                        u.composite_1[3],
                    );
                    gl.uniform_2_f32(renderer.u_center.as_ref(), u.center[0], u.center[1]);
                    gl.uniform_1_f32(renderer.u_max_radius.as_ref(), u.max_radius);
                    gl.uniform_2_f32(
                        renderer.u_resolution_scale.as_ref(),
                        u.resolution_scale[0],
                        u.resolution_scale[1],
                    );
                    gl.uniform_2_f32(
                        renderer.u_noise_scale.as_ref(),
                        u.noise_scale[0],
                        u.noise_scale[1],
                    );
                    gl.uniform_1_f32(renderer.u_noise_phase.as_ref(), u.noise_phase);
                    gl.uniform_2_f32(renderer.u_circle1.as_ref(), u.circle1[0], u.circle1[1]);
                    gl.uniform_2_f32(renderer.u_circle2.as_ref(), u.circle2[0], u.circle2[1]);
                    gl.uniform_2_f32(renderer.u_circle3.as_ref(), u.circle3[0], u.circle3[1]);
                    gl.uniform_2_f32(
                        renderer.u_rotation1.as_ref(),
                        u.rotation1[0],
                        u.rotation1[1],
                    );
                    gl.uniform_2_f32(
                        renderer.u_rotation2.as_ref(),
                        u.rotation2[0],
                        u.rotation2[1],
                    );
                    gl.uniform_2_f32(
                        renderer.u_rotation3.as_ref(),
                        u.rotation3[0],
                        u.rotation3[1],
                    );

                    gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);

                    gl.bind_vertex_array(None);
                    gl.use_program(None);
                }
            });

            painter.add(egui::PaintCallback {
                rect,
                callback: Arc::new(cb),
            });
        }
        #[cfg(feature = "wgpu")]
        ShaderLanguage::Wgsl => {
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
        _ => {
            draw_ripple_software(painter, rect, ripple, &u);
        }
    }
}

fn init_renderer(cc: &eframe::CreationContext<'_>) -> ShaderLanguage {
    #[cfg(any(not(feature = "wgpu"), feature = "glow"))]
    if cc.gl.is_some() {
        return ShaderLanguage::Glsl;
    }

    #[cfg(feature = "wgpu")]
    if let Some(wgpu_render_state) = &cc.wgpu_render_state {
        let resources =
            RippleWgpuResources::new(&wgpu_render_state.device, wgpu_render_state.target_format);
        wgpu_render_state
            .renderer
            .write()
            .callback_resources
            .insert(resources);
        return ShaderLanguage::Wgsl;
    }

    let _ = cc;
    ShaderLanguage::Software
}

fn draw_gaussian_shadow(
    painter: &egui::Painter,
    rect: egui::Rect,
    rounding: egui::Rounding,
    offset: (i16, i16),
    blur: u16,
    color: (u8, u8, u8, u8),
) {
    let offset_vec = egui::vec2(offset.0 as f32, offset.1 as f32);

    if blur == 0 {
        let shadow_color =
            egui::Color32::from_rgba_unmultiplied(color.0, color.1, color.2, color.3);
        let shadow = Shadow {
            offset: offset_vec,
            blur: 0.0,
            spread: 0.0,
            color: shadow_color,
        };
        painter.add(shadow.as_shape(rect, rounding));
        return;
    }

    let sigma = blur as f32 * 0.57735 + 0.5;
    let total_alpha = color.3 as f32 / 255.0;

    const STEPS: [(f32, f32); 5] = [
        (1.5, 0.28),
        (2.5, 0.28),
        (3.7, 0.22),
        (5.2, 0.14),
        (7.0, 0.08),
    ];

    for (width_mul, weight) in STEPS {
        let layer_alpha = (1.0 - (1.0 - total_alpha).powf(weight)) * 255.0;
        let alpha_u8 = layer_alpha.round().clamp(0.0, 255.0) as u8;
        if alpha_u8 == 0 {
            continue;
        }

        let layer_color =
            egui::Color32::from_rgba_unmultiplied(color.0, color.1, color.2, alpha_u8);

        let shadow = Shadow {
            offset: offset_vec,
            blur: sigma * width_mul,
            spread: 0.0,
            color: layer_color,
        };

        painter.add(shadow.as_shape(rect, rounding));
    }
}

fn resolve_vcanvas(objects: &[RenderObject], obj: &RenderObject) -> (i32, i32, i32, i32) {
    if let Some(rect_id) = obj.vcanvas_ref {
        if let Some(target) = objects.get(rect_id) {
            return (target.pos.0, target.pos.1, target.size.0, target.size.1);
        }
    }

    obj.vcanvas
}

/// Обычный hit-test: верхний (по z) видимый объект группы, пересекающий прямоугольник.
fn hit_test(
    objects: &[RenderObject],
    group: u16,
    ax: i32,
    ay: i32,
    aw: i32,
    ah: i32,
) -> Option<usize> {
    let mut highest_z = i16::MIN;
    let mut found_id = None;

    let a_left = ax;
    let a_right = ax + aw;
    let a_top = ay;
    let a_bottom = ay + ah;

    for (id, obj) in objects.iter().enumerate() {
        if obj.alive && obj.visible && obj.hit_group == group {
            let v = resolve_vcanvas(objects, obj);

            let b_left = obj.pos.0 + v.0;
            let b_right = obj.pos.0 + v.0 + obj.size.0;
            let b_top = obj.pos.1 + v.1;
            let b_bottom = obj.pos.1 + v.1 + obj.size.1;

            let intersects =
                a_left < b_right && a_right > b_left && a_top < b_bottom && a_bottom > b_top;

            if intersects && obj.z_index >= highest_z {
                highest_z = obj.z_index;
                found_id = Some(id);
            }
        }
    }

    found_id
}

/// Элемент, захвативший указатель для группы (если он ещё жив и всё ещё в этой группе).
/// Видимость намеренно не проверяем: захват не должен отваливаться посреди перетаскивания.
fn captured_target(state: &AdapterState, group: u16) -> Option<usize> {
    let (_, id) = *state.captures.iter().find(|c| c.0 == group)?;
    let obj = state.objects.get(id)?;

    (obj.alive && obj.hit_group == group).then_some(id)
}

fn create_layout_job(obj: &RenderObject) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();

    job.halign = match obj.text_align {
        1 => egui::Align::Center,
        2 => egui::Align::Max,
        _ => egui::Align::Min,
    };

    if obj.text_wrap_width > 0 {
        job.wrap.max_width = obj.text_wrap_width as f32;
        job.wrap.break_anywhere = false;
    } else {
        job.wrap.max_width = f32::INFINITY;
        job.wrap.break_anywhere = false;
    }

    let color =
        egui::Color32::from_rgba_unmultiplied(obj.color.0, obj.color.1, obj.color.2, obj.color.3);

    let font_size = obj.font_size as f32;

    for (text, mode) in &obj.text_segments {
        let mut format = egui::text::TextFormat {
            font_id: egui::FontId::proportional(font_size),
            color,
            ..Default::default()
        };

        match mode {
            1 => {
                format.font_id =
                    egui::FontId::new(font_size, egui::FontFamily::Name("Bold".into()));
            }
            2 => {
                format.italics = true;
            }
            3 => {
                format.font_id =
                    egui::FontId::new(font_size, egui::FontFamily::Name("Bold".into()));
                format.italics = true;
            }
            _ => {}
        }

        job.append(text, 0.0, format);
    }

    job
}

pub fn egui_adapter(cmd: AdapterCommand<'_>) -> AdapterResult {
    let mut state = ADAPTER_STATE.lock().unwrap();

    match cmd {
        AdapterCommand::RunLoop {
            title,
            width,
            height,
            listener,
        } => {
            state.listener = Some(listener);
            drop(state);

            let options = eframe::NativeOptions {
                viewport: egui::ViewportBuilder::default()
                    .with_inner_size([width as f32, height as f32]),
                ..Default::default()
            };

            let _ = eframe::run_native(
                title,
                options,
                Box::new(|cc| {
                    let shader_lang = init_renderer(cc);

                    {
                        let mut state = ADAPTER_STATE.lock().unwrap();
                        state.shader_lang = shader_lang;
                    }

                    Ok(Box::new(FireworkEguiApp::default()))
                }),
            );

            AdapterResult::Void
        }

        AdapterCommand::RemoveAll => {
            for obj in state.objects.iter_mut() {
                obj.alive = false;
                obj.text_segments.clear();
                obj.clip_to = None;
                obj.vcanvas_ref = None;
                obj.ripples.clear();
            }

            state.captures.clear();
            state.dirty = true;

            AdapterResult::Void
        }

        AdapterCommand::NewRect { layout: _ } => {
            if let Some(index) = state.objects.iter().position(|obj| !obj.alive) {
                state.objects[index] = RenderObject {
                    alive: true,
                    visible: true,
                    is_text: false,
                    ..Default::default()
                };
                state.dirty = true;

                AdapterResult::Handle(index)
            } else {
                AdapterResult::Fail
            }
        }

        AdapterCommand::NewText { layout: _ } => {
            if let Some(index) = state.objects.iter().position(|obj| !obj.alive) {
                state.objects[index] = RenderObject {
                    alive: true,
                    visible: true,
                    is_text: true,
                    text_segments: Vec::new(),
                    ..Default::default()
                };
                state.dirty = true;

                AdapterResult::Handle(index)
            } else {
                AdapterResult::Fail
            }
        }

        AdapterCommand::PushText { handle, text, mode } => {
            if let Some(obj) = state.objects.get_mut(handle) {
                obj.text_segments.push((text.to_string(), mode));
                state.dirty = true;
            }

            AdapterResult::Void
        }

        AdapterCommand::ClearText(id) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.text_segments.clear();
                state.dirty = true;
            }

            AdapterResult::Void
        }

        AdapterCommand::MeasureText(id) => {
            // Проверка на то, что окно открыто. В таком случае можно измерить текст
            if let Some(ctx) = &state.ctx {
                if let Some(obj) = state.objects.get(id) {
                    if obj.alive && obj.is_text {
                        let job = create_layout_job(obj);
                        let galley = ctx.fonts(|f| f.layout_job(job));

                        return AdapterResult::Size(
                            galley.rect.width().ceil() as u32,
                            galley.rect.height().ceil() as u32,
                        );
                    }
                }
            } else {
                // Если окно ещё не открыто то примерный размер
                if let Some(obj) = state.objects.get(id) {
                    if obj.alive && obj.is_text {
                        let text_len = obj
                            .text_segments
                            .iter()
                            .map(|(s, _)| s.chars().count())
                            .sum::<usize>();
                        // Примерная ширина это количество букв * (размер шрифта / 2)
                        let w = text_len as u32 * (obj.font_size as u32 / 2);

                        // Примерная высота это размер шрифта + 20%
                        let h = (obj.font_size as f32 * 1.2) as u32;

                        return AdapterResult::Size(w, h);
                    }
                }
            }

            AdapterResult::Size(0, 0)
        }

        AdapterCommand::SetTextAlign(id, align) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.text_align = align;
                state.dirty = true;
            }

            AdapterResult::Void
        }

        AdapterCommand::SetTextWrapWidth(id, width) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.text_wrap_width = width;
                state.dirty = true;
            }

            AdapterResult::Void
        }

        AdapterCommand::SetPosition(id, pos) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.pos = pos;
            }

            AdapterResult::Void
        }

        AdapterCommand::SetSize(id, size) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.size = size;
            }

            AdapterResult::Void
        }

        AdapterCommand::SetColor(id, color) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.color = color;
            }

            AdapterResult::Void
        }

        AdapterCommand::SetZ(id, z) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.z_index = z;
                state.dirty = true;
            }

            AdapterResult::Void
        }

        AdapterCommand::SetVisible(id, visible) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.visible = visible;
            }

            AdapterResult::Void
        }

        AdapterCommand::SetCornerRadius(id, radius) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.corner_radius = radius;
                state.dirty = true;
            }

            AdapterResult::Void
        }

        AdapterCommand::SetBorder(id, width, color) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.border_width = width;
                obj.border_color = color;
                state.dirty = true;
            }

            AdapterResult::Void
        }

        AdapterCommand::SetFontSize(id, size) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.font_size = size;
                state.dirty = true;
            }

            AdapterResult::Void
        }

        AdapterCommand::SetClipTo(id, clip_id) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.clip_to = Some(clip_id);
                state.dirty = true;
            }

            AdapterResult::Void
        }

        AdapterCommand::SetVCanvas(id, rect) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.vcanvas = rect;
                state.dirty = true;
            }

            AdapterResult::Void
        }

        AdapterCommand::SharedVCanvas(id, rect_id) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.vcanvas_ref = Some(rect_id);
                state.dirty = true;
            }

            AdapterResult::Void
        }

        AdapterCommand::SetShadowOffset(id, offset) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.shadow_offset = offset;
                state.dirty = true;
            }
            AdapterResult::Void
        }

        AdapterCommand::SetShadowBlur(id, blur) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.shadow_blur = blur;
                state.dirty = true;
            }
            AdapterResult::Void
        }

        AdapterCommand::SetShadowColor(id, color) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.shadow_color = color;
                state.dirty = true;
            }
            AdapterResult::Void
        }

        AdapterCommand::Ripple(id, params) => {
            if let Some(obj) = state.objects.get_mut(id) {
                if obj.alive && !obj.is_text {
                    obj.ripples.push(ActiveRipple {
                        params,
                        elapsed_secs: 0.0,
                        duration_secs: (params.duration_ms.max(1) as f32) / 1000.0,
                    });
                }
            }
            AdapterResult::Void
        }

        AdapterCommand::Remove(id) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.alive = false;
                obj.text_segments.clear();
                obj.clip_to = None;
                obj.vcanvas_ref = None;
                obj.ripples.clear();
                state.dirty = true;
            }

            // [FIX] Слот может быть переиспользован через NewRect — захват на него снимаем.
            state.captures.retain(|c| c.1 != id);

            AdapterResult::Void
        }

        AdapterCommand::SetHitGroup(id, group) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.hit_group = group;
            }

            AdapterResult::Void
        }

        AdapterCommand::ResolveHit(group, (ax, ay, aw, ah)) => {
            // [FIX] Pointer capture.
            // Пока кнопка зажата, группа «прилипает» к элементу, найденному в момент
            // нажатия, независимо от того, где сейчас курсор. Иначе при быстром движении
            // курсор вылетает за границы элемента (тот отстаёт на кадр), hit-test
            // промахивается и перетаскивание обрывается.
            if state.pointer_down && !state.capture_armed {
                if let Some(id) = captured_target(&state, group) {
                    return AdapterResult::Handle(id);
                }
            }

            let found = hit_test(&state.objects, group, ax, ay, aw, ah);

            // Момент нажатия (обработчик Began): запоминаем захватчика для этой группы.
            if state.capture_armed {
                if let Some(id) = found {
                    if !state.captures.iter().any(|c| c.0 == group) {
                        state.captures.push((group, id));
                    }
                }
            }

            match found {
                Some(id) => AdapterResult::Handle(id),
                None => AdapterResult::Fail,
            }
        }

        AdapterCommand::GetShaderLanguage => AdapterResult::ShaderLang(state.shader_lang),

        AdapterCommand::GetViewport => {
            let size = if let Some(ctx) = &state.ctx {
                let rect = ctx.input(|i| i.screen_rect());
                let w = rect.width().max(0.0) as u32;
                let h = rect.height().max(0.0) as u32;
                state.viewport = (w, h);
                (w, h)
            } else {
                state.viewport
            };

            AdapterResult::Size(size.0, size.1)
        }

        AdapterCommand::SetBackgroundColor(color) => {
            state.background_color = color;
            state.dirty = true;

            AdapterResult::Void
        }

        AdapterCommand::Render => AdapterResult::Void,
    }
}

/// Входные события, собранные за кадр. Собираем их заранее, вне `ctx.input(..)`,
/// чтобы listener не вызывался под блокировкой контекста egui
/// (иначе вызов `MeasureText` из обработчика может заблокироваться).
enum PointerInput {
    Press(u32, u32),
    Move(u32, u32),
    Release(u32, u32),
    Key(u32),
}

fn to_px(pos: egui::Pos2) -> (u32, u32) {
    (pos.x.max(0.0) as u32, pos.y.max(0.0) as u32)
}

fn dispatch_input(listener: fn(AdapterEvent), input: PointerInput) {
    match input {
        PointerInput::Press(x, y) => {
            {
                // Включаем захват на время обработчика Began: ResolveHit внутри него
                // запомнит, какой элемент оказался под курсором.
                let mut state = ADAPTER_STATE.lock().unwrap();
                state.pointer_down = true;
                state.capture_armed = true;
                state.captures.clear();
            }

            listener(AdapterEvent::Touch(x, y, AdapterClickPhase::Began));

            ADAPTER_STATE.lock().unwrap().capture_armed = false;
        }

        PointerInput::Move(x, y) => {
            listener(AdapterEvent::Touch(x, y, AdapterClickPhase::Moved));
        }

        PointerInput::Release(x, y) => {
            // Ended тоже уходит владельцу захвата, поэтому захват снимаем только после него.
            listener(AdapterEvent::Touch(x, y, AdapterClickPhase::Ended));

            let mut state = ADAPTER_STATE.lock().unwrap();
            state.pointer_down = false;
            state.capture_armed = false;
            state.captures.clear();
        }

        PointerInput::Key(code) => {
            listener(AdapterEvent::Key(code));
        }
    }
}

#[derive(Default)]
struct FireworkEguiApp {
    // Основная кнопка зажата (с точки зрения адаптера).
    pointer_down: bool,
    // Последняя известная позиция курсора (egui при выходе из окна отдаёт None).
    last_pos: egui::Pos2,
}

impl FireworkEguiApp {
    /// Превращает сырые события egui в упорядоченный список событий для listener.
    ///
    /// Вместо «одно событие на кадр по latest_pos» обрабатываем каждое событие мыши:
    ///  - Began получает точную позицию нажатия, а не позицию в конце кадра;
    ///  - нажатие и отпускание в одном кадре не теряются;
    ///  - выход курсора из окна (PointerGone) с зажатой кнопкой не обрывает драг;
    ///  - Ended гарантированно приходит, даже если egui потерял событие отпускания.
    fn collect_input(&mut self, ctx: &egui::Context) -> Vec<PointerInput> {
        let mut out = Vec::new();

        ctx.input(|i| {
            // Движения внутри кадра склеиваем в одно (хватает последней позиции),
            // но порядок относительно нажатия/отпускания сохраняем.
            let mut pending_move: Option<egui::Pos2> = None;

            for event in &i.events {
                match event {
                    egui::Event::PointerMoved(pos) => {
                        self.last_pos = *pos;

                        if self.pointer_down {
                            pending_move = Some(*pos);
                        }
                    }

                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        ..
                    } => {
                        if let Some(p) = pending_move.take() {
                            let (x, y) = to_px(p);
                            out.push(PointerInput::Move(x, y));
                        }

                        self.last_pos = *pos;
                        let (x, y) = to_px(*pos);

                        if *pressed {
                            if !self.pointer_down {
                                self.pointer_down = true;
                                out.push(PointerInput::Press(x, y));
                            }
                        } else if self.pointer_down {
                            self.pointer_down = false;
                            out.push(PointerInput::Release(x, y));
                        }
                    }

                    egui::Event::Text(text) => {
                        for c in text.chars() {
                            out.push(PointerInput::Key(c as u32));
                        }
                    }

                    egui::Event::Key {
                        key: egui::Key::Backspace,
                        pressed: true,
                        ..
                    } => {
                        out.push(PointerInput::Key(8));
                    }

                    egui::Event::Key {
                        key: egui::Key::Enter,
                        pressed: true,
                        ..
                    } => {
                        out.push(PointerInput::Key(13));
                    }

                    // PointerGone (курсор вышел из окна) намеренно игнорируем:
                    // last_pos и pointer_down сохраняются, драг продолжается.
                    _ => {}
                }
            }

            if let Some(p) = pending_move.take() {
                if self.pointer_down {
                    let (x, y) = to_px(p);
                    out.push(PointerInput::Move(x, y));
                }
            }

            // Страховка от «залипшего» драга: кнопка уже не зажата, а Release мы не видели
            // (отпустили за окном, потеря фокуса и т.п.).
            if self.pointer_down && !i.pointer.primary_down() {
                self.pointer_down = false;

                let (x, y) = to_px(self.last_pos);
                out.push(PointerInput::Release(x, y));
            }
        });

        out
    }
}

impl eframe::App for FireworkEguiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let screen_rect = ctx.input(|i| i.screen_rect());
        let dt_seconds = ctx.input(|i| i.stable_dt);

        let (listener, viewport_event) = {
            let mut state = ADAPTER_STATE.lock().unwrap();
            state.ctx = Some(ctx.clone());

            let w = screen_rect.width().max(0.0) as u32;
            let h = screen_rect.height().max(0.0) as u32;
            let old = state.viewport;
            state.viewport = (w, h);

            let changed = old != (0, 0) && old != (w, h);

            (state.listener, if changed { Some((w, h)) } else { None })
        };

        let inputs = self.collect_input(ctx);

        if let Some(listener) = listener {
            if let Some((w, h)) = viewport_event {
                listener(AdapterEvent::Viewport(w, h));
            }

            let dt_ms = (dt_seconds * 1000.0).round() as u32;
            let safe_dt_ms = dt_ms.min(250);

            listener(AdapterEvent::Tick(safe_dt_ms));

            if ctx.input(|i| i.viewport().close_requested()) {
                listener(AdapterEvent::CloseRequest);
            }

            for input in inputs {
                dispatch_input(listener, input);
            }
        }

        let mut objects_to_draw = Vec::new();
        let mut clip_rects = std::collections::HashMap::new();
        let (bg, shader_lang) = {
            let mut state = ADAPTER_STATE.lock().unwrap();
            let st = &mut *state;

            // [FIX] Раньше сортировка применялась к списку, который каждый кадр строился
            // заново, поэтому z-порядок соблюдался только в «грязных» кадрах.
            // Теперь порядок кэшируется в draw_order и пересобирается только при dirty.
            // Сортировка стабильная: при равном z порядок по индексу, как и в hit_test.
            if st.dirty {
                let mut order: Vec<usize> =
                    (0..MAX_OBJECTS).filter(|&i| st.objects[i].alive).collect();
                order.sort_by_key(|&i| st.objects[i].z_index);

                st.draw_order = order;
                st.dirty = false;
            }

            let ripple_dt = dt_seconds.min(0.25);
            for &i in &st.draw_order {
                {
                    let obj_mut = &mut st.objects[i];

                    if !obj_mut.alive {
                        continue;
                    }

                    if !obj_mut.ripples.is_empty() {
                        for r in &mut obj_mut.ripples {
                            r.elapsed_secs += ripple_dt;
                        }
                        obj_mut.ripples.retain(|r| r.elapsed_secs < r.duration_secs);
                    }
                }

                let obj = &st.objects[i];
                let v = resolve_vcanvas(&st.objects, obj);

                if obj.visible {
                    let mut draw_obj = obj.clone();
                    draw_obj.vcanvas = v;
                    objects_to_draw.push(draw_obj);
                }

                clip_rects.insert(
                    i,
                    egui::Rect::from_min_size(
                        egui::pos2((obj.pos.0 + v.0) as f32, (obj.pos.1 + v.1) as f32),
                        egui::vec2(obj.size.0 as f32, obj.size.1 as f32),
                    ),
                );
            }

            (st.background_color, st.shader_lang)
        };

        let frame = if bg.3 > 0 {
            egui::Frame::none().fill(egui::Color32::from_rgba_unmultiplied(
                bg.0, bg.1, bg.2, bg.3,
            ))
        } else {
            egui::Frame::none()
        };

        let mut wgpu_slot_counter = 0usize;

        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            for obj in objects_to_draw {
                let rect = egui::Rect::from_min_size(
                    egui::pos2(
                        (obj.pos.0 + obj.vcanvas.0) as f32,
                        (obj.pos.1 + obj.vcanvas.1) as f32,
                    ),
                    egui::vec2(obj.size.0 as f32, obj.size.1 as f32),
                );

                let color = egui::Color32::from_rgba_unmultiplied(
                    obj.color.0,
                    obj.color.1,
                    obj.color.2,
                    obj.color.3,
                );

                let current_painter = if let Some(clip_id) = obj.clip_to {
                    if let Some(clip_rect) = clip_rects.get(&clip_id) {
                        ui.painter().with_clip_rect(*clip_rect)
                    } else {
                        ui.painter().clone()
                    }
                } else {
                    ui.painter().clone()
                };

                let current_painter = if obj.vcanvas.2 > 0 && obj.vcanvas.3 > 0 {
                    let vcanvas_rect = egui::Rect::from_min_size(
                        egui::pos2(obj.vcanvas.0 as f32, obj.vcanvas.1 as f32),
                        egui::vec2(obj.vcanvas.2 as f32, obj.vcanvas.3 as f32),
                    );

                    current_painter.with_clip_rect(vcanvas_rect)
                } else {
                    current_painter
                };

                if obj.shadow_color.3 > 0 {
                    if obj.is_text {
                        let job = create_layout_job(&obj);
                        let galley = ctx.fonts(|f| f.layout_job(job));
                        let shadow_pos = egui::pos2(
                            (obj.pos.0 + obj.vcanvas.0) as f32 + obj.shadow_offset.0 as f32,
                            (obj.pos.1 + obj.vcanvas.1) as f32 + obj.shadow_offset.1 as f32,
                        );
                        let shadow_color = egui::Color32::from_rgba_unmultiplied(
                            obj.shadow_color.0,
                            obj.shadow_color.1,
                            obj.shadow_color.2,
                            obj.shadow_color.3,
                        );
                        current_painter.galley(shadow_pos, galley, shadow_color);
                    } else {
                        let rounding = egui::Rounding {
                            nw: obj.corner_radius.0 as f32,
                            ne: obj.corner_radius.1 as f32,
                            se: obj.corner_radius.2 as f32,
                            sw: obj.corner_radius.3 as f32,
                        };

                        draw_gaussian_shadow(
                            &current_painter,
                            rect,
                            rounding,
                            obj.shadow_offset,
                            obj.shadow_blur,
                            obj.shadow_color,
                        );
                    }
                }

                if obj.is_text {
                    let job = create_layout_job(&obj);
                    let pos = egui::pos2(
                        (obj.pos.0 + obj.vcanvas.0) as f32,
                        (obj.pos.1 + obj.vcanvas.1) as f32,
                    );
                    current_painter.galley(pos, ctx.fonts(|f| f.layout_job(job)), color);
                } else {
                    let rounding = egui::Rounding {
                        nw: obj.corner_radius.0 as f32,
                        ne: obj.corner_radius.1 as f32,
                        se: obj.corner_radius.2 as f32,
                        sw: obj.corner_radius.3 as f32,
                    };

                    let stroke_color = egui::Color32::from_rgba_unmultiplied(
                        obj.border_color.0,
                        obj.border_color.1,
                        obj.border_color.2,
                        obj.border_color.3,
                    );
                    let stroke = egui::Stroke::new(obj.border_width as f32, stroke_color);

                    current_painter.rect(rect, rounding, color, stroke);

                    for ripple in &obj.ripples {
                        draw_ripple(
                            &current_painter,
                            &obj,
                            rect,
                            screen_rect,
                            ripple,
                            shader_lang,
                            &mut wgpu_slot_counter,
                        );
                    }
                }
            }
        });

        ctx.request_repaint();
    }
}
