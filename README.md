# obsidian

**v0.1.0** — A lightweight 2D game engine written in Rust from scratch on top of SDL2 and OpenGL 3.3 Core.

Designed around clean RAII wrappers, modular systems, a generational entity arena, and a fluent builder API.

## Features

- **2D Renderer (`renderer`):** Safe OpenGL 3.3 wrappers with RAII cleanup, orthographic `Camera2D`, global alpha blending, texture caching via `Rc`, solid shapes (`draw_rect`, `draw_circle`), static sprites (`draw_sprite`), sub-rectangle UV sprites with horizontal mirroring (`draw_sprite_region`), screen-locked backgrounds (`draw_background`), and scrolling parallax backdrops (`draw_parallax_background`).
- **Scene Loop (`engine`, `scene`):** SDL2 window and OpenGL context management with separate variable-rate `update` and fixed-timestep `fixed_update` loops, plus scene switching via `SceneCommand`.
- **Generational World (`world`):** Slot-based entity storage with generation-checked `EntityId` handles (prevents stale handle bugs after `despawn`), tag lookups (`find_by_tag`, `find_all_by_tag`, `match_tags`), and pairwise collision detection.
- **Composable Entities (`entity`):** Builder-style setup for transforms, visuals (`Sprite`, `AnimatedSprite`, `Rect`, `Circle`), physics bodies, colliders, and string tags.
- **2D Physics (`physics`):** Gravity scaling, restitution/elasticity, `Box` and `Circle` colliders (including triggers), positional correction, and `is_grounded` tracking.
- **Sprite Animations (`animation`):** Uniform grid `SpriteSheet` slicing (row-major, top-left origin with OpenGL vertical flip handled automatically), looping and one-shot `AnimationClip`s, state-safe `Animator::play`, and `flip_x` mirroring.
- **ASCII Tile Maps (`tilemap`):** Load levels from plain text files with custom character-to-entity builder callbacks.
- **Keyboard Input (`input`):** Frame-accurate key state checks (`is_key_down`, `is_key_just_pressed`).

## Prerequisites

- Rust and Cargo
- SDL2 development libraries installed on your system

## Setup

Add `obsidian` as a dependency in your `Cargo.toml`:

```toml
[dependencies]
obsidian = { path = "../obsidian" }
```

### Fast Texture Loading in Debug Mode

Unoptimized `image` decoding can cause brief hitches when switching scenes during `cargo run`. Add this to your `Cargo.toml` to keep dependency crates fast while your own code stays in debug mode:

```toml
[profile.dev.package."*"]
opt-level = 3
```

## Quick Start

A minimal runnable scene with movement, jumping, gravity, ground collision, and camera tracking—no external image files required:

```rust
use obsidian::prelude::*;

struct GameScene {
    world: World,
}

impl GameScene {
    fn new() -> Self {
        let mut world = World::new();

        // Static ground
        world.spawn(
            Entity::new(Transform::new(0.0, -150.0))
                .with_rect(Vec2::new(600.0, 40.0), Color::rgb(0.3, 0.3, 0.35))
                .with_static_body(0.0)
                .with_default_collider(false)
                .with_tag("ground"),
        );

        // Dynamic player
        world.spawn(
            Entity::new(Transform::new(0.0, 0.0))
                .with_rect(Vec2::new(50.0, 50.0), Color::BLUE)
                .with_dynamic_body(0.0)
                .with_default_collider(false)
                .with_tag("player"),
        );

        Self { world }
    }
}

impl Scene for GameScene {
    fn fixed_update(&mut self, _ctx: &mut Context, fixed_dt: f32) {
        self.world.step(Vec2::new(0.0, -500.0), fixed_dt);
    }

    fn update(&mut self, ctx: &mut Context, dt: f32) -> SceneCommand {
        self.world.update(dt);

        let Some(player) = self.world.find_by_tag("player") else {
            return SceneCommand::None;
        };

        if ctx.input.is_key_down(Keycode::A) {
            self.world[player].set_velocity_x(-200.0);
        } else if ctx.input.is_key_down(Keycode::D) {
            self.world[player].set_velocity_x(200.0);
        } else {
            self.world[player].set_velocity_x(0.0);
        }

        if ctx.input.is_key_just_pressed(Keycode::Space) {
            if let Some(body) = &mut self.world[player].body {
                if body.is_grounded {
                    body.velocity.y = 350.0;
                    body.is_grounded = false;
                }
            }
        }

        if ctx.input.is_key_just_pressed(Keycode::Escape) {
            return SceneCommand::Quit;
        }

        ctx.camera.position = self.world[player].transform.position;
        SceneCommand::None
    }

    fn render(&mut self, renderer: &mut Renderer2D) {
        renderer.clear(Color::rgb(0.12, 0.14, 0.18));
        self.world.render(renderer);
    }
}

fn main() {
    Engine::new("Obsidian Quick Start", 960, 640)
        .run_scene(|_ctx| Box::new(GameScene::new()));
}
```

## Sprite Animations

