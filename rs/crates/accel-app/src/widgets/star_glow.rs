//! 星点 GPU 背景（PL036）：一次 PaintCallback + 一次 draw call 画 120 星点。
//! - 星点位置进静态 VBO；每轮随机 5 个闪烁，shader 按 u_twinkle_ids 判断，120 颗都有机会。
//! - 背景 PNG 的 alpha 做成遮罩纹理；星点 sampling 到人物/飘带就 discard，避免压在人物上。
//! - 呼吸、径向衰减、圆形 fade 全在 shader；CPU 每帧只选 5 个 id、写 uniform。
//!
//! GL 资源懒初始化；失败只日志，不阻断页面。

use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use eframe::egui;
use eframe::egui_glow;
use eframe::glow;
use eframe::glow::HasContext;

/// 与 window.rs 同一张飞天背景（用于 alpha 遮罩）
const BG_PNG: &[u8] = include_bytes!("../../../../assets/art/flying-apsara-final.png");

/// 星点（相对页面坐标）
struct Star {
    fx: f32,
    fy: f32,
}

struct StarField {
    stars: Vec<Star>,
}

impl StarField {
    fn new() -> StarField {
        let count = crate::theme::layout_i64("clock_star_count").clamp(0, 500) as usize;
        let mut seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        let mut rnd = || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((seed >> 40) as f32) / ((1u64 << 24) as f32)
        };
        let stars = (0..count)
            .map(|_| Star {
                fx: 0.02 + 0.96 * rnd(),
                fy: 0.02 + 0.96 * rnd(),
            })
            .collect();
        StarField { stars }
    }
}

static FIELD: OnceLock<StarField> = OnceLock::new();

const VS: &str = r#"#version 330 core
layout(location = 0) in vec2 a_pos;
layout(location = 1) in vec2 a_corner;
uniform vec2 u_viewport_px;
uniform float u_time;
uniform float u_round_s;
uniform float u_quad_px;
uniform float u_base_alpha;
uniform float u_twinkle_alpha;
uniform int u_twinkle_ids[16];
uniform int u_twinkle_count;
uniform vec2 u_uv_scale;
uniform vec2 u_uv_offset;
out vec2 v_local;
out float v_alpha;
out float v_glow_strength;
out float v_quad_half;
out vec2 v_bg_uv;
void main() {
    int star_index = gl_VertexID / 6;
    bool twinkle = false;
    for (int i = 0; i < 16; ++i) {
        if (i >= u_twinkle_count) break;
        if (u_twinkle_ids[i] == star_index) {
            twinkle = true;
            break;
        }
    }
    float round_phase = fract(u_time / max(u_round_s, 0.2));
    float pulse = sin(3.14159265359 * round_phase);
    float tw = twinkle ? pulse : 0.0;
    float scale = mix(1.0, 1.9, tw);
    vec2 size_px = vec2(u_quad_px * scale);
    vec2 ndc = vec2(a_pos.x * 2.0 - 1.0, 1.0 - a_pos.y * 2.0)
             + a_corner * size_px / max(u_viewport_px, vec2(1.0));
    gl_Position = vec4(ndc, 0.0, 1.0);
    v_local = a_corner * size_px * 0.5;
    v_alpha = mix(u_base_alpha, u_twinkle_alpha, tw);
    v_glow_strength = tw;
    v_quad_half = size_px.x * 0.5;
    v_bg_uv = a_pos * u_uv_scale + u_uv_offset;
}
"#;

