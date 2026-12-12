//! Minimal command-line interface for the Pilgway 3D Coat helper binary.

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
    "Pilgway 3D Coat v3.8.3 - Windows helper\n\
     \n\
     USAGE:\n\
         pilgway-3d-coat-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Pilgway 3D Coat\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Pilgway 3D Coat and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
