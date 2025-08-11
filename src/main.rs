use std::{env};

#[derive(Debug)]
struct Config {
    times: u16,
    is_upper: bool,
    excited_level: u8,
    template: String,
    greeting_word: String,
    no_newline: bool,
    quiet: bool
}

impl Default for Config {
    fn default() -> Self {
        Config {
            times: 1,
            is_upper: false,
            excited_level: 0,
            template: "{greeting}, {name}{bang}".to_string(),
            greeting_word: "Hello".to_string(),
            no_newline: false,
            quiet: false
        }
    }
}

fn configurator(flag: &str, value: Vec<String>, config: &mut Config) {
    match flag {
        "-n" | "--times" => config.times = value[0].parse().unwrap(),
        "-u" | "--upper" => config.is_upper = true,
        "-e" | "--excited" => config.excited_level = value[0].parse().unwrap(),
        "-t" | "--template" => config.template = value[0].parse().unwrap(),
        "-g" | "--greeting" => config.greeting_word = value[0].parse().unwrap(),
        "--no-newline" => config.no_newline = true,
        "-q" | "--quiet" => config.quiet = true,
        _ => {}
    }
}

fn read_args() -> (Config, String) {
    let args: Vec<String> = env::args().skip(2).collect();

    let mut config = Config::default();

    let mut index = 0;
    while index < args.len() {
        if args[index].starts_with("-") {
            let mut find_index = index + 1;
            let mut values: Vec<String> = Vec::new();
            while find_index < args.len() && !args[find_index].starts_with("-") {
                values.push(args[find_index].clone());
                find_index += 1;
            }
            configurator(&args[index], values, &mut config);
            index = find_index;
        } else {
            index+=1;
        }
    }

    (config, args[args.len() - 1].clone())
}

fn greeter(config: &Config, name: String) {
    let bang = "!".repeat(config.excited_level as usize);
    let mut msg: String = config.template
        .replace("{greeting}", &config.greeting_word)
        .replace("{name}", &name)
        .replace("{bang}", &bang);

    if config.is_upper {
        msg = msg.to_uppercase();
    }

    for i in 0.. config.times {
        if config.no_newline && i+1 != config.times {
            print!("{msg}");
        } else {
            println!("{msg}");
        }
    }
}

fn main() {
    let input = read_args();
    greeter(&input.0, input.1);
}