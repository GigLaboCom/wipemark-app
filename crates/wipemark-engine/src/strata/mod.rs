//! `StrataEngine` — a model on this machine served by a Strata engine
//! process, spoken to over its line protocol (`strata --serve`) on standard
//! input and output. No Python server and no HTTP in between (D875).
//!
//! Strata is a C++/CUDA engine for mixture-of-experts models (MIT). A model
//! is a *pack* prepared once with Strata's own tools, plus its GGUF files;
//! how to start the engine over it is a **run configuration**, the JSON
//! Strata's own launcher writes:
//!
//! ```json
//! { "exe": "…/strata", "args": ["--pack", "…", "--native", "…", "…"],
//!   "cwd": "…", "env": { "KEY": "value" }, "tokenizer": "…/pack/tokenizer" }
//! ```
//!
//! **Basalt** (MIT), grown from Strata's code, speaks the same protocol and
//! is started the same way. Its model is one `.basalt` file that carries its
//! own tokenizer and names its chat format ([`basalt`]), so its run
//! configuration needs no `"tokenizer"`: the file `--model` names is read
//! (D886, D887).
//!
//! ```json
//! { "exe": "…/basalt", "args": ["--model", "….basalt", "--kv", "int8"],
//!   "env": { "LD_LIBRARY_PATH": "…/cuda/lib" }, "model_name": "Qwen4-35B-A3B" }
//! ```
//!
//! Wipemark takes that file as given ([`RunConfig`]): it starts
//! `exe --serve args…` in `cwd` with `env` added to its own environment,
//! renders the conversation ([`chat`]) and tokenizes it ([`tokenizer`])
//! from the pack's `tokenizer/`, writes `GEN`, and reads the answer back
//! token by token ([`protocol`]). Preparing a pack, the launcher's derived
//! settings (which cards, thread caps) and the drafters' choice are not
//! Wipemark's: they are arguments and variables in the file.
//!
//! # One process, one worker
//!
//! The engine process belongs to one worker thread, as a GGUF belongs to
//! `LocalEngine`'s: every call is a job sent to it over a `flume` channel,
//! answered on another, one at a time, so the engine can be awaited from
//! GPUI's executor or from tokio alike and nothing here blocks the thread
//! that draws a window. The process is started by the first
//! [`RewriteEngine::warmup`] or request — the "load" — and ended by
//! [`RewriteEngine::unload`]: when is the application's keep policy, as for
//! the local model.
//!
//! # Refused rather than faked
//!
//! A run configuration that is not there or does not read, an engine
//! program that is not there, a tokenizer this build does not read, a chat
//! template it does not write, an engine that ends before it says `READY`
//! or says nothing for longer than its configuration allows — each is
//! [`EngineError::Unavailable`] before a token is generated, never an
//! empty [`Completion`]. An `ERR` from the engine is
//! [`EngineError::Protocol`] with its words; an engine that dies in the
//! middle of an answer is [`EngineError::Transport`], and the next request
//! starts it again.
//!
//! # No process is left behind (D880)
//!
//! Unload, [`RewriteEngine::shut_down`] and dropping the engine each end the
//! process the same way and **wait** for it: `STOP` (a request still
//! running ends at its next step), `QUIT`, standard input closed, then
//! [`StrataConfig::quit_wait`] for it to free its memory and exit, then a
//! kill — and the process is reaped before the call returns. An engine that
//! loses its parent sees its standard input close and ends itself.
//!
//! Nothing here logs a prompt, a completion or the engine's own output —
//! lengths, timings and, when a start fails, the last lines it wrote on
//! standard error, which are about loading.

pub mod basalt;
pub mod chat;
pub mod protocol;
pub mod tokenizer;

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use tokio_util::sync::CancellationToken;
use wipemark_core::Vendor;

use self::chat::{Family, Piece};
use self::protocol::{gen_line, Finish, Line};
use self::tokenizer::{Detokenizer, Tokenizer};
use crate::{
    ChatRequest, Completion, EngineError, EngineInfo, FinishReason, LoadProgress, LoadSink,
    RewriteEngine, TokenSink, Unavailable,
};

/// How long an ended engine is given to free its memory and exit after
/// `QUIT` before it is killed — Strata's own launcher waits as long.
pub const QUIT_WAIT: Duration = Duration::from_secs(20);

/// How long a start may go without a sign of life — a line on either of the
/// engine's outputs — before it is ended, when the run configuration does
/// not say (`engine_ready_s`; 0 there is no limit). Strata's own default.
pub const READY_WAIT: Duration = Duration::from_secs(900);

/// How long a request may run on after its `STOP` before the engine is
/// ended rather than waited for, when the configuration does not say: an
/// engine that honours `STOP` ends at its next step, and one that lost step
/// or ignores it would otherwise write until `max_new` — and the next
/// request must not read this one's lines.
pub const STOP_WAIT: Duration = Duration::from_secs(30);

/// How long a request that ended on `ERR` waits for a `DONE` the engine may
/// print after it, so the next request does not take it for its own.
const TRAILING_DONE_WAIT: Duration = Duration::from_millis(300);

/// How often the worker looks at the cancel and stop flags while it waits
/// for a line.
const POLL: Duration = Duration::from_millis(20);

/// How many lines of the engine's standard error are kept, for the detail
/// of a start that failed.
const TAIL_LINES: usize = 8;

/// Which of the two engines (D887, D888). Both speak one line protocol and
/// are run by the same code; each is chosen and set up on its own, and they
/// differ in the model they read and in what they are called.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Strata, over a pack and its GGUF files.
    Strata,
    /// Basalt, over a `.basalt` model file.
    Basalt,
}

impl Kind {
    /// What a report's model id begins with, and the stored value that
    /// chooses it.
    pub fn id(self) -> &'static str {
        match self {
            Kind::Strata => "strata",
            Kind::Basalt => "basalt",
        }
    }

    /// Its name: a product's, so one in every language.
    pub fn title(self) -> &'static str {
        match self {
            Kind::Strata => "Strata",
            Kind::Basalt => "Basalt",
        }
    }
}

/// What a run configuration says it serves, read before anything starts.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Served {
    /// The engine it starts, told by its model; `None` when the file does
    /// not read — unknown, not a mismatch.
    pub kind: Option<Kind>,
    /// Its `model_name`, trimmed and not empty; `None` is unknown.
    pub model_name: Option<String>,
}

