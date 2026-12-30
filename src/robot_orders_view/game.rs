//! The running game: from keys and mouse to the rules, and from the rules to pictures and
//! sound.

use std::collections::VecDeque;

use macroquad::math::{Vec2, vec2};

use super::desk::{self, Desk};
use super::effects::Effects;
use super::palette::{CORAL, GOLD, NIGHT, PAPER, SOOT, WHITE, palette};
use super::robot::{Mood, Pose};
use super::room::{self, Plan, Spot};
use super::screens;
use super::sound;
use super::tiles::plate;
use crate::robot_orders::autopilot::Player;
use crate::robot_orders::{
    Cell, Edit, Event, Input, NAMES, Order, Phase, Place, ROOMS, Robot, Stumble, Way, World,
};
use crate::shared::arcade::Act;
use crate::shared::audio::Audio;
use crate::shared::ink::{Ink, fade, hex};
use crate::shared::keys::Keys;
use crate::shared::lettering::{Lettering, Style};
use crate::shared::poster::{panel, pressed, raised};
use crate::shared::random::noise;
use crate::shared::screens::Theme;
use crate::shared::stage::STEP;

/// More presses than this in one frame are a cat on the keyboard.
const QUEUE: usize = 8;

pub struct RobotOrders {
    world: World,
    seed: u64,
    effects: Effects,
    /// Presses that no step has answered yet.
    waiting: VecDeque<Edit>,
    /// Where the robot set out from in the order it is doing.
    from: Cell,
    /// How far its tracks have rolled.
    gone: f32,
    /// How far open each door is.
    doors: Vec<f32>,
    /// The order being done, and the one that went wrong the last time.
    lit: Option<Place>,
    wrong: Option<Place>,
    time: f32,
}

fn edit_for(world: &World, keys: &Keys) -> Option<Edit> {
    let arrows = world.orders().contains(&Order::Up);
    let either =
        |plain: Order, turning: Order| Some(Edit::Add(if arrows { plain } else { turning }));
    if keys.confirm {
        return Some(Edit::Go);
    }
    if keys.backspace {
        return Some(Edit::Rub);
    }
    if keys.up {
        return either(Order::Up, Order::Forward);
    }
    if keys.left {
        return either(Order::Left, Order::TurnLeft);
    }
    if keys.right {
        return either(Order::Right, Order::TurnRight);
    }
    if keys.down && arrows {
        return Some(Edit::Add(Order::Down));
    }
    if keys.click {
        return desk::click(world, keys.pointer);
    }
    if !keys.fresh {
        return None;
    }
    if let Some(times) = keys.digit {
        return Some(Edit::Times(times));
    }
    match keys.letter? {
        b'A' => Some(Edit::Move(-1)),
        b'D' => Some(Edit::Move(1)),
        b'X' => Some(Edit::Clear),
        b'R' => Some(Edit::Loop(2)),
        b'C' => Some(Edit::Add(Order::Call)),
        b'L' => Some(Edit::Swap),
        _ => None,
    }
}

fn keys_for(edit: Option<Edit>) -> Keys {
    let letter = |letter: u8| Keys {
        letter: Some(letter),
        fresh: true,
        ..Keys::default()
    };
    let mut keys = Keys::default();
    match edit {
        Some(Edit::Add(order)) => match order {
            Order::Up | Order::Forward => keys.up = true,
            Order::Down => keys.down = true,
            Order::Left | Order::TurnLeft => keys.left = true,
            Order::Right | Order::TurnRight => keys.right = true,
            Order::Call => return letter(b'C'),
            Order::Repeat(_) | Order::End => {}
        },
        Some(Edit::Loop(_)) => return letter(b'R'),
        Some(Edit::Times(times)) => {
            keys.digit = Some(times);
            keys.fresh = true;
        }
        Some(Edit::Rub) => keys.backspace = true,
        Some(Edit::Clear) => return letter(b'X'),
        Some(Edit::Move(by)) => return letter(if by < 0 { b'A' } else { b'D' }),
        Some(Edit::Swap) => return letter(b'L'),
        Some(Edit::Go) => keys.confirm = true,
        Some(Edit::Pick(..)) | None => {}
    }
    keys
}

impl RobotOrders {
    pub fn world(&self) -> &World {
        &self.world
    }

