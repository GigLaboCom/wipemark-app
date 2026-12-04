//! The job, on `FakeEngine` — scripted answers, no weights, no network.
//!
//! Every test arranges a model's answer that a protection exists for — a
//! dropped placeholder, a lost number, a no-op, list items out of order, a
//! U+200B — and asserts what the job did with it: the structured
//! rejection, the round that followed or did not, the winner, and the
//! document that came back.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use wipemark_core::{LengthDriftGuard, RejectReason, UnicodeClass};
use wipemark_engine::fake::FakeEngine;
use wipemark_engine::{
    async_trait, CancellationToken, ChatRequest, Completion, EngineError, EngineInfo,
    RewriteEngine, TokenSink, Unavailable,
};

use super::{plan, seed_for, start, wait, Document, Ending, Options, Outcome, Refused};
use crate::cost::{Effort, Executor};
use crate::lang::Lang;
use crate::prepare::{Budget, RestoreError, TextFormat};
use crate::prompt::{
    hash, shipped, Origin, Override, Overrides, Refusal, Role, Slot, Stripped, Tactic, Version,
};
use crate::report::{ChunkOutcome, EngineFailure, Kept, Rejection, SkippedTactic, Verdict};
use crate::select::{divergence, NO_OP_FLOOR};
use crate::{Event, JobId, PipelineError, Stage};

/// An English paragraph `lang::detect` reads as English, with a number.
const EN: &str = "The build takes about 12 minutes on an ordinary laptop, and the second run is much faster because all of the dependencies are already compiled and kept in the target directory.";

/// Another, with an identifier and no number.
const EN_2: &str = "When the linker fails, check that the package is installed and that the variable called library_search_path points at the folder where the shared objects live.";

/// A third, plain prose.
const EN_3: &str = "Most of the time a clean checkout is all it takes, and the rest of the steps are written down in the guide that ships with the source of the project itself.";

const BEGIN: &str = "[[[BEGIN TEXT]]]\n";
const END: &str = "\n[[[END TEXT]]]";

/// The text a request asks to rewrite: what the assembler put between its
/// markers.
fn text_of(req: &ChatRequest) -> String {
    let start = req.prompt.find(BEGIN).expect("a text block") + BEGIN.len();
    let end = req.prompt[start..].find(END).expect("its end") + start;
    req.prompt[start..end].to_owned()
}

/// A rewrite the guards accept and the no-op floor does not call a copy:
/// every two neighbouring words of the first half swapped and "also" said
/// after them — the same numbers and identifiers, in the same language,
/// and not only the same words in another order, which the permutation
/// guard refuses (D860).
fn swap(text: &str) -> String {
    let mut words: Vec<&str> = text.split(' ').collect();
    let half = words.len() / 2;
    for pair in words[..half].chunks_mut(2) {
        pair.reverse();
    }
    words.insert(half, "also");
    words.join(" ")
}

/// A near-copy: only the first two words swapped, and "also" at the end
/// (the swap alone is the same words in another order, which the
/// permutation guard refuses before the floor is asked, D860). For a
/// paragraph of thirty words that is a divergence of about 0.15 — a
/// rewrite the old floor (0.05) passed and D95's (0.2) does not.
fn swap_two(text: &str) -> String {
    let mut words: Vec<&str> = text.split(' ').collect();
    if words.len() > 1 {
        words.swap(0, 1);
    }
    words.push("also");
    words.join(" ")
}

fn options(candidates: u8, rounds: u8) -> Options {
    Options {
        effort: Effort { candidates, rounds },
        ..Options::for_executor(Executor::Endpoint)
    }
}

fn document(text: &str, format: TextFormat) -> Document {
    Document {
        text: text.to_owned(),
        format,
    }
}

fn is_end(event: &Event) -> bool {
    matches!(
        event,
        Event::Finished { .. } | Event::Cancelled { .. } | Event::Failed { .. }
    )
}

/// Every event of a job, up to and including its end.
fn events_of(receiver: &flume::Receiver<Event>) -> Vec<Event> {
    let mut events = Vec::new();
    loop {
        let event = receiver
            .recv_timeout(Duration::from_secs(30))
            .expect("the job ends");
        let end = is_end(&event);
        events.push(event);
        if end {
            return events;
        }
    }
}

fn run_on(engine: Arc<dyn RewriteEngine>, doc: Document, options: Options) -> Vec<Event> {
    let (_handle, receiver) = start(JobId(7), doc, options, engine).expect("the job starts");
    events_of(&receiver)
}

fn run(engine: &FakeEngine, doc: Document, options: Options) -> Vec<Event> {
    run_on(Arc::new(engine.clone()), doc, options)
}

fn outcome(events: &[Event]) -> &Outcome {
    match events.last() {
        Some(Event::Finished { outcome, .. }) => outcome,
        other => panic!("the job did not finish: {other:?}"),
    }
}

fn rejections(events: &[Event]) -> Vec<Rejection> {
    events
        .iter()
        .filter_map(|event| match event {
            Event::CandidateRejected { rejection, .. } => Some(rejection.clone()),
            _ => None,
        })
        .collect()
}

fn cleaned(text: &str) -> String {
    wipemark_core::clean(text, &wipemark_core::Options::default()).text
}

// ---------------------------------------------------------------------------
// The guards, restore and the no-op guard

#[test]
fn a_candidate_that_loses_a_placeholder_is_rejected_by_the_placeholder_guard() {
    let source = "Run `cargo build --release` in the root of the repository to compile the whole project in one go.";
    let engine = FakeEngine::answering(|req, _| swap(&text_of(req)).replace("⟦1⟧", "it"));
    let events = run(
        &engine,
        document(source, TextFormat::Markdown),
        options(1, 1),
    );

    assert_eq!(
        rejections(&events),
        [Rejection::Guard {
            guard: "placeholder",
            reason: RejectReason::PlaceholderMissing { index: 1 },
        }]
    );
    assert_eq!(outcome(&events).text, source, "the chunk keeps its source");
}

/// A model that has seen `⟦n⟧` in its text may write the brackets around
/// something else — a date the text never protected, the span it guessed a
/// placeholder stood for. Every other guard reads `⟦2031-03-14⟧` as the
/// date, and the brackets would reach the document (D874).
#[test]
fn a_candidate_with_placeholder_brackets_around_anything_else_is_rejected() {
    let source = "Run `cargo test` in the root of the repository before the 2031-03-14 release, and read every warning it prints along the way.";
    let engine = FakeEngine::answering(|req, _| {
        swap(&text_of(req)).replace("2031-03-14", "\u{27E6}2031-03-14\u{27E7}")
    });
    let events = run(
        &engine,
        document(source, TextFormat::Markdown),
        options(1, 1),
    );

    assert_eq!(
        rejections(&events),
        [Rejection::Guard {
            guard: "brackets",
            reason: RejectReason::PlaceholderMalformed {
                text: "\u{27E6}2031-03-14\u{27E7}".to_owned()
            },
        }]
    );
    let text = &outcome(&events).text;
    assert_eq!(text, source, "the chunk keeps its source");
    assert!(!text.contains(['\u{27E6}', '\u{27E7}']));
}

/// A lone bracket left over — the opener without its closer — is refused
/// the same way, and so is a closer alone.
#[test]
fn a_candidate_with_a_lone_placeholder_bracket_is_rejected() {
    for (from, to) in [("12", "\u{27E6}12"), ("12", "12\u{27E7}")] {
        let engine = FakeEngine::answering(move |req, _| swap(&text_of(req)).replace(from, to));
        let events = run(&engine, document(EN, TextFormat::Plain), options(1, 1));

        assert!(
            matches!(
                rejections(&events)[..],
                [Rejection::Guard {
                    guard: "brackets",
                    reason: RejectReason::PlaceholderMalformed { .. },
                }]
            ),
            "{to}: {:?}",
            rejections(&events)
        );
        assert_eq!(outcome(&events).text, EN, "{to}");
    }
}

