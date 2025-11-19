use regex::{Captures, Regex};
use std::{env, process::Command};
use unicode_width::UnicodeWidthChar;

pub fn visible_width(input: &str) -> usize {
    let mut width = 0usize;
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '{' => {
                while let Some(c) = chars.next() {
                    if c == '}' {
                        break;
                    }
                }
            }
            '\x1b' => match chars.peek() {
                Some('[') => {
                    chars.next();
                    while let Some(c) = chars.next() {
                        if ('@'..='~').contains(&c) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    chars.next();
                    while let Some(c) = chars.next() {
                        if c == '\x07' {
                            break;
                        }
                        if c == '\x1b' && chars.peek() == Some(&'\\') {
                            chars.next();
                            break;
                        }
                    }
                }
                _ => {}
            },
            c if c < ' ' => {}
            c => width += UnicodeWidthChar::width(c).unwrap_or(0),
        }
    }

    width
}

pub fn substitute_placeholders(input: &str) -> String {
    placeholder_regex()
        .replace_all(input, |caps: &Captures| {
            resolve_placeholder(caps).unwrap_or_else(|| {
                caps.get(0)
                    .map(|m| m.as_str().to_string())
                    .unwrap_or_default()
            })
        })
        .into_owned()
}

fn resolve_placeholder(caps: &Captures) -> Option<String> {
    if caps.name("val").is_some() {
        let name = caps
            .name("val_name")
            .map(|m| m.as_str())
            .unwrap_or_default();
        env::var(format!("kak_{}", name)).ok()
    } else if caps.name("opt").is_some() {
        let name = caps
            .name("opt_name")
            .map(|m| m.as_str())
            .unwrap_or_default();
        env::var(format!("kak_opt_{}", name)).ok()
    } else if caps.name("shell").is_some() {
        let body = caps
            .name("shell_body")
            .map(|m| m.as_str())
            .unwrap_or_default();
        run_shell(body)
    } else if caps.name("brace").is_some() {
        let name = caps
            .name("brace_name")
            .map(|m| m.as_str())
            .unwrap_or_default();
        resolve_brace(name)
    } else {
        None
    }
    .map(|mut value| {
        while value.ends_with('\n') || value.ends_with('\r') {
            value.pop();
        }
        value
    })
}

fn run_shell(command: &str) -> Option<String> {
    if command.trim().is_empty() {
        return None;
    }

    let output = Command::new("sh").arg("-c").arg(command).output().ok()?;
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn resolve_brace(name: &str) -> Option<String> {
    env::var(format!("kak_{}", name))
        .or_else(|_| env::var(format!("kak_opt_{}", name)))
        .ok()
}

fn placeholder_regex() -> Regex {
    Regex::new(
        r"(?P<val>%val\{(?P<val_name>[^}]+)\})|(?P<opt>%opt\{(?P<opt_name>[^}]+)\})|(?P<shell>%sh\{(?P<shell_body>[^}]*)\})|(?P<brace>\{\{(?P<brace_name>[^}]+)\}\})",
    )
    .expect("valid placeholder regex")
}
