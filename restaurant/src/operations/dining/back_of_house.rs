#[derive(Debug)]
pub struct Breakfast {
    pub toast: String,
    seasonal_fruit: String,
}

impl Breakfast {
    pub fn summer(toast: &str) -> Breakfast {
        Breakfast {
            toast: toast.to_owned(),
            seasonal_fruit: "peaches".to_owned(),
        }
    }
}

pub enum Appetizer {
    Soup,
    Salad,
}