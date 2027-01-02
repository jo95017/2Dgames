//! The desk beside the room: the lists, the orders to put in them, and the buttons. It says
//! what is under the mouse, too.

use std::ops::Range;

use macroquad::math::{Vec2, vec2};

use super::palette::{
    CORAL, EMERALD, GOLD, IRON, MINT, NIGHT, ORANGE, PAPER, RUBY, SKY, SOOT, WHITE,
};
use super::tiles::{plate, tile};
use crate::robot_orders::{Edit, Order, Phase, Place, ROOMS, World, end_of};
use crate::shared::ink::{Ink, fade, mix};
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::{button, panel};
use crate::shared::stage::{HEIGHT, WIDTH};

const CORNER: Vec2 = vec2(816.0, 14.0);
const SIZE: Vec2 = vec2(450.0, 612.0);
const LEFT: f32 = 838.0;
const TILE: Vec2 = vec2(60.0, 54.0);
const STEP: Vec2 = vec2(68.8, 63.0);
const ACROSS: usize = 6;
const TOP: f32 = 66.0;

const BUTTON: Vec2 = vec2(75.0, 66.0);
const BUTTONS: f32 = 398.0;
const LOWER: f32 = 500.0;
const SMALL: Vec2 = vec2(96.0, 62.0);
const GO: Vec2 = vec2(196.0, 62.0);

/// The top of the strip along the bottom of the picture.
const STRIP: f32 = 650.0;

/// The top of a list's first row.
fn top_of(world: &World, list: usize) -> f32 {
    if list == 0 {
        return TOP;
    }
    let rows = world.spaces()[0].div_ceil(ACROSS);
    TOP + STEP.y * rows as f32 + 36.0
}

fn space(world: &World, (list, index): Place) -> Vec2 {
    let (row, column) = (index / ACROSS, index % ACROSS);
    vec2(LEFT, top_of(world, list)) + STEP * vec2(column as f32, row as f32)
}

/// The places from a Repeat to the last order that it does again.
fn repeated(list: &[Order], repeat: usize) -> Range<usize> {
    repeat..end_of(list, repeat)
}

/// The order buttons from left to right: the way the arrow keys lie.
fn buttons(world: &World) -> Vec<Order> {
    let mut orders = world.orders().to_vec();
    let place = |order: &Order| match order {
        Order::Left | Order::TurnLeft => 0,
        Order::Up | Order::Forward => 1,
        Order::Down => 2,
        Order::Right | Order::TurnRight => 3,
        _ => 4,
    };
    orders.sort_by_key(place);
    orders
}

fn button_corner(world: &World, index: usize) -> Vec2 {
    let count = world.orders().len() as f32;
    let pitch = (414.0 / count).min(104.0);
    let start = LEFT + (414.0 - pitch * count) / 2.0 + (pitch - BUTTON.x) / 2.0;
    vec2(start + pitch * index as f32, BUTTONS)
}

const RUB_AT: Vec2 = vec2(LEFT, LOWER);
const CLEAR_AT: Vec2 = vec2(LEFT + 106.0, LOWER);
const GO_AT: Vec2 = vec2(LEFT + 216.0, LOWER);

/// What a click does.
pub fn click(world: &World, at: Vec2) -> Option<Edit> {
    let within = |corner: Vec2, size: Vec2| {
        let off = at - corner;
        (0.0..size.x).contains(&off.x) && (0.0..size.y).contains(&off.y)
    };
    if within(GO_AT, GO) {
        return Some(Edit::Go);
    }
    if within(RUB_AT, SMALL) {
        return Some(Edit::Rub);
    }
    if within(CLEAR_AT, SMALL) {
        return Some(Edit::Clear);
    }
    for (index, order) in buttons(world).into_iter().enumerate() {
        if within(button_corner(world, index), BUTTON) {
            return Some(match order {
                Order::Repeat(times) => Edit::Loop(times),
                order => Edit::Add(order),
            });
        }
    }
    for list in 0..2 {
        for index in 0..world.spaces()[list] {
            if !within(space(world, (list, index)), STEP) {
                continue;
            }
            let after = (list, index + 1);
            // Another click on a Repeat sends its number round.
            if let Some(&Order::Repeat(times)) = world.lists[list].get(index)
                && world.cursor == after
            {
                return Some(Edit::Times(if times >= 9 { 2 } else { times + 1 }));
            }
            return Some(Edit::Pick(after.0, after.1));
        }
    }
    None
}

