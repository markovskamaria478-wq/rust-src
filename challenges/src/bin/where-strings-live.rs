fn main() {
    let s_static = "hello";
    println!("static memory address: {:p}", s_static.as_ptr());
    println!("s_static variable on the stack: {:p}", &s_static);

    let s_owned = String::from("hello");
    let s_heap: &str = &s_owned;
    println!("s_heap heap address: {:p}", s_heap.as_ptr());
    println!("s_owned heap address: {:p}", s_owned.as_ptr());
    println!("string header on the stack: {:p}", &s_owned);
    println!("s_heap variable on the stack: {:p}", &s_heap);

    let s_bytes = *b"abcdefg";
    let s_stack = std::str::from_utf8(&s_bytes).unwrap();
    println!("stack memory address: {:p}", s_stack.as_ptr());
    println!("s_stack variable on the stack: {:p}", &s_stack);
}
