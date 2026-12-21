//! The Strata engine against a fake engine process (`wipemark-strata-fake`,
//! `fake/strata_fake.rs`): the handshake, an answer streamed token by
//! token, the request line, max tokens, an `ERR`, a process that dies in
//! the middle of an answer, a cancel, and no process left behind by an
//! unload, a shut-down or a drop. The real engine is never started here.
//!
//! A pack's tokenizer is written for each test: the GPT-2 byte alphabet, a
//! few merges and Qwen's markers, and the parts of Qwen4's chat template
//! the engine recognises. A Basalt engine is the same fake over a small
//! `.basalt` model file holding the same tokenizer.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::json;
use sha2::{Digest, Sha256};
use wipemark_engine::strata::chat::{Family, Piece};
use wipemark_engine::strata::tokenizer::Tokenizer;
use wipemark_engine::strata::{basalt, model_id_of, served_by, Kind};
use wipemark_engine::{
    CancellationToken, ChatRefusal, ChatRequest, EngineError, FinishReason, LoadProgress, LoadSink,
    RewriteEngine, SamplingParams, StrataConfig, StrataEngine, Unavailable,
};

const FAKE: &str = env!("CARGO_BIN_EXE_wipemark-strata-fake");

/// The parts of Qwen4's template the engine recognises.
const QWEN4_TEMPLATE: &str = "{{- '<|im_start|>system\\n' + 'Reasoning effort is set to ' + effort + '.' -}}\
    {%- if reasoning_effort not in ('xhigh', 'high', 'low', 'off') -%}{%- endif -%}{{- '<|im_end|>\\n' -}}\
    {%- if add_generation_prompt -%}{{- '<|im_start|>assistant\\n' -}}{{- '<think>' -}}\
    {%- if effort == 'off' -%}{{- '</think>' -}}{%- endif -%}{%- endif -%}";

