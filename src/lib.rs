pub mod engine;
pub mod input;
pub mod renderer;

/// Convenient re-exports so users only need `use your_engine::prelude::*;`
pub mod prelude {
    pub use crate::engine::{Context, Engine, Game};
    pub use crate::input::Input;
    pub use crate::renderer::camera::{Camera2D, Transform};
    pub use crate::renderer::renderer2d::{Color, Renderer2D};
    pub use crate::renderer::texture::Texture;
    pub use glam::Vec2;
    pub use sdl2::keyboard::Keycode;
}