/*---------------------------------------------------------------------+
|  ========================== RUST-MODULE ============================ |
|     Author: fDero (francescodero@outlook.it - github.com/fDero)      |
|               LICENSE: MIT (https://mit-license.org)                 |
+---------------------------------------------------------------------*/

mod main_cmd;
mod show_cmd;
mod eval_cmd;
mod play_cmd;
mod uci_session;

pub use main_cmd::MainCommand;
pub use show_cmd::ShowCommand;
pub use eval_cmd::EvalCommand;
pub use play_cmd::PlayCommand;
pub use uci_session::UciSession;

const SEARCH_STACK_SIZE: usize = match usize::from_str_radix(env!("RUST_MIN_STACK"), 10) {
    Ok(value) => value,
    Err(_)    => panic!("`RUST_MIN_STACK` in .cargo/config.toml is not a valid usize"),
};
