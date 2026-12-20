//! Who serves a role, and how — the one place that question is
//! answered.
//!
//! Two things in this product can rewrite a document, and they are not
//! interchangeable. One is an **endpoint**: an HTTP server described by
//! the Engine page, or by one of the profiles saved from it
//! ([`crate::profile`]). The other is **this machine**: a downloaded
//! GGUF chosen for a role on the Models page
//! ([`crate::models`]). They differ in the only way that matters to a
//! user — whether the document leaves the computer — so which one
//! answers is a decision, not a detail, and it is made here rather than
//! at each call site.
//!
//! # The shape, and why it is a value
//!
//! [`on_duty`] is a pure function over a [`Roster`] the caller has
//! already gathered. Nothing here opens the database, hashes a file,
//! probes the machine or asks the credential store: every one of those
//! blocks, and three of them can put a dialog on screen. The window
//! gathers the roster from state it is already holding; a future CLI
//! gathers the same fields from the same `config` functions. What comes
//! back is a [`Duty`] — either a [`Performer`] with everything a
//! request needs, or a [`Vacancy`] saying why nobody is on it.
//!
//! # The switch is the provider, and there is no fallback
//!
//! [`Provider::Off`] is not "nothing configured". It is *not over
//! HTTP*, and the role falls to the machine. Anything else and the
//! endpoint serves, because typing one is a deliberate act.
//!
//! When the chosen side cannot serve, the answer is a [`Vacancy`]
//! naming the reason — **never** the other side. A silent fall back
//! from an endpoint to local weights would rewrite with a model the
//! user did not pick; the reverse would put a document on the wire
//! because a file was missing from a disk. Both are the class of
//! failure this repository refuses everywhere else — the MCP tool that
//! refuses rather than reporting a document clean, the profile applied
//! whole or not at all — and this is the same rule in the same voice.
//! `a_missing_local_model_is_never_answered_by_the_network` and
//! `an_endpoint_that_will_not_send_is_never_answered_by_the_machine`
//! are the two halves of the gate.
//!
//! # What crosses the boundary, and what does not
//!
//! A [`Remote`] carries the *account* a key is filed under, never the
//! key. The credential store is read when a request is about to be
//! sent, on the thread that sends it, by the code that has somewhere to
//! put a failure — not on the frame that drew this answer. The key
//! check here is a pre-flight: it reports what the store has already
//! said, and an account nobody has asked about reads as
//! [`KeyState::Unknown`], which is not a refusal.
//!
//! A [`Local`] carries the path to the weight file and nothing about
//! how to load it. That boundary is the one `heretic-lazy-shot` draws
//! between its downloader and Tesseract: `ensure_language` hands back
//! the *datapath* and the recognizer never learns where the file came
//! from. Ours is `Downloads::weights_path` handing back a `.gguf` that
//! `wipemark-engine` opens, which is also why `wipemark-models` is not
//! allowed to depend on `wipemark-engine` — see
//! `scripts/check-dep-direction.sh`.
//!
//! # Calling the logic
//!
//! [`engine_for`] is where a [`Performer`] becomes a
//! [`RewriteEngine`]: the machine becomes a `LocalEngine` in a build with
//! `local-llama`, and a refusal that says so — `Unavailable::NotBuilt` —
//! in one without; an endpoint becomes an `HttpEngine` in every build,
//! holding the key it is handed (E2-3). It never hands back a
//! [`fake::FakeEngine`](wipemark_engine::fake::FakeEngine): an engine
//! that returns plausible text with no model behind it is exactly the
//! failure `a_tool_that_cannot_run_refuses_rather_than_reporting_nothing` exists
//! to prevent, one layer down. *When* the engine holds its model is not
//! decided here either: that is [`crate::engine_host`].

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use wipemark_core::Vendor;
use wipemark_engine::strata::Kind;
use wipemark_engine::{
    ChatRefusal, ChatSupport, EngineError, EngineInfo, HttpConfig, HttpEngine, HttpProvider,
    Reasoning, RewriteEngine, StrataConfig, StrataEngine, Unavailable,
};
use wipemark_i18n::{t, Message};
use wipemark_models::host::{fit, fit_mb, Fit, Host};
use wipemark_models::manifest::{Format, Manifest, ModelEntry, Role};
use wipemark_models::store::State;
use wipemark_models::user::UserModel;
use wipemark_secret::Secret;

use crate::engine::{
    account_of, refusal, Choice, EngineSettings, KeyState, Provider, ReasoningEffort, Refusal,
};
use crate::profile::{self, Profile, Standing};

/// Which side serves, and in what order.
///
/// The switch used to be the provider dropdown: `Provider::Off` meant
/// "not over HTTP", so the role fell to this machine, and anything else
/// meant the endpoint. That rule was right and completely invisible —
/// a person with a model downloaded *and* a server configured had no
/// way to say which one they wanted, and no way to see which one they
/// were getting. This is that rule with a name and a control.
///
/// Two of the four are exclusive and two are ordered. An ordered choice
/// is not a silent fallback: the surface says which side answered and
/// why the other one did not, and `allow_remote` still has to be on
/// before anything leaves this machine — the default-deny rule is
/// untouched and is what actually protects a document.
///
/// [`EndpointFirst`](Self::EndpointFirst) is the default because it
/// reproduces the old behaviour exactly. A side that was never set up
/// does not count as passed over, so an install with no provider still
/// falls to the machine with nothing to announce, and an install with
/// one still uses it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Serves {
    /// This machine, and nowhere else. A configured endpoint is
    /// ignored rather than used as a safety net.
    MachineOnly,
    /// The endpoint, and nothing local.
    EndpointOnly,
    /// This machine when it can, the endpoint when it cannot. The one
    /// choice that can move a document off this machine because
    /// something local was missing, which is why the banner says so in
    /// as many words when it happens.
    MachineFirst,
    /// The endpoint when it can, this machine when it cannot.
    #[default]
    EndpointFirst,
    /// A Strata engine on this machine, started from the run configuration
    /// the `engine.strata.config` row names, and nothing else (D878). Set up
    /// by its configuration, not on the Engine page: the selector offers it
    /// only while it is the stored value, so a person who chose it can see
    /// it and leave it, and nobody is offered an engine they cannot set up
    /// in the window.
    Strata,
    /// A Basalt engine, the same way, by the `engine.basalt.config` row
    /// (D888), and only on a machine with a card it runs on ([`runs_here`],
    /// D889).
    Basalt,
}

impl Serves {
    /// Every choice, in the order the selector lists them: the two that
    /// commit first, then the two that rank.
    pub const ALL: [Serves; 4] = [
        Self::MachineOnly,
        Self::EndpointOnly,
        Self::MachineFirst,
        Self::EndpointFirst,
    ];

    /// Every stored value this build reads: [`Serves::ALL`] and the two
    /// set up by their configurations (D878, D888).
    pub const KNOWN: [Serves; 6] = [
        Self::MachineOnly,
        Self::EndpointOnly,
        Self::MachineFirst,
        Self::EndpointFirst,
        Self::Strata,
        Self::Basalt,
    ];

    /// The stored value. A format: never translated, and never derived
    /// from the label.
    pub fn id(self) -> &'static str {
        match self {
            Self::MachineOnly => "machine",
            Self::EndpointOnly => "endpoint",
            Self::MachineFirst => "machine-first",
            Self::EndpointFirst => "endpoint-first",
            Self::Strata => Kind::Strata.id(),
            Self::Basalt => Kind::Basalt.id(),
        }
    }

    /// Read a stored value back. `None` for anything else — the
    /// caller's answer is the default and the row left alone, the
    /// bargain every other preference makes.
    pub fn parse(value: &str) -> Option<Self> {
        Self::KNOWN
            .into_iter()
            .find(|choice| choice.id() == value.trim())
    }

    pub fn label(self) -> String {
        t(match self {
            Self::MachineOnly => Message::SettingsEngineServesMachine,
            Self::EndpointOnly => Message::SettingsEngineServesEndpoint,
            Self::MachineFirst => Message::SettingsEngineServesMachineFirst,
            Self::EndpointFirst => Message::SettingsEngineServesEndpointFirst,
            Self::Strata => Message::SettingsEngineServesStrata,
            Self::Basalt => Message::SettingsEngineServesBasalt,
        })
    }

    /// The engine process this choice is, when it is one: started from its
    /// own run configuration, and exclusive as [`MachineOnly`](Self::MachineOnly)
    /// is.
    pub fn process(self) -> Option<Kind> {
        match self {
            Self::Strata => Some(Kind::Strata),
            Self::Basalt => Some(Kind::Basalt),
            Self::MachineOnly | Self::EndpointOnly | Self::MachineFirst | Self::EndpointFirst => {
                None
            }
        }
    }

    /// Whether this machine is asked first.
    ///
    /// `pub` for one reader outside this module: the setup walk-through
    /// shows the model step or the endpoint step depending on which
    /// side the user put first, and re-deriving that from four variants
    /// there would be a second spelling of this rule.
    pub fn machine_leads(self) -> bool {
        matches!(self, Self::MachineOnly | Self::MachineFirst)
    }

    /// Whether the side that is not asked first may answer at all.
    fn ranks(self) -> bool {
        matches!(self, Self::MachineFirst | Self::EndpointFirst)
    }
}

/// Whether this machine runs an engine of `kind`, or `None` while the
/// machine has not been looked at (D889).
///
/// Basalt's kernels are built for one architecture, NVIDIA's Blackwell — the
/// RTX 50 series — so anything else, a card nothing could be learned of
/// included, is a no: an engine is offered where it is known to run. Strata
/// runs on more than one, and which is its own to say when it starts.
pub fn runs_here(kind: Kind, host: Option<Host>) -> Option<bool> {
    match kind {
        Kind::Strata => Some(true),
        Kind::Basalt => host.map(|host| host.blackwell == Some(true)),
    }
}

/// What the "who rewrites" selector offers, when `current` is stored: the
/// four of [`Serves::ALL`], and an engine process that can be put to work —
/// its run configuration named among `set_up`, and this machine one it runs
/// on (D889). The one stored is always there, so a person whose choice cannot
/// serve sees it and can leave it (D878).
pub fn serves_offered(
    current: Serves,
    set_up: &[&EngineProcess],
    host: Option<Host>,
) -> Vec<Serves> {
    let ready = |kind: Kind| {
        runs_here(kind, host) == Some(true)
            && set_up
                .iter()
                .any(|process| process.kind == kind && process.mismatch().is_none())
    };
    let processes = Serves::KNOWN.into_iter().filter(|choice| {
        choice
            .process()
            .is_some_and(|kind| *choice == current || ready(kind))
    });
    Serves::ALL.into_iter().chain(processes).collect()
}

/// The rows of the "who rewrites" selector, one for each of
/// [`serves_offered`]'s.
pub fn serves_choices(offered: &[Serves]) -> Vec<Choice<Serves>> {
    offered
        .iter()
        .map(|choice| Choice::new(*choice, choice.label(), choice.id()))
        .collect()
}

/// Whose engine settings answer for the HTTP side.
///
/// Two states rather than an `Option`, because neither is an absence.
/// [`Live`](Self::Live) is the Engine page as it stands — the last
/// thing the user chose, saved under a name or not — and it is what a
/// window asks with. [`Named`](Self::Named) is a profile pinned on
/// purpose: a `--profile` flag, an MCP argument, a queued job that
/// recorded which endpoint it was set up against.
///
/// A name nobody saved is a [`Vacancy::NoSuchProfile`] and never a
/// quiet fall back to the live settings, for the reason the whole
/// module has no fallbacks: a job pinned to "work" that ran against
/// whatever the page happened to show is a job that did something other
/// than what it said.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick<'a> {
    Live,
    Named(&'a str),
}

