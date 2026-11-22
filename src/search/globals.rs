/*---------------------------------------------------------------------+
|  ========================== SOURCE-CODE ============================ |
|     Author: fDero (francescodero@outlook.it - github.com/fDero)      |
|               LICENSE: MIT (https://mit-license.org)                 |
+---------------------------------------------------------------------*/

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use derive_more::Constructor;
use crate::model::{Color, GameStatus, History, Move};
use super::{ApproxScore, PositionHash, PrincipalVariation, SearchLocals, SearchResult, TranspositionTable};
use super::ttable::TableEntry;

#[derive(Constructor)]
pub struct SearchGlobals {
    pub history:    History,
    pub principal:  PrincipalVariation,
    pub ttable:     TranspositionTable,
    pub generation: u8,
    pub started:    Instant,
    pub nodes:      u64,
    pub stop:       Arc<AtomicBool>,
    pub pondering:  Arc<AtomicBool>,
}

impl SearchGlobals {
    pub fn enter(&mut self, locals: SearchLocals) {
        self.principal.clear(locals.ply as usize);
        self.nodes += 1;
    }

    pub fn is_game_over(&self, locals: SearchLocals) -> bool {
        let status = self.history.latest().status(&self.history);
        !locals.is_root() && !matches!(status, GameStatus::Ongoing(_))
    }

    pub fn evaluate(&self) -> SearchResult {
        SearchResult::from_leaf(self.history.latest(), &self.history)
    }

    pub fn root_turn(&self, locals: SearchLocals) -> Color {
        let turn = self.history.latest().current_turn;
        match locals.ply % 2 {
            0 => turn,
            _ => turn.opposite(),
        }
    }

    pub fn best_move(&self, locals: SearchLocals) -> Option<Move> {
        self.principal.head(locals.ply as usize)
    }

    pub fn set_best_move(&mut self, locals: SearchLocals, mov: Move) {
        self.principal.update(locals.ply as usize, mov);
    }

    pub fn probe(&self) -> Option<TableEntry> {
        self.ttable.probe(PositionHash::for_game(&self.history.latest()))
    }

    pub fn store(&mut self, locals: SearchLocals, approx: ApproxScore) {
        let hash = PositionHash::for_game(&self.history.latest());
        let depth = locals.depth.min(u8::MAX as u64) as u8;
        let entry = TableEntry::new(hash, self.best_move(locals), approx, depth, self.generation);
        self.ttable.store(entry);
    }

    pub fn stop_when(&self, condition: bool) -> bool {
        self.stop.fetch_or(condition, Ordering::Relaxed) || condition
    }

    pub fn clock(&mut self) -> Option<Duration> {
        let pondering = self.pondering.load(Ordering::Relaxed);
        self.started = match pondering {
            true  => Instant::now(),
            false => self.started,
        };
        (!pondering).then(|| self.started.elapsed())
    }
}

/*---------------------------------------------------------------------+
|  =========================== UNIT-TESTS ============================ |
|     Author: fDero (francescodero@outlook.it - github.com/fDero)      |
|               LICENSE: MIT (https://mit-license.org)                 |
+---------------------------------------------------------------------*/

#[cfg(test)]
impl SearchGlobals {
    pub fn from_fen(fen: &str) -> Self {
        use crate::format::FenDecode;
        let history = History::from(crate::model::Game::fen_decode(fen).unwrap());
        let ttable = TranspositionTable::with_megabytes(1);
        SearchGlobals::new(history, PrincipalVariation::new(), ttable, 0, Instant::now(), 0, Arc::default(), Arc::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::STARTING_FEN;
    use crate::model::Square::*;
    use crate::scores::Score;

    const FOOLS_MATE: &str = "rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3";

    fn at_ply(ply: u64) -> SearchLocals {
        SearchLocals::new(ply, 3, Score::from_centipawns(-10), Score::from_centipawns(10))
    }

    #[test]
    fn entering_clears_the_line_and_counts_the_node() {
        let mut globals = SearchGlobals::from_fen(STARTING_FEN);
        globals.set_best_move(at_ply(0), Move::from_squares(E2, E4));
        globals.enter(at_ply(0));
        assert_eq!(globals.best_move(at_ply(0)), None);
        assert_eq!(globals.nodes, 1);
    }

    #[test]
    fn game_over_only_below_the_root() {
        let globals = SearchGlobals::from_fen(FOOLS_MATE);
        assert!(!globals.is_game_over(at_ply(0)));
        assert!(globals.is_game_over(at_ply(1)));
        assert!(!SearchGlobals::from_fen(STARTING_FEN).is_game_over(at_ply(1)));
    }

    #[test]
    fn root_turn_alternates_with_the_ply() {
        let globals = SearchGlobals::from_fen(STARTING_FEN);
        assert_eq!(globals.root_turn(at_ply(0)), Color::White);
        assert_eq!(globals.root_turn(at_ply(1)), Color::Black);
        assert_eq!(globals.root_turn(at_ply(2)), Color::White);
    }

    #[test]
    fn stored_entries_carry_the_best_move() {
        let mut globals = SearchGlobals::from_fen(STARTING_FEN);
        let e4 = Move::from_squares(E2, E4);
        let approx = ApproxScore::Exact(Score::from_centipawns(30));
        globals.enter(at_ply(0));
        globals.set_best_move(at_ply(0), e4);
        globals.store(at_ply(0), approx);
        let entry = globals.probe().unwrap();
        assert_eq!(entry.best_move(), Some(e4));
        assert_eq!(entry.approx_score(), approx);
        assert_eq!(entry.search_depth(), 3);
    }

    #[test]
    fn stop_flag_is_sticky() {
        let globals = SearchGlobals::from_fen(STARTING_FEN);
        assert!(!globals.stop_when(false));
        assert!(globals.stop_when(true));
        assert!(globals.stop_when(false));
    }

    #[test]
    fn clock_waits_for_ponderhit() {
        let mut globals = SearchGlobals::from_fen(STARTING_FEN);
        globals.started = Instant::now() - Duration::from_secs(60);
        globals.pondering.store(true, Ordering::Relaxed);
        assert_eq!(globals.clock(), None);
        globals.pondering.store(false, Ordering::Relaxed);
        assert!(globals.clock().unwrap() < Duration::from_secs(60));
    }
}
