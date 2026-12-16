use lexer::Lexer;
use std::fs::read_to_string;

use crate::tokens::Spanned;

mod lexer;
mod tokens;

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let program = read_to_string("docs/hello.msqt")?;
    let mut lexer = Lexer::new(&program);
    let spanned_tokens = lexer.tokenize()?;

    let mut last_line = 0;

    for Spanned { token, line } in spanned_tokens {
        if last_line != line {
            if last_line != 0 {
                println!();
            }

            print!("{line:>3}:");
            last_line = line;
        }

        print!(" {}", token);
    }

    println!();

    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}
