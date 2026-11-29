use glam::Vec2;

use crate::renderer::camera::Transform;

pub struct RigidBody {
    pub velocity: Vec2,
    pub acceleration: Vec2,
    pub gravity_scale: f32,
}

impl RigidBody {
    pub fn new(gravity_scale: f32) -> Self {
        Self {
            velocity: Vec2::ZERO,
            acceleration: Vec2::ZERO,
            gravity_scale: gravity_scale,
        }
    }

    pub fn step(&mut self, transform: &mut Transform, gravity: Vec2, dt: f32) {
        self.velocity += (self.acceleration + gravity * self.gravity_scale) * dt;
        transform.position += self.velocity * dt;
        self.acceleration = Vec2::ZERO;
    }
}
