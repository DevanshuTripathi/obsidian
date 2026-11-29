use super::buffer::{Buffer, VertexArray};
use std::f32::consts::PI;
use std::mem;

pub struct Mesh {
    vao: VertexArray,
    _vbo: Buffer,
    _ebo: Buffer,
    index_count: i32,
}

impl Mesh {
    pub fn new(vertices: &[[f32; 5]], indices: &[u32]) -> Self {
        let vao = VertexArray::new();
        vao.bind();

        let vbo = Buffer::new(gl::ARRAY_BUFFER);
        vbo.set_data(vertices, gl::STATIC_DRAW);

        let ebo = Buffer::new(gl::ELEMENT_ARRAY_BUFFER);
        ebo.set_data(indices, gl::STATIC_DRAW);

        let stride = mem::size_of::<[f32; 5]>() as i32;

        unsafe {
            // Location 0: Position (3 floats: x, y, z)
            gl::VertexAttribPointer(0, 3, gl::FLOAT, gl::FALSE, stride, std::ptr::null());
            gl::EnableVertexAttribArray(0);

            // Location 1: Texture Coordinates (2 floats: u, v) starting after 3 floats
            let uv_offset = (3 * mem::size_of::<f32>()) as *const _;
            gl::VertexAttribPointer(1, 2, gl::FLOAT, gl::FALSE, stride, uv_offset);
            gl::EnableVertexAttribArray(1);
        }

        vao.unbind();

        Self {
            vao,
            _vbo: vbo,
            _ebo: ebo,
            index_count: indices.len() as i32,
        }
    }

    /// Creates a rectangle centered at (x, y)
    pub fn quad(x: f32, y: f32, width: f32, height: f32) -> Self {
        let hw = width / 2.0;
        let hh = height / 2.0;
        let vertices = [
            [x - hw, y - hh, 0.0, 0.0, 0.0], // Bottom-left
            [x + hw, y - hh, 0.0, 1.0, 0.0], // Bottom-right
            [x + hw, y + hh, 0.0, 1.0, 1.0], // Top-right
            [x - hw, y + hh, 0.0, 0.0, 1.0], // Top-left
        ];
        // Two triangles sharing vertices 0 and 2
        let indices = [0, 1, 2, 2, 3, 0];
        Self::new(&vertices, &indices)
    }

    /// Creates a circle (or regular polygon with low `segments`, e.g., 6 for a hexagon)
    pub fn circle(cx: f32, cy: f32, radius: f32, segments: u32) -> Self {
        let mut vertices = vec![[cx, cy, 0.0, 0.5, 0.5]];
        let mut indices = Vec::new();

        for i in 0..=segments {
            let angle = (i as f32 / segments as f32) * 2.0 * PI;
            let u = 0.5 + 0.5 * angle.cos();
            let v = 0.5 + 0.5 * angle.sin();
            vertices.push([
                cx + radius * angle.cos(),
                cy + radius * angle.sin(),
                0.0,
                u,
                v,
            ]);
        }

        for i in 1..=segments {
            indices.push(0);
            indices.push(i);
            indices.push(i + 1);
        }

        Self::new(&vertices, &indices)
    }

    pub fn draw(&self) {
        self.vao.bind();
        unsafe {
            gl::DrawElements(
                gl::TRIANGLES,
                self.index_count,
                gl::UNSIGNED_INT,
                std::ptr::null(),
            );
        }
    }
}