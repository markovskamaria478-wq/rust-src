fn decode_utf32(raw_bytes: &[u8]) -> Option<String> {
    // Validate the input length
    if raw_bytes.len() % 4 != 0 {
        return None;
    }
    // Decode UTF-32LE to characters and inspect UTF-8 representation
    let mut text = String::with_capacity(raw_bytes.len() / 4);
    let mut buf = [0_u8; 4];

    for chunk in raw_bytes.chunks_exact(4) {
        let bytes: [u8; 4] = chunk.try_into().ok()?;
        let code_point = u32::from_le_bytes(bytes);
        let ch = char::from_u32(code_point)?;

        let utf8_bytes = ch.encode_utf8(&mut buf).as_bytes();
        println!("'{ch}' : ({code_point:#06x}) -> {utf8_bytes:#04x?}");

        text.push(ch);
    }

    Some(text)
}

fn main() {
    let raw_bytes: Vec<u8> = vec![
        0x4B, 0x00, 0x00, 0x00, 0x79, 0x00, 0x00, 0x00, 0x69, 0x00, 0x00, 0x00, 0x76, 0x00, 0x00,
        0x00, 0x20, 0x00, 0x00, 0x00, 0xAC, 0x20, 0x00, 0x00, 0x20, 0x00, 0x00, 0x00, 0x80, 0xF9,
        0x01, 0x00,
    ];

    match decode_utf32(&raw_bytes) {
        Some(text) => {
            println!("\n{text}");
            println!("utf-32 byte count: {}", raw_bytes.len());
            println!("utf-8 byte count: {}", text.len());
        }
        None => eprintln!("Invalid UTF-32LE byte sequence"),
    }
}
