fn main() {
    // Its icon is made when it is packaged. Until then the window has the usual one.
    retro2d::shared::arcade::main::<retro2d::creature_detective_view::CreatureDetective>(
        "Creature Detective",
        &[],
    );
}