fn key_of(order: Order) -> &'static str {
    match order {
        Order::Up | Order::Forward => "UP",
        Order::Down => "DOWN",
        Order::Left | Order::TurnLeft => "LEFT",
        Order::Right | Order::TurnRight => "RIGHT",
        Order::Repeat(_) | Order::End => "R",
        Order::Call => "C",
    }
}

pub struct Desk<'a> {
    pub letters: &'a Lettering,
    pub world: &'a World,
    /// The order that went wrong the last time.
    pub wrong: Option<Place>,
    pub time: f32,
}

impl Desk<'_> {
    fn write(&self, ink: &mut Ink, text: &str, at: Vec2, style: Style) {
        self.letters
            .write(ink, text, at, &style.weight(0.19).spread(0.04));
    }

    pub fn draw(&self, ink: &mut Ink) {
        panel(ink, CORNER, SIZE, NIGHT);
        for list in 0..2 {
            if self.world.spaces()[list] > 0 {
                self.list(ink, list);
            }
        }
        self.buttons(ink);
        self.strip(ink);
        // To begin with there is room to say what to do.
        if world_is_new(self.world) {
            for (text, y) in [
                ("WRITE THE WAY WITH", 262.0),
                ("THE ARROWS BELOW,", 292.0),
                ("THEN PRESS GO", 322.0),
            ] {
                let at = vec2(LEFT + 204.0, y);
                self.write(ink, text, at, Style::new(20.0, PAPER).centred());
            }
        }
    }

    fn list(&self, ink: &mut Ink, which: usize) {
        let world = self.world;
        let list = &world.lists[which];
        let spaces = world.spaces()[which];
        let top = top_of(world, which);
        let here = world.cursor.0 == which && world.phase == Phase::Writing;
        let two = world.spaces()[1] > 0;
        let name = match which {
            0 if two => "LIST 1",
            0 => "ORDERS",
            _ => "LIST 2",
        };
        let colour = if here { GOLD } else { SKY };
        self.write(ink, name, vec2(LEFT, top - 28.0), Style::new(18.0, colour));
        let count = format!("{} OF {spaces}", list.len());
        let style = Style::new(18.0, SKY).right();
        self.write(ink, &count, vec2(LEFT + 404.0, top - 28.0), style);

        for index in 0..spaces {
            let hole = plate(space(world, (which, index)), TILE, 8.0);
            ink.convex(&hole, mix(NIGHT, SOOT, 0.6));
        }
        // A band joins everything that a Repeat does again.
        for (at, order) in list.iter().enumerate() {
            if !matches!(order, Order::Repeat(_)) {
                continue;
            }
            for index in repeated(list, at) {
                let corner = space(world, (which, index));
                let last = index % ACROSS == ACROSS - 1 || index + 1 == list.len();
                let far = if last { TILE.x } else { STEP.x };
                ink.rect(
                    corner.x + 6.0,
                    corner.y - 5.0,
                    far,
                    TILE.y + 13.0,
                    fade(ORANGE, 0.5),
                );
            }
        }
        let running = world.running();
        for (index, &order) in list.iter().enumerate() {
            let place = (which, index);
            let corner = space(world, place);
            if self.wrong == Some(place) {
                let halo = plate(corner - Vec2::splat(5.0), TILE + vec2(10.0, 14.0), 11.0);
                ink.convex(&halo, CORAL);
            }
            tile(
                ink,
                self.letters,
                order,
                corner,
                TILE,
                running == Some(place),
            );
        }
        if here && (self.time * 2.6).fract() < 0.68 {
            let index = world.cursor.1;
            // At the end of a row the cursor stays there.
            let at = if index > 0 && index.is_multiple_of(ACROSS) {
                space(world, (which, index - 1)) + vec2(TILE.x + 4.5, 0.0)
            } else {
                space(world, (which, index)) - vec2(4.5, 0.0)
            };
            ink.rect(at.x - 2.5, at.y - 4.0, 5.0, TILE.y + 10.0, GOLD);
        }
    }

    fn buttons(&self, ink: &mut Ink) {
        let world = self.world;
        let busy = world.phase != Phase::Writing;
        let hint = |ink: &mut Ink, text: &str, middle: f32, y: f32| {
            self.write(ink, text, vec2(middle, y), Style::new(14.0, SKY).centred());
        };
        for (index, order) in buttons(world).into_iter().enumerate() {
            let corner = button_corner(world, index);
            tile(ink, self.letters, order, corner, BUTTON, false);
            hint(
                ink,
                key_of(order),
                corner.x + BUTTON.x / 2.0,
                BUTTONS + 77.0,
            );
        }
        for (corner, text, key) in [(RUB_AT, "RUB", "BACKSPACE"), (CLEAR_AT, "CLEAR", "X")] {
            button(ink, corner, SMALL, IRON, busy);
            let middle = corner + vec2(SMALL.x / 2.0, 22.0);
            self.write(ink, text, middle, Style::new(19.0, PAPER).centred());
            hint(ink, key, middle.x, LOWER + 73.0);
        }
        let ready = !busy && world.lists[0].iter().any(|order| *order != Order::End);
        let glow = ready && (self.time * 3.0).sin() > 0.0;
        let green = if glow {
            mix(EMERALD, MINT, 0.35)
        } else {
            EMERALD
        };
        let runs = world.phase == Phase::Running;
        let (text, size, colour) = match (runs, busy) {
            (true, _) => ("FASTER", 26.0, RUBY),
            (false, true) => ("GO", 34.0, IRON),
            (false, false) => ("GO", 34.0, green),
        };
        button(ink, GO_AT, GO, colour, busy);
        let at = GO_AT + vec2(GO.x / 2.0, (GO.y - size) / 2.0);
        self.write(ink, text, at, Style::new(size, WHITE).centred());
        hint(ink, "ENTER", GO_AT.x + GO.x / 2.0, LOWER + 73.0);
        let help = match world.skill.level {
            4 => "KEYS 2 TO 9 SET A REPEAT",
            5 => "2 TO 9 SET A REPEAT, L SWAPS LISTS",
            _ => return,
        };
        self.write(
            ink,
            help,
            vec2(LEFT + 204.0, 594.0),
            Style::new(14.0, SKY).centred(),
        );
    }

    fn strip(&self, ink: &mut Ink) {
        const EDGE: f32 = 20.0;
        let world = self.world;
        let wide = WIDTH + 2.0 * EDGE;
        ink.rect(-EDGE, STRIP, wide, HEIGHT - STRIP + EDGE, NIGHT);
        ink.rect(-EDGE, STRIP, wide, 5.0, GOLD);
        ink.rect(-EDGE, STRIP + 5.0, wide, 3.0, SOOT);
        let small = Style::new(18.0, SKY);
        let y = STRIP + 29.0;
        self.write(ink, "ROOM", vec2(34.0, y), small);
        for room in 1..=ROOMS {
            let at = vec2(118.0 + 25.0 * room as f32, y + 9.0);
            let (radius, colour) = match room.cmp(&world.number) {
                std::cmp::Ordering::Less => (8.0, MINT),
                std::cmp::Ordering::Equal => (10.5, GOLD),
                std::cmp::Ordering::Greater => (6.0, IRON),
            };
            ink.circle(at, radius, colour);
        }
        if let Some(tries) = world.tries_left() {
            let text = format!("TRIES {tries}");
            let colour = if tries == 1 { CORAL } else { PAPER };
            self.write(ink, &text, vec2(430.0, y), Style::new(18.0, colour));
            self.write(ink, "BATTERIES", vec2(580.0, y), small);
            for k in 0..3 {
                battery(
                    ink,
                    vec2(746.0 + 32.0 * k as f32, y + 9.0),
                    k < world.batteries,
                );
            }
        }
        let style = Style::new(30.0, PAPER).right();
        let score = world.score.to_string();
        self.write(ink, &score, vec2(1_250.0, y - 6.0), style);
        let across = self.letters.width(&score, &style.weight(0.19).spread(0.04));
        let at = vec2(1_250.0 - across - 16.0, y);
        self.write(ink, "SCORE", at, small.right());
    }
}

fn world_is_new(world: &World) -> bool {
    world.number == 1 && world.skill.level <= 3 && world.lists[0].is_empty()
}

fn battery(ink: &mut Ink, at: Vec2, full: bool) {
    let colour = if full { RUBY } else { mix(NIGHT, SOOT, 0.6) };
    ink.rect(
        at.x - 4.0,
        at.y - 16.0,
        8.0,
        6.0,
        if full { PAPER } else { colour },
    );
    ink.convex(&plate(at - vec2(10.0, 12.0), vec2(20.0, 27.0), 4.0), colour);
    if full {
        ink.rect(at.x - 10.0, at.y - 3.0, 20.0, 6.0, GOLD);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_band_holds_all_that_a_repeat_does_again() {
        let (repeat, on) = (Order::Repeat(3), Order::Forward);
        assert_eq!(repeated(&[on, repeat, on, on, Order::End, on], 1), 1..4);
        // With its End rubbed out, it goes on to the end of the list.
        assert_eq!(repeated(&[on, repeat, on, on], 1), 1..4);
    }
}
