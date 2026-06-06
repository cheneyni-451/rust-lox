use std::{
    env, fs,
    io::{self, Write},
    process::exit,
};

use crate::scanner::Scanner;

mod scanner;

struct Lox {
    had_error: bool,
}

impl Lox {
    pub fn new() -> Self {
        Self { had_error: false }
    }

    pub fn run_file(&mut self, filename: &str) -> Result<(), io::Error> {
        let bytes = fs::read_to_string(filename)?;
        self.run(&bytes);
        if self.had_error {
            exit(65);
        }

        Ok(())
    }

    pub fn run_prompt(&mut self) -> io::Result<()> {
        let mut line = String::new();

        loop {
            print!("> ");
            io::stdout().flush()?;
            let bytes_read = io::stdin().read_line(&mut line)?;
            if bytes_read == 0 {
                break Ok(());
            }
            self.run(&line);
            self.had_error = true;
            line.clear();
        }
    }

    fn run(&mut self, bytes: &str) {
        let mut scanner = Scanner::new(bytes, self);
        let tokens = scanner.scan_tokens();

        for token in tokens {
            println!("{token:?}");
        }
    }

    pub fn error(&mut self, line: usize, message: String) {
        self.report(line, String::new(), message);
    }

    fn report(&mut self, line: usize, location: String, message: String) {
        eprintln!("[line {line}] Error {location}: {message}");
        self.had_error = true;
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let mut lox = Lox::new();
    if args.len() > 2 {
        println!("Usage: rlox [script]");
        exit(64);
    } else if args.len() == 2 {
        lox.run_file(&args[1])?;
    } else {
        lox.run_prompt()?;
    }

    Ok(())
}
