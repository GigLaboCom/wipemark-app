//! Strata's line protocol (`strata --serve`), as far as this client speaks
//! it: one request at a time, text only.
//!
//! In, on the engine's standard input:
//!
//! | line | meaning |
//! |---|---|
//! | `GEN <max_new>[ key=value…] <id>,<id>,…` | read the prompt, write up to `max_new` tokens |
//! | `STOP` | end the running request at its next step (an engine whose `READY` says `stop`) |
//! | `QUIT` | end the process; closing standard input does the same |
//!
//! Out, on its standard output — anything else (`INFO`, `PP`, `RESUME`,
//! `STAT`, a launcher's own lines) is read past:
//!
//! | line | meaning |
//! |---|---|
//! | `READY <context>[ stop][ hold][ holdb]` | loaded; the window, and what it honours |
//! | `T <id>` | one token of the answer — the end-of-turn token included |
//! | `DONE <generated> <prompt> <prompt ms> <decode ms> <finish> …` | the request is over; `finish` is `stop`, `length`, `cancel`, `hold` or `nonfinite` |
//! | `ERR <words>` | refused or failed; the engine is idle again, and may still print the request's `DONE` |
//!
//! The sampling keys this client sends (D879) are the request's and no
//! others: `temperature` (omitted at 0, which the engine reads as greedy),
//! `top_p` (omitted at 1), `min_p` (when the request has one) and `seed`. No
//! `top_k`: a request has none, and an engine not told one samples with its
//! own default — the model card's — as an endpoint does, which Wipemark
//! never sends one either.

use crate::SamplingParams;

/// One line from the engine, as far as this client reads it.
#[derive(Debug, Clone, PartialEq)]
pub enum Line {
    Ready {
        context: u32,
        /// It honours `STOP` mid-request.
        stop: bool,
    },
    Token(u32),
    Done {
        generated: u32,
        finish: Finish,
    },
    Err(String),
    /// `INFO key=value …`: what the engine says of itself.
    Info(String),
    /// Anything else.
    Other,
}

/// How the engine says a request ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finish {
    /// The end-of-turn token.
    Stop,
    /// `max_new` tokens.
    Length,
    /// A `STOP` ended it.
    Cancel,
    /// Anything else (`nonfinite`, `hold`, a word this client does not know).
    Other(String),
}

impl Line {
    /// Read one line (its newline already gone).
    pub fn parse(line: &str) -> Line {
        let line = line.trim_end_matches(['\r', '\n']);
        let mut fields = line.split_ascii_whitespace();
        match fields.next() {
            Some("T") => fields
                .next()
                .and_then(|id| id.parse().ok())
                .map_or(Line::Other, Line::Token),
            Some("READY") => {
                let Some(context) = fields.next().and_then(|n| n.parse::<u64>().ok()) else {
                    return Line::Other;
                };
                Line::Ready {
                    context: u32::try_from(context).unwrap_or(u32::MAX),
                    stop: fields.any(|flag| flag == "stop"),
                }
            }
            Some("DONE") => {
                let fields: Vec<&str> = fields.collect();
                let generated = fields
                    .first()
                    .and_then(|n| n.parse().ok())
                    .unwrap_or_default();
                let finish = match fields.get(4).copied() {
                    Some("stop") => Finish::Stop,
                    Some("length") => Finish::Length,
                    Some("cancel") => Finish::Cancel,
                    Some(other) => Finish::Other(other.to_owned()),
                    None => Finish::Other(String::new()),
                };
                Line::Done { generated, finish }
            }
            Some("ERR") => Line::Err(
                line.strip_prefix("ERR")
                    .unwrap_or_default()
                    .trim()
                    .to_owned(),
            ),
            Some("INFO") => Line::Info(
                line.strip_prefix("INFO")
                    .unwrap_or_default()
                    .trim()
                    .to_owned(),
            ),
            _ => Line::Other,
        }
    }
}