/// What one catalogue entry is on this machine.
///
/// The two facts together, because a caller needs both and reading them
/// apart invites the pair where the state says present and the path
/// says nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnDisk {
    pub state: State,
    /// The primary weight file, when there is one to hand an engine.
    /// `None` for anything not whole — the path to a `.part` is a path
    /// to a file no runtime can open.
    pub weights: Option<PathBuf>,
}

/// Everything the decision reads, gathered once by the caller.
///
/// Borrowed rather than owned so that a window can build one on the
/// frame without cloning a catalogue into it.
pub struct Roster<'a> {
    /// The Engine page as it stands.
    pub live: &'a EngineSettings,
    /// Every saved profile, and the pointer at the one last applied.
    /// The pointer is a hint — [`profile::standing`] decides by
    /// comparing values, so a pointer at a deleted profile never
    /// becomes a name in a report.
    pub profiles: &'a [Profile],
    pub active: Option<&'a str>,
    /// What the credential store has said, per account. An account
    /// nobody has asked about is missing rather than [`KeyState::Absent`],
    /// and reads as [`KeyState::Unknown`]: "I have not looked" and
    /// "there is nothing there" have different fixes.
    pub keys: &'a BTreeMap<String, KeyState>,
    /// The catalogue this build ships.
    pub catalogue: &'a Manifest,
    /// The models the person added (E8-1). A chosen id the catalogue does
    /// not have is looked for here — the two never share an id (D400) — and
    /// what is on disk for one is in [`Roster::on_disk`] under its id, as a
    /// catalogue entry's is.
    pub added: &'a [UserModel],
    /// Whether this build writes each added model's chat format, by id, as
    /// the scan read it off the header (D407). An id missing from it has not
    /// been read, which is not a refusal.
    pub chats: &'a BTreeMap<String, ChatSupport>,
    /// Which model answers for which role. One entry per role that has
    /// a choice recorded; a role missing from it has none.
    pub chosen: &'a BTreeMap<Role, String>,
    /// What the last scan of the models directory found, per entry id.
    pub on_disk: &'a BTreeMap<String, OnDisk>,
    /// Whether the models directory has been read since the application
    /// started — the first scan, which loads the ggml backends with it, has
    /// landed. Until it has, [`on_disk`](Self::on_disk) and
    /// [`chats`](Self::chats) are empty because nobody has looked, and a
    /// chosen model missing from them is not missing: the duty is
    /// [`Vacancy::Starting`] (F26, D745).
    pub looked: bool,
    /// What this machine can hold. `None` until the probe answers, and
    /// it stays `None` on a machine the probe cannot read.
    pub host: Option<Host>,
    /// Which side the user asked for, and in what order.
    pub serves: Serves,
    /// The Engine page's `engine.local.speculative`: whether a model on this
    /// machine decodes with its draft when one is downloaded (D485).
    pub speculative: bool,
    /// The `engine.strata.config` row and the model its run configuration
    /// names, when a configuration is named (D878). Read only under
    /// [`Serves::Strata`].
    pub strata: Option<&'a EngineProcess>,
    /// The `engine.basalt.config` row, the same way, read only under
    /// [`Serves::Basalt`] (D888).
    pub basalt: Option<&'a EngineProcess>,
}

/// The saved profile a set of settings came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    pub id: String,
    pub name: String,
}

/// Weights on this machine.
#[derive(Debug, Clone, PartialEq)]
pub struct Local {
    /// The catalogue id — the identity, and what a report names.
    pub id: String,
    pub display: String,
    /// The file an engine opens. Absolute, and inside the models
    /// directory: `Downloads::weights_path` is the only thing that
    /// derives it and it refuses an id that would escape.
    pub weights: PathBuf,
    pub format: Format,
    /// The context window the catalogue records for this entry. A
    /// default and not a limit — a caller with a reason may ask for
    /// less, and the memory estimate in the manifest was made at this
    /// number.
    pub ctx: u32,
    pub vendor: Vendor,
    /// Whether this machine has room, as
    /// [`host::fit`](wipemark_models::host::fit) judged it.
    ///
    /// Carried, never enforced. `fit` answers on RAM and does not claim
    /// to predict speed, and a model refused on a machine that could
    /// have run it is the worse of the two mistakes — so this reaches
    /// the surface as something to say, not as a reason to withhold a
    /// performer.
    pub fit: Fit,
    /// Whether a speculative draft decodes beside it, and why not when
    /// not (E2-dflash2, D485).
    pub draft: Speculation,
}

/// Whether a speculative draft decodes beside the model on this machine
/// (E2-dflash2, D485), decided with the rest of the duty from what the
/// roster already holds: the catalogue's draft for the model, what is on
/// the disk, the row, and the machine's memory. The model is on duty
/// either way — a draft only makes it faster — and the load may still
/// refuse a draft this says goes beside it (the engine says why then).
#[derive(Debug, Clone, PartialEq)]
pub enum Speculation {
    /// The draft is loaded beside the model.
    Beside(DraftFile),
    /// The model is loaded alone.
    Alone(NoDraft),
}

impl Speculation {
    /// The draft that goes beside the model, when one does.
    pub fn beside(&self) -> Option<&DraftFile> {
        match self {
            Speculation::Beside(draft) => Some(draft),
            Speculation::Alone(_) => None,
        }
    }
}

/// A draft on this machine, whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftFile {
    /// The catalogue id.
    pub id: String,
    pub display: String,
    pub weights: PathBuf,
    /// What the catalogue pins it to: its identity in a job's fingerprint
    /// (D483).
    pub sha256: String,
}

/// Why a model on this machine decodes without a draft.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoDraft {
    /// The catalogue has none for it: nothing to say.
    NoneMade,
    /// The Engine page's row is off.
    Off,
    /// The catalogue has one, and it is not on this machine, whole.
    NotHere {
        id: String,
        display: String,
        state: State,
    },
    /// This machine has no room for the model and its draft together, by
    /// the catalogue's figures — `need_mb` is both.
    NoRoom { need_mb: u64, have_mb: u64 },
}

/// An endpoint over HTTP.
#[derive(Debug, Clone, PartialEq)]
pub struct Remote {
    /// The profile these settings came from, when they came from one.
    /// `None` for settings that match no saved profile, which is a
    /// state and not a fault — an unsaved endpoint sends perfectly
    /// well.
    pub profile: Option<Named>,
    pub provider: Provider,
    /// Where a request actually goes: the base URL plus the path the
    /// provider uses. Built here so that no caller appends one twice.
    pub endpoint: String,
    /// Scheme, host and port, and nothing else — what a status line
    /// shows a person and what a report names. The path is left out for
    /// the reason it is left out of [`account`](Self::account): it is
    /// not part of the identity of the machine at the other end.
    pub origin: String,
    /// The name the endpoint knows the model by, exactly as it spells
    /// it. Not a catalogue id — nothing local resolves it.
    pub model: String,
    pub temperature: f32,
    pub reasoning: ReasoningEffort,
    pub timeout: u32,
    /// The credential-store account the key is filed under, for a
    /// provider that takes one. The account, never the key: this value
    /// is built on the frame, and the frame is not where a keychain is
    /// read.
    pub account: Option<String>,
    /// Whether the endpoint is this machine. The banner's whole
    /// question, and the one fact a report has to carry either way.
    pub on_this_machine: bool,
}

/// An engine process on this machine, Strata's or Basalt's (D878, D888): the
/// run configuration it is started from, which is all this module knows of
/// it — the program, its model and its arguments are the file's, read when
/// the engine starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineProcess {
    /// The engine whose row names the configuration.
    pub kind: Kind,
    pub config: PathBuf,
    /// The engine the configuration starts, read with the rows at launch;
    /// `None` when it did not read (unknown). Another than `kind` is
    /// [`Vacancy::ProcessMismatch`].
    pub starts: Option<Kind>,
    /// The configuration's `model_name`, read with the rows at launch;
    /// `None` when it names none or did not read (unknown).
    pub model_name: Option<String>,
}

impl EngineProcess {
    /// The engine its configuration starts, when that is the other one.
    fn mismatch(&self) -> Option<Kind> {
        self.starts.filter(|starts| *starts != self.kind)
    }

    /// What a report names (D878, D887).
    pub fn model_id(&self) -> String {
        wipemark_engine::strata::model_id_of(&self.config, self.kind, self.model_name.as_deref())
    }
}

/// Who serves the role.
#[derive(Debug, Clone, PartialEq)]
pub enum Performer {
    Machine(Local),
    Endpoint(Remote),
    /// A Strata or a Basalt engine process on this machine (D878, D888).
    Process(EngineProcess),
}

impl Performer {
    /// What a report records for every attempt.
    pub fn info(&self) -> EngineInfo {
        match self {
            Performer::Machine(local) => EngineInfo {
                vendor: local.vendor,
                model_id: local.id.clone(),
                local: true,
                ctx_len: Some(local.ctx),
                draft: local.draft.beside().map(|draft| draft.sha256.clone()),
            },
            Performer::Endpoint(remote) => EngineInfo {
                vendor: vendor_of(&remote.origin, remote.provider),
                model_id: remote.model.clone(),
                local: remote.on_this_machine,
                // The server's business. A settings page cannot know it
                // and will not guess: E2 fills it in from what the
                // endpoint reports, and until then unknown stays
                // unknown.
                ctx_len: None,
                draft: None,
            },
            Performer::Process(process) => EngineInfo {
                vendor: Vendor::OpenLlm,
                model_id: process.model_id(),
                local: true,
                // The engine says its window once it has started; a
                // report's identity is made before that. Unknown.
                ctx_len: None,
                draft: None,
            },
        }
    }

    /// Whether the document stays on this machine.
    ///
    /// True for local weights, and true for an endpoint on loopback —
    /// an Ollama on `127.0.0.1` is this machine however the request
    /// gets there.
    pub fn stays_on_this_machine(&self) -> bool {
        match self {
            Performer::Machine(_) | Performer::Process(_) => true,
            Performer::Endpoint(remote) => remote.on_this_machine,
        }
    }

    /// Where this performer sends a document, as an item's consent names it
    /// (D361): this machine — local weights, or an endpoint on loopback —
    /// or away, to the endpoint's origin. One rule for the window that
    /// records a consent and the engine host that says where the engine it
    /// hands out sends one (D370).
    pub fn whereto(&self) -> wipemark_queue::Whereto {
        match self {
            Performer::Endpoint(remote) if !self.stays_on_this_machine() => {
                wipemark_queue::Whereto::Away(remote.origin.clone())
            }
            Performer::Machine(_) | Performer::Endpoint(_) | Performer::Process(_) => {
                wipemark_queue::Whereto::Here
            }
        }
    }
}

