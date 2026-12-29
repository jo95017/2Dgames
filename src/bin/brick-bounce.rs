fn main() {
    retro2d::shared::arcade::main::<retro2d::brick_bounce_view::BrickBounce>(
        "Brick Bounce",
        include_bytes!("../../packaging/brick-bounce/brick-bounce.png"),
    );
}
