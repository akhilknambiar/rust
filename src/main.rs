use std::io::{self, Write};

const GREETING: &str = "Hello, world!";

fn print_greeting<W: Write>(writer: &mut W) -> io::Result<()> {
    writeln!(writer, "{}", GREETING)
}

fn main() {
    print_greeting(&mut io::stdout()).expect("failed to write greeting");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn print_greeting_writes_hello_world_with_newline() {
        let mut output = Vec::new();
        print_greeting(&mut output).unwrap();
        assert_eq!(String::from_utf8(output).unwrap(), "Hello, world!\n");
    }

    #[test]
    fn greeting_is_hello_world() {
        assert_eq!(GREETING, "Hello, world!");
    }
}
