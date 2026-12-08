/*---------------------------------------------------------------------+
|  ========================== SOURCE-CODE ============================ |
|     Author: fDero (francescodero@outlook.it - github.com/fDero)      |
|               LICENSE: MIT (https://mit-license.org)                 |
+---------------------------------------------------------------------*/

use std::io;
use std::sync::{Arc, Mutex};
use anyhow::{Context, Result};
use clap::Args;
use crate::cli::UciSession;
use crate::format::FenDecode;
use crate::model::{Color, Game, Move};
use crate::scores::Score;
use crate::search::SearchSettings;

#[derive(Args, Debug, PartialEq, Eq)]
pub struct EvalCommand {
    #[arg(long)] fen: String,
    #[arg(long)] depth: u64,
}

impl EvalCommand {
    pub fn execute(self) -> Result<()> {
        let game = Game::fen_decode(&self.fen)?;
        self.static_eval(game);
        self.depth_search(game)
    }

    fn static_eval(&self, game: Game) {
        let score = Score::from_centipawns(game.board.dynamic_combined_heuristic());
        println!("Static eval (depth=0): {}", self.show_score(score));
    }

    fn depth_search(&self, game: Game) -> Result<()> {
        let settings = SearchSettings { depth: Some(self.depth), ..Default::default() };
        let mut session = UciSession::new(None, None, Arc::default(), Arc::new(Mutex::new(io::sink())), game);
        session.handle_search(settings)?;
        let (best, line) = session.wait()?.context("the search found no move")?;
        let result = best.result;
        let score = match game.current_turn {
            Color::White => result.updated_score().score(),
            Color::Black => -result.updated_score().score(),
        };
        let line: Vec<String> = line.iter().map(Move::to_string).collect();
        println!("Search eval (depth={}): {}", best.depth, self.show_score(score));
        println!("Best line: {}", line.join(" "));
        println!("Nodes: {} in {} ms", result.nodes_counter(), result.search_duration().as_millis());
        Ok(())
    }

    fn show_score(&self, score: Score) -> String {
        match (score.mate_in_plies(), score.centipawns()) {
            (Some(plies), _)         => format!("#{}", (plies + 1).div_euclid(2)),
            (None, Some(centipawns)) => format!("{:+.2}", centipawns as f64 / 100.0),
            (None, None)             => unreachable!("a score is either a mate or centipawns"),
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
    use crate::format::STARTING_FEN;

    const MATE_IN_ONE: &str = "6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1";

    #[test]
    fn eval_takes_one_fen_and_a_depth() {
        let shallow = MainCommand::Eval(EvalCommand { fen: STARTING_FEN.into(), depth: 3 });
        assert_eq!(MainCommand::from_args(&["eval", "--fen", STARTING_FEN, "--depth", "3"]).unwrap(), shallow);
        assert!(MainCommand::from_args(&["eval", "--fen", STARTING_FEN]).is_err());
        assert!(MainCommand::from_args(&["eval", "--depth", "3"]).is_err());
        assert!(MainCommand::from_args(&["eval", "--fen", STARTING_FEN, "--depth", "-1"]).is_err());
    }

    #[test]
    fn eval_needs_a_fen() {
        assert!(MainCommand::from_args(&["eval"]).is_err());
        assert!(MainCommand::from_args(&["eval", "--fen"]).is_err());
    }

    #[test]
    fn broken_fens_fail_on_execution() {
        let eval = EvalCommand { fen: "not-a-fen".into(), depth: 1 };
        assert!(eval.execute().is_err());
    }

    #[test]
    fn shallow_search_runs() {
        let eval = EvalCommand { fen: MATE_IN_ONE.into(), depth: 2 };
        assert!(eval.execute().is_ok());
    }

    #[test]
    fn scores_read_like_lichess() {
        let eval = EvalCommand { fen: STARTING_FEN.into(), depth: 1 };
        assert_eq!(eval.show_score(Score::from_centipawns(32)), "+0.32");
        assert_eq!(eval.show_score(Score::from_centipawns(-150)), "-1.50");
        assert_eq!(eval.show_score(Score::from_mate_in_plies(3)), "#2");
        assert_eq!(eval.show_score(Score::from_mate_in_plies(-4)), "#-2");
    }
}
