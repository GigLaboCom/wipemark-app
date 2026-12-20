//! `EngineHost` — the one place a model is loaded, kept or dropped.
//!
//! OV §1.3. [`duty`](crate::duty) decides *who* rewrites and
//! [`duty::engine_for`] turns that decision into an engine; this module
//! decides *when* that engine holds its model in memory. `LocalEngine`
//! never unloads on its own and knows nothing of preferences, timers or
//! windows, and it stays that way: the policy is the application's, and it
//! lives here.
//!
//! # Two halves
//!
//! The **policy** is [`decide`]: a pure function from what is loaded,
//! whether a job is running, which keep mode the user chose and what just
//! happened, to a list of [`Action`]s. It is tested without a window, a
//! timer or a model, the shape `duty::on_duty`, `retention::plan` and
//! `placement::spot_for` already have. Its eleven rules are the comments
//! on its arms and the tests at the bottom of this file.
//!
//! The **execution** is [`EngineHost`], a GPUI entity that observes
//! [`Preferences`], turns what moved into an [`Event`], asks [`decide`],
//! and carries the answer out — a load or an unload awaited from
//! `cx.spawn` (the engine's futures are runtime-agnostic, so no tokio
//! runtime is started here), an idle timer that is a GPUI [`Task`] dropped
//! to disarm it. Nothing it does blocks the thread that draws a window:
//! a load is seconds on the engine's own worker, and the resident-memory
//! reading after it runs on the background executor.
//!
//! # The two modes, and why on demand is the default
//!
//! *On demand* loads the model when a job or a check needs it and drops it
//! after `engine.local.idle_minutes` with nothing to do — gigabytes the
//! user did not agree to lend this application indefinitely are given
//! back. *Resident* loads it a second after launch and keeps it until the
//! application quits or the model changes; **Unload now** still unloads it,
//! and the next launch loads it again, because resident is the user's word
//! and nothing but the user overrides it (D51). Memory-pressure unloading
//! is not here (D55).
//!
//! # The handle
//!
//! [`EngineHandle`] is `Send + Sync + Clone`: the MCP server holds one from
//! startup, and its `rewrite` tool — which `wipemark-cli rewrite` reaches
//! when the application is running (D52) — starts every job through it. A
//! job takes a [`JobEngine`] from [`EngineHandle::for_job`]: the engine on
//! duty, wrapped so that the job is counted busy and announced as
//! [`Event::JobStarted`] for its **whole** length, not per call, and
//! [`Event::JobEnded`] when the job lets go of it. Between two candidates
//! of one job nothing is unloaded and nothing is swapped (rule 10); one
//! loaded model serves every surface and nothing loads a second copy. The
//! job around it is `wipemark_pipeline`'s — Layer A, the guards, the
//! report — so no surface ever hands out a model's raw output (D56).
//!
//! Every holder is counted by who it is as well ([`Use`]: a rewrite, the
//! Engine page's Check, the Rewriting page's template check or
//! adaptation), which is what the main window's **Unload** reads to say
//! why it is greyed (F36, D801). And a job is counted in under the lock an
//! unload is begun under (D803): either the job was counted first and
//! nothing is unloaded, or it finds the unload's latch and waits for the
//! model to be out before it asks the engine anything — so an unload never
//! lands between two calls of a job that started as it was decided.
//!
//! Beside the slot the handle carries the [`Pace`]: the executor of the
//! engine on duty and the rate the last Check measured for it — what a
//! surface needs to price a job before it runs (D61), from any thread.
//!
//! # A load, as it goes (F1)
//!
//! Whatever engine takes the slot is handed the host's load sink
//! ([`RewriteEngine::watch_loads`]) — in [`EngineHandle::set`], the one
//! place an engine enters the slot — so every load it makes, a resident
//! load, a Check's or a job's first request's, tells the host the fraction
//! of the weights read and the load's end. The engine paces it to ten
//! reports a second; the host repaints only when the whole percent moves.
//! [`EngineHost::load_progress`] is what the Engine page, the Models card
//! of the model on duty and the status bar draw a bar or a percent from,
//! and it is `None` the moment the load is over, however it ended.
//!
//! # An endpoint
//!
//! When an endpoint is on duty the slot holds an `HttpEngine` (E2-3), and
//! the keep policy has nothing to keep: [`Action::Load`] is a no-op for it
//! and nothing is ever "loaded", so no idle timer is armed and **Unload
//! now** has nothing to do. Changing the provider, the URL, the model, the
//! key, the temperature, the reasoning, the timeout or the profile rebuilds
//! it, as another model does.
//!
//! A provider that sends a key gets its engine when the key is first
//! **needed** — the first Check, or the first job through a handle — and
//! not when the duty is decided: the credential store is not read at
//! startup (CLAUDE.md, "A credential is never a row"), because the read
//! blocks and can put a permission dialog on screen with nobody having
//! asked for anything. Until then the slot holds the endpoint and the
//! vault; the read runs on a thread of its own, and a store that will not
//! answer is a refusal (`Unavailable::KeyUnreadable`), not "no key".

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use gpui::{App, AppContext as _, Context, Entity, Global, Subscription, Task};
use wipemark_engine::http::KeyFault;
use wipemark_engine::{
    async_trait, CancellationToken, ChatRefusal, ChatRequest, Completion, DraftRefusal,
    EngineError, EngineInfo, LoadProgress, LoadSink, RewriteEngine, SamplingParams, TokenSink,
    Unavailable,
};
use wipemark_i18n::{args, t_args, Message};
use wipemark_models::manifest::Role;
use wipemark_pipeline::cost::Executor;
use wipemark_queue::Whereto;
use wipemark_secret::Vault;

use crate::duty::{self, LocalOptions, Performer, Remote};
use crate::settings::Preferences;

/// The idle spans the Engine page offers, in minutes.
pub const IDLE_MINUTES: [u32; 5] = [1, 5, 15, 30, 60];

/// How long the local model is kept: the `engine.local.keep` row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Keeping {
    /// Loaded when a job or a check needs it, unloaded after the idle span.
    #[default]
    OnDemand,
    /// Loaded when the application starts, kept until it quits.
    Resident,
}

impl Keeping {
    /// Both, in the order the page lists them.
    pub const ALL: [Keeping; 2] = [Self::OnDemand, Self::Resident];

    /// The stored value. A format: never translated.
    pub fn id(self) -> &'static str {
        match self {
            Self::OnDemand => "on_demand",
            Self::Resident => "resident",
        }
    }

    /// Read a stored value back; `None` for anything else.
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|keeping| keeping.id() == value.trim())
    }

    pub fn title(self) -> Message {
        match self {
            Self::OnDemand => Message::SettingsEngineKeepOnDemand,
            Self::Resident => Message::SettingsEngineKeepResident,
        }
    }
}

/// The Engine page's four rows for the model on this machine, as values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalPolicy {
    pub keeping: Keeping,
    /// One of [`IDLE_MINUTES`]. Means nothing while `keeping` is resident.
    pub idle_minutes: u32,
    /// Ask the operating system to keep the weights in RAM.
    pub lock: bool,
    /// Decode with the model's speculative draft when one is downloaded
    /// for it (`engine.local.speculative`, off by default — E2-dflash2,
    /// D485, D503).
    pub speculative: bool,
}

impl Default for LocalPolicy {
    fn default() -> Self {
        Self {
            keeping: Keeping::OnDemand,
            idle_minutes: 15,
            lock: false,
            speculative: false,
        }
    }
}

impl LocalPolicy {
    /// The keep mode [`decide`] reads.
    pub fn keep(&self) -> Keep {
        match self.keeping {
            Keeping::OnDemand => Keep::OnDemand {
                idle: Duration::from_secs(u64::from(self.idle_minutes) * 60),
            },
            Keeping::Resident => Keep::Resident,
        }
    }
}

/// The keep mode, as the policy reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keep {
    OnDemand { idle: Duration },
    Resident,
}

/// Whether the model is in memory.
#[derive(Debug, Clone, PartialEq)]
pub enum Loaded {
    No,
    /// A load is in flight on the engine's worker.
    Loading,
    /// In memory. `resident_mb` is the **process's** resident memory,
    /// measured after the load (D55) — `None` when it could not be read,
    /// and then it is not shown.
    Yes {
        since: Instant,
        resident_mb: Option<u64>,
    },
    /// The last load was refused. Not retried by a timer (rule 9).
    Failed(Unavailable),
}

impl Loaded {
    /// A model is in memory, or on its way there.
    pub fn holds(&self) -> bool {
        matches!(self, Loaded::Loading | Loaded::Yes { .. })
    }
}

/// What happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The duty became known: the models scan and the host probe landed.
    Started,
    /// Another model, another window, the lock row, or no machine at all.
    DutyChanged,
    JobStarted,
    JobEnded,
    /// The idle timer went off.
    IdleElapsed,
    /// **Unload now**, or the menu bar's **Unload model**.
    UnloadAsked,
    /// The main window's **Unload** (F36, D802): offered only while nothing
    /// uses the model, and refused rather than deferred when something
    /// took it since the button was drawn.
    UnloadIfUnused,
    /// The keep row or the idle span moved.
    KeepChanged,
    /// The Engine page's **Check**.
    CheckAsked,
}

/// Who holds the engine on duty now (D801) — what the main window's
/// **Unload** says it waits for. Every holder is counted busy as well, and
/// the policy reads only that; this says which.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Use {
    /// An item of the batch queue: a window's rewrite or redo, an agent's
    /// `rewrite`, the command line's through this application.
    Rewrite,
    /// The Engine page's **Check**.
    Check,
    /// The Rewriting page's **Check template** or **Adapt**.
    Template,
}

impl Use {
    /// Every holder, in the order the main window names the first one
    /// that holds the engine.
    pub const ALL: [Use; 3] = [Self::Rewrite, Self::Check, Self::Template];

    /// For a log line: a format, never translated.
    pub fn id(self) -> &'static str {
        match self {
            Self::Rewrite => "rewrite",
            Self::Check => "check",
            Self::Template => "template",
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Rewrite => 0,
            Self::Check => 1,
            Self::Template => 2,
        }
    }
}

/// What the main window offers to unload (F36, D800, D801).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnloadOffer {
    /// No button at all: the duty is not a model on this machine, or that
    /// model is not in memory — starting, loading, failed, or unloaded.
    Absent,
    /// The button, pressable: the model is in memory and nobody holds it.
    Ready,
    /// The button, greyed: `Use` holds the model.
    InUse(Use),
}

/// Whether the main window offers **Unload**, and pressable or not — a
/// pure function of who is on duty, what is in memory and who holds the
/// engine (D800, D801). Only a model on this machine, and only once it is
/// in memory: in every other state there is nothing of this machine's to
/// free, and the button is absent rather than greyed.
pub fn unload_offer(machine_on_duty: bool, loaded: &Loaded, in_use: Option<Use>) -> UnloadOffer {
    if !machine_on_duty || !matches!(loaded, Loaded::Yes { .. }) {
        return UnloadOffer::Absent;
    }
    match in_use {
        Some(using) => UnloadOffer::InUse(using),
        None => UnloadOffer::Ready,
    }
}

/// What a press of the main window's **Unload** came to (D802).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unloaded {
    /// The model is on its way out of memory.
    Done,
    /// Nothing was in memory by the time the press arrived.
    NothingLoaded,
    /// Something took the engine between the frame that drew the button
    /// and the press: nothing was unloaded, and nothing will be when it
    /// lets go.
    InUse(Use),
}

/// What to do about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Load the model into the engine that is on duty.
    Load,
    /// Drop the model from memory; the engine stays.
    Unload,
    /// Build the engine for the duty as it stands now, replacing the old.
    Swap,
    ArmIdle(Duration),
    DisarmIdle,
    /// Hold this event until the running job has ended, then decide again
    /// (rule 10).
    Defer(Event),
    Nothing,
}

/// The keep policy (D51).
///
/// Every rule is one arm below and one test at the bottom of this file:
///
/// 1. `Started`: build the engine; resident → load, on demand → nothing.
/// 2. `JobStarted`/`CheckAsked` with nothing loaded → load, in both modes.
/// 3. `JobEnded`: on demand → arm the idle timer; resident → nothing.
/// 4. `JobStarted` (and a check, which is a job) disarms the timer.
/// 5. `IdleElapsed`: on demand and idle → unload; resident → nothing — a
///    stale timer from before a switch to resident does nothing.
/// 6. `UnloadAsked`: unload in both modes and disarm. Resident stays the
///    preference; the next `Started` loads again.
/// 7. `DutyChanged`: loaded → unload, then swap, then resident → load.
/// 8. `KeepChanged` to resident → load if not loaded; to on demand while
///    loaded and idle → arm the timer.
/// 9. A failed load is not retried by a timer; the next explicit
///    `Started`/`CheckAsked`/`DutyChanged` (or job) tries again.
/// 10. Busy defers an unload and a swap until the job ends — never unload
///     under a running decode.
/// 11. `UnloadIfUnused`, the main window's **Unload**: unload and disarm
///     when a model is held and nothing is busy; busy → nothing. Refused,
///     never deferred: its button is greyed while anything holds the model,
///     and a press that lost the race to a job is not carried out when the
///     job ends (D802).
pub fn decide(keep: &Keep, loaded: &Loaded, busy: bool, event: Event) -> Vec<Action> {
    let resident = *keep == Keep::Resident;
    let held = loaded.holds();
    let mut actions = Vec::new();
    match event {
        // Rule 1.
        Event::Started => {
            actions.push(Action::Swap);
            if resident && !held {
                actions.push(Action::Load);
            }
        }
        // Rules 2 and 4; rule 9's explicit retry.
        Event::JobStarted | Event::CheckAsked => {
            actions.push(Action::DisarmIdle);
            if !held {
                actions.push(Action::Load);
            }
        }
        // Rule 3. Another job still running arms nothing: its own end will.
        Event::JobEnded => {
            if let Keep::OnDemand { idle } = keep {
                if held && !busy {
                    actions.push(Action::ArmIdle(*idle));
                }
            }
        }
        // Rules 5 and 9: only a held model is unloaded, and a failed one is
        // never loaded again from here.
        Event::IdleElapsed => {
            if !resident && held && !busy {
                actions.push(Action::Unload);
            }
        }
        // Rules 6 and 10.
        Event::UnloadAsked => {
            actions.push(Action::DisarmIdle);
            if busy {
                actions.push(Action::Defer(Event::UnloadAsked));
            } else if held {
                actions.push(Action::Unload);
            }
        }
        // Rule 11.
        Event::UnloadIfUnused => {
            if held && !busy {
                actions.push(Action::DisarmIdle);
                actions.push(Action::Unload);
            }
        }
        // Rules 7 and 10.
        Event::DutyChanged => {
            if busy {
                actions.push(Action::Defer(Event::DutyChanged));
            } else {
                actions.push(Action::DisarmIdle);
                if held {
                    actions.push(Action::Unload);
                }
                actions.push(Action::Swap);
                if resident {
                    actions.push(Action::Load);
                }
            }
        }
        // Rule 8.
        Event::KeepChanged => match keep {
            Keep::Resident => {
                actions.push(Action::DisarmIdle);
                if !held {
                    actions.push(Action::Load);
                }
            }
            Keep::OnDemand { idle } => {
                if held && !busy {
                    actions.push(Action::ArmIdle(*idle));
                }
            }
        },
    }
    if actions.is_empty() {
        actions.push(Action::Nothing);
    }
    actions
}

/// What a check (D54) asks of the model. English and fixed: it is a test
/// that the model runs, not a request anybody wrote.
///
/// A count rather than "reply with the single word: ready", which the plan
/// first named: an instruction model answers that in **one** token and
/// stops, and one token has no speed — the page could only ever have said
/// "too few to time". Counting to twenty runs into the 16-token ceiling on
/// every model, so the rate after the first piece is always measured.
fn check_request() -> ChatRequest {
    ChatRequest {
        system: Some("You are a terse assistant.".to_owned()),
        prompt: "Count from one to twenty in words, separated by spaces.".to_owned(),
        params: SamplingParams {
            temperature: 0.0,
            top_p: 1.0,
            min_p: None,
            seed: Some(0),
            max_tokens: Some(CHECK_TOKENS),
        },
    }
}

/// How many tokens a check generates at most.
const CHECK_TOKENS: u32 = 16;

/// How much of a check's answer is shown.
const CHECK_SHOWN: usize = 80;

/// What a check found.
#[derive(Debug, Clone, PartialEq)]
pub enum CheckOutcome {
    /// The model answered. `load_ms` is `None` when it was already loaded;
    /// `per_second` is tokens per second after the first piece, `None`
    /// when there was no second token to time.
    Answered {
        load_ms: Option<u64>,
        tokens: u32,
        per_second: Option<f32>,
        text: String,
    },
    /// The endpoint answered. There is nothing to load: `first_ms` is the
    /// time from the request to the first piece, and `pieces` is what the
    /// stream was made of — counted here, whatever the server calls a
    /// token. `per_second` is pieces per second after the first.
    EndpointAnswered {
        first_ms: Option<u64>,
        pieces: u32,
        per_second: Option<f32>,
        text: String,
    },
    Refused(Unavailable),
    /// Failed in a way that is not a refusal: llama.cpp's own words.
    Failed(String),
    Cancelled,
}

/// The check, if one has been asked for.
#[derive(Debug, Clone, Default)]
pub enum Check {
    #[default]
    Idle,
    Running {
        cancel: CancellationToken,
    },
    Done(CheckOutcome),
}

