//! The printed-paper finish: paper grain and darker corners.
//!
//! It is added while the canvas is copied to the window. A pass of its own would paint
//! every pixel once more, which a Raspberry Pi 5 has no time for at 1920x1080.

use macroquad::prelude::*;

use crate::shared::random::{Random, noise};

const GRAIN: u16 = 256;

const VERTEX: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
varying mediump vec2 at;
varying highp vec2 grain;
varying highp vec2 place;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    place = texcoord;
    at = texcoord * 2.0 - 1.0;
    grain = texcoord * vec2(1280.0, 720.0) / 256.0;
}";

const FRAGMENT: &str = "#version 100
precision mediump float;
varying mediump vec2 at;
varying highp vec2 grain;
varying highp vec2 place;
uniform sampler2D Texture;
uniform sampler2D Grain;
void main() {
    float paper = texture2D(Grain, fract(grain)).r - 0.5;
    float corner = dot(at * at, at * at);
    float light = 1.0 + paper * 0.17 - corner * 0.06;
    gl_FragColor = vec4(texture2D(Texture, place).rgb * light, 1.0);
}";

const PLAIN: &str = "#version 100
precision mediump float;
varying highp vec2 place;
uniform sampler2D Texture;
void main() {
    gl_FragColor = vec4(texture2D(Texture, place).rgb, 1.0);
}";

/// The material that copies the canvas as it is. Soft edges leave the canvas slightly
/// see-through, and an ordinary copy would let the black window darken them.
pub fn plain() -> Option<Material> {
    load_material(
        ShaderSource::Glsl {
            vertex: VERTEX,
            fragment: PLAIN,
        },
        MaterialParams::default(),
    )
    .inspect_err(|error| eprintln!("soft edges may look dark: {error}"))
    .ok()
}

/// The material that copies the canvas with the finish added. If the shader cannot be
/// built the game goes on without it.
pub fn load() -> Option<Material> {
    let grain = Texture2D::from_image(&paper());
    grain.set_filter(FilterMode::Linear);

    let material = load_material(
        ShaderSource::Glsl {
            vertex: VERTEX,
            fragment: FRAGMENT,
        },
        MaterialParams {
            textures: vec!["Grain".to_owned()],
            ..Default::default()
        },
    )
    .inspect_err(|error| eprintln!("no paper finish: {error}"))
    .ok()?;

    material.set_texture("Grain", grain.weak_clone());
    // The material keeps only the texture's number, and dropping the texture deletes it.
    // It is needed until the game closes.
    std::mem::forget(grain);
    Some(material)
}

/// Speckle, with longer fibres across it.
fn paper() -> Image {
    let mut random = Random::new(5);
    let size = usize::from(GRAIN);
    let mut bytes = Vec::with_capacity(size * size * 4);

    for y in 0..size {
        for x in 0..size {
            // Fades one edge into the other, so the paper repeats without a seam.
            let across = x as f32 / size as f32;
            let fibre = |x: f32| noise(900 + y as u64 / 2, x / 9.0);
            let fibre = fibre(x as f32) * (1.0 - across) + fibre(x as f32 - size as f32) * across;
            let value = 0.5 + 0.30 * random.spread(1.0) + 0.20 * fibre;
            let value = (value * 255.0) as u8;
            bytes.extend([value, value, value, 255]);
        }
    }
    Image {
        bytes,
        width: GRAIN,
        height: GRAIN,
    }
}
