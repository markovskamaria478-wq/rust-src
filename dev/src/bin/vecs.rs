use std::{collections::HashMap, io};
fn main() {
    // set_len, as_mut_ptr
    let size = 4_usize;
    let mut v: Vec<i32> = Vec::with_capacity(size);
    let v_ptr = v.as_mut_ptr();
    unsafe {
        for i in 0..size {
            *v_ptr.add(i) = i as i32;
        }
        v.set_len(size);
    }
    println!("{:?}", v);

    // mutating loop over a Vec vs. retain
    let mut vec_even: Vec<i32> = Vec::new();
    for ptr in v.iter_mut() {
        if *ptr % 2 == 0 {
            vec_even.push(*ptr);
        }
    }
    println!("{vec_even:?}");

    let mut iter = [true, false].into_iter().cycle();
    v.retain(|_| iter.next().unwrap());
    println!("{v:?}");

    // leak
    let mut v = vec![1, 2, 3, 4];
    v.shrink_to_fit();
    let leaked = v.leak();
    let length = leaked.len();
    let ptr = leaked.as_mut_ptr();
    let v = unsafe { Vec::from_raw_parts(ptr, length, length) };
    println!("from raw parts: {v:?}");

    // reserve
    let mut v = Vec::<i32>::new();
    v.reserve(10);
    assert!(v.capacity() >= 10);

    // ch08-01-vectors
    let mut v = vec![1, 2, 3, 4, 5];
    for i in v.iter_mut() {
        *i += 1;
    }
    println!("{v:?}");

    let mut v = vec!['a', '🦊'];
    let x = v[0];
    unsafe {
        let mut ptr = v.as_mut_ptr() as *mut u8;
        ptr = ptr.add(4);
        let first = *ptr;
        let second = *ptr.add(1);
        let third = *ptr.add(2);
        let forth = *ptr.add(3);
        println!("{first:#04x} {second:#04x} {third:#04x} {forth:#04x}");
        //
    };

    // ch08-02-strings
    let tic = String::from("tic");
    let tac = String::from("tac");
    let toe = String::from("toe");
    let s = format!("{tic}-{tac}-{toe}");
    println!("{s}");
    println!("{toe}");

    let ch = std::str::from_utf8(&[0xd0, 0x97])
        .unwrap()
        .chars()
        .next()
        .unwrap();
    assert_eq!('З', ch);

    // ch08-03-hash-maps
    let mut scores = HashMap::new();
    scores.insert("Blue".to_owned(), 10);
    scores.insert("Yellow".to_owned(), 50);

    let team_name = "Blue".to_owned();
    let score = scores.get(&team_name).copied().unwrap_or(0);
    scores.entry("Orange".to_owned()).or_insert(0);
    scores.entry("Red".to_owned()).or_default();

    for (key, value) in &scores {
        println!("{key}: {value}");
    }

    let text = "Hello world from Rust Rust";
    let mut map: HashMap<&str, u32> = HashMap::new();
    for word in text.split_ascii_whitespace() {
        let count = map.entry(word).or_default();
        *count += 1;
    }
    println!("{map:#?}");

    // ch08-exercises
    // Given a list of integers, use a vector and return the median and mode.
    let numbers = [14, 7, 23, 7, 42, 14, 8, 7, 19, 42, 3, 14, 8, 55, 7];
    let numbers = Vec::from(numbers);

    let mut numbers_sorted = numbers.clone();
    numbers_sorted.sort();
    let index = numbers_sorted.len() / 2;
    let median = if numbers.len().is_multiple_of(2) {
        (numbers_sorted[index - 1] + numbers_sorted[index]) as f64 / 2_f64
    } else {
        numbers_sorted[index] as f64
    };
    println!("Median: {median}");

    let mut map: HashMap<i32, u32> = HashMap::new();
    for num in numbers.iter().copied() {
        let count = map.entry(num).or_default();
        *count += 1;
    }
    let moda = map
        .into_iter()
        .max_by_key(|(_key, value)| *value)
        .map(|(key, _value)| key)
        .unwrap();
    println!("Moda: {moda}");
    // Convert strings to Pig Latin.
    let words = ["bye", "first", "apple", "ebook", "éclair", "привіт"];
    let mut pig_latin_words = Vec::<String>::with_capacity(words.len());
    let vowels = ['a', 'o', 'e', 'i', 'u'];
    for &word in words.iter() {
        let mut chars = word.chars();
        let Some(first) = chars.next() else {
            continue;
        };

        let pig_latin_word = if vowels.contains(&first.to_ascii_lowercase()) {
            format!("{word}-hay")
        } else {
            format!("{}-{}ay", chars.as_str(), first)
        };

        pig_latin_words.push(pig_latin_word);
    }
    println!("{pig_latin_words:#?}");
    // Using a hash map and vectors, create a text interface to allow a user to
    // add employee names to a department in a company; for example, “Add Sally
    // to Engineering” or “Add Amir to Sales.” Then, let the user retrieve a
    // list of all people in a department or all people in the company by
    // department, sorted alphabetically.
    let mut employees = HashMap::<String, String>::new();
    employees.insert("Maria".to_owned(), "Development".to_owned());
    employees.insert("Amir".to_owned(), "Sales".to_owned());
    employees.insert("Sally".to_owned(), "Engineering".to_owned());
    employees.insert("Aleks".to_owned(), "Management".to_owned());
    let mut input = String::new();
    println!("Please, enter an employee name and a desired department.");
    let Ok(_) = std::io::stdin().read_line(&mut input) else {
        eprintln!("Failed to read a line");
        return;
    };
    input = input.trim().to_owned();
    let words = input.split_whitespace().collect::<Vec<&str>>();
    let Some(name) = words.get(1).copied() else {
        eprintln!("Failed to read a name.");
        return;
    };
    let Some(department) = words.get(3).copied() else {
        eprintln!("Failed to read a department.");
        return;
    };
    employees
        .entry(name.to_owned())
        .insert_entry(department.to_owned());
    input.clear();
    println!("Enter a desired department and receive a list of employees from that department:");
    let Ok(_) = std::io::stdin().read_line(&mut input) else {
        eprintln!("Failed to read a line");
        return;
    };
    input = input.trim().to_owned();
    let mut employees_department = employees
        .iter()
        .filter_map(|(key, value)| (value == &input).then_some(key))
        .collect::<Vec<&String>>();
    employees_department.sort_by(|a, b| a.cmp(b));
    println!("Employees in a {input} department: \n{employees_department:#?}");
}
