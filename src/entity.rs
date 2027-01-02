use glam::Vec2;

use crate::{
    animation::{AnimationClip, Animator, SpriteSheet},
    physics::{Collider, ColliderShape, RigidBody},
    renderer::{
        camera::Transform,
        renderer2d::{Color, Renderer2D},
        texture::{Texture, TextureRegion},
    },
};

// Sprite struct for loading image textures
#[derive(Debug)]
pub struct Sprite {
    tex: Texture,
    size: Vec2,
    tint: Color,
    region: Option<TextureRegion>,
}

impl Sprite {
    pub fn new(tex: Texture, size: Vec2, tint: Color) -> Self {
        Self {
            tex,
            size,
            tint,
            region: None,
        }
    }

    pub fn with_region(mut self, region: TextureRegion) -> Self {
        self.region = Some(region);
        self
    }
}

#[derive(Debug)]
pub struct AnimatedSprite {
    pub sheet: SpriteSheet,
    pub animator: Animator,
    pub size: Vec2,
    pub tint: Color,
}

impl AnimatedSprite {
    pub fn new(sheet: SpriteSheet, animator: Animator, size: Vec2, tint: Color) -> Self {
        Self {
            sheet,
            animator,
            size,
            tint,
        }
    }
}

#[derive(Debug)]
pub struct Rect {
    size: Vec2,
    color: Color,
}

impl Rect {
    pub fn new(size: Vec2, color: Color) -> Self {
        Self { size, color }
    }
}

#[derive(Debug)]
pub struct Circle {
    radius: f32,
    color: Color,
}

impl Circle {
    pub fn new(radius: f32, color: Color) -> Self {
        Self { radius, color }
    }
}

// Visual Struct for configuring basic rectangle, basic circle or a sprite
#[derive(Debug)]
pub enum Visual {
    Sprite(Sprite),
    AnimatedSprite(AnimatedSprite),
    Rect(Rect),
    Circle(Circle),
    None,
}

// Entity struct
#[derive(Debug)]
pub struct Entity {
    pub transform: Transform,       // Position of the entity
    visual: Visual,                 // Visually a rectangle, circle, sprite
    pub body: Option<RigidBody>,    // Rigid Body with actual physics(collisions, gravity)
    pub collider: Option<Collider>, // Enables Collisions
    pub tag: String,                // Tag for easy access for the API
}

impl Entity {
    // ----- Init Method -----
    pub fn new(transform: Transform) -> Self {
        Self {
            transform: transform,
            visual: Visual::None,
            body: None,
            collider: None,
            tag: String::new(),
        }
    }

    // ----- Builder Methods -----

    // ----- Visual builders -----

    pub fn with_sprite(mut self, tex: Texture, size: Vec2, tint: Color) -> Self {
        self.visual = Visual::Sprite(Sprite::new(tex, size, tint));
        self
    }

    pub fn with_sprite_region(
        mut self,
        tex: Texture,
        size: Vec2,
        tint: Color,
        region: TextureRegion,
    ) -> Self {
        self.visual = Visual::Sprite(Sprite::new(tex, size, tint).with_region(region));
        self
    }

    pub fn with_animated_sprite(mut self, sheet: SpriteSheet, size: Vec2, tint: Color) -> Self {
        self.visual =
            Visual::AnimatedSprite(AnimatedSprite::new(sheet, Animator::new(), size, tint));
        self
    }

