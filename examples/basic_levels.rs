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
            return SceneCommand::Switch(Box::new(Level1::new(ctx)));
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

struct Level1 {
    world: World,
}

impl Level1 {
    pub fn new(ctx: &mut Context) -> Self {
        let mut world = World::new();

        let _coin = world.spawn(
            Entity::new(Transform::new(200.0, -110.0))
                .with_circle(25.0, Color::GREEN)
                .with_circle_collider(0.0, Vec2::new(10.0, 0.0), true)
                .with_static_body(0.0)
                .with_tag("coin"),
        );

        let _car = world.spawn(
            Entity::new(Transform::new(-100.0, 0.0))
                .with_sprite(
                    ctx.load_texture("assets/car-nobg-close.png").unwrap(),
                    Vec2::new(100.0, 200.0),
                    Color::BLUE,
                )
                .with_default_collider(false)
                .with_dynamic_body(0.3)
                .with_tag("car"),
        );

        let _floor = world.spawn(
            Entity::new(Transform::new(-100.0, -210.0))
                .with_rect(Vec2::new(10000.0, 10.0), Color::GREEN)
                .with_default_collider(false)
                .with_static_body(0.0),
        );

        Self {
            world: world,
        }
    }
}

impl Scene for Level1 {
    fn fixed_update(&mut self, _ctx: &mut Context, fixed_dt: f32) {
        let collisions = self.world.step(Vec2::new(0.0, -500.0), fixed_dt);

        for pair in collisions {
            if let Some((_car, coin_id)) = self.world.match_tags(pair, "car", "coin") {
                println!("Coin Collected");
                self.world.despawn(coin_id);
            }
        }
    }

    fn update(&mut self, ctx: &mut Context, _dt: f32) -> SceneCommand {
        let Some(car) = self.world.find_by_tag("car")
        else {
            panic!("Cannot find name car")
        };
        if ctx.input.is_key_down(Keycode::D) {
            self.world[car].inc_velocity_x(50.0);
        }
        if ctx.input.is_key_down(Keycode::A) {
            self.world[car].inc_velocity_x(-50.0);
        }
        if ctx.input.is_key_just_pressed(Keycode::Space) {
            self.world[car].inc_velocity_y(500.0);
        }

        ctx.camera.position.x = self.world[car].transform.position.x + 100.0;

        if self.world[car].transform.position.x > 1000.0 {
            println!("YAYYYY");
        }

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
