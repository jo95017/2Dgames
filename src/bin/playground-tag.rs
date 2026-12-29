fn main() {
    retro2d::shared::arcade::main::<retro2d::playground_tag_view::PlaygroundTag>(
        "Playground Tag",
        include_bytes!("../../packaging/playground-tag/playground-tag.png"),
    );
}
