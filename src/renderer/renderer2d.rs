use super::camera::{Camera2D, Transform};
use super::mesh::Mesh;
use super::shader::Shader;
use super::texture::Texture;
use glam::{Mat4, Vec2, Vec3};

const VERT_SHADER: &str = r#"#version 330 core
    layout (location = 0) in vec3 pos;
    layout (location = 1) in vec2 tex_coord;

    out vec2 v_tex_coord;

    uniform mat4 u_view_proj;
    uniform mat4 u_model;
    uniform vec2 u_uv_offset;
    uniform vec2 u_uv_scale;

    void main() {
        v_tex_coord = tex_coord * u_uv_scale + u_uv_offset;
        gl_Position = u_view_proj * u_model * vec4(pos, 1.0);
    }
"#;

const FRAG_SHADER: &str = r#"#version 330 core
    in vec2 v_tex_coord;
    out vec4 final_color;

    uniform sampler2D u_texture;
    uniform vec4 u_color;

    void main() {
        final_color = texture(u_texture, v_tex_coord) * u_color;
    }
"#;

#[derive(Copy, Clone, Debug)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const WHITE: Self = Self { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
    pub const BLACK: Self = Self { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
    pub const RED: Self   = Self { r: 1.0, g: 0.2, b: 0.2, a: 1.0 };
    pub const GREEN: Self = Self { r: 0.2, g: 0.8, b: 0.5, a: 1.0 };
    pub const BLUE: Self  = Self { r: 0.3, g: 0.6, b: 1.0, a: 1.0 };

    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }
}

pub struct Renderer2D {
    shader: Shader,
    unit_quad: Mesh,
    unit_circle: Mesh,
    white_tex: Texture,
    view_proj: Mat4,
    camera_pos: Vec2,
}

impl Renderer2D {
    pub fn new() -> Result<Self, String> {
        let shader = Shader::new(VERT_SHADER, FRAG_SHADER)?;
        // Unit meshes (size 1.0) scaled at draw time via u_model
        let unit_quad = Mesh::quad(0.0, 0.0, 1.0, 1.0);
        let unit_circle = Mesh::circle(0.0, 0.0, 1.0, 32);
        let white_tex = Texture::white_pixel();
        let view_proj = Mat4::IDENTITY;
        let camera_pos = Vec2::ZERO;

        unsafe {
            gl::Enable(gl::BLEND);
            gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);
        }

        Ok(Self {
            shader,
            unit_quad,
            unit_circle,
            white_tex,
            view_proj,
            camera_pos,
        })
    }

    pub fn clear(&self, color: Color) {
        unsafe {
            gl::ClearColor(color.r, color.g, color.b, color.a);
            gl::Clear(gl::COLOR_BUFFER_BIT);
        }
    }

    /// Called once per frame by the Engine before `Game::render`
    pub(crate) fn begin_frame(&mut self, camera: &Camera2D) {
        self.view_proj = camera.view_projection();
        self.camera_pos = camera.position;
        self.shader.bind();
        self.shader.set_mat4("u_view_proj", &camera.view_projection());
        self.shader.set_int("u_texture", 0);
    }

    /// Draw a textured sprite with full Transform (position, rotation, scale) and pixel size
    pub fn draw_sprite(
        &self,
        texture: &Texture,
        transform: &Transform,
        size: Vec2,
        tint: Color,
    ) {
        texture.bind(0);
        // Combine entity transform with sprite pixel dimensions
        let model = transform.matrix() * Mat4::from_scale(Vec3::new(size.x, size.y, 1.0));
        self.shader.set_mat4("u_model", &model);
        self.shader.set_vec4("u_color", tint.r, tint.g, tint.b, tint.a);
        self.shader.set_vec2("u_uv_offset", 0.0, 0.0);
        self.shader.set_vec2("u_uv_scale", 1.0, 1.0);
        self.unit_quad.draw();
    }

    pub fn draw_sprite_region(
        &self,
        texture: &Texture,
        transform: &Transform,
        size: Vec2,
        tint: Color,
        uv_rect: (Vec2, Vec2),
        flip_x: bool,
    ) {
        texture.bind(0);
        // Combine entity transform with sprite pixel dimensions
        let model = transform.matrix() * Mat4::from_scale(Vec3::new(size.x, size.y, 1.0));
        self.shader.set_mat4("u_model", &model);
        self.shader.set_vec4("u_color", tint.r, tint.g, tint.b, tint.a);

        let (offset_x, scale_x) = if flip_x {
            (uv_rect.0.x + uv_rect.1.x, -uv_rect.1.x)
        } else {
            (uv_rect.0.x, uv_rect.1.x)
        };

        self.shader.set_vec2("u_uv_offset", offset_x, uv_rect.0.y);
        self.shader.set_vec2("u_uv_scale", scale_x, uv_rect.1.y);
        self.unit_quad.draw();
    }

    /// Draw a solid-colored rectangle
    pub fn draw_rect(&self, transform: &Transform, size: Vec2, color: Color) {
        self.draw_sprite(&self.white_tex, transform, size, color);
    }

    /// Draw a solid-colored circle
    pub fn draw_circle(&self, position: Vec2, radius: f32, color: Color) {
        self.white_tex.bind(0);
        let model = Mat4::from_scale_rotation_translation(
            Vec3::new(radius, radius, 1.0),
            glam::Quat::IDENTITY,
            Vec3::new(position.x, position.y, 0.0),
        );
        self.shader.set_mat4("u_model", &model);
        self.shader.set_vec4("u_color", color.r, color.g, color.b, color.a);
        self.unit_circle.draw();
    }

    pub fn draw_background(&self, texture: &Texture, tint: Color) {
        self.draw_parallax_background(texture, tint, Vec2::ZERO, Vec2::ONE);
    }

    pub fn draw_parallax_background(
        &self, 
        texture: &Texture,
        tint: Color,
        parallax: Vec2,
        repeat: Vec2
    ) {
        texture.bind(0);

        let model = Mat4::from_scale(Vec3::new(2.0, 2.0, 1.0));

        self.shader.set_mat4("u_view_proj", &Mat4::IDENTITY);
        self.shader.set_mat4("u_model", &model);
        self.shader.set_vec4("u_color", tint.r, tint.g, tint.b, tint.a);

        // Divide by pixel dimensions so moving 1 world unit shifts UVs proportionally
        let offset = Vec2::new(
            (self.camera_pos.x * parallax.x) / texture.width as f32,
            (self.camera_pos.y * parallax.y) / texture.height as f32,
        );
        self.shader.set_vec2("u_uv_offset", offset.x, offset.y);
        self.shader.set_vec2("u_uv_scale", repeat.x, repeat.y);

        self.unit_quad.draw();

        // Restore camera view-projection so world entities draw normally afterward
        self.shader.set_mat4("u_view_proj", &self.view_proj);
    }
}