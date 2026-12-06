use crate::{engine::Context, renderer::renderer2d::Renderer2D};

pub enum SceneCommand {
    None, 
    Switch(Box<dyn Scene>),
    Quit,
}

pub trait Scene {
    fn on_enter(&mut self, _ctx: &mut Context) {}
    fn fixed_update(&mut self, _ctx: &mut Context, _fixed_dt: f32) {}
    fn update(&mut self, ctx: &mut Context, dt: f32) -> SceneCommand;
    fn render(&mut self, renderer: &mut Renderer2D);
}