Use a transparent PNG arranged as a uniform grid (`columns × rows`, zero padding, frames facing right). Frame `0` is the top-left cell:

```rust
let tex = ctx.load_texture("assets/player_sheet.png").unwrap();
let sheet = SpriteSheet::new(tex, 3, 3); // 3 columns, 3 rows

world.spawn(
    Entity::new(Transform::new(0.0, 0.0))
        .with_animated_sprite(sheet, Vec2::new(64.0, 64.0), Color::WHITE)
        .with_animation("idle", AnimationClip::new(vec![0, 1], 0.35, true))
        .with_animation("run", AnimationClip::new(vec![2, 3, 4, 5], 0.1, true))
        .with_animation("jump", AnimationClip::new(vec![6], 0.1, false))
        .with_dynamic_body(0.0)
        .with_default_collider(false)
        .with_tag("player"),
);
```

Switch clips and facing direction inside `Scene::update` (making sure `self.world.update(dt)` runs every frame):

```rust
if let Some(body) = &self.world[player].body {
    let vx = body.velocity.x;
    let grounded = body.is_grounded;

    if vx > 1.0 {
        self.world[player].set_flip_x(false);
    } else if vx < -1.0 {
        self.world[player].set_flip_x(true);
    }

    if !grounded {
        self.world[player].play_animation("jump");
    } else if vx.abs() > 10.0 {
        self.world[player].play_animation("run");
    } else {
        self.world[player].play_animation("idle");
    }
}
```

`play_animation` ignores calls when the requested clip is already active, so it is safe to call every frame.

## Backgrounds & Parallax

Draw backgrounds after `renderer.clear(...)` and before `self.world.render(renderer)` so world entities render on top. Stack transparent PNG layers to build multi-plane parallax depth:

```rust
// Inside Scene setup
let sky_tex = ctx.load_texture("assets/sky.png").unwrap();
let hills_tex = ctx
    .load_texture("assets/hills.png")
    .unwrap()
    .with_repeat(true, false);

// Inside Scene::render
fn render(&mut self, renderer: &mut Renderer2D) {
    renderer.clear(Color::rgb(0.15, 0.2, 0.25));

    renderer.draw_background(&self.sky_tex, Color::WHITE);
    renderer.draw_parallax_background(
        &self.hills_tex,
        Color::WHITE,
        Vec2::new(0.25, 0.0), // Scroll speed relative to camera
        Vec2::new(2.0, 1.0),  // Tile count across the viewport
    );

    self.world.render(renderer);
}
```

Use `with_repeat(true, false)` for horizontal strips that scroll sideways without wrapping vertically, or `with_repeat(true, true)` for seamless tiled patterns (remove `.with_repeat(...)` if you haven't added that helper to `Texture`).

## ASCII Tile Maps

Map characters in a text file directly to entity constructors:

```rust
let brick_tex = ctx.load_texture("assets/brick.png").unwrap();

TileMap::new(100.0)
    .with_origin(Vec2::new(0.0, 0.0))
    .register('=', move |pos, size| {
        Entity::new(Transform::new(pos.x, pos.y))
            .with_sprite(brick_tex.clone(), Vec2::new(size, size), Color::WHITE)
            .with_static_body(0.0)
            .with_default_collider(false)
            .with_tag("boundary")
    })
    .load_file(&mut world, "assets/levels/level1.txt");
```

## Collisions & Triggers

`world.step(gravity, fixed_dt)` returns a `Vec<(EntityId, EntityId)>` for all overlapping pairs in that step. Use `world.match_tags` to handle pairs regardless of entity order:

```rust
let hits = self.world.step(Vec2::new(0.0, -500.0), fixed_dt);
for hit in hits {
    if let Some((_player, coin)) = self.world.match_tags(hit, "player", "coin") {
        self.world.despawn(coin);
    }
}
```

Mark an entity as a trigger with `.with_default_collider(true)` to detect overlaps without pushing entities apart.

## Module Overview

| Module | Responsibility |
| --- | --- |
| `renderer` | OpenGL wrappers (`Shader`, `Mesh`, `Texture`), `Camera2D`, `Transform`, `Color`, `Renderer2D` (sprites, shapes, backgrounds, parallax) |
| `engine` | SDL2 window/GL lifecycle, `Engine` runner, `Context`, fixed-timestep loop |
| `scene` | `Scene` trait (`on_enter`, `fixed_update`, `update`, `render`) and `SceneCommand` |
| `input` | Frame-accurate keyboard input tracking |
| `entity` | `Entity`, `Visual` variants, and builder API |
| `physics` | `RigidBody`, `Collider`, `ColliderShape`, overlap & impulse resolution |
| `world` | Generational arena (`Slot`, `EntityId`), stepping, animation updates, tag queries |
| `animation` | `SpriteSheet`, `AnimationClip`, and `Animator` |
| `tilemap` | ASCII grid map parser and entity spawner |

## Current Scope (`v0.1.0`)

`obsidian` currently focuses on core 2D rendering, physics, tile maps, and sprite animation. Audio playback, UI/text rendering, and automated unit tests are not yet included in `v0.1.0`.