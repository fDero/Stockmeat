/*---------------------------------------------------------------------+
|  ========================== SOURCE-CODE ============================ |
|     Author: fDero (francescodero@outlook.it - github.com/fDero)      |
|               LICENSE: MIT (https://mit-license.org)                 |
+---------------------------------------------------------------------*/

use std::io;
use std::sync::{Arc, Mutex};
use anyhow::Result;
use clap::{Args, ValueEnum};
use crate::cli::UciSession;
use crate::model::Game;
use crate::search::TranspositionTable;

#[derive(Args, Debug, PartialEq, Eq)]
pub struct PlayCommand {
    #[arg(long, value_enum)]
    protocol: Protocol,
}

#[derive(ValueEnum, Copy, Clone, Debug, PartialEq, Eq)]
pub enum Protocol { Uci }

impl PlayCommand {
    pub fn execute(self) -> Result<()> {
        match self.protocol {
            Protocol::Uci => {
                let stdout = Arc::new(Mutex::new(io::stdout()));
                let session = UciSession::new(
                    None,
                    Some(TranspositionTable::default()),
                    Arc::default(),
                    stdout,
                    Game::default()
                );
                session.handle_txt(io::stdin().lock())
            }
        }
    }
}

/*---------------------------------------------------------------------+
|  =========================== UNIT-TESTS ============================ |
|     Author: fDero (francescodero@outlook.it - github.com/fDero)      |
|               LICENSE: MIT (https://mit-license.org)                 |
+---------------------------------------------------------------------*/

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::MainCommand;

    #[test]
    fn play_needs_a_known_protocol() {
        let uci = MainCommand::Play(PlayCommand { protocol: Protocol::Uci });
        assert_eq!(MainCommand::from_args(&["play", "--protocol", "uci"]).unwrap(), uci);
        assert!(MainCommand::from_args(&["play", "--protocol", "xboard"]).is_err());
        assert!(MainCommand::from_args(&["play"]).is_err());
    }
}
