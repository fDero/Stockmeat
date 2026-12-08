/*---------------------------------------------------------------------+
|  ========================== SOURCE-CODE ============================ |
|     Author: fDero (francescodero@outlook.it - github.com/fDero)      |
|               LICENSE: MIT (https://mit-license.org)                 |
+---------------------------------------------------------------------*/

use std::time::Instant;
use crate::model::History;
use super::{PrincipalVariation, SearchGlobals, SearchLocals, SearchResult, SearchSettings, TranspositionTable};
use super::MAX_PLY;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Iteration {
    pub depth:  u64,
    pub result: SearchResult,
}

impl SearchSettings {
    pub fn search(&self, history: History, ttable: TranspositionTable, principal: &mut PrincipalVariation) -> (Option<Iteration>, TranspositionTable) {
        let mut globals = SearchGlobals::init(history, ttable, principal);
        let best = deepen(self, &mut globals);
        (best, globals.ttable)
    }
}

fn deepen(settings: &SearchSettings, globals: &mut SearchGlobals) -> Option<Iteration> {
    prepare(globals);
    let max_depth = settings.depth.unwrap_or(MAX_PLY as u64 - 1);
    let mut best = None;
    for depth in 1..=max_depth {
        if let Some(iteration) = iterate(settings, globals, depth) {
            best = Some(iteration);
        }
        if settings.asap.is_raised() {
            break;
        }
    }
    best
}

fn prepare(globals: &mut SearchGlobals) {
    globals.started = Instant::now();
    globals.nodes = 0;
    globals.ttable.new_search();
}

fn iterate(settings: &SearchSettings, globals: &mut SearchGlobals, depth: u64) -> Option<Iteration> {
    let result = settings.negamax(globals, SearchLocals::root(depth))?;
    globals.principal.head(0).is_some().then_some(Iteration { depth, result })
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
    use crate::model::Move;
    use crate::model::Square::*;
    use crate::scores::Score;
    use crate::search::ApproxScore::*;
    use crate::search::{Flag, PositionHash};

    const MATE_IN_ONE: &str = "6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1";
    const STALEMATE:   &str = "7k/5Q2/6K1/8/8/8/8/8 b - - 0 1";
    const MIDDLEGAME:  &str = "r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4";

    fn up_to(depth: u64) -> SearchSettings {
        SearchSettings { depth: Some(depth), ..Default::default() }
    }

    fn deepening(fen: &str, settings: SearchSettings, ttable: TranspositionTable) -> (Option<Iteration>, TranspositionTable, PrincipalVariation) {
        let history = SearchGlobals::from_fen(fen).history;
        let mut principal = PrincipalVariation::new();
        let (best, ttable) = settings.search(history, ttable, &mut principal);
        (best, ttable, principal)
    }

    #[test]
    fn finds_the_mate() {
        let (best, _, principal) = deepening(MATE_IN_ONE, up_to(3), TranspositionTable::with_megabytes(1));
        let best = best.unwrap();
        assert_eq!(best.result.updated_score(), Exact(Score::from_mate_in_plies(1)));
        assert_eq!(principal.head(0), Some(Move::from_squares(A1, A8)));
    }

    #[test]
    fn the_table_survives_the_search() {
        let (_, ttable, _) = deepening(MIDDLEGAME, up_to(3), TranspositionTable::with_megabytes(1));
        let root = SearchGlobals::from_fen(MIDDLEGAME).history.latest();
        let entry = ttable.probe(PositionHash::for_game(&root)).unwrap();
        assert_eq!((entry.search_depth(), entry.generation()), (3, 1));
        let (_, ttable, _) = deepening(MIDDLEGAME, up_to(1), ttable);
        assert_eq!(ttable.generation(), 2);
    }

    #[test]
    fn stops_at_the_depth_limit() {
        let mut globals = SearchGlobals::from_fen(STARTING_FEN);
        let best = deepen(&up_to(3), &mut globals).unwrap();
        assert_eq!(best.depth, 3);
        assert_eq!(globals.principal.principal().len(), 3);
    }

    #[test]
    fn agrees_with_a_single_search_at_the_same_depth() {
        let best = deepen(&up_to(3), &mut SearchGlobals::from_fen(MIDDLEGAME)).unwrap();
        let single = SearchSettings::default().negamax(&mut SearchGlobals::from_fen(MIDDLEGAME), SearchLocals::root(3));
        assert_eq!(best.result.updated_score(), single.unwrap().updated_score());
    }

    #[test]
    fn a_stop_raised_before_the_search_is_honoured() {
        let settings = SearchSettings { asap: Flag::from(true), ..up_to(5) };
        let (best, _, principal) = deepening(STARTING_FEN, settings, TranspositionTable::with_megabytes(1));
        assert_eq!(best, None);
        assert_eq!(principal.head(0), None);
    }

    #[test]
    fn node_limits_count_from_the_start_of_the_search() {
        let settings = SearchSettings { nodes: Some(100), ..up_to(1) };
        let mut globals = SearchGlobals::from_fen(STARTING_FEN);
        globals.nodes = 1_000_000;
        assert_eq!(deepen(&settings, &mut globals).unwrap().depth, 1);
    }

    #[test]
    fn each_search_is_a_new_generation() {
        let mut globals = SearchGlobals::from_fen(STARTING_FEN);
        deepen(&up_to(1), &mut globals);
        deepen(&up_to(1), &mut globals);
        assert_eq!(globals.ttable.generation(), 2);
    }

    #[test]
    fn interrupted_search_keeps_a_completed_line() {
        let settings = SearchSettings { nodes: Some(2_000), ..Default::default() };
        let mut globals = SearchGlobals::from_fen(STARTING_FEN);
        let best = deepen(&settings, &mut globals).unwrap();
        assert!(settings.asap.is_raised());
        assert!(best.depth >= 2, "{best:?}");
        assert!(!globals.principal.principal().is_empty());
    }

    #[test]
    fn moveless_positions_have_no_iteration() {
        assert_eq!(deepen(&up_to(3), &mut SearchGlobals::from_fen(STALEMATE)), None);
    }
}
