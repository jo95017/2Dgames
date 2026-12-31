fn main() {
    retro2d::shared::arcade::main::<retro2d::museum_night_view::MuseumNight>(
        "Museum Night",
        include_bytes!("../../packaging/creature-detective/creature-detective.png"),
    );
}
