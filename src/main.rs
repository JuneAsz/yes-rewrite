use std::{
    io::{BufWriter, Write},
    path::PathBuf,
};

use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    path: Option<String>,

    #[arg(short, long)]
    content: Option<String>,

    #[arg(short, long, default_value_t = 0)]
    count: u64,
}

const KB64: usize = 64 * 1024;

fn parse_args() -> Args {
    let args = Args::parse();
    args
}

fn write_to_file(path: PathBuf, content: Option<String>, count: u64) -> Result<(), std::io::Error> {
    let mut file = match std::fs::File::create(&path) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("Error trying to open file {:?}, error: {e}", &path);
            return Err(e);
        }
    };

    let mut writer = BufWriter::with_capacity(KB64, file);

    let mut content = content.unwrap_or_else(|| String::from("yes"));
    content.push('\n');

    run_loop(writer, content.as_str(), count)?;

    Ok(())
}

fn write_to_stdout(content: Option<String>, count: u64) -> Result<(), std::io::Error> {
    let stdout = std::io::stdout();
    let mut writer = BufWriter::with_capacity(KB64, stdout.lock());

    let mut content = content.unwrap_or_else(|| String::from("yes"));
    content.push('\n');

    run_loop(writer, content.as_str(), count)?;

    Ok(())
}

fn run_loop<W: std::io::Write>(
    mut writer: W,
    content: &str,
    count: u64,
) -> Result<(), std::io::Error> {
    let bytes = content.as_bytes();

    match count {
        0 => loop {
            match writer.write_all(bytes) {
                Ok(_) => (),
                Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => return Ok(()),
                Err(e) => return Err(e),
            }
        },
        _ => {
            for _ in 0..count {
                match writer.write_all(bytes) {
                    Ok(_) => (),
                    Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => return Ok(()),
                    Err(e) => return Err(e),
                }
            }
        }
    }
    writer.flush()?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = parse_args();

    match args.path {
        Some(path) => write_to_file(PathBuf::from(path), args.content, args.count)?,
        None => write_to_stdout(args.content, args.count)?,
    }

    Ok(())
}