    pub fn with_animation(mut self, name: &str, clip: AnimationClip) -> Self {
        match &mut self.visual {
            Visual::AnimatedSprite(a) => {
                a.animator.add_clip(name, clip);
            }
            _ => panic!("Visual of the Entity is not an AnimatedSprite"),
        }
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

    // ----- Rigid Body Builders -----

    // No Longer used
    pub fn with_rigidbody(mut self, gravity_scale: f32, elasticity: f32, is_static: bool) -> Self {
        self.body = Some(RigidBody::new(gravity_scale, elasticity, is_static));
        self
    }

    // Creates Rigid body which can move
    pub fn with_dynamic_body(mut self, elasticity: f32) -> Self {
        self.body = Some(RigidBody::new(1.0, elasticity, false));
        self
    }

    // Creates immovable rigid body
    pub fn with_static_body(mut self, elasticity: f32) -> Self {
        self.body = Some(RigidBody::new(0.0, elasticity, true));
        self
    }

    // ----- Collider Builders -----

    // enables collisions
    pub fn with_default_collider(mut self, is_trigger: bool) -> Self {
        let shape = match &self.visual {
            Visual::Sprite(s) => Some(ColliderShape::Box {
                half_extents: s.size * 0.5,
            }),
            Visual::AnimatedSprite(a) => Some(ColliderShape::Box {
                half_extents: a.size * 0.5,
            }),
            Visual::Rect(r) => Some(ColliderShape::Box {
                half_extents: r.size * 0.5,
            }),
            Visual::Circle(c) => Some(ColliderShape::Circle { radius: c.radius }),
            Visual::None => None,
        };

        if let Some(shape) = shape {
            self.collider = Some(Collider::new(Vec2::ZERO, shape, is_trigger))
        }
        self
    }

    pub fn with_box_collider(mut self, size: Vec2, offset: Vec2, is_trigger: bool) -> Self {
        self.collider = Some(Collider::new(
            offset,
            ColliderShape::Box {
                half_extents: size * 0.5,
            },
            is_trigger,
        ));
        self
    }

    pub fn with_circle_collider(mut self, radius: f32, offset: Vec2, is_trigger: bool) -> Self {
        self.collider = Some(Collider::new(
            offset,
            ColliderShape::Circle { radius },
            is_trigger,
        ));
        self
    }

    // ----- Tag Builders -----

    pub fn with_tag(mut self, tag: &str) -> Self {
        self.tag = tag.to_string();
        self
    }

    pub fn has_tag(&self, tag: &str) -> bool {
        self.tag == tag
    }

    // ----- Applicable methods -----

    // set velocity in a specific direction
    pub fn set_velocity(&mut self, velocity: Vec2) {
        if let Some(body) = &mut self.body {
            body.velocity = velocity;
        }
    }

    pub fn set_velocity_x(&mut self, velocity_x: f32) {
        if let Some(body) = &mut self.body {
            body.velocity.x = velocity_x;
        }
    }

    pub fn inc_velocity_x(&mut self, velocity_x: f32) {
        if let Some(body) = &mut self.body {
            body.velocity.x += velocity_x;
        }
    }

    pub fn set_velocity_y(&mut self, velocity_y: f32) {
        if let Some(body) = &mut self.body {
            body.velocity.y = velocity_y;
        }
    }

    pub fn inc_velocity_y(&mut self, velocity_y: f32) {
        if let Some(body) = &mut self.body {
            body.velocity.y += velocity_y;
        }
    }

    pub fn apply_force(&mut self, force: Vec2) {
        if let Some(body) = &mut self.body {
            body.acceleration += force;
        }
    }

    // Move the entity

    pub fn move_x_by(&mut self, x_shift: f32) {
        self.transform.position.x += x_shift;
    }

    pub fn move_y_by(&mut self, y_shift: f32) {
        self.transform.position.y += y_shift;
    }

    // Fixed update for physics calculations
    pub fn fixed_update(&mut self, gravity: Vec2, dt: f32) {
        if let Some(body) = &mut self.body {
            body.step(&mut self.transform, gravity, dt);
        }
    }

    // Draw the Entity on the screen
    pub fn render(&self, renderer: &mut Renderer2D) {
        match &self.visual {
            Visual::Sprite(sprite) => {
                if let Some(region) = sprite.region {
                    let uv_rect = region.uv_rect(sprite.tex.width, sprite.tex.height);

                    renderer.draw_sprite_region(
                        &sprite.tex,
                        &self.transform,
                        sprite.size,
                        sprite.tint,
                        uv_rect,
                        false,
                    );
                } else {
                    renderer.draw_sprite(&sprite.tex, &self.transform, sprite.size, sprite.tint)
                };
            }
            Visual::AnimatedSprite(animated_sprite) => {
                let frame = animated_sprite.animator.current_frame();
                renderer.draw_sprite_region(
                    &animated_sprite.sheet.texture,
                    &self.transform,
                    animated_sprite.size,
                    animated_sprite.tint,
                    animated_sprite.sheet.uv_rect(frame),
                    animated_sprite.animator.flip_x,
                );
            }
            Visual::Circle(circle) => {
                renderer.draw_circle(self.transform.position, circle.radius, circle.color)
            }
            Visual::Rect(rect) => renderer.draw_rect(&self.transform, rect.size, rect.color),
            Visual::None => (),
        }
    }

    // Checks Collisions between two Entities
    pub fn collides(&mut self, other: &mut Entity) -> bool {
        let (Some(col_a), Some(col_b)) = (&self.collider, &other.collider) else {
            return false;
        };
        let Some(collision) =
            col_a.check_overlap(self.transform.position, other.transform.position, col_b)
        else {
            return false;
        };

        if col_a.is_trigger || col_b.is_trigger {
            return true;
        }

        let (Some(body_a), Some(body_b)) = (&mut self.body, &mut other.body) else {
            return true;
        };

        if body_a.is_static && body_b.is_static {
            return true;
        }

        if body_b.is_static {
            self.transform.position += collision.normal * collision.penetration;
            if collision.normal.y > 0.5 {
                body_a.is_grounded = true;
            }
        } else if body_a.is_static {
            other.transform.position -= collision.normal * collision.penetration;
            if collision.normal.y < -0.5 {
                body_b.is_grounded = true;
            }
        } else {
            self.transform.position += collision.normal * collision.penetration * 0.5;
            other.transform.position -= collision.normal * collision.penetration * 0.5;
            if collision.normal.y > 0.5 {
                body_a.is_grounded = true;
            } else if collision.normal.y < -0.5 {
                body_b.is_grounded = true;
            }
        }

        let relative_vel = body_a.velocity - body_b.velocity;
        let vel_along_normal = relative_vel.dot(collision.normal);

        if vel_along_normal > 0.0 {
            return true;
        }

        let e = body_a.elasticity.max(body_b.elasticity);

        if body_b.is_static {
            body_a.velocity -= (1.0 + e) * vel_along_normal * collision.normal;
        } else if body_a.is_static {
            body_b.velocity += (1.0 + e) * vel_along_normal * collision.normal;
        } else {
            let impulse = (1.0 + e) * vel_along_normal * 0.5 * collision.normal;
            body_a.velocity -= impulse;
            body_b.velocity += impulse;
        }

        true
    }

    // ----- Animation methods -----

    pub fn play_animation(&mut self, name: &str) {
        match &mut self.visual {
            Visual::AnimatedSprite(a) => {
                a.animator.play(name);
            }
            _ => panic!("Visual of the Entity is not an AnimatedSprite"),
        }
    }

    pub fn set_flip_x(&mut self, flip: bool) {
        match &mut self.visual {
            Visual::AnimatedSprite(a) => {
                a.animator.flip_x = flip;
            }
            _ => panic!("Visual of the Entity is not an AnimatedSprite"),
        }
    }

    pub fn update(&mut self, dt: f32) {
        if let Visual::AnimatedSprite(a) = &mut self.visual {
            a.animator.update(dt);
        }
    }

    pub fn is_animation_finished(&self) -> bool {
        if let Visual::AnimatedSprite(a) = &self.visual {
            return a.animator.is_finished();
        }
        false
    }

    pub fn current_animation(&self) -> Option<&str> {
        if let Visual::AnimatedSprite(a) = &self.visual {
            return Some(a.animator.current.as_str());
        }
        None
    }

    pub fn restart_animation(&mut self, name: &str) {
        match &mut self.visual {
            Visual::AnimatedSprite(a) => {
                a.animator.restart(name);
            }
            _ => panic!("Visual of the Entity is not an AnimatedSprite"),
        }
    }
}
