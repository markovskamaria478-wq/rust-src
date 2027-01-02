#[derive(Debug)]
struct Point<T: Copy, U: std::marker::Copy> {
    x: T,
    y: U,
}

impl<T: std::marker::Copy, U: std::marker::Copy> Point<T, U> {
    fn x(&self) -> &T {
        &self.x
    }
}

impl Point<f32, f32> {
    fn distance_from_origin(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

impl<X1: std::marker::Copy, Y1: std::marker::Copy> Point<X1, Y1> {
    fn mixup<X2: std::marker::Copy, Y2: std::marker::Copy>(
        &self,
        other: &Point<X2, Y2>,
    ) -> Point<X1, Y2> {
        Point {
            x: self.x,
            y: other.y,
        }
    }
}

fn main() {
    let list = vec![10, 20, 18, 12, 9, 0, 40];
    let result = largest(&list);
    println!("The largest number is: {result}");

    let list = vec![102, 34, 6000, 89, 54, 2, 43, 8];
    let result = largest(&list);
    println!("The largest number is: {result}");

    let chars = vec!['H', 'e', 'l', 'l', 'o', '!'];
    largest_with_max_by_key(&chars);

    let p1 = Point { x: 8, y: 10.0 };
    println!("p1.x() : {}", p1.x());

    let p2 = Point { x: 1.0, y: 2.0 };

    let distance = p2.distance_from_origin();
    println!("p2.distance_from_origin() : {}", distance);

    let p3 = p1.mixup(&p2);
    println!("p1.mixup(&p2) : {:?}", p3);
    println!("p1: {p1:?}");
    println!("p2: {p2:?}");
}

fn largest<T: Ord>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for num in list {
        if num > largest {
            largest = num;
        }
    }
    largest
}

fn largest_with_max_by_key<T: Ord + std::fmt::Display>(list: &[T]) {
    if let Some(largest) = list.iter().max_by_key(|&el| el) {
        println!("The largest item is: {largest}");
    }
}