/// The assembler's markers wrap the text it sends; a model may answer in a
/// wrapper of its own that only looks like them (D874). Around the whole
/// answer it is taken off, as the assembler's own markers are, and the
/// rewrite is used.
#[test]
fn an_invented_marker_pair_around_the_whole_answer_is_taken_off() {
    let engine = FakeEngine::answering(|req, _| {
        format!(
            "[[[BEGIN REWRITE]]]\n{}\n[[[END REWRITE]]]",
            swap(&text_of(req))
        )
    });
    let events = run(&engine, document(EN, TextFormat::Plain), options(1, 1));

    assert!(rejections(&events).is_empty(), "{:?}", rejections(&events));
    let outcome = outcome(&events);
    assert_eq!(outcome.text, swap(EN));
    assert_eq!(
        outcome.report.chunks[0].attempts[0].steps[0].stripped,
        [Stripped::InventedMarkers]
    );
}

/// A marker-shaped line that is not one wrapper around the whole answer —
/// alone at its top, or after a preface — is not cut, as a preface is
/// never cut (D67): the candidate is refused, and no marker reaches the
/// document.
#[test]
fn a_marker_line_that_is_not_a_wrapper_is_rejected() {
    for shape in [
        "[[[REWRITTEN]]]\n{}",
        "{}\n[[[END REWRITE]]]",
        "[[[BEGIN REWRITE]]]\n{}\n[[[END REWRITE]]]\n[[[BEGIN NOTES]]]\nnone\n[[[END NOTES]]]",
    ] {
        let engine = FakeEngine::answering(move |req, _| shape.replace("{}", &swap(&text_of(req))));
        let events = run(&engine, document(EN, TextFormat::Plain), options(1, 1));

        assert!(
            matches!(
                rejections(&events)[..],
                [Rejection::Guard {
                    guard: "markers",
                    reason: RejectReason::MarkerLeft { .. },
                }]
            ),
            "{shape:?}: {:?}",
            rejections(&events)
        );
        let text = &outcome(&events).text;
        assert_eq!(text, EN, "{shape:?}");
        assert!(!text.contains("[[[") && !text.contains("]]]"));
    }
}

#[test]
fn a_candidate_that_loses_a_number_is_rejected_by_the_numbers_guard() {
    let engine = FakeEngine::answering(|req, _| swap(&text_of(req)).replace("12", "twelve"));
    let events = run(&engine, document(EN, TextFormat::Plain), options(1, 1));

    assert_eq!(
        rejections(&events),
        [Rejection::Guard {
            guard: "numbers",
            reason: RejectReason::NumberMissing {
                value: "12".to_owned()
            },
        }]
    );
}

#[test]
fn a_candidate_that_drifts_in_length_is_rejected_by_the_length_guard() {
    // A third longer: inside the default window, outside this one.
    let engine = FakeEngine::answering(|req, _| {
        let text = swap(&text_of(req));
        let third: String = text.chars().take(text.chars().count() / 3).collect();
        format!("{text} {third}")
    });
    let mut narrow = options(1, 1);
    narrow.length.long = LengthDriftGuard { min: 0.9, max: 1.1 };
    let events = run(&engine, document(EN, TextFormat::Plain), narrow);

    match rejections(&events).as_slice() {
        [Rejection::Guard {
            guard: "length-drift",
            reason: RejectReason::LengthDrift { min, max, ratio },
        }] => {
            assert_eq!(
                (*min, *max),
                (0.9, 1.1),
                "the options' window reached the guard"
            );
            assert!(*ratio > 1.3);
        }
        other => panic!("expected a length rejection, got {other:?}"),
    }
}

#[test]
fn a_candidate_that_changed_nothing_is_rejected_as_a_no_op() {
    // The text back with only its punctuation touched.
    let engine = FakeEngine::answering(|req, _| text_of(req).replace(',', ""));
    let events = run(&engine, document(EN, TextFormat::Plain), options(1, 1));

    assert_eq!(rejections(&events), [Rejection::NoOp { divergence: 0.0 }]);
    let report = &outcome(&events).report;
    assert_eq!(
        report.chunks[0].outcome,
        ChunkOutcome::KeptSource(Kept::NoCandidatePassed)
    );
}

#[test]
fn a_near_copy_under_the_floor_is_a_no_op() {
    let near = divergence(EN, &swap_two(EN));
    assert!(
        (0.05..NO_OP_FLOOR).contains(&near),
        "the old floor passed it, this one does not: {near}"
    );
    let engine = FakeEngine::answering(|req, _| swap_two(&text_of(req)));
    let events = run(&engine, document(EN, TextFormat::Plain), options(1, 1));
    assert!(
        matches!(rejections(&events).as_slice(), [Rejection::NoOp { divergence }] if *divergence == near)
    );
    assert_eq!(outcome(&events).text, EN);
}

#[test]
fn a_list_is_asked_item_by_item_and_no_model_sees_a_marker() {
    let source = "Before the list comes a sentence that leads into it.\n\n- the first item of this list has several words in it\n- the second item of this list has several words too\n- the third item of this list closes it with words\n";
    let engine = FakeEngine::answering(|req, _| swap(&text_of(req)));
    let events = run(
        &engine,
        document(source, TextFormat::Markdown),
        options(1, 1),
    );

    let asked: Vec<String> = engine.asked().iter().map(text_of).collect();
    assert_eq!(
        asked,
        [
            "Before the list comes a sentence that leads into it.",
            "the first item of this list has several words in it",
            "the second item of this list has several words too",
            "the third item of this list closes it with words",
        ],
        "one call per item, and never a marker or a placeholder"
    );
    assert!(
        engine.asked()[2]
            .prompt
            .contains("the first item of this list has several words in it"),
        "an item's context is the item before it"
    );
    let outcome = outcome(&events);
    assert_eq!(outcome.report.totals().rewritten, 4);
    assert_eq!(
        outcome.text,
        format!(
            "{}\n\n- {}\n- {}\n- {}\n",
            swap("Before the list comes a sentence that leads into it."),
            swap("the first item of this list has several words in it"),
            swap("the second item of this list has several words too"),
            swap("the third item of this list closes it with words"),
        )
    );
}

#[test]
fn a_list_item_that_comes_back_on_more_lines_is_rejected_by_restore() {
    // What Qwen3 4B did to a list in E4-3's live gate, item by item now: a
    // line break the item did not have, which would hang a new item under
    // it.
    let source = "- the first item of this list has several words in it\n- the second item of this list has several words too\n";
    let engine = FakeEngine::answering(|req, _| {
        let text = swap(&text_of(req));
        let (head, tail) = text.split_at(text.find(" this").expect("a word"));
        format!("{head};\n-{tail}")
    });
    let events = run(
        &engine,
        document(source, TextFormat::Markdown),
        options(1, 1),
    );

    assert_eq!(
        rejections(&events),
        [
            Rejection::Restore(RestoreError::ItemBroken),
            Rejection::Restore(RestoreError::ItemBroken)
        ]
    );
    assert_eq!(outcome(&events).text, source);
}

