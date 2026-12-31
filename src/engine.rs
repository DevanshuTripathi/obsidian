use crate::renderer::camera::Camera2D;
use crate::renderer::renderer2d::Renderer2D;
use crate::renderer::texture::Texture;
use crate::scene::SceneCommand;
use crate::{input::Input, scene::Scene};
use sdl2::event::{Event, WindowEvent};
use sdl2::keyboard::Keycode;
use sdl2::video::FullscreenType;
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
    fullscreen: bool,
}

impl Engine {
    // Create Game window
    pub fn new(title: &str, width: u32, height: u32) -> Self {
        Self {
            title: title.to_string(),
            width,
            height,
            fixed_dt: 1.0 / 60.0,
            fullscreen: false,
        }
    }

    // Set FPS for Physics calculations
    pub fn with_physics_hz(mut self, hz: u32) -> Self {
        self.fixed_dt = 1.0 / hz as f32;
        self
    }

    pub fn with_fullscreen(mut self, enabled: bool) -> Self {
        self.fullscreen = enabled;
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

        let virtual_w = self.width as f32;
        let virtual_h = self.height as f32;

        let mut window_builder = video_subsystem.window(&self.title, self.width, self.height);
        window_builder.opengl().position_centered().resizable();

        if self.fullscreen {
            window_builder.fullscreen_desktop();
        }

        let mut window = window_builder
            .build()
            .expect("Failed to create SDL2 window");

        let _ctx = window.gl_create_context().unwrap();
        gl::load_with(|s| video_subsystem.gl_get_proc_address(s) as *const _);

        let (mut draw_w, mut draw_h) = window.drawable_size();
        let mut viewport = compute_letterbox_viewport(draw_w, draw_h, virtual_w, virtual_h);

        unsafe {
            gl::Viewport(viewport.0, viewport.1, viewport.2, viewport.3);
            gl::Enable(gl::BLEND);
            gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);
        }

        let mut renderer = Renderer2D::new().expect("Failed to initialize Renderer2D");
        let mut ctx = Context {
            input: Input::new(),
            camera: Camera2D::new(virtual_w, virtual_h),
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
                    Event::Window {
                        win_event: WindowEvent::SizeChanged(_, _) | WindowEvent::Resized(_, _),
                        ..
                    } => {
                        let (w, h) = window.drawable_size();
                        draw_w = w;
                        draw_h = h;
                        viewport = compute_letterbox_viewport(draw_w, draw_h, virtual_w, virtual_h);
                    }
                    Event::KeyDown {
                        keycode: Some(Keycode::F11),
                        repeat,
                        ..
                    } => {
                        if !repeat {
                            let next = match window.fullscreen_state() {
                                FullscreenType::Off => FullscreenType::Desktop,
                                _ => FullscreenType::Off,
                            };
                            let _ = window.set_fullscreen(next);

                            let (w, h) = window.drawable_size();
                            draw_w = w;
                            draw_h = h;
                            viewport =
                                compute_letterbox_viewport(draw_w, draw_h, virtual_w, virtual_h);
                        }
                    }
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

            let (vp_x, vp_y, vp_w, vp_h) = viewport;
            if vp_w > 0 && vp_h > 0 {
                unsafe {
                    // 1. Clear entire window to black for letterbox/pillarbox bars
                    gl::Disable(gl::SCISSOR_TEST);
                    gl::Viewport(0, 0, draw_w as i32, draw_h as i32);
                    gl::ClearColor(0.0, 0.0, 0.0, 1.0);
                    gl::Clear(gl::COLOR_BUFFER_BIT);

                    // 2. Restrict viewport + scene clear color to the scaled game area
                    gl::Viewport(vp_x, vp_y, vp_w, vp_h);
                    gl::Scissor(vp_x, vp_y, vp_w, vp_h);
                    gl::Enable(gl::SCISSOR_TEST);
                }

                renderer.begin_frame(&ctx.camera);
                current_scene.render(&mut renderer);

                unsafe {
                    gl::Disable(gl::SCISSOR_TEST);
                }
            }

            window.gl_swap_window();
            std::thread::sleep(Duration::from_millis(16));
        }
    }
}

fn compute_letterbox_viewport(
    draw_w: u32,
    draw_h: u32,
    virtual_w: f32,
    virtual_h: f32,
) -> (i32, i32, i32, i32) {
    // Avoid divide-by-zero when the window is minimized
    if draw_w == 0 || draw_h == 0 {
        return (0, 0, 0, 0);
    }

    let target_aspect = virtual_w / virtual_h;
    let window_aspect = draw_w as f32 / draw_h as f32;

    if window_aspect > target_aspect {
        // Window is wider than game (pillarbox bars on left/right)
        let vp_h = draw_h as i32;
        let vp_w = (draw_h as f32 * target_aspect).round() as i32;
        let vp_x = (draw_w as i32 - vp_w) / 2;
        (vp_x, 0, vp_w, vp_h)
    } else {
        // Window is taller than game (letterbox bars on top/bottom)
        let vp_w = draw_w as i32;
        let vp_h = (draw_w as f32 / target_aspect).round() as i32;
        let vp_y = (draw_h as i32 - vp_h) / 2;
        (0, vp_y, vp_w, vp_h)
    }
}
