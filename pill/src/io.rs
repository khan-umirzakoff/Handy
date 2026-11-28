//! stdio: NDJSON in on a reader thread, NDJSON out on stdout, logs on stderr.

use std::io::{BufRead, ErrorKind, Write};
use std::thread;

use futures::channel::{mpsc::UnboundedSender, oneshot};

use crate::protocol::{In, Out, encode, parse_line};

/// The longest line the pill reads. A paste-recovery transcript is far
/// shorter; anything longer is dropped up to its newline.
pub const MAX_LINE: usize = 1 << 20;

pub fn emit(out: &Out) {
    let mut stdout = std::io::stdout().lock();
    // A closed pipe means the parent is gone; stdin EOF will end us.
    let _ = stdout.write_all(encode(out).as_bytes());
    let _ = stdout.flush();
}

pub fn log(level: &str, msg: impl std::fmt::Display) {
    eprintln!("[shivir-pill] {level}: {msg}");
}

/// Reads stdin on its own thread. `closed` is dropped when the thread ends
/// for any reason (EOF, a read error, a panic): the app then quits at once,
/// whatever input is still queued.
pub fn spawn_stdin_reader(tx: UnboundedSender<In>, closed: oneshot::Sender<()>) {
    thread::Builder::new()
        .name("stdin".into())
        .spawn(move || {
            let _closed = closed;
            let result = read_lines(std::io::stdin().lock(), |line| {
                match parse_line(line) {
                    Ok(Some(In::Unknown)) => {
                        log("debug", format!("ignored message type: {}", type_of(line)))
                    }
                    Ok(Some(msg)) => return tx.unbounded_send(msg).is_ok(),
                    Ok(None) => {}
                    Err(e) => {
                        log("warn", format!("bad message ({e}): {}", type_of(line)));
                        emit(&Out::Log {
                            level: "warn",
                            msg: format!("shivir-pill: bad message: {e}"),
                        });
                    }
                }
                true
            });
            if let Err(e) = result {
                log("error", format!("stdin: {e}"));
            }
        })
        .expect("spawn the stdin thread");
}

/// Splits `reader` into lines of at most [`MAX_LINE`] bytes and hands each
/// to `line` until it returns false. A longer line is discarded up to its
/// newline, and reading resumes with the next one. A last line without a
/// newline still counts.
pub fn read_lines(
    mut reader: impl BufRead,
    mut line: impl FnMut(&[u8]) -> bool,
) -> std::io::Result<()> {
    let mut buf = Vec::new();
    let mut skipping = false;
    loop {
        let chunk = match reader.fill_buf() {
            Ok(chunk) => chunk,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        if chunk.is_empty() {
            if !skipping && !buf.is_empty() {
                line(&buf);
            }
            return Ok(());
        }
        let newline = chunk.iter().position(|&b| b == b'\n');
        let part = &chunk[..newline.unwrap_or(chunk.len())];
        if !skipping {
            if buf.len() + part.len() > MAX_LINE {
                log(
                    "warn",
                    format!("dropped a line longer than {MAX_LINE} bytes"),
                );
                skipping = true;
                buf = Vec::new();
            } else {
                buf.extend_from_slice(part);
            }
        }
        let used = newline.map_or(chunk.len(), |i| i + 1);
        reader.consume(used);
        if newline.is_some() {
            if !skipping && !line(&buf) {
                return Ok(());
            }
            buf.clear();
            skipping = false;
        }
    }
}

/// The `t` of a line, never its payload (paste-recovery text stays out of logs).
fn type_of(line: &[u8]) -> String {
    serde_json::from_slice::<serde_json::Value>(line)
        .ok()
        .and_then(|v| v.get("t").and_then(|t| t.as_str()).map(str::to_owned))
        .unwrap_or_else(|| "?".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(input: &[u8]) -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        // A tiny buffer, so lines and the cap straddle reads.
        let reader = std::io::BufReader::with_capacity(7, input);
        read_lines(reader, |l| {
            out.push(l.to_vec());
            true
        })
        .unwrap();
        out
    }

    #[test]
    fn splits_lines_across_reads_and_keeps_an_unterminated_last_line() {
        assert_eq!(
            lines(b"{\"t\":\"hide\"}\n\n{\"t\":\"show\"}"),
            [&b"{\"t\":\"hide\"}"[..], b"", b"{\"t\":\"show\"}"]
        );
    }

    #[test]
    fn an_overlong_line_is_dropped_and_reading_resyncs() {
        let mut input = vec![b'x'; MAX_LINE + 10];
        input.extend_from_slice(b"\nok\n");
        input.extend(std::iter::repeat_n(b'y', MAX_LINE));
        input.extend_from_slice(b"\nlast");
        let got = lines(&input);
        assert_eq!(got.len(), 3);
        assert_eq!(got[0], b"ok");
        assert_eq!(got[1].len(), MAX_LINE, "exactly the cap is allowed");
        assert_eq!(got[2], b"last");
    }

    #[test]
    fn invalid_utf8_does_not_stop_intake() {
        let got = lines(b"{\"t\":\"hide\",\"x\":\"\xff\xfe\"}\n{\"t\":\"show\"}\n");
        assert_eq!(got.len(), 2);
        assert!(parse_line(&got[0]).is_err());
        assert_eq!(parse_line(&got[1]).unwrap(), Some(In::Show));
    }

    #[test]
    fn a_false_return_stops_reading() {
        let mut seen = 0;
        read_lines(&b"a\nb\nc\n"[..], |_| {
            seen += 1;
            seen < 2
        })
        .unwrap();
        assert_eq!(seen, 2);
    }
}
