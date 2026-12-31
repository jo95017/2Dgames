fn main() {
    retro2d::shared::arcade::main::<retro2d::stamp_mystery_view::StampMystery>(
        "The Stamp Mystery",
        include_bytes!("../../packaging/stamp-mystery/stamp-mystery.png"),
    );
}
