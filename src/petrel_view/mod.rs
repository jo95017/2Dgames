//! What Storm Petrel looks and sounds like. It reads the rules' state and events and
//! never changes them.

pub mod backdrop;
pub mod controls;
pub mod effects;
pub mod finish;
pub mod game;
pub mod instruments;
pub mod landscape;
pub mod machines;
pub mod palette;
pub mod petrel;
pub mod screens;
pub mod sound;

use macroquad::math::{Vec2, vec2};

use crate::shared::stage::{HEIGHT, WIDTH};

/// Height of the instrument panel along the bottom of the picture.
pub const PANEL: f32 = 104.0;

/// Bottom of the scene, where the panel starts.
pub const SCENE: f32 = HEIGHT - PANEL;

/// Lowest height the camera shows, which is below the sea's surface.
pub const LOWEST: f32 = -64.0;

/// Which part of the world is in the picture.
#[derive(Debug, Clone, Copy)]
pub struct View {
    /// World position of the scene's lower left corner.
    pub corner: Vec2,
}

impl View {
    pub fn place(&self, at: Vec2) -> Vec2 {
        vec2(at.x - self.corner.x, SCENE - (at.y - self.corner.y))
    }

    /// World x of a place across the picture.
    pub fn x(&self, across: f32) -> f32 {
        self.corner.x + across
    }

    pub fn shows(&self, at: Vec2, margin: f32) -> bool {
        (-margin..WIDTH + margin).contains(&(at.x - self.corner.x))
    }

    /// How far the camera has risen from its lowest place.
    pub fn risen(&self) -> f32 {
        self.corner.y - LOWEST
    }
}
