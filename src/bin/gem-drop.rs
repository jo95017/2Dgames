fn main() {
    retro2d::shared::arcade::main::<retro2d::gem_drop_view::GemDrop>(
        "Gem Drop",
        include_bytes!("../../packaging/gem-drop/gem-drop.png"),
    );
}
