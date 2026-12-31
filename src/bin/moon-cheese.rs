fn main() {
    retro2d::shared::arcade::main::<retro2d::moon_cheese_view::MoonCheese>(
        "Moon Cheese",
        include_bytes!("../../packaging/moon-cheese/moon-cheese.png"),
    );
}
