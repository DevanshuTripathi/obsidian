use obsidian::{physics::step_entities, prelude::*};

struct SandboxGame {
    entities: Vec<Entity>,
    elapsed: f32,
}

impl Game for SandboxGame {
    fn init(ctx: &mut Context) -> Self {
        let car = Entity::new(Transform::new(0.0, 0.0))
            .with_sprite(
                ctx.load_texture("assets/car-nobg.png").unwrap(),
                Vec2::new(200.0, 200.0),
                Color::WHITE,
            )
            .with_dynamic_body(0.3)
            .with_default_collider(false);

        let floor = Entity::new(Transform::new(0.0, -300.0))
            .with_rect(Vec2::new(500.0, 10.0), Color::RED)
            .with_static_body(0.0)
            .with_default_collider(false);
            
        let wall_right = Entity::new(Transform::new(300.0, 0.0))
            .with_rect(Vec2::new(10.0, 500.0), Color::RED)
            .with_static_body(0.0)
            .with_default_collider(false);

        let wall_left = Entity::new(Transform::new(-300.0, 0.0))
            .with_rect(Vec2::new(10.0, 500.0), Color::RED)
            .with_static_body(0.0)
            .with_default_collider(false);

        let roof = Entity::new(Transform::new(0.0, 300.0))
            .with_rect(Vec2::new(500.0, 10.0), Color::RED)
            .with_static_body(0.0)
            .with_default_collider(false);

        Self {
            entities: vec![car, floor, wall_left, wall_right, roof],
            elapsed: 0.0,
        }
    }

    fn fixed_update(&mut self, _ctx: &mut Context, fixed_dt: f32) {
        step_entities(&mut self.entities, Vec2::new(0.0, -500.0), fixed_dt);
    }

    fn update(&mut self, ctx: &mut Context, dt: f32) {
        self.elapsed += dt;

        if ctx.input.is_key_just_pressed(Keycode::Escape) {
            ctx.quit();
        }

        // Player movement in `update`
        if ctx.input.is_key_down(Keycode::D) {
            self.entities[0].inc_velocity_x(50.0);
        }
        if ctx.input.is_key_down(Keycode::A) {
            self.entities[0].inc_velocity_x(-50.0);
        }
        if ctx.input.is_key_down(Keycode::S) {
            self.entities[0].inc_velocity_y(-50.0);
        }

        if ctx.input.is_key_just_pressed(Keycode::Space) {
            self.entities[0].set_velocity_y(450.0);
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
    }

    fn render(&mut self, renderer: &mut Renderer2D) {
        renderer.clear(Color::rgb(0.15, 0.2, 0.25));
        // renderer.draw_rect(&self.rect_transform, Vec2::new(50.0, 50.0), Color::RED);

        for ent in &self.entities {
            ent.render(renderer);
        }

        // self.car_ent.render(renderer);
        // self.floor_ent.render(renderer);

        // renderer.draw_sprite(
        //     &self.car_tex,
        //     &self.car_transform,
        //     Vec2::new(128.0, 128.0),
        //     Color::WHITE,
        // );

        // renderer.draw_circle(self.circle_pos, 50.0, Color::GREEN);
    }
}

fn main() {
    Engine::new("Hello Obsidian", 960, 640).run::<SandboxGame>();
}
