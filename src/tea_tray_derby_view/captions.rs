//! What the goose with the microphone says. It is never short of a word, but it says few at
//! a time.

use super::goose::Spirits;
use super::kitten::CATS;
use crate::shared::random::hash;
use crate::tea_tray_derby::{Event, Kind, Phase, World};

/// Seconds that a remark is shown for.
pub const SHOWN: f32 = 2.6;
/// Seconds of quiet that it can bear.
const PATIENCE: f32 = 7.0;

pub struct Remark {
    pub text: String,
    pub spirits: Spirits,
    pub age: f32,
    /// Which side of the picture it is on: -1 is left. It keeps clear of the player.
    pub side: f32,
    /// A greater one cuts a lesser one short.
    weight: u8,
}

#[derive(Default)]
pub struct Captions {
    pub now: Option<Remark>,
    quiet: f32,
    count: i64,
}

/// What it says about each mountain when nothing else is going on.
const ASIDES: [[&str; 3]; 8] = [
    [
        "I COULD SWIM IN THAT COCOA",
        "ONE MARSHMALLOW EACH, PLEASE",
        "LOVELY DAY FOR SLIDING OFF",
    ],
    [
        "THOSE LONG JOHNS ARE MINE",
        "MIND THE SOCKS",
        "MY VEST HAS GONE SOLID",
    ],
    [
        "THE UPSIDE DOWN ONE GETS MY VOTE",
        "NO LICKING THE SNOWMEN",
        "WHO PUT A CAT IN FOR IT?",
    ],
    [
        "ALL THE LANTERNS ARE LIT. SO IS MY HAT",
        "SSSH. THE MOON IS ASLEEP",
        "IS THAT FISH ON FIRE?",
    ],
    [
        "SORRY ABOUT YOUR ROOF, MADAM",
        "THERE IS A VILLAGE UNDER HERE",
        "SOMEBODY IS IN THAT CHIMNEY",
    ],
    [
        "AND A ONE, AND A TWO, AND A HONK",
        "THE DRUM HAS A GOOSE ON IT. CORRECT",
        "TUBA! MORE TUBA!",
    ],
    [
        "THE JELLY IS WATCHING US",
        "I HAVE EATEN THE SECOND CAKE",
        "NO SPOONS ON THE COURSE",
    ],
    [
        "THIS IS THE BIG ONE. HOLD MY HAT",
        "THE SWAN IS ONLY ICE. I ASKED",
        "I HAVE COME OVER ALL FEATHERY",
    ],
];

impl Captions {
    fn say(&mut self, text: String, spirits: Spirits, weight: u8, side: f32) {
        let busy = self
            .now
            .as_ref()
            .is_some_and(|now| now.age < 1.5 && now.weight >= weight);
        if !busy {
            self.now = Some(Remark {
                text,
                spirits,
                age: 0.0,
                side,
                weight,
            });
            self.quiet = 0.0;
        }
    }

