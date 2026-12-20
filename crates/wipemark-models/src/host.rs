//! What this machine can hold, and which catalogue entry that makes the
//! default.
//!
//! Two halves, deliberately separated: [`Host::probe`] reads the
//! machine, and every function below is **pure** and takes a [`Host`] by
//! value. A policy that probed as it decided could only be tested on the
//! machine running the test, which is the same as not being tested — the
//! rules here are about 12 GB cards and 16 GB laptops, and CI is neither.
//!
//! # Honesty
//!
//! `None` in this module always means *unknown*, never zero. There is no
//! portable way to ask a machine how much video memory it has without
//! linking a vendor driver, so [`Host::vram_mb`] is filled in where it
//! can be — a unified-memory Mac, where the answer is the system RAM,
//! and an NVIDIA machine with the driver's own tool on `PATH` — and is
//! left unknown everywhere else. A discrete AMD or Intel GPU therefore
//! reads as unknown rather than as absent. That is a **deliberate gap**,
//! recorded here rather than papered over with a guess: the wrong
//! answer would be a model refused on a machine that could run it.
//!
//! [`fit`] answers on RAM alone, because RAM is the number that decides
//! whether a model can run at all — a machine with enough of it can
//! always fall back to the CPU. Video memory decides how *fast*, which
//! is not a question this module claims to answer.

use std::time::Duration;

use crate::manifest::{Manifest, ModelEntry, Role};

/// Total-VRAM ceiling (MiB) at or below which a discrete GPU counts as
/// constrained.
///
/// 13000 and not 12288, because cards do not report their marketing
/// size: a 12 GB RTX 4070 reports about 12282 MiB and a 12 GB RTX 3060
/// reports 12288, while the next tier up reports about 16376. Any value
/// between roughly 12.3 and 16.3 GiB separates the two classes; this one
/// sits clear of both edges. Taken, with the reasoning, from
/// `mnemoria-lvkb`'s `NVIDIA_CONSTRAINED_VRAM_MAX_MB`.
pub const CONSTRAINED_VRAM_MAX_MB: u64 = 13_000;

/// Total-RAM ceiling (MiB) at or below which a unified-memory machine —
/// Apple silicon — counts as constrained.
///
/// 17000 and not 16384, for the same reason: a 16 GB Mac reports exactly
/// 16384 MiB and the next configuration up is 18432.
pub const CONSTRAINED_UNIFIED_RAM_MAX_MB: u64 = 17_000;

/// Share of total RAM a model may claim before the fit is called tight.
/// Three quarters leaves the operating system, this application and the
/// document being worked on somewhere to live.
const COMFORTABLE_SHARE: u64 = 4;
const COMFORTABLE_OF: u64 = 3;

/// Share of the pool a *default* may claim on a constrained machine:
/// half.
///
/// `mnemoria-lvkb`'s rule, generalised over a catalogue that is data
/// rather than two named ids: a 16 GB Mac and a 12 GB card are each
/// handed the smaller build because the larger one leaves nothing
/// beside it, never because the smaller one is better. Half, and not
/// the three quarters above, because on these machines the pool is the
/// whole of what the model, its context and every other process share
/// — and the two figures land on either side of the real hardware:
/// 9216 MB is under three quarters of 16384 and over half of it.
const CONSTRAINED_SHARE: u64 = 2;

/// How long the NVIDIA probe is given before it is treated as absent. A
/// driver in a bad state can leave `nvidia-smi` hanging, and a Settings
/// window that will not open is a worse failure than an unknown number.
const PROBE_TIMEOUT: Duration = Duration::from_secs(3);

/// What this machine has.
///
/// A plain value, probed once and then passed by copy, so that every
/// decision below is testable against a machine the test describes
/// rather than the machine the test happens to run on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Host {
    /// Total physical RAM, MiB. Zero only when the probe failed.
    pub total_ram_mb: u64,
    /// RAM free right now, MiB. A moment, not a capacity — reported so a
    /// surface can say "close some things first", never used to refuse.
    pub available_ram_mb: u64,
    /// Device-local video memory, MiB. `None` is **unknown**: no probe on
    /// this platform, no NVIDIA driver, or a GPU from a vendor there is
    /// no portable way to ask.
    pub vram_mb: Option<u64>,
    /// One memory pool shared by CPU and GPU — Apple silicon. `cfg`-
    /// derived, not probed.
    pub unified_memory: bool,
    /// Whether one of the NVIDIA cards here is a Blackwell — the RTX 50
    /// series, and the RTX PRO and DGX/RTX Spark parts of the same
    /// architecture — which is what a Basalt engine runs on (D889). `None`
    /// is **unknown**: no driver to ask, or one that did not say.
    pub blackwell: Option<bool>,
}