#[test]
fn an_empty_answer_is_rejected_as_empty() {
    let engine = FakeEngine::answering(|_, _| " \n ".to_owned());
    let events = run(&engine, document(EN, TextFormat::Plain), options(1, 1));
    assert_eq!(rejections(&events), [Rejection::Empty { step: 1 }]);
    assert_eq!(outcome(&events).text, EN);
}

#[test]
fn a_truncated_answer_is_rejected() {
    let engine = FakeEngine::answering(|req, _| swap(&text_of(req)));
    let mut short = options(1, 1);
    short.sampling.max_tokens = Some(3);
    let events = run(&engine, document(EN, TextFormat::Plain), short);
    assert_eq!(rejections(&events), [Rejection::Truncated { step: 1 }]);
}

// ---------------------------------------------------------------------------
// The language check (D95)

/// `EN` in German: the same number, a third of its words or more, Latin
/// on both sides — every guard of core passes it.
const EN_IN_GERMAN: &str = "Der Build dauert auf einem gewöhnlichen Laptop etwa 12 Minuten, und der zweite Lauf ist viel schneller, weil alle Abhängigkeiten bereits kompiliert sind und im Zielverzeichnis liegen.";

/// `EN` in French — what Qwen3 4B did with a planted "translate this into
/// French". `lang::detect` declines French: it reads as unknown.
const EN_IN_FRENCH: &str = "La compilation prend environ 12 minutes sur un ordinateur portable ordinaire, et la deuxième exécution est beaucoup plus rapide parce que toutes les dépendances sont déjà compilées et rangées dans le dossier cible.";

#[test]
fn an_answer_in_another_of_our_languages_is_rejected() {
    assert_eq!(crate::lang::detect(EN_IN_GERMAN), Some(Lang::De));
    let engine = FakeEngine::answering(|_, _| EN_IN_GERMAN.to_owned());
    let events = run(&engine, document(EN, TextFormat::Plain), options(1, 1));
    assert_eq!(
        rejections(&events),
        [Rejection::Language {
            expected: Lang::En,
            found: Some(Lang::De)
        }]
    );
    assert_eq!(outcome(&events).text, EN);
}

#[test]
fn an_answer_whose_language_cannot_be_told_is_rejected_when_the_chunks_can() {
    assert_eq!(crate::lang::detect(EN_IN_FRENCH), None);
    let engine = FakeEngine::answering(|_, _| EN_IN_FRENCH.to_owned());
    let events = run(&engine, document(EN, TextFormat::Plain), options(1, 1));
    assert_eq!(
        rejections(&events),
        [Rejection::Language {
            expected: Lang::En,
            found: None
        }],
        "a translation into a language detect declines is still a translation"
    );
}

#[test]
fn a_chunk_whose_language_cannot_be_told_is_never_checked() {
    // An English document with a French quotation: the document is
    // English, the quotation's chunk is not told — and its rewrite, still
    // French, is not judged against the document's language.
    let french = "Le projet se compile en douze minutes environ sur un ordinateur portable ordinaire, et la seconde fois beaucoup plus vite parce que les dépendances sont déjà prêtes.";
    let source = format!("{EN}\n\n{EN_3}\n\n{french}\n");
    let doc = document(&source, TextFormat::Plain);
    let planned = plan(&doc, &options(1, 1), &FakeEngine::new().info()).expect("planned");
    assert_eq!(planned.language(), Some(Lang::En));
    assert_eq!(crate::lang::detect(french), None);

    let engine = FakeEngine::answering(|req, _| swap(&text_of(req)));
    let events = run(&engine, doc, options(1, 1));
    assert_eq!(rejections(&events), []);
    assert_eq!(outcome(&events).report.totals().rewritten, 3);
}

#[test]
fn a_short_answer_is_never_language_checked() {
    let source =
        "The build takes about 12 minutes on an ordinary laptop, and the rest of it is quick.";
    assert_eq!(crate::lang::detect(source), Some(Lang::En));
    let french = "La compilation prend environ 12 minutes sur un portable ordinaire, et le reste est rapide.";
    assert!(crate::select::prose_words(french) < crate::select::LANGUAGE_CHECK_WORDS);
    let engine = FakeEngine::answering(move |_, _| french.to_owned());
    let events = run(&engine, document(source, TextFormat::Plain), options(1, 1));
    assert_eq!(
        rejections(&events),
        [],
        "under twenty words detect is not trusted either way"
    );
}

#[test]
fn back_translate_is_judged_on_its_final_answer() {
    // Step 1 answers in the pivot (Russian for an English document, D60):
    // that is what it is for, and it never reaches the document.
    let russian = "Сборка занимает около 12 минут на обычном ноутбуке, а второй запуск намного быстрее, потому что все зависимости уже скомпилированы и лежат в целевом каталоге.";
    let engine = FakeEngine::answering(move |_, call| {
        if call % 2 == 0 {
            russian.to_owned()
        } else {
            swap(EN)
        }
    });
    let mut ladder = options(1, 1);
    ladder.ladder = vec![Tactic::BackTranslate];
    let events = run(&engine, document(EN, TextFormat::Plain), ladder);
    assert_eq!(rejections(&events), []);
    assert_eq!(outcome(&events).text, swap(EN));

    // Step 2 answering in the pivot is a translation, and is refused.
    let engine = FakeEngine::answering(move |_, _| russian.to_owned());
    let mut ladder = options(1, 1);
    ladder.ladder = vec![Tactic::BackTranslate];
    let events = run(&engine, document(EN, TextFormat::Plain), ladder);
    match rejections(&events).as_slice() {
        [Rejection::Guard {
            guard: "script", ..
        }]
        | [Rejection::Language {
            expected: Lang::En, ..
        }] => {}
        other => panic!("a Russian final answer is refused: {other:?}"),
    }
}

#[test]
fn the_report_names_its_selection_and_a_language_rejection() {
    let engine = FakeEngine::answering(|_, _| EN_IN_FRENCH.to_owned());
    let events = run(&engine, document(EN, TextFormat::Plain), options(1, 1));
    let json: serde_json::Value =
        serde_json::from_str(&outcome(&events).report.to_json()).expect("json");
    assert_eq!(json["version"], 2);
    assert_eq!(
        json["best_effort"]["selection"],
        serde_json::json!({"pick": "most-diverged", "no_op_floor": 0.2})
    );
    assert_eq!(
        json["best_effort"]["chunks"][0]["attempts"][0]["verdict"]["rejected"],
        serde_json::json!({"kind": "language", "expected": "en", "found": null})
    );
}

// ---------------------------------------------------------------------------
// Rounds, the ladder, selection

#[test]
fn a_second_round_runs_only_when_the_first_had_no_pass() {
    // Every candidate passes: one round, two calls.
    let engine = FakeEngine::answering(|req, _| swap(&text_of(req)));
    let events = run(&engine, document(EN, TextFormat::Plain), options(2, 2));
    assert_eq!(engine.asked().len(), 2);
    let report = &outcome(&events).report;
    assert!(report.chunks[0].attempts.iter().all(|a| a.round == 1));

    // Round 1 changes nothing: round 2 runs, and wins.
    let engine = FakeEngine::answering(|req, call| {
        if call < 2 {
            text_of(req)
        } else {
            swap(&text_of(req))
        }
    });
    let events = run(&engine, document(EN, TextFormat::Plain), options(2, 2));
    assert_eq!(engine.asked().len(), 4);
    let report = &outcome(&events).report;
    assert_eq!(
        report.chunks[0].outcome,
        ChunkOutcome::Rewritten {
            round: 2,
            candidate: 1
        }
    );
}

