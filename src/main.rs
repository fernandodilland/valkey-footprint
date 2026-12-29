//! Prints the memory used by every key prefix of a server.
use std::{env, process::ExitCode, time::Duration};
use valkey_footprint::{Footprint, ScanOptions, scan};

const HELP: &str = "\
Find out which key prefixes use the memory of a Valkey or Redis server.

Usage: valkey-footprint [options] [url]

The address is taken from the VALKEY_URL environment variable if it is not
given, and is redis://127.0.0.1/ otherwise. Prefer the variable when the address
contains a password, because other users can see the arguments of a program.

Options:
  --depth <n>         Parts of the key that make up a prefix (default: 1)
  --separator <char>  Character between the parts (default: :)
  --match <pattern>   Only keys that match, such as 'cart:*'
  --top <n>           Prefixes to print (default: 20)
  --limit <n>         Stop after about this many keys
  --pause <ms>        Rest between batches (default: 0)
  -h, --help          Print this help
  -V, --version       Print the version
";

struct Options {
    url: String,
    top: usize,
    scan: ScanOptions,
    footprint: Footprint,
}

fn options(mut args: impl Iterator<Item = String>) -> Result<Option<Options>, String> {
    let mut url = None;
    let mut top = 20;
    let mut scan = ScanOptions::new();
    let mut footprint = Footprint::new();
    while let Some(option) = args.next() {
        let mut value = || args.next().ok_or(format!("{option} needs a value"));
        let number = |v: String| v.parse::<u64>().map_err(|_| format!("{v} is not a number"));
        let size = |v: String| {
            v.parse::<usize>()
                .map_err(|_| format!("{v} is not a number"))
        };
        match option.as_str() {
            "-h" | "--help" => {
                print!("{HELP}");
                return Ok(None);
            }
            "-V" | "--version" => {
                println!("valkey-footprint {}", env!("CARGO_PKG_VERSION"));
                return Ok(None);
            }
            "--depth" => footprint = footprint.depth(size(value()?)?),
            "--separator" => {
                let separator = value()?.parse().ok().filter(char::is_ascii);
                let separator = separator.ok_or("the separator must be one ASCII character")?;
                footprint = footprint.separator(separator);
            }
            "--match" => scan = scan.pattern(value()?),
            "--top" => top = size(value()?)?,
            "--limit" => scan = scan.limit(number(value()?)?),
            "--pause" => scan = scan.pause(Duration::from_millis(number(value()?)?)),
            _ if option.starts_with('-') => {
                return Err(format!("unknown option {option}; see --help"));
            }
            _ if url.is_none() => url = Some(option),
            _ => return Err("only one address can be given".into()),
        }
    }
    let url = url.or_else(|| env::var("VALKEY_URL").ok());
    let url = url.unwrap_or_else(|| "redis://127.0.0.1/".into());
    Ok(Some(Options {
        url,
        top,
        scan,
        footprint,
    }))
}

fn run() -> Result<(), String> {
    let Some(Options {
        url,
        top,
        scan: how,
        mut footprint,
    }) = options(env::args().skip(1))?
    else {
        return Ok(());
    };
    let client = redis::Client::open(url).map_err(|e| format!("invalid address: {e}"))?;
    let timeout = Duration::from_secs(10);
    let mut connection = client
        .get_connection_with_timeout(timeout)
        .map_err(|e| format!("cannot connect: {e}"))?;
    let scanned =
        scan(&mut connection, &how, &mut footprint).map_err(|e| format!("cannot scan: {e}"))?;
    print!("{:.top$}", footprint.report());
    if !scanned.complete {
        println!("This is a sample: the scan stopped at the limit.");
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}
