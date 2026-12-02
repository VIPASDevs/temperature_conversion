use std::io::{self, Write};

fn main() {
    clearscreen::clear().expect("Failed to clear screen.");
    println!("Void Studios Temperature Conversion Tool [VSTCT]");
    println!("Version ALPHA");
    println!("1. FAHRENHEIT | 2. CELSIUS");
    print!(">> ");
    io::stdout().flush().unwrap();
    let mut choice = String::new();
    io::stdin().read_line(&mut choice).expect("FAILED TO READ.");
    let schoice: i32 = choice.trim().parse().expect("FAILED TO PARSE INTEGER.");

    if (schoice == 1) {
        print!("\nTEMP: ");
	io::stdout().flush().unwrap();
	let mut temp_input = String::new();
        io::stdin()
            .read_line(&mut temp_input)
            .expect("FAILED TO READ.");
        let temp_input: f32 = temp_input.trim().parse().expect("FAILED TO PARSE INTEGER");

        let total = (temp_input - 32.0) * 5.0 / 9.0;
        println!("\nCELSIUS: {}", total);
    } else if (schoice == 2) {
        print!("\nTEMP: ");
	io::stdout().flush().unwrap();
	let mut temp_input = String::new();
        io::stdin()
            .read_line(&mut temp_input)
            .expect("FAILED TO READ.");
        let temp_input: f32 = temp_input.trim().parse().expect("FAILED TO PARSE INTEGER");

        let total = (temp_input * 9.0 / 5.0) - 32.0;
        println!("\nFAHRENHEIT: {}", total);
    } else {
        println!("INVALID.");
    }
}
