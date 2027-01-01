fn main() {
    retro2d::shared::arcade::main::<retro2d::picnic_chess_view::PicnicChess>(
        "Picnic Chess",
        include_bytes!("../../packaging/picnic-chess/picnic-chess.png"),
    );
}
