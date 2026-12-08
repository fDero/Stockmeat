/*---------------------------------------------------------------------+
|  ========================== SOURCE-CODE ============================ |
|     Author: fDero (francescodero@outlook.it - github.com/fDero)      |
|               LICENSE: MIT (https://mit-license.org)                 |
+---------------------------------------------------------------------*/

use std::ops::Neg;
use crate::scores::Score;
use super::SearchLocals;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ApproxScore {
    Exact(Score),
    LessThan(Score),
    GreaterThan(Score),
}

impl ApproxScore {
    pub fn from_window(score: Score, locals: SearchLocals) -> ApproxScore {
        match () {
            _ if score <= locals.alpha => ApproxScore::LessThan(score),
            _ if score >= locals.beta  => ApproxScore::GreaterThan(score),
            _                          => ApproxScore::Exact(score),
        }
    }

    pub fn score(self) -> Score {
        match self {
            ApproxScore::Exact(score) => score,
            ApproxScore::LessThan(score) => score,
            ApproxScore::GreaterThan(score) => score,
        }
    }

    pub fn max(self, other: ApproxScore) -> ApproxScore {
        let bounds = |approx| match approx {
            ApproxScore::Exact(score)       => (Some(score), Some(score)),
            ApproxScore::LessThan(score)    => (None, Some(score)),
            ApproxScore::GreaterThan(score) => (Some(score), None),
        };
        let ((low_a, high_a), (low_b, high_b)) = (bounds(self), bounds(other));
        let lower = low_a.max(low_b);
        let upper = high_a.zip(high_b).map(|(a, b)| a.max(b));
        match (lower, upper) {
            (Some(low), Some(high)) if low == high => ApproxScore::Exact(low),
            (Some(low), None)                      => ApproxScore::GreaterThan(low),
            (_, Some(high))                        => ApproxScore::LessThan(high),
            (None, None)                           => unreachable!("one of the bounds is always finite"),
        }
    }

    pub fn lower_bound(self) -> Option<ApproxScore> {
        match self {
            ApproxScore::Exact(score)       => Some(ApproxScore::GreaterThan(score)),
            ApproxScore::GreaterThan(score) => Some(ApproxScore::GreaterThan(score)),
            ApproxScore::LessThan(_)        => None,
        }
    }

    pub fn bubble_up(self) -> ApproxScore {
        match self {
            ApproxScore::Exact(score)       => ApproxScore::Exact(score.bubble_up()),
            ApproxScore::LessThan(score)    => ApproxScore::LessThan(score.bubble_up()),
            ApproxScore::GreaterThan(score) => ApproxScore::GreaterThan(score.bubble_up()),
        }
    }
}

impl Neg for ApproxScore {
    type Output = ApproxScore;

    fn neg(self) -> ApproxScore {
        match self {
            ApproxScore::Exact(score)       => ApproxScore::Exact(-score),
            ApproxScore::LessThan(score)    => ApproxScore::GreaterThan(-score),
            ApproxScore::GreaterThan(score) => ApproxScore::LessThan(-score),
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
    use ApproxScore::*;

    fn cp(centipawns: i32) -> Score {
        Score::from_centipawns(centipawns)
    }

    #[test]
    fn window_decides_the_bound() {
        let locals = SearchLocals::new(0, 3, cp(-10), cp(20));
        assert_eq!(ApproxScore::from_window(cp(-10), locals), LessThan(cp(-10)));
        assert_eq!(ApproxScore::from_window(cp(0), locals), Exact(cp(0)));
        assert_eq!(ApproxScore::from_window(cp(20), locals), GreaterThan(cp(20)));
    }

    #[test]
    fn root_window_contains_every_score() {
        let root = SearchLocals::root(3);
        for plies in [1, -1] {
            let mate = Score::from_mate_in_plies(plies);
            assert_eq!(ApproxScore::from_window(mate, root), Exact(mate));
        }
    }

    #[test]
    fn fail_high_sibling_dominates() {
        assert_eq!(Exact(cp(20)).max(GreaterThan(cp(50))), GreaterThan(cp(50)));
        assert_eq!(Exact(cp(80)).max(GreaterThan(cp(50))), GreaterThan(cp(80)));
        assert_eq!(LessThan(cp(90)).max(GreaterThan(cp(50))), GreaterThan(cp(50)));
    }

    #[test]
    fn upper_bounds_combine_into_the_larger_one() {
        assert_eq!(LessThan(cp(5)).max(LessThan(cp(-30))), LessThan(cp(5)));
    }

    #[test]
    fn unrepresentable_range_is_widened_to_its_upper_bound() {
        assert_eq!(Exact(cp(5)).max(LessThan(cp(10))), LessThan(cp(10)));
    }

    #[test]
    fn negation_flips_the_bound() {
        assert_eq!(-Exact(cp(35)), Exact(cp(-35)));
        assert_eq!(-LessThan(cp(35)), GreaterThan(cp(-35)));
        assert_eq!(-GreaterThan(cp(35)), LessThan(cp(-35)));
        assert_eq!(-(-LessThan(cp(35))), LessThan(cp(35)));
    }

    #[test]
    fn bubble_up_keeps_the_bound() {
        let mate = Score::from_mate_in_plies(3);
        assert_eq!(Exact(mate).bubble_up(), Exact(mate.bubble_up()));
        assert_eq!(LessThan(mate).bubble_up(), LessThan(mate.bubble_up()));
        assert_eq!(GreaterThan(mate).bubble_up(), GreaterThan(mate.bubble_up()));
        assert_eq!(GreaterThan(cp(35)).bubble_up(), GreaterThan(cp(35)));
    }

    #[test]
    fn only_lower_bounds_survive_an_interruption() {
        assert_eq!(Exact(cp(35)).lower_bound(), Some(GreaterThan(cp(35))));
        assert_eq!(GreaterThan(cp(35)).lower_bound(), Some(GreaterThan(cp(35))));
        assert_eq!(LessThan(cp(35)).lower_bound(), None);
    }

    #[test]
    fn child_mate_becomes_parent_mate_one_ply_later() {
        let mated_now = Exact(Score::from_mate_in_plies(0));
        assert_eq!((-mated_now).bubble_up(), Exact(Score::from_mate_in_plies(1)));
    }
}