/// What the engine on duty is, as both the host and every handle see it.
#[derive(Clone, Default)]
enum Slot {
    /// Nothing is on duty.
    #[default]
    Nothing,
    /// The host has not decided yet: the application's handle starts here
    /// ([`EngineHandle::starting`]) and leaves at the host's first swap,
    /// once the models scan — and the backends with it — has landed (F26,
    /// D746).
    Starting,
    Engine(Arc<dyn RewriteEngine>),
    /// An endpoint that sends a key, on duty, whose key has not been read
    /// yet: the first check or job reads it and builds the engine
    /// ([`EngineHandle::engine`]). `generation` is the host's at the swap
    /// that put it here — a read that finds the slot moved on keeps its
    /// engine to itself.
    Keyed {
        remote: Remote,
        vault: Arc<Vault>,
        generation: u64,
    },
    /// The machine is on duty and this build cannot run it.
    Refused(Unavailable),
}

struct Shared {
    slot: Mutex<Slot>,
    /// Where the engine in the slot sends a document (D370) — written with
    /// the slot, under its lock, and read with it, so an engine handed out
    /// and the destination said of it are always one slot's.
    whereto: Mutex<Option<Whereto>>,
    /// Jobs and checks running now, through any handle or the page.
    busy: AtomicUsize,
    /// The same, by who holds the engine ([`Use::index`]) — what the main
    /// window's **Unload** says it waits for (D801).
    uses: [AtomicUsize; 3],
    /// An unload the host has begun and not seen land (D803): its latch,
    /// whose sender goes when the model is out of memory. Locked around
    /// every count into `busy`, so a job is either counted before the host
    /// looks — and nothing is unloaded — or finds the latch and waits for
    /// it before it asks the engine anything.
    unloading: Mutex<Option<flume::Receiver<()>>>,
    events: flume::Sender<Event>,
    /// Where every engine that takes the slot tells its loads, and the
    /// end the host listens on (F1).
    loads: flume::Sender<(u64, LoadProgress)>,
    load_inbox: flume::Receiver<(u64, LoadProgress)>,
    /// Which engine is in the slot, counted: every report carries the
    /// number of the engine that made it, and one from an engine the slot
    /// let go of is not the current load's (L6).
    engines: std::sync::atomic::AtomicU64,
    /// What a price needs to know about the engine in the slot.
    pace: Mutex<Pace>,
    /// Told whenever the slot changes — the batch queue, whose hold lifts
    /// when the duty does (E4-6b, R1).
    watchers: Mutex<Vec<Watcher>>,
    /// A change of duty the host deferred while a job ran, not landed yet
    /// (D395): the batch queue starts no item on the engine leaving.
    swap_pending: std::sync::atomic::AtomicBool,
}

/// One thing told when the slot changes. Called on whichever thread
/// changed it, after the slot's lock is let go: it must not block.
type Watcher = Box<dyn Fn() + Send + Sync>;

/// What a surface needs to price a job before it runs (D61), read from any
/// thread.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Pace {
    /// Who rewrites, as far as the effort and the price go. `None` while
    /// nothing is on duty.
    pub executor: Option<Executor>,
    /// Tokens a second, as the last Check measured them on the engine now
    /// in the slot. `None` before a Check, after another model or
    /// endpoint arrives, and when the Check had nothing to time — never a
    /// guess, and never another engine's figure.
    pub tokens_per_second: Option<f32>,
}

/// The executor of a performer (D61): the machine with a non-CPU backend
/// registered offloads every layer (`LoadParams::n_gpu_layers` is `-1`),
/// so it is `LocalGpu`; the machine otherwise — **including not yet
/// known** — is `LocalCpu`, because fewer calls is the cheaper mistake;
/// an endpoint is an `Endpoint`, wherever it is. A Strata engine is
/// `LocalGpu`: it runs on the graphics card or not at all (D878).
pub fn executor_of(performer: &Performer, gpu: Option<bool>) -> Executor {
    match performer {
        Performer::Machine(_) if gpu == Some(true) => Executor::LocalGpu,
        Performer::Machine(_) => Executor::LocalCpu,
        Performer::Strata(_) => Executor::LocalGpu,
        Performer::Endpoint(_) => Executor::Endpoint,
    }
}

/// A way to the engine on duty from any thread — `Send + Sync + Clone`.
///
/// Every job through it is counted as busy and announced to the host as
/// [`Event::JobStarted`] and [`Event::JobEnded`], so a job from the MCP
/// server and a job from a window are one policy over one model.
#[derive(Clone)]
pub struct EngineHandle {
    shared: Arc<Shared>,
}

impl std::fmt::Debug for EngineHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EngineHandle")
            .field("busy", &self.busy())
            .finish_non_exhaustive()
    }
}

/// A job's hold on the engine: counted busy and announced from the moment
/// it is taken until it is dropped — also when the job's thread ends half
/// way, because a drop is the one thing that always happens.
struct Held(Arc<Shared>, Use);

impl Held {
    /// Count first, then announce: the host deciding on `JobStarted` must
    /// already see the job as running. With the latch of an unload on its
    /// way, which the job waits for before it asks the engine anything
    /// (D803).
    fn enter(shared: Arc<Shared>, using: Use) -> (Self, Option<flume::Receiver<()>>) {
        let latch = count_in(&shared, using);
        let _ = shared.events.send(Event::JobStarted);
        (Held(shared, using), latch)
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        count_out(&self.0, self.1);
        let _ = self.0.events.send(Event::JobEnded);
    }
}

/// Count `using` in, under the lock an unload is begun under (D803), and
/// hand back the latch of an unload already on its way, if one is.
fn count_in(shared: &Shared, using: Use) -> Option<flume::Receiver<()>> {
    let unloading = shared
        .unloading
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    shared.busy.fetch_add(1, Ordering::SeqCst);
    shared.uses[using.index()].fetch_add(1, Ordering::SeqCst);
    unloading.clone()
}

/// Count `using` out.
fn count_out(shared: &Shared, using: Use) {
    shared.uses[using.index()].fetch_sub(1, Ordering::SeqCst);
    shared.busy.fetch_sub(1, Ordering::SeqCst);
}

/// An unload under way (D803): while it lives, a job counted in waits for
/// it; dropped once the engine's unload has returned — or with its task, if
/// the application quits first — it clears its latch and lets them go.
struct Landing {
    shared: Arc<Shared>,
    latch: flume::Receiver<()>,
    /// Dropped after `drop` has cleared the latch: every waiter then goes on.
    _done: flume::Sender<()>,
}

impl Drop for Landing {
    fn drop(&mut self) {
        let mut unloading = self
            .shared
            .unloading
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if unloading
            .as_ref()
            .is_some_and(|now| now.same_channel(&self.latch))
        {
            *unloading = None;
        }
    }
}

impl EngineHandle {
    /// A handle with nothing on duty, and the receiving end of its events —
    /// which [`EngineHost::new`] takes. For a test; the application builds
    /// [`EngineHandle::starting`].
    #[cfg(test)]
    pub fn new() -> (EngineHandle, flume::Receiver<Event>) {
        Self::holding(Slot::Nothing)
    }

    /// The handle the application builds at launch: until its host first
    /// decides — once the models scan and the backends have landed —
    /// whoever asks is told the engine is starting, not that nothing is on
    /// duty (F26, D746). The batch queue holds on it and the MCP server
    /// refuses with it, each in its own words.
    pub fn starting() -> (EngineHandle, flume::Receiver<Event>) {
        Self::holding(Slot::Starting)
    }

    fn holding(slot: Slot) -> (EngineHandle, flume::Receiver<Event>) {
        let (events, inbox) = flume::unbounded();
        let (loads, load_inbox) = flume::unbounded();
        (
            EngineHandle {
                shared: Arc::new(Shared {
                    slot: Mutex::new(slot),
                    whereto: Mutex::new(None),
                    busy: AtomicUsize::new(0),
                    uses: Default::default(),
                    unloading: Mutex::new(None),
                    events,
                    loads,
                    load_inbox,
                    engines: std::sync::atomic::AtomicU64::new(0),
                    pace: Mutex::new(Pace::default()),
                    watchers: Mutex::new(Vec::new()),
                    swap_pending: std::sync::atomic::AtomicBool::new(false),
                }),
            },
            inbox,
        )
    }

    /// How many jobs are running now.
    pub fn busy(&self) -> usize {
        self.shared.busy.load(Ordering::SeqCst)
    }

    /// Who holds the engine now, the first of [`Use::ALL`] that does — or
    /// `None` when nobody does (D801). The count every holder is counted
    /// into, read from any thread; never a guess from what a window shows.
    pub fn in_use(&self) -> Option<Use> {
        Use::ALL
            .into_iter()
            .find(|using| self.shared.uses[using.index()].load(Ordering::SeqCst) > 0)
    }

    /// Begin an unload, unless a job holds the engine (D803): looked at
    /// under the lock every job is counted in under, so a job either
    /// counted itself first — and this refuses — or will find the latch and
    /// wait for the unload to land. Hold the answer until the engine's
    /// unload has returned.
    fn begin_unload(&self) -> Option<Landing> {
        let mut unloading = self
            .shared
            .unloading
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if self.shared.busy.load(Ordering::SeqCst) > 0 {
            return None;
        }
        let (done, latch) = flume::bounded(0);
        *unloading = Some(latch.clone());
        Some(Landing {
            shared: Arc::clone(&self.shared),
            latch,
            _done: done,
        })
    }

    fn slot(&self) -> Slot {
        self.shared
            .slot
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Shut the engine in the slot down — its model freed before this
    /// returns, whoever else holds the engine (D743): what the quit does
    /// before the slot is emptied. A job of the batch queue holds a clone
    /// until it ends, and a change of duty waits for it (D395), so the
    /// engine in the slot is the one any job is running on. **Blocking.**
    fn shut_down(&self) {
        if let Slot::Engine(engine) = self.slot() {
            engine.shut_down();
        }
    }

    /// Put `slot` in the slot, where it sends a document said as its own
    /// engine says it: an endpoint by its remote, a built engine by whether
    /// it runs on this machine — for a test that puts an engine there by
    /// hand; [`EngineHost::swap`] says it from the performer.
    #[cfg(test)]
    fn set(&self, slot: Slot) {
        let whereto = match &slot {
            Slot::Keyed { remote, .. } => Some(Performer::Endpoint(remote.clone()).whereto()),
            Slot::Engine(engine) if engine.info().local => Some(Whereto::Here),
            Slot::Engine(_) | Slot::Nothing | Slot::Starting | Slot::Refused(_) => None,
        };
        self.set_to(slot, whereto);
    }

    /// Put `slot` in the slot, with where its engine sends a document. An
    /// engine entering it is told where its loads are reported (F1) — here,
    /// so that no road into the slot can forget to.
    fn set_to(&self, slot: Slot, whereto: Option<Whereto>) {
        let of = self.shared.engines.fetch_add(1, Ordering::SeqCst) + 1;
        if let Slot::Engine(engine) = &slot {
            engine.watch_loads(LoadSink::new(self.shared.loads.clone(), of));
        }
        {
            let mut held = self
                .shared
                .slot
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            *held = slot;
            *self
                .shared
                .whereto
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = whereto;
        }
        for watcher in self
            .shared
            .watchers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
        {
            watcher();
        }
    }

    /// Where the engine in the slot sends a document, read off the slot —
    /// nothing built, no key read (D396).
    pub fn sends_to(&self) -> Option<Whereto> {
        self.slot_going().1
    }

    /// Whether a change of duty the host deferred while a job ran has yet
    /// to land (D395).
    pub fn swap_pending(&self) -> bool {
        self.shared.swap_pending.load(Ordering::SeqCst)
    }

    /// Say a deferred change of duty is pending, or no longer is. Every
    /// change of the flag tells whoever watches the slot, as a swap does
    /// (D454): its start, so a queue holding or asking about the engine
    /// leaving looks again — and, finding the swap on its way, still waits
    /// (D395) — and its end, so a queue that waited looks again whether or
    /// not the slot moved.
    fn set_swap_pending(&self, pending: bool) {
        let was = self.shared.swap_pending.swap(pending, Ordering::SeqCst);
        if was != pending {
            for watcher in self
                .shared
                .watchers
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .iter()
            {
                watcher();
            }
        }
    }

    /// Be told whenever the engine on duty changes — another model, an
    /// endpoint, nothing. `told` runs on the thread that changed it and
    /// must not block: the batch queue's is a channel send.
    pub fn when_changed(&self, told: impl Fn() + Send + Sync + 'static) {
        self.shared
            .watchers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(Box::new(told));
    }

    /// The executor of the engine on duty and the rate last measured on
    /// it.
    pub fn pace(&self) -> Pace {
        *self
            .shared
            .pace
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn set_pace(&self, change: impl FnOnce(&mut Pace)) {
        change(
            &mut self
                .shared
                .pace
                .lock()
                .unwrap_or_else(PoisonError::into_inner),
        );
    }

    /// The engine on duty, or why there is none.
    ///
    /// An endpoint whose key has not been read yet is built here: the key
    /// is read on a thread of its own (the read blocks), and the engine
    /// takes the slot unless another swap got there first. A refusal from
    /// the read is not kept — the next check asks the store again, which
    /// is what a keychain unlocked in the meantime needs.
    async fn engine(&self) -> Result<Arc<dyn RewriteEngine>, EngineError> {
        Ok(self.engine_going().await?.0)
    }

    /// The slot and where its engine sends a document, read together.
    fn slot_going(&self) -> (Slot, Option<Whereto>) {
        let slot = self
            .shared
            .slot
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let whereto = self
            .shared
            .whereto
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        (slot.clone(), whereto)
    }

    /// [`EngineHandle::engine`], and where **that** engine sends a
    /// document — said by the slot it came from, never by what the duty is
    /// meant to be by now (D370).
    async fn engine_going(&self) -> Result<(Arc<dyn RewriteEngine>, Option<Whereto>), EngineError> {
        let (slot, whereto) = self.slot_going();
        let engine = match slot {
            Slot::Engine(engine) => engine,
            Slot::Refused(why) => return Err(EngineError::Unavailable(why)),
            Slot::Nothing => return Err(EngineError::Unavailable(Unavailable::NothingOnDuty)),
            Slot::Starting => return Err(EngineError::Unavailable(Unavailable::Starting)),
            Slot::Keyed {
                remote,
                vault,
                generation,
            } => {
                let engine = keyed(remote, vault).await?;
                let mut slot = self
                    .shared
                    .slot
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner);
                if matches!(&*slot, Slot::Keyed { generation: now, .. } if *now == generation) {
                    let of = self.shared.engines.fetch_add(1, Ordering::SeqCst) + 1;
                    engine.watch_loads(LoadSink::new(self.shared.loads.clone(), of));
                    *slot = Slot::Engine(Arc::clone(&engine));
                }
                // Built for the remote read with `whereto`, whatever the
                // slot holds by now.
                engine
            }
        };
        Ok((engine, whereto))
    }

    /// Whether there is anything to ask — an engine, or an endpoint whose
    /// engine is built on the first ask.
    fn askable(&self) -> bool {
        matches!(self.slot(), Slot::Engine(_) | Slot::Keyed { .. })
    }

    /// What is on duty, without building it, reading a key or loading
    /// anything — for a price asked before a run, which must not load a
    /// model to answer.
    pub fn described(&self) -> Result<EngineInfo, Unavailable> {
        match self.slot() {
            Slot::Engine(engine) => Ok(engine.info()),
            Slot::Keyed { remote, .. } => Ok(Performer::Endpoint(remote).info()),
            Slot::Refused(why) => Err(why),
            Slot::Nothing => Err(Unavailable::NothingOnDuty),
            Slot::Starting => Err(Unavailable::Starting),
        }
    }

    /// The engine on duty, held for one job.
    ///
    /// Fails with [`Unavailable::NothingOnDuty`] when nothing is on duty,
    /// with the build's refusal when the machine is on duty and cannot
    /// run, and with the credential store's answer for an endpoint whose
    /// key cannot be had — and a job refused here is not a job: nothing is
    /// counted. Otherwise the job is counted busy and announced until the
    /// [`JobEngine`] is dropped, which is when the job's thread ends. A
    /// rewrite's: an item of the batch queue, or an agent's call the queue
    /// did not take ([`Use::Rewrite`]).
    pub async fn for_job(&self) -> Result<JobEngine, EngineError> {
        self.for_job_as(Use::Rewrite).await
    }

    /// [`EngineHandle::for_job`], for a holder that is not a rewrite — the
    /// Rewriting page's check and adaptation ([`Use::Template`]). An unload
    /// begun before the job was counted is waited for here, so nothing the
    /// job asks reaches the engine ahead of it (D803).
    pub async fn for_job_as(&self, using: Use) -> Result<JobEngine, EngineError> {
        let (engine, whereto) = self.engine_going().await?;
        let info = engine.info();
        let (held, latch) = Held::enter(Arc::clone(&self.shared), using);
        if let Some(latch) = latch {
            // Ends when the unload's sender goes: the model is out.
            let _ = latch.recv_async().await;
        }
        Ok(JobEngine {
            engine,
            info,
            whereto,
            _held: held,
        })
    }

    /// Whether two handles reach the same host.
    #[cfg(test)]
    pub fn reaches_the_same_host_as(&self, other: &EngineHandle) -> bool {
        Arc::ptr_eq(&self.shared, &other.shared)
    }

    /// Say a deferred change of duty is pending, or has landed — for a test
    /// of a surface that reads it (D395).
    #[cfg(test)]
    pub fn pending_swap(&self, pending: bool) {
        self.set_swap_pending(pending);
    }

    /// Say the engine in the slot sends a document to `whereto` — for a
    /// test of a surface whose fake engine stands for an endpoint.
    #[cfg(test)]
    pub fn sending_to(&self, whereto: Option<Whereto>) {
        let _slot = self
            .shared
            .slot
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        *self
            .shared
            .whereto
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = whereto;
    }

    /// A handle with `engine` on duty and no host behind it, and what it
    /// would tell a host — for a test of a surface that only needs
    /// something to ask.
    #[cfg(test)]
    pub fn serving(
        engine: Arc<dyn RewriteEngine>,
        pace: Pace,
    ) -> (EngineHandle, flume::Receiver<Event>) {
        let (handle, inbox) = EngineHandle::new();
        handle.set(Slot::Engine(engine));
        handle.set_pace(|now| *now = pace);
        (handle, inbox)
    }
}

/// The engine on duty, held by one job (E4-6a, H1).
///
/// What `wipemark_pipeline::start` is handed: a [`RewriteEngine`] whose
/// `info` was taken once, when the job took it, whose `complete` and
/// `warmup` are the engine's, and whose `unload` does nothing — when a
/// model leaves memory is the host's decision (D51), and a job that could
/// unload it would be a second policy. Holding one keeps the job counted
/// busy, so the host defers an **Unload now**, an idle timer and another
/// model until it is dropped.
pub struct JobEngine {
    engine: Arc<dyn RewriteEngine>,
    info: EngineInfo,
    /// Where this engine sends a document — the slot's word when the job
    /// took it (D370).
    whereto: Option<Whereto>,
    _held: Held,
}

impl JobEngine {
    /// Where this engine sends a document: this machine, or an endpoint's
    /// origin — `None` only for an engine a test put in the slot by hand.
    pub fn whereto(&self) -> Option<&Whereto> {
        self.whereto.as_ref()
    }
}

impl std::fmt::Debug for JobEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JobEngine")
            .field("model", &self.info.model_id)
            .field("local", &self.info.local)
            .finish_non_exhaustive()
    }
}

