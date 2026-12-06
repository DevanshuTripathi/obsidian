use crate::renderer::camera::Camera2D;
use crate::renderer::renderer2d::Renderer2D;
use crate::renderer::texture::Texture;
use crate::scene::SceneCommand;
use crate::{input::Input, scene::Scene};
use sdl2::event::Event;
use std::time::{Duration, Instant};

// Game context containing inputs from SDL2 and camera
pub struct Context {
    pub input: Input,
    pub camera: Camera2D,
    is_running: bool,
}

impl Context {
    pub fn quit(&mut self) {
        self.is_running = false;
    }

    // Wrapper for loading texture(images)
    pub fn load_texture(&self, path: &str) -> Result<Texture, String> {
        Texture::from_file(path)
    }
}

// ------ Not Used Anymore ------
// Every game built with this engine implements this trait
// pub trait Game {
//     fn init(ctx: &mut Context) -> Self;
//     fn update(&mut self, ctx: &mut Context, dt: f32);
//     fn render(&mut self, renderer: &mut Renderer2D);
//     fn fixed_update(&mut self, _ctx: &mut Context, _fixed_dt: f32) {}
// }

pub struct Engine {
    title: String,
    width: u32,
    height: u32,
    fixed_dt: f32,
}

impl Engine {
    // Create Game window
    pub fn new(title: &str, width: u32, height: u32) -> Self {
        Self {
            title: title.to_string(),
            width,
            height,
            fixed_dt: 1.0 / 60.0,
        }
    }

    // Set FPS for Physics calculations
    pub fn with_physics_hz(mut self, hz: u32) -> Self {
        self.fixed_dt = 1.0 / hz as f32;
        self
    }

    // Runs the scene/game
    // accepts a SceneStruct::new function to initialize the scene/game
    pub fn run_scene<F>(self, init_scene: F)
    where
        F: FnOnce(&mut Context) -> Box<dyn Scene>,
    {
        let sdl_context = sdl2::init().expect("SDL: Failed on init");
        let video_subsystem = sdl_context.video().unwrap();

        let gl_attr = video_subsystem.gl_attr();
        gl_attr.set_context_profile(sdl2::video::GLProfile::Core);
        gl_attr.set_context_version(3, 3);

        let window = video_subsystem
            .window(&self.title, self.width, self.height)
            .opengl()
            .build()
            .expect("SDL: Failed to create window");

        let _ctx = window.gl_create_context().unwrap();
        gl::load_with(|s| video_subsystem.gl_get_proc_address(s) as *const _);

        unsafe {
            gl::Viewport(0, 0, self.width as i32, self.height as i32);
            gl::Enable(gl::BLEND);
            gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);
        }

        let mut renderer = Renderer2D::new().expect("Failed to initialize Renderer2D");
        let mut ctx = Context {
            input: Input::new(),
            camera: Camera2D::new(self.width as f32, self.height as f32),
            is_running: true,
        };

        let mut current_scene = init_scene(&mut ctx);
        current_scene.on_enter(&mut ctx);

        // Event Pump for capturing key press events
        let mut event_pump = sdl_context.event_pump().unwrap();
        let mut last_frame = Instant::now();
        let mut accumulator: f32 = 0.0;

        while ctx.is_running {
            let now = Instant::now();
            let dt = (now - last_frame).as_secs_f32();
            last_frame = now;

            ctx.input.begin_frame();
            for event in event_pump.poll_iter() {
                match event {
                    Event::Quit { .. } => ctx.quit(),
                    Event::KeyDown {
                        keycode: Some(key),
                        repeat,
                        ..
                    } => ctx.input.on_key_down(key, repeat),
                    Event::KeyUp {
                        keycode: Some(key), ..
                    } => ctx.input.on_key_up(key),
                    _ => {}
                }
            }

            accumulator += dt.min(0.25);
            while accumulator >= self.fixed_dt {
                current_scene.fixed_update(&mut ctx, self.fixed_dt);
                accumulator -= self.fixed_dt;
            }

            // Handle scene transitions
            match current_scene.update(&mut ctx, dt) {
                SceneCommand::None => {}
                SceneCommand::Switch(mut next_scene) => {
                    next_scene.on_enter(&mut ctx);
                    current_scene = next_scene;
                }
                SceneCommand::Quit => ctx.quit(),
            }

            renderer.begin_frame(&ctx.camera);
            current_scene.render(&mut renderer);

            window.gl_swap_window();
            std::thread::sleep(Duration::from_millis(16));
        }
    }
}