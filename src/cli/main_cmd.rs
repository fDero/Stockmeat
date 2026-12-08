/*---------------------------------------------------------------------+
|  ========================== SOURCE-CODE ============================ |
|     Author: fDero (francescodero@outlook.it - github.com/fDero)      |
|               LICENSE: MIT (https://mit-license.org)                 |
+---------------------------------------------------------------------*/

use anyhow::Result;
use clap::Parser;
use super::{EvalCommand, PlayCommand, ShowCommand};

#[derive(Parser, Debug, PartialEq, Eq)]
#[command(
    version,
    name = "stockmeat",
    bin_name = "stockmeat",
    about = "Stockmeat, a chess engine",
    arg_required_else_help = true
)]
pub enum MainCommand {
    Show(ShowCommand),
    Eval(EvalCommand),
    Play(PlayCommand),
}

impl MainCommand {
    pub fn execute(self) -> Result<()> {
        match self {
            MainCommand::Show(show) => show.execute(),
            MainCommand::Eval(eval) => eval.execute(),
            MainCommand::Play(play) => play.execute(),
        }
    }
}

/*---------------------------------------------------------------------+
|  =========================== UNIT-TESTS ============================ |
|     Author: fDero (francescodero@outlook.it - github.com/fDero)      |
|               LICENSE: MIT (https://mit-license.org)                 |
+---------------------------------------------------------------------*/

#[cfg(test)]
impl MainCommand {
    pub fn from_args(args: &[&str]) -> Result<MainCommand, clap::Error> {
        let argv = std::iter::once("stockmeat").chain(args.iter().copied());
        MainCommand::try_parse_from(argv)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn definition_is_consistent() {
        MainCommand::command().debug_assert();
    }

    #[test]
    fn unknown_commands_are_rejected() {
        assert!(MainCommand::from_args(&["search"]).is_err());
    }
}
