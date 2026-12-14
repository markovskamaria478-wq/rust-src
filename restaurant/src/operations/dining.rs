pub fn eat_at_restaurant() {
    // absolute paths
    use crate::front_of_house::hosting::seat_at_table;
    use crate::front_of_house::serving::take_order;

    seat_at_table();
    take_order();

    // relative paths
    super::super::front_of_house::hosting::seat_at_table();
    super::super::front_of_house::serving::take_order();
}
