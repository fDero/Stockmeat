/*---------------------------------------------------------------------+
|  ========================== SOURCE-CODE ============================ |
|     Author: fDero (francescodero@outlook.it - github.com/fDero)      |
|               LICENSE: MIT (https://mit-license.org)                 |
+---------------------------------------------------------------------*/

use std::fmt::Display;
use std::io::{BufRead, Write};
use std::process;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use anyhow::Result;
use derive_more::Constructor;
use crate::format::uci_incoming::{UciDecode, UciIncoming};
use crate::format::uci_outgoing::UciOutgoing;
use crate::model::{Game, History, Move};
use crate::search::{Iteration, PrincipalVariation, SearchSettings, TranspositionTable};
use super::SEARCH_STACK_SIZE;

#[derive(Constructor)]
pub struct UciSession<W: Write + Send + 'static> {
    thread:   Option<JoinHandle<Result<(Option<Iteration>, TranspositionTable, Vec<Move>)>>>,
    ttable:   Option<TranspositionTable>,
    settings: Arc<SearchSettings>,
    output:   Arc<Mutex<W>>,
    game:     Game,
}

impl<W: Write + Send + 'static> UciSession<W> {
    fn handle_cmd(&mut self, command: UciIncoming) -> Result<()> {
        let cleanup = TranspositionTable::clear;
        match command {
            UciIncoming::Quit           => self.halt().map(|_| process::exit(0)),
            UciIncoming::Uci            => Self::reply(&self.output, UciOutgoing::UciOk),
            UciIncoming::IsReady        => Self::reply(&self.output, UciOutgoing::ReadyOk),
            UciIncoming::Position(game) => self.halt().map(|_| self.game = game),
            UciIncoming::Go(settings)   => self.halt().and_then(|_| self.handle_search(settings)),
            UciIncoming::UciNewGame     => self.halt().map(|_| self.ttable.iter_mut().for_each(cleanup)),
            UciIncoming::UciSetHash(tt) => self.halt().map(|_| self.ttable = Some(tt)),
            UciIncoming::PonderHit      => self.ponderhit(),
            UciIncoming::Stop           => self.halt(),
            UciIncoming::Ignored        => Ok(()),
        }
    }

    pub fn handle_txt(mut self, input: impl BufRead) -> Result<()> {
        for line in input.lines() {
            let Ok(command) = UciIncoming::uci_decode(&line?) else {
                continue;
            };
            self.handle_cmd(command)?;
        }
        match self.settings.infinite || self.settings.ponder.is_raised() {
            true  => self.halt(),
            false => self.wait().map(|_| ()),
        }
    }

    pub fn handle_search(&mut self, settings: SearchSettings) -> Result<()> {
        self.settings = Arc::new(settings);
        let (game, settings, output) = (self.game, Arc::clone(&self.settings), Arc::clone(&self.output));
        let ttable = self.ttable.take().unwrap_or_default();
        let thread = thread::Builder::new().stack_size(SEARCH_STACK_SIZE).spawn(move || {
            let mut principal = PrincipalVariation::new();
            let (best, ttable) = settings.search(History::from(game), ttable, &mut principal);
            let line = principal.principal().to_vec();
            let moves = line.iter().copied().take(2).collect();
            while !settings.asap.is_raised() && (settings.infinite || settings.ponder.is_raised()) {
                thread::park();
            }
            if let Some(best) = &best {
                Self::reply(&output, UciOutgoing::Pv(line.clone()))?;
                Self::reply(&output, UciOutgoing::Info(best.result))?;
            }
            Self::reply(&output, UciOutgoing::BestMove(moves))?;
            Ok((best, ttable, line))
        })?;
        self.thread = Some(thread);
        Ok(())
    }

    pub fn wait(&mut self) -> Result<Option<(Iteration, Vec<Move>)>> {
        let Some(thread) = self.thread.take() else {
            return Ok(None);
        };
        let (best, ttable, line) = thread.join().expect("the search thread panicked")?;
        self.ttable = Some(ttable);
        Ok(best.map(|best| (best, line)))
    }

    fn halt(&mut self) -> Result<()> {
        self.settings.asap.raise();
        self.thread.iter().for_each(|thread| thread.thread().unpark());
        self.wait().map(|_| ())
    }

    fn ponderhit(&mut self) -> Result<()> {
        self.settings.ponder.lower();
        self.thread.iter().for_each(|thread| thread.thread().unpark());
        Ok(())
    }

    fn reply(output: &Mutex<W>, message: impl Display) -> Result<()> {
        let mut output = output.lock().expect("the output lock was poisoned");
        writeln!(output, "{message}")?;
        Ok(output.flush()?)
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
    use std::io::{self, Cursor};
    use crate::model::Square::*;

    const MATE_IN_ONE: &str = "6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1";
    const STALEMATE:   &str = "7k/5Q2/6K1/8/8/8/8/8 b - - 0 1";

    #[derive(Clone, Default)]
    struct Transcript(Arc<Mutex<Vec<u8>>>);

    impl Write for Transcript {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().write(bytes)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl Transcript {
        fn lines(&self) -> Vec<String> {
            let bytes = self.0.lock().unwrap().clone();
            String::from_utf8(bytes).unwrap().lines().map(String::from).collect()
        }
    }

    fn session(input: &str) -> Vec<String> {
        let transcript = Transcript::default();
        idle_session(transcript.clone()).handle_txt(Cursor::new(input.to_string())).unwrap();
        transcript.lines()
    }

    fn run(session: &mut UciSession<Transcript>, commands: &[&str]) {
        for command in commands {
            session.handle_cmd(UciIncoming::uci_decode(command).unwrap()).unwrap();
        }
    }

    fn has_root_entry(session: &UciSession<Transcript>, fen: &str) -> bool {
        let root = <Game as crate::format::FenDecode>::fen_decode(fen).unwrap();
        session.ttable.as_ref().unwrap().probe(crate::search::PositionHash::for_game(&root)).is_some()
    }

    fn idle_session(transcript: Transcript) -> UciSession<Transcript> {
        let ttable = Some(TranspositionTable::with_megabytes(1));
        UciSession::new(None, ttable, Arc::default(), Arc::new(Mutex::new(transcript)), Game::default())
    }

    #[test]
    fn ponderhit_lowers_the_flag_without_stopping() {
        let mut session = idle_session(Transcript::default());
        run(&mut session, &["position startpos", "go ponder infinite"]);
        assert!(session.settings.ponder.is_raised());
        run(&mut session, &["ponderhit"]);
        assert!(!session.settings.ponder.is_raised());
        assert!(!session.settings.asap.is_raised());
        assert!(session.thread.is_some());
        run(&mut session, &["stop"]);
        assert!(session.settings.asap.is_raised());
        assert!(session.thread.is_none() && session.ttable.is_some());
    }

    fn finished_searching(session: &UciSession<Transcript>) {
        thread::sleep(std::time::Duration::from_millis(100));
        assert!(!session.thread.as_ref().unwrap().is_finished());
    }

    #[test]
    fn pondering_holds_the_bestmove_until_ponderhit() {
        let transcript = Transcript::default();
        let mut session = idle_session(transcript.clone());
        run(&mut session, &["position startpos", "go ponder depth 1"]);
        finished_searching(&session);
        assert_eq!(transcript.lines(), Vec::<String>::new());
        run(&mut session, &["ponderhit"]);
        session.wait().unwrap();
        assert!(transcript.lines().last().unwrap().starts_with("bestmove "), "{:?}", transcript.lines());
    }

    #[test]
    fn infinite_holds_the_bestmove_past_ponderhit_until_stop() {
        let transcript = Transcript::default();
        let mut session = idle_session(transcript.clone());
        run(&mut session, &["position startpos", "go ponder infinite depth 1", "ponderhit"]);
        finished_searching(&session);
        assert_eq!(transcript.lines(), Vec::<String>::new());
        run(&mut session, &["stop"]);
        assert!(transcript.lines().last().unwrap().starts_with("bestmove "), "{:?}", transcript.lines());
    }

    #[test]
    fn finite_searches_reply_on_their_own() {
        let transcript = Transcript::default();
        let mut session = idle_session(transcript.clone());
        run(&mut session, &["position startpos", "go depth 1"]);
        session.wait().unwrap();
        assert!(transcript.lines().last().unwrap().starts_with("bestmove "), "{:?}", transcript.lines());
    }

    #[test]
    fn a_finished_search_sends_pv_then_info_then_bestmove() {
        let transcript = Transcript::default();
        let mut session = idle_session(transcript.clone());
        run(&mut session, &[&format!("position fen {MATE_IN_ONE}"), "go depth 3"]);
        session.wait().unwrap();
        let lines = transcript.lines();
        assert_eq!(lines.len(), 3, "{lines:?}");
        assert!(lines[0].starts_with("info pv a1a8"), "{lines:?}");
        assert!(lines[1].starts_with("info depth ") && lines[1].contains(" score mate 1 "), "{lines:?}");
        assert_eq!(lines[2], "bestmove a1a8");
    }

    #[test]
    fn wait_lets_the_search_finish_and_returns_its_result() {
        let mut session = idle_session(Transcript::default());
        run(&mut session, &[&format!("position fen {MATE_IN_ONE}")]);
        session.handle_search(SearchSettings { depth: Some(3), ..Default::default() }).unwrap();
        let (best, line) = session.wait().unwrap().unwrap();
        assert_eq!((best.depth, line[0]), (3, Move::from_squares(A1, A8)));
        assert!(!session.settings.asap.is_raised());
        assert!(session.thread.is_none() && has_root_entry(&session, MATE_IN_ONE));
        assert!(session.wait().unwrap().is_none());
    }

    #[test]
    fn handshake_identifies_the_engine() {
        assert_eq!(session("uci\nisready\n"), ["id name Stockmeat", "id author fDero", "option name Hash type spin default 64 min 1 max 65536", "option name Ponder type check default false", "uciok", "readyok"]);
    }

    #[test]
    fn unknown_commands_are_ignored() {
        assert_eq!(session("joho\nsetoption name Style value Risky\nisready\n"), ["readyok"]);
    }

    #[test]
    fn setoption_hash_resizes_the_table() {
        let mut session = idle_session(Transcript::default());
        run(&mut session, &["setoption name Hash value 2"]);
        assert_eq!(session.ttable.as_ref().unwrap().len(), TranspositionTable::with_megabytes(2).len());
    }

    #[test]
    fn go_finds_the_mate() {
        let lines = session(&format!("position fen {MATE_IN_ONE}\ngo depth 3\n"));
        assert_eq!(lines.len(), 3, "{lines:?}");
        assert_eq!(lines[0], "info pv a1a8");
        assert!(lines[1].starts_with("info depth ") && lines[1].contains(" score mate 1 "), "{lines:?}");
        assert_eq!(lines[2], "bestmove a1a8");
    }

    #[test]
    fn end_of_input_lets_finite_searches_finish() {
        let lines = session("position startpos\ngo depth 2\n");
        assert!(lines[0].starts_with("info pv "), "{lines:?}");
        assert_ne!(lines.last().unwrap(), "bestmove 0000");
    }

    #[test]
    fn end_of_input_stops_endless_searches() {
        assert!(session("position startpos\ngo infinite\n").last().unwrap().starts_with("bestmove "));
        assert!(session("position startpos\ngo ponder depth 1\n").last().unwrap().starts_with("bestmove "));
    }

    #[test]
    fn moves_are_played_from_the_start_position() {
        let lines = session("position startpos moves e2e4 e7e5\ngo depth 1\n");
        assert_eq!(lines.len(), 3, "{lines:?}");
        assert!(lines[0].starts_with("info pv "), "{lines:?}");
        assert!(lines[2].starts_with("bestmove "), "{lines:?}");
    }

    #[test]
    fn every_go_gets_one_bestmove() {
        let lines = session("position startpos\ngo depth 1\ngo depth 2\ngo infinite\nstop\n");
        let bestmoves = lines.iter().filter(|line| line.starts_with("bestmove ")).count();
        assert_eq!(bestmoves, 3, "{lines:?}");
    }

    #[test]
    fn no_legal_moves_means_a_null_move() {
        assert_eq!(session(&format!("position fen {STALEMATE}\ngo depth 2\n")), ["bestmove 0000"]);
    }
}
