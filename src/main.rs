/*---------------------------------------------------------------------+
|  ========================== SOURCE-CODE ============================ |
|     Author: fDero (francescodero@outlook.it - github.com/fDero)      |
|               LICENSE: MIT (https://mit-license.org)                 |
+---------------------------------------------------------------------*/

mod cli;
mod format;
mod model;
mod moves;
mod patterns;
mod search;
mod scores;

use clap::Parser;
use cli::MainCommand;

fn main() -> anyhow::Result<()> {
    MainCommand::parse().execute()
}
