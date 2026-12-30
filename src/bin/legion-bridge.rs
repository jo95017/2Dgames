fn main() {
    retro2d::shared::arcade::main::<retro2d::legion_bridge_view::LegionBridge>(
        "Legion Bridge",
        include_bytes!("../../packaging/legion-bridge/legion-bridge.png"),
    );
}