/// The request line for `ids`, writing at most `max_new` tokens, sampled
/// as `params` says. Ends in a newline.
pub fn gen_line(max_new: u32, params: &SamplingParams, ids: &[u32]) -> String {
    let mut line = format!("GEN {max_new}");
    if params.temperature > 0.0 {
        line.push_str(&format!(" temperature={}", params.temperature));
    }
    if params.top_p < 1.0 {
        line.push_str(&format!(" top_p={}", params.top_p));
    }
    if let Some(min_p) = params.min_p.filter(|p| *p > 0.0 && *p <= 1.0) {
        line.push_str(&format!(" min_p={min_p}"));
    }
    line.push_str(&format!(" seed={}", seed_of(params.seed)));
    line.push(' ');
    let mut first = true;
    for id in ids {
        if !first {
            line.push(',');
        }
        first = false;
        line.push_str(&id.to_string());
    }
    line.push('\n');
    line
}

/// The seed the engine is sent for a request's (D879). The engine reads 0
/// — and an absent key — as "seed from the clock", which no report could
/// reproduce, so every seed goes one up: a request's `s` is `s + 1`, and no
/// seed at all is the local engine's 0, sent as 1. Distinct seeds stay
/// distinct (but for `u64::MAX`, which wraps to 1 beside 0).
pub fn seed_of(seed: Option<u64>) -> u64 {
    seed.unwrap_or(0).wrapping_add(1).max(1)
}

#[cfg(test)]
mod tests {
    use super::{gen_line, seed_of, Finish, Line};
    use crate::SamplingParams;

    #[test]
    fn the_engines_lines_are_read_and_the_rest_read_past() {
        assert_eq!(
            Line::parse("READY 262144 stop hold holdb\n"),
            Line::Ready {
                context: 262_144,
                stop: true
            }
        );
        assert_eq!(
            Line::parse("READY 4096"),
            Line::Ready {
                context: 4096,
                stop: false
            }
        );
        assert_eq!(Line::parse("T 248046"), Line::Token(248_046));
        assert_eq!(
            Line::parse(
                "DONE 12 40 3.5 80.1 stop 0 0 0 0 0 0 0 0.0 40 0 chunk=0 experts_streamed=0"
            ),
            Line::Done {
                generated: 12,
                finish: Finish::Stop
            }
        );
        assert_eq!(
            Line::parse("DONE 3 40 1.0 2.0 length"),
            Line::Done {
                generated: 3,
                finish: Finish::Length
            }
        );
        assert_eq!(
            Line::parse("DONE 0 40 1.0 0.0 nonfinite"),
            Line::Done {
                generated: 0,
                finish: Finish::Other("nonfinite".to_owned())
            }
        );
        assert_eq!(
            Line::parse("ERR prompt (9 tokens) + max_new (9) exceeds the context (8)"),
            Line::Err("prompt (9 tokens) + max_new (9) exceeds the context (8)".to_owned())
        );
        assert_eq!(
            Line::parse("INFO engine=0.2.30 kv=int8"),
            Line::Info("engine=0.2.30 kv=int8".to_owned())
        );
        for other in [
            "PP 512 1024 80 6400.0",
            "RESUME 12",
            "[strata] starting",
            "",
            "T x",
        ] {
            assert_eq!(Line::parse(other), Line::Other, "{other:?}");
        }
    }

    #[test]
    fn the_request_line_carries_the_requests_sampling() {
        let params = SamplingParams {
            temperature: 0.7,
            top_p: 0.9,
            min_p: Some(0.05),
            seed: Some(41),
            max_tokens: Some(256),
        };
        assert_eq!(
            gen_line(256, &params, &[1, 22, 333]),
            "GEN 256 temperature=0.7 top_p=0.9 min_p=0.05 seed=42 1,22,333\n"
        );
        // Greedy: no temperature key; top_p 1 and no min_p are not sent.
        let greedy = SamplingParams {
            temperature: 0.0,
            top_p: 1.0,
            min_p: None,
            seed: None,
            max_tokens: None,
        };
        assert_eq!(gen_line(8, &greedy, &[5]), "GEN 8 seed=1 5\n");
    }

    #[test]
    fn no_seed_the_engine_is_sent_is_the_clocks() {
        assert_eq!(seed_of(None), 1);
        assert_eq!(seed_of(Some(0)), 1);
        assert_eq!(seed_of(Some(1)), 2);
        assert_eq!(seed_of(Some(u64::MAX)), 1);
        assert_ne!(seed_of(Some(7)), seed_of(Some(8)));
    }
}
