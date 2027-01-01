fn main() {
    retro2d::shared::arcade::main::<retro2d::tea_tray_derby_view::TeaTrayDerby>(
        "Tea Tray Derby",
        include_bytes!("../../packaging/tea-tray-derby/tea-tray-derby.png"),
    );
}
