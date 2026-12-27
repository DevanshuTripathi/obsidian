use glam::Vec2;

use crate::{entity::Entity, renderer::camera::Transform};

// Rigid Body struct
#[derive(Debug)]
pub struct RigidBody {
    pub velocity: Vec2,     // Velocity vector in 2D
    pub acceleration: Vec2, // Acceleration vector in 2D
    pub gravity_scale: f32, // Gravity Scale (How well does the gravity affect this body)
    pub elasticity: f32,    // Elasticity of the body for collisions
    pub is_static: bool,    // Static Bodies Cannot move
    pub is_grounded: bool,  // Check if body is on the ground
}

impl RigidBody {
    pub fn new(gravity_scale: f32, elasticity: f32, is_static: bool) -> Self {
        Self {
            velocity: Vec2::ZERO,
            acceleration: Vec2::ZERO,
            gravity_scale: gravity_scale,
            elasticity: elasticity,
            is_static: is_static,
            is_grounded: false,
        }
    }

    // Step function for updating velocity and position depending on gravity, acceleration
    pub fn step(&mut self, transform: &mut Transform, gravity: Vec2, dt: f32) {
        if self.is_static {
            return;
        }
        self.velocity += (self.acceleration + gravity * self.gravity_scale) * dt;
        transform.position += self.velocity * dt;
        self.acceleration = Vec2::ZERO;
    }
}

#[derive(Debug)]
pub enum ColliderShape {
    Box { half_extents: Vec2 },
    Circle { radius: f32 },
}

// Collision struct
pub struct Collision {
    pub normal: Vec2,     // Normal to the surface of collision
    pub penetration: f32, // How DEEP is an Entity INSIDE another Entity
}

#[derive(Debug)]
pub struct Collider {
    pub offset: Vec2,         // Offset from the visual entity
    pub shape: ColliderShape, // Shape of the collider
    pub is_trigger: bool,
}

impl Collider {
    pub fn new(offset: Vec2, shape: ColliderShape, is_trigger: bool) -> Self {
        Self {
            offset: offset,
            shape: shape,
            is_trigger: is_trigger,
        }
    }

    // Checks collision between two entities
    pub fn check_overlap(&self, pos_a: Vec2, pos_b: Vec2, other: &Collider) -> Option<Collision> {
        let center_a = pos_a + self.offset;
        let center_b = pos_b + other.offset;

        match (&self.shape, &other.shape) {
            (
                ColliderShape::Box {
                    half_extents: half_a,
                },
                ColliderShape::Box {
                    half_extents: half_b,
                },
            ) => {
                let dist = (center_a - center_b).abs();
                let overlap = (*half_a + *half_b) - dist;
                if overlap.x >= 0.0 && overlap.y >= 0.0 {
                    if overlap.x < overlap.y {
                        if center_a.x < center_b.x {
                            return Some(Collision {
                                normal: Vec2::new(-1.0, 0.0),
                                penetration: overlap.x,
                            });
                        } else {
                            return Some(Collision {
                                normal: Vec2::new(1.0, 0.0),
                                penetration: overlap.x,
                            });
                        }
                    } else {
                        if center_a.y < center_b.y {
                            return Some(Collision {
                                normal: Vec2::new(0.0, -1.0),
                                penetration: overlap.y,
                            });
                        } else {
                            return Some(Collision {
                                normal: Vec2::new(0.0, 1.0),
                                penetration: overlap.y,
                            });
                        }
                    }
                }

                None
            }
            (ColliderShape::Circle { radius: rad_a }, ColliderShape::Circle { radius: rad_b }) => {
                let dist_sq = center_a.distance_squared(center_b);
                let rad_sum = rad_a + rad_b;
                if dist_sq <= rad_sum * rad_sum {
                    return Some(Collision {
                        normal: (center_a - center_b).normalize_or_zero(),
                        penetration: rad_sum - center_a.distance(center_b),
                    });
                }

                None
            }
            (ColliderShape::Box { half_extents }, ColliderShape::Circle { radius }) => {
                box_circle_overlap(center_a, *half_extents, center_b, *radius, true)
            }
            (ColliderShape::Circle { radius }, ColliderShape::Box { half_extents }) => {
                box_circle_overlap(center_b, *half_extents, center_a, *radius, false)
            }
        }
    }
}

// Finds the closest point on the box to the circle's center and checks distance
fn box_circle_overlap(
    box_center: Vec2,
    half_extents: Vec2,
    circle_center: Vec2,
    radius: f32,
    negate: bool,
) -> Option<Collision> {
    let min = box_center - half_extents;
    let max = box_center + half_extents;
    let closest_point = circle_center.clamp(min, max);
    let sign = if negate { -1.0 } else { 1.0 };

    let diff = circle_center - closest_point;
    let dist_sq = diff.length_squared();

    // Circle center is outside the box
    if dist_sq > 0.0 {
        if dist_sq <= radius * radius {
            let dist = dist_sq.sqrt();
            return Some(Collision {
                normal: (diff / dist) * sign,
                penetration: radius - dist,
            });
        }
        return None;
    }

    // Edge case: circle center penetrated inside the box — push out via nearest face
    let dx_min = (circle_center.x - min.x).abs();
    let dx_max = (max.x - circle_center.x).abs();
    let dy_min = (circle_center.y - min.y).abs();
    let dy_max = (max.y - circle_center.y).abs();

    let min_x = dx_min.min(dx_max);
    let min_y = dy_min.min(dy_max);

    if min_x < min_y {
        let n = if dx_min < dx_max {
            Vec2::NEG_X
        } else {
            Vec2::X
        };
        Some(Collision {
            normal: n * sign,
            penetration: min_x + radius,
        })
    } else {
        let n = if dy_min < dy_max {
            Vec2::NEG_Y
        } else {
            Vec2::Y
        };
        Some(Collision {
            normal: n * sign,
            penetration: min_y + radius,
        })
    }
}

pub fn step_entities(entities: &mut [&mut Entity], gravity: Vec2, dt: f32) {
    for ent in entities.iter_mut() {
        ent.fixed_update(gravity, dt);
    }

    for i in 0..entities.len() {
        let (left, right) = entities.split_at_mut(i + 1);
        let ent_a = &mut left[i];
        for ent_b in right.iter_mut() {
            ent_a.collides(ent_b);
        }
    }
}
