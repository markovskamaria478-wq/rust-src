mod rental {
    use ordered_float::{FloatIsNan, NotNan};

    #[derive(Debug)]
    pub struct Listing {
        pub id: String,
        pub name: String,
        pub status: Status,
        pub rating: NotNan<f64>,
    }

    impl Listing {
        pub fn new(id: String, name: String, status: Status, rating: NotNan<f64>) -> Self {
            Listing {
                id,
                name,
                status,
                rating,
            }
        }
    }

    #[derive(Debug)]
    pub enum Status {
        Available,
        Booked,
        Maintenance,
    }

    pub enum ListingError {
        BadFormat,
        EmptyId,
        EmptyName,
        EmptyStatus,
        UnknownStatus,
        EmptyRating,
        InvalidRating,
        UnavailableListing,
    }

    impl From<FloatIsNan> for ListingError {
        fn from(_value: FloatIsNan) -> Self {
            ListingError::InvalidRating
        }
    }
}

use ordered_float::NotNan;
use rental::{Listing, ListingError, Status};

fn parse_line(listing: &str) -> Result<Listing, ListingError> {
    let mut iter = listing.splitn(5, "|");
    let [Some(id), Some(name), Some(status), Some(rating), None] =
        std::array::from_fn(|_| iter.next())
    else {
        return Err(ListingError::BadFormat);
    };
    let id = id.trim();
    if id.is_empty() {
        return Err(ListingError::EmptyId);
    }
    let name = name.trim();
    if name.is_empty() {
        return Err(ListingError::EmptyName);
    }
    let status = match status {
        "AVAILABLE" => Status::Available,
        "BOOKED" => return Err(ListingError::UnavailableListing),
        "MAINTENANCE" => return Err(ListingError::UnavailableListing),
        _ => return Err(ListingError::UnknownStatus),
    };
    let Ok(rating) = rating.parse::<f64>() else {
        return Err(ListingError::InvalidRating);
    };
    if rating < 0_f64 || rating > 5_f64 {
        return Err(ListingError::InvalidRating);
    }
    let rating = NotNan::new(rating)?;
    let listing = Listing::new(id.to_owned(), name.to_owned(), status, rating);
    Ok(listing)
}

fn find_first_available(listings: &Vec<&str>) -> Option<Listing> {
    listings
        .iter()
        .filter_map(|&listing| parse_line(listing).ok())
        .max_by_key(|listing| listing.rating)
}

fn main() {
    let clean_data = vec![
        "PROP-201|Pinecrest Cabin|AVAILABLE|4.65",
        "PROP-202|Grand Harbor Penthouse|BOOKED|4.99",
        "PROP-203|Sunny Dune Cottage|AVAILABLE|4.90",
        "PROP-204|Central Art Loft|MAINTENANCE|4.80",
        "PROP-205|Royal Summit Chalet|AVAILABLE|5.00",
    ];

    let mixed_data = vec![
        "PROP-101|Cozy Mountain Cabin|AVAILABLE|4.85",
        "PROP-102|Downtown Luxury Loft|BOOKED|4.98",
        "PROP-103|Seaside Villa|AVAILABLE|5.40",
        "PROP-104||AVAILABLE|4.50",
        "PROP-105|Lakeside Cottage|AVAILABLE|not_a_number",
        "PROP-106|Urban Studio|MAINTENANCE|4.20",
        "PROP-107|Historic Townhouse|AVAILABLE|-1.20",
        "PROP-108|Forest Treehouse|UNKNOWN_STATUS|4.75",
        "PROP-109|Sunny Beachfront Condo|AVAILABLE|4.92",
        "PROP-110|Incomplete Record|AVAILABLE",
        "PROP-111|Alpine Chalet|AVAILABLE|4.92",
        "PROP-112|Desert Oasis|AVAILABLE|NaN",
    ];

    if let Some(highest_rated_rental) = find_first_available(&clean_data) {
        println!("The highest-rated available rental is: {highest_rated_rental:#?}");
    } else {
        println!("No available rentals found");
    }

    if let Some(highest_rated_rental) = find_first_available(&mixed_data) {
        println!("The highest-rated available rental is: {highest_rated_rental:#?}");
    } else {
        println!("No available rentals found");
    }
}
