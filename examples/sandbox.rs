use obsidian::prelude::*;

struct SandboxGame {
    world: World,
}

impl SandboxGame {
    fn new(ctx: &mut Context) -> Self {
        let mut world = World::new();
        let _car = world.spawn(
            Entity::new(Transform::new(0.0, 0.0))
                .with_sprite(
                    ctx.load_texture("assets/car-nobg-close.png").unwrap(),
                    Vec2::new(200.0, 200.0),
                    Color::WHITE,
                )
                .with_dynamic_body(0.3)
                .with_default_collider(false)
                .with_tag("car"),
        );

        let _floor = world.spawn(
            Entity::new(Transform::new(0.0, -300.0))
                .with_rect(Vec2::new(500.0, 10.0), Color::RED)
                .with_static_body(0.0)
                .with_default_collider(false),
        );

        let _wall_right = world.spawn(
            Entity::new(Transform::new(300.0, 0.0))
                .with_rect(Vec2::new(10.0, 500.0), Color::RED)
                .with_static_body(0.0)
                .with_default_collider(false),
        );

        let _wall_left = world.spawn(
            Entity::new(Transform::new(-300.0, 0.0))
                .with_rect(Vec2::new(10.0, 500.0), Color::RED)
                .with_static_body(0.0)
                .with_default_collider(false),
        );

        let _roof = world.spawn(
            Entity::new(Transform::new(0.0, 300.0))
                .with_rect(Vec2::new(500.0, 10.0), Color::RED)
                .with_static_body(0.0)
                .with_default_collider(false),
        );
        Self { world: world }
    }
}

impl Scene for SandboxGame {
    fn fixed_update(&mut self, _ctx: &mut Context, fixed_dt: f32) {
        self.world.step(Vec2::new(0.0, -500.0), fixed_dt);
    }

    fn update(&mut self, ctx: &mut Context, dt: f32) -> SceneCommand{
        if ctx.input.is_key_just_pressed(Keycode::Escape) {
            ctx.quit();
        }

        let Some(car) = self.world.find_by_tag("car")
        else {
            panic!("Cannot find car tag");
        };

        if ctx.input.is_key_down(Keycode::D) {
            self.world[car].inc_velocity_x(50.0);
        }
        if ctx.input.is_key_down(Keycode::A) {
            self.world[car].inc_velocity_x(-50.0);
        }
        if ctx.input.is_key_down(Keycode::S) {
            self.world[car].inc_velocity_y(-50.0);
        }

        if ctx.input.is_key_just_pressed(Keycode::Space) {
            self.world[car].set_velocity_y(450.0);
        }

        if ctx.input.is_key_down(Keycode::E) {
            self.world[car].apply_force(Vec2::new(500.0, 0.0));
        }

        // Camera movement in `update`
        let mut cam_dir = Vec2::ZERO;
        if ctx.input.is_key_down(Keycode::Right) {
            cam_dir.x += 1.0;
        }
        if ctx.input.is_key_down(Keycode::Left) {
            cam_dir.x -= 1.0;
        }
        if ctx.input.is_key_down(Keycode::Up) {
            cam_dir.y += 1.0;
        }
        if ctx.input.is_key_down(Keycode::Down) {
            cam_dir.y -= 1.0;
        }
        ctx.camera.move_by(cam_dir, 400.0, dt);

        SceneCommand::None
    }

    fn render(&mut self, renderer: &mut Renderer2D) {
        renderer.clear(Color::rgb(0.15, 0.2, 0.25));
        self.world.render(renderer);
    }
}

fn main() {
    Engine::new("Hello Obsidian", 960, 640).run_scene(|ctx| Box::new(SandboxGame::new(ctx)));
}
