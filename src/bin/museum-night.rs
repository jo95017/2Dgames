fn main() {
    retro2d::shared::arcade::main::<retro2d::museum_night_view::MuseumNight>(
        "Museum Night",
        // The icon is not packaged yet, and none is shown without one.
        &[],
    );
}
