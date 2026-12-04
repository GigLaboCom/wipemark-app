//! The request's own notation left in an answer (D874): a placeholder
//! bracket around anything but a placeholder, and a marker like the
//! assembler's `[[[BEGIN TEXT]]]`.
//!
//! Both are notation a model was shown and may copy where it does not
//! belong. No other guard sees them: `⟦2031-03-14⟧` holds the date the
//! numbers guard wants, and `[[[BEGIN REWRITE]]]` on a line of its own is
//! no number, name or paragraph break. Restored, either is in the document
//! as it came.
//!
//! What the source has, the candidate may have as often: a document that
//! itself writes `⟦` or `[[[` has it protected before a model sees it, so a
//! chunk's text holds none, and these refuse whatever a model adds.

use std::collections::BTreeMap;

use super::{placeholder_at, Guard, GuardOutcome, RejectReason, CLOSE, OPEN};

/// How far an opening bracket is followed to its closer when the stretch a
/// refusal names is cut: in characters, on one line.
const STRETCH_CHARS: usize = 64;

/// Every U+27E6 and U+27E7 of the candidate belongs to a canonical
/// placeholder `⟦n⟧` — as [`super::PlaceholderGuard`] reads one — unless
/// the source has the same stray bracket as often (D874).
///
/// A model that has seen `⟦n⟧` in its text may write the brackets around
/// something else: the protected span it guessed a placeholder stood for,
/// a date the text never protected (`the ⟦2031-03-14⟧ release`), a number
/// with a leading zero (`⟦03⟧`), or one bracket left over. The placeholder
/// guard reads none of them as a placeholder, which is right — restore puts
/// back only what it can read exactly — and so it passes them, and the
/// numbers guard finds the date inside the brackets. Restored, the
/// brackets are in the document.
///
/// The refusal names the stretch: an opener with what follows it up to its
/// closer on the same line, or a bracket alone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BracketGuard;

impl Guard for BracketGuard {
    fn name(&self) -> &'static str {
        "brackets"
    }

    fn check(&self, source: &str, candidate: &str) -> GuardOutcome {
        match first_added(&stray_brackets(source), &stray_brackets(candidate)) {
            Some(mark) => GuardOutcome::Reject(RejectReason::PlaceholderMalformed {
                text: bracket_stretch(&candidate[mark.at..]).to_owned(),
            }),
            None => GuardOutcome::Pass,
        }
    }
}

/// The candidate holds no run of three or more `[` or `]` — the shape of
/// the assembler's markers, `[[[BEGIN TEXT]]]` and its siblings — unless
/// the source has as many (D874).
///
/// The markers a model was sent are taken off its answer before any guard
/// reads it (`clean_response`), and so is a pair of its own invention
/// wrapped around the whole answer. What is left is a marker that is not
/// one wrapper: `[[[BEGIN REWRITE]]]` after a preface, alone at the top,
/// or two blocks of them — a layout the cleaning will not cut, since a
/// sentence cut by a pattern is a content edit (D67). Two brackets are
/// not a marker: `[[Page]]` is a wiki link.
///
/// The refusal names the stretch: a run of `[` with what follows it up to
/// a run of three `]` on the same line, or a run alone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MarkerGuard;

impl Guard for MarkerGuard {
    fn name(&self) -> &'static str {
        "markers"
    }

    fn check(&self, source: &str, candidate: &str) -> GuardOutcome {
        match first_added(&marker_runs(source), &marker_runs(candidate)) {
            Some(mark) => GuardOutcome::Reject(RejectReason::MarkerLeft {
                text: marker_stretch(&candidate[mark.at..]).to_owned(),
            }),
            None => GuardOutcome::Pass,
        }
    }
}

/// One mark found in a text: where it starts, and what it is — the
/// bracket, or the bracket a run is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Mark {
    at: usize,
    kind: char,
}

/// The first of `candidate`'s marks, in its order, past as many of its
/// kind as `source` has.
fn first_added(source: &[Mark], candidate: &[Mark]) -> Option<Mark> {
    let mut left: BTreeMap<char, usize> = BTreeMap::new();
    for mark in source {
        *left.entry(mark.kind).or_insert(0) += 1;
    }
    candidate
        .iter()
        .copied()
        .find(|mark| match left.get_mut(&mark.kind) {
            Some(n) if *n > 0 => {
                *n -= 1;
                false
            }
            _ => true,
        })
}