/// What a [`StrataEngine`] starts, and how.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StrataConfig {
    /// The engine asked for. A run configuration that starts the other one
    /// is refused before anything starts (D888).
    pub kind: Kind,
    /// What a report names: [`EngineInfo::model_id`].
    pub model_id: String,
    /// The run configuration, read when the engine starts — not before, so
    /// building an engine reads nothing.
    pub run_config: PathBuf,
    /// How long an ended engine is given after `QUIT` before it is killed.
    pub quit_wait: Duration,
    /// How long a request may run on after its `STOP` before the engine is
    /// ended.
    pub stop_wait: Duration,
}

impl StrataConfig {
    /// The engine of `kind` started from `run_config`, named `model_id`
    /// ([`model_id_of`] over what [`served_by`] read), given [`QUIT_WAIT`]
    /// to exit.
    pub fn new(
        kind: Kind,
        model_id: impl Into<String>,
        run_config: impl Into<PathBuf>,
    ) -> StrataConfig {
        StrataConfig {
            kind,
            model_id: model_id.into(),
            run_config: run_config.into(),
            quit_wait: QUIT_WAIT,
            stop_wait: STOP_WAIT,
        }
    }
}

/// What a report names an engine of `kind` started from `run_config` serving
/// `model_name` (D878, D887): the engine and the model, as an endpoint is
/// named by the model it is asked for — `strata:Qwen4-35B-A3B`,
/// `basalt:Qwen4-35B-A3B`. With no name (the file names none, or did not
/// read) it is the file's name up to its first dot: `qwen4.run.json` is
/// `strata:qwen4`.
pub fn model_id_of(run_config: &Path, kind: Kind, model_name: Option<&str>) -> String {
    let kind = kind.id();
    if let Some(model) = model_name.map(str::trim).filter(|name| !name.is_empty()) {
        return format!("{kind}:{model}");
    }
    let name = run_config
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let stem = name.split('.').next().unwrap_or_default();
    format!("{kind}:{stem}")
}

/// The engine the run configuration starts and its `model_name`, as far as
/// the file reads. Of one that does not, nothing is known: its faults are the
/// engine's to say when it starts. Reads a few hundred bytes on the caller's
/// thread: the application calls it with its rows at launch, the command
/// line when it builds the engine.
pub fn served_by(run_config: &Path) -> Served {
    let Some(value) = std::fs::read_to_string(run_config)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .filter(serde_json::Value::is_object)
    else {
        return Served::default();
    };
    let text = |name: &str| value.get(name).and_then(serde_json::Value::as_str);
    let args: Vec<&str> = value
        .get("args")
        .and_then(serde_json::Value::as_array)
        .map(|args| args.iter().map(|a| a.as_str().unwrap_or("")).collect())
        .unwrap_or_default();
    Served {
        kind: Some(kind_of(&args, text("tokenizer"))),
        model_name: text("model_name")
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_owned),
    }
}

/// Whether `path` is named as a Basalt model file. No other engine reads
/// one, so the name of the model tells the engine, whatever its program is
/// called.
fn is_basalt_model(path: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("basalt"))
}

/// The Basalt model file the arguments name: the value after the last
/// `--model`.
fn basalt_model<S: AsRef<str>>(args: &[S]) -> Option<&str> {
    args.windows(2)
        .rev()
        .find(|pair| pair[0].as_ref() == "--model")
        .map(|pair| pair[1].as_ref())
        .filter(|model| is_basalt_model(model))
}

fn kind_of<S: AsRef<str>>(args: &[S], tokenizer: Option<&str>) -> Kind {
    if basalt_model(args).is_some() || tokenizer.is_some_and(is_basalt_model) {
        Kind::Basalt
    } else {
        Kind::Strata
    }
}

/// A run configuration, as far as Wipemark reads it.
///
/// A relative `exe` that names a directory, a relative `cwd` and a relative
/// `tokenizer` are read against the file's own directory; a bare program
/// name is looked for on `PATH`. Every other key of Strata's configuration
/// is the launcher's and is read past.
#[derive(Debug, Clone, PartialEq)]
pub struct RunConfig {
    pub kind: Kind,
    pub exe: PathBuf,
    pub args: Vec<String>,
    pub cwd: Option<PathBuf>,
    /// Added to Wipemark's own environment, in the file's order.
    pub env: Vec<(String, String)>,
    /// Where the tokenizer and the chat format are read from: a pack's
    /// `tokenizer/`, or a Basalt model file — which is what `--model` names
    /// when the configuration has no `"tokenizer"` (D886).
    pub tokenizer: PathBuf,
    /// `engine_ready_s`: how long a start may go without a sign of life.
    /// `None` is no limit (0 in the file); absent is [`READY_WAIT`].
    pub ready: Option<Duration>,
    /// `model_name`, when the file has one — for a log line; the engine's
    /// name is made from it before the file is read here ([`model_name_of`]).
    pub model_name: Option<String>,
}

impl RunConfig {
    /// Read the run configuration at `path`.
    ///
    /// # Errors
    /// [`Unavailable::NoSuchFile`] when there is no file;
    /// [`Unavailable::LoadFailed`] naming the fault when it does not read.
    pub fn read(path: &Path) -> Result<RunConfig, EngineError> {
        let text = std::fs::read_to_string(path).map_err(|e| {
            EngineError::Unavailable(if e.kind() == std::io::ErrorKind::NotFound {
                Unavailable::NoSuchFile {
                    path: path.to_owned(),
                }
            } else {
                Unavailable::LoadFailed {
                    detail: format!("the Strata run configuration could not be read: {e}"),
                }
            })
        })?;
        let dir = path.parent().unwrap_or_else(|| Path::new(""));
        RunConfig::parse(&text, dir).map_err(|why| {
            EngineError::Unavailable(Unavailable::LoadFailed {
                detail: format!("the Strata run configuration does not read: {why}"),
            })
        })
    }

