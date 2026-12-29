//! How hard each skill level plays.

/// Everything that changes with skill. Speeds are in squares a second.
#[derive(Debug, Clone, Copy)]
pub struct Skill {
    pub stars: u8,
    /// Length of a playtime, in seconds.
    pub clock: f32,
    pub marbles: usize,

    pub player_pace: f32,
    /// The others' pace while somebody else is it.
    pub flee_pace: f32,
    /// Another child's pace while they are it.
    pub chase_pace: f32,

    /// How near the player must be to tag somebody, and to be tagged.
    pub player_reach: f32,
    pub other_reach: f32,

    /// Share of their pace the others lose as the player's patience runs out.
    pub tiring: f32,
    /// How much chance there is in where the others run to, in squares.
    pub whim: f32,

    /// Seconds for each number while another child counts to three.
    pub count_beat: f32,
    /// Seconds the player may be it before a star goes.
    pub patience: f32,

    /// Squares added to the player's distance when another child chooses whom to chase.
    pub kindness: f32,
    /// Seconds after the count for which a player who has just tagged somebody is safe.
    pub shelter: f32,
    /// Seconds for which nobody hunts the player who has just been tagged or passed it on.
    pub mercy: f32,
    /// Longest another child chases the player before trying someone else.
    pub interest: f32,
    /// Seconds the player may hang about in one place before whoever is it comes for them.
    pub blind_eye: f32,
    /// Squares ahead of a runner that a chaser aims for.
    pub foresight: f32,
    /// How far the others notice whoever is it, as a share of their usual distance.
    pub wits: f32,
}

impl Skill {
    pub fn new(level: u8) -> Self {
        let t = f32::from(level.clamp(1, 5) - 1) / 4.0;
        let pick = |values: [f32; 5]| values[usize::from(level.clamp(1, 5)) - 1];
        let between = |easy: f32, hard: f32| easy + (hard - easy) * t;
        Self {
            stars: between(6.0, 3.0).round() as u8,
            clock: between(75.0, 60.0),
            marbles: between(30.0, 54.0).round() as usize,
            player_pace: between(4.4, 5.9),
            flee_pace: between(2.6, 5.3),
            // Always a little slower than the player, who can be cornered but not run down.
            chase_pace: pick([2.9, 3.6, 4.2, 4.6, 5.4]),
            player_reach: between(1.2, 0.7),
            other_reach: between(0.35, 0.7),
            tiring: between(0.9, 0.3),
            whim: between(12.0, 2.0),
            count_beat: between(0.9, 0.5),
            patience: between(40.0, 14.0),
            kindness: pick([8.0, 5.0, 3.0, 1.0, -2.0]),
            shelter: between(5.0, 1.5),
            mercy: pick([12.0, 10.0, 8.0, 6.0, 4.0]),
            interest: pick([6.0, 8.0, 11.0, 14.0, 20.0]),
            blind_eye: between(7.0, 2.0),
            foresight: between(0.0, 4.0),
            wits: between(0.6, 1.2),
        }
    }
}
