//! Repository tasks, run with `cargo xtask <command>`.

use std::env;
use std::process::{Command, ExitCode};

const USAGE: &str = "usage: cargo xtask <check|test|lint|format|format-check|doc|security>";

fn main() -> ExitCode {
    let Some(task) = env::args().nth(1) else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };

    let result = match task.as_str() {
        "check" => check(),
        "test" => test(),
        "lint" => lint(),
        "format" => cargo(&["fmt", "--all"], &[]),
        "format-check" => format_check(),
        "doc" => doc(),
        "security" => security(),
        _ => {
            eprintln!("unknown task `{task}`\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("xtask: {message}");
            ExitCode::FAILURE
        }
    }
}

/// Runs every gate in order, stopping at the first failure.
fn check() -> Result<(), String> {
    format_check()?;
    lint()?;
    test()?;
    doc()?;
    security()
}

fn test() -> Result<(), String> {
    cargo(&["test", "--workspace"], &[])?;
    cargo(&["test", "--workspace", "--no-default-features"], &[])?;
    cargo(&["test", "--workspace", "--all-features"], &[])
}

fn lint() -> Result<(), String> {
    cargo(
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--all-features",
            "--",
            "-D",
            "warnings",
        ],
        &[],
    )
}

fn format_check() -> Result<(), String> {
    cargo(&["fmt", "--all", "--check"], &[])
}

fn doc() -> Result<(), String> {
    cargo(
        // Laravel Rust's `database` feature needs a backend to compile, and the
        // application picks it, so the docs build with SQLite.
        &[
            "doc",
            "--workspace",
            "--no-deps",
            "--all-features",
            "--features",
            "laravel-rust/database-sqlite",
        ],
        &[("RUSTDOCFLAGS", "-D warnings")],
    )
}

fn security() -> Result<(), String> {
    let installed = Command::new("cargo")
        .args(["deny", "--version"])
        .output()
        .is_ok_and(|output| output.status.success());

    if !installed {
        return Err(
            "cargo-deny is not installed; install it with `cargo install cargo-deny --locked`"
                .to_owned(),
        );
    }

    cargo(&["deny", "check"], &[])
}

/// Runs `cargo` with the given arguments and environment variables.
fn cargo(args: &[&str], envs: &[(&str, &str)]) -> Result<(), String> {
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    println!("$ cargo {}", args.join(" "));

    let status = Command::new(cargo)
        .args(args)
        .envs(envs.iter().copied())
        .status()
        .map_err(|error| format!("failed to run cargo: {error}"))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("`cargo {}` failed", args.join(" ")))
    }
}
