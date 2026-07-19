#![feature(file_buffered)]
use clap::Parser;
use std::env;
use std::fs;
use std::fs::File;
use std::io;
use std::io::Write;
use std::path::PathBuf;

// set up cli flags
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Clap {
    #[arg(short = 'q', long = "dir", default_value_os_t = find_user_quadlet_dir())]
    quadlet_dir: PathBuf,
    #[arg(short, long)]
    app_name: String,
    #[arg(short, long)]
    prefix: String,
    #[arg(short = 'd', long = "dest", default_value_os_t = PathBuf::from("."))]
    dest: PathBuf,
}

// determine default user dir for quadlets
fn find_user_quadlet_dir() -> PathBuf {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from("~/.config"))
        .join("containers/systemd")
}

// grab quadlets matching prefix
fn glob_quadlets(prefix: String, quadlet_dir: PathBuf) -> Vec<PathBuf> {
    let mut matched_files: Vec<PathBuf> = Vec::new();

    if let Ok(entries) = fs::read_dir(quadlet_dir) {
        for entry in entries.flatten() {
            let path = entry.path();

            if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                // Check if it starts with your prefix AND is actually a file
                if filename.starts_with(&prefix) && path.is_file() {
                    matched_files.push(path);
                }
            }
        }
    }

    matched_files
}

// construct ze file
fn build_multi_quadlet(
    quadlets: Vec<PathBuf>,
    output_dir: PathBuf,
    app_name: String,
) -> io::Result<()> {
    // '?' passes the error back to the caller. we ain't handling them
    let mut out_file = File::create_buffered(output_dir.join(format!("{app_name}.quadlets")))?;

    let mut first = true;
    for q in quadlets {
        if !first {
            writeln!(out_file, "---")?;
        }
        first = false;

        // header for filename
        writeln!(
            out_file,
            "# FileName={}",
            q.file_stem().and_then(|s| s.to_str()).unwrap()
        )?;

        // appends contents to .quadlets file
        writeln!(out_file, "{}", fs::read_to_string(&q)?)?;
    }
    Ok(())
}

fn main() {
    let args = Clap::parse();
    println!("{:#?}", args);

    let matched_quadlets = glob_quadlets(args.prefix, args.quadlet_dir);
    println!("Quadlets found!:\n{:#?}", matched_quadlets);
    let res = build_multi_quadlet(matched_quadlets, args.dest, args.app_name);
    match res {
        Err(err) => eprintln!("generation failed! {:?}", err),
        Ok(_) => println!(
            "Quadlet generated! Install with `podman quadlet install [--application <name>] -r <file>.quadlets`"
        ),
    }
}
