fn main() {
    retro2d::shared::arcade::main::<retro2d::clean_plate_view::CleanPlate>(
        "Clean Plate",
        include_bytes!("../../packaging/clean-plate/clean-plate.png"),
    );
}