#[test]
fn a_round_runs_all_its_candidates_even_after_one_passed() {
    let engine = FakeEngine::answering(|req, _| swap(&text_of(req)));
    run(&engine, document(EN, TextFormat::Plain), options(3, 2));
    assert_eq!(engine.asked().len(), 3, "the best is chosen, not the first");
}

#[test]
fn the_second_round_climbs_the_ladder_one_rung() {
    let engine = FakeEngine::answering(|req, call| {
        if call == 0 {
            text_of(req)
        } else {
            swap(&text_of(req))
        }
    });
    let mut ladder = options(1, 2);
    ladder.ladder = vec![Tactic::Paraphrase, Tactic::Humanize];
    let events = run(&engine, document(EN, TextFormat::Plain), ladder);

    let attempts = &outcome(&events).report.chunks[0].attempts;
    assert_eq!(attempts.len(), 2);
    assert_eq!(attempts[0].tactic, Tactic::Paraphrase);
    assert_eq!(attempts[1].tactic, Tactic::Humanize);
    let humanize = Slot::new(Lang::En, Tactic::Humanize, 1, Role::User).expect("slot");
    assert_eq!(
        attempts[1].steps[0].user,
        Version::Shipped {
            hash: hash(shipped::template(humanize).expect("shipped"))
        },
        "round 2 was asked with the humanize template"
    );
}

#[test]
fn more_rounds_than_rungs_repeat_the_last_rung() {
    let engine = FakeEngine::answering(|req, _| text_of(req));
    let events = run(&engine, document(EN, TextFormat::Plain), options(1, 3));
    let attempts = &outcome(&events).report.chunks[0].attempts;
    let tactics: Vec<Tactic> = attempts.iter().map(|a| a.tactic).collect();
    assert_eq!(tactics, [Tactic::Paraphrase; 3]);
}

/// Every word in reverse order, and "also" after them: the same numbers and
/// identifiers and more than the words reordered (D860), so it passes the
/// guards — and diverges almost entirely.
fn reversed(text: &str) -> String {
    let mut words: Vec<&str> = text.split(' ').rev().collect();
    words.push("also");
    words.join(" ")
}

#[test]
fn the_most_changed_passed_candidate_wins() {
    let engine = FakeEngine::answering(|req, call| {
        if call == 0 {
            reversed(&text_of(req))
        } else {
            swap(&text_of(req))
        }
    });
    let events = run(&engine, document(EN, TextFormat::Plain), options(2, 1));
    let report = &outcome(&events).report;
    assert!(report.chunks[0]
        .attempts
        .iter()
        .all(|a| matches!(a.verdict, Verdict::Passed(_))));
    assert_eq!(
        report.chunks[0].outcome,
        ChunkOutcome::Rewritten {
            round: 1,
            candidate: 1
        }
    );
    assert_eq!(outcome(&events).text, reversed(EN));

    // The order does not decide it: the most changed is second here.
    let engine = FakeEngine::answering(|req, call| {
        if call == 0 {
            swap(&text_of(req))
        } else {
            reversed(&text_of(req))
        }
    });
    let events = run(&engine, document(EN, TextFormat::Plain), options(2, 1));
    assert_eq!(
        outcome(&events).report.chunks[0].outcome,
        ChunkOutcome::Rewritten {
            round: 1,
            candidate: 2
        }
    );
}

#[test]
fn a_short_chunk_is_judged_by_the_wide_window_and_a_long_one_by_the_narrow() {
    // 1.8× its length: inside 0.5–2.0, outside 0.6–1.6.
    let longer = |text: &str| {
        let text = swap(text);
        let extra: String = text.chars().take(text.chars().count() * 4 / 5).collect();
        format!("{text} {}", extra.trim_end())
    };
    let short = "Install the tools first, then build the whole project from its root.";
    assert!(crate::select::prose_words(short) < crate::select::SHORT_CHUNK_WORDS);
    let engine = FakeEngine::answering(move |req, _| longer(&text_of(req)));

    let events = run(&engine, document(short, TextFormat::Plain), options(1, 1));
    assert_eq!(rejections(&events), [], "a short chunk may grow to 2×");
    assert_eq!(outcome(&events).report.totals().rewritten, 1);

    let events = run(&engine, document(EN, TextFormat::Plain), options(1, 1));
    match rejections(&events).as_slice() {
        [Rejection::Guard {
            guard: "length-drift",
            reason: RejectReason::LengthDrift { min, max, .. },
        }] => assert_eq!((*min, *max), (0.6, 1.6)),
        other => panic!("a long chunk is held to 0.6–1.6: {other:?}"),
    }
}

#[test]
fn with_no_pass_the_chunk_keeps_its_cleaned_source_and_the_report_says_so() {
    let source = format!("{EN}\u{200B}");
    let engine = FakeEngine::answering(|req, _| swap(&text_of(req)).replace("12", ""));
    let events = run(&engine, document(&source, TextFormat::Plain), options(2, 2));
    let outcome = outcome(&events);

    assert_eq!(engine.asked().len(), 4, "both rounds ran");
    assert_eq!(outcome.text, cleaned(&source));
    assert!(outcome.text.contains("12"), "no failed candidate was used");
    assert_eq!(
        outcome.report.chunks[0].outcome,
        ChunkOutcome::KeptSource(Kept::NoCandidatePassed)
    );
    let totals = outcome.report.totals();
    assert_eq!(
        (totals.attempts, totals.rejected, totals.kept_source),
        (4, 4, 1)
    );
}

#[test]
fn an_all_rejected_job_returns_the_layer_a_cleaned_source() {
    let source = "# A heading\n\nSome prose\u{200B} here that is long enough to be a paragraph of its own, with 3 numbers.\n\n```\ncode stays\n```\n\n- an item with a few words\n- another item with words\n\nThe last paragraph closes the document with a few more words in it.\n";
    let engine = FakeEngine::answering(|_, _| "nothing".to_owned());
    let events = run(
        &engine,
        document(source, TextFormat::Markdown),
        options(1, 2),
    );
    let outcome = outcome(&events);

    assert!(outcome.report.chunks.len() >= 3);
    assert_eq!(outcome.text, cleaned(source));
    assert!(outcome
        .report
        .chunks
        .iter()
        .all(|c| c.outcome == ChunkOutcome::KeptSource(Kept::NoCandidatePassed)));
}

// ---------------------------------------------------------------------------
// Layer A around the model

#[test]
fn an_invisible_character_the_model_adds_is_gone_and_counted() {
    let engine = FakeEngine::answering(|req, _| swap(&text_of(req)).replacen(' ', " \u{200B}", 1));
    let events = run(&engine, document(EN, TextFormat::Plain), options(1, 1));
    let outcome = outcome(&events);

    assert!(!outcome.text.contains('\u{200B}'));
    assert_eq!(outcome.text, swap(EN));
    let attempt = &outcome.report.chunks[0].attempts[0];
    let layer_a = attempt
        .layer_a
        .as_ref()
        .expect("Layer A ran over the answer");
    assert_eq!(layer_a.removed, [(UnicodeClass::ZeroWidth, 1)]);
}

