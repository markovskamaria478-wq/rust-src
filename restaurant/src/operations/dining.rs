mod back_of_house;

pub fn eat_at_restaurant() {
    // absolute paths
    use crate::front_of_house::hosting::seat_at_table;
    use crate::front_of_house::serving::take_order;

    seat_at_table();
    take_order();

    use back_of_house::Breakfast;

    let mut meal = Breakfast::summer("Rye");
    meal.toast = "Weat".to_owned();
    // meal.seasonal_fruit = "blueberries".to_owned();
    println!("Order ready: {:?}", meal);

    crate::read_review();

    let order1 = back_of_house::Appetizer::Salad;
    let order2 = back_of_house::Appetizer::Soup;
}
