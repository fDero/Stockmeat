/*---------------------------------------------------------------------+
|  ========================== SOURCE-CODE ============================ |
|     Author: fDero (francescodero@outlook.it - github.com/fDero)      |
|               LICENSE: MIT (https://mit-license.org)                 |
+---------------------------------------------------------------------*/

use derive_more::Constructor;
use crate::scores::Score;
use super::ApproxScore;
use super::ttable::TableEntry;
use super::MAX_PLY;

#[derive(Constructor, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SearchLocals {
    pub ply:   u64,
    pub depth: u64,
    pub alpha: Score,
    pub beta:  Score,
}

impl SearchLocals {
    pub fn root(depth: u64) -> Self {
        let infinity = -Score::from_mate_in_plies(0);
        SearchLocals::new(0, depth, -infinity, infinity)
    }

    pub fn is_root(self) -> bool {
        self.ply == 0
    }

    pub fn is_leaf(self) -> bool {
        self.depth == 0 || self.ply as usize >= MAX_PLY - 1
    }

    pub fn child(self) -> Self {
        let alpha = -self.beta.bubble_down_lower();
        let beta  = -self.alpha.bubble_down_upper();
        SearchLocals::new(self.ply + 1, self.depth - 1, alpha, beta)
    }

    pub fn raise(&mut self, score: Score) -> bool {
        let improved = score > self.alpha;
        self.alpha = self.alpha.max(score);
        improved
    }

    pub fn fails_high(self) -> bool {
        self.alpha >= self.beta
    }

    pub fn classify(self, score: Score) -> ApproxScore {
        match () {
            _ if score <= self.alpha => ApproxScore::LessThan(score),
            _ if score >= self.beta  => ApproxScore::GreaterThan(score),
            _                        => ApproxScore::Exact(score),
        }
    }

    pub fn accepts(self, entry: TableEntry) -> bool {
        let deep_enough = entry.search_depth() as u64 >= self.depth;
        let conclusive = match entry.approx_score() {
            ApproxScore::Exact(score)       => score <= self.alpha || score >= self.beta,
            ApproxScore::GreaterThan(score) => score >= self.beta,
            ApproxScore::LessThan(score)    => score <= self.alpha,
        };
        !self.is_root() && deep_enough && conclusive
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
    use crate::search::PositionHash;
    use ApproxScore::*;

    fn cp(centipawns: i32) -> Score {
        Score::from_centipawns(centipawns)
    }

    fn window(ply: u64, depth: u64, alpha: i32, beta: i32) -> SearchLocals {
        SearchLocals::new(ply, depth, cp(alpha), cp(beta))
    }

    fn entry(approx: ApproxScore, depth: u8) -> TableEntry {
        TableEntry::new(PositionHash::default(), None, approx, depth, 0)
    }

    #[test]
    fn root_window_contains_every_score() {
        let root = SearchLocals::root(3);
        assert!(root.is_root());
        assert_eq!(root.classify(Score::from_mate_in_plies(1)), Exact(Score::from_mate_in_plies(1)));
        assert_eq!(root.classify(Score::from_mate_in_plies(-1)), Exact(Score::from_mate_in_plies(-1)));
    }

    #[test]
    fn leaves_are_out_of_depth_or_out_of_plies() {
        assert!(window(4, 0, -10, 10).is_leaf());
        let last_ply = MAX_PLY as u64 - 1;
        assert!(window(last_ply, 5, -10, 10).is_leaf());
        assert!(!window(last_ply - 1, 1, -10, 10).is_leaf());
    }

    #[test]
    fn child_flips_the_window() {
        assert_eq!(window(2, 3, -10, 20).child(), window(3, 2, -20, 10));
    }

    #[test]
    fn child_widens_mate_bounds_by_one_ply() {
        let mate = Score::from_mate_in_plies(5);
        let parent = SearchLocals::new(0, 3, -mate, mate);
        let child = parent.child();
        assert_eq!(child.alpha, -Score::from_mate_in_plies(4));
        assert_eq!(child.beta, Score::from_mate_in_plies(4));
    }

    #[test]
    fn raise_only_reports_strict_improvements() {
        let mut locals = window(0, 3, -10, 20);
        assert!(!locals.raise(cp(-10)));
        assert!(locals.raise(cp(5)));
        assert!(!locals.raise(cp(-50)));
        assert_eq!(locals.alpha, cp(5));
        assert!(!locals.fails_high());
        assert!(locals.raise(cp(20)));
        assert!(locals.fails_high());
    }

    #[test]
    fn classify_against_the_window() {
        let locals = window(0, 3, -10, 20);
        assert_eq!(locals.classify(cp(-10)), LessThan(cp(-10)));
        assert_eq!(locals.classify(cp(0)), Exact(cp(0)));
        assert_eq!(locals.classify(cp(20)), GreaterThan(cp(20)));
    }

    #[test]
    fn table_entries_must_be_conclusive() {
        let locals = window(1, 3, -10, 20);
        assert!(locals.accepts(entry(Exact(cp(-15)), 3)));
        assert!(locals.accepts(entry(Exact(cp(25)), 3)));
        assert!(!locals.accepts(entry(Exact(cp(0)), 3)));
        assert!(locals.accepts(entry(GreaterThan(cp(20)), 3)));
        assert!(!locals.accepts(entry(GreaterThan(cp(-15)), 3)));
        assert!(locals.accepts(entry(LessThan(cp(-10)), 3)));
        assert!(!locals.accepts(entry(LessThan(cp(25)), 3)));
    }

    #[test]
    fn table_entries_must_be_deep_enough_and_not_at_the_root() {
        let conclusive = entry(Exact(cp(50)), 3);
        assert!(window(1, 2, -10, 20).accepts(conclusive));
        assert!(!window(1, 4, -10, 20).accepts(conclusive));
        assert!(!window(0, 2, -10, 20).accepts(conclusive));
    }
}
