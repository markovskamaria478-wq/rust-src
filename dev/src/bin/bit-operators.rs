fn main() {
    println!("1: {:#010b}", 1);
    println!("2: {:#010b}", 2);
    println!("3: {:#010b}", 3);
    println!("3: {:#010b}", 1^2);

    let right_half_ones: u8 = 1 + 2 + 4 + 8;
    let left_half_ones: u8 = right_half_ones << 4;
    println!("right_half_ones << 4: {:#010b}", left_half_ones);
    println!("left_half_ones: 15 * 2 ^ 4 = {}", left_half_ones);

    let mask = 240u8;
    println!("{:#010b} | 1 << 2 = {:#010b}", mask, mask | 1 << 2); // 11110100
}