/// Why nobody is on duty.
///
/// Never a fault on its own: Layer A is deterministic, complete without
/// an engine and never gated behind one, so an empty post is a product
/// that still works and says what it is not doing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Vacancy {
    /// The endpoint would not send. [`engine::refusal`](crate::engine::refusal)'s
    /// answer, passed through rather than re-worded — the pane already
    /// has a sentence for each one, and two vocabularies for one rule
    /// is how they drift.
    Endpoint(Refusal),
    /// A profile was pinned by name and there is none by that name.
    NoSuchProfile { named: String },
    /// No model has been chosen for this role.
    NoModelChosen,
    /// The chosen id names an entry this build's catalogue does not
    /// have. A downgrade, or a catalogue that dropped it.
    ModelGone { id: String },
    /// The chosen entry no longer declares this role. A model chosen to
    /// rewrite that has since become an embedder is not a rewriter with
    /// a warning beside it.
    ModelDoesNotServe { id: String },
    /// The chosen model is not on this machine, whole. The state says
    /// which of "never downloaded", "half downloaded" and "does not
    /// match the catalogue" it is, because the three have three
    /// different fixes.
    ModelNotHere { id: String, state: State },
    /// The chosen model is one the person added (E8-1), and its file is
    /// not the one that was added: `state` is `Corrupt` for a file that
    /// changed or could not be read, `Absent` for one that is gone or not
    /// looked at yet. Its own variant because the fix is not a download.
    AddedModelNotHere { id: String, state: State },
    /// The chosen model is one the person added, and this build does not
    /// write its chat format (D407): the load would read the whole file and
    /// refuse it, on every Check and every rewrite — so it is not on duty,
    /// as a changed file is not (D438).
    AddedModelUnsupported { id: String, why: ChatRefusal },
    /// A model on this machine is chosen, and the models directory has not
    /// been read yet ([`Roster::looked`]): whether it is here is unknown,
    /// and unknown is never "no" (F26, D745). The engine is on its way —
    /// the first scan reads the folder and loads the backends, which on the
    /// first launch of a new build took 34 s — so this is the one vacancy
    /// that is not "no engine configured" on the status bar, and it passes
    /// by itself.
    Starting,
    /// A Strata or a Basalt engine is chosen and no run configuration is
    /// named for it: its row, `engine.strata.config` or
    /// `engine.basalt.config`, is empty (D878, D888).
    ProcessNotSetUp(Kind),
    /// A Basalt engine is chosen, and no card it runs on was found here
    /// ([`runs_here`], D889).
    BasaltHasNoCard,
    /// One of the two is chosen and its row names a run configuration that
    /// starts the other (D888): said before anything starts, and never
    /// answered by the engine the file happens to name.
    ProcessMismatch {
        chosen: Kind,
        starts: Kind,
        config: PathBuf,
    },
}

/// The answer.
#[derive(Debug, Clone, PartialEq)]
pub enum Duty {
    Assigned {
        /// Boxed: inline, an assigned duty is 264 bytes on Windows —
        /// where a `PathBuf` is 32 — against a vacancy's 56
        /// (`clippy::large_enum_variant`).
        performer: Box<Performer>,
        /// Why the side that was asked first is not the one answering.
        ///
        /// `None` when the answer was the first choice, **and** when
        /// the side that was passed over had never been set up — a
        /// provider nobody chose did not lose a contest, and announcing
        /// that it lost one would put a sentence on screen about a
        /// configuration that does not exist. `Some` is the case a
        /// surface has to say out loud: something the user configured
        /// could not answer, and the other side did.
        instead_of: Option<Vacancy>,
    },
    Vacant(Vacancy),
}

impl Duty {
    /// Somebody is on duty, first choice or second.
    pub fn assigned(performer: Performer) -> Self {
        Duty::Assigned {
            performer: Box::new(performer),
            instead_of: None,
        }
    }

    pub fn performer(&self) -> Option<&Performer> {
        match self {
            Duty::Assigned { performer, .. } => Some(performer),
            Duty::Vacant(_) => None,
        }
    }

    pub fn vacancy(&self) -> Option<&Vacancy> {
        match self {
            Duty::Vacant(vacancy) => Some(vacancy),
            Duty::Assigned { .. } => None,
        }
    }

    /// Nobody is on duty *yet*: the engine is starting (F26, D745).
    pub fn starting(&self) -> bool {
        matches!(self, Duty::Vacant(Vacancy::Starting))
    }

    /// The side that was asked first and could not answer, when this
    /// duty went to the other one.
    pub fn instead_of(&self) -> Option<&Vacancy> {
        match self {
            Duty::Assigned { instead_of, .. } => instead_of.as_ref(),
            Duty::Vacant(_) => None,
        }
    }
}

/// Who serves `role`, reading `pick`'s settings for the HTTP side.
///
/// The whole rule, in the order it decides:
///
/// 1. `pick` names the settings. A name nobody saved stops here.
/// 2. [`Roster::serves`] says which side is asked first, and whether
///    the other one may answer at all.
/// 3. The side that answers either serves or explains itself, and a
///    second choice is announced rather than substituted.
pub fn on_duty(roster: &Roster, role: Role, pick: Pick) -> Duty {
    let (settings, pinned) = match pick {
        Pick::Live => (roster.live, None),
        Pick::Named(name) => match profile::by_name(roster.profiles, name) {
            Some(saved) => (
                &saved.settings,
                Some(Named {
                    id: saved.id.clone(),
                    name: saved.name.clone(),
                }),
            ),
            None => {
                return Duty::Vacant(Vacancy::NoSuchProfile {
                    named: name.to_owned(),
                })
            }
        },
    };

    let serves = roster.serves;
    // Exclusive, as `MachineOnly` is: a Strata or a Basalt engine that
    // cannot start is a refusal, never another engine (D878, D888).
    if let Some(kind) = serves.process() {
        // The card before the configuration: without one, nothing the row
        // could say would help (D889).
        match runs_here(kind, roster.host) {
            None => return Duty::Vacant(Vacancy::Starting),
            Some(false) => return Duty::Vacant(Vacancy::BasaltHasNoCard),
            Some(true) => {}
        }
        let named = match kind {
            Kind::Strata => roster.strata,
            Kind::Basalt => roster.basalt,
        };
        return match named {
            Some(process) => match process.mismatch() {
                Some(starts) => Duty::Vacant(Vacancy::ProcessMismatch {
                    chosen: kind,
                    starts,
                    config: process.config.clone(),
                }),
                None => Duty::assigned(Performer::Process(process.clone())),
            },
            None => Duty::Vacant(Vacancy::ProcessNotSetUp(kind)),
        };
    }
    let machine = || this_machine(roster, role);
    let server = || endpoint(roster, settings, pinned.clone());

    if serves.machine_leads() {
        in_order(machine(), serves.ranks().then_some(server))
    } else {
        in_order(server(), serves.ranks().then_some(machine))
    }
}

/// The side that was asked first, or the other one with the reason the
/// first was passed over.
///
/// When neither can answer, the complaint that reaches the surface is
/// the *configured* one. A side nobody set up says "there is no engine"
/// or "no model is chosen", and neither sentence helps somebody who has
/// half-configured the other side — reporting it would answer a
/// question nobody asked and bury the one they did.
///
/// A side that has not been read yet ([`Vacancy::Starting`]) is neither
/// passed over nor reported past: the duty is starting until it has been
/// (F26, D745).
fn in_order(
    first: Result<Performer, Vacancy>,
    second: Option<impl FnOnce() -> Result<Performer, Vacancy>>,
) -> Duty {
    let passed = match first {
        Ok(performer) => return Duty::assigned(performer),
        // A side still being read is not passed over (F26, D745): the
        // other one answering now would be a second choice made on a
        // guess — under `MachineFirst`, a document sent away for the
        // seconds a launch takes to look in the models folder.
        Err(Vacancy::Starting) => return Duty::Vacant(Vacancy::Starting),
        Err(passed) => passed,
    };
    let Some(second) = second else {
        return Duty::Vacant(passed);
    };
    match second() {
        Ok(performer) => {
            let announce = worth_announcing(&passed, &performer);
            Duty::Assigned {
                performer: Box::new(performer),
                instead_of: announce.then_some(passed),
            }
        }
        // The second side may still answer once it has been read: that is
        // what is said, not the first side's refusal (F26, D745).
        Err(Vacancy::Starting) => Duty::Vacant(Vacancy::Starting),
        // Neither can answer. A side nobody set up has nothing useful
        // to say, so the configured one speaks — unless neither was set
        // up, which is a fresh install, and then the side that was
        // asked first is the one whose absence the page describes.
        Err(other) => Duty::Vacant(if never_set_up(&passed) && !never_set_up(&other) {
            other
        } else {
            passed
        }),
    }
}

/// Whether passing a side over is worth saying out loud.
///
/// **Always**, when the answer moved the work off this machine. That is
/// the one fact a reader has to be given, and "there was no model to
/// use" is as good a reason to say it as any other — `MachineFirst` is
/// the choice that can do this, and it does not get to do it quietly.
///
/// **Never**, when a side nobody configured was skipped and the work
/// stayed here. A provider nobody chose did not lose a contest, and a
/// page saying it did would be describing a configuration that does not
/// exist.
fn worth_announcing(passed: &Vacancy, answered: &Performer) -> bool {
    !answered.stays_on_this_machine() || !never_set_up(passed)
}

/// A side nobody configured, as opposed to one that was configured and
/// cannot answer.
fn never_set_up(vacancy: &Vacancy) -> bool {
    matches!(
        vacancy,
        Vacancy::Endpoint(Refusal::NoEngine) | Vacancy::NoModelChosen
    )
}

/// The machine's answer: the model chosen for `role`, if it is here.
fn this_machine(roster: &Roster, role: Role) -> Result<Performer, Vacancy> {
    let Some(id) = roster.chosen.get(&role) else {
        return Err(Vacancy::NoModelChosen);
    };
    if let Some(added) = roster.added.iter().find(|model| model.id == *id) {
        return added_model(roster, role, added);
    }
    let Some(entry) = roster.catalogue.get(id) else {
        return Err(Vacancy::ModelGone { id: id.clone() });
    };
    if !entry.serves(role) {
        return Err(Vacancy::ModelDoesNotServe { id: id.clone() });
    }
    // Nobody has looked yet: not here is not known (F26, D745).
    if !roster.looked {
        return Err(Vacancy::Starting);
    }
    let found = roster.on_disk.get(id);
    let state = found.map_or(State::Absent, |on_disk| on_disk.state.clone());
    // Both halves, and both have to hold. A `Present` with no path is a
    // scan that answered about a file it could not name, and a path
    // under anything but `Present` is a `.part` or a file that failed
    // its hash.
    let whole = matches!(state, State::Present { .. });
    let Some(weights) = found
        .and_then(|on_disk| on_disk.weights.clone())
        .filter(|_| whole)
    else {
        return Err(Vacancy::ModelNotHere {
            id: id.clone(),
            state,
        });
    };

    Ok(Performer::Machine(Local {
        id: entry.id.clone(),
        display: entry.display.clone(),
        weights,
        format: entry.format,
        ctx: entry.ctx_default,
        vendor: entry.vendor().unwrap_or(Vendor::Unknown),
        fit: roster
            .host
            .map_or(Fit::Unknown, |machine| fit(entry, machine)),
        draft: speculation(roster, entry),
    }))
}

/// Whether the catalogue's draft for `entry` goes beside it (D485). In
/// the order a person would want to be told: there is none, the row is
/// off, it is not here, there is no room for both. A machine not yet read
/// has room — unknown is never "no".
fn speculation(roster: &Roster, entry: &ModelEntry) -> Speculation {
    let Some(draft) = roster.catalogue.draft_for(&entry.id) else {
        return Speculation::Alone(NoDraft::NoneMade);
    };
    if !roster.speculative {
        return Speculation::Alone(NoDraft::Off);
    }
    let found = roster.on_disk.get(&draft.id);
    let state = found.map_or(State::Absent, |on_disk| on_disk.state.clone());
    let whole = matches!(state, State::Present { .. });
    let (Some(weights), Some(sha256)) = (
        found
            .and_then(|on_disk| on_disk.weights.clone())
            .filter(|_| whole),
        draft.primary_file().and_then(|file| file.sha256.clone()),
    ) else {
        return Speculation::Alone(NoDraft::NotHere {
            id: draft.id.clone(),
            display: draft.display.clone(),
            state,
        });
    };
    let need_mb = entry.mem.min_ram_mb.saturating_add(draft.mem.min_ram_mb);
    if let Some(host) = roster.host {
        if matches!(fit_mb(need_mb, host), Fit::TooBig { .. }) {
            return Speculation::Alone(NoDraft::NoRoom {
                need_mb,
                have_mb: host.total_ram_mb,
            });
        }
    }
    Speculation::Beside(DraftFile {
        id: draft.id.clone(),
        display: draft.display.clone(),
        weights,
        sha256,
    })
}

