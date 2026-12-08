/*---------------------------------------------------------------------+
|  ========================== SOURCE-CODE ============================ |
|     Author: fDero (francescodero@outlook.it - github.com/fDero)      |
|               LICENSE: MIT (https://mit-license.org)                 |
+---------------------------------------------------------------------*/

use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Default)]
pub struct Flag(AtomicBool);

impl Flag {
    pub fn is_raised(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    pub fn raise(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn lower(&self) {
        self.0.store(false, Ordering::Relaxed);
    }

    pub fn raise_when(&self, condition: bool) -> bool {
        self.0.fetch_or(condition, Ordering::Relaxed) || condition
    }
}

impl From<bool> for Flag {
    fn from(raised: bool) -> Self {
        Flag(AtomicBool::new(raised))
    }
}

impl Clone for Flag {
    fn clone(&self) -> Self {
        Flag::from(self.is_raised())
    }
}

impl PartialEq for Flag {
    fn eq(&self, other: &Self) -> bool {
        self.is_raised() == other.is_raised()
    }
}

impl Eq for Flag {}

/*---------------------------------------------------------------------+
|  =========================== UNIT-TESTS ============================ |
|     Author: fDero (francescodero@outlook.it - github.com/fDero)      |
|               LICENSE: MIT (https://mit-license.org)                 |
+---------------------------------------------------------------------*/

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raise_and_lower() {
        let flag = Flag::default();
        assert!(!flag.is_raised());
        flag.raise();
        assert!(flag.is_raised());
        flag.lower();
        assert!(!flag.is_raised());
    }

    #[test]
    fn raising_when_is_sticky() {
        let flag = Flag::default();
        assert!(!flag.raise_when(false));
        assert!(flag.raise_when(true));
        assert!(flag.raise_when(false));
    }

    #[test]
    fn clones_are_snapshots() {
        let flag = Flag::from(true);
        let clone = flag.clone();
        flag.lower();
        assert!(clone.is_raised());
        assert_ne!(flag, clone);
    }
}
