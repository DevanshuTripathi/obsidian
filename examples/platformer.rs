use obsidian::prelude::*;

struct Platformer {
    world: World,
    bg_tex: Texture,
    clouds_tex: Texture,
}

impl Platformer {
    fn new(ctx: &mut Context) -> Self {
        let mut world = World::new();

        let player_tex = ctx.load_texture("assets/stick-sprite.png").unwrap();

        let brick_tex = ctx.load_texture("assets/brick.png").unwrap();

        let sheet = SpriteSheet::new(player_tex.clone(), 3, 3);

        let bg_tex = ctx.load_texture("assets/bg.jpeg").unwrap();

        let catto_tex = ctx.load_texture("assets/car-nobg-close.png").unwrap();

        let clouds_tex = ctx
            .load_texture("assets/clouds.png")
            .unwrap()
            .with_repeat(true, true);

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
            .register('C', move |pos, size| {
                Entity::new(Transform::new(pos.x, pos.y))
                    .with_sprite(catto_tex.clone(), Vec2::new(size, size), Color::WHITE)
                    .with_static_body(0.0)
                    .with_default_collider(false)
                    .with_tag("catto")
            })
            .load_file(&mut world, "assets/levels/platformer.txt");

        Self {
            world: world,
            bg_tex,
            clouds_tex,
        }
    }
}

impl Scene for Platformer {
    fn fixed_update(&mut self, ctx: &mut Context, fixed_dt: f32) {
        self.world.step(Vec2::new(0.0, -500.0), fixed_dt);

        self.world.update(fixed_dt);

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
                    body.velocity.y += 500.0;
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
    }

    fn update(&mut self, _ctx: &mut Context, _dt: f32) -> SceneCommand {
        SceneCommand::None
    }

    fn render(&mut self, renderer: &mut Renderer2D) {
        renderer.clear(Color::rgb(0.15, 0.2, 0.25));

        renderer.draw_background(&self.bg_tex, Color::WHITE);
        renderer.draw_parallax_background(
            &self.clouds_tex,
            Color::WHITE,
            Vec2::new(0.25, 0.25),
            Vec2::new(1.0, 1.0),
        );

        self.world.render(renderer);
    }
}

fn main() {
    Engine::new("Platformer", 1920, 1080).run_scene(|ctx| Box::new(Platformer::new(ctx)));
}
