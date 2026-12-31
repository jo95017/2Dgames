fn main() {
    retro2d::shared::arcade::main::<retro2d::tile_palace_view::TilePalace>(
        "Tile Palace",
        include_bytes!("../../packaging/tile-palace/tile-palace.png"),
    );
}
