use std::io::{self, Write};
use std::time::Duration;

fn main() {
    let port_name = "COM8"; 
    let baud_rate = 115200;

    println!("Opening port: {}", port_name);

    let mut port = serialport::new(port_name, baud_rate)
        .timeout(Duration::from_millis(500))
        .open()
        .expect("Failed to open port");

    println!("Connected to Portenta!");
    println!("Type ON or OFF to control LED");

    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let command = format!("{}\n", input.trim());

        match port.write_all(command.as_bytes()) {
            Ok(_) => println!("Sent: {}", input.trim()),
            Err(e) => println!("Write error: {:?}", e),
        }
    }
}