/// Every bracket of `text` outside a canonical placeholder, in order.
fn stray_brackets(text: &str) -> Vec<Mark> {
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        if c == OPEN {
            if let Some((_, len)) = placeholder_at(&text[at..]) {
                at += len;
                continue;
            }
        }
        if c == OPEN || c == CLOSE {
            found.push(Mark { at, kind: c });
        }
        at += c.len_utf8();
    }
    found
}

/// Every run of three or more `[` or `]` in `text`, in order.
fn marker_runs(text: &str) -> Vec<Mark> {
    let mut found = Vec::new();
    let bytes = text.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        let lead = bytes[at];
        let run = bytes[at..].iter().take_while(|&&b| b == lead).count();
        if (lead == b'[' || lead == b']') && run >= 3 {
            found.push(Mark {
                at,
                kind: char::from(lead),
            });
        }
        // Byte by byte: `[` and `]` are ASCII, and no byte of a longer
        // character is either, so a run found here is never inside one.
        at += run;
    }
    found
}

/// The stretch a refusal names for the bracket `rest` starts with: an
/// opener with what follows it up to its closer, or the bracket alone.
fn bracket_stretch(rest: &str) -> &str {
    let mut close = [0u8; 4];
    let close = &*CLOSE.encode_utf8(&mut close);
    let skip = rest.chars().next().map_or(0, char::len_utf8);
    let len = if rest.starts_with(OPEN) {
        up_to(rest, skip, close, Some(OPEN)).unwrap_or(skip)
    } else {
        skip
    };
    &rest[..len]
}

/// The stretch a refusal names for the run `rest` starts with: a run of
/// `[` with what follows it up to a run of three `]` and the rest of that
/// run, or the run alone.
fn marker_stretch(rest: &str) -> &str {
    let lead = rest.as_bytes()[0];
    let run = rest.bytes().take_while(|&b| b == lead).count();
    let len = if lead == b'[' {
        up_to(rest, run, "]]]", None).map_or(run, |end| {
            end + rest[end..].bytes().take_while(|&b| b == b']').count()
        })
    } else {
        run
    };
    &rest[..len]
}

/// The end of the stretch from `rest`'s start, past its first `skip`
/// bytes, up to and including the first `close` on its line — when one is
/// there within [`STRETCH_CHARS`] characters and no `stop` comes first.
fn up_to(rest: &str, skip: usize, close: &str, stop: Option<char>) -> Option<usize> {
    let body = &rest[skip..];
    let line = body.find('\n').unwrap_or(body.len());
    let end = body[..line].find(close)?;
    let inside = &body[..end];
    let fits = inside.chars().count() <= STRETCH_CHARS;
    let stopped = stop.is_some_and(|stop| inside.contains(stop));
    (fits && !stopped).then_some(skip + end + close.len())
}

#[cfg(test)]
mod tests {
    use super::{bracket_stretch, marker_stretch, BracketGuard, Guard, GuardOutcome, MarkerGuard};
    use crate::guard::RejectReason;

    const SOURCE: &str = "Run \u{27E6}1\u{27E7} before the 2031-03-14 release.";

    fn malformed(text: &str) -> GuardOutcome {
        GuardOutcome::Reject(RejectReason::PlaceholderMalformed {
            text: text.to_owned(),
        })
    }

    fn left(text: &str) -> GuardOutcome {
        GuardOutcome::Reject(RejectReason::MarkerLeft {
            text: text.to_owned(),
        })
    }

    #[test]
    fn brackets_around_anything_but_a_placeholder_are_refused() {
        let guard = BracketGuard;
        for (candidate, stretch) in [
            (
                "Before the \u{27E6}2031-03-14\u{27E7} release, run \u{27E6}1\u{27E7}.",
                "\u{27E6}2031-03-14\u{27E7}",
            ),
            (
                "Run \u{27E6}cargo test\u{27E7} before the 2031-03-14 release.",
                "\u{27E6}cargo test\u{27E7}",
            ),
            (
                "Run \u{27E6}1\u{27E7} before the \u{27E6}03\u{27E7} 2031-03-14 release.",
                "\u{27E6}03\u{27E7}",
            ),
            (
                "Run \u{27E6}1\u{27E7} before the 2031-03-14 release\u{27E6}.",
                "\u{27E6}",
            ),
            (
                "Run \u{27E6}1\u{27E7}\u{27E7} before the 2031-03-14 release.",
                "\u{27E7}",
            ),
            (
                "Run \u{27E6}\u{27E6}1\u{27E7}\u{27E7} before the 2031-03-14 release.",
                "\u{27E6}",
            ),
        ] {
            assert_eq!(
                guard.check(SOURCE, candidate),
                malformed(stretch),
                "{candidate:?}"
            );
        }
    }

