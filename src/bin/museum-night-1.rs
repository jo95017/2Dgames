fn main() {
    retro2d::shared::arcade::main::<retro2d::museum_night_1_view::MuseumNight>(
        "Museum Night I",
        include_bytes!("../../packaging/museum-night-1/museum-night-1.png"),
    );
}
