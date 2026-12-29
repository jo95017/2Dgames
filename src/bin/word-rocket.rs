fn main() {
    retro2d::shared::arcade::main::<retro2d::word_rocket_view::WordRocket>(
        "Word Rocket",
        include_bytes!("../../packaging/word-rocket/word-rocket.png"),
    );
}