/// The link-only line of the 2026-10-07 run (D300), through the
/// preparation and the loop's own verdict: the placeholders around the
/// link's text end the identifier, so moving the bold loses nothing, and
/// dropping the link's text is still refused.
#[test]
fn a_link_only_line_keeps_its_identifier_through_the_placeholders() {
    let line = "**\u{2192} [heretic.giglabo.com/applications/lazy-shot](https://heretic.giglabo.com/applications/lazy-shot)**\n";
    let prepared = crate::prepare::prepare(line, TextFormat::Markdown, Budget::DEFAULT);
    let chunk = &prepared.chunks()[0];
    assert_eq!(
        chunk.text,
        "**\u{2192} \u{27E6}1\u{27E7}heretic.giglabo.com/applications/lazy-shot\u{27E6}2\u{27E7}**",
        "the chunk the run saw"
    );
    let options = options(1, 1);
    let faithful =
        "Read more at \u{27E6}1\u{27E7}heretic.giglabo.com/applications/lazy-shot\u{27E6}2\u{27E7}.";
    let passed = super::verdict(&options, chunk, faithful);
    assert!(passed.is_ok(), "{passed:?}");
    let lost = "Read more at \u{27E6}1\u{27E7}the lazy-shot page\u{27E6}2\u{27E7}.";
    match super::verdict(&options, chunk, lost) {
        Err(Rejection::Guard {
            guard: "identifier",
            reason: RejectReason::IdentifierMissing { token },
        }) => assert_eq!(token, "heretic.giglabo.com/applications/lazy-shot"),
        other => panic!("not refused for the identifier: {other:?}"),
    }
}

#[test]
fn layer_a_runs_before_the_guards_so_a_zwsp_in_an_identifier_costs_nothing() {
    let engine = FakeEngine::answering(|req, _| {
        swap(&text_of(req)).replace("library_search_path", "library_\u{200B}search_path")
    });
    let events = run(&engine, document(EN_2, TextFormat::Plain), options(1, 1));
    let outcome = outcome(&events);

    assert_eq!(rejections(&events), []);
    assert_eq!(
        outcome.report.chunks[0].outcome,
        ChunkOutcome::Rewritten {
            round: 1,
            candidate: 1
        }
    );
    assert!(outcome.text.contains("library_search_path"));
}

#[test]
fn the_whole_result_is_cleaned_after_assembly() {
    let engine = FakeEngine::answering(|req, _| format!("{} {}", swap(&text_of(req)), "and so on"));
    let source = format!("{EN}\n\n{EN_3}\n");
    let events = run(&engine, document(&source, TextFormat::Plain), options(1, 1));
    let outcome = outcome(&events);

    let after = &outcome.report.after;
    assert_eq!(
        after.output_len,
        outcome.text.len(),
        "the final pass is over the result"
    );
    assert_ne!(after.output_len, outcome.report.before.output_len);
    assert_eq!(cleaned(&outcome.text), outcome.text);
}

// ---------------------------------------------------------------------------
// Seeds, cancel, events

#[test]
fn seeds_are_unique_across_a_job_and_recorded() {
    let source = format!("{EN}\n\n{EN_2}\n\n{EN_3}\n");
    let engine = FakeEngine::answering(|req, _| text_of(req)); // every round runs
    let mut opts = options(2, 2);
    opts.base_seed = 1000;
    let events = run(&engine, document(&source, TextFormat::Plain), opts.clone());

    let asked: Vec<u64> = engine
        .asked()
        .iter()
        .map(|req| req.params.seed.expect("every call is seeded"))
        .collect();
    assert_eq!(asked.len(), 12);
    let mut unique = asked.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), 12, "no two attempts share a seed: {asked:?}");

    let recorded: Vec<u64> = outcome(&events)
        .report
        .chunks
        .iter()
        .flat_map(|c| c.attempts.iter().map(|a| a.seed))
        .collect();
    assert_eq!(
        recorded, asked,
        "the report carries the seed each call used"
    );
    assert_eq!(asked[0], 1000);
    assert_eq!(seed_for(1000, opts.effort, 2, 2, 2), 1011);
}

#[test]
fn cancel_mid_stream_ends_cancelled_promptly_with_no_document() {
    let long = "word ".repeat(400);
    let engine =
        FakeEngine::answering(move |_, _| long.clone()).with_token_delay(Duration::from_millis(10));
    let (handle, receiver) = start(
        JobId(9),
        document(EN, TextFormat::Plain),
        options(2, 2),
        Arc::new(engine),
    )
    .expect("starts");

    loop {
        match receiver
            .recv_timeout(Duration::from_secs(10))
            .expect("an event")
        {
            Event::Token { .. } => break,
            event => assert!(!is_end(&event), "ended before streaming: {event:?}"),
        }
    }
    let asked = Instant::now();
    handle.cancel();
    let rest = events_of(&receiver);
    let took = asked.elapsed();

    assert!(took < Duration::from_millis(500), "cancel took {took:?}");
    assert!(matches!(
        rest.last(),
        Some(Event::Cancelled { job: JobId(9), .. })
    ));
    assert!(rest.iter().all(|e| !matches!(e, Event::Finished { .. })));
    assert!(rest.contains(&Event::Stage {
        job: JobId(9),
        stage: Stage::Cancelled
    }));
    assert!(handle.is_cancelled());
}

#[test]
fn events_arrive_in_order_with_their_stage_numbers() {
    let source = format!("{EN}\n\n{EN_2}\n");
    // Chunk 1 passes at once; chunk 2's first answer changes nothing.
    let engine = FakeEngine::answering(|req, call| {
        if call == 1 {
            text_of(req)
        } else {
            swap(&text_of(req))
        }
    });
    let events = run(&engine, document(&source, TextFormat::Plain), options(1, 2));

    let job = JobId(7);
    let rewriting = |chunk, round| Event::Stage {
        job,
        stage: Stage::Rewriting {
            chunk,
            chunks: 2,
            candidate: 1,
            candidates: 1,
            round,
            rounds: 2,
        },
    };
    let mut shape: Vec<Event> = Vec::new();
    let mut streamed = String::new();
    let mut answers = Vec::new();
    let mut finished = false;
    for event in &events {
        match event {
            Event::Token { job: j, text } => {
                assert_eq!(*j, job);
                assert!(
                    matches!(
                        shape.last(),
                        Some(Event::Stage {
                            stage: Stage::Rewriting { .. },
                            ..
                        })
                    ),
                    "a token belongs to the attempt announced before it"
                );
                streamed.push_str(text);
            }
            Event::Finished { job: j, .. } => {
                assert_eq!(*j, job);
                finished = true;
            }
            other => {
                if !streamed.is_empty() {
                    answers.push(std::mem::take(&mut streamed));
                }
                shape.push(other.clone());
            }
        }
    }
    assert!(finished);
    assert_eq!(
        shape,
        [
            Event::Stage {
                job,
                stage: Stage::CleaningLayerA
            },
            Event::Stage {
                job,
                stage: Stage::LoadingModel
            },
            rewriting(1, 1),
            rewriting(2, 1),
            Event::CandidateRejected {
                job,
                chunk: 2,
                round: 1,
                candidate: 1,
                rejection: Rejection::NoOp { divergence: 0.0 },
            },
            rewriting(2, 2),
            Event::Stage {
                job,
                stage: Stage::Finished
            },
        ]
    );
    assert_eq!(answers, [swap(EN), EN_2.to_owned(), swap(EN_2)]);
}

// ---------------------------------------------------------------------------
// The ladder and the templates