    fn pick<'a>(&mut self, from: &[&'a str]) -> &'a str {
        // Goes round them from a place that chance decides, so that none comes twice running.
        self.count += 1;
        from[(self.count as usize + (hash(7, self.count / 16) * 8.0) as usize) % from.len()]
    }

    /// `side` is the one that the player is not on. Returns whether it has just begun to say
    /// something.
    pub fn react(&mut self, event: &Event, world: &World, side: f32) -> bool {
        use Spirits::{Aghast, Merry, Wild};
        let before = self.count;
        let name = |who: usize| CATS[who].name;
        match *event {
            Event::RunStarted => self.now = None,
            Event::Go => {
                let text = self.pick(&[
                    "AND THEY'RE OFF! SO IS MY HAT!",
                    "GO ON, GO ON, GO ON!",
                    "DOWN THEY COME!",
                ]);
                self.say(text.into(), Wild, 3, side);
            }
            Event::Tumbled { who: None, on } => {
                let text = match on {
                    Kind::Tree => self.pick(&[
                        "THAT TREE WAS THERE ALL ALONG",
                        "TIMBER! WELL, KITTEN",
                        "A HUG FOR THE TREE. NICE",
                    ]),
                    Kind::Rock => self.pick(&[
                        "ROCK ONE, KITTEN NIL",
                        "THE ROCK IS FINE, THANK YOU",
                        "WHO LEFT THAT ROCK OUT?",
                    ]),
                    Kind::Goose => self.pick(&[
                        "THAT WAS MY COUSIN!",
                        "HONK! I SAY! HONK!",
                        "AUNTIE! ARE YOU ALL RIGHT?",
                    ]),
                };
                self.say(text.into(), Aghast, 4, side);
            }
            Event::Tumbled { who: Some(who), .. } if near(world, who) => {
                let text = self.pick(&[
                    "HEAD OVER TAIL!",
                    "HAS FOUND SOMETHING HARD!",
                    "WILL FEEL THAT AT TEA!",
                ]);
                self.say(format!("{} {text}", name(who)), Aghast, 2, side);
            }
            Event::Overtook { who } => {
                let text = self.pick(&[
                    "IS LEFT IN THE SNOW!",
                    "HAS BEEN PASSED! OH MY!",
                    "WAS LOOKING THE OTHER WAY!",
                ]);
                self.say(format!("{} {text}", name(who)), Merry, 2, side);
            }
            Event::OvertakenBy { who } => {
                let text = match who {
                    0 => "PUDDING GOES BY. FAST ASLEEP",
                    1 => "LADY FLUFF WILL NOT QUEUE",
                    2 => "RIVET GOES BY WITH HIS EYES SHUT",
                    _ => "WAS THAT A DOOR? THAT WAS BOLT!",
                };
                self.count += 1;
                self.say(text.into(), Wild, 2, side);
            }
            Event::TookOff { who: None } => {
                let text = self.pick(&[
                    "A FLYING CAT! WHATEVER NEXT?",
                    "NO WINGS! AMATEUR!",
                    "UP IT GOES! WITH THE TRAY!",
                ]);
                self.say(text.into(), Wild, 3, side);
            }
            Event::IntoDeepSnow => {
                let text = self.pick(&[
                    "THAT IS NOT THE COURSE",
                    "STEER OUT! IT'S UP TO THE EARS!",
                    "ANYONE GOT A SPOON?",
                ]);
                self.say(text.into(), Aghast, 3, side);
            }
            Event::ThroughGate { .. } => {
                let text = self.pick(&[
                    "BETWEEN THE FLAGS! LOVELY!",
                    "WHOOSH! HOLD THE TEAPOT!",
                    "THREADED LIKE A NEEDLE!",
                ]);
                self.say(text.into(), Merry, 1, side);
            }
            Event::Bumped {
                hard, who: None, ..
            } if hard > 0.5 => {
                let text = self.pick(&[
                    "TEA TRAYS AT DAWN!",
                    "DONK! PARDON ME!",
                    "NO SHOVING AT THE BACK!",
                ]);
                self.say(text.into(), Merry, 1, side);
            }
            Event::Finished { place, .. } => {
                let text = match place {
                    1 => "FIRST! I NEVER DOUBTED IT! MUCH!",
                    2 | 3 => "HOME IN STYLE! COCOA FOR ALL!",
                    _ => "HOME, AND ONLY SLIGHTLY DAMP!",
                };
                self.count += 1;
                self.say(text.into(), Wild, 5, side);
            }
            Event::FellShort => {
                let text = if world.trays == 0 {
                    "THAT WAS THE LAST TRAY. OH DEAR"
                } else {
                    "TOO SLOW! FETCH ANOTHER TRAY!"
                };
                self.count += 1;
                self.say(text.into(), Aghast, 5, side);
            }
            _ => {}
        }
        self.count != before && self.now.as_ref().is_some_and(|now| now.age == 0.0)
    }

    pub fn step(&mut self, world: &World, side: f32, dt: f32) {
        if let Some(now) = &mut self.now {
            now.age += dt;
            if now.age > SHOWN {
                self.now = None;
            }
        }
        self.quiet += dt;
        if self.quiet > PATIENCE && world.phase == Phase::Racing {
            let text = self.pick(&ASIDES[world.number - 1]);
            self.say(text.into(), Spirits::Merry, 0, side);
        }
    }
}

/// Whether the player can see one of the others.
fn near(world: &World, who: usize) -> bool {
    let apart = world.rivals[who].sled.along - world.player.along;
    (-200.0..600.0).contains(&apart)
}
