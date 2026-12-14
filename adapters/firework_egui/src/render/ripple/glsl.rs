// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use super::RippleUniforms;
use eframe::egui;
use eframe::egui_glow;
use eframe::glow::{self, HasContext};
use std::sync::{Arc, Mutex};

const RIPPLE_VERT_SHADER: &str = include_str!("../../shaders/ripple.vert");
const RIPPLE_FRAG_SHADER: &str = include_str!("../../shaders/ripple.frag");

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

enum GlState {
    Uninit,
    Ready(RippleGlRenderer),
    Failed,
}

static RIPPLE_GL: Mutex<GlState> = Mutex::new(GlState::Uninit);

#[cfg(target_os = "android")]
fn prepare_shader_src(src: &str, is_fragment: bool) -> String {
    let body: String = src
        .lines()
        .filter(|line| !line.trim_start().starts_with("#version"))
        .collect::<Vec<_>>()
        .join("\n");

    if is_fragment && !body.contains("precision ") {
        format!("#version 300 es\nprecision highp float;\n{body}")
    } else {
        format!("#version 300 es\n{body}")
    }
}

#[cfg(not(target_os = "android"))]
fn prepare_shader_src(src: &str, _is_fragment: bool) -> &str {
    src
}

impl RippleGlRenderer {
    unsafe fn compile_shader(
        gl: &glow::Context,
        ty: u32,
        src: &str,
    ) -> Result<glow::Shader, String> {
        unsafe {
            let shader = gl
                .create_shader(ty)
                .map_err(|e| format!("create_shader: {e}"))?;
            gl.shader_source(shader, src);
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                let log = gl.get_shader_info_log(shader);
                gl.delete_shader(shader);
                return Err(format!("Ripple shader compile error: {log}"));
            }
            Ok(shader)
        }
    }

    unsafe fn try_new(gl: &glow::Context) -> Result<Self, String> {
        unsafe {
            let vert_src = prepare_shader_src(RIPPLE_VERT_SHADER, false);
            let frag_src = prepare_shader_src(RIPPLE_FRAG_SHADER, true);

            let vs = Self::compile_shader(gl, glow::VERTEX_SHADER, &vert_src)?;
            let fs = match Self::compile_shader(gl, glow::FRAGMENT_SHADER, &frag_src) {
                Ok(fs) => fs,
                Err(e) => {
                    gl.delete_shader(vs);
                    return Err(e);
                }
            };

            let program = gl
                .create_program()
                .map_err(|e| format!("create_program: {e}"))?;
            gl.attach_shader(program, vs);
            gl.attach_shader(program, fs);
            gl.bind_attrib_location(program, 0, "a_unit");
            gl.link_program(program);
            gl.delete_shader(vs);
            gl.delete_shader(fs);

            if !gl.get_program_link_status(program) {
                let log = gl.get_program_info_log(program);
                gl.delete_program(program);
                return Err(format!("Ripple shader link error: {log}"));
            }

            let quad: [f32; 8] = [0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0];
            let mut quad_bytes = [0u8; 32];
            for (i, v) in quad.iter().enumerate() {
                quad_bytes[i * 4..(i + 1) * 4].copy_from_slice(&v.to_ne_bytes());
            }

            let vao = gl
                .create_vertex_array()
                .map_err(|e| format!("create_vertex_array: {e}"))?;
            let vbo = gl
                .create_buffer()
                .map_err(|e| format!("create_buffer: {e}"))?;

            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &quad_bytes, glow::STATIC_DRAW);
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 8, 0);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            gl.bind_vertex_array(None);

            Ok(Self {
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
            })
        }
    }
}

pub(super) fn try_init_gl(gl: &glow::Context) -> bool {
    let mut guard = RIPPLE_GL.lock().unwrap();
    match &*guard {
        GlState::Ready(_) => return true,
        GlState::Failed => return false,
        GlState::Uninit => {}
    }

    match unsafe { RippleGlRenderer::try_new(gl) } {
        Ok(renderer) => {
            *guard = GlState::Ready(renderer);
            true
        }
        Err(err) => {
            eprintln!("[firework_egui] GLSL ripple disabled, falling back to software: {err}");
            *guard = GlState::Failed;
            false
        }
    }
}

pub(super) fn add_callback(painter: &egui::Painter, rect: egui::Rect, u: RippleUniforms) {
    let cb = egui_glow::CallbackFn::new(move |_info, gl_painter| {
        let gl = gl_painter.gl();
        let mut guard = RIPPLE_GL.lock().unwrap();

        if matches!(*guard, GlState::Uninit) {
            match unsafe { RippleGlRenderer::try_new(gl) } {
                Ok(renderer) => *guard = GlState::Ready(renderer),
                Err(err) => {
                    eprintln!("[firework_egui] {err}");
                    *guard = GlState::Failed;
                }
            }
        }

        let GlState::Ready(renderer) = &*guard else {
            return;
        };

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