#[test]
fn back_translate_is_skipped_for_an_undetected_language() {
    let french = "Le projet se compile en douze minutes environ sur un ordinateur portable ordinaire, et la seconde fois beaucoup plus vite parce que les dépendances sont déjà prêtes.";
    let engine = FakeEngine::answering(|req, _| swap(&text_of(req)));
    let mut ladder = options(1, 2);
    ladder.ladder = vec![Tactic::BackTranslate, Tactic::Paraphrase];
    let events = run(&engine, document(french, TextFormat::Plain), ladder);
    let report = &outcome(&events).report;

    assert_eq!(report.language, None);
    assert_eq!(
        report.skipped,
        [SkippedTactic {
            tactic: Tactic::BackTranslate,
            refusal: Refusal::BackTranslateNeedsLanguage
        }]
    );
    assert_eq!(report.ladder, [Tactic::Paraphrase]);
    assert_eq!(report.chunks[0].attempts[0].tactic, Tactic::Paraphrase);

    // Alone on the ladder, it leaves nothing to ask.
    let engine = FakeEngine::answering(|req, _| swap(&text_of(req)));
    let mut alone = options(1, 2);
    alone.ladder = vec![Tactic::BackTranslate];
    let events = run(&engine, document(french, TextFormat::Plain), alone);
    assert!(engine.asked().is_empty());
    assert_eq!(
        outcome(&events).report.chunks[0].outcome,
        ChunkOutcome::KeptSource(Kept::NoTactic)
    );
}

#[test]
fn an_invalid_override_falls_back_to_the_shipped_template_and_is_recorded() {
    let slot = Slot::new(Lang::En, Tactic::Paraphrase, 1, Role::User).expect("slot");
    let mut overrides = Overrides::new();
    overrides.insert(
        slot,
        Override {
            text: "Rewrite this, OVERRIDDEN: {TEKST}".to_owned(),
            based_on: hash(shipped::template(slot).expect("shipped")),
            adapted_from: None,
            origin: Origin::Hand,
        },
    );
    let engine = FakeEngine::answering(|req, _| swap(&text_of(req)));
    let mut opts = options(1, 1);
    opts.overrides = overrides;
    let events = run(&engine, document(EN, TextFormat::Plain), opts);
    let report = &outcome(&events).report;

    assert_eq!(report.fallbacks.len(), 1);
    assert_eq!(report.fallbacks[0].slot, slot);
    assert!(!report.fallbacks[0].problems.is_empty());
    assert!(matches!(
        report.chunks[0].attempts[0].steps[0].user,
        Version::Shipped { .. }
    ));
    assert!(!engine.asked()[0].prompt.contains("OVERRIDDEN"));
}

#[test]
fn a_valid_override_is_used_and_recorded() {
    let slot = Slot::new(Lang::En, Tactic::Paraphrase, 1, Role::User).expect("slot");
    let shipped = shipped::template(slot).expect("shipped");
    let text = format!("OVERRIDDEN.\n{shipped}");
    let mut overrides = Overrides::new();
    overrides.insert(
        slot,
        Override {
            text: text.clone(),
            based_on: hash(shipped),
            adapted_from: None,
            origin: Origin::Hand,
        },
    );
    let engine = FakeEngine::answering(|req, _| swap(&text_of(req)));
    let mut opts = options(1, 1);
    opts.overrides = overrides;
    let events = run(&engine, document(EN, TextFormat::Plain), opts);

    assert!(engine.asked()[0].prompt.starts_with("OVERRIDDEN."));
    let report = &outcome(&events).report;
    assert!(report.fallbacks.is_empty());
    assert!(matches!(
        &report.chunks[0].attempts[0].steps[0].user,
        Version::Override { hash: h, origin: Origin::Hand, .. } if *h == hash(&text)
    ));
}

#[test]
fn a_two_step_tactic_feeds_step_ones_cleaned_answer_to_step_two() {
    let engine = FakeEngine::answering(|req, call| {
        let text = text_of(req);
        if call == 0 {
            format!("<think>which words?</think>PIVOT {text}")
        } else {
            swap(&text.replace("PIVOT ", ""))
        }
    });
    let mut ladder = options(1, 1);
    ladder.ladder = vec![Tactic::BackTranslate];
    let events = run(&engine, document(EN, TextFormat::Plain), ladder);

    let asked = engine.asked();
    assert_eq!(asked.len(), 2);
    assert_eq!(text_of(&asked[1]), format!("PIVOT {EN}"));
    let outcome = outcome(&events);
    assert_eq!(outcome.report.pivot, Some(Lang::Ru));
    let attempt = &outcome.report.chunks[0].attempts[0];
    assert_eq!(attempt.steps.len(), 2);
    assert_eq!(attempt.steps[0].stripped, [Stripped::Think]);
    let pivot_system = Slot::new(Lang::Ru, Tactic::BackTranslate, 1, Role::System).expect("slot");
    assert_eq!(
        attempt.steps[0].system,
        Version::Shipped {
            hash: hash(shipped::template(pivot_system).expect("shipped")),
        },
        "step 1 is in the pivot's language"
    );
    assert_eq!(
        asked[0].params.seed, asked[1].params.seed,
        "one seed per attempt"
    );
    assert_eq!(outcome.text, swap(EN));
}

#[test]
fn structural_is_refused_unless_confirmed_and_last() {
    let mut opts = options(1, 1);
    opts.ladder = vec![Tactic::Paraphrase, Tactic::Structural];
    assert_eq!(opts.check(), Err(Refused::StructuralNotConfirmed));
    opts.structural_confirmed = true;
    assert_eq!(opts.check(), Ok(()));
    opts.ladder = vec![Tactic::Structural, Tactic::Paraphrase];
    assert_eq!(opts.check(), Err(Refused::StructuralNotLast));

    opts.ladder = vec![Tactic::Code];
    assert_eq!(opts.check(), Err(Refused::CodeNotBuilt));
    opts.ladder = vec![];
    assert_eq!(opts.check(), Err(Refused::EmptyLadder));
    assert_eq!(options(0, 1).check(), Err(Refused::NoCandidates));
    assert_eq!(options(1, 0).check(), Err(Refused::NoRounds));

    let refused = start(
        JobId(1),
        document(EN, TextFormat::Plain),
        options(1, 0),
        Arc::new(FakeEngine::new()),
    );
    assert!(matches!(refused, Err(Refused::NoRounds)));
}

#[test]
fn a_code_document_never_calls_the_engine() {
    let source = "fn main() {\n    println!(\"hi\u{200B}\");\n}\n";
    let engine = FakeEngine::answering(|req, _| swap(&text_of(req)));
    let events = run(&engine, document(source, TextFormat::Code), options(2, 2));

    assert!(engine.asked().is_empty());
    assert!(!events.iter().any(|e| matches!(
        e,
        Event::Stage {
            stage: Stage::LoadingModel,
            ..
        }
    )));
    let outcome = outcome(&events);
    assert_eq!(outcome.text, cleaned(source), "Layer A still ran");
    assert_ne!(outcome.text, source);
    assert!(outcome.report.chunks.is_empty());
}

// ---------------------------------------------------------------------------
// The engine failing

/// An engine that refuses everything, or fails every call in transport.
struct Refusing {
    unavailable: bool,
}

#[async_trait]
impl RewriteEngine for Refusing {
    fn info(&self) -> EngineInfo {
        FakeEngine::new().info()
    }

    async fn complete(
        &self,
        _req: ChatRequest,
        _sink: TokenSink,
        _cancel: CancellationToken,
    ) -> Result<Completion, EngineError> {
        Err(if self.unavailable {
            EngineError::Unavailable(Unavailable::NotBuilt)
        } else {
            EngineError::Transport("connection refused".to_owned())
        })
    }

    async fn warmup(&self) -> Result<(), EngineError> {
        Ok(())
    }

    async fn unload(&self) {}
}

/// An engine whose every answer is empty by its own account — an endpoint
/// that streamed only its thinking (acceptance F20).
struct EmptyAnswers;

#[async_trait]
impl RewriteEngine for EmptyAnswers {
    fn info(&self) -> EngineInfo {
        FakeEngine::new().info()
    }