    #[test]
    fn placeholders_and_the_source_s_own_brackets_pass() {
        let guard = BracketGuard;
        assert_eq!(
            guard.check(
                SOURCE,
                "Before the 2031-03-14 release, run \u{27E6}1\u{27E7}."
            ),
            GuardOutcome::Pass
        );
        // A placeholder the source never had is the placeholder guard's.
        assert_eq!(
            guard.check(SOURCE, "Run \u{27E6}2\u{27E7} before 2031-03-14."),
            GuardOutcome::Pass
        );
        let own = "The bracket \u{27E6} opens and \u{27E7} closes.";
        assert_eq!(
            guard.check(own, "\u{27E7} closes what \u{27E6} opens."),
            GuardOutcome::Pass
        );
        assert_eq!(
            guard.check(own, "\u{27E7} closes what \u{27E6} opens, \u{27E6} again."),
            malformed("\u{27E6}")
        );
    }

    #[test]
    fn a_stretch_is_cut_at_its_line_and_its_length() {
        assert_eq!(bracket_stretch("\u{27E6}b\nc\u{27E7} d"), "\u{27E6}");
        assert_eq!(bracket_stretch("\u{27E7} d"), "\u{27E7}");
        let long = format!("\u{27E6}{}\u{27E7}", "x".repeat(65));
        assert_eq!(bracket_stretch(&long), "\u{27E6}");
        let fits = format!("\u{27E6}{}\u{27E7} and on", "x".repeat(64));
        assert_eq!(
            bracket_stretch(&fits),
            &fits[..fits.len() - " and on".len()]
        );
    }

    #[test]
    fn a_marker_shape_is_refused_wherever_it_stands() {
        let guard = MarkerGuard;
        let source = "The kettle boils in three minutes.";
        for (candidate, stretch) in [
            (
                "Here it is:\n[[[BEGIN REWRITE]]]\nIt takes three minutes to boil.\n[[[END REWRITE]]]",
                "[[[BEGIN REWRITE]]]",
            ),
            (
                "[[[REWRITTEN]]]\nIt takes three minutes to boil.",
                "[[[REWRITTEN]]]",
            ),
            (
                "It takes three minutes to boil. [[[END TEXT]]]]",
                "[[[END TEXT]]]]",
            ),
            ("It takes three minutes to boil. ]]]", "]]]"),
            ("[[[ It takes three minutes to boil.", "[[["),
        ] {
            assert_eq!(guard.check(source, candidate), left(stretch), "{candidate:?}");
        }
    }

    #[test]
    fn two_brackets_and_the_source_s_own_markers_pass() {
        let guard = MarkerGuard;
        assert_eq!(
            guard.check("See the page.", "See [[the page]] and [x][1]."),
            GuardOutcome::Pass
        );
        let own = "The prompt ends at [[[END TEXT]]] here.";
        assert_eq!(
            guard.check(own, "Here, [[[END TEXT]]] ends the prompt."),
            GuardOutcome::Pass
        );
        assert_eq!(
            guard.check(own, "[[[END TEXT]]] ends it, and [[[END TEXT]]] again."),
            left("[[[END TEXT]]]")
        );
    }

    #[test]
    fn a_marker_is_named_as_protecting_reads_it() {
        assert_eq!(marker_stretch("[[[END TEXT]]] b"), "[[[END TEXT]]]");
        assert_eq!(marker_stretch("[[[ c ]]]] d"), "[[[ c ]]]]");
        assert_eq!(marker_stretch("[[[a\n]]]"), "[[[");
        assert_eq!(marker_stretch("]]]] d"), "]]]]");
        assert_eq!(
            MarkerGuard.check("a", "[[a]] [b] ]] [[ b"),
            GuardOutcome::Pass
        );
    }
}
