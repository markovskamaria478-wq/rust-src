// https://www.alibabacloud.com/blog/600132

fn main() {
    let a: (char, u8, i32) = ('c', u8::MAX, i32::MAX); // 4 + 1 + 4 bytes
    let size = size_of::<(char, u8, i32)>();
    let alignment = align_of::<(char, u8, i32)>();

    println!("size: {size}, alignment: {alignment}"); // padding equals 3 bytes

    let a: i8 = 8;
    let b = &a;
    let b_size = size_of::<&i8>(); // 8 bytes on a 64-bit machine

    println!("size of b: {}", b_size);
    println!("stack data address of b: {:p}", b);

    let arr: [u8; 3] = [1, 2, 3];
    let vec = vec![1, 2, 3];

    println!("stack data address of arr: {:p}", &arr);
    println!("stack metadata address of vec: {:p}", &vec); // ptr + cap + len (each 1 machine word wide)
    println!("heap data address of vec: {:p}", vec.as_ptr());

    // slices (fat pointers)
    let slice_1 = &arr[0..2]; // ptr (1 machine word) pointing to an address allocated on the stack, len (1 machine word)
    let slice_2 = &vec[0..2]; // ptr (1 machine word) pointing to an address allocated on the heap, len (1 machine word)

    // String, str, and &str (fat pointer)
    let s1 = String::from("Hello"); // a package of Vec; ptr + cap + len
    let s2 = "str"; // a pointer (1 machine word) pointing to static memory segment storing s2's data and a length (1 machine word)
    let slice_s1 = &s1[1..3];
}