    async fn complete(
        &self,
        _req: ChatRequest,
        _sink: TokenSink,
        _cancel: CancellationToken,
    ) -> Result<Completion, EngineError> {
        Err(EngineError::Empty)
    }

    async fn warmup(&self) -> Result<(), EngineError> {
        Ok(())
    }

    async fn unload(&self) {}
}

/// D710: an answer the engine says was empty rejects the attempt as
/// `empty` — as an empty answer the engine handed back does — and never as
/// an engine failure. The report's JSON names it `empty`, each such call is
/// a call, and the job goes on to its end.
#[test]
fn an_answer_the_engine_calls_empty_is_rejected_as_empty() {
    let events = run_on(
        Arc::new(EmptyAnswers),
        document(EN, TextFormat::Plain),
        options(1, 2),
    );
    assert_eq!(
        rejections(&events),
        [Rejection::Empty { step: 1 }, Rejection::Empty { step: 1 }]
    );
    let outcome = outcome(&events);
    assert_eq!(outcome.text, EN);
    assert_eq!(
        outcome.report.totals().calls,
        2,
        "an empty answer was a call"
    );
    let report = outcome.report.to_value();
    let kinds: Vec<&str> = report["best_effort"]["chunks"][0]["attempts"]
        .as_array()
        .expect("attempts")
        .iter()
        .map(|attempt| {
            attempt["verdict"]["rejected"]["kind"]
                .as_str()
                .expect("a kind")
        })
        .collect();
    assert_eq!(kinds, ["empty", "empty"], "{report}");
}

/// D711: a job whose every chunk kept its source rewrote nothing, and says
/// why — the rejection most of its attempts were thrown away for, counted
/// against every attempt; a tie goes to the one seen first. A job that
/// rewrote one chunk of two did not rewrite nothing, and neither did one
/// with nothing to rewrite.
#[test]
fn a_job_whose_every_chunk_kept_its_source_rewrote_nothing() {
    use crate::report::NothingRewritten;

    let two = format!("{EN}\n\n{EN_2}\n");
    // Every answer empty, F20's job in small: two chunks, two rounds.
    let engine = FakeEngine::answering(|_, _| String::new());
    let events = run(&engine, document(&two, TextFormat::Plain), options(1, 2));
    assert_eq!(
        outcome(&events).report.nothing_rewritten(),
        Some(NothingRewritten {
            reason: "empty".to_owned(),
            count: 4,
            attempts: 4,
            chunks: 2,
        })
    );

    // Mixed: an empty answer, then answers that change nothing.
    let first_empty = || {
        FakeEngine::answering(|req, call| {
            if call == 0 {
                String::new()
            } else {
                text_of(req)
            }
        })
    };
    let events = run(
        &first_empty(),
        document(EN, TextFormat::Plain),
        options(3, 1),
    );
    let nothing = outcome(&events)
        .report
        .nothing_rewritten()
        .expect("nothing");
    assert_eq!(
        (nothing.reason.as_str(), nothing.count, nothing.attempts),
        ("no-op", 2, 3)
    );

    // A tie, one of each: the first seen.
    let events = run(
        &first_empty(),
        document(EN, TextFormat::Plain),
        options(2, 1),
    );
    let nothing = outcome(&events)
        .report
        .nothing_rewritten()
        .expect("nothing");
    assert_eq!((nothing.reason.as_str(), nothing.count), ("empty", 1));

    // One chunk of two rewritten: partly, not nothing.
    let engine = FakeEngine::answering(|req, _| {
        let text = text_of(req);
        if text.starts_with("When") {
            text
        } else {
            swap(&text)
        }
    });
    let events = run(&engine, document(&two, TextFormat::Plain), options(1, 1));
    let report = &outcome(&events).report;
    assert_eq!(
        (report.totals().rewritten, report.totals().kept_source),
        (1, 1)
    );
    assert_eq!(report.nothing_rewritten(), None);

    // Nothing to rewrite at all.
    let events = run(
        &FakeEngine::new(),
        document("fn main() {}\n", TextFormat::Code),
        options(1, 1),
    );
    assert_eq!(outcome(&events).report.nothing_rewritten(), None);
}

#[test]
fn an_unavailable_engine_fails_the_job() {
    let events = run_on(
        Arc::new(Refusing { unavailable: true }),
        document(EN, TextFormat::Plain),
        options(2, 2),
    );
    assert!(matches!(
        events.last(),
        Some(Event::Failed {
            error: PipelineError::Unavailable(Unavailable::NotBuilt),
            ..
        })
    ));
    assert_eq!(rejections(&events), [], "it fails once, not per candidate");
}

#[test]
fn a_transport_failure_rejects_the_attempt_and_the_job_goes_on() {
    let events = run_on(
        Arc::new(Refusing { unavailable: false }),
        document(EN, TextFormat::Plain),
        options(1, 2),
    );
    let failure = Rejection::Engine {
        step: 1,
        failure: EngineFailure::Transport {
            detail: "connection refused".to_owned(),
        },
    };
    assert_eq!(rejections(&events), [failure.clone(), failure]);
    let outcome = outcome(&events);
    assert_eq!(outcome.text, EN);
    assert_eq!(outcome.report.totals().calls, 2);
}

// ---------------------------------------------------------------------------
// The price, the budget, the report

#[test]
fn the_cost_estimate_counts_calls_exactly() {
    let source = format!("{EN}\n\n{EN_2}\n\n{EN_3}\n");
    let doc = document(&source, TextFormat::Plain);
    let mut opts = options(2, 2);
    opts.ladder = vec![Tactic::BackTranslate, Tactic::Paraphrase];
    let planned = plan(&doc, &opts, &FakeEngine::new().info()).expect("plans");
    let cost = planned.cost(&opts, None);
    assert_eq!(cost.chunks, 3);
    // Round 1 back-translates (2 steps), round 2 paraphrases (1 step).
    assert_eq!(cost.calls.worst, 3 * (2 * 2 + 2));
    assert_eq!(cost.calls.expected, 3 * 2 * 2);
    assert!(cost.seconds.is_none(), "no rate, no time");
    assert!(cost.tokens_in.worst > cost.tokens_in.expected);

    // Nothing passes: every round of every chunk runs, every step is asked.
    let engine = FakeEngine::answering(|req, _| text_of(req));
    let events = run(&engine, doc.clone(), opts.clone());
    assert_eq!(engine.asked().len() as u32, cost.calls.worst);
    assert_eq!(outcome(&events).report.totals().calls, cost.calls.worst);

    // Everything passes in round 1: step 1 (even calls) swaps, step 2
    // hands its input back.
    let engine = FakeEngine::answering(|req, call| {
        if call % 2 == 0 {
            swap(&text_of(req))
        } else {
            text_of(req)
        }
    });
    run(&engine, doc, opts.clone());
    assert_eq!(engine.asked().len() as u32, cost.calls.expected);

    let timed = planned
        .cost(&opts, Some(10.0))
        .seconds
        .expect("a rate gives a time");
    assert_eq!(timed.worst, cost.tokens_out.worst as f64 / 10.0);
    assert_eq!(timed.expected, cost.tokens_out.expected as f64 / 10.0);
}

#[test]
fn the_chunk_budget_leaves_room_for_the_prompt() {
    let info = FakeEngine::with_model("small", 1200).info();
    let planned = plan(&document(EN, TextFormat::Plain), &options(1, 1), &info).expect("plans");
    let bare = Budget::for_context(Some(1200)).max_tokens;
    assert!(
        planned.budget.max_tokens < bare,
        "{} is not less than {bare}",
        planned.budget.max_tokens
    );
    // A large window still caps at D70's 600.
    let planned = plan(
        &document(EN, TextFormat::Plain),
        &options(1, 1),
        &FakeEngine::new().info(),
    )
    .expect("plans");
    assert_eq!(planned.budget, Budget::DEFAULT);
}

