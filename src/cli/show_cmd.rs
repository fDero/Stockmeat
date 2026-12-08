/*---------------------------------------------------------------------+
|  ========================== SOURCE-CODE ============================ |
|     Author: fDero (francescodero@outlook.it - github.com/fDero)      |
|               LICENSE: MIT (https://mit-license.org)                 |
+---------------------------------------------------------------------*/

use anyhow::Result;
use clap::Args;
use crate::format::FenDecode;
use crate::model::Game;

#[derive(Args, Debug, PartialEq, Eq)]
pub struct ShowCommand {
    #[arg(long)]
    fen: String,
}

impl ShowCommand {
    pub fn execute(self) -> Result<()> {
        let game = Game::fen_decode(&self.fen)?;
        print!("{game}");
        Ok(())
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
    use crate::format::STARTING_FEN;

    #[test]
    fn show_takes_one_fen() {
        let expected = MainCommand::Show(ShowCommand { fen: STARTING_FEN.into() });
        assert_eq!(MainCommand::from_args(&["show", "--fen", STARTING_FEN]).unwrap(), expected);
    }

    #[test]
    fn show_needs_a_fen() {
        assert!(MainCommand::from_args(&["show"]).is_err());
        assert!(MainCommand::from_args(&["show", "--fen"]).is_err());
    }

    #[test]
    fn broken_fens_fail_on_execution() {
        let show = ShowCommand { fen: "not-a-fen".into() };
        assert!(show.execute().is_err());
    }
}
