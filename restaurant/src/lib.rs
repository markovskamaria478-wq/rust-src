pub mod operations;

mod front_of_house {
    pub mod hosting {
        fn add_to_waitlist() {}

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

pub use operations::dining::eat_at_restaurant;

pub fn start_shift() {
    eat_at_restaurant();
}
