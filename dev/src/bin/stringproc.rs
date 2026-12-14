use std::{collections::HashMap, fs};

fn char_to_bytes_and_back(ch: char) {
    let code_point = ch as u32;
    let bytes = code_point.to_le_bytes();
    println!("{:?}", bytes);
    let code_point = u32::from_le_bytes(bytes);
    let resulting_char = char::from_u32(code_point).expect("Unvalid code point");
    println!("{}", resulting_char);
}

fn char_to_bytes_and_back_with_buffer(ch: char) {
    let mut buf = [0_u8; 4];
    let str = ch.encode_utf8(&mut buf);
    let bytes = str.as_bytes();
    println!("{:?}", bytes);
    let str = std::str::from_utf8(&bytes)
        .expect("Failed to convert a set of bytes into a valid utf-8 character");
    let resulting_char = str
        .chars()
        .next()
        .expect("Failed to retrieve a character from a string literal");
    println!("{}", resulting_char);
}

fn main() {
    let original = 'a';
    char_to_bytes_and_back(original);
    char_to_bytes_and_back_with_buffer(original);

    let x = 5;
    let raw_pointer_i32 = &x as *const i32 as *const u8;
    unsafe {
        println!("{}", *raw_pointer_i32);
        println!("{}", *raw_pointer_i32.add(1));
        println!("{}", *raw_pointer_i32.add(2));
        println!("{}", *raw_pointer_i32.add(3));
    }
    println!("{:p}", raw_pointer_i32);
    println!("{:p}", &x);

    let s = String::from("hello");
    let slice = &s[..];
    let slice_raw_ptr = &slice as *const &str;
    println!("{:p}", slice_raw_ptr);
    println!("{:p}", slice.as_ptr());
    let s_raw_ptr = &s as *const String;
    println!("{:p}", s_raw_ptr); // s_raw_ptr is a raw pointer to the exact address on the stack where 24-byte String header lives

    let u8_bytes = fs::read("data/faust.txt").unwrap();
    let bytes_u16: Vec<u16> = u8_bytes
        .chunks(2)
        .map(|bytes| (bytes[1] as u16) << 8 | (bytes[0] as u16))
        .collect();
    let contents = String::from_utf16(&bytes_u16).unwrap();
    // println!("{}", &contents[..]);

    let map = process(&contents);
    // dbg!(&map);

    let str_ref = "hello";
    let mut string = String::from(str_ref);
    let count = string.chars().size_hint();
    println!(
        "lower bound: {}, upper bound: {}",
        count.0,
        count.1.unwrap()
    );

    let count = string.chars().count();
    println!("the actual number of chars in a string: {}", count);

    string.push('!');
    let struct_layout = unsafe { std::mem::transmute::<String, [usize; 3]>(string) };
    println!("struct layout on the stack: {:x?}", struct_layout); // [a, 559a7754cff0, 6]

    let ptr = struct_layout[1] as *const u8;
    let size_of_ptr = std::mem::size_of::<*const u8>();
    let size_of_u8 = std::mem::size_of::<u8>();
    println!(
        "address size: {} bytes vs. target item size: {} bytes",
        size_of_ptr, size_of_u8
    );
    let len = struct_layout[2];
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    let data = std::str::from_utf8(bytes).unwrap();
    println!("data on the heap: {}", data); // hello!

    let fat_pointer = unsafe { std::mem::transmute::<&str, [usize; 2]>(str_ref) };
    println!("fat pointer of a string reference: {:x?}", fat_pointer); // [559a72599bf3, 5]
    let addr = fat_pointer[0] as *const u8;
    let length = fat_pointer[1];
    let bytes = unsafe { std::slice::from_raw_parts(addr, length) };
    let text = std::str::from_utf8(bytes).unwrap();
    println!("{text}");
}

fn process(s: &str) -> HashMap<&str, Vec<&str>> {
    let mut map: HashMap<&str, Vec<&str>> = HashMap::new();
    for line in s.lines() {
        for sentence in line.trim().split_terminator('.') {
            for word in sentence.split_ascii_whitespace() {
                if word.chars().next().unwrap().is_uppercase() {
                    map.entry(sentence.trim()).or_default().push(word)
                }
            }
        }
    }
    map
}