#[async_trait]
impl RewriteEngine for JobEngine {
    fn info(&self) -> EngineInfo {
        self.info.clone()
    }

    async fn complete(
        &self,
        req: ChatRequest,
        sink: TokenSink,
        cancel: CancellationToken,
    ) -> Result<Completion, EngineError> {
        self.engine.complete(req, sink, cancel).await
    }

    async fn warmup(&self) -> Result<(), EngineError> {
        self.engine.warmup().await
    }

    /// Nothing: the host unloads, by its policy, after the job lets go.
    async fn unload(&self) {}

    /// Nothing: the engine inside was told where its loads go when it took
    /// the slot, and a job does not get to move that.
    fn watch_loads(&self, _sink: LoadSink) {}
}

/// The batch queue's engine (R1, E4-6b): the engine on duty when an item
/// **starts** — whatever the person chose by then — taken through
/// [`EngineHandle::for_job`], so the item is counted busy for its whole
/// length and an **Unload now** or another model waits for it (D51). Asked
/// on the queue's own thread, which may block on a key read; nothing on
/// duty, or a refusal, is the queue's hold rather than the item's failure.
impl wipemark_queue::EngineSource for EngineHandle {
    /// The engine, and where **it** sends a document (D370): what the
    /// queue checks an item's consent against — so an engine a deferred
    /// swap left in the slot is said as what it is.
    fn for_item(&self) -> Result<wipemark_queue::Handed, Unavailable> {
        match wipemark_pipeline::block_on(self.for_job()) {
            Ok(job) => Ok(wipemark_queue::Handed {
                whereto: job.whereto().cloned(),
                engine: Arc::new(job),
            }),
            Err(EngineError::Unavailable(why)) => Err(why),
            // `for_job` refuses only with `Unavailable` today; anything else
            // is still "no engine for this item", said in the engine's words.
            Err(other) => Err(Unavailable::LoadFailed {
                detail: other.to_string(),
            }),
        }
    }

    /// Where the slot's engine sends a document, read off the slot — no
    /// engine built, no key read (D396).
    fn whereto(&self) -> Option<Whereto> {
        self.sends_to()
    }

    /// A deferred change of duty not landed yet (D395).
    fn settling(&self) -> bool {
        self.swap_pending()
    }
}

/// An endpoint's engine, with its key read from the credential store on a
/// thread of its own — never on an executor's, because the read blocks.
async fn keyed(remote: Remote, vault: Arc<Vault>) -> Result<Arc<dyn RewriteEngine>, EngineError> {
    let Some(account) = remote.account.clone() else {
        return duty::engine_for(&Performer::Endpoint(remote), &LocalOptions::default(), None);
    };
    let (reply, answer) = flume::bounded(1);
    std::thread::Builder::new()
        .name("wipemark-key".to_owned())
        .spawn(move || {
            let _ = reply.send(vault.get(&account));
        })
        .map_err(|error| {
            EngineError::Unavailable(Unavailable::KeyUnreadable {
                reason: error.to_string(),
            })
        })?;
    let read = answer.recv_async().await.map_err(|_| {
        EngineError::Unavailable(Unavailable::KeyUnreadable {
            reason: "the read stopped".to_owned(),
        })
    })?;
    match read {
        Ok(Some(key)) => {
            let engine = duty::engine_for(
                &Performer::Endpoint(remote.clone()),
                &LocalOptions::default(),
                Some(key),
            )?;
            tracing::info!(
                model = remote.model,
                origin = remote.origin,
                "the endpoint's key was read and its engine built"
            );
            Ok(engine)
        }
        Ok(None) => {
            tracing::info!(
                origin = remote.origin,
                "no key is stored for the endpoint on duty"
            );
            Err(EngineError::Unavailable(Unavailable::NoKey))
        }
        Err(error) => {
            // The store's words, never the account's contents.
            tracing::warn!(%error, "could not read the endpoint's key");
            Err(EngineError::Unavailable(Unavailable::KeyUnreadable {
                reason: error.to_string(),
            }))
        }
    }
}

/// What the engine is built for, as far as rebuilding it is concerned.
///
/// Not the [`Performer`]: its `fit` moves when the host probe lands, and a
/// resident model reloaded because a verdict about it was refreshed would
/// be gigabytes read for nothing.
#[derive(Debug, Clone, PartialEq)]
enum Wanted {
    Nobody,
    /// Every endpoint setting, the profile among them — and how many times
    /// a key was saved or forgotten, because the same account can hold a
    /// different key than the one the engine was built with.
    Endpoint {
        remote: Remote,
        key_saves: u64,
    },
    Machine {
        id: String,
        weights: PathBuf,
        ctx: u32,
        lock: bool,
        available_mb: Option<u64>,
        /// The draft that goes beside it (E2-dflash2): the row turned on or
        /// off, or the draft downloaded or removed, is another engine.
        draft: Option<PathBuf>,
    },
    /// A Strata engine, by its run configuration and the model it names
    /// (D878): another file, or another name, is another engine; the rest of
    /// the file is read when it starts.
    Strata {
        config: PathBuf,
        kind: wipemark_engine::strata::Kind,
        model_name: Option<String>,
    },
}

/// What the host reads off the preferences.
#[derive(Debug, Clone)]
struct Reading {
    performer: Option<Performer>,
    options: LocalOptions,
    policy: LocalPolicy,
    /// Whether the duty can be known yet.
    known: bool,
    /// Keys saved or forgotten so far — see [`Wanted::Endpoint`].
    key_saves: u64,
}

impl Reading {
    fn of(preferences: &Preferences) -> Self {
        let duty = preferences.duty(Role::Rewrite);
        Reading {
            performer: duty.performer().cloned(),
            options: preferences.local_options(),
            policy: preferences.local_policy(),
            known: preferences.models_scanned(),
            key_saves: preferences.key_saves(),
        }
    }

    fn wanted(&self) -> Wanted {
        match &self.performer {
            None => Wanted::Nobody,
            Some(Performer::Endpoint(remote)) => Wanted::Endpoint {
                remote: remote.clone(),
                key_saves: self.key_saves,
            },
            Some(Performer::Machine(local)) => Wanted::Machine {
                id: local.id.clone(),
                weights: local.weights.clone(),
                ctx: local.ctx,
                lock: self.options.lock,
                available_mb: duty::available_mb(self.options.host, self.options.gpu),
                draft: local.draft.beside().map(|draft| draft.weights.clone()),
            },
            Some(Performer::Strata(strata)) => Wanted::Strata {
                config: strata.config.clone(),
                kind: strata.kind,
                model_name: strata.model_name.clone(),
            },
        }
    }
}

/// The host, while the application runs.
pub struct Hosted(pub Entity<EngineHost>);

impl Global for Hosted {}

/// Owns the one loaded engine and applies the keep policy.
///
/// An entity held in a [`Hosted`] global — the arrangement the tray uses
/// — because three surfaces with no handle on each other read it: the
/// status bar, the Engine page and the menu bar.
pub struct EngineHost {
    handle: EngineHandle,
    /// Where an endpoint's key is read from, when it takes one.
    vault: Arc<Vault>,
    started: bool,
    /// What the preferences said last.
    reading: Option<Reading>,
    /// What the engine in the slot was built for.
    built_for: Wanted,
    /// The display name of the model the engine in the slot loads.
    model: Option<String>,
    loaded: Loaded,
    /// The wall-clock time the model was loaded at, for the page.
    loaded_at: Option<chrono::DateTime<chrono::Local>>,
    /// Bumped by every load, unload and swap: an answer from a load that
    /// was overtaken is dropped rather than believed.
    generation: u64,
    /// The idle timer, while it is armed. Dropping it disarms it.
    idle: Option<Task<()>>,
    /// Events held until the running job ends (rule 10).
    deferred: Vec<Event>,
    /// How much of the weights the load under way has read, 0 to 1, or
    /// `None` when no load is under way (F1).
    loading: Option<f32>,
    /// What the last load said of the draft asked to go beside the model
    /// (E2-dflash2): `None` when it asked for none, or has not said yet.
    draft: Option<Result<(), DraftRefusal>>,
    check: Check,
    /// The observer of the preferences, while there is one.
    preferences: Option<Subscription>,
    _quit: Subscription,
}

impl EngineHost {
    /// Build the host and start listening to its handles.
    pub fn new(
        preferences: Entity<Preferences>,
        handle: EngineHandle,
        inbox: flume::Receiver<Event>,
        cx: &mut Context<Self>,
    ) -> Self {
        let vault = preferences.read(cx).vault();
        let mut host = Self::listening(handle, inbox, vault, cx);
        host.preferences = Some(cx.observe(&preferences, |host, preferences, cx| {
            let reading = Reading::of(preferences.read(cx));
            host.preferences_moved(reading, cx);
        }));
        let reading = Reading::of(preferences.read(cx));
        host.preferences_moved(reading, cx);
        host
    }

