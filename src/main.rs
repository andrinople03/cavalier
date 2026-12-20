use std::io::{Write, stdin, stdout};

use anyhow::{Context, Result};
use tracing_subscriber::EnvFilter;

use cavalier::position::Position;

fn main() -> Result<()> {
    init_tracing();

    match std::env::args().nth(1).as_deref() {
        None | Some("uci") => run_uci(),
        Some("repl") => run_repl(),
        Some(other) => anyhow::bail!("unknown mode '{other}' (valid are 'uci' and 'repl')"),
    }
}

fn init_tracing() {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn")),
        )
        .init();
}

fn run_uci() -> Result<()> {
    todo!("boucle protocole UCI")
}

fn run_repl() -> Result<()> {
    let mut position = Position::start_pos();
    println!("=======================================");
    println!("======== CAVALIER CHESS ENGINE ========");
    println!("=======================================");
    loop {
        print!("> ");
        stdout().flush().context("stdout flush")?;
        let Some(line) = stdin().lines().next() else {
            break;
        };
        let input = line.context("stdin read")?;
        match input.trim() {
            "q" => break,
            "d" => {
                print!("{position}");
                continue;
            }
            "db" => {
                println!("{position:?}");
                println!("{}", size_of::<Position>());
                continue;
            }
            "eval" => todo!("repl eval"),
            "" => continue,
            _ => (),
        }
        let Some((cmd, args)) = input.split_once(' ') else {
            println!("Unknown or invalid command");
            continue;
        };
        match cmd.trim() {
            "fen" => {
                position = Position::from_fen(args).unwrap_or_else(|e| {
                    println!("{e}");
                    Position::start_pos()
                });
                print!("{position}");
            }
            "m" => todo!("repl move"),
            "perft" => todo!("repl perft"),
            "search" => todo!("repl search"),
            _ => println!("Unknown command"),
        }
    }
    Ok(())
}