impl Host {
    /// Read the live machine.
    ///
    /// Cheap but not free: on Linux and Windows it may spawn the NVIDIA
    /// driver's own tool. Call it off the foreground thread — a Settings
    /// window that blocks on a process spawn is a frozen window — and
    /// keep the answer; it does not change while the application runs.
    #[must_use]
    pub fn probe() -> Host {
        let mut system = sysinfo::System::new();
        system.refresh_memory();
        let total_ram_mb = system.total_memory() / 1_048_576;
        let available_ram_mb = system.available_memory() / 1_048_576;
        let unified_memory = cfg!(target_os = "macos");
        let cards = nvidia_cards();
        Host {
            total_ram_mb,
            available_ram_mb,
            // On unified memory the system RAM *is* the ceiling the model
            // competes for, so it is the honest answer rather than a
            // missing one.
            vram_mb: if unified_memory {
                Some(total_ram_mb)
            } else {
                cards.vram_mb
            },
            unified_memory,
            blackwell: cards.blackwell,
        }
    }

    /// True when this machine is one the big model should not be the
    /// default on.
    ///
    /// Two independent conditions, either of which is enough: a discrete
    /// GPU of 12 GB or less, or a unified-memory machine of 16 GB or
    /// less. Deliberately **not** covered: a machine with plenty of RAM
    /// and no usable GPU at all. Handing that one a smaller model is not
    /// the fix, and inventing a rule for it would be guessing past what
    /// the numbers say.
    #[must_use]
    pub fn is_constrained(self) -> bool {
        let small_gpu = !self.unified_memory
            && self
                .vram_mb
                .is_some_and(|vram| vram <= CONSTRAINED_VRAM_MAX_MB);
        let small_unified =
            self.unified_memory && self.total_ram_mb <= CONSTRAINED_UNIFIED_RAM_MAX_MB;
        small_gpu || small_unified
    }
}

/// Whether an entry has room on this machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    /// There is room, with the machine's other work still able to run.
    Fits,
    /// It would fit and little else would. Offered, with the number said
    /// out loud, rather than hidden.
    Tight,
    /// More memory than this machine has.
    TooBig { short_by_mb: u64 },
    /// The probe could not read this machine. Never rendered as "no".
    Unknown,
}

impl Fit {
    /// True when a download is worth offering without a warning beside
    /// it.
    #[must_use]
    pub fn is_comfortable(self) -> bool {
        matches!(self, Fit::Fits)
    }
}

/// Is there room for `entry` on `host`? Pure.
///
/// Decided on RAM, not video memory: a machine with the RAM can always
/// run the model on its CPU. Video memory decides speed, and this
/// function does not claim to predict speed.
#[must_use]
pub fn fit(entry: &ModelEntry, host: Host) -> Fit {
    fit_mb(entry.mem.min_ram_mb, host)
}

/// [`fit`] for a model that needs `need` MiB — a model the person added,
/// whose figure is an estimate made from its header (E8-1) rather than
/// the catalogue's. The same rule, the same verdicts.
#[must_use]
pub fn fit_mb(need: u64, host: Host) -> Fit {
    if host.total_ram_mb == 0 {
        return Fit::Unknown;
    }
    if need > host.total_ram_mb {
        return Fit::TooBig {
            short_by_mb: need - host.total_ram_mb,
        };
    }
    if need * COMFORTABLE_SHARE > host.total_ram_mb * COMFORTABLE_OF {
        return Fit::Tight;
    }
    Fit::Fits
}

/// The memory a default is judged against on a constrained machine.
///
/// The video memory when it is known and separate — on a discrete
/// card that is the pool the model competes for, and the system RAM
/// beside it says nothing about whether the weights fit on the card —
/// and the RAM otherwise, which on unified memory *is* the pool.
fn pool(host: Host) -> u64 {
    if host.unified_memory {
        host.total_ram_mb
    } else {
        host.vram_mb.unwrap_or(host.total_ram_mb)
    }
}

