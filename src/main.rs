mod cli;
mod config;
mod installer;

use anyhow::Context;
use clap::Parser;
use cli::Command;
use owo_colors::OwoColorize;
use log::{Level, LevelFilter, Metadata, Record};

pub struct Logger;

impl log::Log for Logger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= Level::Info
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            println!("{} - {}", record.level(), record.args());
        }
    }

    fn flush(&self) {}
}
static LOGGER: Logger = Logger;

fn execute(command: Command) -> anyhow::Result<()> {
    match command {
        Command::Add(params) => {
            installer::add(params)
                .context("Could not add dependency")?;
        }
        Command::Sync(params) => {
            installer::sync(&params)
                .context("Could not sync dependencies")?;
        }
        Command::Check(params) => {
            installer::check(&params)
                .context("Could not check dependencies")?;
        }
        Command::List(params) => {
            installer::list(&params).context("Could not list dependencies")?;
        }
    }

    Ok(())
}

fn main() {
    let cli = cli::Root::parse();

    let mut log_level = LevelFilter::Error;
    if cli.global_opts.debug {
        log_level = LevelFilter::Debug;
    }

    log::set_logger(&LOGGER)
        .map(|()| log::set_max_level(log_level))
        .expect("Failed to initialize logger.");

    if let Err(error) = execute(cli.command) {
        eprintln!("{}:", error.red());

        for cause in error.chain().skip(1) {
            eprintln!(" {} {}", "+".red(), cause);
        }

        std::process::exit(1);
    }
}

