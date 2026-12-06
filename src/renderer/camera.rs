use glam::{Mat4, Quat, Vec2, Vec3};

// Represents position, rotation and scale of 2d objects
#[derive(Debug)]
pub struct Transform {
    pub position: Vec2,
    pub rotation: f32,
    pub scale: Vec2,
}

impl Transform {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            position: glam::Vec2::new(x, y),
            rotation: 0.0,
            scale: glam::Vec2::ONE,
        }
    }

    // Converts position rotation scale into 4x4 Matrix
    pub fn matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(
            Vec3::new(self.scale.x, self.scale.y, 1.0),
            Quat::from_rotation_z(self.rotation),
            Vec3::new(self.position.x, self.position.y, 0.0),
        )
    }
}

pub struct Camera2D {
    pub position: Vec2,
    pub zoom: f32,
    width: f32,
    height: f32,
}

impl Camera2D {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            position: Vec2::ZERO,
            zoom: 1.0,
            width: width,
            height: height,
        }
    }

    // Combines projection(window size/zoom) and View(camera)
    pub fn view_projection(&self) -> Mat4 {
        let half_w = (self.width / 2.0) / self.zoom;
        let half_h = (self.height / 2.0) / self.zoom;

        let left = -half_w;
        let right = half_w;
        let bottom = -half_h;
        let top = half_h;
        let near = -1.0;
        let far = 1.0;

        // Standard right-handed OpenGL orthographic projection matrix (NDC -1.0 to 1.0)
        let projection = Mat4::from_cols_array(&[
            2.0 / (right - left),
            0.0,
            0.0,
            0.0,
            0.0,
            2.0 / (top - bottom),
            0.0,
            0.0,
            0.0,
            0.0,
            -2.0 / (far - near),
            0.0,
            -(right + left) / (right - left),
            -(top + bottom) / (top - bottom),
            -(far + near) / (far - near),
            1.0,
        ]);

        // Moving the camera right shifts the world left (inverse translation)
        let view = Mat4::from_translation(Vec3::new(-self.position.x, -self.position.y, 0.0));

        projection * view
    }

    pub fn move_by(&mut self, direction: Vec2, speed: f32, dt: f32) {
        if direction != Vec2::ZERO {
            self.position += direction.normalize() * speed * dt;
        }
    }
}
