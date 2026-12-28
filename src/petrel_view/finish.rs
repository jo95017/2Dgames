//! The printed-paper finish: one cheap pass over the finished picture.
//!
//! It draws a single quad that multiplies what is already there, so it never reads the
//! picture back. That adds paper grain, darkens the corners, and costs one texture read
//! for each pixel.

use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation, PipelineParams};
use macroquad::prelude::*;

use crate::shared::stage::{HEIGHT, WIDTH};
use crate::storm_petrel::random::{Random, noise};

const GRAIN: u16 = 256;

const VERTEX: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
varying mediump vec2 at;
varying highp vec2 grain;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    at = texcoord * 2.0 - 1.0;
    grain = position.xy / 256.0;
}";

/// Half-way grey leaves the picture as it was; the blending doubles it.
const FRAGMENT: &str = "#version 100
precision mediump float;
varying mediump vec2 at;
varying highp vec2 grain;
uniform sampler2D Texture;
void main() {
    float paper = texture2D(Texture, fract(grain)).r - 0.5;
    float corner = dot(at * at, at * at);
    float light = 0.5 + paper * 0.085 - corner * 0.03;
    gl_FragColor = vec4(vec3(light), 1.0);
}";

pub struct Finish {
    grain: Texture2D,
    material: Option<Material>,
}

impl Default for Finish {
    fn default() -> Self {
        Self::new()
    }
}

impl Finish {
    /// If the shader cannot be built the game goes on without the finish.
    pub fn new() -> Self {
        let grain = Texture2D::from_image(&paper());
        grain.set_filter(FilterMode::Linear);

        let material = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX,
                fragment: FRAGMENT,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::DestinationColor),
                        BlendFactor::Value(BlendValue::SourceColor),
                    )),
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .inspect_err(|error| eprintln!("no paper finish: {error}"))
        .ok();

        Self { grain, material }
    }

    pub fn draw(&self) {
        let Some(material) = &self.material else {
            return;
        };
        gl_use_material(material);
        draw_texture_ex(
            &self.grain,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(WIDTH, HEIGHT)),
                ..Default::default()
            },
        );
        gl_use_default_material();
    }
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
