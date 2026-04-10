use std::io::{self, Write};
use std::process::{Command, Stdio};
use rand::Rng;

fn password_gen(length: usize) -> String {
    let charset = "abcdefghijklmnopqrstuvwxyz\
                   ABCDEFGHIJKLMNOPQRSTUVWXYZ\
                   0123456789\
                   !@#$%^&*()_+-=[]{}|;:,.<>?";
    let mut rng = rand::rng();
    let bytes = charset.as_bytes();

    let password: String = (0..length)
    .map(|_| {
        let i = rng.random_range(0..bytes.len());
        bytes[i] as char
    })
    .collect();
    password
}

fn main() {
    let mut length = String::new();

    print!("Set length of a password: ");
    io::stdout().flush().expect("Flush failed");

    io::stdin()
        .read_line(&mut length)
        .expect("Error");

    let length: usize = length.trim().parse().expect("Not a number");
    let password = password_gen(length);

    println!("Generated password: {}", password);
    
    let mut child = Command::new("wl-copy")
        .stdin(Stdio::piped())
        .spawn()
        .expect("Failed to start wl-copy");

    child.stdin.as_mut().unwrap().write_all(password.as_bytes()).expect("Failed to copy");
}
