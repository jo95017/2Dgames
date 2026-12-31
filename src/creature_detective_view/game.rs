use macroquad::math::Vec2;
use super::cards;
use super::pictures::{Album, HELD, LARGE};
use crate::creature_detective::{NAMES, World};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, hex};
use crate::shared::keys::Keys;
use crate::shared::lettering::Lettering;
use crate::shared::screens::Theme;

pub struct Props { pub album: Album }
pub struct CreatureDetective { world: World }

impl Act for CreatureDetective {
    const FOLDER: &'static str = "creature-detective";
    const SKILLS: [&'static str; 5] = NAMES;
    const KEYS: &'static [(&'static str, &'static str)] = &[];
    const THEME: Theme = Theme { ink: hex(0xfff0d8), paper: hex(0x241668), shade: hex(0x3d2f92), accent: hex(0xe02048), lit: hex(0xffc848), bright: hex(0xffffff) };
    type Props = Props;
    const SHEET: Option<&'static str> = Some("cards");
    fn props(_: bool) -> Props { Props { album: Album::new(&[150.0, HELD, LARGE]) } }
    fn new(level: u8, seed: u64, _: &Props) -> Self { Self { world: World::new(level, seed) } }
    fn play(&mut self, _: &Keys, _: u32, _: &mut Audio) {}
    fn autopilot(&self) -> Keys { Keys::default() }
    fn give_up(&self) -> Keys { Keys::default() }
    fn is_finished(&self) -> bool { self.world.is_finished() }
    fn is_won(&self) -> bool { false }
    fn score(&self) -> u32 { 0 }
    fn shake(&self) -> Vec2 { Vec2::ZERO }
    fn draw_title(_: &mut Ink, _: &Lettering, _: &Props, _: f32) {}
    fn draw_scene(&self, _: &mut Ink, _: &Lettering, _: &Props) {}
    fn draw_front(&self, _: &mut Ink, _: &Lettering, _: &Props) {}
    fn draw_end(&self, _: &mut Ink, _: &Lettering, _: &Props, _: f32) {}
    fn draw_icon(_: &mut Ink, _: &Lettering, _: &Props) {}
    fn draw_sheet(ink: &mut Ink, letters: &Lettering, props: &Props, time: f32) { cards::sheet(ink, letters, &props.album, time); }
}
