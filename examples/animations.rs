use obsidian::prelude::*;

struct MainMenu {
    play_button: Entity,
}

impl MainMenu {
    pub fn new() -> Self {
        let play_button = Entity::new(Transform::new(0.0, 0.0))
            .with_rect(Vec2::new(100.0, 50.0), Color::WHITE)
            .with_static_body(0.0);
        Self {
            play_button: play_button,
        }
    }
}

impl Scene for MainMenu {
    fn update(&mut self, ctx: &mut Context, _dt: f32) -> SceneCommand {
        if ctx.input.is_key_just_pressed(Keycode::Return) {
            return SceneCommand::Switch(Box::new(Level2::new(ctx)));
        }
        if ctx.input.is_key_just_pressed(Keycode::Escape) {
            return SceneCommand::Quit;
        }
        SceneCommand::None
    }

    fn render(&mut self, renderer: &mut Renderer2D) {
        renderer.clear(Color::rgb(0.1, 0.1, 0.15));
        self.play_button.render(renderer);
    }
}

struct Level2 {
    world: World,
}

impl Level2 {
    fn new(ctx: &mut Context) -> Self {
        let mut world = World::new();

        let car_tex = ctx.load_texture("assets/stick-sprite.png").unwrap();

        let brick_tex = ctx.load_texture("assets/brick.png").unwrap();

        let sheet = SpriteSheet::new(car_tex.clone(), 3, 3);

        let _map = TileMap::new(100.0)
            .with_origin(Vec2::new(0.0, 0.0))
            .register('P', move |pos, size| {
                Entity::new(Transform::new(pos.x, pos.y))
                    .with_animated_sprite(sheet.clone(), Vec2::new(size, size), Color::WHITE)
                    .with_animation("idle", AnimationClip::new(vec![0, 1], 0.5, true))
                    .with_animation("run", AnimationClip::new(vec![4, 5], 0.5, true))
                    .with_animation("jump", AnimationClip::new(vec![0, 3, 2, 3], 0.25, false))
                    .with_dynamic_body(0.0)
                    .with_default_collider(false)
                    .with_tag("player")
            })
            .register('=', move |pos, size| {
                Entity::new(Transform::new(pos.x, pos.y))
                    .with_sprite(brick_tex.clone(), Vec2::new(size, size), Color::WHITE)
                    .with_static_body(0.0)
                    .with_default_collider(false)
                    .with_tag("boundary")
            })
            .load_file(&mut world, "assets/levels/level2.txt");

        Self { world: world }
    }
}

impl Scene for Level2 {
    fn fixed_update(&mut self, _ctx: &mut Context, fixed_dt: f32) {
        self.world.step(Vec2::new(0.0, -500.0), fixed_dt);
    }

    fn update(&mut self, ctx: &mut Context, dt: f32) -> SceneCommand {
        self.world.update(dt);

        let Some(car) = self.world.find_by_tag("player") else {
            panic!("Cannot find name player")
        };
        if ctx.input.is_key_down(Keycode::D) {
            self.world[car].move_x_by(5.0);
        }
        if ctx.input.is_key_down(Keycode::A) {
            self.world[car].move_x_by(-5.0);
        }
        if ctx.input.is_key_just_pressed(Keycode::Space) {
            if let Some(body) = &mut self.world[car].body {
                if body.is_grounded {
                    body.velocity.y += 350.0;
                    body.is_grounded = false;
                }
            }
        }

        if let Some(body) = &self.world[car].body {
            let grounded = body.is_grounded;

            if ctx.input.is_key_down(Keycode::D) {
                self.world[car].set_flip_x(false);
            } else if ctx.input.is_key_down(Keycode::A) {
                self.world[car].set_flip_x(true);
            }

            if !grounded {
                self.world[car].play_animation("jump");
            } else if ctx.input.is_key_down(Keycode::D) || ctx.input.is_key_down(Keycode::A) {
                self.world[car].play_animation("run");
            } else {
                self.world[car].play_animation("idle");
            }
        }

        ctx.camera.position = self.world[car].transform.position;

        SceneCommand::None
    }

    fn render(&mut self, renderer: &mut Renderer2D) {
        renderer.clear(Color::rgb(0.15, 0.2, 0.25));
        self.world.render(renderer);
    }
}

fn main() {
    Engine::new("Basic Level Game", 960, 640).run_scene(|_ctx| Box::new(MainMenu::new()));
}
