/*---------------------------------------------------------------------+
|  ========================== RUST-MODULE ============================ |
|     Author: fDero (francescodero@outlook.it - github.com/fDero)      |
|               LICENSE: MIT (https://mit-license.org)                 |
+---------------------------------------------------------------------*/

mod approx;
mod result;
mod ttable;
mod hashing;
mod variation;
mod locals;
mod globals;
mod settings;
mod flag;
mod iterations;

pub use hashing::PositionHash;
pub use approx::ApproxScore;
pub use result::SearchResult;
pub use variation::PrincipalVariation;
pub use ttable::TranspositionTable;
pub use locals::SearchLocals;
pub use globals::SearchGlobals;
pub use settings::SearchSettings;
pub use flag::Flag;
pub use iterations::Iteration;

use std::time::Duration;

const MAX_PLY: usize = match usize::from_str_radix(env!("MAX_PLY"), 10) {
    Ok(value) => value,
    Err(_)    => panic!("`MAX_PLY` in .cargo/config.toml is not a valid usize"),
};

const TIME_CHECK_INTERVAL: u64 = match u64::from_str_radix(env!("TIME_CHECK_INTERVAL"), 10) {
    Ok(value) => value,
    Err(_)    => panic!("`TIME_CHECK_INTERVAL` in .cargo/config.toml is not a valid u64"),
};

const DEFAULT_MOVES_TO_GO: u64 = match u64::from_str_radix(env!("DEFAULT_MOVES_TO_GO"), 10) {
    Ok(value) => value,
    Err(_)    => panic!("`DEFAULT_MOVES_TO_GO` in .cargo/config.toml is not a valid u64"),
};

const TIME_MARGIN: Duration = Duration::from_millis(match u64::from_str_radix(env!("TIME_MARGIN_MS"), 10) {
    Ok(value) => value,
    Err(_)    => panic!("`TIME_MARGIN_MS` in .cargo/config.toml is not a valid u64"),
});
