fn main() {
    retro2d::shared::arcade::main::<retro2d::museum_night_2_view::MuseumNight>(
        "Museum Night II",
        include_bytes!("../../packaging/creature-detective/creature-detective.png"),
    );
}
