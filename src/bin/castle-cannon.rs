fn main() {
    retro2d::shared::arcade::main::<retro2d::castle_cannon_view::CastleCannon>(
        "Castle Cannon",
        include_bytes!("../../packaging/castle-cannon/castle-cannon.png"),
    );
}
