/*---------------------------------------------------------------------+
|  ========================== SOURCE-CODE ============================ |
|     Author: fDero (francescodero@outlook.it - github.com/fDero)      |
|               LICENSE: MIT (https://mit-license.org)                 |
+---------------------------------------------------------------------*/

use std::time::{Duration, Instant};
use crate::model::{Color, Move, MoveList, MAX_MOVES};
use super::{ApproxScore, Flag, SearchGlobals, SearchLocals, SearchResult};
use super::{DEFAULT_MOVES_TO_GO, TIME_CHECK_INTERVAL, TIME_MARGIN};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SearchSettings {
    pub asap:        Flag,
    pub ponder:      Flag,
    pub infinite:    bool,
    pub searchmoves: Vec<Move>,
    pub movetime:    Option<Duration>,
    pub wtime:       Option<Duration>,
    pub btime:       Option<Duration>,
    pub winc:        Option<Duration>,
    pub binc:        Option<Duration>,
    pub movestogo:   Option<u64>,
    pub depth:       Option<u64>,
    pub nodes:       Option<u64>,
}

impl SearchSettings {
    pub fn negamax(&self, globals: &mut SearchGlobals, locals: SearchLocals) -> Option<SearchResult> {
        globals.enter(locals);
        let stopped = self.should_stop(globals, locals);
        let is_leaf = locals.is_leaf() || globals.is_game_over(locals);
        match () {
            _ if stopped => None,
            _ if is_leaf => Some(globals.evaluate()),
            _            => self.search_node(globals, locals),
        }
    }

    fn search_node(&self, globals: &mut SearchGlobals, locals: SearchLocals) -> Option<SearchResult> {
        let chrono = Instant::now();
        let entry = globals.probe();
        let hash_move = entry.and_then(|entry| entry.best_move());
        match entry.filter(|&entry| locals.accepts(entry)) {
            Some(entry) => Some(SearchResult::from_table(entry.approx_score(), locals.depth, chrono.elapsed())),
            None        => self.search_moves(globals, locals, hash_move),
        }
    }

    fn search_moves(&self, globals: &mut SearchGlobals, locals: SearchLocals, hash_move: Option<Move>) -> Option<SearchResult> {
        let chrono = Instant::now();
        let mut window = locals;
        let mut best: Option<SearchResult> = None;
        for mov in self.get_moves(globals, locals, hash_move) {
            let Some(result) = self.search_child(globals, window, mov) else {
                return Self::interrupted(best, locals, chrono);
            };
            best = Some(best.map_or(result, |best| best.merge(result)));
            if window.raise(result.updated_score().score()) {
                globals.set_best_move(locals, mov);
            }
            if window.fails_high() {
                break;
            }
        }
        let Some(best) = best else {
            return Some(globals.evaluate());
        };
        let approx = ApproxScore::from_window(best.updated_score().score(), locals);
        if !self.is_restricted(locals) {
            globals.store(locals, approx);
        }
        Some(best.conclude(approx, chrono.elapsed()))
    }

    fn search_child(&self, globals: &mut SearchGlobals, window: SearchLocals, mov: Move) -> Option<SearchResult> {
        globals.history.play(mov);
        let result = self.negamax(globals, window.child());
        globals.history.takeback();
        result.map(SearchResult::lift)
    }

    fn interrupted(best: Option<SearchResult>, locals: SearchLocals, chrono: Instant) -> Option<SearchResult> {
        let best = best.filter(|_| locals.is_root())?;
        let bound = best.updated_score().lower_bound()?;
        Some(best.conclude(bound, chrono.elapsed()))
    }

    pub fn is_restricted(&self, locals: SearchLocals) -> bool {
        locals.is_root() && !self.searchmoves.is_empty()
    }

