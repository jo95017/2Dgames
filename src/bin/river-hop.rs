fn main() {
    retro2d::shared::arcade::main::<retro2d::river_hop_view::RiverHop>(
        "River Hop",
        include_bytes!("../../packaging/river-hop/river-hop.png"),
    );
}