    /// The run configuration in `text`, its relative paths read against
    /// `dir`.
    ///
    /// # Errors
    /// What is wrong with it, in a few words.
    pub fn parse(text: &str, dir: &Path) -> Result<RunConfig, String> {
        let value: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let field = |name: &str| value.get(name).filter(|v| !v.is_null());
        let string = |name: &str| -> Result<Option<String>, String> {
            match field(name) {
                None => Ok(None),
                Some(serde_json::Value::String(s)) if !s.trim().is_empty() => Ok(Some(s.clone())),
                Some(_) => Err(format!("\"{name}\" is not a non-empty string")),
            }
        };
        let against = |path: String| {
            let path = PathBuf::from(path);
            if path.is_absolute() {
                path
            } else {
                dir.join(path)
            }
        };
        let exe = string("exe")?.ok_or("there is no \"exe\"")?;
        let exe = if Path::new(&exe).components().count() > 1 || Path::new(&exe).is_absolute() {
            against(exe)
        } else {
            PathBuf::from(exe)
        };
        let args = match field("args") {
            None => Vec::new(),
            Some(serde_json::Value::Array(args)) => args
                .iter()
                .map(|arg| match arg {
                    serde_json::Value::String(s) => Ok(s.clone()),
                    serde_json::Value::Number(n) => Ok(n.to_string()),
                    _ => Err("an argument in \"args\" is not a string".to_owned()),
                })
                .collect::<Result<_, _>>()?,
            Some(_) => return Err("\"args\" is not a list".to_owned()),
        };
        let env = match field("env") {
            None => Vec::new(),
            Some(serde_json::Value::Object(env)) => env
                .iter()
                .map(|(key, value)| match value {
                    serde_json::Value::String(s) => Ok((key.clone(), s.clone())),
                    serde_json::Value::Number(n) => Ok((key.clone(), n.to_string())),
                    _ => Err(format!("\"env\".{key} is not a string or a number")),
                })
                .collect::<Result<_, _>>()?,
            Some(_) => return Err("\"env\" is not an object".to_owned()),
        };
        let cwd = string("cwd")?.map(against);
        let tokenizer = string("tokenizer")?;
        let kind = kind_of(&args, tokenizer.as_deref());
        let tokenizer = match (tokenizer, basalt_model(&args)) {
            (Some(tokenizer), _) => against(tokenizer),
            // An argument is the engine's to read, against the directory it
            // is started in.
            (None, Some(model)) => cwd
                .as_deref()
                .map_or_else(|| PathBuf::from(model), |cwd| cwd.join(model)),
            (None, None) => return Err("there is no \"tokenizer\"".to_owned()),
        };
        let ready = match field("engine_ready_s") {
            None => Some(READY_WAIT),
            Some(seconds) => {
                let seconds = seconds
                    .as_f64()
                    .filter(|s| s.is_finite() && *s >= 0.0)
                    .ok_or("\"engine_ready_s\" is not a number of seconds")?;
                (seconds > 0.0).then(|| Duration::from_secs_f64(seconds))
            }
        };
        Ok(RunConfig {
            kind,
            exe,
            args,
            cwd,
            env,
            tokenizer,
            ready,
            model_name: string("model_name")?,
        })
    }
}

/// Where the worker tells how a start is going — set by
/// [`RewriteEngine::watch_loads`].
type Loads = Arc<Mutex<Option<LoadSink>>>;

/// One job for the worker.
enum Job {
    Warmup {
        reply: flume::Sender<Result<(), EngineError>>,
    },
    Complete {
        req: ChatRequest,
        sink: TokenSink,
        cancel: Arc<AtomicBool>,
        started: Arc<AtomicBool>,
        reply: flume::Sender<Result<Completion, EngineError>>,
    },
    Unload {
        reply: flume::Sender<()>,
    },
}

/// [`RewriteEngine`] over a Strata engine process on this machine.
#[derive(Debug)]
pub struct StrataEngine {
    info: EngineInfo,
    /// `None` only inside `Drop`, which closes the channel by taking it.
    jobs: Option<flume::Sender<Job>>,
    /// Set by `shut_down` and `Drop`: the worker stops what it is doing,
    /// ends the process and starts none again.
    stop: Arc<AtomicBool>,
    /// Joined by `Drop`, so the process is ended before the engine is gone.
    worker: Option<std::thread::JoinHandle<()>>,
    loads: Loads,
    /// The engine process's id while one runs.
    pid: Arc<Mutex<Option<u32>>>,
}

impl StrataEngine {
    /// Spawn the worker. Starts nothing: the first warmup or request does.
    pub fn new(config: StrataConfig) -> StrataEngine {
        let info = EngineInfo {
            vendor: Vendor::OpenLlm,
            model_id: config.model_id.clone(),
            local: true,
            // The engine's window is known once it says READY, and a
            // report's identity cannot wait for that: unknown, never a
            // guess.
            ctx_len: None,
            draft: None,
        };
        let (jobs, inbox) = flume::unbounded::<Job>();
        let stop = Arc::new(AtomicBool::new(false));
        let loads: Loads = Arc::default();
        let pid: Arc<Mutex<Option<u32>>> = Arc::default();
        let worker = Worker {
            config,
            running: None,
            stop: Arc::clone(&stop),
            loads: Arc::clone(&loads),
            pid: Arc::clone(&pid),
        };
        let spawned = std::thread::Builder::new()
            .name("wipemark-strata".to_owned())
            .spawn(move || worker.run(&inbox));
        let worker = match spawned {
            Ok(worker) => Some(worker),
            Err(e) => {
                tracing::error!(error = %e, "the Strata engine's worker thread could not start");
                None
            }
        };
        StrataEngine {
            info,
            jobs: Some(jobs),
            stop,
            worker,
            loads,
            pid,
        }
    }

    /// The engine process's id while one runs, `None` otherwise — for a log
    /// line, or a test that looks for it after the engine is gone.
    pub fn process_id(&self) -> Option<u32> {
        *self.pid.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn send(&self, job: Job) -> Result<(), EngineError> {
        match &self.jobs {
            Some(jobs) => jobs.send(job).map_err(|_| stopped()),
            None => Err(stopped()),
        }
    }

    fn on_worker(&self) -> bool {
        self.worker
            .as_ref()
            .is_some_and(|worker| worker.thread().id() == std::thread::current().id())
    }
}

impl Drop for StrataEngine {
    /// Stop the worker and wait for it: the process is ended and reaped
    /// before this returns.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        self.jobs = None;
        let Some(worker) = self.worker.take() else {
            return;
        };
        if worker.thread().id() == std::thread::current().id() {
            return;
        }
        if worker.join().is_err() {
            tracing::error!("the Strata engine's worker panicked");
        }
    }
}

fn stopped() -> EngineError {
    EngineError::Unavailable(Unavailable::Stopped)
}

fn load_failed(detail: impl Into<String>) -> EngineError {
    EngineError::Unavailable(Unavailable::LoadFailed {
        detail: detail.into(),
    })
}

#[async_trait]
impl RewriteEngine for StrataEngine {
    fn info(&self) -> EngineInfo {
        self.info.clone()
    }