    pub fn get_moves(&self, globals: &SearchGlobals, locals: SearchLocals, hash_move: Option<Move>) -> MoveList<MAX_MOVES> {
        let mut moves: MoveList<MAX_MOVES> = match self.is_restricted(locals) {
            true  => self.searchmoves.iter().copied().collect(),
            false => globals.history.latest().get_legal_moves(),
        };
        if let Some(index) = moves.iter().position(|&mov| Some(mov) == hash_move) {
            moves.swap(0, index);
        }
        moves
    }

    pub fn should_stop(&self, globals: &mut SearchGlobals, locals: SearchLocals) -> bool {
        let out_of_nodes = self.nodes.is_some_and(|limit| globals.nodes >= limit);
        let out_of_time  = globals.nodes % TIME_CHECK_INTERVAL == 0 && self.is_out_of_time(globals, locals);
        self.asap.raise_when(out_of_nodes || out_of_time)
    }

    pub fn is_out_of_time(&self, globals: &mut SearchGlobals, locals: SearchLocals) -> bool {
        let budget = self.time_budget(globals.root_turn(locals));
        match (globals.clock(self.ponder.is_raised()), budget) {
            _ if self.infinite            => false,
            (Some(elapsed), Some(budget)) => elapsed >= budget,
            _                             => false,
        }
    }

