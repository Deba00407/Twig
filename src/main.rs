mod commons;
mod utils;

use commons::commands::AllowedCommands;
use std::env;
use utils::repository_utils::GitRepository;

use crate::utils::repository_utils::Repository;

fn main() {
    // init an empty repo object
    let repo = GitRepository {};

    // collect the env variable for commands
    let user_commands: Vec<String> = env::args().collect();

    match user_commands.get(1) {
        Some(cmd) => match AllowedCommands::parse(cmd) {
            Some(AllowedCommands::Init) => {
                _ = repo.create_new();
            }
            Some(AllowedCommands::Reset) => {
                _ = repo.reset();
            }
            None => eprintln!("Unknown command: {cmd}"),
        },
        None => {
            eprintln!("Missing required commands.");
            println!("start a new repository with `init` command.")
        }
    };
}
