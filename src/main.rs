mod ansi_to_kak;
mod config;
mod error;
mod fill;
mod placeholders;

use crate::{
    ansi_to_kak::convert_ansi_to_kak,
    config::PreparedConfig,
    error::Error,
    fill::{adjust_output, FILL_END_MARKER, FILL_START_MARKER},
    placeholders::{substitute_placeholders, visible_width},
};
use std::{env, path::Path, process::Command};

fn main() -> Result<(), Error> {
    let config_path = Path::new(&env::var("kak_config")?).join("starship.toml");
    let args: Vec<String> = env::args().skip(1).collect();
    let prepared_config = PreparedConfig::new(&config_path)?;

    let starship = Command::new("starship")
        .env("STARSHIP_SHELL", "sh")
        .env("STARSHIP_CONFIG", prepared_config.path())
        .args(&args)
        .output()?;

    if starship.status.code() != Some(0) {
        let stderr = String::from_utf8_lossy(&starship.stderr).to_string();
        return Err(Error::Starship(stderr));
    }

    let mut stdout = String::from_utf8_lossy(&starship.stdout).into_owned();
    let desired_width = parse_terminal_width(&args)
        .or_else(parse_env_width)
        .unwrap_or(80usize);
    let target_width = desired_width.saturating_sub(6);

    if prepared_config.has_fill_marker() {
        let substituted = substitute_placeholders(&stdout);
        let approx_width = visible_width(&substituted);
        let delta = target_width as isize - approx_width as isize;

        if delta != 0 {
            let mut adjusted = adjust_output(&stdout, delta, prepared_config.fill_symbol());
            let adjusted_substitution = substitute_placeholders(&adjusted);
            let adjusted_width = visible_width(&adjusted_substitution);
            let overflow = adjusted_width as isize - target_width as isize;
            if overflow > 0 {
                adjusted = adjust_output(&adjusted, -overflow, prepared_config.fill_symbol());
            }
            stdout = adjusted;
        }
    }

    if prepared_config.has_fill_marker() {
        stdout = stdout
            .replace(FILL_START_MARKER, "")
            .replace(FILL_END_MARKER, "");
    }

    if args.first().map(|v| v.as_str()) == Some("prompt") {
        let kak_formatted = convert_ansi_to_kak(&stdout);
        print!("{}", kak_formatted);
    } else {
        println!("{}", stdout);
        let stderr = String::from_utf8_lossy(&starship.stderr).to_string();
        eprintln!("{}", stderr);
    }

    Ok(())
}

fn parse_terminal_width(args: &[String]) -> Option<usize> {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == "--terminal-width" {
            if let Some(value) = iter.next() {
                if let Ok(width) = value.parse::<usize>() {
                    return Some(width);
                }
            }
        } else if let Some(stripped) = arg.strip_prefix("--terminal-width=") {
            if let Ok(width) = stripped.parse::<usize>() {
                return Some(width);
            }
        }
    }
    None
}

fn parse_env_width() -> Option<usize> {
    env::var("kak_window_width")
        .or_else(|_| env::var("kak_client_width"))
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
}
