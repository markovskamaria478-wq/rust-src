pub mod operations; 

mod reviews;

// pub use reviews::leave_review;

pub fn read_review() {
    let review = reviews::leave_review();
    println!("{review}")
}

pub mod front_of_house {
    pub mod opening {
        pub fn open_the_door() {
            println!("Door opened!");
        }
    }

    pub mod closing {
        pub fn close_the_door() {
            println!("Door closed!");
        }
    }

    pub mod hosting {
        pub fn add_to_waitlist() {}

        pub fn seat_at_table() {
            println!("Guest seated at table!");
        }
    }

    pub mod serving {
        pub fn take_order() {
            println!("Order taken!");
        }

        fn serve_order() {}

        fn take_payment() {}
    }
}

use crate::front_of_house::opening;
pub use crate::front_of_house::closing;

pub fn start_shift() {
    // crate::front_of_house::opening::open_the_door();
    opening::open_the_door();
    println!("Shift started!");
}
