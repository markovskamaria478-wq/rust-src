fn main() {
    let mut s = String::new();
    println!("length capacity heap address");
    for c in "abcdefghi".chars() {
        s.push(c);
        println!("{}    {}    {:?}", s.len(), s.capacity(), s.as_ptr());
    }
    // I think that at the end of the loop the length will be 9 and the capacity will be 16.

    println!("********************************");

    let mut s2 = String::with_capacity(900);
    let spaces = " ".repeat(100); // 100 bytes
    println!("length capacity heap address");
    for _ in 0..9 {
        s2.push_str(&spaces);
        println!("{}    {}    {:?}", s2.len(), s2.capacity(), s2.as_ptr());
    }
    // The capacity in this example doesn't change (it stays at 900 bytes) because the length is always less than or equal to the capacity.

    // The capacity doubles, or it becomes equal to the number of bytes the variable needs if the doubled capacity doesn't
    // have enough space.

    // The length is the number of bytes in use on the heap;
    // the capacity is the total number of bytes allocated on the heap, including the unused ones.
    // The pointer, the length, and the capacity (each 8 bytes wide) live on the stack and the actual data lives in the heap memory.

    // Why can a reallocation invalidate a reference into the string? This links back to case 6 in B3.
    // A reference into a string points into its heap buffer. The space that was allocated on the heap before the capacity
    // was enlarged might not have enough room for the new data. In that case the memory allocator looks for a bigger block on
    // the heap and may move the data there, and the old pointer is then left pointing at the freed block of memory. Using it would be a
    // use-after-free, which Rust prevents at compile time with the borrow rules. That is the "cannot borrow as mutable because
    // it is also borrowed as immutable" error.
}