    /// The host, listening to its handles and to the application's quit,
    /// and to no preferences yet: [`EngineHost::new`] adds those, and a
    /// test feeds readings itself.
    fn listening(
        handle: EngineHandle,
        inbox: flume::Receiver<Event>,
        vault: Arc<Vault>,
        cx: &Context<Self>,
    ) -> Self {
        let quit = cx.on_app_quit(|host: &mut Self, _| {
            // The model goes first, whoever holds the engine: a job of the
            // batch queue running now holds a clone, and the slot's drop
            // would then not be the last — the process reached `exit` with
            // a model on the GPU, which Metal's teardown aborts on (D743,
            // F31). The job is told `Stopped` and its item waits for the
            // next open with its decided chunks. Then the engine goes with
            // the slot; the last reference's drop stops the worker and waits
            // for it (D96, E2-4). Here, in the handler and not its future:
            // AppKit's terminate runs the handlers and then `exit`.
            host.handle.shut_down();
            host.handle.set_to(Slot::Nothing, None);
            host.loading = None;
            host.idle = None;
            async {}
        });
        cx.spawn(async move |host, cx| {
            while let Ok(event) = inbox.recv_async().await {
                if host.update(cx, |host, cx| host.on(event, cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
        let loads = handle.shared.load_inbox.clone();
        cx.spawn(async move |host, cx| {
            while let Ok((of, told)) = loads.recv_async().await {
                if host
                    .update(cx, |host, cx| host.load_told(of, told, cx))
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();

        Self {
            handle,
            vault,
            started: false,
            reading: None,
            built_for: Wanted::Nobody,
            model: None,
            loaded: Loaded::No,
            loaded_at: None,
            generation: 0,
            idle: None,
            deferred: Vec::new(),
            loading: None,
            draft: None,
            check: Check::Idle,
            preferences: None,
            _quit: quit,
        }
    }

    pub fn loaded(&self) -> &Loaded {
        &self.loaded
    }

    /// Whether anything holds the engine now — the count the Unload reads
    /// (D801), and an update's gate (D788): a rewrite, an agent's, a Check,
    /// a template's check.
    pub fn held(&self) -> bool {
        self.handle.in_use().is_some() || self.handle.busy() > 0
    }

    /// How much of the weights the load under way has read, from 0 to 1 —
    /// `None` while no load is under way (F1). A load a Check or a job
    /// asked for counts as much as one the policy asked for.
    pub fn load_progress(&self) -> Option<f32> {
        self.loading
    }

    /// One report from the engine's load. A repaint only when the whole
    /// percent moves, or the load starts or ends: the engine already paces
    /// its reports, and a window has nothing new to draw between two of
    /// the same percent.
    fn load_told(&mut self, of: u64, told: LoadProgress, cx: &mut Context<Self>) {
        // From an engine the slot has let go of: its abandoned load says
        // nothing about the current one's (L6).
        if of != self.handle.shared.engines.load(Ordering::SeqCst) {
            return;
        }
        let before = self.loading.map(percent);
        self.loading = match told {
            // A load starting forgets what the last one said of a draft.
            LoadProgress::Reading(fraction) => {
                if self.loading.is_none() {
                    self.draft = None;
                }
                Some(fraction.clamp(0.0, 1.0))
            }
            LoadProgress::Draft(outcome) => {
                self.draft = Some(outcome);
                cx.notify();
                return;
            }
            LoadProgress::Ended => None,
        };
        if self.loading.map(percent) != before {
            cx.notify();
        }
    }

    /// What the load of the model in memory said of its draft
    /// (E2-dflash2): `Ok` when the draft decodes beside it, the refusal
    /// when it was loaded alone — and `None` while nothing is loaded, or
    /// the load asked for no draft. The Models card of the model on duty
    /// says it.
    pub fn draft_outcome(&self) -> Option<Result<(), DraftRefusal>> {
        if matches!(self.loaded, Loaded::Yes { .. }) {
            self.draft
        } else {
            None
        }
    }

    /// When the model was loaded, on the wall clock.
    pub fn loaded_at(&self) -> Option<chrono::DateTime<chrono::Local>> {
        self.loaded_at
    }

    /// The display name of the model the engine on duty loads.
    pub fn model(&self) -> Option<&str> {
        self.model.as_deref()
    }

    /// Whether an engine is on duty — the machine's, which can load, or an
    /// endpoint's — so that a check has something to ask.
    pub fn can_check(&self) -> bool {
        self.handle.askable()
    }

    /// Why the duty has no engine, when it has a refusal in its place.
    pub fn refused(&self) -> Option<Unavailable> {
        match self.handle.slot() {
            Slot::Refused(why) => Some(why),
            Slot::Nothing | Slot::Starting | Slot::Engine(_) | Slot::Keyed { .. } => None,
        }
    }

    /// Whether the engine on duty is an endpoint's.
    fn serves_an_endpoint(&self) -> bool {
        matches!(self.built_for, Wanted::Endpoint { .. })
    }

    pub fn check(&self) -> &Check {
        &self.check
    }

    /// The preferences moved: decide whether that is an event.
    fn preferences_moved(&mut self, reading: Reading, cx: &mut Context<Self>) {
        if !self.started {
            if !reading.known {
                return;
            }
            self.started = true;
            self.reading = Some(reading);
            self.on(Event::Started, cx);
            return;
        }
        let before = self.reading.replace(reading.clone());
        let keep_moved = before
            .as_ref()
            .is_none_or(|before| before.policy.keep() != reading.policy.keep());
        if keep_moved {
            self.on(Event::KeepChanged, cx);
        }
        if reading.wanted() != self.built_for {
            // A deferred swap is still pending: deciding again would only
            // queue the same event twice.
            if !self.deferred.contains(&Event::DutyChanged) {
                self.on(Event::DutyChanged, cx);
            }
        } else {
            // The same engine, and perhaps a fact about the machine it runs
            // on that was not known when it was built: the backends land
            // after the scan, and with them whether a GPU takes the layers.
            self.publish_executor();
        }
    }

    /// Say which executor the engine in the slot is, from the reading it
    /// was built for — leaving the measured rate alone.
    fn publish_executor(&self) {
        let executor = self.reading.as_ref().and_then(|reading| {
            reading
                .performer
                .as_ref()
                .map(|performer| executor_of(performer, reading.options.gpu))
        });
        self.handle.set_pace(|pace| pace.executor = executor);
    }

    /// One event through the policy.
    fn on(&mut self, event: Event, cx: &mut Context<Self>) {
        if !self.started {
            return;
        }
        let busy = self.handle.busy() > 0;
        self.decide_and_run(event, busy, cx);
        // A job just ended and nothing else runs: what waited for it is
        // decided again now.
        if event == Event::JobEnded && self.handle.busy() == 0 {
            for deferred in std::mem::take(&mut self.deferred) {
                self.on(deferred, cx);
            }
            // After the swap, never before: the queue looks again only once
            // the engine it would be handed is the new one (D395).
            if !self.deferred.contains(&Event::DutyChanged) {
                self.handle.set_swap_pending(false);
            }
        }
        cx.notify();
    }

    /// Decide `event` with `busy` as read, and carry the actions out — up to
    /// an unload a job got in ahead of (D803): a job counted itself between
    /// the read and the unload, so nothing was unloaded, the rest is not
    /// carried out, and the event is decided again with the job counted:
    /// deferred, dropped or refused, as the rules say for a busy engine.
    /// Its own start and end are still on their way to [`EngineHost::on`].
    fn decide_and_run(&mut self, event: Event, busy: bool, cx: &mut Context<Self>) {
        let keep = self
            .reading
            .as_ref()
            .map_or(LocalPolicy::default(), |reading| reading.policy)
            .keep();
        let actions = decide(&keep, &self.loaded, busy, event);
        tracing::debug!(?event, ?actions, busy, "engine host");
        for action in actions {
            if !self.execute(action, cx) {
                tracing::info!(
                    ?event,
                    "a job took the engine before its unload began; nothing was unloaded"
                );
                if !busy {
                    self.decide_and_run(event, true, cx);
                }
                return;
            }
        }
    }

    /// Carry one action out. `false` only for an unload a job got in ahead
    /// of, which did nothing (D803).
    fn execute(&mut self, action: Action, cx: &Context<Self>) -> bool {
        match action {
            Action::Nothing => {}
            Action::Defer(event) => {
                if event == Event::DutyChanged {
                    self.handle.set_swap_pending(true);
                }
                if !self.deferred.contains(&event) {
                    self.deferred.push(event);
                }
            }
            Action::DisarmIdle => self.idle = None,
            Action::ArmIdle(idle) => {
                self.idle = Some(cx.spawn(async move |host, cx| {
                    cx.background_executor().timer(idle).await;
                    host.update(cx, |host, cx| {
                        host.idle = None;
                        host.on(Event::IdleElapsed, cx);
                    })
                    .ok();
                }));
            }
            Action::Swap => self.swap(),
            Action::Load => self.load(cx),
            Action::Unload => return self.unload(cx),
        }
        true
    }

    /// Build the engine for the duty as it stands.
    ///
    /// An endpoint whose provider sends a key is not built yet: the slot
    /// holds it with the vault, and the first check or job reads the key
    /// and builds it ([`EngineHandle::engine`]).
    fn swap(&mut self) {
        self.generation += 1;
        let Some(reading) = self.reading.clone() else {
            return;
        };
        let wanted = reading.wanted();
        let (slot, model) = match &reading.performer {
            None => (Slot::Nothing, None),
            Some(Performer::Endpoint(remote)) if remote.account.is_some() => {
                tracing::info!(
                    model = remote.model,
                    origin = remote.origin,
                    "an endpoint is on duty; its key is read when it is first asked"
                );
                (
                    Slot::Keyed {
                        remote: remote.clone(),
                        vault: Arc::clone(&self.vault),
                        generation: self.generation,
                    },
                    None,
                )
            }
            Some(performer) => {
                let model = match performer {
                    Performer::Machine(local) => Some(local.display.clone()),
                    Performer::Strata(strata) => Some(strata.model_id()),
                    Performer::Endpoint(_) => None,
                };
                (built(performer, &reading.options), model)
            }
        };
        // Where the engine sends a document is the performer's, put in the
        // slot with it (D370).
        let whereto = reading.performer.as_ref().map(Performer::whereto);
        self.handle.set_to(slot, whereto);
        // Another engine: a rate measured on the last one says nothing
        // about this one.
        self.handle.set_pace(|pace| pace.tokens_per_second = None);
        self.publish_executor();
        self.built_for = wanted;
        self.model = model;
        self.loaded = Loaded::No;
        self.loaded_at = None;
        // The engine let go of takes its load with it: what it read says
        // nothing about the next one's, and since L6 its later reports —
        // the end included — are dropped, so nothing else would clear the
        // bar (A3).
        self.loading = None;
        // A finished check spoke for the engine just replaced; under
        // another endpoint or model it would be a result nobody asked
        // this one for. A running one ends on its own and says so.
        if matches!(self.check, Check::Done(_)) {
            self.check = Check::Idle;
        }
    }

    fn load(&mut self, cx: &Context<Self>) {
        // An endpoint has nothing to load: nothing on the other side is ours
        // to keep, so nothing is ever "loaded" and no timer is armed for it.
        if self.serves_an_endpoint() {
            return;
        }
        match self.handle.slot() {
            Slot::Engine(engine) => {
                if self.loaded.holds() {
                    return;
                }
                self.generation += 1;
                let generation = self.generation;
                self.loaded = Loaded::Loading;
                let latch = self
                    .handle
                    .shared
                    .unloading
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .clone();
                cx.spawn(async move |host, cx| {
                    // An unload still on its way reaches the engine first,
                    // or this load would be undone behind it (D803).
                    if let Some(latch) = latch {
                        let _ = latch.recv_async().await;
                    }
                    let started = Instant::now();
                    let result = engine.warmup().await;
                    let elapsed_ms = started.elapsed().as_millis();
                    let resident_mb = match result {
                        Ok(()) => {
                            cx.background_executor()
                                .spawn(async { resident_mb() })
                                .await
                        }
                        Err(_) => None,
                    };
                    host.update(cx, |host, cx| {
                        host.load_said(generation, result, resident_mb, elapsed_ms, cx);
                    })
                    .ok();
                })
                .detach();
            }
            Slot::Refused(why) => self.loaded = Loaded::Failed(why),
            Slot::Nothing | Slot::Starting | Slot::Keyed { .. } => self.loaded = Loaded::No,
        }
    }

    fn load_said(
        &mut self,
        generation: u64,
        result: Result<(), EngineError>,
        resident_mb: Option<u64>,
        elapsed_ms: u128,
        cx: &mut Context<Self>,
    ) {
        if generation != self.generation {
            tracing::debug!("a load answered after it was overtaken; ignored");
            return;
        }
        self.loaded = match result {
            Ok(()) => {
                tracing::info!(elapsed_ms, ?resident_mb, "local model loaded");
                self.loaded_at = Some(chrono::Local::now());
                Loaded::Yes {
                    since: Instant::now(),
                    resident_mb,
                }
            }
            Err(error) => {
                tracing::warn!(%error, "the local model could not be loaded");
                Loaded::Failed(unavailable_of(error))
            }
        };
        cx.notify();
    }

    /// Drop the model from memory — unless a job counted itself in since
    /// the policy decided, which this sees under the job's own lock and
    /// answers `false` to, unloading nothing (D803).
    fn unload(&mut self, cx: &Context<Self>) -> bool {
        let landing = match self.handle.slot() {
            Slot::Engine(engine) => match self.handle.begin_unload() {
                Some(landing) => Some((engine, landing)),
                None => return false,
            },
            Slot::Nothing | Slot::Starting | Slot::Keyed { .. } | Slot::Refused(_) => None,
        };
        self.generation += 1;
        self.loaded = Loaded::No;
        self.loaded_at = None;
        if let Some((engine, landing)) = landing {
            cx.spawn(async move |_, _| {
                engine.unload().await;
                // The model is out: a job that waited goes on.
                drop(landing);
            })
            .detach();
        }
        true
    }

    /// **Unload now**, from the page or the menu bar.
    pub fn unload_now(&mut self, cx: &mut Context<Self>) {
        self.on(Event::UnloadAsked, cx);
    }

    /// What the main window offers to unload (F36, D800, D801): read off
    /// who the preferences put on duty, what is in memory and who holds the
    /// engine now.
    pub fn unload_offer(&self) -> UnloadOffer {
        // A Strata engine's process holds the card's memory as a model on
        // this machine holds RAM: unloading it ends the process (D878).
        let machine = matches!(
            self.reading
                .as_ref()
                .and_then(|reading| reading.performer.as_ref()),
            Some(Performer::Machine(_) | Performer::Strata(_))
        );
        unload_offer(machine, &self.loaded, self.handle.in_use())
    }

    /// The main window's **Unload** (F36, D802): through the policy, as
    /// [`Event::UnloadIfUnused`] — the model out of memory when nothing
    /// holds the engine, and nothing at all when something does. The duty,
    /// the chosen model and every preference stay as they are; the next
    /// job loads the model again as the keep policy says.
    pub fn unload_unused(&mut self, cx: &mut Context<Self>) -> Unloaded {
        if !matches!(self.loaded, Loaded::Yes { .. }) {
            return Unloaded::NothingLoaded;
        }
        let model = self.model.clone();
        self.on(Event::UnloadIfUnused, cx);
        if matches!(self.loaded, Loaded::Yes { .. }) {
            // Nobody, only when the holder let go since the policy looked;
            // a rewrite is what holds the engine nearly always.
            let using = self.handle.in_use().unwrap_or(Use::Rewrite);
            tracing::info!(
                ?model,
                using = using.id(),
                "the main window's unload was refused: the model is in use"
            );
            Unloaded::InUse(using)
        } else {
            tracing::info!(?model, "the model was unloaded from the main window");
            Unloaded::Done
        }
    }

    /// **Check** (D54): load if needed, generate a few tokens from a fixed
    /// prompt, and say how long it took.
    pub fn run_check(&mut self, cx: &mut Context<Self>) {
        if matches!(self.check, Check::Running { .. }) {
            return;
        }
        match self.handle.slot() {
            Slot::Engine(_) | Slot::Keyed { .. } => {}
            Slot::Refused(why) => {
                self.check = Check::Done(CheckOutcome::Refused(why));
                cx.notify();
                return;
            }
            Slot::Nothing | Slot::Starting => return,
        }
        let handle = self.handle.clone();
        let was_loaded = matches!(self.loaded, Loaded::Yes { .. });
        let remote = self.serves_an_endpoint();
        let cancel = CancellationToken::new();
        self.check = Check::Running {
            cancel: cancel.clone(),
        };
        let latch = count_in(&self.handle.shared, Use::Check);
        self.on(Event::CheckAsked, cx);

        cx.spawn(async move |host, cx| {
            // An unload begun before the check was counted lands first
            // (D803).
            if let Some(latch) = latch {
                let _ = latch.recv_async().await;
            }
            // An endpoint that sends a key is built here, its key read on a
            // thread of its own: the first moment anything needs it.
            let outcome = match cancel.run_until_cancelled(handle.engine()).await {
                None => CheckOutcome::Cancelled,
                Some(Err(error)) => outcome_of_error(error),
                Some(Ok(engine)) => run_the_check(engine, was_loaded, remote, cancel, cx).await,
            };
            host.update(cx, |host, cx| {
                count_out(&host.handle.shared, Use::Check);
                match &outcome {
                    // The length, never the words: a log is read by
                    // whoever is debugging.
                    CheckOutcome::Answered { text, tokens, .. } => {
                        tracing::info!(text_bytes = text.len(), tokens, "check answered");
                    }
                    CheckOutcome::EndpointAnswered {
                        text,
                        pieces,
                        first_ms,
                        ..
                    } => {
                        tracing::info!(
                            text_bytes = text.len(),
                            pieces,
                            ?first_ms,
                            "the endpoint answered the check"
                        );
                    }
                    _ => {}
                }
                host.check_done(outcome);
                host.on(Event::JobEnded, cx);
            })
            .ok();
        })
        .detach();
    }

    /// A check ended: what it found, and — when it timed anything — the
    /// rate a job's price is measured by (D61, H4), this engine's until
    /// another takes the slot. A check that had nothing to time leaves the
    /// last figure alone.
    fn check_done(&mut self, outcome: CheckOutcome) {
        if let CheckOutcome::Answered {
            per_second: Some(rate),
            ..
        }
        | CheckOutcome::EndpointAnswered {
            per_second: Some(rate),
            ..
        } = &outcome
        {
            let rate = *rate;
            self.handle
                .set_pace(|pace| pace.tokens_per_second = Some(rate));
        }
        self.check = Check::Done(outcome);
    }

    /// Stop a running check.
    pub fn cancel_check(&self) {
        if let Check::Running { cancel } = &self.check {
            cancel.cancel();
        }
    }
}

/// A fraction read, as the whole percent a page shows.
pub fn percent(fraction: f32) -> u32 {
    (fraction.clamp(0.0, 1.0) * 100.0).floor() as u32
}

/// The engine for `performer`, or the refusal in its place — and a log line
/// saying which, with the model and the origin. Never an endpoint that
/// sends a key: that one is built when its key is read.
fn built(performer: &Performer, options: &LocalOptions) -> Slot {
    match duty::engine_for(performer, options, None) {
        Ok(engine) => {
            let info = engine.info();
            match performer {
                Performer::Machine(local) => tracing::info!(
                    model = info.model_id,
                    lock = options.lock,
                    available_mb = ?duty::available_mb(options.host, options.gpu),
                    draft = local.draft.beside().map(|draft| draft.id.as_str()),
                    "engine built for the rewrite duty"
                ),
                Performer::Endpoint(remote) => tracing::info!(
                    model = info.model_id,
                    origin = remote.origin,
                    on_this_machine = remote.on_this_machine,
                    "endpoint engine built for the rewrite duty"
                ),
                Performer::Strata(strata) => tracing::info!(
                    model = info.model_id,
                    config = %strata.config.display(),
                    "Strata engine built for the rewrite duty; it starts when first asked"
                ),
            }
            Slot::Engine(engine)
        }
        Err(EngineError::Unavailable(why)) => {
            tracing::info!(%why, "the rewrite duty has no engine in this build");
            Slot::Refused(why)
        }
        Err(other) => {
            tracing::warn!(%other, "the rewrite duty's engine could not be built");
            Slot::Refused(Unavailable::LoadFailed {
                detail: other.to_string(),
            })
        }
    }
}

/// The check itself, off the GPUI thread: the engine's futures wait on its
/// worker and the first-piece timer on the background executor.
async fn run_the_check(
    engine: Arc<dyn RewriteEngine>,
    was_loaded: bool,
    remote: bool,
    cancel: CancellationToken,
    cx: &gpui::AsyncApp,
) -> CheckOutcome {
    let asked = Instant::now();
    match cancel.run_until_cancelled(engine.warmup()).await {
        None => return CheckOutcome::Cancelled,
        Some(Err(error)) => return outcome_of_error(error),
        Some(Ok(())) => {}
    }
    let load_ms = (!was_loaded).then(|| millis(asked.elapsed()));

    let (sink, pieces) = flume::unbounded::<String>();
    // When the first piece arrived, and how many came: the prompt's prefill
    // is not decode speed, and a figure that included it would understate
    // the model.
    let first = cx.background_executor().spawn(async move {
        let first = pieces.recv_async().await.ok().map(|_| Instant::now());
        let mut count = u32::from(first.is_some());
        while pieces.recv_async().await.is_ok() {
            count += 1;
        }
        (first, count)
    });
    let sent = Instant::now();
    let result = engine.complete(check_request(), sink, cancel).await;
    let ended = Instant::now();
    let (first, count) = first.await;
    let rate = |units: u32| {
        first.and_then(|first| {
            let span = ended.duration_since(first).as_secs_f32();
            (units > 1 && span > 0.0).then(|| (units - 1) as f32 / span)
        })
    };
    match result {
        Ok(completion) if remote => CheckOutcome::EndpointAnswered {
            first_ms: first.map(|first| millis(first.duration_since(sent))),
            pieces: count,
            per_second: rate(count),
            text: shown(&completion.text),
        },
        Ok(completion) => CheckOutcome::Answered {
            load_ms,
            tokens: completion.tokens_out,
            per_second: rate(completion.tokens_out),
            text: shown(&completion.text),
        },
        Err(error) => outcome_of_error(error),
    }
}

fn millis(elapsed: Duration) -> u64 {
    u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
}

fn outcome_of_error(error: EngineError) -> CheckOutcome {
    match error {
        EngineError::Cancelled => CheckOutcome::Cancelled,
        EngineError::Unavailable(why) => CheckOutcome::Refused(why),
        other => CheckOutcome::Failed(other.to_string()),
    }
}

/// A load's refusal as a value the page can say.
fn unavailable_of(error: EngineError) -> Unavailable {
    match error {
        EngineError::Unavailable(why) => why,
        other => Unavailable::LoadFailed {
            detail: other.to_string(),
        },
    }
}

/// At most [`CHECK_SHOWN`] characters of a check's answer, on one line.
///
/// Every run of whitespace — a model's newlines included — is one space:
/// the answer is shown inside quotation marks in one sentence, and a
/// newline there put the closing mark on a line of its own. A cut never
/// leaves a space before the ellipsis.
fn shown(text: &str) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut shown: String = text.chars().take(CHECK_SHOWN).collect();
    if text.chars().count() > CHECK_SHOWN {
        shown.truncate(shown.trim_end().len());
        shown.push('…');
    }
    shown
}

/// This process's resident memory, in MiB, measured (D55). `None` when the
/// platform will not say — and then it is not shown at all.
pub fn resident_mb() -> Option<u64> {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

    let pid = sysinfo::get_current_pid().ok()?;
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        ProcessRefreshKind::new().with_memory(),
    );
    let bytes = system.process(pid)?.memory();
    (bytes > 0).then_some(bytes / 1_048_576)
}

/// Memory in MiB as a person reads it — the Models page's units.
pub fn memory_label(mb: u64) -> String {
    crate::models::bytes_label(mb.saturating_mul(1_048_576))
}

/// The sentence for a refusal, from the catalogue — never an epic, never
/// a feature flag. `LoadFailed`'s detail is not in it: it is llama.cpp's
/// own words, shown beside the sentence and never translated.
pub fn refusal_line(why: &Unavailable) -> String {
    t_args(refusal_message(why), &refusal_args(why))
}

/// Which catalogue sentence a refusal is.
fn refusal_message(why: &Unavailable) -> Message {
    match why {
        Unavailable::NotBuilt => Message::EngineRefusalNotBuilt,
        Unavailable::NoSuchFile { .. } => Message::EngineRefusalNoSuchFile,
        Unavailable::WouldNotFit { .. } => Message::EngineRefusalWouldNotFit,
        Unavailable::NoBackend => Message::EngineRefusalNoBackend,
        Unavailable::LoadFailed { .. } => Message::EngineRefusalLoadFailed,
        Unavailable::Stopped => Message::EngineRefusalStopped,
        Unavailable::NothingOnDuty => Message::EngineRefusalNothingOnDuty,
        Unavailable::Starting => Message::EngineRefusalStarting,
        Unavailable::Redirected {
            to_origin: Some(_), ..
        } => Message::EngineRefusalRedirected,
        Unavailable::Redirected {
            to_origin: None, ..
        } => Message::EngineRefusalRedirectedNowhere,
        Unavailable::KeyRejected { .. } => Message::EngineRefusalKeyRejected,
        Unavailable::NotFound { .. } => Message::EngineRefusalNotFound,
        Unavailable::RateLimited {
            retry_after_s: Some(_),
        } => Message::EngineRefusalRateLimitedFor,
        Unavailable::RateLimited {
            retry_after_s: None,
        } => Message::EngineRefusalRateLimited,
        Unavailable::Refused { .. } => Message::EngineRefusalRefused,
        Unavailable::KeyUnreadable { .. } => Message::EngineRefusalKeyUnreadable,
        Unavailable::NoKey => Message::EngineRefusalNoKey,
        Unavailable::KeyUnsendable(fault) => match fault {
            KeyFault::Empty => Message::EngineRefusalKeyUnsendableEmpty,
            KeyFault::NotAscii => Message::EngineRefusalKeyUnsendableNotAscii,
            KeyFault::Control => Message::EngineRefusalKeyUnsendableControl,
            KeyFault::Space => Message::EngineRefusalKeyUnsendableSpace,
        },
        Unavailable::ChatFormat(ChatRefusal::NoTemplate) => {
            Message::EngineRefusalChatFormatNoTemplate
        }
        Unavailable::ChatFormat(ChatRefusal::Unrecognised) => {
            Message::EngineRefusalChatFormatUnrecognised
        }
    }
}

/// The numbers and the path a refusal's sentence interpolates — as text,
/// so a size is never regrouped by a locale.
fn refusal_args(why: &Unavailable) -> wipemark_i18n::FluentArgs<'static> {
    match why {
        Unavailable::NoSuchFile { path } => args!("path" => path.display().to_string()),
        Unavailable::WouldNotFit { need_mb, have_mb } => args!(
            "need" => memory_label(*need_mb),
            "have" => memory_label(*have_mb),
        ),
        Unavailable::Redirected { status, to_origin } => args!(
            "status" => status.to_string(),
            "origin" => to_origin.clone().unwrap_or_default(),
        ),
        Unavailable::KeyRejected { status } | Unavailable::Refused { status, .. } => {
            args!("status" => status.to_string())
        }
        Unavailable::RateLimited {
            retry_after_s: Some(seconds),
        } => args!("seconds" => seconds.to_string()),
        Unavailable::KeyUnreadable { reason } => args!("reason" => reason.clone()),
        _ => args!(),
    }
}

/// The detail a refusal carries beside its sentence, if any: llama.cpp's
/// words, or the endpoint's own body for a 404 and an error status.
pub fn refusal_detail(why: &Unavailable) -> Option<&str> {
    match why {
        Unavailable::LoadFailed { detail }
        | Unavailable::NotFound { detail }
        | Unavailable::Refused { detail, .. } => {
            Some(detail.as_str()).filter(|detail| !detail.is_empty())
        }
        _ => None,
    }
}

/// The host, when the application has one.
pub fn hosted(cx: &App) -> Option<Entity<EngineHost>> {
    cx.try_global::<Hosted>().map(|hosted| hosted.0.clone())
}

/// Build the host over `preferences` and park it in its global.
pub fn install(
    preferences: Entity<Preferences>,
    handle: EngineHandle,
    inbox: flume::Receiver<Event>,
    cx: &mut App,
) -> Entity<EngineHost> {
    let host = cx.new(|cx| EngineHost::new(preferences, handle, inbox, cx));
    cx.set_global(Hosted(host.clone()));
    host
}

/// Poll a future that is expected to be ready without a reactor — for
/// tests that drive an engine whose futures complete on the spot, or wait
/// on a thread.
#[cfg(test)]
pub(crate) fn block_on<F: std::future::Future>(future: F) -> F::Output {
    use std::sync::Arc as StdArc;
    use std::task::{Context as TaskContext, Poll, Wake, Waker};

    struct Unpark(std::thread::Thread);
    impl Wake for Unpark {
        fn wake(self: StdArc<Self>) {
            self.0.unpark();
        }
    }

    let waker = Waker::from(StdArc::new(Unpark(std::thread::current())));
    let mut context = TaskContext::from_waker(&waker);
    let mut future = std::pin::pin!(future);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => return output,
            Poll::Pending => std::thread::park(),
        }
    }
}

#[cfg(test)]
mod tests {
    use wipemark_core::Vendor;
    use wipemark_engine::{async_trait, EngineInfo, FinishReason};

    use super::*;

    const IDLE: Duration = Duration::from_secs(15 * 60);
    const ON_DEMAND: Keep = Keep::OnDemand { idle: IDLE };

    fn yes() -> Loaded {
        Loaded::Yes {
            since: Instant::now(),
            resident_mb: Some(4_000),
        }
    }

    #[test]
    fn a_resident_model_loads_at_startup_and_an_on_demand_one_does_not() {
        let resident = decide(&Keep::Resident, &Loaded::No, false, Event::Started);
        assert!(resident.contains(&Action::Load), "{resident:?}");
        assert!(resident.contains(&Action::Swap), "{resident:?}");

        let on_demand = decide(&ON_DEMAND, &Loaded::No, false, Event::Started);
        assert!(!on_demand.contains(&Action::Load), "{on_demand:?}");
        assert!(
            on_demand.contains(&Action::Swap),
            "the engine is built either way, so a job has one to ask"
        );
    }

    #[test]
    fn the_first_job_loads_a_model_in_either_mode() {
        for keep in [ON_DEMAND, Keep::Resident] {
            for event in [Event::JobStarted, Event::CheckAsked] {
                let actions = decide(&keep, &Loaded::No, false, event);
                assert!(
                    actions.contains(&Action::Load),
                    "{keep:?} {event:?}: {actions:?}"
                );
            }
            // Already loaded: nothing to load again.
            let actions = decide(&keep, &yes(), false, Event::JobStarted);
            assert!(!actions.contains(&Action::Load), "{actions:?}");
        }
    }

    #[test]
    fn an_idle_on_demand_model_is_unloaded_and_a_resident_one_is_not() {
        // Rule 3: the end of a job arms the timer on demand, and only then.
        assert_eq!(
            decide(&ON_DEMAND, &yes(), false, Event::JobEnded),
            vec![Action::ArmIdle(IDLE)]
        );
        assert_eq!(
            decide(&Keep::Resident, &yes(), false, Event::JobEnded),
            vec![Action::Nothing]
        );
        // Rule 5: the timer unloads on demand; a stale one under resident
        // does nothing.
        assert_eq!(
            decide(&ON_DEMAND, &yes(), false, Event::IdleElapsed),
            vec![Action::Unload]
        );
        assert_eq!(
            decide(&Keep::Resident, &yes(), false, Event::IdleElapsed),
            vec![Action::Nothing]
        );
    }

    #[test]
    fn a_job_disarms_the_idle_timer() {
        for loaded in [Loaded::No, yes()] {
            for event in [Event::JobStarted, Event::CheckAsked] {
                let actions = decide(&ON_DEMAND, &loaded, false, event);
                assert_eq!(actions.first(), Some(&Action::DisarmIdle), "{actions:?}");
            }
        }
    }

    #[test]
    fn unload_now_works_in_both_modes() {
        for keep in [ON_DEMAND, Keep::Resident] {
            let actions = decide(&keep, &yes(), false, Event::UnloadAsked);
            assert!(actions.contains(&Action::Unload), "{keep:?}: {actions:?}");
            assert!(
                actions.contains(&Action::DisarmIdle),
                "{keep:?}: {actions:?}"
            );
        }
        // And resident is still the preference: the next start loads.
        assert!(decide(&Keep::Resident, &Loaded::No, false, Event::Started).contains(&Action::Load));
    }

    #[test]
    fn another_model_swaps_and_a_resident_one_comes_back() {
        assert_eq!(
            decide(&Keep::Resident, &yes(), false, Event::DutyChanged),
            vec![
                Action::DisarmIdle,
                Action::Unload,
                Action::Swap,
                Action::Load
            ]
        );
        assert_eq!(
            decide(&ON_DEMAND, &yes(), false, Event::DutyChanged),
            vec![Action::DisarmIdle, Action::Unload, Action::Swap]
        );
        // Nothing loaded: nothing to unload, and a resident one loads.
        assert_eq!(
            decide(&Keep::Resident, &Loaded::No, false, Event::DutyChanged),
            vec![Action::DisarmIdle, Action::Swap, Action::Load]
        );
    }

    #[test]
    fn switching_to_resident_loads_and_switching_back_arms_the_timer() {
        let to_resident = decide(&Keep::Resident, &Loaded::No, false, Event::KeepChanged);
        assert!(to_resident.contains(&Action::Load), "{to_resident:?}");
        let already = decide(&Keep::Resident, &yes(), false, Event::KeepChanged);
        assert!(!already.contains(&Action::Load), "{already:?}");

        assert_eq!(
            decide(&ON_DEMAND, &yes(), false, Event::KeepChanged),
            vec![Action::ArmIdle(IDLE)]
        );
        // Not loaded: no timer to arm.
        assert_eq!(
            decide(&ON_DEMAND, &Loaded::No, false, Event::KeepChanged),
            vec![Action::Nothing]
        );
    }

    #[test]
    fn a_failed_load_is_not_retried_by_a_timer() {
        let failed = Loaded::Failed(Unavailable::WouldNotFit {
            need_mb: 9000,
            have_mb: 8000,
        });
        for keep in [ON_DEMAND, Keep::Resident] {
            let actions = decide(&keep, &failed, false, Event::IdleElapsed);
            assert!(!actions.contains(&Action::Load), "{keep:?}: {actions:?}");
            assert_eq!(actions, vec![Action::Nothing]);
        }
        // An explicit request does try again.
        assert!(decide(&ON_DEMAND, &failed, false, Event::CheckAsked).contains(&Action::Load));
        assert!(decide(&Keep::Resident, &failed, false, Event::Started).contains(&Action::Load));
        assert!(decide(&Keep::Resident, &failed, false, Event::DutyChanged).contains(&Action::Load));
    }

    #[test]
    fn nothing_is_unloaded_under_a_running_decode() {
        for keep in [ON_DEMAND, Keep::Resident] {
            for event in [
                Event::UnloadAsked,
                Event::UnloadIfUnused,
                Event::DutyChanged,
                Event::IdleElapsed,
                Event::KeepChanged,
            ] {
                let actions = decide(&keep, &yes(), true, event);
                assert!(
                    !actions.contains(&Action::Unload) && !actions.contains(&Action::Swap),
                    "{keep:?} {event:?} under a running job: {actions:?}"
                );
            }
            // Deferred, not dropped: the button press and the new model
            // are decided again when the job ends.
            assert!(decide(&keep, &yes(), true, Event::UnloadAsked)
                .contains(&Action::Defer(Event::UnloadAsked)));
            assert!(decide(&keep, &yes(), true, Event::DutyChanged)
                .contains(&Action::Defer(Event::DutyChanged)));
        }
    }

    /// Rule 11 (D802): the main window's Unload unloads a held model that
    /// nothing is using, in either mode — and under a running job does
    /// nothing at all, not even later: its button is greyed then, and a
    /// press that lost the race to a job is not carried out when the job
    /// ends. Red with the `busy` test taken out of the arm, or with a
    /// `Defer` put in its place.
    #[test]
    fn the_main_windows_unload_is_refused_under_a_job_and_never_deferred() {
        for keep in [ON_DEMAND, Keep::Resident] {
            assert_eq!(
                decide(&keep, &yes(), false, Event::UnloadIfUnused),
                vec![Action::DisarmIdle, Action::Unload],
                "{keep:?}"
            );
            assert_eq!(
                decide(&keep, &yes(), true, Event::UnloadIfUnused),
                vec![Action::Nothing],
                "{keep:?}: under a running job"
            );
            assert_eq!(
                decide(&keep, &Loaded::No, false, Event::UnloadIfUnused),
                vec![Action::Nothing],
                "{keep:?}: nothing loaded"
            );
        }
    }

    /// D800: the button is there only for a model on this machine that is
    /// in memory — absent, not greyed, while nothing of this machine's is:
    /// before the first look (the host has not started, nothing loaded),
    /// while it loads, after a load that failed, after an unload, and with
    /// an endpoint or nobody on duty whatever the slot still holds. Red
    /// with either half of `unload_offer`'s first test deleted.
    #[test]
    fn the_unload_button_shows_only_for_a_loaded_model_on_this_machine() {
        let failed = Loaded::Failed(Unavailable::NotBuilt);
        for loaded in [Loaded::No, Loaded::Loading, failed] {
            for in_use in [None, Some(Use::Rewrite)] {
                assert_eq!(
                    unload_offer(true, &loaded, in_use),
                    UnloadOffer::Absent,
                    "{loaded:?}, {in_use:?}"
                );
            }
        }
        for in_use in [None, Some(Use::Check)] {
            assert_eq!(
                unload_offer(false, &yes(), in_use),
                UnloadOffer::Absent,
                "not the machine's model, {in_use:?}"
            );
        }
        assert_eq!(unload_offer(true, &yes(), None), UnloadOffer::Ready);
    }

    /// D801: while anything holds the engine the button is there and
    /// greyed, naming the holder. Red with `in_use` ignored.
    #[test]
    fn the_unload_button_is_greyed_while_anything_holds_the_model() {
        for using in Use::ALL {
            assert_eq!(
                unload_offer(true, &yes(), Some(using)),
                UnloadOffer::InUse(using)
            );
        }
    }

    /// A test double: answers at once, and records how many jobs the
    /// handle counted each time it was asked.
    struct Probe {
        handle: EngineHandle,
        seen: Mutex<Vec<usize>>,
    }

    #[async_trait]
    impl RewriteEngine for Probe {
        fn info(&self) -> EngineInfo {
            EngineInfo {
                vendor: Vendor::OpenLlm,
                model_id: "probe".to_owned(),
                local: true,
                ctx_len: Some(512),
                draft: None,
            }
        }

        async fn complete(
            &self,
            _req: ChatRequest,
            _sink: TokenSink,
            _cancel: CancellationToken,
        ) -> Result<Completion, EngineError> {
            self.seen.lock().expect("lock").push(self.handle.busy());
            Ok(Completion {
                text: "ready".to_owned(),
                tokens_out: 1,
                finish: FinishReason::Stop,
                drafted: None,
            })
        }

        async fn warmup(&self) -> Result<(), EngineError> {
            Ok(())
        }

        async fn unload(&self) {}
    }

    /// A job through the handle is one job however many calls it makes:
    /// counted and announced once when it takes the engine, still counted
    /// between its calls, and let go of once when it drops it. A refused
    /// one is not a job at all.
    #[test]
    fn the_handle_runs_jobs_through_the_same_policy() {
        let (handle, inbox) = EngineHandle::new();

        // Nothing on duty: a refusal, and nothing counted.
        let refused = block_on(handle.for_job());
        assert!(
            matches!(
                refused,
                Err(EngineError::Unavailable(Unavailable::NothingOnDuty))
            ),
            "{refused:?}"
        );
        assert!(inbox.is_empty(), "a refused job is not a job");
        assert_eq!(handle.busy(), 0);

        let probe = Arc::new(Probe {
            handle: handle.clone(),
            seen: Mutex::new(Vec::new()),
        });
        handle.set(Slot::Engine(probe.clone()));
        let job = block_on(handle.for_job()).expect("the probe is on duty");
        assert_eq!(
            job.info().model_id,
            "probe",
            "the job's info is the engine's"
        );
        let before: Vec<Event> = inbox.drain().collect();
        assert_eq!(
            before,
            vec![Event::JobStarted],
            "the host was not told first"
        );
        for _ in 0..2 {
            let (sink, _) = flume::unbounded();
            let answer = block_on(job.complete(check_request(), sink, CancellationToken::new()))
                .expect("the probe answers");
            assert_eq!(answer.text, "ready");
        }
        assert_eq!(
            *probe.seen.lock().expect("lock"),
            vec![1, 1],
            "the job was not counted on every call"
        );
        assert!(
            inbox.is_empty(),
            "a call is not a job: {:?}",
            inbox.drain().collect::<Vec<_>>()
        );
        assert_eq!(handle.busy(), 1, "nothing is counted between two calls");

        drop(job);
        let after: Vec<Event> = inbox.drain().collect();
        assert_eq!(after, vec![Event::JobEnded], "the host was not told after");
        assert_eq!(handle.busy(), 0);

        // And those are the events the policy loads on and arms after.
        assert!(decide(&ON_DEMAND, &Loaded::No, true, before[0]).contains(&Action::Load));
        assert_eq!(
            decide(&ON_DEMAND, &yes(), false, after[0]),
            vec![Action::ArmIdle(IDLE)]
        );
    }

    /// The batch queue on the handle (R1): an item pushed with nothing on
    /// duty waits — the queue holds, nothing fails — and once an engine is
    /// on duty and the queue is told, the item runs on it, counted busy on
    /// every call it makes and let go of when it ends. Without the
    /// `EngineSource` going through `for_job`, the probe sees a busy count
    /// of zero.
    #[test]
    fn a_queued_item_waits_for_an_engine_and_holds_it_for_its_whole_length() {
        use wipemark_queue::{Destination, Durability, Queue, QueueEvent, Request, Source};

        let (handle, _inbox) = EngineHandle::new();
        let queue = Queue::with_source(
            Arc::new(wipemark_store::Store::in_memory().expect("memory")),
            Durability::Memory { detail: None },
            Arc::new(handle.clone()),
        )
        .expect("opens");
        let events = queue.events();
        let text = "The build takes about twelve minutes on an ordinary laptop, and the second \
                    run is much faster because the dependencies are already compiled.\n";
        let item = queue
            .push(Request {
                source: Source::Text(text.to_owned()),
                format: wipemark_pipeline::prepare::TextFormat::Plain,
                destination: Destination::Row,
                options: wipemark_pipeline::Options::for_executor(Executor::LocalCpu),
            })
            .expect("pushed");
        let wait = |until: &dyn Fn(&QueueEvent) -> bool| loop {
            let event = events
                .recv_timeout(Duration::from_secs(30))
                .expect("an event");
            assert!(
                !matches!(event, QueueEvent::Ended { .. }) || until(&event),
                "ended early: {event:?}"
            );
            if until(&event) {
                return event;
            }
        };
        wait(&|event| {
            matches!(
                event,
                QueueEvent::Held {
                    reason: Unavailable::NothingOnDuty
                }
            )
        });

        let probe = Arc::new(Probe {
            handle: handle.clone(),
            seen: Mutex::new(Vec::new()),
        });
        handle.set(Slot::Engine(probe.clone()));
        queue.engine_changed();
        wait(&|event| matches!(event, QueueEvent::Ended { item: ended, .. } if *ended == item));
        let seen = probe.seen.lock().expect("lock").clone();
        assert!(!seen.is_empty(), "the item never reached the engine");
        assert!(
            seen.iter().all(|&busy| busy == 1),
            "the item was not counted busy on every call: {seen:?}"
        );
        let deadline = Instant::now() + Duration::from_secs(10);
        while handle.busy() != 0 {
            assert!(Instant::now() < deadline, "the item never let go");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// D370 (M-1): the batch queue checks an item's consent against where
    /// the engine **it is handed** sends a document, as the handle says it
    /// from the slot. Endpoint Y's engine is still in the slot — the host
    /// deferred the swap to this machine while a job was busy — and the
    /// window's record (`Going`) already says "here": an item consented to
    /// stay here is asked about, never sent to Y, and the engine is let go
    /// of so the busy count is back where it was and the deferred swap can
    /// land. Once this machine's engine is in the slot, the item runs on it.
    #[test]
    fn a_consent_is_checked_against_the_engine_the_queue_is_handed() {
        use std::sync::atomic::AtomicBool;

        use wipemark_queue::{Destination, Durability, Queue, QueueEvent, Request, Source};

        use crate::mcp::protocol::tests::{swapped, PARAGRAPH};

        let telling = |asked: &Arc<AtomicBool>| -> Arc<dyn RewriteEngine> {
            let asked = Arc::clone(asked);
            Arc::new(wipemark_engine::fake::FakeEngine::answering(
                move |req, _| {
                    asked.store(true, Ordering::SeqCst);
                    swapped(req)
                },
            ))
        };
        let y = Whereto::Away("https://y.example.com".to_owned());
        let y_asked = Arc::new(AtomicBool::new(false));
        let here_asked = Arc::new(AtomicBool::new(false));
        let (handle, _inbox) = EngineHandle::new();
        handle.set_to(Slot::Engine(telling(&y_asked)), Some(y.clone()));
        // A job on Y still running: the swap to this machine is deferred.
        let running = block_on(handle.for_job()).expect("Y's engine");
        assert_eq!(running.whereto(), Some(&y));
        // The window already says "here".
        let going = crate::journal::Going::default();
        going.set(Some(Whereto::Here));

        let queue = Queue::with_source(
            Arc::new(wipemark_store::Store::in_memory().expect("memory")),
            Durability::Memory { detail: None },
            Arc::new(handle.clone()),
        )
        .expect("opens");
        let events = queue.events();
        let request = Request {
            source: Source::Text(format!("{PARAGRAPH}\n")),
            format: wipemark_pipeline::prepare::TextFormat::Plain,
            destination: Destination::Row,
            options: wipemark_pipeline::Options::for_executor(Executor::LocalCpu),
        };
        let id = queue.reserve(&request).expect("reserved");
        let item = queue
            .push_reserved(id, request, going.get())
            .expect("pushed");
        let next = || {
            events
                .recv_timeout(Duration::from_secs(30))
                .expect("an event")
        };
        loop {
            match next() {
                QueueEvent::Ask {
                    item: asked,
                    now,
                    was,
                    ..
                } => {
                    assert_eq!((asked, &now, &was), (item, &y, &Whereto::Here));
                    break;
                }
                QueueEvent::Started { .. } => {
                    panic!("an item consented to stay here started on the endpoint's engine")
                }
                _ => {}
            }
        }
        assert_eq!(
            handle.busy(),
            1,
            "the item kept the engine it was asked about"
        );
        assert!(!y_asked.load(Ordering::SeqCst));

        // The job on Y ends and the deferred swap lands.
        drop(running);
        handle.set_to(Slot::Engine(telling(&here_asked)), Some(Whereto::Here));
        queue.engine_changed();
        loop {
            if let QueueEvent::Ended { item: ended, .. } = next() {
                assert_eq!(ended, item);
                break;
            }
        }
        assert!(here_asked.load(Ordering::SeqCst));
        assert!(
            !y_asked.load(Ordering::SeqCst),
            "a document consented to stay here went to the endpoint"
        );
    }

    /// D395 (L-1): a change of duty the host defers while a job runs is
    /// said as pending — the batch queue starts nothing on the engine
    /// leaving — until the job ends and the swap has landed; and whoever
    /// watches the slot, told as the flag clears, finds the new engine
    /// there. Never raise the flag and the queue starts the next item on
    /// endpoint Y: red; clear it before the deferred swap runs and the
    /// queue is told while Y is still in the slot: red. And told when it
    /// starts and when it lands (D454): `(true, Y)` before the job ends,
    /// `(false, Z)` after.
    #[gpui::test]
    fn a_deferred_swap_is_pending_until_it_lands(cx: &mut gpui::TestAppContext) {
        let endpoint = |origin: &str| Reading {
            performer: Some(Performer::Endpoint(Remote {
                profile: None,
                provider: crate::engine::Provider::OpenAiCompatible,
                endpoint: format!("{origin}/v1/chat/completions"),
                origin: origin.to_owned(),
                model: "m".to_owned(),
                temperature: 0.9,
                reasoning: crate::engine::ReasoningEffort::None,
                timeout: 120,
                account: None,
                on_this_machine: false,
            })),
            options: LocalOptions::default(),
            policy: LocalPolicy::default(),
            known: true,
            key_saves: 0,
        };
        let y = Whereto::Away("https://y.example.com".to_owned());
        let z = Whereto::Away("https://z.example.com".to_owned());
        let vault = Arc::new(Vault::in_memory("com.GigLabo.wipemark.test"));
        let (handle, inbox) = EngineHandle::new();
        let host = cx.new(|cx| EngineHost::listening(handle.clone(), inbox, vault, cx));
        host.update(cx, |host, cx| {
            host.preferences_moved(endpoint("https://y.example.com"), cx);
        });
        cx.run_until_parked();
        assert_eq!(handle.slot_going().1, Some(y.clone()));

        type Told = Vec<(bool, Option<Whereto>)>;
        let told: Arc<Mutex<Told>> = Arc::default();
        let telling = Arc::clone(&told);
        let watched = handle.clone();
        handle.when_changed(move || {
            telling
                .lock()
                .expect("lock")
                .push((watched.swap_pending(), watched.slot_going().1));
        });

        let job = block_on(handle.for_job()).expect("Y's engine");
        cx.run_until_parked();
        host.update(cx, |host, cx| {
            host.preferences_moved(endpoint("https://z.example.com"), cx);
        });
        cx.run_until_parked();
        assert!(handle.swap_pending(), "the deferred swap was not said");
        assert_eq!(
            handle.slot_going().1,
            Some(y.clone()),
            "the swap landed under the job"
        );
        // M5 (D454): told as the swap is deferred, not only as it lands —
        // pending, with the engine leaving still in the slot. Tell watchers
        // only as the flag clears and nobody hears of it until the job
        // ends: red.
        assert_eq!(
            told.lock().expect("lock").as_slice(),
            [(true, Some(y.clone()))],
            "the deferral was not told"
        );

        drop(job);
        cx.run_until_parked();
        assert!(
            !handle.swap_pending(),
            "the swap landed and is still said pending"
        );
        assert_eq!(handle.slot_going().1, Some(z.clone()));
        let told = told.lock().expect("lock").clone();
        assert!(
            !told.contains(&(false, Some(y))),
            "the queue was told to look again while the engine leaving was in the slot: {told:?}"
        );
        assert_eq!(
            told.last(),
            Some(&(false, Some(z))),
            "the last word to the queue was not the new engine, settled: {told:?}"
        );
    }

    /// A test double that counts how often it was shut down.
    #[derive(Default)]
    struct ShutDown {
        times: std::sync::atomic::AtomicUsize,
    }

    #[async_trait]
    impl RewriteEngine for ShutDown {
        fn info(&self) -> EngineInfo {
            EngineInfo {
                vendor: Vendor::OpenLlm,
                model_id: "shut-down".to_owned(),
                local: true,
                ctx_len: Some(512),
                draft: None,
            }
        }

        async fn complete(
            &self,
            _req: ChatRequest,
            _sink: TokenSink,
            _cancel: CancellationToken,
        ) -> Result<Completion, EngineError> {
            Err(EngineError::Unavailable(Unavailable::Stopped))
        }

        async fn warmup(&self) -> Result<(), EngineError> {
            Ok(())
        }

        async fn unload(&self) {}

        fn shut_down(&self) {
            self.times.fetch_add(1, Ordering::SeqCst);
        }
    }

    /// D743 (F31): the application quits while a job holds the engine on
    /// duty — a rewrite of the batch queue running — and the quit shuts
    /// that engine down before it empties the slot, so the job's clone does
    /// not carry a loaded model into `exit` (on Metal an abort in ggml's
    /// teardown). Empty the slot alone (the rule before) and the engine is
    /// never told while the job still holds it: red.
    #[gpui::test]
    fn the_quit_shuts_the_engine_down_under_a_running_job(cx: &mut gpui::TestAppContext) {
        let vault = Arc::new(Vault::in_memory("com.GigLabo.wipemark.test"));
        let (handle, inbox) = EngineHandle::new();
        let _host = cx.new(|cx| EngineHost::listening(handle.clone(), inbox, vault, cx));
        let engine = Arc::new(ShutDown::default());
        handle.set(Slot::Engine(engine.clone()));
        let job = block_on(handle.for_job()).expect("the engine on duty");
        cx.run_until_parked();

        cx.update(|cx| cx.shutdown());
        assert_eq!(
            engine.times.load(Ordering::SeqCst),
            1,
            "the quit left the engine to a job that still holds it"
        );
        assert!(
            matches!(handle.slot(), Slot::Nothing),
            "the slot kept its engine"
        );
        drop(job);
    }

    /// D370: the slot says where its engine sends a document as the
    /// performer the host built it for — away to an endpoint's origin, here
    /// for an endpoint on loopback — and says it again with the next swap.
    #[gpui::test]
    fn the_slot_says_where_its_engine_sends_a_document(cx: &mut gpui::TestAppContext) {
        let endpoint = |origin: &str, on_this_machine: bool| Reading {
            performer: Some(Performer::Endpoint(Remote {
                profile: None,
                provider: crate::engine::Provider::OpenAiCompatible,
                endpoint: format!("{origin}/v1/chat/completions"),
                origin: origin.to_owned(),
                model: "m".to_owned(),
                temperature: 0.9,
                reasoning: crate::engine::ReasoningEffort::None,
                timeout: 120,
                account: Some(origin.to_owned()),
                on_this_machine,
            })),
            options: LocalOptions::default(),
            policy: LocalPolicy::default(),
            known: true,
            key_saves: 0,
        };
        let vault = Arc::new(Vault::in_memory("com.GigLabo.wipemark.test"));
        let (handle, inbox) = EngineHandle::new();
        let host = cx.new(|cx| EngineHost::listening(handle.clone(), inbox, vault, cx));
        host.update(cx, |host, cx| {
            host.preferences_moved(endpoint("https://api.example.com", false), cx);
        });
        cx.run_until_parked();
        assert_eq!(
            handle.slot_going().1,
            Some(Whereto::Away("https://api.example.com".to_owned()))
        );
        host.update(cx, |host, cx| {
            host.preferences_moved(endpoint("http://127.0.0.1:11434", true), cx);
        });
        cx.run_until_parked();
        assert_eq!(handle.slot_going().1, Some(Whereto::Here));
        host.update(cx, |host, cx| {
            host.preferences_moved(
                Reading {
                    performer: None,
                    ..endpoint("https://api.example.com", false)
                },
                cx,
            );
        });
        cx.run_until_parked();
        assert_eq!(handle.slot_going().1, None);
    }

    /// F26 (D746): the handle the application builds says the engine is
    /// starting — to a job, which is what the MCP server and the batch
    /// queue ask, and to a price — until its host first decides, which it
    /// does once the duty is known; then it says what the duty is, and
    /// "nothing is on duty" only when that is the duty. Build `starting()`
    /// over `Slot::Nothing` and the first word is "nothing is on duty": red.
    #[gpui::test]
    fn the_applications_handle_says_the_engine_is_starting_until_its_host_decides(
        cx: &mut gpui::TestAppContext,
    ) {
        let (handle, inbox) = EngineHandle::starting();
        assert_eq!(handle.described().err(), Some(Unavailable::Starting));
        assert!(
            matches!(
                block_on(handle.for_job()),
                Err(EngineError::Unavailable(Unavailable::Starting))
            ),
            "a job was not told the engine is starting"
        );
        assert!(!handle.askable());
        assert_eq!(handle.busy(), 0, "a refused job is not a job");

        let vault = Arc::new(Vault::in_memory("com.GigLabo.wipemark.test"));
        let host = cx.new(|cx| EngineHost::listening(handle.clone(), inbox, vault, cx));
        let nobody = Reading {
            performer: None,
            options: LocalOptions::default(),
            policy: LocalPolicy::default(),
            known: false,
            key_saves: 0,
        };
        host.update(cx, |host, cx| host.preferences_moved(nobody.clone(), cx));
        cx.run_until_parked();
        assert_eq!(
            handle.described().err(),
            Some(Unavailable::Starting),
            "the host decided before the duty was known"
        );
        host.update(cx, |host, cx| {
            host.preferences_moved(
                Reading {
                    known: true,
                    ..nobody
                },
                cx,
            );
        });
        cx.run_until_parked();
        assert_eq!(handle.described().err(), Some(Unavailable::NothingOnDuty));

        // Each in its own words, and never the other's.
        assert_eq!(
            refusal_line(&Unavailable::Starting),
            wipemark_i18n::t(Message::EngineRefusalStarting)
        );
        assert_ne!(
            refusal_line(&Unavailable::Starting),
            refusal_line(&Unavailable::NothingOnDuty)
        );
    }

    /// Every refusal, and a match that stops compiling the day a variant
    /// is added without being listed here.
    fn every_refusal() -> Vec<Unavailable> {
        let all = vec![
            Unavailable::NotBuilt,
            Unavailable::NoSuchFile {
                path: PathBuf::from("/models/qwen/weights.gguf"),
            },
            Unavailable::WouldNotFit {
                need_mb: 9_600,
                have_mb: 8_000,
            },
            Unavailable::NoBackend,
            Unavailable::LoadFailed {
                detail: "llama_model_load_from_file returned null".to_owned(),
            },
            Unavailable::Stopped,
            Unavailable::NothingOnDuty,
            Unavailable::Starting,
            Unavailable::Redirected {
                status: 301,
                to_origin: Some("https://elsewhere.example".to_owned()),
            },
            Unavailable::Redirected {
                status: 302,
                to_origin: None,
            },
            Unavailable::KeyRejected { status: 401 },
            Unavailable::NotFound {
                detail: "model 'qwen3' not found".to_owned(),
            },
            Unavailable::RateLimited {
                retry_after_s: Some(30),
            },
            Unavailable::RateLimited {
                retry_after_s: None,
            },
            Unavailable::Refused {
                status: 500,
                detail: "internal error".to_owned(),
            },
            Unavailable::KeyUnreadable {
                reason: "the keychain is locked".to_owned(),
            },
            Unavailable::NoKey,
            Unavailable::KeyUnsendable(KeyFault::Empty),
            Unavailable::KeyUnsendable(KeyFault::NotAscii),
            Unavailable::KeyUnsendable(KeyFault::Control),
            Unavailable::KeyUnsendable(KeyFault::Space),
            Unavailable::ChatFormat(ChatRefusal::NoTemplate),
            Unavailable::ChatFormat(ChatRefusal::Unrecognised),
        ];
        for why in &all {
            match why {
                Unavailable::NotBuilt
                | Unavailable::NoSuchFile { .. }
                | Unavailable::WouldNotFit { .. }
                | Unavailable::NoBackend
                | Unavailable::LoadFailed { .. }
                | Unavailable::Stopped
                | Unavailable::NothingOnDuty
                | Unavailable::Starting
                | Unavailable::Redirected { .. }
                | Unavailable::KeyRejected { .. }
                | Unavailable::NotFound { .. }
                | Unavailable::RateLimited { .. }
                | Unavailable::Refused { .. }
                | Unavailable::KeyUnreadable { .. }
                | Unavailable::NoKey
                | Unavailable::KeyUnsendable(_)
                | Unavailable::ChatFormat(_) => {}
            }
        }
        all
    }

    #[test]
    fn every_refusal_has_a_sentence_in_every_language() {
        let languages = wipemark_i18n::available_languages();
        assert!(languages.len() >= 3, "en, de and ru at least");
        for language in languages {
            let localizer = wipemark_i18n::Localizer::for_languages(
                std::slice::from_ref(&language.id),
                wipemark_i18n::Rendering::PlainText,
            );
            let mut seen = std::collections::BTreeSet::new();
            for why in every_refusal() {
                let message = refusal_message(&why);
                assert!(
                    localizer.defines(message),
                    "{}: no sentence for {why:?}",
                    language.id
                );
                let line = localizer.format_args(message, &refusal_args(&why));
                assert!(
                    seen.insert(line.clone()),
                    "{}: two refusals read {line:?}",
                    language.id
                );
                // No step number and no feature flag: a person can do
                // nothing with either.
                let lower = line.to_lowercase();
                for leak in ["local-llama", "llama-native", "feature", "epic"] {
                    assert!(
                        !lower.contains(leak),
                        "{}: {line:?} names {leak}",
                        language.id
                    );
                }
                assert!(
                    !line
                        .as_bytes()
                        .windows(2)
                        .any(|pair| pair[0] == b'E' && pair[1].is_ascii_digit()),
                    "{}: {line:?} names an epic",
                    language.id
                );
                // The numbers and the path reach the sentence.
                match &why {
                    Unavailable::NoSuchFile { path } => {
                        assert!(line.contains(&path.display().to_string()), "{line:?}");
                    }
                    Unavailable::WouldNotFit { need_mb, have_mb } => {
                        assert!(line.contains(&memory_label(*need_mb)), "{line:?}");
                        assert!(line.contains(&memory_label(*have_mb)), "{line:?}");
                    }
                    Unavailable::Redirected { status, to_origin } => {
                        assert!(line.contains(&status.to_string()), "{line:?}");
                        if let Some(origin) = to_origin {
                            assert!(line.contains(origin), "{line:?}");
                        }
                    }
                    Unavailable::KeyRejected { status } | Unavailable::Refused { status, .. } => {
                        assert!(line.contains(&status.to_string()), "{line:?}");
                    }
                    Unavailable::RateLimited {
                        retry_after_s: Some(seconds),
                    } => {
                        assert!(line.contains(&seconds.to_string()), "{line:?}");
                    }
                    Unavailable::KeyUnreadable { reason } => {
                        assert!(line.contains(reason), "{line:?}");
                    }
                    _ => {}
                }
            }
        }
    }

    /// The Check's request on the real model, and the memory an unload
    /// gives back — the parts of the live check that do not need a window.
    /// `WIPEMARK_TEST_GGUF` names the catalogue's Qwen3 4B.
    #[cfg(feature = "llama-native")]
    #[test]
    #[ignore = "needs a GGUF: WIPEMARK_TEST_GGUF=/path/to/model.gguf"]
    fn a_real_model_answers_the_check_and_gives_its_memory_back() {
        let weights = PathBuf::from(
            std::env::var_os("WIPEMARK_TEST_GGUF").expect("WIPEMARK_TEST_GGUF names a GGUF"),
        );
        let local = duty::Local {
            id: "qwen3-4b-instruct-2507-ud-q4".to_owned(),
            display: "Qwen3 4B Instruct".to_owned(),
            weights,
            format: wipemark_models::manifest::Format::Gguf,
            ctx: 8192,
            vendor: Vendor::OpenLlm,
            fit: wipemark_models::host::Fit::Unknown,
            draft: duty::Speculation::Alone(duty::NoDraft::NoneMade),
        };
        let engine = duty::engine_for(&Performer::Machine(local), &LocalOptions::default(), None)
            .expect("a native build hands out an engine");

        let before = resident_mb().expect("RSS is readable on Linux");
        let asked = Instant::now();
        block_on(engine.warmup()).expect("the model loads");
        let load_ms = millis(asked.elapsed());
        let loaded = resident_mb().expect("RSS");

        let (sink, pieces) = flume::unbounded::<String>();
        let started = Instant::now();
        let answer = block_on(engine.complete(check_request(), sink, CancellationToken::new()))
            .expect("the check answers");
        let elapsed = started.elapsed().as_secs_f32();
        let streamed: String = pieces.drain().collect();
        assert_eq!(streamed, answer.text);
        assert!(answer.tokens_out >= 1 && answer.tokens_out <= CHECK_TOKENS);

        block_on(engine.unload());
        let unloaded = resident_mb().expect("RSS");
        eprintln!(
            "check: load {load_ms} ms; {} tokens in {elapsed:.2} s; answer {:?}; \
             RSS {before} MiB before, {loaded} MiB loaded, {unloaded} MiB after the unload",
            answer.tokens_out,
            shown(&answer.text),
        );
        assert!(loaded > before + 1_000, "the load did not show in RSS");
        assert!(unloaded + 1_000 < loaded, "the unload gave nothing back");
    }

    /// A test double for the host: loads and unloads at once, counts both,
    /// streams a few pieces, and — when `gate` is set — holds its answer
    /// until the test lets it go.
    #[derive(Default)]
    struct Model {
        warmups: AtomicUsize,
        unloads: AtomicUsize,
        gate: Option<flume::Receiver<()>>,
    }

    #[async_trait]
    impl RewriteEngine for Model {
        fn info(&self) -> EngineInfo {
            EngineInfo {
                vendor: Vendor::OpenLlm,
                model_id: "double".to_owned(),
                local: true,
                ctx_len: Some(512),
                draft: None,
            }
        }

        async fn complete(
            &self,
            _req: ChatRequest,
            sink: TokenSink,
            _cancel: CancellationToken,
        ) -> Result<Completion, EngineError> {
            if let Some(gate) = &self.gate {
                let _ = gate.recv_async().await;
            }
            for piece in ["one", " two", " three"] {
                let _ = sink.send(piece.to_owned());
            }
            Ok(Completion {
                text: "one two three".to_owned(),
                tokens_out: 3,
                finish: FinishReason::Stop,
                drafted: None,
            })
        }

        async fn warmup(&self) -> Result<(), EngineError> {
            self.warmups.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }

        async fn unload(&self) {
            self.unloads.fetch_add(1, Ordering::SeqCst);
        }
    }

    /// A host started with a one-minute idle span, the machine on duty,
    /// `model` in its slot, and `keeping` as the keep row.
    fn host_over(
        model: Arc<dyn RewriteEngine>,
        keeping: Keeping,
        cx: &mut gpui::TestAppContext,
    ) -> Entity<EngineHost> {
        let (handle, inbox) = EngineHandle::new();
        let vault = Arc::new(Vault::in_memory("com.GigLabo.wipemark.test"));
        let host = cx.new(|cx| EngineHost::listening(handle, inbox, vault, cx));
        host.update(cx, |host, cx| {
            host.preferences_moved(
                Reading {
                    performer: Some(Performer::Machine(duty::Local {
                        id: "double".to_owned(),
                        display: "Double".to_owned(),
                        weights: PathBuf::from("/models/double.gguf"),
                        format: wipemark_models::manifest::Format::Gguf,
                        ctx: 512,
                        vendor: Vendor::OpenLlm,
                        fit: wipemark_models::host::Fit::Unknown,
                        draft: duty::Speculation::Alone(duty::NoDraft::NoneMade),
                    })),
                    options: LocalOptions::default(),
                    // Started on demand, so this build's own engine is
                    // built and never asked to load: a real worker
                    // answering on its own thread is not this test's clock.
                    policy: LocalPolicy {
                        keeping: Keeping::OnDemand,
                        idle_minutes: 1,
                        lock: false,
                        speculative: true,
                    },
                    known: true,
                    key_saves: 0,
                },
                cx,
            );
            // What `engine_for` built is this build's (a refusal, or an
            // engine over a file that is not there); the double stands in.
            // And whatever that build's load would answer is overtaken.
            host.handle.set(Slot::Engine(model));
            host.generation += 1;
            host.loaded = Loaded::No;
            if let Some(reading) = host.reading.as_mut() {
                reading.policy.keeping = keeping;
            }
        });
        host
    }

    /// F1's double: a load that reads a quarter and a half of its weights,
    /// holds there until the test lets it go, then reads the rest and ends
    /// — told to whatever sink it was handed when it took the slot.
    struct Loader {
        sink: Mutex<Option<LoadSink>>,
        gate: flume::Receiver<()>,
        /// What the next load says of a draft, when it says anything
        /// (E2-dflash2).
        draft: Mutex<Option<Result<(), DraftRefusal>>>,
    }

    impl Loader {
        fn tell(&self, told: LoadProgress) {
            if let Some(sink) = self
                .sink
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .as_ref()
            {
                let _ = sink.send(told);
            }
        }
    }

    #[async_trait]
    impl RewriteEngine for Loader {
        fn info(&self) -> EngineInfo {
            EngineInfo {
                vendor: Vendor::OpenLlm,
                model_id: "loader".to_owned(),
                local: true,
                ctx_len: Some(512),
                draft: None,
            }
        }

        async fn complete(
            &self,
            _req: ChatRequest,
            _sink: TokenSink,
            _cancel: CancellationToken,
        ) -> Result<Completion, EngineError> {
            Ok(Completion {
                text: String::new(),
                tokens_out: 0,
                finish: FinishReason::Stop,
                drafted: None,
            })
        }

        async fn warmup(&self) -> Result<(), EngineError> {
            self.tell(LoadProgress::Reading(0.25));
            self.tell(LoadProgress::Reading(0.5));
            let _ = self.gate.recv_async().await;
            self.tell(LoadProgress::Reading(1.0));
            let draft = *self.draft.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(outcome) = draft {
                self.tell(LoadProgress::Draft(outcome));
            }
            self.tell(LoadProgress::Ended);
            Ok(())
        }

        async fn unload(&self) {}

        fn watch_loads(&self, sink: LoadSink) {
            *self.sink.lock().unwrap_or_else(PoisonError::into_inner) = Some(sink);
        }
    }

    /// F1: the fraction a load reads reaches the host while it reads —
    /// what the Engine page, the Models card and the status bar draw from —
    /// and is gone the moment the load is over. Red with the forwarding in
    /// `EngineHandle::set` deleted: the engine is then never told where
    /// its loads go.
    #[gpui::test]
    fn a_load_tells_the_host_how_far_it_has_got(cx: &mut gpui::TestAppContext) {
        let (release, gate) = flume::unbounded();
        let loader = Arc::new(Loader {
            sink: Mutex::new(None),
            gate,
            draft: Mutex::new(None),
        });
        let host = host_over(loader, Keeping::OnDemand, cx);

        host.update(cx, |host, cx| host.load(cx));
        cx.run_until_parked();
        host.read_with(cx, |host, _| {
            assert_eq!(
                host.load_progress(),
                Some(0.5),
                "the load's fraction did not arrive"
            );
            assert_eq!(host.loaded(), &Loaded::Loading);
        });

        release.send(()).expect("the double waits");
        cx.run_until_parked();
        host.read_with(cx, |host, _| {
            assert_eq!(host.load_progress(), None, "the bar outlived the load");
            assert!(
                matches!(host.loaded(), Loaded::Yes { .. }),
                "{:?}",
                host.loaded()
            );
        });
    }

    /// L6: an engine let go of in the middle of its load — another model
    /// took the slot — tells its end late; that end is not the new
    /// engine's, and the new engine's bar stays until its own load ends.
    #[gpui::test]
    fn an_abandoned_loads_end_does_not_clear_the_next_ones_bar(cx: &mut gpui::TestAppContext) {
        let (release_first, gate) = flume::unbounded();
        let first = Arc::new(Loader {
            sink: Mutex::new(None),
            gate,
            draft: Mutex::new(None),
        });
        let host = host_over(first, Keeping::OnDemand, cx);
        host.update(cx, |host, cx| host.load(cx));
        cx.run_until_parked();

        let (release_second, gate) = flume::unbounded();
        let second = Arc::new(Loader {
            sink: Mutex::new(None),
            gate,
            draft: Mutex::new(None),
        });
        host.update(cx, |host, cx| {
            host.handle.set(Slot::Engine(second));
            host.generation += 1;
            host.loaded = Loaded::No;
            host.load(cx);
        });
        cx.run_until_parked();
        assert_eq!(
            host.read_with(cx, |host, _| host.load_progress()),
            Some(0.5)
        );

        release_first.send(()).expect("the first double waits");
        cx.run_until_parked();
        assert_eq!(
            host.read_with(cx, |host, _| host.load_progress()),
            Some(0.5),
            "the abandoned load's end cleared the current load's bar"
        );

        release_second.send(()).expect("the second double waits");
        cx.run_until_parked();
        assert_eq!(host.read_with(cx, |host, _| host.load_progress()), None);
    }

    /// A3: a swap lets go of the engine whose load was under way, and its
    /// bar goes with it — the swapped-in engine is not loading, and the old
    /// one's end, dropped since L6, can no longer clear it. Red with
    /// `self.loading = None` deleted from `swap`.
    #[gpui::test]
    fn a_swap_takes_the_old_engines_bar_with_it(cx: &mut gpui::TestAppContext) {
        let (release, gate) = flume::unbounded();
        let loader = Arc::new(Loader {
            sink: Mutex::new(None),
            gate,
            draft: Mutex::new(None),
        });
        let host = host_over(loader, Keeping::OnDemand, cx);
        host.update(cx, |host, cx| host.load(cx));
        cx.run_until_parked();
        assert_eq!(
            host.read_with(cx, |host, _| host.load_progress()),
            Some(0.5)
        );

        // Another model on duty, and nothing asked to load it.
        host.update(cx, |host, _| host.swap());
        assert_eq!(
            host.read_with(cx, |host, _| host.load_progress()),
            None,
            "the old engine's bar stayed over the new one"
        );

        release.send(()).expect("the double waits");
        cx.run_until_parked();
        assert_eq!(host.read_with(cx, |host, _| host.load_progress()), None);
    }

    /// E2-dflash2: what a load said of the draft reaches the host — the
    /// Models card of the model on duty reads it — while that model is in
    /// memory, and only then; a later load that asked for no draft forgets
    /// it. Red with the `Draft` arm of `load_told` storing nothing, or with
    /// the reset at a load's start deleted.
    #[gpui::test]
    fn the_host_keeps_what_the_load_said_of_the_draft(cx: &mut gpui::TestAppContext) {
        let (release, gate) = flume::unbounded();
        let loader = Arc::new(Loader {
            sink: Mutex::new(None),
            gate,
            draft: Mutex::new(Some(Err(DraftRefusal::Vocabulary))),
        });
        let host = host_over(
            Arc::clone(&loader) as Arc<dyn RewriteEngine>,
            Keeping::OnDemand,
            cx,
        );
        host.update(cx, |host, cx| host.load(cx));
        cx.run_until_parked();
        assert_eq!(
            host.read_with(cx, |host, _| host.draft_outcome()),
            None,
            "said before the model was loaded"
        );
        release.send(()).expect("the double waits");
        cx.run_until_parked();
        assert_eq!(
            host.read_with(cx, |host, _| host.draft_outcome()),
            Some(Err(DraftRefusal::Vocabulary))
        );

        host.update(cx, |host, cx| host.unload_now(cx));
        cx.run_until_parked();
        assert_eq!(
            host.read_with(cx, |host, _| host.draft_outcome()),
            None,
            "said of a model no longer in memory"
        );

        // The next load asks for no draft: nothing of the last one's is
        // said of it.
        *loader.draft.lock().unwrap_or_else(PoisonError::into_inner) = None;
        host.update(cx, |host, cx| host.load(cx));
        release.send(()).expect("the double waits");
        cx.run_until_parked();
        assert!(matches!(
            host.read_with(cx, |host, _| host.loaded().clone()),
            Loaded::Yes { .. }
        ));
        assert_eq!(host.read_with(cx, |host, _| host.draft_outcome()), None);
    }

    #[test]
    fn a_fraction_reads_as_a_whole_percent() {
        assert_eq!(percent(0.0), 0);
        assert_eq!(percent(0.499), 49);
        assert_eq!(percent(1.0), 100);
        assert_eq!(percent(1.5), 100);
        assert_eq!(percent(-1.0), 0);
    }

    /// The execution half, with a clock: a check loads the model, its end
    /// arms the timer, and a minute later the model is unloaded by itself.
    #[gpui::test]
    fn a_checked_model_is_unloaded_by_itself_after_the_idle_span(cx: &mut gpui::TestAppContext) {
        let model = Arc::new(Model::default());
        let host = host_over(model.clone(), Keeping::OnDemand, cx);

        host.update(cx, |host, cx| host.run_check(cx));
        cx.run_until_parked();
        host.read_with(cx, |host, _| {
            assert!(
                matches!(host.loaded(), Loaded::Yes { .. }),
                "{:?}",
                host.loaded()
            );
            match host.check() {
                Check::Done(CheckOutcome::Answered { text, tokens, .. }) => {
                    assert_eq!(text, "one two three");
                    assert_eq!(*tokens, 3);
                }
                other => panic!("the check did not answer: {other:?}"),
            }
            assert!(host.idle.is_some(), "the end of the check armed no timer");
        });
        assert_eq!(model.unloads.load(Ordering::SeqCst), 0);

        cx.executor().advance_clock(Duration::from_secs(30));
        cx.run_until_parked();
        assert_eq!(model.unloads.load(Ordering::SeqCst), 0, "unloaded early");

        cx.executor().advance_clock(Duration::from_secs(31));
        cx.run_until_parked();
        host.read_with(cx, |host, _| {
            assert_eq!(host.loaded(), &Loaded::No);
        });
        assert_eq!(model.unloads.load(Ordering::SeqCst), 1);
    }

    /// Unload now pressed while a check decodes waits for the check, then
    /// unloads — and a resident model is not unloaded by a timer at all.
    #[gpui::test]
    fn unload_now_waits_for_the_running_check(cx: &mut gpui::TestAppContext) {
        let (release, gate) = flume::unbounded();
        let model = Arc::new(Model {
            gate: Some(gate),
            ..Model::default()
        });
        let host = host_over(model.clone(), Keeping::Resident, cx);

        host.update(cx, |host, cx| host.run_check(cx));
        cx.run_until_parked();
        host.read_with(cx, |host, _| {
            assert!(matches!(host.check(), Check::Running { .. }));
            assert!(matches!(host.loaded(), Loaded::Yes { .. }));
        });

        host.update(cx, |host, cx| host.unload_now(cx));
        cx.run_until_parked();
        assert_eq!(
            model.unloads.load(Ordering::SeqCst),
            0,
            "unloaded under a running decode"
        );

        release.send(()).expect("the double waits");
        cx.run_until_parked();
        host.read_with(cx, |host, _| {
            assert!(matches!(host.check(), Check::Done(_)));
            assert_eq!(host.loaded(), &Loaded::No);
            assert!(host.idle.is_none(), "a resident model armed a timer");
        });
        assert_eq!(model.unloads.load(Ordering::SeqCst), 1);
    }

    /// An endpoint that sends a key is not built when the duty lands — the
    /// credential store is not read at startup — but on the first ask; a
    /// missing key is a refusal that is not kept, so a key saved afterwards
    /// is found by the next ask.
    #[gpui::test]
    fn an_endpoints_key_is_read_when_first_asked_and_not_at_startup(cx: &mut gpui::TestAppContext) {
        let origin = "https://api.example.com";
        let vault = Arc::new(Vault::in_memory("com.GigLabo.wipemark.test"));
        let (handle, inbox) = EngineHandle::new();
        let host = cx.new(|cx| EngineHost::listening(handle.clone(), inbox, vault.clone(), cx));
        host.update(cx, |host, cx| {
            host.preferences_moved(
                Reading {
                    performer: Some(Performer::Endpoint(Remote {
                        profile: None,
                        provider: crate::engine::Provider::OpenAiCompatible,
                        endpoint: format!("{origin}/v1/chat/completions"),
                        origin: origin.to_owned(),
                        model: "gpt-4o-mini".to_owned(),
                        temperature: 0.9,
                        reasoning: crate::engine::ReasoningEffort::None,
                        timeout: 120,
                        account: Some(origin.to_owned()),
                        on_this_machine: false,
                    })),
                    options: LocalOptions::default(),
                    policy: LocalPolicy::default(),
                    known: true,
                    key_saves: 0,
                },
                cx,
            );
        });
        cx.run_until_parked();
        assert!(
            matches!(handle.slot(), Slot::Keyed { .. }),
            "the key was read before anything asked for it"
        );
        host.read_with(cx, |host, _| {
            assert!(host.can_check(), "nothing to check");
            assert_eq!(host.loaded(), &Loaded::No, "an endpoint is never loaded");
        });

        match block_on(handle.engine()) {
            Err(EngineError::Unavailable(Unavailable::NoKey)) => {}
            Err(other) => panic!("expected no key, got {other:?}"),
            Ok(_) => panic!("expected no key, got an engine"),
        }
        assert!(
            matches!(handle.slot(), Slot::Keyed { .. }),
            "a missing key was kept as the answer"
        );

        vault
            .set(origin, &wipemark_secret::Secret::from("sk-test"))
            .expect("the test vault takes a key");
        let engine = block_on(handle.engine()).expect("the key is found on the next ask");
        assert_eq!(engine.info().model_id, "gpt-4o-mini");
        assert!(!engine.info().local);
        assert!(
            matches!(handle.slot(), Slot::Engine(_)),
            "the engine was not kept"
        );
    }

    /// A check's result belongs to the engine that gave it: another duty
    /// clears it, rather than leaving one endpoint's answer under the next.
    #[gpui::test]
    fn a_check_result_does_not_outlive_its_engine(cx: &mut gpui::TestAppContext) {
        let model = Arc::new(Model::default());
        let host = host_over(model, Keeping::OnDemand, cx);
        host.update(cx, |host, cx| host.run_check(cx));
        cx.run_until_parked();
        host.read_with(cx, |host, _| {
            assert!(matches!(host.check(), Check::Done(_)), "{:?}", host.check());
        });

        host.update(cx, |host, cx| {
            let mut reading = host.reading.clone().expect("a reading");
            reading.performer = None;
            host.preferences_moved(reading, cx);
        });
        cx.run_until_parked();
        host.read_with(cx, |host, _| {
            assert!(matches!(host.check(), Check::Idle), "{:?}", host.check());
        });
    }

    /// The rule this module exists for, through a real host: **Unload
    /// now** pressed between two calls of one job waits for the job, not
    /// for the call. Counting per call — the handle before E4-6a — would
    /// unload the model under the job's next candidate.
    #[gpui::test]
    fn a_job_holds_the_model_between_its_calls(cx: &mut gpui::TestAppContext) {
        let model = Arc::new(Model::default());
        let host = host_over(model.clone(), Keeping::OnDemand, cx);
        let handle = host.read_with(cx, |host, _| host.handle.clone());

        let job = block_on(handle.for_job()).expect("the double is on duty");
        cx.run_until_parked();
        host.read_with(cx, |host, _| {
            assert!(
                matches!(host.loaded(), Loaded::Yes { .. }),
                "{:?}",
                host.loaded()
            );
        });

        let (sink, _) = flume::unbounded();
        block_on(job.complete(check_request(), sink, CancellationToken::new()))
            .expect("the first candidate");
        host.update(cx, |host, cx| host.unload_now(cx));
        cx.run_until_parked();
        assert_eq!(
            model.unloads.load(Ordering::SeqCst),
            0,
            "unloaded between two calls of a running job"
        );

        let (sink, _) = flume::unbounded();
        block_on(job.complete(check_request(), sink, CancellationToken::new()))
            .expect("the second candidate, on the same model");
        assert_eq!(model.unloads.load(Ordering::SeqCst), 0);

        drop(job);
        cx.run_until_parked();
        assert_eq!(
            model.unloads.load(Ordering::SeqCst),
            1,
            "the press was dropped rather than deferred"
        );
        host.read_with(cx, |host, _| assert_eq!(host.loaded(), &Loaded::No));
    }

    /// F36 through a real host (D800–D802): with a job of the batch queue
    /// holding the model the main window's Unload is greyed, a press is
    /// refused — nothing unloaded, then or when the job ends — and once
    /// nothing holds it a press unloads it, the button goes, and the next
    /// job loads it again by the usual road with the duty as it was.
    #[gpui::test]
    fn the_main_windows_unload_waits_for_nothing_and_unloads_only_an_idle_model(
        cx: &mut gpui::TestAppContext,
    ) {
        let model = Arc::new(Model::default());
        let host = host_over(model.clone(), Keeping::OnDemand, cx);
        let handle = host.read_with(cx, |host, _| host.handle.clone());
        assert_eq!(
            host.read_with(cx, |host, _| host.unload_offer()),
            UnloadOffer::Absent,
            "offered before anything was loaded"
        );

        let job = block_on(handle.for_job()).expect("the double is on duty");
        cx.run_until_parked();
        assert_eq!(
            host.read_with(cx, |host, _| host.unload_offer()),
            UnloadOffer::InUse(Use::Rewrite)
        );
        let answer = host.update(cx, |host, cx| host.unload_unused(cx));
        assert_eq!(answer, Unloaded::InUse(Use::Rewrite));
        cx.run_until_parked();
        assert_eq!(
            model.unloads.load(Ordering::SeqCst),
            0,
            "unloaded under a running job"
        );

        drop(job);
        cx.run_until_parked();
        assert_eq!(
            model.unloads.load(Ordering::SeqCst),
            0,
            "a refused press was carried out when the job ended"
        );
        assert_eq!(
            host.read_with(cx, |host, _| host.unload_offer()),
            UnloadOffer::Ready
        );

        let answer = host.update(cx, |host, cx| host.unload_unused(cx));
        assert_eq!(answer, Unloaded::Done);
        cx.run_until_parked();
        assert_eq!(model.unloads.load(Ordering::SeqCst), 1);
        host.read_with(cx, |host, _| {
            assert_eq!(host.loaded(), &Loaded::No);
            assert_eq!(host.unload_offer(), UnloadOffer::Absent);
            assert!(
                host.idle.is_none(),
                "an unloaded model left its timer armed"
            );
        });
        assert_eq!(
            host.update(cx, |host, cx| host.unload_unused(cx)),
            Unloaded::NothingLoaded
        );

        // Nothing else moved: the same engine in the slot, and the next job
        // loads the model again.
        let job = block_on(handle.for_job()).expect("still on duty");
        cx.run_until_parked();
        assert!(matches!(
            host.read_with(cx, |host, _| host.loaded().clone()),
            Loaded::Yes { .. }
        ));
        assert_eq!(model.warmups.load(Ordering::SeqCst), 2);
        drop(job);
    }

    /// D801: every holder is counted as who it is — a rewrite through the
    /// handle, a template's check or adaptation, the Engine page's Check —
    /// and the main window's button names it while it holds the engine.
    #[gpui::test]
    fn every_holder_is_counted_as_who_it_is(cx: &mut gpui::TestAppContext) {
        let (release, gate) = flume::unbounded();
        let model = Arc::new(Model {
            gate: Some(gate),
            ..Model::default()
        });
        let host = host_over(model.clone(), Keeping::OnDemand, cx);
        let handle = host.read_with(cx, |host, _| host.handle.clone());
        assert_eq!(handle.in_use(), None);

        let job = block_on(handle.for_job()).expect("on duty");
        assert_eq!(handle.in_use(), Some(Use::Rewrite));
        drop(job);
        assert_eq!(handle.in_use(), None);
        let job = block_on(handle.for_job_as(Use::Template)).expect("on duty");
        assert_eq!(handle.in_use(), Some(Use::Template));
        drop(job);
        assert_eq!(handle.in_use(), None);

        host.update(cx, |host, cx| host.run_check(cx));
        cx.run_until_parked();
        assert_eq!(handle.in_use(), Some(Use::Check));
        assert_eq!(
            host.read_with(cx, |host, _| host.unload_offer()),
            UnloadOffer::InUse(Use::Check)
        );
        release.send(()).expect("the double waits");
        cx.run_until_parked();
        assert_eq!(handle.in_use(), None);
        assert_eq!(handle.busy(), 0);
        assert_eq!(
            host.read_with(cx, |host, _| host.unload_offer()),
            UnloadOffer::Ready
        );
    }

    /// D803, the race: a job counted in after an unload began but before
    /// it reached the engine — the batch queue's, whose thread takes the
    /// engine whenever an item starts — waits for it to land, so nothing
    /// the job asks reaches the model ahead of the unload. The job's future
    /// is polled by hand here, because the test scheduler refuses a wake
    /// from another thread; the lock and the latch are the same on any.
    /// Red with the wait in `for_job_as` deleted: the job goes on at once,
    /// with the unload still to come.
    #[gpui::test]
    fn a_job_counted_in_while_the_model_unloads_waits_for_the_unload(
        cx: &mut gpui::TestAppContext,
    ) {
        use std::future::Future as _;
        use std::task::{Context as TaskContext, Poll, Waker};

        let model = Arc::new(Model::default());
        let host = host_over(model.clone(), Keeping::OnDemand, cx);
        let handle = host.read_with(cx, |host, _| host.handle.clone());
        host.update(cx, |host, cx| host.load(cx));
        cx.run_until_parked();

        // The press: the unload is begun, and its task has not run yet.
        let answer = host.update(cx, |host, cx| host.unload_unused(cx));
        assert_eq!(answer, Unloaded::Done);
        assert_eq!(model.unloads.load(Ordering::SeqCst), 0);

        let mut taking = Box::pin(handle.for_job());
        let mut context = TaskContext::from_waker(Waker::noop());
        assert!(
            taking.as_mut().poll(&mut context).is_pending(),
            "the job went on before the unload had landed"
        );
        assert_eq!(handle.busy(), 1, "the waiting job is not counted");

        cx.run_until_parked();
        assert_eq!(model.unloads.load(Ordering::SeqCst), 1);
        let job = match taking.as_mut().poll(&mut context) {
            Poll::Ready(Ok(job)) => job,
            Poll::Ready(Err(error)) => panic!("refused: {error:?}"),
            Poll::Pending => panic!("the job still waits once the unload has landed"),
        };
        drop(job);
    }

    /// D803, the other half: an unload decided while nothing was counted,
    /// with a job counted in before it began, unloads nothing — the gate
    /// sees the job — and the event is decided again with the job counted:
    /// the idle timer's dropped (the job's end arms it again), Unload now
    /// and another model deferred until the job ends, the main window's
    /// refused. Red with the `busy` test in `begin_unload` deleted.
    #[gpui::test]
    fn an_unload_a_job_got_ahead_of_unloads_nothing(cx: &mut gpui::TestAppContext) {
        let model = Arc::new(Model::default());
        let host = host_over(model.clone(), Keeping::OnDemand, cx);
        let handle = host.read_with(cx, |host, _| host.handle.clone());
        let job = block_on(handle.for_job()).expect("on duty");
        cx.run_until_parked();
        assert!(matches!(
            host.read_with(cx, |host, _| host.loaded().clone()),
            Loaded::Yes { .. }
        ));

        // Each as the policy decided it a moment before the job counted
        // itself in.
        host.update(cx, |host, cx| {
            for event in [
                Event::IdleElapsed,
                Event::UnloadAsked,
                Event::UnloadIfUnused,
                Event::DutyChanged,
            ] {
                host.decide_and_run(event, false, cx);
            }
        });
        cx.run_until_parked();
        assert_eq!(
            model.unloads.load(Ordering::SeqCst),
            0,
            "unloaded under a job that was counted first"
        );
        host.read_with(cx, |host, _| {
            assert!(matches!(host.loaded(), Loaded::Yes { .. }));
            assert_eq!(
                host.deferred,
                vec![Event::UnloadAsked, Event::DutyChanged],
                "decided again as though nothing ran"
            );
        });
        assert!(handle.swap_pending(), "another model was not deferred");
        assert_eq!(
            handle.described().map(|info| info.model_id),
            Ok("double".to_owned()),
            "the engine was swapped under the job"
        );

        drop(job);
        cx.run_until_parked();
        assert_eq!(
            model.unloads.load(Ordering::SeqCst),
            1,
            "Unload now was not carried out when the job ended"
        );
    }

    /// The price's two facts follow the engine in the slot: the executor
    /// from who is on duty and whether a GPU takes the layers, the rate
    /// from the last Check of **this** engine — and another duty forgets
    /// both.
    #[gpui::test]
    fn the_pace_follows_the_duty_and_the_check(cx: &mut gpui::TestAppContext) {
        let model = Arc::new(Model::default());
        let host = host_over(model, Keeping::OnDemand, cx);
        let handle = host.read_with(cx, |host, _| host.handle.clone());
        assert_eq!(
            handle.pace(),
            Pace {
                executor: Some(Executor::LocalCpu),
                tokens_per_second: None,
            },
            "a machine whose backends are not known yet is priced as a CPU"
        );

        host.update(cx, |host, _| {
            host.check_done(CheckOutcome::Answered {
                load_ms: Some(900),
                tokens: 16,
                per_second: Some(12.5),
                text: "one two".to_owned(),
            });
        });
        assert_eq!(handle.pace().tokens_per_second, Some(12.5));
        // A check with nothing to time keeps the last figure.
        host.update(cx, |host, _| host.check_done(CheckOutcome::Cancelled));
        assert_eq!(handle.pace().tokens_per_second, Some(12.5));

        // The backends land: a GPU takes the layers, the same engine stays.
        host.update(cx, |host, cx| {
            let mut reading = host.reading.clone().expect("a reading");
            reading.options.gpu = Some(true);
            host.preferences_moved(reading, cx);
        });
        assert_eq!(handle.pace().executor, Some(Executor::LocalGpu));
        assert_eq!(handle.pace().tokens_per_second, Some(12.5));

        // Nobody on duty: nothing to price, and no rate from before.
        host.update(cx, |host, cx| {
            let mut reading = host.reading.clone().expect("a reading");
            reading.performer = None;
            host.preferences_moved(reading, cx);
        });
        cx.run_until_parked();
        assert_eq!(handle.pace(), Pace::default());
    }

    #[test]
    fn an_endpoint_is_priced_as_one_wherever_it_is() {
        let remote = Remote {
            profile: None,
            provider: crate::engine::Provider::Ollama,
            endpoint: "http://127.0.0.1:11434/api/chat".to_owned(),
            origin: "http://127.0.0.1:11434".to_owned(),
            model: "qwen3".to_owned(),
            temperature: 0.9,
            reasoning: crate::engine::ReasoningEffort::None,
            timeout: 120,
            account: None,
            on_this_machine: true,
        };
        for gpu in [None, Some(false), Some(true)] {
            assert_eq!(
                executor_of(&Performer::Endpoint(remote.clone()), gpu),
                Executor::Endpoint
            );
        }
    }

    #[test]
    fn the_handle_crosses_threads() {
        fn send_sync_clone<T: Send + Sync + Clone>() {}
        send_sync_clone::<EngineHandle>();
    }

    #[test]
    fn a_check_shows_at_most_eighty_characters() {
        assert_eq!(shown("  ready \n"), "ready");
        assert_eq!(shown("one two\nthree\n\nfour"), "one two three four");
        let spaced = format!("{} tail", "a".repeat(CHECK_SHOWN - 1));
        assert!(
            shown(&spaced).ends_with("a…"),
            "a space before the ellipsis"
        );
        let long = "a".repeat(200);
        let cut = shown(&long);
        assert_eq!(cut.chars().count(), CHECK_SHOWN + 1);
        assert!(cut.ends_with('…'));
    }

    #[test]
    fn the_idle_span_is_the_row_in_minutes() {
        let policy = LocalPolicy {
            keeping: Keeping::OnDemand,
            idle_minutes: 1,
            lock: false,
            speculative: true,
        };
        assert_eq!(
            policy.keep(),
            Keep::OnDemand {
                idle: Duration::from_secs(60)
            }
        );
        assert_eq!(
            LocalPolicy {
                keeping: Keeping::Resident,
                ..policy
            }
            .keep(),
            Keep::Resident
        );
        for keeping in Keeping::ALL {
            assert_eq!(Keeping::parse(keeping.id()), Some(keeping));
        }
        assert_eq!(Keeping::parse("forever"), None);
    }
}
