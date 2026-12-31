use std::rc::Rc;

use gl::types::*;
use glam::Vec2;

#[derive(Debug)]
struct TextureHandle(GLuint);

impl Drop for TextureHandle {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteTextures(1, &self.0);
        }
    }
}

#[derive(Debug, Clone)]
pub struct Texture {
    handle: Rc<TextureHandle>,
    pub width: u32,
    pub height: u32,
}

impl Texture {
    pub fn from_file(path: &str) -> Result<Self, String> {
        let img = image::open(path)
            .map_err(|e| format!("Failed to load texture '{}': {}", path, e))?
            .flipv()
            .to_rgba8();

        let (width, height) = img.dimensions();
        let raw_pixels = img.into_raw();

        let mut id = 0;
        unsafe {
            gl::GenTextures(1, &mut id);
            gl::BindTexture(gl::TEXTURE_2D, id);

            gl::TexParameteri(
                gl::TEXTURE_2D,
                gl::TEXTURE_MIN_FILTER,
                gl::NEAREST as i32,
            );
            gl::TexParameteri(
                gl::TEXTURE_2D,
                gl::TEXTURE_MAG_FILTER,
                gl::NEAREST as i32,
            );

            gl::TexParameteri(
                gl::TEXTURE_2D,
                gl::TEXTURE_WRAP_S,
                gl::CLAMP_TO_EDGE as i32,
            );
            gl::TexParameteri(
                gl::TEXTURE_2D,
                gl::TEXTURE_WRAP_T,
                gl::CLAMP_TO_EDGE as i32,
            );

            gl::TexImage2D(
                gl::TEXTURE_2D,
                0,
                gl::RGBA as i32,
                width as i32,
                height as i32,
                0,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                raw_pixels.as_ptr().cast(),
            );
        }

        Ok(Self {handle: Rc::new(TextureHandle(id)), width, height})
    }

    // Creates a 1x1 solid white texture so untextured shapes still work with the same shader
    pub fn white_pixel() -> Self {
        let mut id = 0;
        let white: [u8; 4] = [255, 255, 255, 255];
        unsafe {
            gl::GenTextures(1, &mut id);
            gl::BindTexture(gl::TEXTURE_2D, id);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::NEAREST as i32);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::NEAREST as i32);
            gl::TexImage2D(
                gl::TEXTURE_2D,
                0,
                gl::RGBA as i32,
                1,
                1,
                0,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                white.as_ptr().cast(),
            );
        }
        Self {
            handle: Rc::new(TextureHandle(id)),
            width: 1,
            height: 1,
        }
    }

    pub fn bind(&self, slot: u32) {
        unsafe {
            gl::ActiveTexture(gl::TEXTURE0 + slot);
            gl::BindTexture(gl::TEXTURE_2D, self.handle.0);
        }
    }

    pub fn with_repeat(self, repeat_x: bool, repeat_y: bool) -> Self {
        let wrap_s = if repeat_x {
            gl::REPEAT
        } else {
            gl::CLAMP_TO_EDGE
        };

        let wrap_t = if repeat_y {
            gl::REPEAT
        } else {
            gl::CLAMP_TO_EDGE
        };

        unsafe {
            gl::BindTexture(gl::TEXTURE_2D, self.handle.0);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, wrap_s as i32);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, wrap_t as i32);
        }

        self
    }
}


#[derive(Debug, Clone, Copy)]
pub struct TextureRegion {
    pub x: f32, 
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl TextureRegion {
    pub fn uv_rect(
        &self, 
        texture_width: u32,
        texture_height: u32,
    ) -> (Vec2, Vec2) {
        let scale_x = self.width as f32 / texture_width as f32;
        let scale_y = self.height as f32 / texture_height as f32;

        let offset_x = self.x as f32 / texture_width as f32;
        let offset_y = 1.0 - (self.y as f32 / texture_height as f32) - scale_y;

        (Vec2::new(offset_x, offset_y), Vec2::new(scale_x, scale_y))
    }
}