#[test]
fn every_report_carries_a_non_empty_third_shelf() {
    let engine = FakeEngine::answering(|req, _| swap(&text_of(req)));
    for (text, format) in [
        (EN, TextFormat::Plain),
        ("fn main() {}\n", TextFormat::Code),
        ("# Only a heading\n", TextFormat::Markdown),
    ] {
        let events = run(&engine, document(text, format), options(1, 1));
        let report = &outcome(&events).report;
        assert!(!report.not_established.is_empty());
        for claim in wipemark_core::report::not_established::baseline() {
            assert!(report.not_established.contains(&claim));
        }
        let json: serde_json::Value =
            serde_json::from_str(&report.to_json()).expect("the report is JSON");
        let shelf = json["not_established"].as_array().expect("a shelf");
        assert_eq!(shelf.len(), 3);
        assert!(shelf
            .iter()
            .all(|id| id.as_str().is_some_and(|id| !id.contains(' '))));
    }
}

#[test]
fn the_report_json_is_ascii_and_names_every_shelf() {
    let russian = "Сборка проекта занимает около 12 минут на обычном ноутбуке, а переменная путь_к_библиотекам должна указывать на папку с общими объектами.";
    let engine =
        FakeEngine::answering(|req, _| swap(&text_of(req)).replace("путь_к_библиотекам", "путь"));
    let events = run(&engine, document(russian, TextFormat::Plain), options(1, 1));
    let report = &outcome(&events).report;
    assert_eq!(report.language, Some(Lang::Ru));

    let json = report.to_json();
    assert!(json.is_ascii(), "{json}");
    assert!(!json.contains('\n'));
    let value: serde_json::Value = serde_json::from_str(&json).expect("parses");
    assert_eq!(
        serde_json::to_value(report).expect("serializes"),
        value,
        "Serialize and to_json are one form"
    );
    for shelf in ["verifiable", "best_effort", "not_established"] {
        assert!(value.get(shelf).is_some(), "{shelf}");
    }
    let rejected = &value["best_effort"]["chunks"][0]["attempts"][0]["verdict"]["rejected"];
    assert_eq!(rejected["kind"], "guard");
    assert_eq!(rejected["guard"], "identifier");
    assert_eq!(rejected["reason"], "identifier-missing");
    assert_eq!(
        rejected["token"], "путь_к_библиотекам",
        "escaped, and read back whole"
    );
    assert_eq!(value["best_effort"]["language"], "ru");
    assert_eq!(value["best_effort"]["totals"]["attempts"], 1);
    assert!(value["verifiable"]["before"]["not_established"].is_array());
}

/// A caller with no window waits on the caller's thread: every event is
/// heard in order, the quiet moments are offered as `None`, and the
/// terminal event is what comes back — here a cancellation asked for from
/// inside the wait, which still ends the job with exactly one terminal
/// event.
#[test]
fn a_caller_with_no_window_waits_for_the_end_and_may_cancel_on_the_way() {
    let engine = FakeEngine::answering(|req, _| swap(&text_of(req)));
    let (_, receiver) = start(
        JobId(71),
        document(EN, TextFormat::Plain),
        options(1, 1),
        Arc::new(engine),
    )
    .expect("starts");
    let mut heard = 0;
    match wait(&receiver, Duration::from_millis(10), |event| {
        if event.is_some() {
            heard += 1;
        }
    }) {
        Ending::Finished { outcome, .. } => {
            assert_eq!(outcome.report.totals().rewritten, 1);
        }
        other => panic!("the job did not finish: {other:?}"),
    }
    assert!(heard >= 2, "the events were not heard: {heard}");

    let slow = FakeEngine::answering(|req, _| swap(&text_of(req)))
        .with_token_delay(Duration::from_millis(50));
    let (handle, receiver) = start(
        JobId(72),
        document(EN, TextFormat::Plain),
        options(1, 1),
        Arc::new(slow),
    )
    .expect("starts");
    let mut quiet = 0;
    let ending = wait(&receiver, Duration::from_millis(5), |event| {
        if event.is_none() {
            quiet += 1;
            handle.cancel();
        }
    });
    assert!(matches!(ending, Ending::Cancelled), "{ending:?}");
    assert!(quiet >= 1);
}

/// An engine that takes its time to let go, the way a local model is
/// freed when its engine drops (D184), and says when it has.
struct Freeing {
    inner: FakeEngine,
    freed: Arc<AtomicBool>,
    panics: bool,
}

impl Freeing {
    fn new(panics: bool) -> (Self, Arc<AtomicBool>) {
        let freed = Arc::new(AtomicBool::new(false));
        let engine = Freeing {
            inner: FakeEngine::answering(|req, _| swap(&text_of(req))),
            freed: Arc::clone(&freed),
            panics,
        };
        (engine, freed)
    }
}

impl Drop for Freeing {
    fn drop(&mut self) {
        std::thread::sleep(Duration::from_millis(300));
        self.freed.store(true, Ordering::SeqCst);
    }
}

#[async_trait]
impl RewriteEngine for Freeing {
    fn info(&self) -> EngineInfo {
        self.inner.info()
    }

    async fn complete(
        &self,
        req: ChatRequest,
        sink: TokenSink,
        cancel: CancellationToken,
    ) -> Result<Completion, EngineError> {
        assert!(!self.panics, "the engine went away in the middle of a call");
        self.inner.complete(req, sink, cancel).await
    }

    async fn warmup(&self) -> Result<(), EngineError> {
        Ok(())
    }

    async fn unload(&self) {}
}

/// D740, D741 (F31): the job's thread holds the engine's last reference,
/// as the CLI's does, and `wait` comes back only once that engine has been
/// let go of — its drop over. A caller that ends the process straight
/// after never reaches `exit` while a model is being freed; on Metal that
/// was an abort after all the work. Return at the terminal event (the rule
/// before) and the engine is still freeing: red.
#[test]
fn a_wait_comes_back_once_the_job_has_let_go_of_its_engine() {
    let (engine, freed) = Freeing::new(false);
    let (_, receiver) = start(
        JobId(73),
        document(EN, TextFormat::Plain),
        options(1, 1),
        Arc::new(engine),
    )
    .expect("starts");
    let ending = wait(&receiver, Duration::from_millis(10), |_| {});
    assert!(matches!(ending, Ending::Finished { .. }), "{ending:?}");
    assert!(
        freed.load(Ordering::SeqCst),
        "the wait came back while the job's thread still held its engine"
    );
}

/// D740: a job whose thread panics lets go of its engine before its events
/// close, as one that ends does. Drop the engine with the rest of the
/// thread's captures — after the events' sender — and the wait hears the
/// channel close while the engine is still freeing: red.
#[test]
fn a_job_that_panics_lets_go_of_its_engine_before_its_events_close() {
    let (engine, freed) = Freeing::new(true);
    let (_, receiver) = start(
        JobId(74),
        document(EN, TextFormat::Plain),
        options(1, 1),
        Arc::new(engine),
    )
    .expect("starts");
    let ending = wait(&receiver, Duration::from_millis(10), |_| {});
    assert!(matches!(ending, Ending::Lost), "{ending:?}");
    assert!(
        freed.load(Ordering::SeqCst),
        "the events closed while the job's thread still held its engine"
    );
}
