use std::net::IpAddr;
use std::{
    fs::{self, File},
    io::{self, Read},
};

#[derive(Debug)]
enum OurError {
    IoError(io::Error),
}

impl From<io::Error> for OurError {
    fn from(error: io::Error) -> Self {
        OurError::IoError(error)
    }
}

fn main() -> std::io::Result<()> {
    let v = [0_i32; 4];

    // get_item(&v, 99);
    let greeting_file = std::fs::File::open("./data/hello.txt").unwrap_or_else(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            std::fs::File::create("./data/hello.txt").unwrap_or_else(|error| {
                panic!("Problem creating the file: {error:?}");
            })
        } else {
            panic!("Problem opening the file: {error:?}");
        }
    });

    let username_result = read_username_from_file_ourerror().unwrap_or_else(|error| match error {
        OurError::IoError(io_err) => panic!("I/O failed with kind: {:?}", io_err.kind()),
    });
    println!("{username_result}");

    read_username_from_file()?;

    let home = "127.0.0.1"
        .parse::<IpAddr>()
        .expect("Hardcoded IP address should be valid");

    Ok(())
}

fn get_item(v: &[i32], index: usize) {
    v[index];
}

// Propogating the error
fn read_username_from_file() -> std::io::Result<String> {
    fs::read_to_string("./data/name.txt")
}

// Question mark operator
fn read_username_from_file_ourerror() -> Result<String, crate::OurError> {
    let mut username = String::new();

    File::open("./data/name.txt")?.read_to_string(&mut username)?;
    Ok(username)
}
