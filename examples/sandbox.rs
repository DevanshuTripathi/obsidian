use obsidian::prelude::*;

struct SandboxGame {
    car_ent: Entity,
    elapsed: f32,
}

impl Game for SandboxGame {
    fn init(ctx: &mut Context) -> Self {
        Self {
            car_ent: Entity::new(Transform::new(0.0, 0.0))
                .with_sprite(
                    ctx.load_texture("assets/car-nobg.png").unwrap(),
                    Vec2::new(200.0, 200.0),
                    Color::WHITE,
                )
                .with_rigidbody(1.0),
            elapsed: 0.0,
        }
    }

    fn fixed_update(&mut self, _ctx: &mut Context, fixed_dt: f32) {
        self.car_ent.fixed_update(Vec2::new(0.0, -20.0), fixed_dt);
    }

    fn update(&mut self, ctx: &mut Context, dt: f32) {
        self.elapsed += dt;

        if ctx.input.is_key_just_pressed(Keycode::Escape) {
            ctx.quit();
        }

        // Move car with WASD
        let mut dir = Vec2::ZERO;
        if ctx.input.is_key_down(Keycode::D) {
            dir.x += 1.0;
        }
        if ctx.input.is_key_down(Keycode::A) {
            dir.x -= 1.0;
        }
        if ctx.input.is_key_down(Keycode::W) {
            dir.y += 1.0;
        }
        if ctx.input.is_key_down(Keycode::S) {
            dir.y -= 1.0;
        }
        if dir != Vec2::ZERO {
            self.car_ent.transform.position += dir.normalize() * 350.0 * dt;
        }

        // Pan camera with Arrow keys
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

        // // Rotate rect with WASD
        // if ctx.input.is_key_down(Keycode::R) {
        //     self.rect_transform.rotation += 10.0 * dt;
        // }

        // // Animate circle
        // self.circle_pos.y = (self.elapsed * 3.0).sin() * 100.0;
    }

    fn render(&mut self, renderer: &mut Renderer2D) {
        renderer.clear(Color::rgb(0.15, 0.2, 0.25));
        // renderer.draw_rect(&self.rect_transform, Vec2::new(50.0, 50.0), Color::RED);

        self.car_ent.render(renderer);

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
