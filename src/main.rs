use std::fs;
use std::io::{self, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use receiptmark::{Logo, Paper};

const HELP: &str = "\
Write receipts in plain text, then preview or print them.

Usage:
  receiptmark text   <file> [--width <columns>]
  receiptmark svg    <file> [--width <columns>] [-o <file>]
  receiptmark escpos <file> [--width <columns>] [-o <file>]
  receiptmark print  <file> [--width <columns>] --to <printer>

Use - as the file to read from standard input.

Options:
  --width <columns>  Characters per line: 32 for 58 mm paper (default), 48 for 80 mm
  -o <file>          Write to a file instead of standard output
  --to <printer>     A network printer (192.168.1.50:9100) or a device (/dev/usb/lp0)
  -h, --help         Show this help
  -V, --version      Show the version
";

struct Options {
    command: String,
    file: String,
    paper: Paper,
    output: Option<String>,
    printer: Option<String>,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() || args.iter().any(|arg| arg == "-h" || arg == "--help") {
        print!("{HELP}");
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|arg| arg == "-V" || arg == "--version") {
        println!("receiptmark {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    match options(args).and_then(run) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("receiptmark: {message}");
            ExitCode::FAILURE
        }
    }
}

fn options(args: Vec<String>) -> Result<Options, String> {
    let mut args = args.into_iter();
    let command = args.next().unwrap_or_default();
    if !["text", "svg", "escpos", "print"].contains(&command.as_str()) {
        return Err(format!("unknown command {command}; run receiptmark --help"));
    }

    let (mut file, mut paper, mut output, mut printer) = (None, Paper::default(), None, None);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--width" => {
                paper = value()?
                    .parse()
                    .ok()
                    .and_then(Paper::with_columns)
                    .ok_or("--width takes a number from 16 to 64")?;
            }
            "-o" => output = Some(value()?),
            "--to" => printer = Some(value()?),
            option if option.starts_with('-') && option != "-" => return Err(format!("unknown option {option}")),
            _ if file.is_none() => file = Some(arg),
            _ => return Err(format!("unexpected argument {arg}")),
        }
    }

    match (command.as_str(), &output, &printer) {
        ("print", _, None) => return Err("print needs --to, such as --to 192.168.1.50:9100".into()),
        ("print", Some(_), _) => return Err("print has no -o; use escpos to write a file".into()),
        ("svg" | "escpos" | "text", _, Some(_)) => return Err("--to only works with print".into()),
        _ => {}
    }

    Ok(Options {
        command,
        file: file.ok_or("give a receipt file, or - for standard input")?,
        paper,
        output,
        printer,
    })
}

fn run(options: Options) -> Result<(), String> {
    let source = if options.file == "-" {
        let mut source = String::new();
        io::stdin()
            .read_to_string(&mut source)
            .map_err(|error| format!("could not read standard input: {error}"))?;
        source
    } else {
        fs::read_to_string(&options.file).map_err(|error| format!("could not read {}: {error}", options.file))?
    };
    let receipt = receiptmark::parse_with(&source, |name| {
        // Logos sit next to the receipt; for standard input, in the current folder.
        let path = Path::new(&options.file).parent().unwrap_or(Path::new("")).join(name);
        let bytes = fs::read(&path).map_err(|error| format!("could not read {}: {error}", path.display()))?;
        Logo::from_png(&bytes).map_err(|error| format!("{}: {error}", path.display()))
    })
    .map_err(|error| format!("{}: {error}", options.file))?;

    let bytes = match options.command.as_str() {
        "text" => receiptmark::text(&receipt, options.paper).into_bytes(),
        "svg" => receiptmark::svg(&receipt, options.paper).into_bytes(),
        _ => receiptmark::escpos(&receipt, options.paper),
    };

    if let Some(printer) = options.printer {
        return send(&printer, &bytes).map_err(|error| format!("could not print to {printer}: {error}"));
    }
    match options.output {
        Some(path) => fs::write(&path, bytes).map_err(|error| format!("could not write {path}: {error}")),
        None => io::stdout()
            .write_all(&bytes)
            .map_err(|error| format!("could not write the result: {error}")),
    }
}

fn send(printer: &str, bytes: &[u8]) -> io::Result<()> {
    if printer.starts_with('/') {
        return fs::OpenOptions::new().write(true).open(printer)?.write_all(bytes);
    }

    let address = printer
        .to_socket_addrs()?
        .next()
        .ok_or_else(|| io::Error::other("address not found"))?;
    let mut stream = TcpStream::connect_timeout(&address, Duration::from_secs(5))?;
    stream.set_write_timeout(Some(Duration::from_secs(10)))?;
    stream.write_all(bytes)?;
    stream.flush()
}
