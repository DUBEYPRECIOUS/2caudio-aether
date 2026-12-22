//! Minimal command-line interface for the 2Caudio Aether helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "2Caudio Aether v4.9.21 - Windows helper\n\
     \n\
     USAGE:\n\
         2caudio-aether-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update 2Caudio Aether\n\
         repair     Repair a broken installation\n\
         uninstall  Remove 2Caudio Aether and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
