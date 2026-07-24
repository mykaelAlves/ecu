use std::borrow::Cow;
use std::env::{Args, args};
use std::iter::{Peekable, Skip};

fn main() {
    let mut args = args().skip(1).peekable();

    let mut backslash_escapes = false;
    let mut eol = Some('\n');
    let mut separator = " ";

    loop {
        let next_arg = match args.peek() {
            Some(arg) => arg,
            None => break,
        };

        match next_arg.as_str() {
            "-n" => eol = None,
            "-nN" => eol = Some('\0'),
            "-s" => separator = "",
            "-sc" => separator = ", ",
            "-sd" => separator = ". ",
            "-ss" => separator = "; ",
            "-E" => backslash_escapes = false,
            "-e" => backslash_escapes = true,
            "--" => {
                args.next();
                break;
            }
            _ => {
                break;
            }
        }

        args.next();
    }

    echo_to_stdout(args, separator, eol, backslash_escapes);
}

fn echo_to_stdout(
    mut args: Peekable<Skip<Args>>,
    separator: &str,
    eol: Option<char>,
    backslash_escapes: bool,
) {
    if let Some(arg) = args.next() {
        if backslash_escapes {
            print!("{}", process_escapes(&arg));
        } else {
            print!("{arg}");
        }
    }

    for arg in args {
        if backslash_escapes {
            print!("{separator}{}", process_escapes(&arg));
        } else {
            print!("{separator}{arg}");
        }
    }

    if let Some(eol) = eol {
        print!("{eol}")
    }
}

fn process_escapes(input: &str) -> Cow<'_, str> {
    if !input.contains('\\') {
        return Cow::Borrowed(input);
    }

    let mut output = String::with_capacity(input.len());
    let mut input = input.chars();

    while let Some(ch) = input.next() {
        if ch != '\\' {
            output.push(ch);
            continue;
        }

        let escape_ch: char = match input.next() {
            Some(ch) => ch,
            None => {
                output.push('\\');

                break;
            }
        };

        match escape_ch {
            'n' => output.push('\n'),
            't' => output.push('\t'),
            '\\' => output.push('\\'),
            'f' => output.push('\x0c'),
            'r' => output.push('\r'),
            'v' => output.push('\x0b'),
            'a' => output.push('\x07'),
            'b' => output.push('\x08'),
            'e' => output.push('\x1b'),
            _ => {
                output.push('\\');
                output.push(escape_ch);
            }
        }
    }

    Cow::Owned(output)
}