    /// Hand the request to the worker and wait for it.
    ///
    /// Cancellation as `LocalEngine`'s: the job's flag is set — the worker
    /// sends `STOP` and reads the request to its `DONE` — and, if the worker
    /// had taken the job up, its answer is still awaited, so the next
    /// request never meets this one's lines. A job still queued is
    /// answered without being sent.
    async fn complete(
        &self,
        req: ChatRequest,
        sink: TokenSink,
        cancel: CancellationToken,
    ) -> Result<Completion, EngineError> {
        let flag = Arc::new(AtomicBool::new(false));
        let started = Arc::new(AtomicBool::new(false));
        let (reply, answer) = flume::bounded(1);
        self.send(Job::Complete {
            req,
            sink,
            cancel: Arc::clone(&flag),
            started: Arc::clone(&started),
            reply,
        })?;
        match cancel.run_until_cancelled(answer.recv_async()).await {
            Some(Ok(result)) => result,
            Some(Err(_)) => Err(stopped()),
            None => {
                flag.store(true, Ordering::SeqCst);
                if started.load(Ordering::SeqCst) {
                    let _ = answer.recv_async().await;
                }
                Err(EngineError::Cancelled)
            }
        }
    }

    /// Start the engine and wait for its `READY`.
    async fn warmup(&self) -> Result<(), EngineError> {
        let (reply, answer) = flume::bounded(1);
        self.send(Job::Warmup { reply })?;
        answer.recv_async().await.map_err(|_| stopped())?
    }

    /// End the process; the next request starts it again.
    async fn unload(&self) {
        let (reply, answer) = flume::bounded(1);
        if self.send(Job::Unload { reply }).is_ok() {
            let _ = answer.recv_async().await;
        }
    }

    fn watch_loads(&self, sink: LoadSink) {
        *self.loads.lock().unwrap_or_else(PoisonError::into_inner) = Some(sink);
    }

    /// Stop for good: a request in flight is stopped, the process ended and
    /// reaped before this returns, and nothing starts again (D743).
    fn shut_down(&self) {
        self.stop.store(true, Ordering::SeqCst);
        if self.on_worker() {
            return;
        }
        let (reply, answer) = flume::bounded(1);
        if self.send(Job::Unload { reply }).is_ok() {
            let _ = answer.recv();
        }
        tracing::info!(model = %self.info.model_id, "the Strata engine is shut down");
    }
}

/// The engine process while it runs, and what is known of it.
struct Running {
    kind: Kind,
    child: Child,
    /// `None` once closed.
    stdin: Option<ChildStdin>,
    /// The engine's standard output, a line at a time; disconnected when it
    /// closes.
    lines: flume::Receiver<String>,
    /// The last lines of its standard error.
    tail: Arc<Mutex<VecDeque<String>>>,
    /// Set when its standard error has closed: the tail is whole.
    err_closed: Arc<AtomicBool>,
    /// Milliseconds since `born` of its last line on either output.
    heard: Arc<AtomicU64>,
    born: Instant,
    /// Its window, from `READY`.
    context: u32,
    /// It honours `STOP` mid-request.
    can_stop: bool,
    tokenizer: Tokenizer,
    family: Family,
    quit_wait: Duration,
    stop_wait: Duration,
    /// Reaped: nothing is left to end.
    reaped: Option<ExitStatus>,
}

impl Running {
    /// Write one line; `false` when the pipe is gone.
    fn write(&mut self, line: &str) -> bool {
        let Some(stdin) = self.stdin.as_mut() else {
            return false;
        };
        stdin
            .write_all(line.as_bytes())
            .and_then(|()| stdin.flush())
            .is_ok()
    }

    fn since_heard(&self) -> Duration {
        let heard = Duration::from_millis(self.heard.load(Ordering::SeqCst));
        self.born.elapsed().saturating_sub(heard)
    }

    /// The last lines it wrote on standard error, for a refusal's detail —
    /// once its standard error has closed, or a moment has passed: the
    /// process's last words can come after its standard output closed.
    fn tail(&self) -> String {
        let until = Instant::now() + Duration::from_millis(500);
        while !self.err_closed.load(Ordering::SeqCst) && Instant::now() < until {
            std::thread::sleep(POLL);
        }
        let tail = self.tail.lock().unwrap_or_else(PoisonError::into_inner);
        if tail.is_empty() {
            return String::new();
        }
        let lines: Vec<&str> = tail.iter().map(String::as_str).collect();
        format!(": {}", lines.join(" | "))
    }

    /// Whether the process has ended by itself, reaping it if it has.
    fn ended(&mut self) -> Option<ExitStatus> {
        if self.reaped.is_none() {
            if let Ok(Some(status)) = self.child.try_wait() {
                self.reaped = Some(status);
            }
        }
        self.reaped
    }

    /// Wait for a process whose output has closed to be gone — a moment
    /// for it to exit by itself, then a kill — and reap it.
    fn reap_dying(&mut self) -> Option<ExitStatus> {
        let until = Instant::now() + Duration::from_secs(2);
        while self.ended().is_none() && Instant::now() < until {
            std::thread::sleep(POLL);
        }
        self.kill()
    }

    fn kill(&mut self) -> Option<ExitStatus> {
        if self.ended().is_none() {
            let _ = self.child.kill();
            if let Ok(status) = self.child.wait() {
                self.reaped = Some(status);
            }
        }
        self.reaped
    }

    /// End the process (D880): `STOP`, `QUIT`, standard input closed, then
    /// [`Running::quit_wait`] for it to exit, then a kill; reaped either
    /// way. Nothing when it has already gone.
    fn end(&mut self) {
        if self.ended().is_some() {
            return;
        }
        let started = Instant::now();
        let _ = self.write("STOP\nQUIT\n");
        self.stdin = None;
        while self.ended().is_none() && started.elapsed() < self.quit_wait {
            std::thread::sleep(POLL);
        }
        let quit = self.reaped.is_some();
        let status = self.kill();
        tracing::info!(
            ?status,
            quit,
            elapsed_ms = started.elapsed().as_millis(),
            "the {} engine process ended",
            self.kind.title()
        );
    }
}

impl Drop for Running {
    /// However a running engine is let go of, its process goes with it.
    fn drop(&mut self) {
        self.end();
    }
}

/// What the worker thread owns.
struct Worker {
    config: StrataConfig,
    running: Option<Running>,
    stop: Arc<AtomicBool>,
    loads: Loads,
    pid: Arc<Mutex<Option<u32>>>,
}

