//! `wipemark-strata-fake` — a stand-in for `strata --serve`, for the Strata
//! engine's tests (`tests/strata.rs`) and nothing else.
//!
//! It speaks the line protocol (`src/strata/protocol.rs`) with no model:
//! `READY`, then for each `GEN` the token ids it was told to answer with,
//! `DONE`; `STOP` ends a request, `QUIT` or a closed standard input the
//! process. What it does is chosen by its environment:
//!
//! | variable | meaning |
//! |---|---|
//! | `FAKE_STRATA_MODE` | `answer` (the default), `err-once`, `die-mid`, `slow`, `slow-no-stop` (its `READY` does not say `stop`), `slow-ignore-stop` (says it and ignores it), `die-at-start`, `silent-start`, `ignore-quit` |
//! | `FAKE_STRATA_ANSWER` | the ids to answer with, comma-separated |
//! | `FAKE_STRATA_EOS` | the end-of-turn id written after them |
//! | `FAKE_STRATA_CONTEXT` | the window `READY` says (4096) |
//! | `FAKE_STRATA_LOG` | a file every line it reads is appended to, and `argv` first |
//!
//! Not a fake engine for the application: `duty::engine_for` starts what a
//! person's run configuration names, and nothing names this.

#![forbid(unsafe_code)]

use std::io::{BufRead, Write};
use std::sync::mpsc;
use std::time::Duration;

fn var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

fn log(line: &str) {
    if let Some(path) = var("FAKE_STRATA_LOG") {
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
        {
            // One write for the line and its newline: `writeln!` issues two,
            // and a process ending between them (the stdin reader's `EOF` as
            // `QUIT` returns from `main`) leaves a line unterminated, so the
            // next process's first line is glued to it. An `O_APPEND` write
            // lands whole or not at all.
            let _ = file.write_all(format!("{line}\n").as_bytes());
        }
    }
}

fn say(line: &str) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{line}");
    let _ = out.flush();
}

fn main() {
    let mode = var("FAKE_STRATA_MODE").unwrap_or_else(|| "answer".to_owned());
    let answer: Vec<u32> = var("FAKE_STRATA_ANSWER")
        .unwrap_or_default()
        .split(',')
        .filter_map(|id| id.trim().parse().ok())
        .collect();
    let eos: Option<u32> = var("FAKE_STRATA_EOS").and_then(|id| id.parse().ok());
    let context: u32 = var("FAKE_STRATA_CONTEXT")
        .and_then(|n| n.parse().ok())
        .unwrap_or(4096);
    log(&format!(
        "ARGV {}",
        std::env::args().skip(1).collect::<Vec<_>>().join(" ")
    ));

    eprintln!("strata: reading the pack (fake)");
    if mode == "die-at-start" {
        eprintln!("strata: out of memory on card 0 (fake)");
        std::process::exit(7);
    }
    say("[strata] the launcher's own line");
    say("INFO engine=0.0.0-fake kv=f16");
    if mode == "silent-start" {
        std::thread::sleep(Duration::from_secs(3600));
        return;
    }
    if mode == "slow-no-stop" {
        say(&format!("READY {context}"));
    } else {
        say(&format!("READY {context} stop hold holdb"));
    }

    let (lines_in, lines) = mpsc::channel::<String>();
    std::thread::spawn(move || {
        let stdin = std::io::stdin();
        for line in stdin.lock().lines() {
            let Ok(line) = line else { break };
            log(&line);
            if lines_in.send(line).is_err() {
                break;
            }
        }
        log("EOF");
    });

    let mut requests = 0u32;
    loop {
        let Ok(line) = lines.recv() else {
            // Standard input closed: the engine ends itself.
            return;
        };
        if line == "QUIT" {
            if mode == "ignore-quit" {
                std::thread::sleep(Duration::from_secs(3600));
            }
            return;
        }
        if line == "STOP" {
            continue;
        }
        let Some(request) = line.strip_prefix("GEN ") else {
            say("ERR expected: GEN <max_new> <id,id,...>");
            continue;
        };
        requests += 1;
        let fields: Vec<&str> = request.split(' ').collect();
        let max_new: usize = fields.first().and_then(|n| n.parse().ok()).unwrap_or(0);
        let prompt = fields
            .last()
            .map_or(0, |ids| ids.split(',').filter(|id| !id.is_empty()).count());
        say(&format!("PP {prompt} {prompt} 1 1000.0"));
        if mode == "err-once" && requests == 1 {
            say("ERR a token id is outside the vocabulary");
            // An engine that also prints the request's DONE after its ERR.
            say(&format!("DONE 0 {prompt} 0.0 0.0 cancel"));
            continue;
        }
        if mode.starts_with("slow") {
            // A token every 30 ms until a STOP comes — and on, in the two
            // modes that do not honour it.
            let mut written = 0;
            loop {
                match lines.recv_timeout(Duration::from_millis(30)) {
                    Ok(line) if line == "STOP" && mode == "slow" => break,
                    Ok(line) if line == "QUIT" => return,
                    Ok(_) => {}
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    Err(mpsc::RecvTimeoutError::Disconnected) => return,
                }
                let id = answer
                    .get(written % answer.len().max(1))
                    .copied()
                    .unwrap_or(0);
                say(&format!("T {id}"));
                written += 1;
            }
            say(&format!("DONE {written} {prompt} 1.0 2.0 cancel"));
            continue;
        }
        let mut written = 0;
        for id in answer.iter().take(max_new) {
            say(&format!("T {id}"));
            written += 1;
            if mode == "die-mid" && written == 2 {
                eprintln!("strata: a CUDA error (fake)");
                std::process::exit(3);
            }
        }
        if written == max_new {
            say(&format!("DONE {written} {prompt} 1.0 2.0 length 0 0 0"));
        } else {
            if let Some(eos) = eos {
                say(&format!("T {eos}"));
                written += 1;
            }
            say(&format!("DONE {written} {prompt} 1.0 2.0 stop 0 0 0"));
        }
    }
}
