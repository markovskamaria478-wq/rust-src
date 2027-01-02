use aggregator::Summary;
use aggregator::{notify, notify_with_trait_bound};
use aggregator::{Point, SocialPost};

mod aggregator {
    use std::fmt::{Debug, Display};

    pub trait Summary {
        fn summarize_author(&self) -> String;

        fn summarize(&self) -> String {
            format!("(Read more from {}...)", self.summarize_author())
        }
    }

    pub struct SocialPost {
        category: Categories,
        text: String,
        author: String,
    }

    enum Categories {
        NewPost,
        Repost,
        Reply,
    }

    impl Summary for SocialPost {
        // fn summarize(&self) -> String {
        //     self.text.split_terminator('.').next().unwrap().to_owned()
        // }
        fn summarize_author(&self) -> String {
            format!("@{}", self.author)
        }
    }

    impl Default for SocialPost {
        fn default() -> Self {
            SocialPost {
                category: Categories::NewPost,
                text: "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod \
                       tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim \
                       veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea \
                       commodo consequat. Duis aute irure dolor in reprehenderit in voluptate \
                       velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat \
                       cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id \
                       est laborum."
                    .to_owned(),
                author: "John Doe".to_owned(),
            }
        }
    }

    pub fn notify(item: &(impl Summary + Default)) {
        println!("Breaking news! {}", item.summarize())
    }

    pub fn notify_with_trait_bound<T: Summary + Default>(item: &T) {
        println!("Breaking news! {}", item.summarize())
    }

    // where clause
    fn some_function<T, U>(t: &T, u: &U)
    where
        T: Display + Clone,
        U: Clone + Debug,
    {
    }

    pub struct Point<T, U> {
        pub x: T,
        pub y: U,
    }

    impl<T: Display, U: Display> Point<T, U> {
        pub fn coords(&self) {
            println!("({}, {})", self.x, self.y)
        }
    }

    // blanket implementation
    impl<T, U> Default for Point<T, U>
    where
        T: Default,
        U: Default,
    {
        fn default() -> Self {
            Point {
                x: T::default(),
                y: U::default(),
            }
        }
    }
}

fn main() {
    let post = SocialPost::default();
    let summary = post.summarize();
    println!("{summary}");

    notify(&post);
    notify_with_trait_bound(&post);

    let p1 = Point { x: 1, y: 2 };
    p1.coords();
    let p2 = Point::<i32, i32>::default();
    p2.coords();
}