    pub fn time_budget(&self, turn: Color) -> Option<Duration> {
        let (time, inc) = match turn {
            Color::White => (self.wtime, self.winc),
            Color::Black => (self.btime, self.binc),
        };
        let moves_to_go = self.movestogo.unwrap_or(DEFAULT_MOVES_TO_GO).max(1) as u32;
        let share = time.map(|time| (time / moves_to_go + inc.unwrap_or_default()).min(time.saturating_sub(TIME_MARGIN)));
        self.movetime.or(share)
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
    use crate::format::STARTING_FEN;
    use crate::model::{GameStatus, History};
    use crate::model::Square::*;
    use crate::scores::Score;
    use crate::search::ApproxScore::*;

    const MATE_IN_ONE: &str = "6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1";
    const STALEMATE:   &str = "7k/5Q2/6K1/8/8/8/8/8 b - - 0 1";
    const MIDDLEGAME:  &str = "r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4";

    fn millis(millis: u64) -> Option<Duration> {
        Some(Duration::from_millis(millis))
    }

    fn search(settings: &SearchSettings, fen: &str, depth: u64) -> (Option<SearchResult>, SearchGlobals<'static>) {
        let mut globals = SearchGlobals::from_fen(fen);
        let result = settings.negamax(&mut globals, SearchLocals::root(depth));
        (result, globals)
    }

    fn reference(history: &mut History, depth: u64, ply: u64) -> Score {
        let game = history.latest();
        let status = game.status(history);
        let moves = match status {
            GameStatus::Ongoing(moves) if depth > 0 => moves,
            _ if depth > 0 && ply == 0 => game.get_legal_moves(),
            _ => Default::default(),
        };
        let leaf = SearchResult::from_leaf(game, history).updated_score().score();
        let children = moves.into_iter().map(|mov| {
            history.play(mov);
            let score = -reference(history, depth - 1, ply + 1);
            history.takeback();
            score.bubble_up()
        });
        children.max().unwrap_or(leaf)
    }

    #[test]
    fn movetime_beats_the_clock() {
        let settings = SearchSettings { movetime: millis(700), wtime: millis(60_000), ..Default::default() };
        assert_eq!(settings.time_budget(Color::White), millis(700));
    }

    #[test]
    fn clock_is_shared_among_the_moves_to_go() {
        let settings = SearchSettings { wtime: millis(30_000), winc: millis(100), btime: millis(10_000), movestogo: Some(10), ..Default::default() };
        assert_eq!(settings.time_budget(Color::White), millis(3_100));
        assert_eq!(settings.time_budget(Color::Black), millis(1_000));
    }

    #[test]
    fn budget_never_exceeds_the_clock() {
        let settings = SearchSettings { wtime: millis(100), winc: millis(5_000), movestogo: Some(0), ..Default::default() };
        assert_eq!(settings.time_budget(Color::White), millis(50));
        assert_eq!(SearchSettings::default().time_budget(Color::White), None);
    }

    #[test]
    fn searchmoves_only_restrict_the_root() {
        let e4 = Move::from_squares(E2, E4);
        let settings = SearchSettings { searchmoves: vec![e4], ..Default::default() };
        let globals = SearchGlobals::from_fen(STARTING_FEN);
        let root = SearchLocals::root(3);
        assert_eq!(settings.get_moves(&globals, root, None).as_slice(), &[e4]);
        assert_eq!(settings.get_moves(&globals, root.child(), None).len(), 20);
    }

    #[test]
    fn hash_move_goes_first() {
        let d4 = Move::from_squares(D2, D4);
        let globals = SearchGlobals::from_fen(STARTING_FEN);
        let moves = SearchSettings::default().get_moves(&globals, SearchLocals::root(3), Some(d4));
        assert_eq!(moves[0], d4);
        assert_eq!(moves.len(), 20);
    }

    #[test]
    fn node_limit_raises_the_stop_flag() {
        let settings = SearchSettings { nodes: Some(5), ..Default::default() };
        let mut globals = SearchGlobals::from_fen(STARTING_FEN);
        globals.nodes = 5;
        assert!(settings.should_stop(&mut globals, SearchLocals::root(3)));
        assert!(settings.asap.is_raised());
    }

    #[test]
    fn finds_mate_in_one() {
        let (result, globals) = search(&SearchSettings::default(), MATE_IN_ONE, 3);
        assert_eq!(result.unwrap().updated_score(), Exact(Score::from_mate_in_plies(1)));
        assert_eq!(globals.principal.principal(), &[Move::from_squares(A1, A8)]);
    }

    #[test]
    fn moveless_root_is_scored_as_a_leaf() {
        let (result, globals) = search(&SearchSettings::default(), STALEMATE, 3);
        assert_eq!(result.unwrap().updated_score(), Exact(Score::from_centipawns(0)));
        assert!(globals.principal.principal().is_empty());
    }

    #[test]
    fn agrees_with_plain_negamax() {
        for fen in [STARTING_FEN, MIDDLEGAME, MATE_IN_ONE] {
            let (result, _) = search(&SearchSettings::default(), fen, 3);
            let mut history = SearchGlobals::from_fen(fen).history;
            let expected = reference(&mut history, 3, 0);
            assert_eq!(result.unwrap().updated_score(), Exact(expected), "{fen}");
        }
    }

    #[test]
    fn principal_variation_is_as_long_as_the_search() {
        let (_, globals) = search(&SearchSettings::default(), MIDDLEGAME, 3);
        assert_eq!(globals.principal.principal().len(), 3);
    }

    #[test]
    fn searchmoves_pick_the_best_move_among_them() {
        let rook_lift = Move::from_squares(A1, A2);
        let settings = SearchSettings { searchmoves: vec![rook_lift], ..Default::default() };
        let (_, globals) = search(&settings, MATE_IN_ONE, 2);
        assert_eq!(globals.principal.head(0), Some(rook_lift));
        assert!(globals.probe().is_none());
    }

    #[test]
    fn raised_stop_flag_aborts_the_search() {
        let settings = SearchSettings { asap: Flag::from(true), ..Default::default() };
        let mut globals = SearchGlobals::from_fen(STARTING_FEN);
        assert_eq!(settings.negamax(&mut globals, SearchLocals::root(3)), None);
    }

    #[test]
    fn interrupted_root_keeps_a_lower_bound() {
        let settings = SearchSettings { nodes: Some(40), ..Default::default() };
        let (result, globals) = search(&settings, STARTING_FEN, 2);
        let result = result.unwrap();
        assert!(matches!(result.updated_score(), GreaterThan(_)), "{result:?}");
        assert!(globals.principal.head(0).is_some());
    }

    #[test]
    fn node_counts_include_every_visited_node() {
        let (result, globals) = search(&SearchSettings::default(), MIDDLEGAME, 2);
        assert_eq!(result.unwrap().nodes_counter(), globals.nodes);
    }
}
