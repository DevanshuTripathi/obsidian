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
        // let _car = world.spawn(
        //     Entity::new(Transform::new(-100.0, 0.0))
        //         .with_sprite(
        //             ctx.load_texture("assets/car-nobg.png").unwrap(),
        //             Vec2::new(100.0, 200.0),
        //             Color::BLUE,
        //         )
        //         .with_default_collider(false)
        //         .with_dynamic_body(0.3)
        //         .with_tag("car"),
        // );

        let car_tex = ctx.load_texture("assets/car-nobg-open.png").unwrap();

        let brick_tex = ctx.load_texture("assets/brick.png").unwrap();

        let _map = TileMap::new(100.0)
            .with_origin(Vec2::new(0.0, 0.0))
            .register('P', move |pos, size| {
                Entity::new(Transform::new(pos.x, pos.y))
                    .with_sprite(
                        car_tex.clone(),
                        Vec2::new(size, size),
                        Color::WHITE,
                    )
                    .with_dynamic_body(0.0)
                    .with_default_collider(false)
                    .with_tag("player")
            })
            // .register('C', |pos, _size| {
            //     Entity::new(Transform::new(pos.x, pos.y))
            //         .with_circle(25.0, Color::GREEN)
            //         .with_default_collider(true)
            //         .with_static_body(0.0)
            //         .with_tag("coin")
            // })
            .register('=', move |pos, size| {
                Entity::new(Transform::new(pos.x, pos.y))
                    .with_sprite(brick_tex.clone(), Vec2::new(size, size), Color::WHITE)
                    .with_static_body(0.0)
                    .with_default_collider(false)
                    .with_tag("boundary")
            })
            .load_file(&mut world, "assets/levels/level2.txt");

        // load_ascii_map

        Self { world: world }
    }
}

impl Scene for Level2 {
    fn fixed_update(&mut self, _ctx: &mut Context, fixed_dt: f32) {
        self.world.step(Vec2::new(0.0, -500.0), fixed_dt);
    }

    fn update(&mut self, ctx: &mut Context, _dt: f32) -> SceneCommand {
        let Some(car) = self.world.find_by_tag("player") else {
            panic!("Cannot find name player")
        };
        if ctx.input.is_key_down(Keycode::D) {
            self.world[car].inc_velocity_x(50.0);
        }
        if ctx.input.is_key_down(Keycode::A) {
            self.world[car].inc_velocity_x(-50.0);
        }
        if ctx.input.is_key_just_pressed(Keycode::Space) {
            if let Some(body) = &mut self.world[car].body {
                if body.is_grounded {
                    body.velocity.y += 350.0;
                    body.is_grounded = false;
                }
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
