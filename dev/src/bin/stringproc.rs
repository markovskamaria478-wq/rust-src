use std::fs;

fn main() {
    let x = 5;
    let raw_pointer_i32 = &x as *const i32;
    println!("{:p}", raw_pointer_i32);
    println!("{:p}", &x);

    let s = String::from("hello");
    let slice = &s[..];
    let slice_raw_ptr = &slice as *const &str;
    println!("{:p}", slice_raw_ptr);
    println!("{:p}", slice.as_ptr());

    let u8_bytes = fs::read("data/faust.txt").unwrap();
    let bytes_u16: Vec<u16> = u8_bytes
        .chunks(2)
        .map(|bytes| (bytes[1] as u16) << 8 | (bytes[0] as u16))
        .collect();
    let contents = String::from_utf16(&bytes_u16).unwrap();
    println!("{}", &contents[..]);

    println!("{}", process(&contents, 10, "faust"));
}

fn capitalize(s: &str) -> String {
    match s.chars().next() {
        Some(first) => first.to_uppercase().to_string() + &s[1..].to_lowercase(),
        None => String::new(),
    }
}

fn process(s: &str, num: usize, word_to_found: &str) -> bool {
    let sentences = s
        .split_terminator(|ch| ch == '\n' || ch == '.')
        // https://stackoverflow.com/questions/59597751/in-rust-whats-the-idiomatic-way-to-split-a-str-into-an-iterator-of-strs-of-o
        .collect::<Vec<_>>();
    let sentence = sentences.into_iter().skip(num - 1).next().unwrap();
    println!("{}", sentence);
    sentence.find(&capitalize(word_to_found)).is_some()
}