/// A model the person added, chosen for `role` (E8-1): handed out exactly
/// as a catalogue entry is — built over its file, at its own context —
/// while its file is the one that was added, with a fit judged on its
/// estimate.
fn added_model(roster: &Roster, role: Role, added: &UserModel) -> Result<Performer, Vacancy> {
    if !added.serves(role) {
        return Err(Vacancy::ModelDoesNotServe {
            id: added.id.clone(),
        });
    }
    if !roster.looked {
        return Err(Vacancy::Starting);
    }
    let found = roster.on_disk.get(&added.id);
    let state = found.map_or(State::Absent, |on_disk| on_disk.state.clone());
    let whole = matches!(state, State::Present { .. });
    let Some(weights) = found
        .and_then(|on_disk| on_disk.weights.clone())
        .filter(|_| whole)
    else {
        return Err(Vacancy::AddedModelNotHere {
            id: added.id.clone(),
            state,
        });
    };
    // Its file is the one added; its chat format, one this build writes —
    // or the load reads every byte of it to refuse it (D438).
    if let Some(ChatSupport::Refused(why)) = roster.chats.get(&added.id) {
        return Err(Vacancy::AddedModelUnsupported {
            id: added.id.clone(),
            why: *why,
        });
    }
    let need = added.estimate().total_mb();
    Ok(Performer::Machine(Local {
        id: added.id.clone(),
        display: added.entry.name.clone(),
        weights,
        format: Format::Gguf,
        ctx: added.entry.ctx,
        // A GGUF run on this machine: an open-weight model, whoever made it.
        vendor: Vendor::OpenLlm,
        fit: roster
            .host
            .map_or(Fit::Unknown, |machine| fit_mb(need, machine)),
        // A file the person added has no draft: a draft is tied to the
        // catalogue model it was trained for (D484).
        draft: Speculation::Alone(NoDraft::NoneMade),
    }))
}

/// The endpoint's answer: the settings, if they would send.
fn endpoint(
    roster: &Roster,
    settings: &EngineSettings,
    pinned: Option<Named>,
) -> Result<Performer, Vacancy> {
    let account = settings
        .provider
        .takes_a_key()
        .then(|| account_of(&settings.base_url));
    let key = account
        .as_deref()
        .and_then(|account| roster.keys.get(account))
        .cloned()
        .unwrap_or_default();

    if let Some(refused) = refusal(settings, &key) {
        return Err(Vacancy::Endpoint(refused));
    }
    let Some(url) = settings.base_url.endpoint(settings.provider) else {
        // Only `Provider::Off` has no path, and `refusal` answers
        // `NoEngine` for it before this line. Kept as a refusal rather
        // than an `expect` because the alternative to a sentence is a
        // panic.
        return Err(Vacancy::Endpoint(Refusal::NoEngine));
    };

    // The live settings are not "no profile" merely because nothing was
    // pinned: when they match a saved one exactly, that is the name a
    // report should carry. `Modified` deliberately does not count — the
    // settings are no longer that profile's.
    let profile =
        pinned.or_else(
            || match profile::standing(roster.profiles, roster.active, settings) {
                Standing::Saved { id, name } => Some(Named { id, name }),
                Standing::Unsaved | Standing::Modified { .. } => None,
            },
        );

    Ok(Performer::Endpoint(Remote {
        profile,
        provider: settings.provider,
        endpoint: url,
        origin: settings.base_url.origin(),
        model: settings.model.clone(),
        temperature: settings.temperature,
        reasoning: settings.reasoning,
        timeout: settings.timeout,
        account,
        on_this_machine: !settings.base_url.leaves_this_machine(),
    }))
}

/// Who is behind an endpoint, as the report records it.
///
/// A floor rather than a promise: only the three commercial vendors' own
/// hosts are recognised. Anything else is [`Vendor::Unknown`] — the
/// honest answer for a gateway whose hostname says nothing about what is
/// behind it. It decides nothing: there is no rule that refuses a vendor
/// (D62).
///
/// Ollama is the one provider named rather than sniffed: it serves GGUF
/// weights it has on its own disk and proxies nobody.
fn vendor_of(origin: &str, provider: Provider) -> Vendor {
    if provider == Provider::Ollama {
        return Vendor::OpenLlm;
    }
    let authority = origin.split_once("://").map_or(origin, |(_, rest)| rest);
    // Port off, and only a trailing one: an IPv6 authority is bracketed
    // and is full of colons that are not a port.
    let host = authority
        .rsplit_once(':')
        .filter(|(head, port)| !head.ends_with(']') && port.chars().all(|c| c.is_ascii_digit()))
        .map_or(authority, |(host, _)| host)
        .to_ascii_lowercase();
    match host.as_str() {
        "api.openai.com" => Vendor::OpenAi,
        "api.anthropic.com" => Vendor::Claude,
        "generativelanguage.googleapis.com" => Vendor::Gemini,
        _ => Vendor::Unknown,
    }
}

/// How the machine's engine is built, beside the duty that names it.
///
/// Gathered by the caller from state it already holds, for the reason a
/// [`Roster`] is: nothing here reads a row, probes a machine or loads a
/// backend library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LocalOptions {
    /// `engine.local.mlock`: ask the system to keep the weights in RAM.
    pub lock: bool,
    /// What this machine holds, once the probe has answered.
    pub host: Option<Host>,
    /// Whether a ggml backend other than the CPU registered. `None` until
    /// the backends have been loaded (off the GPUI thread, with the scan),
    /// and always `None` in a build without the local engine.
    pub gpu: Option<bool>,
}

/// The memory a local load may claim, in MiB, or `None` for "do not
/// refuse on memory".
///
/// The machine's **total** RAM, and only where RAM is the pool the model
/// competes for: unified memory, or a process with no GPU backend. With a
/// discrete card the weights live in video memory nobody can read
/// portably, so any figure would be a guess. And total rather than
/// available, because the estimate is unreliable both ways — about a third
/// under the real resident memory on a CPU, over it for a sliding-window
/// model (D55) — so the refusal exists only for a model that cannot fit
/// at all. A machine not yet read refuses nothing.
pub fn available_mb(host: Option<Host>, gpu: Option<bool>) -> Option<u64> {
    let host = host?;
    (host.unified_memory || gpu == Some(false)).then_some(host.total_ram_mb)
}

/// Build the engine that serves this duty.
///
/// The machine becomes a `LocalEngine` over the verified weights, at the
/// catalogue's context window, with the lock row and [`available_mb`]. The
/// engine is built, not loaded: its worker thread starts and loads nothing
/// until it is warmed up or asked, which is [`crate::engine_host`]'s
/// decision. A build without `local-llama` refuses with
/// `Unavailable::NotBuilt`.
///
/// An endpoint becomes an `HttpEngine` over the URL this module built,
/// holding `key` — which it sends only to an OpenAI-compatible endpoint.
/// Pure like the rest of this module: the key is the caller's to read from
/// the credential store, off the thread that draws a window, and
/// [`engine::refusal`](crate::engine::refusal) has already run as part of
/// [`on_duty`], so a key for a plaintext endpoint on another machine never
/// reaches here. `key` is ignored for the machine.
///
/// It never falls back to
/// [`fake::FakeEngine`](wipemark_engine::fake::FakeEngine): a fake hands
/// back plausible text with no model behind it, and a caller that
/// received one would file a document as rewritten by a rewriter that
/// never ran. That is the failure the MCP tools refuse for, one layer
/// down, and the answer here is the same shape. `Arc` and not `Box`,
/// because the host and every handle it gives out share one engine.
pub fn engine_for(
    performer: &Performer,
    local: &LocalOptions,
    key: Option<Secret>,
) -> Result<Arc<dyn RewriteEngine>, EngineError> {
    match performer {
        Performer::Machine(machine) => machine_engine(machine, local),
        // Built, not started: the engine reads its run configuration and
        // starts its process at the first warmup or request, which is
        // the engine host's decision, as a local model's load is (D878).
        // Named from what the rows read at launch: nothing here reads a file.
        Performer::Process(process) => Ok(Arc::new(StrataEngine::new(StrataConfig::new(
            process.kind,
            process.model_id(),
            process.config.clone(),
        )))),
        Performer::Endpoint(remote) => {
            let provider = match remote.provider {
                Provider::OpenAiCompatible => HttpProvider::OpenAiCompatible,
                Provider::Ollama => HttpProvider::Ollama,
                // `engine::refusal` answers `NoEngine` for it before a
                // `Remote` exists; a value, not a panic, all the same.
                Provider::Off => return Err(EngineError::Unavailable(Unavailable::NothingOnDuty)),
            };
            Ok(Arc::new(HttpEngine::new(HttpConfig {
                provider,
                endpoint: remote.endpoint.clone(),
                origin: remote.origin.clone(),
                model: remote.model.clone(),
                key,
                reasoning: reasoning_of(remote.reasoning),
                timeout: Duration::from_secs(u64::from(remote.timeout)),
                on_this_machine: remote.on_this_machine,
                vendor: performer.info().vendor,
            })))
        }
    }
}

/// The reasoning row as the engine spells it — the same five values.
fn reasoning_of(effort: ReasoningEffort) -> Reasoning {
    match effort {
        ReasoningEffort::Off => Reasoning::Off,
        ReasoningEffort::None => Reasoning::None,
        ReasoningEffort::Low => Reasoning::Low,
        ReasoningEffort::Medium => Reasoning::Medium,
        ReasoningEffort::High => Reasoning::High,
    }
}

#[cfg(feature = "local-llama")]
#[allow(
    clippy::unnecessary_wraps,
    reason = "one signature for both builds; the one without the local engine refuses"
)]
fn machine_engine(
    machine: &Local,
    local: &LocalOptions,
) -> Result<Arc<dyn RewriteEngine>, EngineError> {
    use wipemark_engine::{DraftConfig, LoadParams, LocalConfig};

    Ok(Arc::new(wipemark_engine::LocalEngine::new(LocalConfig {
        model_id: machine.id.clone(),
        weights: machine.weights.clone(),
        load: LoadParams {
            n_ctx: machine.ctx,
            use_mlock: local.lock,
            ..LoadParams::default()
        },
        available_mb: available_mb(local.host, local.gpu),
        draft: machine.draft.beside().map(|draft| DraftConfig {
            id: draft.id.clone(),
            weights: draft.weights.clone(),
            sha256: draft.sha256.clone(),
        }),
    })))
}

