fn main() {
    retro2d::shared::arcade::main::<retro2d::creature_detective_view::CreatureDetective>(
        "Creature Detective",
        include_bytes!("../../packaging/creature-detective/creature-detective.png"),
    );
}
