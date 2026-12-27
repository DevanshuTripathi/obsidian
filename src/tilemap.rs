use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

use glam::Vec2;

use crate::{entity::Entity, world::World};

pub struct TileMap {
    tile_size: f32,
    origin: Vec2,
    spawners: HashMap<char, Box<dyn Fn(Vec2, f32) -> Entity>>,
}

impl TileMap {
    pub fn new(tile_size: f32) -> Self {
        Self {
            tile_size: tile_size,
            origin: Vec2::new(0.0, 0.0),
            spawners: HashMap::new(),
        }
    }

    pub fn with_origin(mut self, origin: Vec2) -> Self {
        self.origin = origin;
        self
    }

    pub fn register(mut self, ch: char, factory: impl Fn(Vec2, f32) -> Entity + 'static) -> Self {
        self.spawners.insert(ch, Box::new(factory));
        self
    }

    pub fn load_file(&self, world: &mut World, path: &str) -> std::io::Result<()> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);

        for (row, line) in reader.lines().enumerate() {
            let line = line?;
            for (col, ch) in line.chars().enumerate() {
                if let Some(spawner) = self.spawners.get(&ch) {
                    let pos = Vec2::new(
                        self.origin.x + (col as f32) * self.tile_size,
                        self.origin.y - (row as f32) * self.tile_size, // Reverse for y because downwards is -ve in game while +ve in file
                    );
                    world.spawn(spawner(pos, self.tile_size));
                }
            }
        }

        Ok(())
    }
}
