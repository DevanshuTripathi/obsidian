use std::collections::HashMap;

use glam::Vec2;

use crate::renderer::texture::Texture;

#[derive(Debug, Clone)]
pub struct SpriteSheet {
    pub texture: Texture,
    pub columns: u32,
    pub rows: u32,
}

impl SpriteSheet {
    pub fn new(texture: Texture, columns: u32, rows: u32) -> Self {
        assert!(
            columns > 0 && rows > 0,
            "SpriteSheet dimensions must be > 0"
        );
        Self {
            texture: texture,
            columns: columns,
            rows: rows,
        }
    }

    // Returns (uv_offset, uv_scale)
    pub fn uv_rect(&self, frame_index: usize) -> (Vec2, Vec2) {
        let total = (self.columns * self.rows) as usize;
        let idx = frame_index % total;

        let col = (idx as u32) % self.columns;
        let row = (idx as u32) / self.columns;

        let scale_x = 1.0 / self.columns as f32;
        let scale_y = 1.0 / self.rows as f32;

        // Flip row because Texture::from_file flips the image vertically for OpenGL
        let gl_row = self.rows - 1 - row;

        let offset = Vec2::new(col as f32 * scale_x, gl_row as f32 * scale_y);
        let scale = Vec2::new(scale_x, scale_y);
        (offset, scale)
    }
}

#[derive(Debug, Clone)]

pub struct AnimationClip {
    pub frames: Vec<usize>,
    pub frame_duration: f32,
    pub looping: bool,
}

impl AnimationClip {
    pub fn new(frames: Vec<usize>, frame_duraiton: f32, looping: bool) -> Self {
        assert!(
            !frames.is_empty(),
            "AnimationClip must have at least one frame"
        );
        Self {
            frames: frames,
            frame_duration: frame_duraiton,
            looping: looping,
        }
    }
}

#[derive(Debug)]
pub struct Animator {
    clips: HashMap<String, AnimationClip>,
    pub current: String,
    cursor: usize,
    timer: f32,
    pub flip_x: bool,
    finished: bool,
}

impl Animator {
    pub fn new() -> Self {
        Self {
            clips: HashMap::new(),
            current: String::new(),
            cursor: 0,
            timer: 0.0,
            flip_x: false,
            finished: false,
        }
    }

    pub fn add_clip(&mut self, name: &str, clip: AnimationClip) {
        if self.current.is_empty() {
            self.current = name.to_string();
        }
        self.clips.insert(name.to_string(), clip);
    }

    // Switches animations
    pub fn play(&mut self, name: &str) {
        // Checks if animation is already playing for the key (safe for calling multiple times [every frame])
        if !self.clips.contains_key(name) || self.current == name {
            return;
        }

        self.restart(name);
    }

    pub fn restart(&mut self, name: &str) {
        if !self.clips.contains_key(name) {
            return;
        }

        self.current = name.to_string();
        self.cursor = 0;
        self.timer = 0.0;
        self.finished = false;
    }

    pub fn update(&mut self, dt: f32) {
        let Some(clip) = self.clips.get(&self.current) else {
            return;
        };
        if self.finished || clip.frame_duration <= 0.0 {
            return;
        }

        self.timer += dt;
        while self.timer >= clip.frame_duration {
            self.timer -= clip.frame_duration;
            if self.cursor + 1 < clip.frames.len() {
                self.cursor += 1;
            } else if clip.looping {
                self.cursor = 0;
            } else {
                self.finished = true;
                self.timer = 0.0;
                break;
            }
        }
    }

    pub fn current_frame(&self) -> usize {
        self.clips
            .get(&self.current)
            .map(|clip| clip.frames[self.cursor])
            .unwrap_or(0)
    }

    pub fn is_finished(&self) -> bool {
        self.finished
    }
}
