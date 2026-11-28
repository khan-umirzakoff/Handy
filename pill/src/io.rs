//! stdio: NDJSON in on a reader thread, NDJSON out on stdout, logs on stderr.

use std::io::{BufRead, Write};
use std::thread;

use futures::channel::mpsc::UnboundedSender;

use crate::protocol::{In, Out, encode, parse_line};

pub fn emit(out: &Out) {
    let mut stdout = std::io::stdout().lock();
    // A closed pipe means the parent is gone; stdin EOF will end us.
    let _ = stdout.write_all(encode(out).as_bytes());
    let _ = stdout.flush();
}

pub fn log(level: &str, msg: impl std::fmt::Display) {
    eprintln!("[shivir-pill] {level}: {msg}");
}

/// Reads stdin until EOF, then asks the app to quit (the parent is gone).
pub fn spawn_stdin_reader(tx: UnboundedSender<In>) {
    thread::Builder::new()
        .name("stdin".into())
        .spawn(move || {
            for line in std::io::stdin().lock().lines() {
                let Ok(line) = line else { break };
                match parse_line(&line) {
                    Ok(Some(In::Unknown)) => {
                        log("debug", format!("ignored message type: {}", type_of(&line)))
                    }
                    Ok(Some(msg)) => {
                        if tx.unbounded_send(msg).is_err() {
                            return;
                        }
                    }
                    Ok(None) => {}
                    Err(e) => {
                        log("warn", format!("bad message ({e}): {}", type_of(&line)));
                        emit(&Out::Log {
                            level: "warn",
                            msg: format!("shivir-pill: bad message: {e}"),
                        });
                    }
                }
            }
            let _ = tx.unbounded_send(In::Quit);
        })
        .expect("spawn the stdin thread");
}

/// The `t` of a line, never its payload (paste-recovery text stays out of logs).
fn type_of(line: &str) -> String {
    serde_json::from_str::<serde_json::Value>(line)
        .ok()
        .and_then(|v| v.get("t").and_then(|t| t.as_str()).map(str::to_owned))
        .unwrap_or_else(|| "?".into())
}