#[cfg(not(feature = "local-llama"))]
fn machine_engine(
    _machine: &Local,
    _local: &LocalOptions,
) -> Result<Arc<dyn RewriteEngine>, EngineError> {
    Err(EngineError::Unavailable(
        wipemark_engine::Unavailable::NotBuilt,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::BaseUrl;
    use crate::models;

    /// The catalogue's rewriter, used rather than a hand-built manifest
    /// so that these gates also say the shipped entry is one the duty
    /// layer can put to work.
    const REWRITER: &str = "qwen3-4b-instruct-2507-ud-q4";
    /// A model the person added (E8-1).
    const ADDED: &str = "user-gemma-4-12b-my-copy";
    /// The catalogue's model with a draft, and the draft (E2-dflash2).
    const QWEN38: &str = "qwen3.8-27b-ud-iq3s";
    const DRAFT: &str = "qwen3.8-27b-dflash2-q4km";
    const DRAFT_SHA256: &str = "1a25c56858e1ebe93f2718ac1d49d1151f9323325c1bbfd6209370f4db131ebd";

    fn a_machine_of(total_ram_mb: u64) -> Host {
        Host {
            total_ram_mb,
            available_ram_mb: total_ram_mb / 2,
            vram_mb: None,
            unified_memory: false,
            blackwell: None,
        }
    }

    /// D485: Qwen3.8 27B on this machine, its draft downloaded and whole,
    /// the row on: the draft goes beside it, and the engine's identity
    /// names it (D483).
    #[test]
    fn the_draft_goes_beside_its_model_when_it_is_here() {
        let present = State::Present {
            bytes: 1_143_006_816,
        };
        for host in [None, Some(a_machine_of(65_536))] {
            let mut bench = Bench::new().with_qwen38(present.clone());
            bench.host = host;
            let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);
            let served = local(&duty);
            assert_eq!(served.id, QWEN38);
            let draft = served
                .draft
                .beside()
                .unwrap_or_else(|| panic!("no draft beside it on {host:?}: {:?}", served.draft));
            assert_eq!(draft.id, DRAFT);
            assert_eq!(draft.sha256, DRAFT_SHA256);
            assert_eq!(
                draft.weights,
                PathBuf::from("/models/draft/Qwen3.8-27B-DFlash2-Q4_K_M.gguf")
            );
            assert_eq!(
                duty.performer().expect("assigned").info().draft.as_deref(),
                Some(DRAFT_SHA256)
            );
        }
    }

    /// D485: without the draft the model is still on duty — a draft only
    /// makes it faster — and the duty names the one reason it runs alone.
    #[test]
    fn the_model_runs_alone_and_the_duty_says_why() {
        let present = State::Present {
            bytes: 1_143_006_816,
        };
        let mut off = Bench::new().with_qwen38(present.clone());
        off.speculative = false;
        let duty = on_duty(&off.roster(), Role::Rewrite, Pick::Live);
        assert_eq!(local(&duty).draft, Speculation::Alone(NoDraft::Off));
        assert_eq!(duty.performer().expect("assigned").info().draft, None);

        for state in [
            State::Absent,
            State::Partial {
                done_bytes: 1,
                total_bytes: 1_143_006_816,
            },
            State::Corrupt {
                reason: "sha256 mismatch".to_owned(),
            },
        ] {
            let bench = Bench::new().with_qwen38(state.clone());
            let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);
            match &local(&duty).draft {
                Speculation::Alone(NoDraft::NotHere {
                    id, state: said, ..
                }) => {
                    assert_eq!(id, DRAFT);
                    assert_eq!(said, &state);
                }
                other => panic!("a draft {state:?} went beside the model: {other:?}"),
            }
        }

        // 16 GB: room for the model (14 336 MB), not for both (17 152).
        let mut cramped = Bench::new().with_qwen38(present);
        cramped.host = Some(a_machine_of(16_384));
        let duty = on_duty(&cramped.roster(), Role::Rewrite, Pick::Live);
        assert_eq!(local(&duty).id, QWEN38, "the model is still on duty");
        assert_eq!(
            local(&duty).draft,
            Speculation::Alone(NoDraft::NoRoom {
                need_mb: 14_336 + 2_816,
                have_mb: 16_384
            })
        );

        // A model the catalogue has no draft for has nothing to say.
        let other = Bench::new().with_a_local_rewriter();
        let duty = on_duty(&other.roster(), Role::Rewrite, Pick::Live);
        assert_eq!(local(&duty).draft, Speculation::Alone(NoDraft::NoneMade));
    }

    /// D484: the draft is never on duty — chosen for rewriting by a row
    /// written by hand, it is a model that does not serve the role.
    #[test]
    fn the_draft_is_never_on_duty() {
        let mut bench = Bench::new().with_qwen38(State::Present { bytes: 1 });
        bench.chosen.insert(Role::Rewrite, DRAFT.to_owned());
        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);
        assert!(
            matches!(&duty, Duty::Vacant(Vacancy::ModelDoesNotServe { id }) if id == DRAFT),
            "{duty:?}"
        );
    }

    /// The engine for Qwen3.8 is built with its draft, and names it; with
    /// the row off, without (D483, D485).
    #[cfg(feature = "local-llama")]
    #[test]
    fn engine_for_hands_the_draft_to_the_local_engine() {
        let present = State::Present { bytes: 1 };
        let bench = Bench::new().with_qwen38(present.clone());
        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);
        let engine = engine_for(
            duty.performer().expect("assigned"),
            &LocalOptions::default(),
            None,
        )
        .expect("a build with the local engine hands one out");
        assert_eq!(engine.info().draft.as_deref(), Some(DRAFT_SHA256));

        let mut off = Bench::new().with_qwen38(present);
        off.speculative = false;
        let duty = on_duty(&off.roster(), Role::Rewrite, Pick::Live);
        let engine = engine_for(
            duty.performer().expect("assigned"),
            &LocalOptions::default(),
            None,
        )
        .expect("built");
        assert_eq!(engine.info().draft, None);
    }

    /// Everything a roster borrows, owned in one place so a test can
    /// state the two facts it is about and inherit the rest.
    struct Bench {
        live: EngineSettings,
        profiles: Vec<Profile>,
        active: Option<String>,
        keys: BTreeMap<String, KeyState>,
        catalogue: Manifest,
        added: Vec<UserModel>,
        chats: BTreeMap<String, ChatSupport>,
        chosen: BTreeMap<Role, String>,
        on_disk: BTreeMap<String, OnDisk>,
        host: Option<Host>,
        serves: Serves,
        speculative: bool,
        looked: bool,
        strata: Option<EngineProcess>,
        basalt: Option<EngineProcess>,
    }

    impl Bench {
        /// No engine, no models, no machine read yet — a fresh install,
        /// whose models folder has been looked at and holds nothing.
        fn new() -> Self {
            Self {
                live: EngineSettings::default(),
                profiles: Vec::new(),
                active: None,
                keys: BTreeMap::new(),
                catalogue: models::catalogue(),
                added: Vec::new(),
                chats: BTreeMap::new(),
                chosen: BTreeMap::new(),
                on_disk: BTreeMap::new(),
                host: None,
                serves: Serves::default(),
                speculative: true,
                looked: true,
                strata: None,
                basalt: None,
            }
        }

        /// The same, before the first scan has landed: nothing on disk,
        /// because nobody has looked yet (F26).
        fn not_looked_yet(mut self) -> Self {
            self.on_disk.clear();
            self.chats.clear();
            self.host = None;
            self.looked = false;
            self
        }

        /// A downloaded rewriter, chosen for the role.
        fn with_a_local_rewriter(mut self) -> Self {
            self.chosen.insert(Role::Rewrite, REWRITER.to_owned());
            self.on_disk.insert(
                REWRITER.to_owned(),
                OnDisk {
                    state: State::Present {
                        bytes: 2_546_340_960,
                    },
                    weights: Some(PathBuf::from("/models/qwen/weights.gguf")),
                },
            );
            self
        }

        /// A model the person added, chosen for the role, its file in
        /// `state` (E8-1).
        fn with_an_added_rewriter(mut self, state: State) -> Self {
            self.added.push(UserModel {
                id: ADDED.to_owned(),
                entry: wipemark_models::user::UserEntry {
                    name: "Gemma 4 12B, my copy".to_owned(),
                    roles: vec![Role::Rewrite],
                    ctx: 16_384,
                    path: PathBuf::from("/elsewhere/gemma-4-12b.gguf"),
                    size_bytes: 6_716_355_328,
                    sha256: "0".repeat(64),
                    identity: "1:2:3:4".to_owned(),
                    architecture: Some("gemma4".to_owned()),
                    parameters: Some("12B".to_owned()),
                    quant: Some("UD-Q4_K_XL".to_owned()),
                    trained_ctx: Some(262_144),
                    kv: None,
                    added_at: 1,
                },
            });
            self.chosen.insert(Role::Rewrite, ADDED.to_owned());
            // A path beside every state: a path under any state but
            // `Present` is one the duty must not hand out.
            self.on_disk.insert(
                ADDED.to_owned(),
                OnDisk {
                    state,
                    weights: Some(PathBuf::from("/elsewhere/gemma-4-12b.gguf")),
                },
            );
            self
        }

        fn asking(mut self, serves: Serves) -> Self {
            self.serves = serves;
            self
        }

        /// Qwen3.8 27B on this machine and chosen for the role, its
        /// DFlash2 draft in `draft` (E2-dflash2).
        fn with_qwen38(mut self, draft: State) -> Self {
            self.chosen.insert(Role::Rewrite, QWEN38.to_owned());
            self.on_disk.insert(
                QWEN38.to_owned(),
                OnDisk {
                    state: State::Present {
                        bytes: 12_040_883_104,
                    },
                    weights: Some(PathBuf::from("/models/qwen38/Qwen3.8-27B-UD-IQ3_S.gguf")),
                },
            );
            self.on_disk.insert(
                DRAFT.to_owned(),
                OnDisk {
                    state: draft,
                    weights: Some(PathBuf::from(
                        "/models/draft/Qwen3.8-27B-DFlash2-Q4_K_M.gguf",
                    )),
                },
            );
            self
        }

        fn with_engine(mut self, provider: Provider, url: &str) -> Self {
            self.live.provider = provider;
            self.live.base_url = BaseUrl::parse(url).expect("a test URL is one");
            self.live.model = "llama3.1:8b".to_owned();
            self.live.allow_remote = true;
            self
        }

        fn roster(&self) -> Roster<'_> {
            Roster {
                live: &self.live,
                profiles: &self.profiles,
                active: self.active.as_deref(),
                keys: &self.keys,
                catalogue: &self.catalogue,
                added: &self.added,
                chats: &self.chats,
                chosen: &self.chosen,
                on_disk: &self.on_disk,
                host: self.host,
                serves: self.serves,
                speculative: self.speculative,
                looked: self.looked,
                strata: self.strata.as_ref(),
                basalt: self.basalt.as_ref(),
            }
        }
    }

    fn local(duty: &Duty) -> &Local {
        match duty.performer() {
            Some(Performer::Machine(local)) => local,
            _ => panic!("expected this machine to be on duty, got {duty:?}"),
        }
    }

    fn remote(duty: &Duty) -> &Remote {
        match duty.performer() {
            Some(Performer::Endpoint(remote)) => remote,
            _ => panic!("expected an endpoint to be on duty, got {duty:?}"),
        }
    }

    /// U2, U3: a model the person added and chose is on duty exactly as a
    /// catalogue entry is — this machine, its file, its own context — and a
    /// fit judged on its estimate.
    #[test]
    fn a_model_the_person_added_is_on_duty_at_its_own_context() {
        let mut bench = Bench::new()
            .asking(Serves::MachineOnly)
            .with_an_added_rewriter(State::Present {
                bytes: 6_716_355_328,
            });
        bench.host = Some(Host {
            total_ram_mb: 4096,
            available_ram_mb: 2048,
            vram_mb: None,
            unified_memory: false,
            blackwell: None,
        });
        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);
        let served = local(&duty);
        assert_eq!(served.id, ADDED);
        assert_eq!(served.display, "Gemma 4 12B, my copy");
        assert_eq!(served.weights, PathBuf::from("/elsewhere/gemma-4-12b.gguf"));
        assert_eq!(
            served.ctx, 16_384,
            "the catalogue's default, not the entry's own"
        );
        assert!(matches!(served.fit, Fit::TooBig { .. }), "{:?}", served.fit);
        let info = duty.performer().expect("assigned").info();
        assert_eq!(info.model_id, ADDED);
        assert_eq!(info.ctx_len, Some(16_384));
        assert!(duty.performer().expect("assigned").stays_on_this_machine());
    }

    /// U2: a model the person added whose file changed, or is gone, is not
    /// on duty — and says so in its own words, not a download's.
    #[test]
    fn an_added_model_whose_file_is_not_the_one_added_is_not_on_duty() {
        for state in [
            State::Corrupt {
                reason: "changed".to_owned(),
            },
            State::Absent,
        ] {
            let bench = Bench::new()
                .asking(Serves::MachineOnly)
                .with_an_added_rewriter(state.clone());
            let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);
            assert_eq!(
                duty,
                Duty::Vacant(Vacancy::AddedModelNotHere {
                    id: ADDED.to_owned(),
                    state,
                })
            );
        }
        // Forgotten: the row names an id nobody has, which is a model gone.
        let mut bench = Bench::new().asking(Serves::MachineOnly);
        bench.chosen.insert(Role::Rewrite, ADDED.to_owned());
        assert_eq!(
            on_duty(&bench.roster(), Role::Rewrite, Pick::Live),
            Duty::Vacant(Vacancy::ModelGone {
                id: ADDED.to_owned()
            })
        );
    }

    /// D438 (B-L5): an added model whose chat format this build does not
    /// write is not on duty, and says why in its own words — every Check and
    /// every rewrite would otherwise read its whole file for the load to
    /// refuse it. One not read yet is not refused for it. Take the verdict out
    /// of `added_model` and the machine is on duty with it: red.
    #[test]
    fn an_added_model_whose_chat_format_is_not_written_is_not_on_duty() {
        let mut bench = Bench::new()
            .asking(Serves::MachineOnly)
            .with_an_added_rewriter(State::Present { bytes: 1 });
        assert!(
            on_duty(&bench.roster(), Role::Rewrite, Pick::Live)
                .performer()
                .is_some(),
            "not read yet is not a refusal"
        );
        bench.chats.insert(
            ADDED.to_owned(),
            ChatSupport::Refused(ChatRefusal::Unrecognised),
        );
        assert_eq!(
            on_duty(&bench.roster(), Role::Rewrite, Pick::Live),
            Duty::Vacant(Vacancy::AddedModelUnsupported {
                id: ADDED.to_owned(),
                why: ChatRefusal::Unrecognised,
            })
        );
        bench.chats.insert(
            ADDED.to_owned(),
            ChatSupport::Supported { family: "gemma4" },
        );
        assert!(on_duty(&bench.roster(), Role::Rewrite, Pick::Live)
            .performer()
            .is_some());
    }

    /// U3: an added model becomes a local engine over its file, at its own
    /// context — built, not loaded, and never a fake.
    #[cfg(feature = "local-llama")]
    #[test]
    fn engine_for_hands_out_a_local_engine_for_an_added_model() {
        let bench = Bench::new()
            .asking(Serves::MachineOnly)
            .with_an_added_rewriter(State::Present { bytes: 1 });
        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);
        let engine = engine_for(
            duty.performer().expect("assigned"),
            &LocalOptions::default(),
            None,
        )
        .expect("a build with the local engine hands one out");
        let info = engine.info();
        assert!(info.local);
        assert_eq!(info.model_id, ADDED);
        assert_eq!(info.ctx_len, Some(16_384));
    }

    #[test]
    fn no_provider_hands_the_role_to_this_machine() {
        let bench = Bench::new().with_a_local_rewriter();
        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);

        let served = local(&duty);
        assert_eq!(served.id, REWRITER);
        assert_eq!(served.ctx, 8192);
        assert!(duty.performer().expect("assigned").stays_on_this_machine());
    }

    #[test]
    fn a_provider_hands_the_role_to_the_endpoint() {
        // Both sides are ready. The provider is what decides, and it is
        // set, so the endpoint answers and the downloaded model does
        // not quietly win because it is nearer.
        let bench = Bench::new()
            .with_a_local_rewriter()
            .with_engine(Provider::Ollama, "http://127.0.0.1:11434");
        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);

        assert_eq!(
            remote(&duty).endpoint,
            "http://127.0.0.1:11434/api/chat".to_owned()
        );
    }

    /// A PC whose NVIDIA cards said this of being a Blackwell.
    fn with_a_card(blackwell: Option<bool>) -> Host {
        Host {
            blackwell,
            ..a_machine_of(32_768)
        }
    }

    /// D889: Basalt serves on a machine with a Blackwell card and on no
    /// other — none found, another architecture, or nothing known of it —
    /// whatever its row says; until the machine has been looked at the
    /// engine is on its way. Strata is not asked about its card here.
    #[test]
    fn basalt_serves_only_where_there_is_a_card_it_runs_on() {
        let no_card = Duty::Vacant(Vacancy::BasaltHasNoCard);
        let basalt = process(Kind::Basalt, Some(Kind::Basalt));
        let strata = process(Kind::Strata, Some(Kind::Strata));
        for (host, under_basalt) in [
            (None, Duty::Vacant(Vacancy::Starting)),
            (Some(with_a_card(None)), no_card.clone()),
            (Some(with_a_card(Some(false))), no_card),
            (
                Some(with_a_card(Some(true))),
                Duty::assigned(Performer::Process(basalt.clone())),
            ),
        ] {
            let mut bench = Bench::new().asking(Serves::Basalt).with_a_local_rewriter();
            bench.host = host;
            bench.strata = Some(strata.clone());
            bench.basalt = Some(basalt.clone());
            assert_eq!(
                on_duty(&bench.roster(), Role::Rewrite, Pick::Live),
                under_basalt,
                "{host:?}"
            );
            let bench = bench.asking(Serves::Strata);
            assert_eq!(
                on_duty(&bench.roster(), Role::Rewrite, Pick::Live),
                Duty::assigned(Performer::Process(strata.clone())),
                "{host:?}"
            );
        }

        // Said before the row is: naming a configuration would not help.
        let mut bench = Bench::new().asking(Serves::Basalt);
        bench.host = Some(with_a_card(Some(false)));
        assert_eq!(
            on_duty(&bench.roster(), Role::Rewrite, Pick::Live),
            Duty::Vacant(Vacancy::BasaltHasNoCard)
        );
    }

    /// The run configuration named for `kind`, which starts `starts`.
    fn process(kind: Kind, starts: Option<Kind>) -> EngineProcess {
        EngineProcess {
            kind,
            config: PathBuf::from(format!("/configs/{}.run.json", kind.id())),
            starts,
            model_name: Some("Qwen4-35B-A3B".to_owned()),
        }
    }

    /// D878, D888: a Strata or a Basalt engine serves when it is the one
    /// chosen, from its own row, and nothing else does.
    #[test]
    fn an_engine_process_serves_when_it_is_chosen_and_nothing_else_does() {
        for (serves, kind, model_id, by_file) in [
            (
                Serves::Strata,
                Kind::Strata,
                "strata:Qwen4-35B-A3B",
                "strata:strata",
            ),
            (
                Serves::Basalt,
                Kind::Basalt,
                "basalt:Qwen4-35B-A3B",
                "basalt:basalt",
            ),
        ] {
            let mut bench = Bench::new()
                .asking(serves)
                .with_a_local_rewriter()
                .with_engine(Provider::OpenAiCompatible, "https://api.openai.com");
            bench
                .keys
                .insert("https://api.openai.com".to_owned(), KeyState::Stored);
            bench.host = Some(with_a_card(Some(true)));
            // Both are set up; the one chosen answers.
            bench.strata = Some(process(Kind::Strata, Some(Kind::Strata)));
            bench.basalt = Some(process(Kind::Basalt, Some(Kind::Basalt)));
            let named = process(kind, Some(kind));

            let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);
            assert_eq!(duty, Duty::assigned(Performer::Process(named.clone())));
            let performer = duty.performer().expect("assigned");
            assert!(performer.stays_on_this_machine());
            assert_eq!(performer.whereto(), wipemark_queue::Whereto::Here);
            let info = performer.info();
            // Named by the engine and the model it serves, as an endpoint
            // is; the file's name when the configuration names no model.
            assert_eq!(info.model_id, model_id);
            assert!(info.local);
            assert_eq!(info.ctx_len, None, "unknown until the engine says");
            let unnamed = Performer::Process(EngineProcess {
                model_name: None,
                ..named.clone()
            });
            assert_eq!(unnamed.info().model_id, by_file);

            // A file that did not read says nothing of which engine it
            // starts: unknown is no mismatch, and the engine says why.
            let row = match kind {
                Kind::Strata => &mut bench.strata,
                Kind::Basalt => &mut bench.basalt,
            };
            *row = Some(process(kind, None));
            assert_eq!(
                on_duty(&bench.roster(), Role::Rewrite, Pick::Live),
                Duty::assigned(Performer::Process(process(kind, None)))
            );

            // Not named: a refusal that says so — never the other engine,
            // never the model on this machine, never the endpoint.
            match kind {
                Kind::Strata => bench.strata = None,
                Kind::Basalt => bench.basalt = None,
            }
            assert_eq!(
                on_duty(&bench.roster(), Role::Rewrite, Pick::Live),
                Duty::Vacant(Vacancy::ProcessNotSetUp(kind))
            );

            // And the rows are read only under their own choice: with
            // another one stored, they change nothing.
            let machine = bench.asking(Serves::MachineOnly);
            assert!(matches!(
                on_duty(&machine.roster(), Role::Rewrite, Pick::Live).performer(),
                Some(Performer::Machine(_))
            ));
        }
    }

    /// D888: a row that names the other engine's configuration is refused
    /// before anything starts, and the engine it names does not answer.
    #[test]
    fn a_configuration_of_the_other_engine_is_a_mismatch() {
        let mut bench = Bench::new().asking(Serves::Strata).with_a_local_rewriter();
        bench.host = Some(with_a_card(Some(true)));
        bench.strata = Some(process(Kind::Strata, Some(Kind::Basalt)));
        bench.basalt = Some(process(Kind::Basalt, Some(Kind::Strata)));
        assert_eq!(
            on_duty(&bench.roster(), Role::Rewrite, Pick::Live),
            Duty::Vacant(Vacancy::ProcessMismatch {
                chosen: Kind::Strata,
                starts: Kind::Basalt,
                config: PathBuf::from("/configs/strata.run.json"),
            })
        );
        let bench = bench.asking(Serves::Basalt);
        assert_eq!(
            on_duty(&bench.roster(), Role::Rewrite, Pick::Live),
            Duty::Vacant(Vacancy::ProcessMismatch {
                chosen: Kind::Basalt,
                starts: Kind::Strata,
                config: PathBuf::from("/configs/basalt.run.json"),
            })
        );
    }

    /// D878, D888, D889: the stored value reads back, and the selector
    /// offers an engine process that can be put to work — its own
    /// configuration named, and for Basalt a card it runs on — or the one
    /// stored, so that it can be left.
    #[test]
    fn an_engine_process_is_offered_when_it_can_serve_or_is_the_stored_choice() {
        let offered = |current: Serves, set_up: &[&EngineProcess], host: Option<Host>| {
            serves_offered(current, set_up, host)
                .into_iter()
                .filter(|choice| choice.process().is_some())
                .collect::<Vec<_>>()
        };
        let strata = process(Kind::Strata, Some(Kind::Strata));
        let basalt = process(Kind::Basalt, Some(Kind::Basalt));
        let both = [&strata, &basalt];
        let blackwell = Some(with_a_card(Some(true)));

        for (serves, id) in [(Serves::Strata, "strata"), (Serves::Basalt, "basalt")] {
            assert_eq!(Serves::parse(id), Some(serves));
            assert_eq!(serves.id(), id);
            for host in [
                None,
                Some(with_a_card(None)),
                Some(with_a_card(Some(false))),
            ] {
                assert_eq!(offered(serves, &[], host), [serves], "stored: {host:?}");
            }
        }
        for current in Serves::ALL {
            assert_eq!(current.process(), None);
            // Nothing named, nothing offered, whatever the card.
            assert_eq!(serves_offered(current, &[], blackwell).len(), 4);
            assert_eq!(
                offered(current, &both, blackwell),
                [Serves::Strata, Serves::Basalt]
            );
            // Both named, and no Blackwell here, or none known of.
            for host in [
                None,
                Some(with_a_card(None)),
                Some(with_a_card(Some(false))),
            ] {
                assert_eq!(offered(current, &both, host), [Serves::Strata], "{host:?}");
            }
            // A row that names the other engine's file cannot serve.
            let crossed = process(Kind::Basalt, Some(Kind::Strata));
            assert_eq!(offered(current, &[&crossed], blackwell), []);
        }
    }

    /// D878: the engine handed out for an engine process is that engine,
    /// built and not started — never a fake, never a local model.
    #[test]
    fn engine_for_hands_an_engine_process_its_engine_and_starts_nothing() {
        for (kind, named) in [
            (Kind::Strata, "strata:Qwen4-35B-A3B"),
            (Kind::Basalt, "basalt:Qwen4-35B-A3B"),
        ] {
            let performer = Performer::Process(process(kind, None));
            let engine = engine_for(&performer, &LocalOptions::default(), None).expect("built");
            let info = engine.info();
            // The engine's identity is the duty's: one name for one engine.
            assert_eq!(info.model_id, performer.info().model_id);
            assert_eq!(info.model_id, named);
            assert!(info.local);
            assert_ne!(info.vendor, Vendor::Unknown);
        }
    }

    #[test]
    fn a_missing_local_model_is_never_answered_by_the_network() {
        // "This machine" is a promise, not a preference. The endpoint
        // below is configured, allowed, has a key and would send if
        // anything asked it to. Nothing does.
        let mut bench = Bench::new()
            .asking(Serves::MachineOnly)
            .with_engine(Provider::OpenAiCompatible, "https://api.openai.com");
        bench
            .keys
            .insert("https://api.openai.com".to_owned(), KeyState::Stored);

        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);

        assert_eq!(duty, Duty::Vacant(Vacancy::NoModelChosen));
        assert!(duty.performer().is_none());
    }

    #[test]
    fn an_endpoint_only_choice_is_never_answered_by_the_machine() {
        // The mirror, and the less dangerous direction — but still a
        // promise: a run that quietly used the 4B on the laptop instead
        // of the hosted model it was set up for did something other
        // than what it said.
        let mut bench = Bench::new()
            .asking(Serves::EndpointOnly)
            .with_a_local_rewriter()
            .with_engine(Provider::Ollama, "https://ollama.example.com");
        bench.live.allow_remote = false;

        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);

        assert_eq!(
            duty,
            Duty::Vacant(Vacancy::Endpoint(Refusal::RemoteNotAllowed {
                host: "ollama.example.com".to_owned(),
            }))
        );
    }

    #[test]
    fn a_second_choice_carries_the_reason_the_first_one_could_not() {
        // The ordered choice, in the safe direction: the endpoint was
        // set up and will not send, so the machine answers — and the
        // duty carries what the endpoint said, so the page can say it
        // rather than quietly showing a different engine than the one
        // the user configured.
        let mut bench = Bench::new()
            .asking(Serves::EndpointFirst)
            .with_a_local_rewriter()
            .with_engine(Provider::Ollama, "https://ollama.example.com");
        bench.live.allow_remote = false;

        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);

        assert_eq!(local(&duty).id, REWRITER);
        assert_eq!(
            duty.instead_of(),
            Some(&Vacancy::Endpoint(Refusal::RemoteNotAllowed {
                host: "ollama.example.com".to_owned(),
            }))
        );
    }

    #[test]
    fn the_one_order_that_can_send_a_document_away_says_so() {
        // `MachineFirst` is the only choice that can move work off this
        // machine because something local was missing. It is allowed —
        // the user asked for it by name, and `allow_remote` still had
        // to be on — and it is never silent.
        let bench = Bench::new()
            .asking(Serves::MachineFirst)
            .with_engine(Provider::Ollama, "https://ollama.example.com");

        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);

        assert!(!remote(&duty).on_this_machine);
        assert_eq!(duty.instead_of(), Some(&Vacancy::NoModelChosen));
    }

    #[test]
    fn a_side_nobody_set_up_is_not_reported_as_passed_over() {
        // The default order with no provider chosen. The machine
        // answers, and there is nothing to announce: a provider nobody
        // picked did not lose a contest, and a page saying it did would
        // be describing a configuration that does not exist.
        let bench = Bench::new().with_a_local_rewriter();

        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);

        assert_eq!(local(&duty).id, REWRITER);
        assert_eq!(duty.instead_of(), None);
    }

    #[test]
    fn when_neither_side_can_answer_the_configured_one_explains() {
        // A provider nobody chose says "no engine", which helps nobody
        // who has half-configured the other side. The model that *was*
        // chosen and is not downloaded is the sentence with a fix in
        // it.
        let mut bench = Bench::new();
        bench.chosen.insert(Role::Rewrite, REWRITER.to_owned());

        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);

        assert!(matches!(duty, Duty::Vacant(Vacancy::ModelNotHere { .. })));
    }

    #[test]
    fn a_fresh_install_still_reads_as_no_engine() {
        // Neither side set up, under the default order. Both are
        // absent, so the one that was asked first is the one whose
        // absence the page describes — and the sentence a first launch
        // shows has not moved.
        let duty = on_duty(&Bench::new().roster(), Role::Rewrite, Pick::Live);

        assert_eq!(duty, Duty::Vacant(Vacancy::Endpoint(Refusal::NoEngine)));

        // Ask the other way round and the other absence answers, which
        // is the same rule and not a special case.
        let asked = Bench::new().asking(Serves::MachineFirst);
        assert_eq!(
            on_duty(&asked.roster(), Role::Rewrite, Pick::Live),
            Duty::Vacant(Vacancy::NoModelChosen)
        );

        // Before the first scan, too: nothing chosen is nothing coming.
        let duty = on_duty(
            &Bench::new().not_looked_yet().roster(),
            Role::Rewrite,
            Pick::Live,
        );
        assert_eq!(duty, Duty::Vacant(Vacancy::Endpoint(Refusal::NoEngine)));
    }

    /// F26 (D745): a model on this machine is chosen and the first scan has
    /// not landed — on the first launch of a new build it took 34 s, the
    /// backends loaded with it. Whether the model is here is unknown, and the
    /// duty says the engine is starting rather than that the model is not
    /// here, under every order that asks the machine. A side still being
    /// read is never passed over for the other one — `MachineFirst` does not
    /// send a document away for the moment every launch takes to read the
    /// folder — and never
    /// reported past; an endpoint asked first still answers at once. Take
    /// the `looked` check out of `this_machine` or `added_model` and the
    /// chosen model reads as not here: red. Take either `Starting` arm out
    /// of `in_order` and the endpoint answers, or its refusal is what is
    /// said: red.
    #[test]
    fn a_chosen_model_nobody_has_looked_for_yet_is_starting() {
        let starting = Duty::Vacant(Vacancy::Starting);
        for serves in Serves::ALL {
            let bench = Bench::new()
                .with_a_local_rewriter()
                .asking(serves)
                .not_looked_yet();
            let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);
            if serves == Serves::EndpointOnly {
                assert_eq!(duty, Duty::Vacant(Vacancy::Endpoint(Refusal::NoEngine)));
            } else {
                assert_eq!(duty, starting, "{serves:?}");
                assert!(duty.starting());
            }
        }

        // A model the person added, the same.
        let bench = Bench::new()
            .asking(Serves::MachineOnly)
            .with_an_added_rewriter(State::Present { bytes: 1 })
            .not_looked_yet();
        assert_eq!(
            on_duty(&bench.roster(), Role::Rewrite, Pick::Live),
            starting
        );

        // The machine asked first, an endpoint ready behind it: nothing is
        // sent away while the machine's answer is unknown.
        let bench = Bench::new()
            .with_a_local_rewriter()
            .with_engine(Provider::Ollama, "https://ollama.example.com")
            .asking(Serves::MachineFirst)
            .not_looked_yet();
        assert_eq!(
            on_duty(&bench.roster(), Role::Rewrite, Pick::Live),
            starting
        );

        // The endpoint asked first and refusing: the machine may still
        // answer, so that is what is said.
        let mut bench = Bench::new()
            .with_a_local_rewriter()
            .with_engine(Provider::Ollama, "https://ollama.example.com")
            .asking(Serves::EndpointFirst)
            .not_looked_yet();
        bench.live.allow_remote = false;
        assert_eq!(
            on_duty(&bench.roster(), Role::Rewrite, Pick::Live),
            starting
        );

        // The endpoint asked first and able: it answers now, scan or none.
        bench.live.allow_remote = true;
        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);
        assert_eq!(remote(&duty).origin, "https://ollama.example.com");
        assert_eq!(duty.instead_of(), None);

        // An id this build's catalogue does not have needs no scan to say.
        let mut bench = Bench::new().asking(Serves::MachineOnly).not_looked_yet();
        bench.chosen.insert(Role::Rewrite, "gone".to_owned());
        assert_eq!(
            on_duty(&bench.roster(), Role::Rewrite, Pick::Live),
            Duty::Vacant(Vacancy::ModelGone {
                id: "gone".to_owned()
            })
        );

        // Once looked for and not found, it is not here.
        let mut bench = Bench::new().asking(Serves::MachineOnly);
        bench.chosen.insert(Role::Rewrite, REWRITER.to_owned());
        assert!(matches!(
            on_duty(&bench.roster(), Role::Rewrite, Pick::Live),
            Duty::Vacant(Vacancy::ModelNotHere { .. })
        ));
    }

    #[test]
    fn every_order_round_trips_through_its_stored_value() {
        for choice in Serves::ALL {
            assert_eq!(Serves::parse(choice.id()), Some(choice));
        }
        assert_eq!(Serves::parse("whichever"), None);
        assert_eq!(Serves::default(), Serves::EndpointFirst);
    }

    #[test]
    fn a_named_profile_answers_instead_of_the_page() {
        let mut bench = Bench::new().with_engine(Provider::Ollama, "http://127.0.0.1:11434");
        let mut elsewhere = bench.live.clone();
        elsewhere.base_url = BaseUrl::parse("http://127.0.0.1:1234").expect("a URL");
        elsewhere.model = "qwen2.5".to_owned();
        bench
            .profiles
            .push(Profile::new("LM Studio", elsewhere).expect("a nameable profile"));

        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Named("LM Studio"));

        let served = remote(&duty);
        assert_eq!(served.model, "qwen2.5".to_owned());
        assert_eq!(
            served.profile.as_ref().map(|named| named.name.clone()),
            Some("LM Studio".to_owned())
        );
    }

    #[test]
    fn a_name_nobody_saved_is_a_vacancy_and_not_the_live_settings() {
        let bench = Bench::new().with_engine(Provider::Ollama, "http://127.0.0.1:11434");

        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Named("staging"));

        assert_eq!(
            duty,
            Duty::Vacant(Vacancy::NoSuchProfile {
                named: "staging".to_owned(),
            })
        );
    }

    #[test]
    fn a_model_that_is_not_here_whole_is_not_on_duty() {
        let mut bench = Bench::new().with_a_local_rewriter();
        bench.on_disk.insert(
            REWRITER.to_owned(),
            OnDisk {
                state: State::Partial {
                    done_bytes: 12,
                    total_bytes: 2_546_340_960,
                },
                // A resumable download has a path too. It is not one an
                // engine can open.
                weights: Some(PathBuf::from("/models/qwen/weights.gguf.part")),
            },
        );

        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);

        assert!(matches!(
            duty,
            Duty::Vacant(Vacancy::ModelNotHere {
                state: State::Partial { .. },
                ..
            })
        ));
    }

    #[test]
    fn a_model_the_catalogue_no_longer_has_is_not_on_duty() {
        let mut bench = Bench::new();
        bench
            .chosen
            .insert(Role::Rewrite, "a-model-from-a-later-build".to_owned());

        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);

        assert_eq!(
            duty,
            Duty::Vacant(Vacancy::ModelGone {
                id: "a-model-from-a-later-build".to_owned(),
            })
        );
    }

    #[test]
    fn a_role_the_chosen_model_does_not_serve_is_not_on_duty() {
        // The entry exists and is downloaded. It rewrites; it does not
        // embed. A model chosen for the wrong purpose is not that
        // purpose with a warning beside it.
        let mut bench = Bench::new().with_a_local_rewriter();
        bench.chosen.insert(Role::Embed, REWRITER.to_owned());

        let duty = on_duty(&bench.roster(), Role::Embed, Pick::Live);

        assert_eq!(
            duty,
            Duty::Vacant(Vacancy::ModelDoesNotServe {
                id: REWRITER.to_owned(),
            })
        );
    }

    #[test]
    fn a_machine_with_no_room_still_gets_the_duty_and_the_verdict() {
        // `fit` answers on RAM and never claims to predict speed, and a
        // model refused on a machine that could have run it is the
        // worse of the two mistakes. So the verdict travels and the
        // duty is still assigned.
        let mut bench = Bench::new().with_a_local_rewriter();
        bench.host = Some(Host {
            total_ram_mb: 2048,
            available_ram_mb: 1024,
            vram_mb: None,
            unified_memory: false,
            blackwell: None,
        });

        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);

        assert!(matches!(local(&duty).fit, Fit::TooBig { .. }));
    }

    #[test]
    fn an_endpoint_is_filed_under_its_origin_and_not_its_path() {
        let mut bench =
            Bench::new().with_engine(Provider::OpenAiCompatible, "https://openrouter.ai/api/v1");
        bench
            .keys
            .insert("https://openrouter.ai".to_owned(), KeyState::Stored);

        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);

        assert_eq!(
            remote(&duty).account,
            Some("https://openrouter.ai".to_owned())
        );
    }

    #[test]
    fn ollama_asks_for_no_account_because_it_takes_no_key() {
        let bench = Bench::new().with_engine(Provider::Ollama, "http://127.0.0.1:11434");

        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);

        assert_eq!(remote(&duty).account, None);
    }

    #[test]
    fn an_account_nobody_has_asked_about_is_not_a_refusal() {
        // `Unknown` is "I have not looked", and inventing `Absent` from
        // it would refuse a configuration that is fine. The account
        // travels and the key is fetched where a failure has somewhere
        // to go.
        let bench = Bench::new().with_engine(Provider::OpenAiCompatible, "https://api.openai.com");

        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);

        assert_eq!(
            remote(&duty).account,
            Some("https://api.openai.com".to_owned())
        );
    }

    #[test]
    fn the_live_settings_carry_the_name_of_the_profile_they_match() {
        let mut bench = Bench::new().with_engine(Provider::Ollama, "http://127.0.0.1:11434");
        let saved = Profile::new("Laptop", bench.live.clone()).expect("a nameable profile");
        bench.active = Some(saved.id.clone());
        bench.profiles.push(saved);

        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);

        assert_eq!(
            remote(&duty)
                .profile
                .as_ref()
                .map(|named| named.name.clone()),
            Some("Laptop".to_owned())
        );
    }

    #[test]
    fn settings_edited_away_from_a_profile_carry_no_name() {
        let mut bench = Bench::new().with_engine(Provider::Ollama, "http://127.0.0.1:11434");
        let saved = Profile::new("Laptop", bench.live.clone()).expect("a nameable profile");
        bench.active = Some(saved.id.clone());
        bench.profiles.push(saved);
        bench.live.model = "something-else".to_owned();

        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);

        assert_eq!(remote(&duty).profile, None);
    }

    #[test]
    fn a_local_duty_knows_its_window_and_a_remote_one_does_not() {
        let bench = Bench::new().with_a_local_rewriter();
        let here = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);
        assert_eq!(
            here.performer().expect("assigned").info().ctx_len,
            Some(8192)
        );

        let bench = bench.with_engine(Provider::Ollama, "http://127.0.0.1:11434");
        let there = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);
        assert_eq!(there.performer().expect("assigned").info().ctx_len, None);
    }

    #[test]
    fn only_a_vendors_own_host_is_credited_to_it() {
        assert_eq!(
            vendor_of("https://api.openai.com", Provider::OpenAiCompatible),
            Vendor::OpenAi
        );
        // A gateway that speaks OpenAI's protocol is not OpenAI, and
        // guessing that it is would block a rewrite for a reason that
        // is not evidence.
        assert_eq!(
            vendor_of(
                "https://gateway.example.com:8443",
                Provider::OpenAiCompatible
            ),
            Vendor::Unknown
        );
        // A port is not part of the name, and the colons inside a
        // bracketed IPv6 authority are not a port.
        assert_eq!(
            vendor_of("https://api.openai.com:443", Provider::OpenAiCompatible),
            Vendor::OpenAi
        );
        assert_eq!(
            vendor_of("http://[::1]", Provider::OpenAiCompatible),
            Vendor::Unknown
        );
        assert_eq!(
            vendor_of("http://127.0.0.1:11434", Provider::Ollama),
            Vendor::OpenLlm
        );
    }

    /// The machine becomes an engine that runs on this machine, for the
    /// model that was chosen — and which, handed a file that is not
    /// there, refuses by name rather than writing a word.
    #[cfg(feature = "local-llama")]
    #[test]
    fn engine_for_never_hands_out_a_fake() {
        use wipemark_engine::{CancellationToken, ChatRequest, SamplingParams, Unavailable};

        let bench = Bench::new().with_a_local_rewriter();
        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);
        let engine = engine_for(
            duty.performer().expect("assigned"),
            &LocalOptions::default(),
            None,
        )
        .expect("a build with the local engine hands one out");

        let info = engine.info();
        assert!(info.local, "the machine's engine runs on this machine");
        assert_eq!(
            info.model_id, REWRITER,
            "the engine is not for the chosen model"
        );

        let (sink, streamed) = flume::unbounded();
        let answer = crate::engine_host::block_on(engine.complete(
            ChatRequest {
                system: None,
                prompt: "The quick brown fox.".to_owned(),
                params: SamplingParams::default(),
            },
            sink,
            CancellationToken::new(),
        ));
        match answer {
            Err(EngineError::Unavailable(Unavailable::NoSuchFile { path })) => {
                assert_eq!(path, PathBuf::from("/models/qwen/weights.gguf"));
            }
            other => panic!("a missing file must be refused by name, got {other:?}"),
        }
        assert!(streamed.is_empty(), "the sink was handed text");
    }

    /// A build without the local engine says so as a value a window can
    /// translate — not "not implemented", which is the endpoint's.
    #[cfg(not(feature = "local-llama"))]
    #[test]
    fn a_build_without_the_local_engine_refuses_by_name() {
        let bench = Bench::new().with_a_local_rewriter();
        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);
        let refused = engine_for(
            duty.performer().expect("assigned"),
            &LocalOptions::default(),
            None,
        )
        .err()
        .expect("this build cannot run a model");
        assert!(
            matches!(
                refused,
                EngineError::Unavailable(wipemark_engine::Unavailable::NotBuilt)
            ),
            "got {refused}"
        );
    }

    /// An endpoint becomes an engine that talks to it — not a refusal, not
    /// a fake — and the engine says whether it runs on this machine.
    #[test]
    fn engine_for_builds_an_http_engine_for_an_endpoint() {
        for (url, here) in [
            ("http://127.0.0.1:11434", true),
            ("https://ollama.example.com", false),
        ] {
            let bench = Bench::new().with_engine(Provider::Ollama, url);
            let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);
            let engine = engine_for(
                duty.performer().expect("assigned"),
                &LocalOptions::default(),
                None,
            )
            .expect("an endpoint is served from here");
            let info = engine.info();
            assert_eq!(info.local, here, "{url}");
            assert_eq!(info.model_id, "llama3.1:8b");
            assert_eq!(info.vendor, Vendor::OpenLlm);
            assert_eq!(info.ctx_len, None, "the server's business");
        }

        // An OpenAI-compatible endpoint takes its key from the caller.
        let mut bench =
            Bench::new().with_engine(Provider::OpenAiCompatible, "https://api.openai.com");
        bench
            .keys
            .insert("https://api.openai.com".to_owned(), KeyState::Stored);
        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);
        let engine = engine_for(
            duty.performer().expect("assigned"),
            &LocalOptions::default(),
            Some(wipemark_secret::Secret::from("sk-test")),
        )
        .expect("an endpoint is served from here");
        assert_eq!(engine.info().vendor, Vendor::OpenAi);
        assert!(!engine.info().local);
    }

    /// A key for an unencrypted endpoint on another machine is refused by
    /// `on_duty` — so nothing is ever asked to build an engine that would
    /// put it on the wire, and the host never reads it from the store.
    #[test]
    fn a_key_for_a_plaintext_remote_endpoint_never_reaches_engine_for() {
        let mut bench = Bench::new()
            .asking(Serves::EndpointOnly)
            .with_engine(Provider::OpenAiCompatible, "http://gpu.example.com:8000");
        bench
            .keys
            .insert("http://gpu.example.com:8000".to_owned(), KeyState::Stored);
        let duty = on_duty(&bench.roster(), Role::Rewrite, Pick::Live);
        assert_eq!(
            duty,
            Duty::Vacant(Vacancy::Endpoint(Refusal::KeyInTheClear {
                origin: "http://gpu.example.com:8000".to_owned(),
            }))
        );
        assert!(duty.performer().is_none(), "there is nothing to build");
    }

    /// The memory a load may claim is the RAM only where the RAM is the
    /// pool, and unknown refuses nothing.
    #[test]
    fn a_load_is_measured_against_the_ram_only_where_the_ram_is_the_pool() {
        let pc = Host {
            total_ram_mb: 32_000,
            available_ram_mb: 20_000,
            vram_mb: None,
            unified_memory: false,
            blackwell: None,
        };
        let mac = Host {
            unified_memory: true,
            blackwell: None,
            vram_mb: Some(16_000),
            total_ram_mb: 16_000,
            available_ram_mb: 8_000,
        };
        assert_eq!(available_mb(None, Some(false)), None);
        assert_eq!(available_mb(Some(pc), Some(false)), Some(32_000));
        assert_eq!(available_mb(Some(pc), Some(true)), None);
        assert_eq!(available_mb(Some(pc), None), None);
        assert_eq!(available_mb(Some(mac), None), Some(16_000));
        assert_eq!(available_mb(Some(mac), Some(true)), Some(16_000));
    }
}
