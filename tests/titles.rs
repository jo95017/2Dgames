//! The games' names on their title screens, in lettering of their own. No window is needed.

use macroquad::math::{Vec2, vec2};
use retro2d::shared::ink::{Ink, Print};
use retro2d::{
    creature_detective_view, fairy_lights_view, legion_bridge_view, moon_cheese_view, petrel_view,
    picnic_chess_view, river_hop_view, robot_orders_view, snail_trail_view, tea_tray_derby_view,
    tile_palace_view,
};

struct Name {
    game: &'static str,
    draw: fn(&mut Ink),
    /// Beyond here to the right the high scores do not hide it, or somebody is in the way.
    right: f32,
    /// Below here are the subtitle, the menu or somebody's hat.
    bottom: f32,
    /// A name narrower than this leaves a gap where the old one was.
    wide: f32,
}

const NAMES: [Name; 11] = [
    Name {
        game: "Creature Detective",
        draw: creature_detective_view::title::name,
        right: 582.0,
        bottom: 246.0,
        wide: 500.0,
    },
    Name {
        game: "Fairy Lights",
        draw: fairy_lights_view::title::name,
        right: 582.0,
        bottom: 370.0,
        wide: 480.0,
    },
    Name {
        game: "Legion Bridge",
        draw: legion_bridge_view::title::name,
        right: 520.0,
        bottom: 290.0,
        wide: 400.0,
    },
    Name {
        game: "Moon Cheese",
        draw: moon_cheese_view::title::name,
        right: 582.0,
        bottom: 286.0,
        wide: 420.0,
    },
    Name {
        game: "Picnic Chess",
        draw: picnic_chess_view::title::name,
        right: 550.0,
        bottom: 306.0,
        wide: 415.0,
    },
    Name {
        game: "River Hop",
        draw: river_hop_view::title::name,
        right: 550.0,
        bottom: 310.0,
        wide: 420.0,
    },
    Name {
        game: "Robot Orders",
        draw: robot_orders_view::title::name,
        right: 582.0,
        bottom: 370.0,
        wide: 480.0,
    },
    Name {
        game: "Snail Trail",
        draw: snail_trail_view::title::name,
        right: 550.0,
        bottom: 370.0,
        wide: 320.0,
    },
    Name {
        game: "Storm Petrel",
        draw: petrel_view::title::name,
        right: 582.0,
        bottom: 310.0,
        wide: 480.0,
    },
    Name {
        game: "Tea Tray Derby",
        draw: tea_tray_derby_view::title::name,
        right: 560.0,
        bottom: 314.0,
        wide: 440.0,
    },
    Name {
        game: "Tile Palace",
        draw: tile_palace_view::title::name,
        right: 582.0,
        bottom: 334.0,
        wide: 460.0,
    },
];

fn printed(name: &Name) -> Print {
    Print::new(1.5, name.draw)
}

#[test]
fn a_name_fills_its_place_and_touches_nothing_near_it() {
    for name in &NAMES {
        let (low, high) = printed(name).bounds();
        let game = name.game;
        // The menu starts at 54, and the eye sees a few units of difference.
        assert!((low.x - 54.0).abs() < 4.0, "{game} starts at {}", low.x);
        // The high scores are laid over the name, and nothing may stick out.
        assert!(low.y > 52.0, "{game} starts at a height of {}", low.y);
        assert!(high.x < name.right, "{game} ends at {}", high.x);
        assert!(high.y < name.bottom, "{game} reaches down to {}", high.y);
        let size: Vec2 = high - low;
        let least = vec2(name.wide, 160.0);
        assert!(size.cmpge(least).all(), "{game} is too small: {size}");
    }
}

/// A title screen has the whole scene to draw as well.
#[test]
fn no_name_is_much_work_for_a_raspberry_pi() {
    for name in &NAMES {
        let corners = printed(name).corners();
        println!("{}: {corners}", name.game);
        assert!((500..=5_500).contains(&corners), "{}: {corners}", name.game);
    }
}
