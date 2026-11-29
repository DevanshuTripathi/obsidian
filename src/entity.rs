use glam::Vec2;

use crate::{physics::RigidBody, renderer::{camera::Transform, renderer2d::{Color, Renderer2D}, texture::Texture}};

pub struct Sprite {
    tex: Texture,
    size: Vec2,
    tint: Color,
}

impl Sprite {
    pub fn new(tex: Texture, size: Vec2, tint: Color) -> Self {
        Self {
            tex,
            size,
            tint,
        }
    }
}

pub struct Rect {
    size: Vec2,
    color: Color,
}

impl Rect {
    pub fn new(size: Vec2, color: Color) -> Self {
        Self {
            size,
            color,
        }
    }
}

pub struct Circle {
    radius: f32,
    color: Color,
}

impl Circle {
    pub fn new(radius: f32, color: Color) -> Self {
        Self {
            radius,
            color,
        }
    }
}

pub enum Visual {
    Sprite(Sprite),
    Rect(Rect),
    Circle(Circle),
    None
}

pub struct Entity {
    pub transform: Transform,
    visual: Visual,
    pub body: Option<RigidBody>,
}

impl Entity {
    // Initialization methods
    pub fn new(transform: Transform) -> Self {
        Self {
            transform: transform,
            visual: Visual::None,
            body: None,
        }
    }

    pub fn with_sprite(mut self, tex: Texture, size: Vec2, tint: Color) -> Self {
        self.visual = Visual::Sprite(Sprite::new(tex, size, tint));
        self
    }

    pub fn with_rect(mut self, size: Vec2, color: Color) -> Self {
        self.visual = Visual::Rect(Rect::new(size, color));
        self
    }

    pub fn with_circle(mut self, radius: f32, color: Color) -> Self {
        self.visual = Visual::Circle(Circle::new(radius, color));
        self
    }

    pub fn with_rigidbody(mut self, gravity_scale: f32) -> Self {
        self.body = Some(RigidBody::new(gravity_scale));
        self
    }

    // Applicable methods

    pub fn fixed_update(&mut self, gravity: Vec2, dt: f32) {
        if let Some(body) = &mut self.body {
            body.step(&mut self.transform, gravity, dt);
        }
    }

    pub fn render(&self, renderer: &mut Renderer2D) {
        match &self.visual {
            Visual::Sprite(sprite) => renderer.draw_sprite(&sprite.tex, &self.transform, sprite.size, sprite.tint),
            Visual::Circle(circle) => renderer.draw_circle(self.transform.position, circle.radius, circle.color),
            Visual::Rect(rect) => renderer.draw_rect(&self.transform, rect.size, rect.color),
            Visual::None => (),
        }
    }

}