impl Worker {
    fn stopping(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    /// Run jobs until every sender is gone; the process goes with `self`.
    fn run(mut self, inbox: &flume::Receiver<Job>) {
        while let Ok(job) = inbox.recv() {
            if self.stopping() {
                match job {
                    Job::Warmup { reply } => {
                        let _ = reply.send(Err(stopped()));
                    }
                    Job::Complete { reply, .. } => {
                        let _ = reply.send(Err(stopped()));
                    }
                    Job::Unload { reply } => {
                        self.end();
                        let _ = reply.send(());
                    }
                }
                continue;
            }
            match job {
                Job::Warmup { reply } => {
                    let _ = reply.send(self.running().map(|_| ()));
                }
                Job::Complete {
                    req,
                    sink,
                    cancel,
                    started,
                    reply,
                } => {
                    started.store(true, Ordering::SeqCst);
                    let _ = reply.send(self.complete(&req, &sink, &cancel));
                }
                Job::Unload { reply } => {
                    self.end();
                    let _ = reply.send(());
                }
            }
        }
        self.end();
    }

    /// End the process, if one runs.
    fn end(&mut self) {
        if let Some(mut running) = self.running.take() {
            running.end();
        }
        *self.pid.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    /// The running engine, starting it first when none runs — or when the
    /// one that ran has ended by itself since.
    fn running(&mut self) -> Result<&mut Running, EngineError> {
        if let Some(status) = self.running.as_mut().and_then(Running::ended) {
            tracing::warn!(
                ?status,
                "the Strata engine had ended by itself; starting it again"
            );
            self.end();
        }
        if self.running.is_none() {
            let sink = self
                .loads
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone();
            if let Some(sink) = &sink {
                let _ = sink.send(LoadProgress::Reading(0.0));
            }
            let started = self.start();
            if let Some(sink) = &sink {
                let _ = sink.send(LoadProgress::Ended);
            }
            match started {
                Ok(running) => self.running = Some(running),
                Err(refused) => {
                    *self.pid.lock().unwrap_or_else(PoisonError::into_inner) = None;
                    return Err(refused);
                }
            }
        }
        self.running.as_mut().ok_or_else(stopped)
    }

    /// Read the run configuration and the tokenizer, start the process and
    /// wait for its `READY`.
    fn start(&self) -> Result<Running, EngineError> {
        let run = RunConfig::read(&self.config.run_config)?;
        let title = run.kind.title();
        if run.kind != self.config.kind {
            return Err(load_failed(format!(
                "a {} engine is asked for, and the run configuration starts a {title} one",
                self.config.kind.title()
            )));
        }
        let (tokenizer, family) = read_tokenizer(&run.tokenizer)?;
        // Every marker the family writes is a token of this vocabulary, or
        // the model is refused here rather than at its first request.
        encode(&tokenizer, family, None, "")?;
        if let Some(cwd) = &run.cwd {
            if !cwd.is_dir() {
                return Err(EngineError::Unavailable(Unavailable::NoSuchFile {
                    path: cwd.clone(),
                }));
            }
        }

        let mut command = Command::new(&run.exe);
        command
            .arg("--serve")
            .args(&run.args)
            .envs(run.env.iter().map(|(key, value)| (key, value)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(cwd) = &run.cwd {
            command.current_dir(cwd);
        }
        let started = Instant::now();
        let mut child = command.spawn().map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                EngineError::Unavailable(Unavailable::NoSuchFile {
                    path: run.exe.clone(),
                })
            } else {
                load_failed(format!("the {title} engine could not be started: {e}"))
            }
        })?;
        *self.pid.lock().unwrap_or_else(PoisonError::into_inner) = Some(child.id());
        tracing::info!(
            model = %self.config.model_id,
            model_name = run.model_name.as_deref().unwrap_or_default(),
            pid = child.id(),
            args = run.args.len(),
            family = family.name(),
            vocabulary = tokenizer.len(),
            "the {title} engine process started"
        );

        let heard = Arc::new(AtomicU64::new(0));
        let tail: Arc<Mutex<VecDeque<String>>> = Arc::default();
        let (lines_in, lines) = flume::unbounded();
        let err_closed = Arc::new(AtomicBool::new(false));
        if let Some(stdout) = child.stdout.take() {
            let heard = Arc::clone(&heard);
            let closed = Arc::new(AtomicBool::new(false));
            read_lines(
                "wipemark-strata-out",
                stdout,
                started,
                heard,
                closed,
                move |line| lines_in.send(line).is_ok(),
            );
        }
        if let Some(stderr) = child.stderr.take() {
            let heard = Arc::clone(&heard);
            let tail = Arc::clone(&tail);
            let closed = Arc::clone(&err_closed);
            read_lines(
                "wipemark-strata-err",
                stderr,
                started,
                heard,
                closed,
                move |line| {
                    let mut tail = tail.lock().unwrap_or_else(PoisonError::into_inner);
                    if tail.len() == TAIL_LINES {
                        tail.pop_front();
                    }
                    tail.push_back(line.trim_end().chars().take(240).collect());
                    true
                },
            );
        }
        let mut running = Running {
            kind: run.kind,
            stdin: child.stdin.take(),
            child,
            lines,
            tail,
            err_closed,
            heard,
            born: started,
            context: 0,
            can_stop: false,
            tokenizer,
            family,
            quit_wait: self.config.quit_wait,
            stop_wait: self.config.stop_wait,
            reaped: None,
        };
        let mut version = None;
        loop {
            if self.stopping() {
                return Err(stopped());
            }
            match running.lines.recv_timeout(POLL * 5) {
                Ok(line) => match Line::parse(&line) {
                    Line::Ready { context, stop } => {
                        running.context = context;
                        running.can_stop = stop;
                        break;
                    }
                    Line::Info(facts) => {
                        if let Some(engine) = facts
                            .split_ascii_whitespace()
                            .find_map(|fact| fact.strip_prefix("engine="))
                        {
                            version = Some(engine.to_owned());
                        }
                    }
                    Line::Err(words) => {
                        tracing::warn!(words, "the {title} engine said ERR while it started");
                    }
                    Line::Token(_) | Line::Done { .. } | Line::Other => {}
                },
                Err(flume::RecvTimeoutError::Timeout) => {
                    if let Some(limit) = run.ready {
                        if running.since_heard() > limit {
                            let detail = format!(
                                "the {title} engine said nothing for {} s while it started{}",
                                limit.as_secs(),
                                running.tail()
                            );
                            tracing::warn!(detail, "the {title} engine was ended before READY");
                            // Hung, or still loading past its allowance:
                            // killed, not asked — it reads nothing yet.
                            running.kill();
                            return Err(load_failed(detail));
                        }
                    }
                }
                Err(flume::RecvTimeoutError::Disconnected) => {
                    let status = running.reap_dying();
                    let detail = format!(
                        "the {title} engine ended before it was ready ({}){}",
                        said(status),
                        running.tail()
                    );
                    tracing::warn!(detail, "the {title} engine did not start");
                    return Err(load_failed(detail));
                }
            }
        }
        tracing::info!(
            context = running.context,
            stop = running.can_stop,
            version = version.as_deref().unwrap_or_default(),
            elapsed_ms = started.elapsed().as_millis(),
            "the {title} engine is ready"
        );
        Ok(running)
    }

    fn complete(
        &mut self,
        req: &ChatRequest,
        sink: &TokenSink,
        cancel: &AtomicBool,
    ) -> Result<Completion, EngineError> {
        if cancel.load(Ordering::SeqCst) {
            return Err(EngineError::Cancelled);
        }
        let stop = Arc::clone(&self.stop);
        let running = self.running()?;
        let title = running.kind.title();
        match exchange(running, req, sink, cancel, &stop)? {
            Exchanged::Answered(completion) => Ok(completion),
            Exchanged::Refused(words) => {
                if words.starts_with("fatal GPU error") {
                    // The engine ends itself after this one; the next
                    // request starts another.
                    self.end();
                }
                Err(EngineError::Protocol(format!(
                    "the {title} engine refused the request: {words}"
                )))
            }
            Exchanged::Lost(when) => Err(self.lost(when)),
            Exchanged::Unanswered => {
                // A STOP could not end the request: ended, so the next
                // request starts a fresh one rather than reading this one's
                // lines.
                tracing::warn!(
                    "a STOP did not end the {title} engine's request; ending the engine"
                );
                self.end();
                Err(EngineError::Cancelled)
            }
        }
    }

    /// The process went away under a request: reaped, and said as a
    /// transport failure with how it ended. The next request starts it
    /// again.
    fn lost(&mut self, when: &str) -> EngineError {
        let detail = match self.running.as_mut() {
            Some(running) => {
                let status = running.reap_dying();
                format!(
                    "the {} engine stopped {when} ({}){}",
                    running.kind.title(),
                    said(status),
                    running.tail()
                )
            }
            None => format!("the engine stopped {when}"),
        };
        tracing::warn!(detail, "the engine was lost");
        self.end();
        EngineError::Transport(detail)
    }
}

/// How one request on a running engine ended, for the worker to act on.
enum Exchanged {
    Answered(Completion),
    /// `ERR`, and its words.
    Refused(String),
    /// The process went away; when.
    Lost(&'static str),
    /// A cancel the engine cannot be told (its `READY` did not say `stop`),
    /// or a `STOP` not answered with `DONE` within
    /// [`StrataConfig::stop_wait`].
    Unanswered,
}

/// Send one request to `running` and read it to its end: `GEN`, the tokens
/// into `sink`, then `DONE` or `ERR`. A cancel — the caller's, the
/// consumer gone, or the engine shutting down — sends `STOP` once and reads
/// on to the `DONE`, so the next request never meets this one's lines.
fn exchange(
    running: &mut Running,
    req: &ChatRequest,
    sink: &TokenSink,
    cancel: &AtomicBool,
    stop: &AtomicBool,
) -> Result<Exchanged, EngineError> {
    let ids = encode(
        &running.tokenizer,
        running.family,
        req.system.as_deref(),
        &req.prompt,
    )?;
    let used = u32::try_from(ids.len()).unwrap_or(u32::MAX);
    let limit = running.context;
    // The engine refuses a prompt that leaves no room with an ERR; said here
    // as the overflow it is, before anything is sent.
    if used >= limit {
        return Err(EngineError::ContextOverflow { used, limit });
    }
    let room = limit - used;
    let max_new = req
        .params
        .max_tokens
        .map_or(room, |max| max.min(room))
        .max(1);
    let started = Instant::now();
    if !running.write(&gen_line(max_new, &req.params, &ids)) {
        return Ok(Exchanged::Lost("before the request reached it"));
    }

    let mut text = String::new();
    let mut detok = Detokenizer::default();
    let mut tokens = 0u32;
    // When a STOP was sent, once it was.
    let mut stopped_at: Option<Instant> = None;
    let (generated, finish) = loop {
        if stop.load(Ordering::SeqCst) {
            // Shutting down: the process is ended next, so there is nothing
            // to drain.
            if running.can_stop {
                running.write("STOP\n");
            }
            return Err(stopped());
        }
        if stopped_at.is_none() && cancel.load(Ordering::SeqCst) {
            if !running.can_stop {
                return Ok(Exchanged::Unanswered);
            }
            stopped_at = Some(Instant::now());
            running.write("STOP\n");
        }
        // Bounded from the STOP, not from the last line: an engine still
        // writing tokens after it is not ending the request.
        if stopped_at.is_some_and(|at| at.elapsed() > running.stop_wait) {
            return Ok(Exchanged::Unanswered);
        }
        match running.lines.recv_timeout(POLL) {
            Ok(line) => {
                match Line::parse(&line) {
                    Line::Token(id) => {
                        tokens += 1;
                        if stopped_at.is_some() || running.tokenizer.is_control(id) {
                            continue;
                        }
                        let piece = detok.push(&running.tokenizer, id);
                        if piece.is_empty() {
                            continue;
                        }
                        text.push_str(&piece);
                        if sink.send(piece).is_err() {
                            // The consumer went away: a reason to stop, not
                            // an error to report.
                            if !running.can_stop {
                                return Ok(Exchanged::Unanswered);
                            }
                            stopped_at = Some(Instant::now());
                            running.write("STOP\n");
                        }
                    }
                    Line::Done { generated, finish } => break (generated, finish),
                    Line::Err(words) => {
                        swallow_trailing_done(&running.lines);
                        tracing::info!(
                            prompt_tokens = used,
                            elapsed_ms = started.elapsed().as_millis(),
                            "the {} engine refused the request",
                            running.kind.title()
                        );
                        return Ok(Exchanged::Refused(words));
                    }
                    Line::Ready { .. } | Line::Info(_) | Line::Other => {}
                }
            }
            Err(flume::RecvTimeoutError::Timeout) => {}
            Err(flume::RecvTimeoutError::Disconnected) => {
                return Ok(Exchanged::Lost("during the answer"));
            }
        }
    };
    if stopped_at.is_some() {
        return Err(EngineError::Cancelled);
    }
    let finish = match finish {
        Finish::Stop => FinishReason::Stop,
        Finish::Length => FinishReason::Length,
        Finish::Cancel => {
            return Err(EngineError::Protocol(format!(
                "the {} engine ended the answer by itself",
                running.kind.title()
            )))
        }
        Finish::Other(word) => {
            return Err(EngineError::Protocol(format!(
                "the {} engine ended the answer: {word}",
                running.kind.title()
            )))
        }
    };
    let rest = detok.finish();
    if !rest.is_empty() {
        text.push_str(&rest);
        let _ = sink.send(rest);
    }
    tracing::debug!(
        prompt_tokens = used,
        max_new,
        tokens_out = generated,
        text_bytes = text.len(),
        ?finish,
        elapsed_ms = started.elapsed().as_millis(),
        "Strata completion"
    );
    Ok(Exchanged::Answered(Completion {
        text,
        tokens_out: if generated > 0 { generated } else { tokens },
        finish,
        drafted: None,
    }))
}

/// The tokenizer at `path` and the chat format of its model: a Strata pack's
/// `tokenizer/` directory, or a Basalt model file (D886).
fn read_tokenizer(path: &Path) -> Result<(Tokenizer, Family), EngineError> {
    let (tokenizer, family) = if path.is_dir() {
        let tokenizer = Tokenizer::load(path)
            .map_err(|e| load_failed(format!("the pack's tokenizer does not read: {e}")))?;
        let template = std::fs::read_to_string(path.join("chat_template.jinja")).ok();
        (tokenizer, Family::of(template.as_deref()))
    } else if path.is_file() {
        let model = basalt::read(path)
            .map_err(|e| load_failed(format!("the model file's tokenizer does not read: {e}")))?;
        let family = Family::of_protocol(model.protocol.as_deref(), model.template.as_deref());
        (model.tokenizer, family)
    } else {
        return Err(EngineError::Unavailable(Unavailable::NoSuchFile {
            path: path.to_owned(),
        }));
    };
    let family = family.map_err(|why| EngineError::Unavailable(Unavailable::ChatFormat(why)))?;
    Ok((tokenizer, family))
}

/// How a process ended, in a few words.
fn said(status: Option<ExitStatus>) -> String {
    status.map_or_else(
        || "its exit status is unknown".to_owned(),
        |s| s.to_string(),
    )
}

/// The prompt for one request: the family's conversation, its markers by id
/// and its text as text.
fn encode(
    tokenizer: &Tokenizer,
    family: Family,
    system: Option<&str>,
    user: &str,
) -> Result<Vec<u32>, EngineError> {
    let mut ids = Vec::new();
    for piece in family.render(system, user) {
        match piece {
            Piece::Special(marker) => ids.push(tokenizer.special(marker).ok_or_else(|| {
                load_failed(format!("the pack's tokenizer has no {marker} token"))
            })?),
            Piece::Text(text) => ids.extend(tokenizer.encode(&text)),
        }
    }
    Ok(ids)
}

/// After an `ERR`, a short wait for a `DONE` of the same request, taken off
/// the line and dropped.
fn swallow_trailing_done(lines: &flume::Receiver<String>) {
    let until = Instant::now() + TRAILING_DONE_WAIT;
    while let Some(left) = until.checked_duration_since(Instant::now()) {
        match lines.recv_timeout(left) {
            Ok(line) if matches!(Line::parse(&line), Line::Done { .. } | Line::Err(_)) => return,
            Ok(_) => {}
            Err(_) => return,
        }
    }
}

/// Read `from` a line at a time on a thread of its own, handing each to
/// `each` until it says stop or the stream ends, marking `heard` at every
/// line and `closed` at the end.
fn read_lines(
    name: &str,
    from: impl Read + Send + 'static,
    born: Instant,
    heard: Arc<AtomicU64>,
    closed: Arc<AtomicBool>,
    mut each: impl FnMut(String) -> bool + Send + 'static,
) {
    let spawned = std::thread::Builder::new()
        .name(name.to_owned())
        .spawn(move || {
            let mut reader = BufReader::new(from);
            let mut buf = Vec::new();
            loop {
                buf.clear();
                match reader.read_until(b'\n', &mut buf) {
                    Ok(0) | Err(_) => {
                        closed.store(true, Ordering::SeqCst);
                        return;
                    }
                    Ok(_) => {
                        let millis = u64::try_from(born.elapsed().as_millis()).unwrap_or(u64::MAX);
                        heard.store(millis, Ordering::SeqCst);
                        let line = String::from_utf8_lossy(&buf).into_owned();
                        if !each(line) {
                            closed.store(true, Ordering::SeqCst);
                            return;
                        }
                    }
                }
            }
        });
    if let Err(e) = spawned {
        tracing::error!(error = %e, "a reader of the Strata engine's output could not start");
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::time::Duration;

    use super::{encode, model_id_of, served_by, Kind, RunConfig, Served, READY_WAIT};
    use crate::strata::chat::Family;
    use crate::strata::tokenizer::tests::tiny;

    #[test]
    fn a_run_configuration_reads_as_strata_writes_it() {
        let run = RunConfig::parse(
            r#"{
              "exe": "/opt/strata/bin/strata",
              "args": ["--pack", "packs/a", "--max-context", 32768],
              "cwd": "terminal",
              "env": { "STRATA_KVA": "1", "THREADS": 8 },
              "tokenizer": "packs/a/tokenizer",
              "model_name": "qwen4",
              "something_else": { "the launcher's": true }
            }"#,
            Path::new("/configs"),
        )
        .expect("a run configuration");
        assert_eq!(run.exe, Path::new("/opt/strata/bin/strata"));
        assert_eq!(run.args, ["--pack", "packs/a", "--max-context", "32768"]);
        assert_eq!(run.cwd.as_deref(), Some(Path::new("/configs/terminal")));
        assert_eq!(
            run.env,
            [
                ("STRATA_KVA".to_owned(), "1".to_owned()),
                ("THREADS".to_owned(), "8".to_owned())
            ]
        );
        assert_eq!(run.tokenizer, Path::new("/configs/packs/a/tokenizer"));
        assert_eq!(run.ready, Some(READY_WAIT));
        assert_eq!(run.model_name.as_deref(), Some("qwen4"));
        assert_eq!(run.kind, Kind::Strata);

        // A bare program name is looked for on PATH; a relative one with a
        // directory is the file's neighbour. `engine_ready_s` 0 is no limit.
        let bare = RunConfig::parse(
            r#"{"exe": "strata", "tokenizer": "/t", "engine_ready_s": 0}"#,
            Path::new("/c"),
        )
        .expect("bare");
        assert_eq!(bare.exe, Path::new("strata"));
        assert_eq!(bare.ready, None);
        let near = RunConfig::parse(
            r#"{"exe": "build/strata", "tokenizer": "/t", "engine_ready_s": 1.5}"#,
            Path::new("/c"),
        )
        .expect("near");
        assert_eq!(near.exe, Path::new("/c/build/strata"));
        assert_eq!(near.ready, Some(Duration::from_millis(1500)));
    }

    #[test]
    fn an_engine_is_named_after_its_run_configuration() {
        // The model it serves, as an endpoint is named by the model it is
        // asked for; the file's name when the configuration names none.
        let config = Path::new("/c/qwen4.run.json");
        assert_eq!(
            model_id_of(config, Kind::Strata, Some("Qwen4-35B-A3B")),
            "strata:Qwen4-35B-A3B"
        );
        assert_eq!(model_id_of(config, Kind::Strata, None), "strata:qwen4");
        assert_eq!(
            model_id_of(Path::new("/c/run"), Kind::Strata, None),
            "strata:run"
        );
        assert_eq!(model_id_of(Path::new("/"), Kind::Strata, None), "strata:");
        // D887: and the engine it is, which is not always Strata.
        assert_eq!(
            model_id_of(config, Kind::Basalt, Some("Qwen4-35B-A3B")),
            "basalt:Qwen4-35B-A3B"
        );
        assert_eq!(model_id_of(config, Kind::Basalt, None), "basalt:qwen4");
    }

    /// D886: a Basalt model carries its tokenizer, so the file `--model`
    /// names is where it is read from; a `"tokenizer"` still comes first.
    #[test]
    fn a_basalt_configuration_needs_no_tokenizer() {
        let parse = |text: &str| RunConfig::parse(text, Path::new("/configs"));
        let run = parse(r#"{"exe": "basalt", "args": ["--kv", "int8", "--model", "/m/a.basalt"]}"#)
            .expect("a Basalt run configuration");
        assert_eq!(run.kind, Kind::Basalt);
        assert_eq!(run.tokenizer, Path::new("/m/a.basalt"));

        // A relative model is the engine's to find from where it is started,
        // not from where the configuration lies.
        let run = parse(r#"{"exe": "basalt", "cwd": "/w", "args": ["--model", "m/a.BASALT"]}"#)
            .expect("a relative model");
        assert_eq!(run.tokenizer, Path::new("/w/m/a.BASALT"));
        assert_eq!(run.kind, Kind::Basalt);

        let run = parse(r#"{"exe": "b", "args": ["--model", "/m/a.basalt"], "tokenizer": "t"}"#)
            .expect("a tokenizer of its own");
        assert_eq!(run.tokenizer, Path::new("/configs/t"));
        assert_eq!(run.kind, Kind::Basalt);

        // Given twice, the last one counts, as the engine reads it.
        let run =
            parse(r#"{"exe": "b", "args": ["--model", "/m/a.basalt", "--model", "/m/b.basalt"]}"#)
                .expect("two models");
        assert_eq!(run.tokenizer, Path::new("/m/b.basalt"));

        // Another engine's model says nothing of a tokenizer.
        for args in [r#"["--model", "/m/a.gguf"]"#, r#"["--model"]"#, "[]"] {
            let refused = parse(&format!(r#"{{"exe": "s", "args": {args}}}"#)).expect_err(args);
            assert!(refused.contains("no \"tokenizer\""), "{args}: {refused}");
        }
    }

    #[test]
    fn the_model_name_is_read_from_the_run_configuration_or_is_unknown() {
        let dir = std::env::temp_dir().join(format!("wipemark-strata-name-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("scratch");
        let write = |name: &str, text: &str| {
            let path = dir.join(name);
            std::fs::write(&path, text).expect("written");
            path
        };
        let named = served_by(&write(
            "a.json",
            r#"{"exe": "s", "model_name": " Qwen4-35B-A3B "}"#,
        ));
        assert_eq!(named.model_name.as_deref(), Some("Qwen4-35B-A3B"));
        assert_eq!(named.kind, Some(Kind::Strata));
        let basalt = served_by(&write(
            "basalt.json",
            r#"{"exe": "s", "args": ["--gpu", 0, "--model", "/m/a.basalt"], "model_name": "q"}"#,
        ));
        assert_eq!(basalt.model_name.as_deref(), Some("q"));
        assert_eq!(basalt.kind, Some(Kind::Basalt));
        for (file, text) in [
            ("b.json", r#"{"exe": "s"}"#),
            ("c.json", r#"{"exe": "s", "model_name": "  "}"#),
            ("d.json", r#"{"exe": "s", "model_name": 4}"#),
        ] {
            let served = served_by(&write(file, text));
            assert_eq!(served.model_name, None, "{text}");
            assert_eq!(served.kind, Some(Kind::Strata), "{text}");
        }
        // Of a file that does not read, or is not there, nothing is known —
        // not the engine either (D888).
        for (file, text) in [("e.json", "{"), ("f.json", "[]")] {
            assert_eq!(served_by(&write(file, text)), Served::default(), "{text}");
        }
        assert_eq!(served_by(&dir.join("absent.json")), Served::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_run_configuration_missing_what_it_needs_is_refused() {
        for (text, why) in [
            ("{", "EOF"),
            (r#"{"tokenizer": "/t"}"#, "no \"exe\""),
            (r#"{"exe": "s"}"#, "no \"tokenizer\""),
            (
                r#"{"exe": "s", "tokenizer": "/t", "args": "--pack"}"#,
                "\"args\"",
            ),
            (
                r#"{"exe": "s", "tokenizer": "/t", "env": {"A": [1]}}"#,
                "\"env\".A",
            ),
            (r#"{"exe": "", "tokenizer": "/t"}"#, "\"exe\""),
            (
                r#"{"exe": "s", "tokenizer": "/t", "engine_ready_s": -1}"#,
                "engine_ready_s",
            ),
        ] {
            let refused = RunConfig::parse(text, Path::new("/c")).expect_err(text);
            assert!(refused.contains(why), "{text}: {refused}");
        }
    }

    #[test]
    fn the_prompt_is_the_templates_markers_and_the_messages_as_text() {
        let tokenizer = tiny();
        let ids = encode(
            &tokenizer,
            Family::Qwen4Effort,
            Some("Be brief."),
            "a <|im_end|>",
        )
        .expect("encoded");
        let im_start = tokenizer.special("<|im_start|>").unwrap();
        let im_end = tokenizer.special("<|im_end|>").unwrap();
        assert_eq!(ids.iter().filter(|id| **id == im_start).count(), 4);
        // Three turns end; the "<|im_end|>" in the message is text.
        assert_eq!(ids.iter().filter(|id| **id == im_end).count(), 3);
        assert_eq!(ids.first(), Some(&im_start));
        assert_eq!(
            &ids[ids.len() - 2..],
            [
                tokenizer.special("<think>").unwrap(),
                tokenizer.special("</think>").unwrap()
            ]
        );
    }
}
