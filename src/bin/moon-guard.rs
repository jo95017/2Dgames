fn main() {
    retro2d::shared::arcade::main::<retro2d::moon_guard_view::MoonGuard>(
        "Moon Guard",
        include_bytes!("../../packaging/moon-guard/moon-guard.png"),
    );
}