/// Whether `entry` is one this machine should be pointed at by
/// default. Pure.
///
/// Two rules and the machine decides which applies. A roomy machine
/// takes anything [`fit`] calls comfortable. A constrained one — see
/// [`Host::is_constrained`] — also has to hold the entry within
/// [`CONSTRAINED_SHARE`] of its pool, which is the rule that keeps the
/// 12B off a 16 GB Mac while Gemma 4 E4B still qualifies. The RAM check is
/// kept underneath it, because a default that fits its card and not
/// its RAM is a default that does not run.
fn default_material(entry: &ModelEntry, host: Host) -> bool {
    if !fit(entry, host).is_comfortable() {
        return false;
    }
    !host.is_constrained() || entry.mem.min_ram_mb * CONSTRAINED_SHARE <= pool(host)
}

/// The entry to offer for `role` when the user has not chosen one.
///
/// The best-rated stable entry that has room, falling back to the
/// smallest one when nothing does — a machine too small for anything in
/// the catalogue is still shown the entry it is closest to affording,
/// beside the number it is short by, rather than an empty list.
/// `None` only when the catalogue has no stable entry for the role.
///
/// "Has room" is [`default_material`], which is stricter on a
/// constrained machine than [`fit`] is: the 12B *runs* on a 16 GB Mac
/// and is still the wrong thing to point that machine at, and the
/// smaller entry exists in the catalogue for exactly that machine.
///
/// Between the two, an entry the RAM holds only tightly — on a machine
/// that is **not** constrained. On a constrained one the pool is the
/// question and the RAM is not: a 4 GB card in a 16 GB box held Qwen3.8
/// 27B tightly in its RAM and was offered it, where nothing claims half
/// its card and the smallest entry is the one it comes closest to
/// (D854).
#[must_use]
pub fn default_for_role(manifest: &Manifest, role: Role, host: Host) -> Option<&ModelEntry> {
    let candidates = manifest.for_role(role);
    let smallest = || {
        candidates
            .iter()
            .min_by_key(|entry| entry.mem.min_ram_mb)
            .copied()
    };
    if host.total_ram_mb == 0 {
        // The machine could not be read. The smallest entry is the one
        // choice that cannot be wrong for a reason we would have seen.
        return smallest();
    }
    candidates
        .iter()
        .find(|entry| default_material(entry, host))
        .or_else(|| {
            candidates
                .iter()
                .find(|entry| !host.is_constrained() && matches!(fit(entry, host), Fit::Tight))
        })
        .copied()
        .or_else(smallest)
}

/// The major compute capability of NVIDIA's Blackwell architecture: 12.0 is
/// a card — every RTX 50 is one — and 12.1 the GPU of a system-on-chip.
/// Asked for rather than read off the card's name, which is a marketing
/// matter: a laptop's, a workstation's and a Spark's are all spelled
/// differently.
const BLACKWELL_COMPUTE_MAJOR: u32 = 12;

/// What the NVIDIA driver's own tool says of the cards here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Cards {
    /// Total device-local video memory of the first one, MiB.
    vram_mb: Option<u64>,
    /// Whether any of them is a Blackwell.
    blackwell: Option<bool>,
}

/// The NVIDIA cards of this machine.
///
/// Asked of `nvidia-smi`, which ships with the driver, rather than by
/// loading `libcuda`: this crate forbids unsafe code, and a desktop
/// application opening its Settings window can afford one process spawn
/// where a server accepting requests could not. `None` means unknown —
/// no driver, no tool on `PATH`, a query that failed, or a GPU from a
/// vendor with no equivalent — and every caller must read it that way.
///
/// Never run on macOS: there is no NVIDIA device to ask, and
/// [`Host::probe`] has a better answer there for the memory.
fn nvidia_cards() -> Cards {
    if cfg!(target_os = "macos") {
        return Cards {
            vram_mb: None,
            blackwell: Some(false),
        };
    }
    let ask = |fields: &str| {
        spawn_with_timeout(
            "nvidia-smi",
            &[
                &format!("--query-gpu={fields}"),
                "--format=csv,noheader,nounits",
            ],
            PROBE_TIMEOUT,
        )
    };
    let asked = std::time::Instant::now();
    match ask("memory.total,compute_cap") {
        Some(output) => read_cards(&output),
        // A driver too old to know one field refuses the whole question; the
        // memory is asked for alone, as it always was. Not of one that hung.
        None if asked.elapsed() < PROBE_TIMEOUT => ask("memory.total")
            .map(|output| read_cards(&output))
            .unwrap_or_default(),
        None => Cards::default(),
    }
}

