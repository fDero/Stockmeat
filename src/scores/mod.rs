/*---------------------------------------------------------------------+
|  ========================== RUST-MODULE ============================ |
|     Author: fDero (francescodero@outlook.it - github.com/fDero)      |
|               LICENSE: MIT (https://mit-license.org)                 |
+---------------------------------------------------------------------*/

mod score;
mod combined;
mod pawns;
mod knights;
mod bishops;
mod rooks;
mod queens;
mod kings;

pub use score::Score;

const MATE_SCORE: i32 = match i32::from_str_radix(env!("MATE_SCORE"), 10) {
    Ok(value) => value,
    Err(_)    => panic!("`MATE_SCORE` in .cargo/config.toml is not a valid i32"),
};

const MAX_CENTIPAWNS: i32 = match i32::from_str_radix(env!("MAX_CENTIPAWNS"), 10) {
    Ok(value) => value,
    Err(_)    => panic!("`MAX_CENTIPAWNS` in .cargo/config.toml is not a valid i32"),
};

const MAX_MATE_DISTANCE: i32 = match i32::from_str_radix(env!("MAX_PLY"), 10) {
    Ok(value) => value,
    Err(_)    => panic!("`MAX_PLY` in .cargo/config.toml is not a valid i32"),
};