/// A directory of its own, gone with the test.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "wipemark-strata-{name}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch directory");
        Scratch(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The GPT-2 byte alphabet, in byte order.
fn alphabet() -> Vec<char> {
    let mut shifted = 0u32;
    (0..=255u8)
        .map(|byte| {
            if matches!(byte, 0x21..=0x7e | 0xa1..=0xac | 0xae..=0xff) {
                char::from(byte)
            } else {
                shifted += 1;
                char::from_u32(255 + shifted).expect("a character")
            }
        })
        .collect()
}

/// A pack's `tokenizer/` in `dir`, with `template` as its chat template.
fn write_tokenizer(dir: &Path, template: &str) {
    std::fs::create_dir_all(dir).expect("tokenizer directory");
    let mut tokens: Vec<String> = alphabet().iter().map(char::to_string).collect();
    let mut types = vec![1u8; tokens.len()];
    let merges = [
        ("H", "e"),
        ("l", "l"),
        ("He", "ll"),
        ("Hell", "o"),
        ("Ġ", "w"),
        ("o", "r"),
        ("Ġw", "or"),
        ("l", "d"),
        ("Ġwor", "ld"),
    ];
    for (left, right) in merges {
        tokens.push(format!("{left}{right}"));
        types.push(1);
    }
    for (special, kind) in [
        ("<|endoftext|>", 3u8),
        ("<|im_start|>", 3),
        ("<|im_end|>", 3),
        ("<think>", 4),
        ("</think>", 4),
    ] {
        tokens.push(special.to_owned());
        types.push(kind);
    }
    let vocab: serde_json::Map<String, serde_json::Value> = tokens
        .iter()
        .enumerate()
        .map(|(id, token)| (token.clone(), json!(id)))
        .collect();
    let merges: String = merges
        .iter()
        .map(|(left, right)| format!("{left} {right}\n"))
        .collect();
    let write = |name: &str, text: String| std::fs::write(dir.join(name), text).expect(name);
    write(
        "tokenizer.json",
        json!({ "model": "gpt2", "pre": "qwen4" }).to_string(),
    );
    write("vocab.json", serde_json::Value::Object(vocab).to_string());
    write("token_type.json", json!(types).to_string());
    write("merges.txt", merges);
    write("chat_template.jinja", template.to_owned());
}

/// The tokenizer in `dir` as a one-file Basalt model at `path`, whose
/// metadata names `protocol` as its chat's. Little endian: a 64 KiB header
/// — magic, version 2, the number of sections, then 128 bytes for each:
/// name, offset, size, sha256 — and the sections after it.
fn write_basalt(path: &Path, dir: &Path, protocol: &str) {
    let meta = json!({ "gguf_kv": { "tokenizer.chat_protocol": protocol } });
    let mut sections = vec![("meta".to_owned(), meta.to_string().into_bytes())];
    for name in [
        "merges.txt",
        "token_type.json",
        "tokenizer.json",
        "vocab.json",
    ] {
        let bytes = std::fs::read(dir.join(name)).expect(name);
        sections.push((format!("tokenizer/{name}"), bytes));
    }
    let mut file = vec![0u8; 64 << 10];
    file[..8].copy_from_slice(b"BASALTMF");
    file[8..12].copy_from_slice(&2u32.to_le_bytes());
    file[12..16].copy_from_slice(&5u32.to_le_bytes());
    for (n, (name, bytes)) in sections.iter().enumerate() {
        let at = 64 + n * 128;
        let offset = file.len() as u64;
        file[at..at + name.len()].copy_from_slice(name.as_bytes());
        file[at + 64..at + 72].copy_from_slice(&offset.to_le_bytes());
        file[at + 72..at + 80].copy_from_slice(&(bytes.len() as u64).to_le_bytes());
        file[at + 80..at + 112].copy_from_slice(&Sha256::digest(bytes));
        file.extend_from_slice(bytes);
    }
    std::fs::write(path, file).expect("a Basalt model");
}

/// One test's engine: a pack, a run configuration over the fake, and its
/// log of every line the fake read.
struct Rig {
    scratch: Scratch,
    tokenizer: Tokenizer,
    config: PathBuf,
    kind: Kind,
    log: PathBuf,
}

impl Rig {
    /// The fake in `mode`, answering "Hello world" and the end of the turn.
    fn new(name: &str, mode: &str) -> Rig {
        Rig::with(name, mode, "Hello world", BTreeMap::new())
    }

    fn with(name: &str, mode: &str, answer: &str, extra: BTreeMap<&str, serde_json::Value>) -> Rig {
        let scratch = Scratch::new(name);
        let tokenizer_dir = scratch.0.join("pack").join("tokenizer");
        write_tokenizer(&tokenizer_dir, QWEN4_TEMPLATE);
        let tokenizer = Tokenizer::load(&tokenizer_dir).expect("the test tokenizer");
        let answer: Vec<String> = tokenizer
            .encode(answer)
            .iter()
            .map(u32::to_string)
            .collect();
        let eos = tokenizer.special("<|im_end|>").expect("im_end");
        let log = scratch.0.join("fake.log");
        let mut config = json!({
            "exe": FAKE,
            "args": ["--pack", "pack"],
            "cwd": scratch.0,
            "env": {
                "FAKE_STRATA_MODE": mode,
                "FAKE_STRATA_ANSWER": answer.join(","),
                "FAKE_STRATA_EOS": eos.to_string(),
                "FAKE_STRATA_LOG": log,
            },
            "tokenizer": "pack/tokenizer",
            "model_name": "fake-model",
        });
        for (key, value) in extra {
            if let Some(env) = key.strip_prefix("env.") {
                config["env"][env] = value;
            } else {
                config[key] = value;
            }
        }
        let path = scratch.0.join("run.config.json");
        std::fs::write(&path, config.to_string()).expect("run configuration");
        Rig {
            scratch,
            tokenizer,
            config: path,
            kind: Kind::Strata,
            log,
        }
    }

    /// The fake as a Basalt engine: the model is one file in the directory
    /// the engine starts in, its chat's protocol `protocol`, and the run
    /// configuration names no tokenizer.
    fn basalt(name: &str, protocol: &str) -> Rig {
        let mut rig = Rig::with(
            name,
            "answer",
            "Hello world",
            BTreeMap::from([
                ("args", json!(["--model", "model.basalt", "--kv", "int8"])),
                ("tokenizer", serde_json::Value::Null),
            ]),
        );
        let pack = rig.scratch.0.join("pack");
        let model = rig.scratch.0.join("model.basalt");
        write_basalt(&model, &pack.join("tokenizer"), protocol);
        std::fs::remove_dir_all(pack).expect("no pack beside the model");
        rig.kind = Kind::Basalt;
        rig
    }

    fn engine(&self) -> StrataEngine {
        StrataEngine::new(StrataConfig {
            quit_wait: Duration::from_secs(5),
            ..StrataConfig::new(self.kind, "strata:fake", &self.config)
        })
    }

    /// Every line the fake read, in order.
    fn heard(&self) -> Vec<String> {
        std::fs::read_to_string(&self.log)
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    fn starts(&self) -> usize {
        self.heard()
            .iter()
            .filter(|line| line.starts_with("ARGV"))
            .count()
    }
}

fn request(params: SamplingParams) -> ChatRequest {
    ChatRequest {
        system: Some("Rewrite the text.".to_owned()),
        prompt: "The quick brown fox.".to_owned(),
        params,
    }
}

/// Whether a process by this id still exists. Linux reads `/proc`; elsewhere
/// the log's `QUIT` is what the tests can see.
fn alive(pid: u32) -> bool {
    cfg!(target_os = "linux") && Path::new(&format!("/proc/{pid}")).exists()
}

#[tokio::test]
async fn the_engine_starts_says_ready_and_streams_an_answer_token_by_token() {
    let rig = Rig::new("stream", "answer");
    let engine = rig.engine();
    let (told, progress) = flume::unbounded();
    engine.watch_loads(LoadSink::new(told, 3));
    assert_eq!(
        engine.process_id(),
        None,
        "nothing starts before it is asked"
    );
    engine.warmup().await.expect("started");
    assert!(engine.process_id().is_some());
    assert_eq!(
        progress.drain().collect::<Vec<_>>(),
        [(3, LoadProgress::Reading(0.0)), (3, LoadProgress::Ended)]
    );

    let (sink, streamed) = flume::unbounded();
    let done = engine
        .complete(
            request(SamplingParams::default()),
            sink,
            CancellationToken::new(),
        )
        .await
        .expect("an answer");
    assert_eq!(done.text, "Hello world");
    assert_eq!(done.finish, FinishReason::Stop);
    // Two tokens of text and the end of the turn, which is no text.
    assert_eq!(done.tokens_out, 3);
    assert_eq!(streamed.drain().collect::<Vec<_>>(), ["Hello", " world"]);
    assert!(engine.info().local);
    assert_eq!(engine.info().model_id, "strata:fake");

    // Started as `exe --serve args…`, once, and reused.
    assert_eq!(rig.heard()[0], "ARGV --serve --pack pack");
    engine
        .complete(
            request(SamplingParams::default()),
            flume::unbounded().0,
            CancellationToken::new(),
        )
        .await
        .expect("a second answer");
    assert_eq!(rig.starts(), 1);
}

#[tokio::test]
async fn the_request_line_carries_the_prompt_and_the_requests_sampling() {
    let rig = Rig::new("sampling", "answer");
    let engine = rig.engine();
    let params = SamplingParams {
        temperature: 0.7,
        top_p: 0.9,
        min_p: Some(0.05),
        seed: Some(41),
        max_tokens: Some(64),
    };
    engine
        .complete(
            request(params),
            flume::unbounded().0,
            CancellationToken::new(),
        )
        .await
        .expect("an answer");
    let gen = rig
        .heard()
        .into_iter()
        .find(|line| line.starts_with("GEN "))
        .expect("a GEN line");
    let (head, ids) = gen.rsplit_once(' ').expect("ids");
    assert_eq!(head, "GEN 64 temperature=0.7 top_p=0.9 min_p=0.05 seed=42");
    // The prompt is the template's conversation: its first token opens a
    // turn, its last two are the empty thought.
    let ids: Vec<u32> = ids
        .split(',')
        .map(|id| id.parse().expect("an id"))
        .collect();
    let t = &rig.tokenizer;
    assert_eq!(ids.first(), t.special("<|im_start|>").as_ref());
    assert_eq!(
        &ids[ids.len() - 2..],
        [
            t.special("<think>").unwrap(),
            t.special("</think>").unwrap()
        ]
    );
    assert_eq!(
        t.decode(&ids),
        "system\nReasoning effort is set to off.\nsystem\nRewrite the text.\n\
         user\nThe quick brown fox.\nassistant\n<think></think>",
        "the turns, their markers being no text"
    );
}

#[tokio::test]
async fn max_tokens_bounds_the_answer() {
    let rig = Rig::new("max", "answer");
    let engine = rig.engine();
    let done = engine
        .complete(
            request(SamplingParams {
                max_tokens: Some(1),
                ..SamplingParams::default()
            }),
            flume::unbounded().0,
            CancellationToken::new(),
        )
        .await
        .expect("an answer");
    assert_eq!(done.text, "Hello");
    assert_eq!(done.finish, FinishReason::Length);
    assert!(rig.heard().iter().any(|line| line.starts_with("GEN 1 ")));

    // No max: the rest of the window, which the fake says is 4096.
    engine
        .complete(
            request(SamplingParams::default()),
            flume::unbounded().0,
            CancellationToken::new(),
        )
        .await
        .expect("an answer");
    let gen = rig
        .heard()
        .into_iter()
        .filter(|l| l.starts_with("GEN "))
        .nth(1)
        .unwrap();
    let ids = gen.rsplit_once(' ').unwrap().1.split(',').count();
    assert!(gen.starts_with(&format!("GEN {} ", 4096 - ids)), "{gen}");
}

#[tokio::test]
async fn a_prompt_over_the_window_is_refused_before_it_is_sent() {
    let rig = Rig::with(
        "overflow",
        "answer",
        "Hello world",
        BTreeMap::from([("env.FAKE_STRATA_CONTEXT", json!("10"))]),
    );
    let engine = rig.engine();
    match engine
        .complete(
            request(SamplingParams::default()),
            flume::unbounded().0,
            CancellationToken::new(),
        )
        .await
    {
        Err(EngineError::ContextOverflow { used, limit: 10 }) => assert!(used > 10),
        other => panic!("an overflow, got {other:?}"),
    }
    assert!(!rig.heard().iter().any(|line| line.starts_with("GEN ")));
}

#[tokio::test]
async fn an_err_is_a_refusal_in_the_engines_words_and_the_next_request_is_its_own() {
    let rig = Rig::new("err", "err-once");
    let engine = rig.engine();
    let (sink, streamed) = flume::unbounded();
    match engine
        .complete(
            request(SamplingParams::default()),
            sink,
            CancellationToken::new(),
        )
        .await
    {
        Err(EngineError::Protocol(words)) => {
            assert!(
                words.contains("a token id is outside the vocabulary"),
                "{words}"
            );
        }
        other => panic!("a refusal, got {other:?}"),
    }
    assert!(streamed.is_empty());
    // The DONE the fake printed after its ERR is not taken for this one's.
    let done = engine
        .complete(
            request(SamplingParams::default()),
            flume::unbounded().0,
            CancellationToken::new(),
        )
        .await
        .expect("the next request answers");
    assert_eq!(done.text, "Hello world");
    assert_eq!(rig.starts(), 1, "an ERR leaves the engine running");
}

#[tokio::test]
async fn an_engine_that_dies_mid_answer_is_a_transport_failure_and_starts_again() {
    let rig = Rig::with("die", "die-mid", "Hello world Hello", BTreeMap::new());
    let engine = rig.engine();
    for _ in 0..2 {
        match engine
            .complete(
                request(SamplingParams::default()),
                flume::unbounded().0,
                CancellationToken::new(),
            )
            .await
        {
            Err(EngineError::Transport(detail)) => {
                assert!(detail.contains("during the answer"), "{detail}");
                assert!(detail.contains("a CUDA error (fake)"), "{detail}");
            }
            other => panic!("a transport failure, got {other:?}"),
        }
        assert_eq!(engine.process_id(), None);
    }
    assert_eq!(rig.starts(), 2, "the next request started the engine again");
}

#[tokio::test]
async fn a_cancel_stops_the_request_and_leaves_the_engine_in_step() {
    let rig = Rig::new("cancel", "slow");
    let engine = Arc::new(rig.engine());
    for round in 0..2 {
        let (sink, streamed) = flume::unbounded();
        let cancel = CancellationToken::new();
        let running = {
            let engine = Arc::clone(&engine);
            let cancel = cancel.clone();
            tokio::spawn(async move {
                engine
                    .complete(request(SamplingParams::default()), sink, cancel)
                    .await
            })
        };
        // A few tokens in, the cancel.
        streamed.recv_async().await.expect("a first token");
        streamed.recv_async().await.expect("a second token");
        let asked = Instant::now();
        cancel.cancel();
        let ended = running.await.expect("joined");
        assert!(matches!(ended, Err(EngineError::Cancelled)), "{ended:?}");
        assert!(asked.elapsed() < Duration::from_secs(2), "round {round}");
        let stops = rig.heard().iter().filter(|line| *line == "STOP").count();
        assert_eq!(stops, round + 1, "one STOP per cancelled request");
    }
    assert_eq!(rig.starts(), 1, "a cancel does not end the engine");
}

/// D880: a cancel that cannot end the request — an engine whose `READY`
/// does not say `stop`, or one that writes on after its `STOP` — ends the
/// engine instead, in bounded time, and the next request starts a new one.
#[tokio::test]
async fn a_cancel_the_engine_does_not_honour_ends_the_engine() {
    // An engine that cannot be told is ended at once, not after the wait a
    // STOP is given — which is long here, so waiting it out is red; one
    // that ignores its STOP is ended once the (short) wait has passed.
    for (mode, stop_wait, within) in [
        (
            "slow-no-stop",
            Duration::from_secs(30),
            Duration::from_secs(3),
        ),
        (
            "slow-ignore-stop",
            Duration::from_millis(500),
            Duration::from_secs(8),
        ),
    ] {
        let rig = Rig::new(mode, mode);
        let engine = Arc::new(StrataEngine::new(StrataConfig {
            quit_wait: Duration::from_secs(5),
            stop_wait,
            ..StrataConfig::new(rig.kind, "strata:fake", &rig.config)
        }));
        let (sink, streamed) = flume::unbounded();
        let cancel = CancellationToken::new();
        let running = {
            let engine = Arc::clone(&engine);
            let cancel = cancel.clone();
            tokio::spawn(async move {
                engine
                    .complete(request(SamplingParams::default()), sink, cancel)
                    .await
            })
        };
        streamed.recv_async().await.expect("a first token");
        let pid = engine.process_id().expect("a process");
        let asked = Instant::now();
        cancel.cancel();
        let ended = running.await.expect("joined");
        assert!(
            matches!(ended, Err(EngineError::Cancelled)),
            "{mode}: {ended:?}"
        );
        assert!(asked.elapsed() < within, "{mode}: {:?}", asked.elapsed());
        assert!(!alive(pid), "{mode}: the engine was left writing");
        assert_eq!(engine.process_id(), None, "{mode}");
    }
}

#[tokio::test]
async fn unload_ends_the_process_and_the_next_request_starts_it() {
    let rig = Rig::new("unload", "answer");
    let engine = rig.engine();
    engine.warmup().await.expect("started");
    let pid = engine.process_id().expect("a process");
    engine.unload().await;
    assert_eq!(engine.process_id(), None);
    assert!(!alive(pid), "the process is gone");
    assert!(rig.heard().iter().any(|line| line == "QUIT"));
    let done = engine
        .complete(
            request(SamplingParams::default()),
            flume::unbounded().0,
            CancellationToken::new(),
        )
        .await
        .expect("an answer");
    assert_eq!(done.text, "Hello world");
    assert_eq!(rig.starts(), 2);
}

#[tokio::test]
async fn dropping_the_engine_leaves_no_process() {
    let rig = Rig::new("drop", "answer");
    let engine = rig.engine();
    engine.warmup().await.expect("started");
    let pid = engine.process_id().expect("a process");
    drop(engine);
    assert!(!alive(pid), "the process outlived its engine");
    assert!(rig.heard().iter().any(|line| line == "QUIT"));
}

#[tokio::test]
async fn an_engine_that_ignores_quit_is_killed_and_reaped() {
    let rig = Rig::new("stubborn", "ignore-quit");
    let engine = StrataEngine::new(StrataConfig {
        quit_wait: Duration::from_millis(300),
        ..StrataConfig::new(rig.kind, "strata:fake", &rig.config)
    });
    engine.warmup().await.expect("started");
    let pid = engine.process_id().expect("a process");
    let asked = Instant::now();
    drop(engine);
    assert!(asked.elapsed() < Duration::from_secs(5));
    assert!(!alive(pid), "a process that ignored QUIT was left running");
}

#[tokio::test]
async fn an_engine_shut_down_while_another_holds_it_stops_for_good() {
    let rig = Rig::new("shutdown", "answer");
    let engine: Arc<dyn RewriteEngine> = Arc::new(rig.engine());
    engine.warmup().await.expect("started");
    let job = Arc::clone(&engine);
    engine.shut_down();
    drop(engine);
    assert!(rig.heard().iter().any(|line| line == "QUIT"));
    for refused in [
        job.warmup().await.map(|()| None),
        job.complete(
            request(SamplingParams::default()),
            flume::unbounded().0,
            CancellationToken::new(),
        )
        .await
        .map(Some),
    ] {
        assert!(
            matches!(refused, Err(EngineError::Unavailable(Unavailable::Stopped))),
            "{refused:?}"
        );
    }
    assert_eq!(rig.starts(), 1, "nothing started again after the shut-down");
}

#[tokio::test]
async fn an_engine_that_ends_before_ready_is_refused_with_its_last_words() {
    let rig = Rig::new("dies-at-start", "die-at-start");
    let engine = rig.engine();
    match engine.warmup().await {
        Err(EngineError::Unavailable(Unavailable::LoadFailed { detail })) => {
            assert!(detail.contains("ended before it was ready"), "{detail}");
            assert!(
                detail.contains("out of memory on card 0 (fake)"),
                "{detail}"
            );
        }
        other => panic!("a refusal, got {other:?}"),
    }
    assert_eq!(engine.process_id(), None);
}

#[tokio::test]
async fn an_engine_silent_past_its_ready_wait_is_ended_and_refused() {
    let rig = Rig::with(
        "silent",
        "silent-start",
        "Hello",
        BTreeMap::from([("engine_ready_s", json!(0.5))]),
    );
    let engine = rig.engine();
    let asked = Instant::now();
    match engine.warmup().await {
        Err(EngineError::Unavailable(Unavailable::LoadFailed { detail })) => {
            assert!(detail.contains("said nothing"), "{detail}");
        }
        other => panic!("a refusal, got {other:?}"),
    }
    assert!(asked.elapsed() < Duration::from_secs(10));
    assert_eq!(engine.process_id(), None);
}

#[tokio::test]
async fn what_cannot_run_is_refused_before_a_process_starts() {
    // No run configuration.
    let missing = StrataEngine::new(StrataConfig::new(
        Kind::Strata,
        "strata:x",
        "/nonexistent/run.json",
    ));
    assert!(matches!(
        missing.warmup().await,
        Err(EngineError::Unavailable(Unavailable::NoSuchFile { .. }))
    ));

    // No engine program. An absolute path on every platform: on Windows
    // `/nonexistent/strata` has no drive, so it is not absolute there and
    // resolves against the run configuration's drive.
    let absent = std::env::temp_dir()
        .join(format!("wipemark-no-strata-{}", std::process::id()))
        .join("strata");
    assert!(!absent.exists());
    let rig = Rig::with(
        "no-exe",
        "answer",
        "Hello",
        BTreeMap::from([("exe", json!(absent.to_str().unwrap()))]),
    );
    match rig.engine().warmup().await {
        Err(EngineError::Unavailable(Unavailable::NoSuchFile { path })) => {
            assert_eq!(path, absent);
        }
        other => panic!("a missing program, got {other:?}"),
    }

    // A chat template this build does not write: refused by name, and the
    // engine never started.
    let rig = Rig::new("template", "answer");
    std::fs::write(
        rig.scratch.0.join("pack/tokenizer/chat_template.jinja"),
        "{{ '<|im_start|>' + message.role }}<|im_end|>",
    )
    .unwrap();
    assert!(matches!(
        rig.engine().warmup().await,
        Err(EngineError::Unavailable(Unavailable::ChatFormat(
            ChatRefusal::Unrecognised
        )))
    ));
    assert_eq!(rig.starts(), 0);
}

/// D886, D887: a Basalt model carries its tokenizer and names its chat
/// format, so nothing else is needed — the same prompt reaches the engine —
/// and the engine is named for what it is.
#[tokio::test]
async fn a_basalt_engine_is_spoken_to_from_its_model_file_alone() {
    let rig = Rig::basalt("basalt", "qwen4");
    // Named as its callers name it: after the model the file names.
    let served = served_by(&rig.config);
    assert_eq!(served.kind, Some(Kind::Basalt));
    let model_id = model_id_of(&rig.config, Kind::Basalt, served.model_name.as_deref());
    assert_eq!(model_id, "basalt:fake-model");
    let engine = StrataEngine::new(StrataConfig {
        quit_wait: Duration::from_secs(5),
        ..StrataConfig::new(Kind::Basalt, model_id, &rig.config)
    });
    let done = engine
        .complete(
            request(SamplingParams::default()),
            flume::unbounded().0,
            CancellationToken::new(),
        )
        .await
        .expect("an answer");
    assert_eq!(done.text, "Hello world");
    assert_eq!(engine.info().model_id, "basalt:fake-model");
    let heard = rig.heard();
    assert_eq!(heard[0], "ARGV --serve --model model.basalt --kv int8");

    let pack = Rig::new("basalt-beside", "answer");
    pack.engine()
        .complete(
            request(SamplingParams::default()),
            flume::unbounded().0,
            CancellationToken::new(),
        )
        .await
        .expect("an answer");
    let asked = |heard: Vec<String>| heard.into_iter().find(|line| line.starts_with("GEN "));
    assert!(asked(heard.clone()).is_some());
    assert_eq!(asked(heard), asked(pack.heard()), "the prompt, id for id");
}

#[tokio::test]
async fn a_basalt_model_that_cannot_be_spoken_to_is_refused_before_a_process_starts() {
    // A chat this build does not write.
    let rig = Rig::basalt("basalt-protocol", "hy4");
    assert!(matches!(
        rig.engine().warmup().await,
        Err(EngineError::Unavailable(Unavailable::ChatFormat(
            ChatRefusal::Unrecognised
        )))
    ));
    assert_eq!(rig.starts(), 0);

    // A file that is no Basalt model, and then no file.
    let model = rig.scratch.0.join("model.basalt");
    std::fs::write(&model, b"GGUF").unwrap();
    match rig.engine().warmup().await {
        Err(EngineError::Unavailable(Unavailable::LoadFailed { detail })) => {
            assert!(detail.contains("model.basalt is not a Basalt"), "{detail}");
        }
        other => panic!("no Basalt model, got {other:?}"),
    }
    std::fs::remove_file(&model).unwrap();
    match rig.engine().warmup().await {
        Err(EngineError::Unavailable(Unavailable::NoSuchFile { path })) => {
            assert_eq!(path, model);
        }
        other => panic!("no model file, got {other:?}"),
    }
    assert_eq!(rig.starts(), 0);
}

/// D888: the engine asked for is the engine started. A run configuration
/// that became the other one's since it was named starts nothing.
#[tokio::test]
async fn a_configuration_of_the_other_engine_starts_nothing() {
    for (mut rig, asked, starts) in [
        (Rig::new("asked-basalt", "answer"), Kind::Basalt, "Strata"),
        (Rig::basalt("asked-strata", "qwen4"), Kind::Strata, "Basalt"),
    ] {
        rig.kind = asked;
        match rig.engine().warmup().await {
            Err(EngineError::Unavailable(Unavailable::LoadFailed { detail })) => {
                assert!(
                    detail.contains(&format!("starts a {starts} one")),
                    "{detail}"
                );
                assert!(detail.contains(asked.title()), "{detail}");
            }
            other => panic!("the other engine's configuration, got {other:?}"),
        }
        assert_eq!(rig.starts(), 0);
    }
}

/// The tokenizer against ids Strata's own tokenizer gave for the same text
/// over Qwen4-35B-A3B's pack (`tests/fixtures/strata-qwen4-ids.json`), and
/// the Wipemark prompt against the ids its server sends. Needs the pack's
/// `tokenizer/` — `WIPEMARK_TEST_STRATA_TOKENIZER=<dir>` — and skips without
/// it.
#[test]
#[ignore = "needs a Strata pack's tokenizer: WIPEMARK_TEST_STRATA_TOKENIZER=<dir>"]
fn the_tokenizer_matches_stratas_own_over_a_real_pack() {
    let Some(dir) = std::env::var_os("WIPEMARK_TEST_STRATA_TOKENIZER") else {
        eprintln!("WIPEMARK_TEST_STRATA_TOKENIZER is not set; skipped");
        return;
    };
    let tokenizer = Tokenizer::load(Path::new(&dir)).expect("the pack's tokenizer");
    let template = std::fs::read_to_string(Path::new(&dir).join("chat_template.jinja")).ok();
    let family = Family::of(template.as_deref()).expect("a template this build writes");
    matches_the_fixture(&tokenizer, family);
}

/// The same ids out of a real Basalt model file: its tokenizer's files are
/// not Strata's byte for byte, and its ids are. Needs Qwen4-35B-A3B's
/// `.basalt` — `WIPEMARK_TEST_BASALT_MODEL=<file>` — and skips without it.
#[test]
#[ignore = "needs a Basalt model file: WIPEMARK_TEST_BASALT_MODEL=<file>"]
fn the_tokenizer_of_a_real_basalt_model_gives_the_same_ids() {
    let Some(path) = std::env::var_os("WIPEMARK_TEST_BASALT_MODEL") else {
        eprintln!("WIPEMARK_TEST_BASALT_MODEL is not set; skipped");
        return;
    };
    let model = basalt::read(Path::new(&path)).expect("the model file");
    assert_eq!(model.protocol.as_deref(), Some("qwen4"));
    let family = Family::of_protocol(model.protocol.as_deref(), model.template.as_deref())
        .expect("a chat this build writes");
    matches_the_fixture(&model.tokenizer, family);
}

/// Every text and the whole prompt of `tests/fixtures/strata-qwen4-ids.json`.
fn matches_the_fixture(tokenizer: &Tokenizer, family: Family) {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/strata-qwen4-ids.json")).expect("the fixture");
    let ids = |value: &serde_json::Value| -> Vec<u32> {
        value
            .as_array()
            .expect("ids")
            .iter()
            .map(|id| u32::try_from(id.as_u64().expect("an id")).expect("an id"))
            .collect()
    };
    for case in fixture["texts"].as_array().expect("texts") {
        let text = case[0].as_str().expect("a text");
        assert_eq!(tokenizer.encode(text), ids(&case[1]), "{text:?}");
        assert_eq!(tokenizer.decode(&ids(&case[1])), text);
    }
    let prompt = &fixture["prompt"];
    let mut encoded = Vec::new();
    for piece in family.render(prompt["system"].as_str(), prompt["user"].as_str().unwrap()) {
        match piece {
            Piece::Special(marker) => {
                encoded.push(tokenizer.special(marker).expect(marker));
            }
            Piece::Text(text) => {
                encoded.extend(tokenizer.encode(&text));
            }
        }
    }
    assert_eq!(encoded, ids(&prompt["ids"]));
}
