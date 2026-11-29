use sdl2::keyboard::Keycode;
use std::collections::HashSet;

pub struct Input {
    held_keys: HashSet<Keycode>,
    just_pressed: HashSet<Keycode>,
}

impl Input {
    pub fn new() -> Self {
        Self {
            held_keys: HashSet::new(),
            just_pressed: HashSet::new(),
        }
    }

    // Called once at the start of every frame BEFORE polling SDL events
    pub fn begin_frame(&mut self) {
        self.just_pressed.clear();
    }

    // Called when SDL fires keydown
    pub fn on_key_down(&mut self, key: Keycode, repeat: bool) {
        if !repeat {
            self.just_pressed.insert(key);
        }
        self.held_keys.insert(key);
    }

    // Called when SDL fires Event::KeyUp
    pub fn on_key_up(&mut self, key: Keycode) {
        self.held_keys.remove(&key);
    }

    // True every frame while the key is held down (use for movement)
    pub fn is_key_down(&self, key: Keycode) -> bool {
        self.held_keys.contains(&key)
    }

    // True ONLY on the single frame the key was first pressed (use for jumping/shooting)
    pub fn is_key_just_pressed(&self, key: Keycode) -> bool {
        self.just_pressed.contains(&key)
    }

}