const FS: &str = r#"#version 330 core
in vec2 v_local;
in float v_alpha;
in float v_glow_strength;
in float v_quad_half;
in vec2 v_bg_uv;
out vec4 frag_color;
uniform sampler2D u_mask;
uniform vec3 u_color;
uniform float u_core_sigma;
uniform float u_halo_sigma;
uniform float u_halo_gain;
uniform float u_spike_len;
uniform float u_spike_width;
uniform float u_spike_gain;
void main() {
    // 星点落在人物/飘带/祥云上时整颗丢弃
    if (texture(u_mask, v_bg_uv).a > 0.05) discard;
    float d = length(v_local);
    // 高斯核：中心最亮，快速衰减；不再是长尾 exp(-d/σ)
    float core = exp(-pow(d / max(u_core_sigma, 0.01), 2.0));
    float halo = exp(-pow(d / max(u_halo_sigma, 0.01), 2.0))
               * u_halo_gain * v_glow_strength;
    // 六角星芒：三条轴（0/60/120°），每条两端各一芒
    float spikes = 0.0;
    if (v_glow_strength > 0.001) {
        for (int i = 0; i < 3; ++i) {
            float ang = 1.0471975512 * float(i);
            float c = cos(ang);
            float s = sin(ang);
            vec2 p = vec2(c * v_local.x + s * v_local.y,
                          -s * v_local.x + c * v_local.y);
            spikes += exp(-pow(abs(p.y) / max(u_spike_width, 0.01), 2.0))
                    * exp(-pow(abs(p.x) / max(u_spike_len, 0.01), 2.0));
        }
        spikes *= u_spike_gain * v_glow_strength;
    }
    // 圆形 fade：max(|x|,|y|) 会形成方形轮廓，必须用 length()
    float edge = 1.0 - smoothstep(
        0.70,
        1.0,
        length(v_local) / max(v_quad_half, 0.01)
    );
    float a = clamp(core + halo + spikes, 0.0, 1.0) * v_alpha * edge;
    frag_color = vec4(u_color * a, a);
}
"#;

struct StarGl {
    program: glow::Program,
    vao: glow::VertexArray,
    #[allow(dead_code)]
    vbo: glow::Buffer,
    #[allow(dead_code)]
    mask: glow::Texture,
    count: i32,
    bg_w: f32,
    bg_h: f32,
    u_viewport_px: Option<glow::UniformLocation>,
    u_time: Option<glow::UniformLocation>,
    u_round_s: Option<glow::UniformLocation>,
    u_quad_px: Option<glow::UniformLocation>,
    u_core_sigma: Option<glow::UniformLocation>,
    u_halo_sigma: Option<glow::UniformLocation>,
    u_halo_gain: Option<glow::UniformLocation>,
    u_spike_len: Option<glow::UniformLocation>,
    u_spike_width: Option<glow::UniformLocation>,
    u_spike_gain: Option<glow::UniformLocation>,
    u_base_alpha: Option<glow::UniformLocation>,
    u_twinkle_alpha: Option<glow::UniformLocation>,
    u_twinkle_ids: Option<glow::UniformLocation>,
    u_twinkle_count: Option<glow::UniformLocation>,
    u_uv_scale: Option<glow::UniformLocation>,
    u_uv_offset: Option<glow::UniformLocation>,
    u_mask: Option<glow::UniformLocation>,
    u_color: Option<glow::UniformLocation>,
}

enum StarState {
    Ready(StarGl),
    Failed,
}

static STATE: OnceLock<Mutex<Option<StarState>>> = OnceLock::new();

fn star_state() -> &'static Mutex<Option<StarState>> {
    STATE.get_or_init(|| Mutex::new(None))
}

/// 背景 alpha 降采样遮罩：宽 256，高按比例；块内取最大 alpha。
fn background_mask() -> Option<(Vec<u8>, i32, i32, f32, f32)> {
    let img = image::load_from_memory(BG_PNG).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    let mw = 256u32;
    let mh = ((h as f32 * mw as f32 / w as f32).round() as u32).max(1);
    let mut data = vec![0u8; (mw * mh * 4) as usize];
    for y in 0..mh {
        let y0 = (y * h / mh).min(h.saturating_sub(1));
        let y1 = (((y + 1) * h / mh).max(y0 + 1)).min(h);
        for x in 0..mw {
            let x0 = (x * w / mw).min(w.saturating_sub(1));
            let x1 = (((x + 1) * w / mw).max(x0 + 1)).min(w);
            let mut a = 0u8;
            for sy in y0..y1 {
                for sx in x0..x1 {
                    a = a.max(img.get_pixel(sx, sy).0[3]);
                }
            }
            let idx = ((y * mw + x) * 4) as usize;
            data[idx + 3] = a;
        }
    }
    Some((data, mw as i32, mh as i32, w as f32, h as f32))
}

