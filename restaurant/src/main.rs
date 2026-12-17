// mod operations;

use restaurant::start_shift;
use restaurant::operations::dining::eat_at_restaurant;
use restaurant::front_of_house::hosting;

fn main() {
    start_shift();
    eat_at_restaurant();
    // hosting::add_to_waitlist();
    restaurant::closing::close_the_door();

    restaurant::read_review();
    // restaurant::leave_review();
}

mod customer {
    pub fn eat_at_restaurant() {
        super::hosting::add_to_waitlist();
    }
}