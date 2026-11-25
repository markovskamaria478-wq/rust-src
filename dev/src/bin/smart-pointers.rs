use crate::List::{Cons, Nil};

enum List {
    Cons(i32, Box<List>), // stores the value indirectly by storing a pointer to the value instead
    Nil,                  // base case
}

enum Message {
    Quit,
    Move { x: i32, y: i32},
    Write(String),
    ChangeColor(i32, i32, i32),
}

impl List {
    fn length(&self) -> i32 {
        match self {
            Cons(_, tail) => 1 + tail.length(),
            Nil => 0,
        }
    }

    fn prepand(self, x: i32) -> List {
        Cons(x, Box::new(self))
    }
}

fn main() {
    let b = Box::new(5);
    println!("b = {}", *b);
    println!("b = {}", b);
    println!("Stack address = {:p}", &b);
    let heap_addr = &*b as *const i32; // raw pointer
    println!("Heap address: {:p}", heap_addr);

    assert_eq!(5, *b);

    // recursive data type: cons list
    let mut list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    list = list.prepand(4);
    dbg!(list.length());

    assert_eq!(size_of::<Message>(), 24);
}