impl StarGl {
    /// 编译/链接 shader，上传静态星点 VBO 与背景 alpha 遮罩；失败返回 None（只日志）
    fn new(gl: &glow::Context, stars: &[Star]) -> Option<Self> {
        if stars.is_empty() {
            return None;
        }
        unsafe {
            let program = gl.create_program().ok()?;
            let vs = gl.create_shader(glow::VERTEX_SHADER).ok()?;
            gl.shader_source(vs, VS);
            gl.compile_shader(vs);
            if !gl.get_shader_compile_status(vs) {
                tracing::warn!("星点 VS 编译失败: {}", gl.get_shader_info_log(vs));
                gl.delete_shader(vs);
                gl.delete_program(program);
                return None;
            }
            let fs = match gl.create_shader(glow::FRAGMENT_SHADER) {
                Ok(fs) => fs,
                Err(_) => {
                    gl.delete_shader(vs);
                    gl.delete_program(program);
                    return None;
                }
            };
            gl.shader_source(fs, FS);
            gl.compile_shader(fs);
            if !gl.get_shader_compile_status(fs) {
                tracing::warn!("星点 FS 编译失败: {}", gl.get_shader_info_log(fs));
                gl.delete_shader(vs);
                gl.delete_shader(fs);
                gl.delete_program(program);
                return None;
            }
            gl.attach_shader(program, vs);
            gl.attach_shader(program, fs);
            gl.link_program(program);
            if !gl.get_program_link_status(program) {
                tracing::warn!("星点 shader 链接失败: {}", gl.get_program_info_log(program));
                gl.delete_shader(vs);
                gl.delete_shader(fs);
                gl.delete_program(program);
                return None;
            }
            gl.detach_shader(program, vs);
            gl.detach_shader(program, fs);
            gl.delete_shader(vs);
            gl.delete_shader(fs);

            let vao = match gl.create_vertex_array() {
                Ok(vao) => vao,
                Err(_) => {
                    gl.delete_program(program);
                    return None;
                }
            };
            let vbo = match gl.create_buffer() {
                Ok(vbo) => vbo,
                Err(_) => {
                    gl.delete_vertex_array(vao);
                    gl.delete_program(program);
                    return None;
                }
            };

            // 每颗星 6 顶点（两三角）；属性：pos(2) + corner(2)
            const CORNERS: [(f32, f32); 6] = [
                (-1.0, -1.0),
                (1.0, -1.0),
                (-1.0, 1.0),
                (-1.0, 1.0),
                (1.0, -1.0),
                (1.0, 1.0),
            ];
            let mut verts: Vec<f32> = Vec::with_capacity(stars.len() * 6 * 4);
            for star in stars {
                for (cx, cy) in CORNERS {
                    verts.extend_from_slice(&[star.fx, star.fy, cx, cy]);
                }
            }
            let bytes = std::slice::from_raw_parts(
                verts.as_ptr().cast::<u8>(),
                std::mem::size_of_val(verts.as_slice()),
            );
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, glow::STATIC_DRAW);
            let stride = 4 * 4;
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, stride, 0);
            gl.enable_vertex_attrib_array(1);
            gl.vertex_attrib_pointer_f32(1, 2, glow::FLOAT, false, stride, 2 * 4);
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);

            // 背景 alpha 遮罩纹理（失败用 1×1 全透明，星点不 discard）
            let (mask_data, mw, mh, bg_w, bg_h) =
                background_mask().unwrap_or_else(|| (vec![0, 0, 0, 0], 1, 1, 1.0, 1.0));
            let mask = match gl.create_texture() {
                Ok(mask) => mask,
                Err(_) => {
                    gl.delete_buffer(vbo);
                    gl.delete_vertex_array(vao);
                    gl.delete_program(program);
                    return None;
                }
            };
            gl.bind_texture(glow::TEXTURE_2D, Some(mask));
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA8 as i32,
                mw,
                mh,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(&mask_data)),
            );
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MIN_FILTER,
                glow::LINEAR as i32,
            );
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_MAG_FILTER,
                glow::LINEAR as i32,
            );
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_WRAP_S,
                glow::CLAMP_TO_EDGE as i32,
            );
            gl.tex_parameter_i32(
                glow::TEXTURE_2D,
                glow::TEXTURE_WRAP_T,
                glow::CLAMP_TO_EDGE as i32,
            );
            gl.bind_texture(glow::TEXTURE_2D, None);

            let loc = |name: &str| gl.get_uniform_location(program, name);
            Some(Self {
                program,
                vao,
                vbo,
                mask,
                count: (stars.len() * 6) as i32,
                bg_w,
                bg_h,
                u_viewport_px: loc("u_viewport_px"),
                u_time: loc("u_time"),
                u_round_s: loc("u_round_s"),
                u_quad_px: loc("u_quad_px"),
                u_core_sigma: loc("u_core_sigma"),
                u_halo_sigma: loc("u_halo_sigma"),
                u_halo_gain: loc("u_halo_gain"),
                u_spike_len: loc("u_spike_len"),
                u_spike_width: loc("u_spike_width"),
                u_spike_gain: loc("u_spike_gain"),
                u_base_alpha: loc("u_base_alpha"),
                u_twinkle_alpha: loc("u_twinkle_alpha"),
                u_twinkle_ids: loc("u_twinkle_ids[0]").or_else(|| loc("u_twinkle_ids")),
                u_twinkle_count: loc("u_twinkle_count"),
                u_uv_scale: loc("u_uv_scale"),
                u_uv_offset: loc("u_uv_offset"),
                u_mask: loc("u_mask"),
                u_color: loc("u_color"),
            })
        }
    }
}