    fn step(&mut self, input: &Input, audio: &mut Audio) {
        let before = self.world.robot.at;
        self.world.step(input, STEP);
        self.time += STEP;
        for event in self.world.take_events() {
            self.effects.react(&event, &self.world);
            sound::react(&event, &self.world, audio);
            match event {
                Event::Did { place, .. } => {
                    self.from = before;
                    self.lit = Some(place);
                }
                Event::Bumped => {
                    self.from = before;
                    self.lit = self.world.running();
                }
                Event::SatDown { why } => {
                    // Running out of orders is no order's fault.
                    let blamed = matches!(why, Stumble::Wall | Stumble::ShutDoor);
                    self.wrong = self.lit.filter(|_| blamed);
                    self.from = self.world.robot.at;
                }
                Event::Written | Event::Rubbed | Event::SetOff => self.wrong = None,
                Event::RoomStarted => {
                    self.wrong = None;
                    self.doors.clear();
                }
                _ => {}
            }
        }
        if self.world.phase == Phase::Running && self.from != self.world.robot.at {
            self.gone += 100.0 * STEP / self.world.pace();
        }
        self.doors.resize(self.world.room.doors.len(), 0.0);
        for (k, open) in self.doors.iter_mut().enumerate() {
            let to = f32::from(u8::from(self.world.is_open(k)));
            *open += (to - *open).clamp(-4.0 * STEP, 4.0 * STEP);
        }
        self.effects.step(STEP);
    }

    /// Where the robot is just now, and how it looks.
    fn spot(&self) -> Spot {
        let world = &self.world;
        let Robot { at, way } = world.robot;
        let (mut x, mut y) = (at.0 as f32, at.1 as f32);
        let mut pose = Pose::facing(way, Mood::Calm, self.time);
        pose.gone = self.gone;
        match world.phase {
            Phase::Running => {
                pose.works = true;
                let t = (world.doing / world.pace()).min(1.0);
                if world.bumped.is_some() {
                    // Into it, and back again.
                    let lunge = 0.3 * (t * std::f32::consts::PI).sin();
                    let next = way.from(at);
                    x += (next.0 - at.0) as f32 * lunge;
                    y += (next.1 - at.1) as f32 * lunge;
                } else {
                    let left = 1.0 - (t * 1.12).min(1.0);
                    x += (self.from.0 - at.0) as f32 * left;
                    y += (self.from.1 - at.1) as f32 * left;
                }
            }
            Phase::Sitting | Phase::Swapping | Phase::Lost => {
                pose.sat = (world.phase_time * 5.0).min(1.0);
                // It turns to us, so that its face can be seen.
                pose.way = Way::Down;
                pose.mood = match world.stumble {
                    _ if world.phase != Phase::Sitting => Mood::Asleep,
                    Stumble::Wall | Stumble::ShutDoor => Mood::Dizzy,
                    Stumble::NoMoreOrders => Mood::Puzzled,
                    Stumble::TiredOut => Mood::Asleep,
                };
            }
            Phase::Charging | Phase::Won => {
                pose.way = Way::Down;
                pose.mood = Mood::Glad;
                pose.works = true;
            }
            Phase::Arriving | Phase::Writing => {}
        }
        Spot { x, y, pose }
    }

    /// What the robot says when it sits down, over its head.
    fn speak(&self, ink: &mut Ink, letters: &Lettering, spot: &Spot) {
        if self.world.phase != Phase::Sitting || self.world.phase_time < 0.15 {
            return;
        }
        let text = match self.world.stumble {
            Stumble::Wall => "OUCH! A WALL",
            Stumble::ShutDoor => "IT IS SHUT",
            Stumble::NoMoreOrders if self.world.robot.at == self.world.room.charger => {
                "MORE BOLTS!"
            }
            Stumble::NoMoreOrders => "WHAT NEXT?",
            Stumble::TiredOut => "I AM TIRED",
        };
        let plan = Plan::of(&self.world.room);
        let style = Style::new(24.0, SOOT).weight(0.2).spread(0.03).centred();
        let size = vec2(letters.width(text, &style) + 38.0, 50.0);
        let head = plan.middle(spot.x, spot.y) - vec2(0.0, plan.cell * 0.78);
        let left = (head.x - size.x / 2.0).clamp(12.0, 806.0 - size.x);
        // Under its feet, if there is no room over its head.
        let above = head.y - size.y - 14.0 > 8.0;
        let (top, tip, base) = if above {
            (head.y - size.y - 14.0, head.y, head.y - 16.0)
        } else {
            let foot = head.y + plan.cell * 1.2;
            (foot + 14.0, foot, foot + 16.0)
        };
        let corner = vec2(left, top);
        ink.convex(&plate(corner + vec2(4.0, 5.0), size, 11.0), fade(SOOT, 0.4));
        ink.convex(&plate(corner, size, 11.0), WHITE);
        ink.convex(
            &[
                vec2(head.x - 11.0, base),
                vec2(head.x + 11.0, base),
                vec2(head.x, tip),
            ],
            WHITE,
        );
        letters.write(ink, text, corner + vec2(size.x / 2.0, 13.0), &style);
    }

