fn main() {
    retro2d::shared::arcade::main::<retro2d::fairy_lights_view::FairyLights>(
        "Fairy Lights",
        include_bytes!("../../packaging/fairy-lights/fairy-lights.png"),
    );
}