/// 画星点背景（PL036）：一个 PaintCallback、一次 draw call；每轮随机 5 个闪烁。
pub fn paint_stars(ui: &egui::Ui) {
    let field = FIELD.get_or_init(StarField::new);
    if field.stars.is_empty() {
        return;
    }
    let stage = ui.max_rect();
    if !stage.is_positive() {
        return;
    }
    let full = ui.ctx().content_rect();
    let ppp = ui.ctx().pixels_per_point();
    let viewport_px = egui::vec2(stage.width() * ppp, stage.height() * ppp);
    let time = ui.input(|i| i.time) as f32;
    let round_s = crate::theme::layout_f64("clock_twinkle_period_ms").max(200.0) / 1000.0;
    let base_alpha = crate::theme::layout_i64("clock_star_alpha").clamp(0, 255) as f32 / 255.0;
    let twinkle_alpha =
        crate::theme::layout_i64("clock_twinkle_alpha_max").clamp(0, 255) as f32 / 255.0;
    let radius = crate::theme::layout_f64("clock_twinkle_radius_max").max(0.8);
    let quad_px = radius * 5.5 * ppp;
    let core_sigma = crate::theme::layout_f64("clock_star_core_sigma").max(0.1) * ppp;
    let halo_sigma = crate::theme::layout_f64("clock_twinkle_halo_sigma").max(0.1) * ppp;
    let halo_gain = crate::theme::layout_f64("clock_twinkle_halo_gain").clamp(0.0, 1.0);
    let spike_len = crate::theme::layout_f64("clock_twinkle_spike_len").max(0.1) * ppp;
    let spike_width = crate::theme::layout_f64("clock_twinkle_spike_width").max(0.05) * ppp;
    let spike_gain = crate::theme::layout_f64("clock_twinkle_spike_gain").clamp(0.0, 1.0);
    let color = crate::theme::star_color();
    let color_f = [
        color.r() as f32 / 255.0,
        color.g() as f32 / 255.0,
        color.b() as f32 / 255.0,
    ];

    // 每轮随机 5 个 id：120 颗都有机会；同轮内稳定，跨轮换组
    let twinkle_count = crate::theme::layout_i64("clock_twinkle_count")
        .clamp(0, 16)
        .min(field.stars.len() as i64) as usize;
    let round = (time as f64 / round_s as f64).floor() as u64;
    let mut seed = round.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03;
    let mut rnd = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) as usize
    };
    let mut ids = [0i32; 16];
    let mut picked: Vec<i32> = Vec::with_capacity(twinkle_count);
    while picked.len() < twinkle_count && !field.stars.is_empty() {
        let idx = (rnd() % field.stars.len()) as i32;
        if !picked.contains(&idx) {
            picked.push(idx);
        }
    }
    for (i, id) in picked.iter().enumerate() {
        ids[i] = *id;
    }

    let stars = field.stars.as_slice();
    let cb = egui_glow::CallbackFn::new(move |_info, painter| {
        let gl = painter.gl();
        let mut guard = star_state().lock().expect("星点 GL 锁中毒");
        if guard.is_none() {
            *guard = Some(match StarGl::new(gl, stars) {
                Some(s) => StarState::Ready(s),
                None => StarState::Failed,
            });
        }
        if let Some(StarState::Ready(s)) = guard.as_ref() {
            // cover 映射：舞台坐标 → 背景图 UV
            let scale = (full.width() / s.bg_w).max(full.height() / s.bg_h);
            let disp = egui::vec2(s.bg_w * scale, s.bg_h * scale);
            let min = full.center() - disp * 0.5;
            let uv_scale = egui::vec2(stage.width() / disp.x, stage.height() / disp.y);
            let uv_offset = egui::vec2(
                (stage.min.x - min.x) / disp.x,
                (stage.min.y - min.y) / disp.y,
            );
            unsafe {
                gl.use_program(Some(s.program));
                gl.bind_vertex_array(Some(s.vao));
                gl.active_texture(glow::TEXTURE0);
                gl.bind_texture(glow::TEXTURE_2D, Some(s.mask));
                gl.uniform_1_i32(s.u_mask.as_ref(), 0);
                gl.uniform_2_f32(s.u_uv_scale.as_ref(), uv_scale.x, uv_scale.y);
                gl.uniform_2_f32(s.u_uv_offset.as_ref(), uv_offset.x, uv_offset.y);
                gl.uniform_1_f32(s.u_time.as_ref(), time);
                gl.uniform_1_f32(s.u_round_s.as_ref(), round_s);
                gl.uniform_2_f32(s.u_viewport_px.as_ref(), viewport_px.x, viewport_px.y);
                gl.uniform_1_f32(s.u_quad_px.as_ref(), quad_px);
                gl.uniform_1_f32(s.u_core_sigma.as_ref(), core_sigma);
                gl.uniform_1_f32(s.u_halo_sigma.as_ref(), halo_sigma);
                gl.uniform_1_f32(s.u_halo_gain.as_ref(), halo_gain);
                gl.uniform_1_f32(s.u_spike_len.as_ref(), spike_len);
                gl.uniform_1_f32(s.u_spike_width.as_ref(), spike_width);
                gl.uniform_1_f32(s.u_spike_gain.as_ref(), spike_gain);
                gl.uniform_1_f32(s.u_base_alpha.as_ref(), base_alpha);
                gl.uniform_1_f32(s.u_twinkle_alpha.as_ref(), twinkle_alpha);
                gl.uniform_1_i32_slice(s.u_twinkle_ids.as_ref(), &ids);
                gl.uniform_1_i32(s.u_twinkle_count.as_ref(), twinkle_count as i32);
                gl.uniform_3_f32(s.u_color.as_ref(), color_f[0], color_f[1], color_f[2]);
                gl.draw_arrays(glow::TRIANGLES, 0, s.count);
                gl.bind_texture(glow::TEXTURE_2D, None);
                gl.bind_vertex_array(None);
            }
        }
    });
    ui.painter().add(egui::PaintCallback {
        rect: stage,
        callback: Arc::new(cb),
    });
    if twinkle_count > 0 {
        ui.ctx().request_repaint_after(Duration::from_millis(50));
    }
}

// ===== src/widgets/star_glow.rs 说明区 =====
// 输入：页面 rect + 背景 alpha + ui.json 的 clock_star_* / clock_twinkle_* token
// 输出：一个 PaintCallback；120 星点一次 draw_arrays 画完
// 逻辑步骤：OnceLock 生成星点 → 首次回调编译 shader/上传静态 VBO + 背景 alpha 遮罩 →
//   每轮按 round 随机选 5 个 id → 每帧写 time/round/uv/alpha/id uniform → 一次 TRIANGLES draw
// 设计理由（PL036）：位置进 VBO，闪烁按轮换 id，shader 内判断；背景 alpha 遮罩在
//   fragment 采样，星点落在人物/飘带上直接 discard；CPU 不逐星判断、不逐帧叠圆
// 异常处理：shader 编译/链接失败只 warn，StarState::Failed，页面照常；
//   背景解码失败用 1×1 全透明遮罩，星点不 discard
// 关联配置：ui.json layout.clock_star_count / clock_star_alpha /
//   clock_twinkle_count / clock_twinkle_period_ms / clock_twinkle_alpha_max /
//   clock_twinkle_radius_max；colors.star；assets/art/flying-apsara-final.png；
//   消费方：pages/clock.rs
