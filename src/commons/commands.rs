
pub enum AllowedCommands {
    Init, Reset
}

impl AllowedCommands {
    pub fn parse(cmd: &str) -> Option<AllowedCommands> {
        match cmd {
            "init" => Some(AllowedCommands::Init),
            "reset" => Some(AllowedCommands::Reset),
            _ => None
        }
    }
}