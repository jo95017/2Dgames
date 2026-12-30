fn main() {
    retro2d::shared::arcade::main::<retro2d::robot_orders_view::RobotOrders>(
        "Robot Orders",
        include_bytes!("../../packaging/robot-orders/robot-orders.png"),
    );
}
