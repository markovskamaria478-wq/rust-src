fn do_nothing(_: &String) {}

#[derive(Debug)]
struct User {
    name: String,
    password: String,
}

fn main() {
    // Using a String after it was moved into another variable:
    let s1 = String::from("Hello, Rust");
    let s2 = s1.clone();
    println!("{s1}");
    // I think the error will sound like: "borrow of moved value s1"
    // error[E0382]: borrow of moved value: `s1`
    // The rule that the compiler enforces is that there can only be one owner at a time.

    // Using a String after it was passed by value to a function:
    let s = String::from("hello");
    do_nothing(&s);
    println!("{s}");
    // I think the error will sound like: "borrow of moved value s"
    // Main part of the actual error: this parameter takes ownership of the value
    // Passing by value moves ownership, so the caller can't use the value afterwards.

    // Changing a value through an immutable reference:
    let mut x = String::from("hello");
    let r = &mut x;
    r.push('!');
    // The error that will occur is going to sound like: "cannot borrow an immutable reference as mutable"
    // error[E0596]: cannot borrow `*r` as mutable, as it is behind a `&` reference
    // The rule is simple: if you want to change a value of a variable, use a mutable reference instead of a shared one,
    // and declare the variable as `mut`.

    // Two mutable references to the same value alive at the same time:
    let mut y = String::from("test");
    let r1 = &mut y;
    let r2 = &mut y;
    // println!("{r1}");
    // This code will compile without any errors because references live until their last use,
    // so when the second reference was created, the first one was already dead.
    // To see an error, you need to use the first reference after the second one was created,
    // or use both of them at the same time:
    // cannot borrow `y` as mutable more than once at a time.

    // A shared reference and a mutable reference alive at the same time:
    let r3 = &y;
    let r4 = &mut y;
    // println!("{r3}");
    // A shared reference and a mutable reference to the same value can't both be alive at once,
    // and the error appears when the shared one is used after the mutable one is created:
    // cannot borrow `y` as mutable because it is also borrowed as immutable.

    // Using a reference after the value it points to was changed:
    let mut s = String::from("hello");
    let r = &s;
    s.push_str("bye");
    // println!("{r}");
    // I assume an error will sound like: "cannot borrow a mutable reference of a variable
    // because an immutable reference to this variable already exists"
    // error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
    // You can't change the value while a shared reference that will be used later still exists.

    // Moving a String field out of a struct that you only have a reference to:
    let user = User {
        name: "User".to_string(),
        password: "123Pass!".to_string(),
    };
    let r = &user;
    let name = r.name.clone();
    // I think the error will sound like: "Cannot take ownership of a field from a borrowed variable"
    // error[E0507]: cannot move out of `r.name` which is behind a shared reference
    // If `name` were of a `Copy` type (like a scalar), this error wouldn't occur.

    // Using a whole struct after moving one of its text fields out:
    let name = user.name;
    println!("{}", user.password);
    // println!("{:?}", user);
    // I think the error will sound like: "borrow of moved value user.name"
    // error[E0382]: borrow of partially moved value: `user`
    // A partial move makes the whole struct unusable, but the fields you didn't move can still be used one by one.
}
