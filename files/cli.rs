//! Minimal command-line interface for the Aomei Dynamic Disk Manager Pro helper binary.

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
    "Aomei Dynamic Disk Manager Pro v4.6.3 - Windows helper\n\
     \n\
     USAGE:\n\
         aomei-dynamic-disk-manager-pro-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Aomei Dynamic Disk Manager Pro\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Aomei Dynamic Disk Manager Pro and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
