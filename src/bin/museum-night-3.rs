fn main() {
    retro2d::shared::arcade::main::<retro2d::museum_night_3_view::MuseumNight>(
        "Museum Night III",
        include_bytes!("../../packaging/museum-night-3/museum-night-3.png"),
    );
}