    /// Words across the middle of the room, when there is something to say.
    fn sign(&self, ink: &mut Ink, letters: &Lettering) {
        let world = &self.world;
        let room = format!("ROOM {} OF {ROOMS}", world.number);
        let (large, small) = match world.phase {
            Phase::Arriving if world.room.doors.is_empty() && world.room.bolts.is_empty() => {
                (room.as_str(), "TAKE THE ROBOT TO ITS CHARGER")
            }
            Phase::Arriving => (room.as_str(), "BOLTS FIRST, THEN THE CHARGER"),
            Phase::Swapping => ("BATTERY SPENT", "HERE IS A DIFFERENT ROOM"),
            _ => return,
        };
        let size = vec2(620.0, 126.0);
        let corner = vec2(412.0 - size.x / 2.0, 262.0);
        panel(ink, corner, size, NIGHT);
        for (text, y, height, colour) in [(large, 26.0, 42.0, GOLD), (small, 84.0, 19.0, PAPER)] {
            let style = Style::new(height, colour)
                .weight(0.2)
                .spread(0.03)
                .centred();
            raised(
                ink,
                letters,
                text,
                vec2(412.0, corner.y + y),
                &style,
                pressed(),
            );
        }
    }
}

impl Act for RobotOrders {
    const FOLDER: &'static str = "robot-orders";
    const SKILLS: [&'static str; 5] = NAMES;
    const KEYS: &'static [(&'static str, &'static str)] = &[
        ("ARROWS", "WRITE ORDERS"),
        ("ENTER", "GO"),
        ("BACKSPACE", "RUB OUT"),
        ("A D", "MOVE ALONG"),
        ("MOUSE", "CLICK IT ALL"),
        ("P", "PAUSE"),
        ("M", "SOUND"),
        ("F11", "FULL SCREEN"),
    ];
    const THEME: Theme = Theme {
        ink: PAPER,
        paper: NIGHT,
        shade: hex(0x3d2f92),
        accent: CORAL,
        lit: hex(0xffa060),
        bright: WHITE,
    };
    const MOUSE: bool = true;

    type Props = ();

    fn props(_testing: bool) {}

    fn new(level: u8, seed: u64, (): &()) -> Self {
        let world = World::new(level, seed);
        Self {
            from: world.robot.at,
            world,
            seed,
            effects: Effects::default(),
            waiting: VecDeque::new(),
            gone: 0.0,
            doors: Vec::new(),
            lit: None,
            wrong: None,
            time: 0.0,
        }
    }

    fn play(&mut self, keys: &Keys, steps: u32, audio: &mut Audio) {
        if let Some(edit) = edit_for(&self.world, keys)
            && self.waiting.len() < QUEUE
        {
            self.waiting.push_back(edit);
        }
        for _ in 0..steps {
            let edit = self.waiting.pop_front();
            self.step(&Input { edit }, audio);
        }
    }

    fn autopilot(&self) -> Keys {
        let player = Player::steady(self.world.skill.level, self.seed);
        keys_for(player.decide(&self.world).edit)
    }

    fn give_up(&self) -> Keys {
        // Gets a few rooms right first.
        let player = if self.world.number < 4 {
            Player::steady(self.world.skill.level, self.seed)
        } else {
            Player::hopeless(self.seed)
        };
        keys_for(player.decide(&self.world).edit)
    }

    fn is_finished(&self) -> bool {
        self.world.is_finished()
    }

    fn is_won(&self) -> bool {
        self.world.phase == Phase::Won
    }

    fn score(&self) -> u32 {
        self.world.score
    }

    fn shake(&self) -> Vec2 {
        let size = self.effects.shake * self.effects.shake * 6.0;
        vec2(noise(1, self.time * 24.0), noise(2, self.time * 24.0)) * size
    }

    fn draw_title(ink: &mut Ink, letters: &Lettering, (): &(), time: f32) {
        screens::title(ink, letters, time);
    }

    fn draw_scene(&self, ink: &mut Ink, letters: &Lettering, (): &()) {
        room::sky(ink, palette(self.world.number), self.time);
        let spot = self.spot();
        room::room(ink, &self.world, &spot, &self.doors, self.time);
        self.effects.draw(ink, letters);
        self.speak(ink, letters, &spot);
    }

    fn draw_front(&self, ink: &mut Ink, letters: &Lettering, (): &()) {
        Desk {
            letters,
            world: &self.world,
            wrong: self.wrong,
            time: self.time,
        }
        .draw(ink);
        self.sign(ink, letters);
    }

    fn draw_end(&self, ink: &mut Ink, letters: &Lettering, (): &(), age: f32) {
        if self.is_won() {
            screens::won(ink, letters, &self.world, age);
        } else {
            screens::lost(ink, letters, &self.world, age);
        }
    }

    fn draw_icon(ink: &mut Ink, _letters: &Lettering, (): &()) {
        screens::icon(ink);
    }
}
