fn main() {
    retro2d::shared::arcade::main::<retro2d::snail_trail_view::SnailTrail>(
        "Snail Trail",
        include_bytes!("../../packaging/snail-trail/snail-trail.png"),
    );
}
