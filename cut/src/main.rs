use std::{env, error::Error, fs, io::{self, stdin, stdout, BufRead, StdoutLock, Write}, process::{self}};

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|e| {
        println!("Failed when parsing arguments: {e}");
        process::exit(1);
    });

    run(config).unwrap_or_else(|e| {
        println!("Run command error: {e}");
        process::exit(1);
    })
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let mut handle = stdout().lock();

    match &config.filename {
        Some(filename) => fs::read_to_string(filename)?
            .lines()
            .for_each(|line| print_line(&mut handle, line, &config)),
        None => stdin().lock()
            .lines()
            .for_each(|line| print_line(&mut handle, &line.expect("Unexpected line"), &config)),
    };

    Ok(())
}

fn print_line(
    stdout_lock: &mut StdoutLock,
    line: &str,
    config: &Config
) {
    let mut a: Vec<&str> = vec![];

    for field in &config.fields {
        let b = line.split(config.delimiter).nth(field - 1).unwrap_or_default();
        a.push(b);
    }

    writeln!(stdout_lock, "{}", a.join(&config.delimiter.to_string()))
        .unwrap_or_else(|e| {
            if e.kind() == io::ErrorKind::BrokenPipe {
                process::exit(1);
            }
        });
}

struct Config {
    filename: Option<String>,
    delimiter: char,
    fields: Vec<usize>,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() == 1 {
            return Err("Not enough argument, expecting filename")
        }

        let filename = args[args.len() - 1].clone();
        let mut fields = vec![0];
        let mut delimiter = '\t';

        let mut prev_token = "";
        for a in args {
            if a.starts_with("-f") && a.len() > 2 {
                prev_token = "-f";
                fields = Self::parse_fields(&a[2..]);
                continue;
            } else if a.starts_with("-d") && a.len() > 2 {
                prev_token = "-d";
                delimiter = a[2..].chars().nth(0).unwrap();
                continue;
            }

            if !a.starts_with("-") && fields.is_empty() && prev_token == "-f" {
                fields = Self::parse_fields(&a[2..]);
                continue;
            }
        }

        Ok(Config {
            filename: if filename.starts_with("-") { None } else { Some(filename) },
            delimiter,
            fields,
        })
    }

    fn parse_fields(f: &str) -> Vec<usize> {
        if f.is_empty() {
            return vec![]
        }
        
        match f.contains(",") {
            true => f.trim_matches('\"').split(','), // 1st form: -f1,2
            false => f.trim_matches('\"').split(' '), // 2nd form: -f "1 2"
        }
        .map(|n| str::parse::<usize>(n).expect(format!("Expecting number, got '{n}'.").as_str()))
        .collect::<Vec<usize>>()
    }
}
