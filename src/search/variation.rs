/*---------------------------------------------------------------------+
|  ========================== SOURCE-CODE ============================ |
|     Author: fDero (francescodero@outlook.it - github.com/fDero)      |
|               LICENSE: MIT (https://mit-license.org)                 |
+---------------------------------------------------------------------*/

use std::fmt::{Debug, Formatter, Result};
use crate::model::Move;
use super::MAX_PLY;

#[derive(Clone)]
pub struct PrincipalVariation<const N: usize = MAX_PLY> {
    moves:   [[Move; N]; N],
    lengths: [usize; N],
}

impl<const N: usize> PrincipalVariation<N> {
    pub fn new() -> Self {
        Self { moves: [[Move::NULL; N]; N], lengths: [0; N] }
    }

    pub fn clear(&mut self, ply: usize) {
        self.lengths[ply] = 0;
    }

    pub fn update(&mut self, ply: usize, mov: Move) {
        let (upper, lower) = self.moves.split_at_mut(ply + 1);
        let child_len = self.lengths[ply + 1];
        upper[ply][0] = mov;
        upper[ply][1..=child_len].copy_from_slice(&lower[0][..child_len]);
        self.lengths[ply] = child_len + 1;
    }

    pub fn head(&self, ply: usize) -> Option<Move> {
        self.moves[ply][..self.lengths[ply]].first().copied()
    }

    pub fn principal(&self) -> &[Move] {
        &self.moves[0][..self.lengths[0]]
    }

    pub fn iter(&self) -> impl Iterator<Item = Move> + '_ {
        self.principal().iter().copied()
    }
}

impl<const N: usize> Debug for PrincipalVariation<N> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        formatter.debug_list().entries(self.iter()).finish()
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
    use crate::model::Square::*;

    #[test]
    fn update_prepends_the_move_to_the_child_line() {
        let (e4, e5) = (Move::from_squares(E2, E4), Move::from_squares(E7, E5));
        let mut variation = PrincipalVariation::<4>::new();
        variation.clear(1);
        variation.update(1, e5);
        variation.update(0, e4);
        assert_eq!(variation.principal(), &[e4, e5]);
        assert_eq!(variation.head(0), Some(e4));
    }

    #[test]
    fn cleared_lines_have_no_head() {
        let mut variation = PrincipalVariation::<4>::new();
        variation.update(0, Move::from_squares(E2, E4));
        variation.clear(0);
        assert_eq!(variation.head(0), None);
        assert!(variation.principal().is_empty());
    }
}
