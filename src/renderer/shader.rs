use std::ffi::CString;
use gl::types::*;

use glam::Mat4;

pub struct Shader {
    id: GLuint,
}

impl Shader {
    pub fn new(vert_src: &str, frag_src: &str) -> Result<Self, String> {
        let vert = Self::compile(vert_src, gl::VERTEX_SHADER)?;
        let frag = Self::compile(frag_src, gl::FRAGMENT_SHADER)?;

        let id = unsafe { gl::CreateProgram() };
        unsafe {
            gl::AttachShader(id, vert);
            gl::AttachShader(id, frag);
            gl::LinkProgram(id);
            gl::DeleteShader(vert);
            gl::DeleteShader(frag);
        }

        let mut success = 0;
        unsafe { gl::GetProgramiv(id, gl::LINK_STATUS, &mut success) };
        if success == 0 {
            return Err(Self::get_log(id, true));
        }

        Ok(Self { id })
    }

    pub fn bind(&self) {
        unsafe { gl::UseProgram(self.id) };
    }

    pub fn set_vec4(&self, name: &str, x: f32, y: f32, z: f32, w: f32) {
        let c_name = CString::new(name).unwrap();
        unsafe {
            let loc = gl::GetUniformLocation(self.id, c_name.as_ptr());
            gl::Uniform4f(loc, x, y, z, w);
        }
    }

    pub fn set_vec2(&self, name: &str, x: f32, y:f32) {
        let c_name = CString::new(name).unwrap();
        unsafe {
            let loc = gl::GetUniformLocation(self.id, c_name.as_ptr());
            gl::Uniform2f(loc, x, y);
        }
    }

    pub fn set_mat4(&self, name: &str, mat: &Mat4) {
        let c_name = CString::new(name).unwrap();
        unsafe {
            let loc = gl::GetUniformLocation(self.id, c_name.as_ptr());
            gl::UniformMatrix4fv(loc, 1, gl::FALSE, mat.to_cols_array().as_ptr());
        }
    }

    pub fn set_int(&self, name: &str, value: i32) {
        let c_name = CString::new(name).unwrap();
        unsafe {
            let loc = gl::GetUniformLocation(self.id, c_name.as_ptr());
            gl::Uniform1i(loc, value);
        }
    }

    fn compile(src: &str, kind: GLenum) -> Result<GLuint, String> {
        let shader = unsafe { gl::CreateShader(kind) };
        unsafe {
            gl::ShaderSource(
                shader,
                1,
                &(src.as_bytes().as_ptr().cast()),
                &(src.len().try_into().unwrap()),
            );
            gl::CompileShader(shader);
        }

        let mut success = 0;
        unsafe { gl::GetShaderiv(shader, gl::COMPILE_STATUS, &mut success) };
        if success == 0 {
            return Err(Self::get_log(shader, false));
        }
        Ok(shader)
    }

    fn get_log(id: GLuint, is_program: bool) -> String {
        let mut len = 0;
        unsafe {
            if is_program {
                gl::GetProgramiv(id, gl::INFO_LOG_LENGTH, &mut len);
            } else {
                gl::GetShaderiv(id, gl::INFO_LOG_LENGTH, &mut len);
            }
        }
        let mut buf = vec![0u8; len as usize];
        unsafe {
            if is_program {
                gl::GetProgramInfoLog(id, len, std::ptr::null_mut(), buf.as_mut_ptr().cast());
            } else {
                gl::GetShaderInfoLog(id, len, std::ptr::null_mut(), buf.as_mut_ptr().cast());
            }
        }
        String::from_utf8_lossy(&buf).into_owned()
    }
}

impl Drop for Shader {
    fn drop(&mut self) {
        unsafe { gl::DeleteProgram(self.id) };
    }
}
