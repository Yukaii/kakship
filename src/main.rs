mod config;
mod error;
mod fill;

use crate::{config::PreparedConfig, error::Error, fill::replace_fill_with_marker};
use kak::{escape::Mode, face};
use std::{env, path::Path, process::Command};

fn main() -> Result<(), Error> {
    let config = Path::new(&env::var("kak_config")?).join("starship.toml");
    let args: Vec<String> = env::args().skip(1).collect();
    let prepared = PreparedConfig::new(&config)?;

    let starship = Command::new("starship")
        .env("STARSHIP_SHELL", "sh")
        .env("STARSHIP_CONFIG", prepared.path())
        .args(&args)
        .output()?;

    if starship.status.code() != Some(0) {
        return Err(Error::Starship(
            String::from_utf8_lossy(&starship.stderr).into_owned(),
        ));
    }

    let mut stdout = String::from_utf8_lossy(&starship.stdout).into_owned();

    if prepared.has_fill() {
        stdout = replace_fill_with_marker(&stdout);
    }

    if args.first().map(|s| s.as_str()) == Some("prompt") {
        face::print(&stdout, Mode::Block);
    } else {
        println!("{}", stdout);
        eprintln!("{}", String::from_utf8_lossy(&starship.stderr));
    }

    Ok(())
}