/// [`Cards`] from the tool's answer: a line for each card, in its own
/// order, the memory first and the compute capability after it. A field it
/// cannot say (`[N/A]`) is unknown.
fn read_cards(output: &str) -> Cards {
    let vram_mb = output
        .lines()
        .next()
        .and_then(|line| line.split(',').next())
        .and_then(|mb| mb.trim().parse::<u64>().ok())
        .filter(|mb| *mb > 0);
    let majors: Vec<u32> = output
        .lines()
        .filter_map(|line| {
            line.split(',')
                .nth(1)?
                .trim()
                .split('.')
                .next()?
                .parse()
                .ok()
        })
        .collect();
    Cards {
        vram_mb,
        blackwell: (!majors.is_empty()).then(|| majors.contains(&BLACKWELL_COMPUTE_MAJOR)),
    }
}

/// Run a command and read its stdout, giving up after `timeout`.
///
/// `std::process` has no timed wait, so the child is polled. A driver in
/// a bad state leaves `nvidia-smi` hanging, and the only thing worse
/// than not knowing how much video memory there is would be a Settings
/// window that never opens because it asked.
fn spawn_with_timeout(program: &str, args: &[&str], timeout: Duration) -> Option<String> {
    use std::process::{Command, Stdio};

    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;

    // Polling `try_wait` while the child writes to a pipe would deadlock
    // if the child produced more than the pipe buffer holds. It produces
    // two numbers a card and a newline, so it cannot — and nothing else is
    // run through here.
    let deadline = std::time::Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(Some(_)) => {
                return None;
            }
            Ok(None) if std::time::Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(25));
            }
            Ok(None) => {
                tracing::debug!(program, "probe did not answer in time; treating as unknown");
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
            Err(_) => return None,
        }
    }

    let mut out = String::new();
    if let Some(mut stdout) = child.stdout.take() {
        use std::io::Read;
        stdout.read_to_string(&mut out).ok()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::{
        default_for_role, fit, read_cards, Cards, Fit, Host, CONSTRAINED_UNIFIED_RAM_MAX_MB,
        CONSTRAINED_VRAM_MAX_MB,
    };
    use crate::manifest::{Manifest, Role, Status};

    fn mac(ram_mb: u64) -> Host {
        Host {
            total_ram_mb: ram_mb,
            available_ram_mb: ram_mb / 2,
            vram_mb: Some(ram_mb),
            unified_memory: true,
            blackwell: None,
        }
    }

    fn pc(ram_mb: u64, vram_mb: Option<u64>) -> Host {
        Host {
            total_ram_mb: ram_mb,
            available_ram_mb: ram_mb / 2,
            vram_mb,
            unified_memory: false,
            blackwell: None,
        }
    }

    /// The probe must not report a machine with no memory. Everything
    /// downstream reads zero as "could not tell", so a probe that
    /// silently returned it would turn every entry into `Unknown`.
    #[test]
    fn the_probe_reads_this_machine() {
        let host = Host::probe();
        assert!(host.total_ram_mb > 0, "sysinfo reported no memory at all");
        assert!(host.available_ram_mb <= host.total_ram_mb);
        assert_eq!(host.unified_memory, cfg!(target_os = "macos"));
        if cfg!(target_os = "macos") {
            assert_eq!(
                host.vram_mb,
                Some(host.total_ram_mb),
                "on unified memory the pool is the RAM"
            );
        }
    }

    /// D889: a Blackwell is told by its compute capability, wherever it
    /// stands among the cards; a card that does not say is unknown.
    #[test]
    fn a_blackwell_card_is_told_by_its_compute_capability() {
        for (output, vram_mb, blackwell) in [
            ("16303, 12.0\n", Some(16_303), Some(true)),
            ("24564, 8.9\n", Some(24_564), Some(false)),
            ("12288, 8.6\r\n", Some(12_288), Some(false)),
            // An older card first, and the other way round.
            ("12282, 8.9\n16303, 12.0\n", Some(12_282), Some(true)),
            ("16303, 12.0\n12282, 8.9\n", Some(16_303), Some(true)),
            // A system-on-chip has no memory of its own to say.
            ("[N/A], 12.1\n", None, Some(true)),
            // Neither a later architecture nor a number that starts alike.
            ("32768, 13.0\n", Some(32_768), Some(false)),
            ("32768, 120.0\n", Some(32_768), Some(false)),
            // Not said, not asked, nothing there.
            ("8192, [N/A]\n", Some(8_192), None),
            ("8192\n", Some(8_192), None),
            ("", None, None),
            ("0, \n", None, None),
        ] {
            assert_eq!(
                read_cards(output),
                Cards { vram_mb, blackwell },
                "{output:?}"
            );
        }
    }

    /// An unknown GPU is not a small one. A machine with 64 GB of RAM
    /// and an AMD card there is no portable way to ask must not be
    /// handed the small model as though its card had been measured.
    #[test]
    fn an_unmeasured_gpu_is_not_a_small_gpu() {
        assert!(!pc(65_536, None).is_constrained());
        assert!(pc(65_536, Some(12_282)).is_constrained());
        assert!(!pc(65_536, Some(16_376)).is_constrained());
    }

    /// The two thresholds sit clear of the sizes cards and Macs actually
    /// report, which is the whole reason they are not round numbers.
    #[test]
    fn the_thresholds_separate_the_real_configurations() {
        for reported_12gb in [12_282, 12_288] {
            assert!(reported_12gb <= CONSTRAINED_VRAM_MAX_MB);
        }
        for reported_16gb_and_up in [16_376, 24_564] {
            assert!(reported_16gb_and_up > CONSTRAINED_VRAM_MAX_MB);
        }
        for reported_16gb_mac in [16_384_u64, 8_192] {
            assert!(reported_16gb_mac <= CONSTRAINED_UNIFIED_RAM_MAX_MB);
        }
        for reported_18gb_and_up in [18_432_u64, 36_864] {
            assert!(reported_18gb_and_up > CONSTRAINED_UNIFIED_RAM_MAX_MB);
        }
    }

    #[test]
    fn a_mac_is_judged_on_its_one_pool() {
        assert!(mac(16_384).is_constrained());
        assert!(!mac(36_864).is_constrained());
    }

    #[test]
    fn fit_answers_on_ram_and_says_how_short() {
        let manifest = Manifest::embedded().expect("embedded manifest");
        let big = manifest
            .for_role(Role::Rewrite)
            .into_iter()
            .max_by_key(|entry| entry.mem.min_ram_mb)
            .expect("a rewriter");

        assert_eq!(fit(big, pc(0, None)), Fit::Unknown, "zero RAM is unknown");
        assert_eq!(fit(big, mac(131_072)), Fit::Fits);
        match fit(big, pc(1024, None)) {
            Fit::TooBig { short_by_mb } => {
                assert_eq!(short_by_mb, big.mem.min_ram_mb - 1024);
            }
            other => panic!("a 1 GB machine should not fit a 12B model: {other:?}"),
        }
        // Exactly enough RAM and nothing spare is offered, not hidden —
        // with the tight verdict that lets a surface say so.
        assert_eq!(fit(big, pc(big.mem.min_ram_mb, None)), Fit::Tight);
        assert!(!Fit::Tight.is_comfortable());
        assert!(Fit::Fits.is_comfortable());
    }

    /// The whole point of shipping two rewriters: a roomy machine is
    /// offered the larger one and a 12 GB machine is not.
    #[test]
    fn a_small_machine_is_offered_the_small_model() {
        let manifest = Manifest::embedded().expect("embedded manifest");
        let roomy = default_for_role(&manifest, Role::Rewrite, mac(131_072)).expect("a default");
        let tiny =
            default_for_role(&manifest, Role::Rewrite, pc(8_192, Some(8_192))).expect("a default");
        assert!(
            roomy.mem.min_ram_mb >= tiny.mem.min_ram_mb,
            "the constrained machine was handed the larger model"
        );
        assert_ne!(
            roomy.id, tiny.id,
            "the catalogue must offer something smaller than its best entry"
        );
    }

    /// A machine too small for anything is still shown an entry — the
    /// one it is closest to affording — rather than an empty list with
    /// no explanation.
    #[test]
    fn a_machine_too_small_for_everything_is_still_offered_something() {
        let manifest = Manifest::embedded().expect("embedded manifest");
        let entry = default_for_role(&manifest, Role::Rewrite, pc(512, None))
            .expect("something is always offered");
        assert!(matches!(fit(entry, pc(512, None)), Fit::TooBig { .. }));
        let smallest = manifest
            .for_role(Role::Rewrite)
            .into_iter()
            .min_by_key(|e| e.mem.min_ram_mb)
            .expect("a rewriter");
        assert_eq!(entry.id, smallest.id);
    }

    /// The rule this module took from `mnemoria-lvkb`: on a machine
    /// [`Host::is_constrained`] names, the default is not the best entry
    /// that would *run* but the best one that claims no more than half the
    /// pool it competes for. A 16 GB Mac holds Gemma 4 12B by the RAM figure
    /// alone — 8704 of 16384 is under three quarters — and is handed the
    /// best entry within half of it, a smaller one (D854: Gemma 4 E4B).
    #[test]
    fn a_constrained_machine_is_offered_the_small_model() {
        let manifest = Manifest::embedded().expect("embedded manifest");
        let rewriters = manifest.for_role(Role::Rewrite);
        // A 16 GB Mac, and a 12 GB card in a box with plenty of RAM:
        // the two configurations the thresholds exist for.
        for (host, pool_mb) in [(mac(16_384), 16_384), (pc(65_536, Some(12_282)), 12_282)] {
            assert!(host.is_constrained(), "{host:?} is the constrained case");
            let by_ram = rewriters
                .iter()
                .find(|entry| fit(entry, host).is_comfortable())
                .expect("an entry the RAM holds");
            let within_half = rewriters
                .iter()
                .find(|entry| {
                    fit(entry, host).is_comfortable() && entry.mem.min_ram_mb * 2 <= pool_mb
                })
                .expect("an entry within half the pool");
            let offered = default_for_role(&manifest, Role::Rewrite, host).expect("a default");
            assert_eq!(offered.id, within_half.id, "{host:?}");
            assert!(
                offered.mem.min_ram_mb < by_ram.mem.min_ram_mb,
                "{host:?} was handed {}, what its RAM alone would hold",
                offered.id
            );
        }
        // And the next configuration up on each side is not constrained
        // and gets the best entry it has room for — what `default_for_role`
        // means: on both, since D853, the catalogue's best.
        let best = rewriters
            .iter()
            .max_by_key(|entry| entry.quality_tier)
            .expect("a rewriter");
        for host in [mac(18_432), pc(65_536, Some(16_376))] {
            assert!(!host.is_constrained(), "{host:?} is the roomy case");
            let roomiest = rewriters
                .iter()
                .find(|entry| fit(entry, host).is_comfortable())
                .expect("an entry this machine has room for");
            let offered = default_for_role(&manifest, Role::Rewrite, host).expect("a default");
            assert_eq!(
                offered.id, roomiest.id,
                "{host:?} should be offered the best entry it has room for"
            );
            assert_eq!(offered.id, best.id, "{host:?}");
        }
    }

    /// D830: no machine is pointed at an experimental entry — not the
    /// small Mac it would fit, not the roomy box, not the one too small
    /// for anything. Since D852 the catalogue ships none, so the rule is
    /// held over this build's catalogue with one added: the best and the
    /// smallest there is, and experimental.
    #[test]
    fn no_machine_is_offered_an_experimental_entry() {
        let mut manifest = Manifest::embedded().expect("embedded manifest");
        let mut trial = manifest.for_role(Role::Rewrite)[0].clone();
        trial.id = "trial".to_owned();
        trial.status = Status::Experimental;
        trial.quality_tier = u8::MAX;
        trial.mem.min_ram_mb = 1;
        trial.mem.min_vram_mb = 1;
        manifest.models.push(trial);
        let hosts = [8_192, 16_384, 18_432, 24_576, 36_864, 131_072]
            .into_iter()
            .map(mac)
            .chain([
                pc(0, None),
                pc(512, None),
                pc(16_384, None),
                pc(16_384, Some(8_192)),
                pc(32_768, Some(12_288)),
                pc(65_536, Some(16_376)),
            ]);
        for host in hosts {
            let offered = default_for_role(&manifest, Role::Rewrite, host).expect("a default");
            assert_eq!(
                offered.status,
                Status::Stable,
                "{host:?} got {}",
                offered.id
            );
        }
    }

    const GEMMA_4_12B: &str = "gemma-4-12b-it-qat-ud-q4";
    const GEMMA_4_E4B: &str = "gemma-4-e4b-it-qat-ud-q4";
    const GEMMA_4_E2B: &str = "gemma-4-e2b-it-qat-ud-q4";

    /// D854: the default follows the bench of 2026-11-19 — Gemma 4 12B
    /// wherever it has room, Gemma 4 E4B where only 4–5 GB does, Gemma 4
    /// E2B where only about 3 GB does — machine by machine.
    #[test]
    fn each_machine_is_offered_the_gemma_4_it_has_room_for() {
        let manifest = Manifest::embedded().expect("embedded manifest");
        let cases = [
            // Unified memory: half the pool on a constrained Mac.
            (mac(8_192), GEMMA_4_E2B),
            (mac(16_384), GEMMA_4_E4B),
            (mac(18_432), GEMMA_4_12B),
            (mac(36_864), GEMMA_4_12B),
            (mac(131_072), GEMMA_4_12B),
            // A measured card: half of it when it is 12 GB or less.
            (pc(16_384, Some(8_192)), GEMMA_4_E2B),
            (pc(32_768, Some(12_282)), GEMMA_4_E4B),
            (pc(65_536, Some(12_288)), GEMMA_4_E4B),
            (pc(65_536, Some(16_376)), GEMMA_4_12B),
            (pc(32_768, Some(24_564)), GEMMA_4_12B),
            // No card measured: three quarters of the RAM.
            (pc(16_384, None), GEMMA_4_12B),
            (pc(8_192, None), GEMMA_4_E4B),
            (pc(6_144, None), GEMMA_4_E2B),
            // Room for it only tightly, and room for nothing.
            (pc(4_096, None), GEMMA_4_E2B),
            (pc(512, None), GEMMA_4_E2B),
            (pc(0, None), GEMMA_4_E2B),
        ];
        for (host, expected) in cases {
            let offered = default_for_role(&manifest, Role::Rewrite, host).expect("a default");
            assert_eq!(offered.id, expected, "{host:?}");
        }
    }

    /// D854: Qwen3 4B stays in the catalogue for those who have it and is
    /// no machine's default; Nemotron 3.5 Bolt E4B is offered and chosen by
    /// the person, never a default (E4B ties it, smaller); and nothing
    /// larger than the 12B is anyone's default — on any machine, the odd
    /// ones included.
    #[test]
    fn no_machine_is_offered_anything_but_a_gemma_4() {
        let manifest = Manifest::embedded().expect("embedded manifest");
        let mut hosts: Vec<Host> = Vec::new();
        for ram_mb in (0..=40).map(|step| step * 1_024) {
            hosts.push(mac(ram_mb));
            hosts.push(pc(ram_mb, None));
            for vram_mb in [2_048, 4_096, 6_144, 8_192, 10_240, 12_282, 16_376, 24_564] {
                hosts.push(pc(ram_mb, Some(vram_mb)));
            }
        }
        for host in hosts {
            let offered = default_for_role(&manifest, Role::Rewrite, host).expect("a default");
            assert!(
                [GEMMA_4_12B, GEMMA_4_E4B, GEMMA_4_E2B].contains(&offered.id.as_str()),
                "{host:?} got {}",
                offered.id
            );
        }
    }

    /// D854: a machine with a small card is never pointed past half of it
    /// because its RAM holds a larger entry tightly. Before, a 4 GB card in
    /// a 16 GB box was offered Qwen3.8 27B — tight in 16 GB of RAM — and a
    /// 6 GB card in an 8 GB box Nemotron 3.5 Bolt.
    #[test]
    fn a_small_card_is_offered_the_smallest_entry_not_a_tight_one() {
        let manifest = Manifest::embedded().expect("embedded manifest");
        for host in [pc(16_384, Some(4_096)), pc(8_192, Some(6_144))] {
            assert!(host.is_constrained(), "{host:?}");
            let offered = default_for_role(&manifest, Role::Rewrite, host).expect("a default");
            assert_eq!(offered.id, GEMMA_4_E2B, "{host:?}");
        }
    }

    /// No entry serves it, so nothing is invented for it.
    #[test]
    fn a_role_with_no_entry_has_no_default() {
        let manifest = Manifest::embedded().expect("embedded manifest");
        assert!(default_for_role(&manifest, Role::Pixel, mac(131_072)).is_none());
    }
}
