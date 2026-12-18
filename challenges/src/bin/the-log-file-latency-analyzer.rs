fn slowest_request() -> Option<String> {
    let Ok(raw_entries) = std::fs::read_to_string("./data/log_file.txt") else {
        eprintln!("Failed to read the file.");
        return None;
    };
    raw_entries
        .trim()
        .lines()
        .filter_map(|log_line| {
            let mut iter = log_line.split_whitespace();
            let end_point = iter.next()?;
            let status_code = iter.next()?.parse::<u32>().ok()?;
            let latency = iter.next()?.parse::<u32>().ok()?;
            if iter.next().is_some() || status_code != 200 {
                return None;
            }
            Some((end_point, latency))
        })
        .max_by_key(|(_end_point, latency)| *latency)
        .map(|(key, _value)| key.to_owned())
}

fn main() {
    match slowest_request() {
        Some(slowest_request) => println!("The slowest request: {}", slowest_request),
        None => println!("All requests are invalid"),
    }
}
