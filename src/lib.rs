pub mod engine;
pub mod entity;
pub mod input;
pub mod physics;
pub mod renderer;
pub mod scene;
pub mod world;
pub mod tilemap;
pub mod animation;

/// Convenient re-exports so users only need `use your_engine::prelude::*;`
pub mod prelude {
    pub use crate::engine::{Context, Engine};
    pub use crate::entity::Entity;
    pub use crate::input::Input;
    pub use crate::physics::step_entities;
    pub use crate::renderer::camera::{Camera2D, Transform};
    pub use crate::renderer::renderer2d::{Color, Renderer2D};
    pub use crate::renderer::texture::Texture;
    pub use crate::scene::{Scene, SceneCommand};
    pub use crate::world::{EntityId, World};
    pub use crate::animation::{SpriteSheet, AnimationClip};
    pub use crate::tilemap::TileMap;
    pub use glam::Vec2;
    pub use sdl2::keyboard::Keycode;
}
