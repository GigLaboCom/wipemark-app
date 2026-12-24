//! The Compare window — the result beside its original.
//!
//! Epic **E7**. The fourth window of this application, and the first
//! one that shows a document rather than a list of them: the original
//! on the left, read-only, and the result on the right, editable, with
//! every line that differs marked on both sides — a red mark on the
//! original for a line the result no longer has, a green one on the
//! result for a line the original never had. It is opened from a row of
//! the queue's Actions menu and from `--compare=<path>`, one window per
//! thing. The result it opens with is the cleaned text, or the result as
//! it was written; see "What the result is today". An edited result is
//! saved where the result lives — never over the original; see "Saving".
//!
//! # Three things, kept apart
//!
//! The arithmetic is [`crate::diff`], a pure function over two strings.
//! The right-hand pane is [`crate::result`], an editor with a toolbar
//! that knows nothing about originals. This module is what is left: a
//! window, a reader that turns what arrived into text on the background
//! executor, the marks each side paints, and the rule that keeps the
//! two sides in step. Each of the three is tested without the others.
//!
//! # What "the result" is today
//!
//! The result is what Layer A makes of the original —
//! `wipemark_core::clean` at its default options, computed on the
//! background executor in the same task that reads the text, and never
//! on the thread that draws the window. Layer A is deterministic, so it
//! is the very text the queue's Clean writes for the same document
//! (`the_result_is_what_the_queue_writes`). Back to the cleaned text
//! puts that result back, not the original. Once a clean has put a
//! result somewhere — a file, a paste's row — the window opens on that
//! result as it stands, edits saved there before included (D418), and
//! Back to the cleaned text still puts back what cleaning makes. A
//! rewritten row opens on the rewrite as it was delivered or last saved.
//!
//! # Saving (E7-9)
//!
//! The result is editable, and an edit is kept: **Save** at the head of
//! the result's strip, or ⌘S, and — with the Compare page's
//! `compare.autosave`, on by default — on its own a moment after typing
//! stops and as the window closes (D415). Where it goes is [`save`]'s
//! table: over the result's own file, into the row of a text with no
//! file, or — when nothing was written for the result yet — as a Clean of
//! the pane's text would write it, through the application's one line of
//! cleans (D410, D411). Never over the original; never through a
//! symbolic link; in the encoding the text arrived in. A file that
//! changed on disk since the window read it is asked about — Overwrite,
//! Keep theirs, Cancel — and never written over unasked (D413). Reset is
//! an edit like any other, and is saved as edits are (D414). The line
//! under the result says Saved, Saving…, Unsaved changes or Not saved and
//! why; a save that could not write stops autosave until Save succeeds,
//! and keeps a closing window open. The row the window was opened from
//! is told through a [`Link`] its owner hands in, so this module still
//! knows nothing of the queue (D412), and the row's journal entry marks
//! the edit — when, never what (D417).
//!
//! # Finer than a line, through the library's own road
//!
//! Within a passage that changed — lines on both sides — the words or
//! characters that differ are marked more strongly, at the [`Grain`]
//! the Compare page in Settings names. The line marks go through the
//! library's `LineDecorationProvider`; a mark *within* a line has one
//! public road in the vendored editor, its `DocumentColorProvider` —
//! the LSP `textDocument/documentColor` shape, a colour painted behind
//! a range of text with the text recoloured to read over it — and that
//! is the road these take. [`Inline`] is the provider. It is asked
//! only when the text it is over changes, which the result's does with
//! every keystroke and the original's never does; so once a comparison
//! has landed, the original is asked again through an *empty edit* at
//! its cursor — the one public way to put that question, on the one
//! side where an edit of nothing costs nothing (its history is
//! nobody's, and the text is untouched). What it does cost is a
//! selection in the original, which collapses when the marks move;
//! see [`CompareView::repaint_original`]. The grain is read when the
//! window opens and kept for its life, because turning the marks *on*
//! in an open window would need that same question put to the
//! result, where an empty edit is an entry in the user's undo history.
//! The page says so.
//!
//! # The two sides stay in step: by scrolling, and by the cursor
//!
//! Two mechanisms, each a row on the Compare page, both on by default.
//!
//! **Scrolling together.** Scrolling either pane — the wheel, a
//! touchpad, the scroll bar dragged or clicked, the keyboard paging —
//! scrolls the other so that the lines the two share stay level, the
//! way IntelliJ's diff viewer does. Vertically only: each side keeps
//! its own horizontal scroll. The editor's scroll offset is public
//! (`scroll_offset`, `set_scroll_offset`), so this needs nothing of the
//! library it does not already offer. The leading pane's top is a row
//! and the fraction of it scrolled past. Padded — long lines wrapped on
//! both sides, see "Long lines" below — the two panes have the same rows,
//! and the other pane is set to the same place: one offset for both
//! (D672). Unwrapped, [`Diff::position_across`] carries it to the other
//! side — line for line, fraction included, in a stretch the two share,
//! and **in proportion** through a passage that changed, holding still
//! through lines the other side has none of (D380, D381) — and the other
//! pane is set to stand there. A scroll is seen two ways: by the editor's
//! notification, which a wheel and the scroll bar make at once and the
//! library makes again after a frame in which a scroll it applied itself
//! (the keyboard's, a caret brought into view) moved the text; and by a
//! look at both panes once every frame they are painted in is done
//! (D386). The scroll bar notifies the view it is painted in, and here
//! that is the editor itself — `Editor` renders its `EditorState` as a
//! view, and the bar is painted inside it — so a drag of the thumb
//! reaches the same observer a wheel does, and the other pane stands
//! level in the very frame the dragged one moves: measured on the first
//! frame painted after each step, both panes, both layouts of the
//! gutters, wrapped and unwrapped (D449, D672). The pane that follows
//! notifies too, and must not lead back: the window remembers what it
//! asked of each pane, and a move in the asked direction no farther than
//! asked — all of it, or what the pane's own end let it do — is that ask
//! landing, not a lead (D382).
//!
//! **The original follows the cursor.** Whenever the result's caret
//! changes line, the original's is put on the line that stands where
//! that one does — [`Diff::original_row_of`] is the map. Placing a
//! cursor focuses the editor it is placed in, which would take the
//! keyboard out of the result mid-word; the focus is handed straight
//! back in the same update, and GPUI notices a focus change only at the
//! next frame, so nothing blurs. One direction only: the result leads,
//! because it is the side being written in.
//!
//! **Which wins.** The result, always (D383). With both on, a follow
//! places the original's caret but does not let it scroll the original
//! by itself: the original is set where the result's top puts it, which
//! replaces the scroll the caret had queued — and the result is never
//! moved by a follow. Without that, the original would scroll only as
//! far as its caret and then lead the result back to it, taking the
//! result's caret out of sight. When both panes moved in one frame, the
//! result is looked at first and the original's own move is only noted
//! (D392). A comparison recomputed after an edit changes the map for the
//! next scroll and moves neither pane: its empty edit in the original
//! puts the original's offset back as it stood (D390). An ask that moved
//! nothing is dropped after its frame, so it cannot swallow a later move
//! (D391).
//!
//! # Long lines, wrapped on both sides (E7-11)
//!
//! Paragraphs that are one long line each are the owner's documents. With
//! the Compare page's `compare.wrap` — read when a window opens, and off by
//! default until a resize of a wrapped window fits a frame (D677) — and the
//! result toolbar's Wrap long lines, which is both sides', the two panes
//! wrap at their own edges, and the shorter side of
//! every pair of lines is padded with blank rows so that the two start
//! level at any depth, the way Zed's side-by-side diff does (D670). The
//! rows are the library's spacers: a [`Level`] works both sides'
//! padding out of the comparison's line pairs ([`Diff::padding`]) and the
//! rows each line takes on each side, and each pane's [`Padded`] provider
//! hands the library its own. A paragraph only one side has stands beside
//! blank rows tinted with the theme's muted colour. The library asks a
//! pane again when its own rows move; when the *other* pane's rows move —
//! a keystroke in the result, a rewrap at a new width — this window asks:
//! before the frame for an edit, so both panes stand level in it, and at
//! the end of the frame for a rewrap, so the pane laid out first is level
//! a frame later (D673). Unwrapped, nothing is padded and the two sides
//! scroll by the row map, as above.
//!
//! # Where the gutters sit (E7-10)
//!
//! Facing the middle, by default: the original's gutter — its line
//! numbers and change markers — on its right, against the divider, and its
//! scroll bar on its left, the outer edge; the result's as before. The
//! numbers of two lines that stand level then sit side by side across the
//! divider, as in IntelliJ IDEA's diff viewer (D461). On both panes the
//! marker is by the text and the numbers outermost (D463). Both on the
//! left is the layout before, column order included (D464). It is the
//! Compare page's one row an open window follows, at once (D462): every
//! piece of it is set by [`CompareView::apply_gutters`], which the
//! window's construction calls too, and nothing in the painting or the
//! scroll code knows which side a gutter is on — the follow and the sync
//! work on rows and offsets, never on an x.
//!
//! # What it refuses
//!
//! A picture, a folder, an archive: nothing to compare line by line,
//! and the window says so rather than showing two empty panes. A text
//! past [`TEXT_LIMIT`] is refused with its size, because the editor
//! holds its whole document in memory twice over here — once a side —
//! and a two-gigabyte model file dropped by mistake is not a document.
//! The Actions item is greyed on a row that is not text, so the first
//! refusal is one a person reaches only from the command line.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    actions, canvas, deferred, div, px, size, Anchor, AnyElement, AnyWindowHandle, App, Bounds,
    ClickEvent, Context, Entity, FocusHandle, Focusable, Global, Hsla, MouseButton, MouseDownEvent,
    MouseMoveEvent, Pixels, Rgba, ScrollEvent, SharedString, Size, Subscription, Task,
    TitlebarOptions, WeakEntity, Window, WindowBounds, WindowOptions,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::input::{
    DocumentColorProvider, EditorState, GutterColumn, InputHit, InputHitArea, LineDecoration,
    LineDecorationCollection, LineDecorationProvider, Position, Rope, RopeExt as _, Spacer,
    SpacerProvider,
};
use gpui_component::popover::Popover;
use gpui_component::resizable::{h_resizable, resizable_panel};
use gpui_component::scroll::ScrollbarPlacement;
// The library's side of a pane, not `diff::Side`'s side of a comparison.
use gpui_component::Side as Edge;
use gpui_component::{
    h_flex, v_flex, ActiveTheme, Disableable as _, Root, Sizable as _, StyledExt as _, Theme,
};
use lsp_types::{Color, ColorInformation};
use wipemark_core::Options;
use wipemark_i18n::{args, t, t_args, Message};
use wipemark_intake::{Encoding, Handed, Intake, Kind};
use wipemark_store::entry::Action;

use crate::chrome::Forward;
use crate::cleaner::{self, Cleaner};
use crate::diff::{Diff, Grain, Padding, Rows, Side};
use crate::hover::Tip as _;
use crate::icon::{Icon, IconName};
use crate::result::{self, Offer, ResultEditor, ResultEvent, TOOLBAR_HEIGHT};
use crate::screen::{self, Screen};
use crate::settings::Preferences;
use crate::spot::spot;
use crate::title::{self, Title};
use crate::{clean, dialog, drop, journal, placement, wording};

mod save;

pub use save::{save_target, NoTarget, Target};
use save::{NotSaved, Saver, Stamp};

actions!(wipemark, [CloseCompare, SaveCompare]);

/// Put `row` of the original back in the result — the line-number menu's
/// item on either pane, what the original's `»` does
/// ([`CompareView::revert`]).
#[derive(Clone, PartialEq, gpui::Action)]
#[action(namespace = wipemark, no_json)]
struct PutParagraphBack {
    row: usize,
}

/// Put `row` of `side`'s text on the clipboard, its line ending left off —
/// the line-number menu's Copy.
#[derive(Clone, PartialEq, gpui::Action)]
#[action(namespace = wipemark, no_json)]
struct CopyParagraph {
    side: Side,
    row: usize,
}

/// An item of the menu a right-click on a line number opens, over the
/// library's own items ([`CompareView::line_items`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LineItem {
    /// The original's changed paragraph back in the result, from the
    /// original's pane — `row` of the original.
    PutBack(usize),
    /// The original paragraph back over its rewrite, from the result's
    /// pane — `row` of the original.
    PutOriginalBack(usize),
    /// The original paragraph a rewritten row stands beside, from the
    /// result's pane — `row` of the original.
    CopyOriginal(usize),
    /// The paragraph clicked on, from its own pane.
    Copy(Side, usize),
}

impl LineItem {
    fn label(self) -> Message {
        match self {
            LineItem::PutBack(_) => Message::CompareLineMenuPutBack,
            LineItem::PutOriginalBack(_) => Message::CompareLineMenuPutOriginalBack,
            LineItem::CopyOriginal(_) => Message::CompareLineMenuCopyOriginal,
            LineItem::Copy(..) => Message::CompareLineMenuCopy,
        }
    }

    fn action(self) -> Box<dyn gpui::Action> {
        match self {
            LineItem::PutBack(row) | LineItem::PutOriginalBack(row) => {
                Box::new(PutParagraphBack { row })
            }
            LineItem::CopyOriginal(row) => Box::new(CopyParagraph {
                side: Side::Original,
                row,
            }),
            LineItem::Copy(side, row) => Box::new(CopyParagraph { side, row }),
        }
    }
}

/// Key context of the window, so ⌘W means *this* window. Escape is
/// deliberately not bound here: in an editor it dismisses the search
/// panel and drops a selection, and a window that vanished on it would
/// take a half-written result with it.
const CONTEXT: &str = "Compare";

/// The most text the window takes, in bytes as they arrived.
///
/// Eight megabytes is a few thousand pages. The editor keeps the
/// whole document as a rope, this window keeps two of them and the
/// original once more to compare against, and past this the cost is
/// no longer the window's to hide.
pub const TEXT_LIMIT: u64 = 8 * 1024 * 1024;

/// How big the window opens the first time.
const DEFAULT_SIZE: Size<Pixels> = size(px(1120.0), px(720.0));

/// The least a side-by-side can be read at.
const MIN_SIZE: Size<Pixels> = size(px(640.0), px(400.0));

/// The banner's explanation, its Back to … and its help button, by the
/// names a test measures them by (F27, D748).
const BANNER_TEXT: &str = "compare-banner";
const BANNER_RESET: &str = "compare-reset";
const BANNER_HELP: &str = "compare-help";
/// The line under the panes — the count of lines, whether the result is
/// saved — and a refusal's sentence, by the same names (D749).
const SUMMARY: &str = "compare-summary";
const STATUS: &str = "compare-status";
const REFUSAL: &str = "compare-refusal";
/// What the original's `»` under the pointer is painted under — its
/// pointer cursor and its tooltip.
const REVERT: &str = "compare-revert";

/// How long typing is left to settle before the marks are recomputed.
///
/// The comparison is cheap and runs on the background executor, so
/// this is not about cost — it is that marks flickering per keystroke
/// through a word are noise, and marks that land as the hands pause
/// are the answer.
const SETTLE: Duration = Duration::from_millis(120);

/// The Compare page's rows, as values — what a window is opened with.
///
/// Read once, when the window opens, and kept for its life; see the
/// module docs for why the finer marks cannot be turned on in a window
/// that is already open, and the page's description, which says so.
/// The one exception is [`Gutters`], which an open window follows at
/// once (D462).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Comparison {
    /// How finely a changed passage is marked.
    pub grain: Grain,
    /// Whether the original follows the result's cursor.
    pub follow: bool,
    /// Whether scrolling either side scrolls the other.
    pub sync_scroll: bool,
    /// Whether an edited result is saved a moment after typing stops and
    /// as the window closes, or only by Save (E7-9, D415).
    pub autosave: bool,
    /// Where the two panes' line numbers sit (E7-10, D461).
    pub gutters: Gutters,
    /// Whether long lines wrap on both sides, the shorter side of every
    /// pair padded with blank rows so the two start level (E7-11, D670).
    /// The result's toolbar flips it for both sides of an open window. Off
    /// by default until a resize frame of a wrapped window fits (D677).
    pub wrap: bool,
}

impl Default for Comparison {
    /// Words, following and scrolling together: the marks a reader of
    /// a rewrite wants, and the two sides kept in step — and edits saved
    /// as they are typed, so closing a window never loses them (the
    /// owner, 2026-10-08) — and the line numbers facing each other
    /// across the middle, as side-by-side diff tools have them (the
    /// owner, 2026-10-07). Long lines wrapped on both sides and padded
    /// level, as IntelliJ's diff does (the owner, 2026-10-14, D721): every
    /// width change still rewraps both texts in the frame, measured at
    /// hundreds of milliseconds for two hundred paragraphs (D677), and the
    /// Settings row turns it off for a reader of long documents.
    fn default() -> Self {
        Self {
            grain: Grain::Words,
            follow: true,
            sync_scroll: true,
            autosave: true,
            gutters: Gutters::Middle,
            wrap: true,
        }
    }
}

/// Where the two panes' gutters sit — the line numbers and the marks
/// beside them — and so where the original's scroll bar goes (E7-10).
///
/// A row on the Compare page, `compare.gutters`, spelled by [`id`]
/// (`Self::id`). An open window follows it at once (D462): the
/// library's setters cost no undo entry, no jump and no `Window`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Gutters {
    /// The original's gutter on its right and its scroll bar on its
    /// left, its outer edge; the result's as ever — so the numbers of
    /// lines that stand level sit next to each other across the
    /// divider, the way IntelliJ IDEA's diff viewer has them (D461).
    #[default]
    Middle,
    /// Every pane's gutter on its left and its scroll bar on its right:
    /// the layout before E7-10, column order included (D464).
    Left,
}

impl Gutters {
    /// Both choices, the default first — the order the page lists them.
    pub const ALL: [Gutters; 2] = [Gutters::Middle, Gutters::Left];

    /// The stable spelling: a row value and an element id, never a
    /// label.
    pub fn id(self) -> &'static str {
        match self {
            Gutters::Middle => "middle",
            Gutters::Left => "left",
        }
    }

    /// The choice a row named, or `None` for a spelling this build does
    /// not know — which the reader leaves in the row.
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|gutters| gutters.id() == value)
    }

    /// The radio button's label.
    pub fn title(self) -> Message {
        match self {
            Gutters::Middle => Message::SettingsCompareGuttersMiddle,
            Gutters::Left => Message::SettingsCompareGuttersLeft,
        }
    }

    /// How one pane is laid out under this choice.
    ///
    /// Facing the middle, both gutters hold their columns from the text
    /// outward as fold icons (none here: neither pane folds), the change
    /// marker, the line numbers — the marker by the text it marks and the
    /// numbers at the divider, so the two columns of numbers face each
    /// other (D463). Both on the left is the library's default order,
    /// which is what the panes had before (D464).
    fn layout(self, side: Side) -> Layout {
        match (self, side) {
            (Gutters::Middle, Side::Original) => Layout {
                gutter: Edge::Right,
                scroll_bar: ScrollbarPlacement::BottomLeft,
                order: FACING,
            },
            (Gutters::Middle, Side::Result) => Layout {
                gutter: Edge::Left,
                scroll_bar: ScrollbarPlacement::BottomRight,
                order: FACING,
            },
            (Gutters::Left, _) => Layout {
                gutter: Edge::Left,
                scroll_bar: ScrollbarPlacement::BottomRight,
                order: LIBRARY_ORDER,
            },
        }
    }
}

/// A gutter's columns from the text outward when the numbers face the
/// middle (D463).
const FACING: [GutterColumn; 3] = [
    GutterColumn::FoldIcons,
    GutterColumn::Icons,
    GutterColumn::LineNumbers,
];

/// The library's own order, from the text outward.
const LIBRARY_ORDER: [GutterColumn; 3] = [
    GutterColumn::FoldIcons,
    GutterColumn::LineNumbers,
    GutterColumn::Icons,
];

/// Where one pane's gutter, scroll bar and gutter columns go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Layout {
    gutter: Edge,
    scroll_bar: ScrollbarPlacement,
    order: [GutterColumn; 3],
}

impl Grain {
    /// The radio button's label. The ids live with the type, in
    /// `diff`; the words live here, with the window that shows them.
    pub fn title(self) -> Message {
        match self {
            Grain::Lines => Message::SettingsCompareGrainLines,
            Grain::Words => Message::SettingsCompareGrainWords,
            Grain::Characters => Message::SettingsCompareGrainCharacters,
        }
    }
}

/// The windows that are open, by what they were opened on.
///
/// A global for the reason the panel's is: the queue asks "is there one
/// for this row already" and cannot see the window to ask it.
#[derive(Default)]
struct Opened(HashMap<u64, AnyWindowHandle>);

impl Global for Opened {}

/// The rows whose window is asked for and not open yet: GPUI opens a
/// window on the next turn of its loop (gpui-pre 0.3.16), and a second ask
/// in between would open a second window on the same row.
#[derive(Default)]
struct Opening(HashSet<u64>);

impl Global for Opening {}

/// Bind ⌘W and ⌘S inside the window. Called once from `main`, after
/// `gpui_component::init`.
pub fn init(cx: &mut App) {
    cx.bind_keys([
        crate::keys::binding("secondary-w", CloseCompare, Some(CONTEXT), cx),
        crate::keys::binding("secondary-s", SaveCompare, Some(CONTEXT), cx),
    ]);
}

/// The main window's row a Compare window was opened from, as the window
/// reaches it after a save that writes outside the line of cleans (E7-9).
///
/// Functions the row's owner hands in, so that this module still knows
/// nothing of the queue: the window says what it saved, and the queue
/// decides what that means for the row — its journal mark, a paste's text
/// (D412); the window asks where the row's clean put its result now
/// (D441), and for the journal's writer to be done with what it was told
/// (D440).
#[derive(Clone)]
pub struct Link {
    /// What the row answers to being told: `false` when the row cannot
    /// take it — gone, or moved on.
    pub told: Tell,
    /// Where the row's clean put its result now — and the original set
    /// aside, when the clean was in place — or `None` while nothing was
    /// written for it. What a Save that cleans asks before it cleans: a
    /// row cleaned from the main window after this window opened has a
    /// result already, and that is asked about, never cleaned over (D441).
    pub home: Homed,
    /// Answered once the row's journal writer has written everything it
    /// was asked before — what a quit awaits after its last mark (D440).
    /// `None` with no writer to wait for.
    pub flushed: Flushed,
    /// What the row's own result is named by when a Save that cleans finds
    /// the plain name taken — the row's journal id (D635, D637).
    pub tag: TagOf,
}

/// What [`Link::tag`] is: the row's tag, as the row knows it now.
pub type TagOf = Rc<dyn Fn(&App) -> journal::Tag>;

/// What [`Link::home`] is: where the row's clean put its result now, and
/// the original set aside.
pub type Homed = Rc<dyn Fn(&App) -> Option<(CleanedTo, Option<std::path::PathBuf>)>>;

/// What [`Link::flushed`] is: the row's journal writer, done.
pub type Flushed = Rc<dyn Fn(&App) -> Option<flume::Receiver<()>>>;

/// The function a [`Link`] tells through: what the row answers to being
/// told.
pub type Tell = Rc<dyn Fn(Told, &mut App) -> bool>;

/// Where a saved result lives, as a mark in the journal names it (D442).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Home {
    /// This file.
    File(std::path::PathBuf),
    /// The batch queue's row.
    Item(wipemark_queue::ItemId),
}

/// What a window tells the row it was opened from — or asks it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Told {
    /// The result's file, or the batch queue's row, now holds an edit —
    /// the result of `action` that lives at `home`. The row marks its
    /// journal entry only while that is still its result: a window opened
    /// on a clean, saved after the row was rewritten, marks nothing (D442).
    Saved { action: Action, home: Home },
    /// The row's own text — a cleaned paste's — is now this.
    Text(String),
    /// A Save that cleans is about to ask the line: may the row be cleaned
    /// now? Not while it is in the line already or being rewritten — the
    /// rule the row's own Clean keeps (D411).
    Cleans,
}

/// What a window is opened on: the thing, and what it was established
/// to be — or not yet, for a path named on the command line, which is
/// examined on the way in like a dropped one.
#[derive(Clone)]
pub struct Subject {
    pub handed: Handed,
    pub intake: Option<Intake>,
    /// What the right-hand pane opens with: what cleaning makes of the
    /// original, or a rewrite's result (E4-6b, R5).
    pub made: Made,
}

/// What the result pane opens with and Reset puts back.
#[derive(Clone)]
pub enum Made {
    /// `clean(original)` at Layer A's defaults — the text the queue's Clean
    /// writes for the same document — with nothing written for it yet:
    /// Save is a Clean of the pane's text (D411).
    Cleaned,
    /// A clean's result, read back from where it went (E7-9): the file
    /// the clean wrote, or the text a paste's row holds. The pane opens on
    /// it — the person's last saved edits included — and Reset puts back
    /// `clean(original)`.
    CleanedTo(CleanedTo),
    /// A rewrite's result, as it was delivered: the file it was written
    /// to, or the batch queue's row that holds it. `kept` is how many of
    /// how many paragraphs kept their cleaned original, when known.
    Rewritten {
        from: RewriteFrom,
        kept: Option<(u32, u32)>,
    },
}

/// Where a clean's result is, for a row whose clean put one somewhere.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CleanedTo {
    /// The file the clean wrote — beside, into the results folder, or in
    /// place, where it holds the source's name.
    File(std::path::PathBuf),
    /// A paste's result, handed back as text and held by its row: as
    /// cleaned, or as last saved here.
    Text(String),
}

/// Where a rewrite's result is.
#[derive(Clone)]
pub enum RewriteFrom {
    /// Written to this file.
    File(std::path::PathBuf),
    /// In the batch queue's row, the one home a text with no file has.
    Item(Arc<wipemark_queue::Queue>, wipemark_queue::ItemId),
}

impl std::fmt::Debug for Made {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Made::Cleaned => f.write_str("Cleaned"),
            Made::CleanedTo(CleanedTo::File(path)) => {
                f.debug_tuple("CleanedTo").field(path).finish()
            }
            Made::CleanedTo(CleanedTo::Text(_)) => f.write_str("CleanedTo(text)"),
            Made::Rewritten { kept, .. } => f
                .debug_struct("Rewritten")
                .field("kept", kept)
                .finish_non_exhaustive(),
        }
    }
}

/// What the result pane holds, as the window words it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MadeKind {
    Cleaned,
    Rewritten { kept: Option<(u32, u32)> },
}

impl std::fmt::Debug for Subject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Subject")
            .field("made", &self.made)
            .finish_non_exhaustive()
    }
}

/// Why there is nothing to compare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// Not made of characters.
    NotText,
    /// More than [`TEXT_LIMIT`].
    TooBig { size: u64 },
    /// A file that would not open, or a path that led nowhere.
    Unreadable,
    /// Not valid in the encoding it announced, at this byte — what the
    /// queue's row refuses too (D282).
    Undecodable { encoding: Encoding, offset: usize },
    /// Text intake could not read as the queue would: an eight-bit encoding
    /// it does not name, or nothing established from the bytes.
    Unable(clean::Unable),
}

impl Refusal {
    /// The sentence the window shows for it.
    pub fn sentence(&self) -> String {
        match self {
            Refusal::NotText => t(Message::CompareRefusedNotText),
            Refusal::TooBig { size } => t_args(
                Message::CompareRefusedTooBig,
                &args!(
                    "size" => drop::size_label(*size),
                    "limit" => drop::size_label(TEXT_LIMIT)
                ),
            ),
            Refusal::Unreadable => t(Message::CompareRefusedUnreadable),
            // The queue's own sentences, through the queue's own words.
            Refusal::Undecodable { encoding, offset } => wording::refused_in(
                &wording::window,
                &clean::Refusal::Undecodable {
                    encoding: *encoding,
                    offset: *offset,
                },
            ),
            Refusal::Unable(unable) => wording::unable_in(&wording::window, *unable),
        }
    }

    /// What the clean's read refused, as the window says it. A size and an
    /// unreadable file keep Compare's own sentences; what is not text is
    /// Compare's "not text".
    fn of(refusal: clean::Refusal) -> Self {
        use clean::Unable;
        match refusal {
            clean::Refusal::TooBig { size, .. } => Refusal::TooBig { size },
            clean::Refusal::Unreadable(_) => Refusal::Unreadable,
            clean::Refusal::Undecodable { encoding, offset } => {
                Refusal::Undecodable { encoding, offset }
            }
            clean::Refusal::NotCleanable(unable @ (Unable::UnnamedEncoding | Unable::Unread)) => {
                Refusal::Unable(unable)
            }
            _ => Refusal::NotText,
        }
    }
}

/// The text, once it has been read, what Layer A makes of it, and what
/// to call it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loaded {
    pub name: String,
    /// The original, as it was decoded.
    pub text: String,
    /// What the result pane opens with: `clean(text)` when nothing was
    /// written for it, or the result as it stands where it was written.
    pub opened: String,
    /// What Reset returns to: `wipemark_core::clean(text,
    /// &Options::default()).text`, the text the queue's Clean writes for
    /// the same document — or a rewrite's result as the window opened it
    /// (D414).
    pub cleaned: String,
    /// Which of the two `cleaned` is.
    pub kind: MadeKind,
    /// The original as it arrived, and what it was established to be —
    /// what a Save that cleans cleans as (D411).
    pub arrival: drop::Arrival,
    /// The encoding the result's file is in, or the original's when there
    /// is no file yet — what a save writes in.
    pub encoding: Encoding,
    /// What the result's home held as it was read (D413).
    pub seen: Seen,
}

/// What a result's home held when the window last read or wrote it — what
/// a save checks before writing over it (D413).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seen {
    /// Nothing to compare against: nothing is written yet, or the home is
    /// the main window's row, which only this window writes.
    Nothing,
    /// A file, by its length and bytes.
    File(Stamp),
    /// The batch queue's row, by its text's digest.
    Item(u64),
    /// A home this window never read: a result a clean wrote after the
    /// window opened, found by a Save that cleans (D441). Nothing is
    /// written there unless the person says Overwrite.
    Unread,
}

impl Subject {
    /// Whether a window would have something to show for this — what
    /// greys the Actions item. Text, in any container made of it.
    pub fn comparable(intake: &Intake) -> bool {
        intake.kind == Kind::Text || intake.is_textual()
    }

    /// Turn what arrived into text, and clean it.
    ///
    /// **Blocking**: it examines a path that was not examined yet,
    /// reads a whole file and runs Layer A over all of it. Call it off
    /// the foreground thread. The read and the decoding are the queue's
    /// Clean's, `clean::text_of` — strict, the limit checked on the size
    /// before the read — so Compare opens exactly what the queue would
    /// clean and refuses what it would refuse (D282); the lenient decode
    /// is the preview's alone. A result already written somewhere is read
    /// back the same way, and stamped with what its home held (D413).
    pub fn read(self) -> Result<Loaded, Refusal> {
        let intake = self
            .intake
            .unwrap_or_else(|| wipemark_intake::of(&self.handed));
        if !Self::comparable(&intake) {
            return Err(Refusal::NotText);
        }
        // A path that leads nowhere is unreadable, not text of no kind.
        if let Handed::Path(path) = &self.handed {
            if std::fs::metadata(path).is_err() {
                return Err(Refusal::Unreadable);
            }
        }
        let name = wording::title_of(&intake);
        let arrival = drop::Arrival {
            intake,
            handed: self.handed,
        };
        let (text, encoding) = clean::text_and_encoding_of(&arrival).map_err(Refusal::of)?;
        // Layer A at its defaults, as the queue's Clean and the CLI run
        // it: deterministic, so this is the text they write.
        let clean = || wipemark_core::clean(&text, &Options::default()).text;
        let (opened, cleaned, kind, encoding, seen) = match self.made {
            Made::Cleaned => {
                let cleaned = clean();
                (
                    cleaned.clone(),
                    cleaned,
                    MadeKind::Cleaned,
                    encoding,
                    Seen::Nothing,
                )
            }
            // The clean's result as it stands where it went — edits saved
            // here included — and Reset to what cleaning makes (D414).
            Made::CleanedTo(CleanedTo::File(path)) => {
                let (opened, encoding, stamp) = file_text(&path)?;
                (
                    opened,
                    clean(),
                    MadeKind::Cleaned,
                    encoding,
                    Seen::File(stamp),
                )
            }
            Made::CleanedTo(CleanedTo::Text(opened)) => {
                (opened, clean(), MadeKind::Cleaned, encoding, Seen::Nothing)
            }
            // The rewrite as it was delivered, read back — nothing is
            // rewritten here, and nothing is recomputed (D273's shape).
            Made::Rewritten { from, kept } => {
                let kind = MadeKind::Rewritten { kept };
                match &from {
                    RewriteFrom::File(path) => {
                        let (opened, encoding, stamp) = file_text(path)?;
                        (opened.clone(), opened, kind, encoding, Seen::File(stamp))
                    }
                    RewriteFrom::Item(..) => {
                        let opened = rewritten_text(&from)?;
                        let seen = Seen::Item(save::digest_of(&opened));
                        (opened.clone(), opened, kind, encoding, seen)
                    }
                }
            }
        };
        Ok(Loaded {
            name,
            text,
            opened,
            cleaned,
            kind,
            arrival,
            encoding,
            seen,
        })
    }
}

/// A result's file, read as the queue's Clean reads a text: its text, the
/// encoding it is in, and the stamp of its bytes — the bytes decoded
/// strictly are the bytes encoded again, so the stamp is of what is on
/// disk without reading it twice. Blocking.
fn file_text(path: &std::path::Path) -> Result<(String, Encoding, Stamp), Refusal> {
    let arrival = drop::Arrival {
        intake: wipemark_intake::of_path(path),
        handed: Handed::Path(path.to_owned()),
    };
    let (text, encoding) = clean::text_and_encoding_of(&arrival).map_err(Refusal::of)?;
    let stamp = Stamp::of(&wipemark_intake::text::encode(&text, encoding));
    Ok((text, encoding, stamp))
}

/// A rewrite's result, read from where it was delivered. Blocking.
pub fn rewritten_text(from: &RewriteFrom) -> Result<String, Refusal> {
    match from {
        RewriteFrom::File(path) => file_text(path).map(|(text, ..)| text),
        RewriteFrom::Item(queue, item) => queue
            .result(*item)
            .ok()
            .flatten()
            .and_then(|result| result["text"].as_str().map(str::to_owned))
            .ok_or(Refusal::Unreadable),
    }
}

/// Open a window on `subject`, or bring forward the one already open
/// on `key`.
///
/// `key` is whatever the caller tells its subjects apart by — a queue
/// row's id — and `None` is a window nobody will ask for again, which
/// is what the command line opens. A row's id is also the number a Save
/// that cleans is filed under in the application's line, so the row hears
/// it like any clean of its own (D411); `link` is how the window tells the
/// row of any other save (D412). `comparison` is the Compare page's rows
/// as they stand, which the window keeps; `preferences`, when there are
/// some, is where it hears the one row it follows while open, where the
/// line numbers sit (D462). `main` is what the new window is centred
/// over, handed in rather than looked up for the reason `settings::open`
/// gives: from inside the main window's own update it would come back
/// "not found". Every caller defers to here.
/// Whether any Compare window holds an edit a quit would lose — read
/// from every window, so one opened by `--compare=` counts too. A window
/// being drawn right now cannot be read and is not one of these.
pub fn any_holds_unkept_edits(cx: &App) -> bool {
    cx.windows().into_iter().any(|handle| {
        handle
            .downcast::<Root>()
            .and_then(|root| root.read(cx).ok())
            .and_then(|root| root.view().clone().downcast::<CompareView>().ok())
            .is_some_and(|view| view.read(cx).holds_unkept_edits(cx))
    })
}

pub fn open(
    key: Option<u64>,
    subject: Subject,
    comparison: Comparison,
    link: Option<Link>,
    preferences: Option<Entity<Preferences>>,
    main: AnyWindowHandle,
    cx: &mut App,
) {
    let forward = crate::chrome::forward(cx);
    open_with(
        key,
        subject,
        comparison,
        link,
        preferences,
        main,
        forward,
        cx,
    );
}

/// [`open`], told how an open window is brought forward (D594) — the
/// display server's answer in the application, either one in a test.
///
/// Under Wayland a window already open on `key` and not in front is
/// closed and a new one opened on `subject` — what the person would get
/// by closing it and asking again, at the rectangle it had — when that
/// loses nothing (D596); everywhere else, and while it holds an edit not
/// yet saved, a save under way or a question, it is activated.
#[allow(clippy::too_many_arguments)]
fn open_with(
    key: Option<u64>,
    subject: Subject,
    comparison: Comparison,
    link: Option<Link>,
    preferences: Option<Entity<Preferences>>,
    main: AnyWindowHandle,
    forward: Forward,
    cx: &mut App,
) {
    let mut replacing = None;
    if let Some(key) = key {
        if cx
            .try_global::<Opening>()
            .is_some_and(|opening| opening.0.contains(&key))
        {
            return;
        }
        let already = cx
            .try_global::<Opened>()
            .and_then(|opened| opened.0.get(&key).copied())
            .filter(|handle| cx.windows().contains(handle));
        if let Some(handle) = already {
            let (front, loses_nothing, at) = handle
                .update(cx, |root, window, cx| {
                    let view = root.downcast::<Root>().ok().and_then(|root| {
                        root.read(cx).view().clone().downcast::<CompareView>().ok()
                    });
                    let loses_nothing = view.is_some_and(|view| view.read(cx).loses_nothing(cx));
                    (window.is_window_active(), loses_nothing, window.bounds())
                })
                .unwrap_or((false, false, Bounds::default()));
            match forward {
                Forward::Reopen if front => return,
                Forward::Reopen if loses_nothing => replacing = Some((handle, at)),
                _ => {
                    if forward == Forward::Reopen {
                        tracing::info!(
                            "the Compare window holds what a reopen would lose; activated instead"
                        );
                    }
                    if let Err(error) = handle.update(cx, |_, window, _| window.activate_window()) {
                        tracing::warn!(%error, "could not bring a Compare window forward");
                    }
                    return;
                }
            }
        }
    }

    let (screen, bounds) = match replacing {
        Some((handle, at)) => {
            let screen = handle
                .update(cx, |_, window, cx| screen::of_window(window, cx))
                .ok()
                .flatten();
            (screen, at)
        }
        None => place(main, cx),
    };
    if let Some(key) = key {
        cx.default_global::<Opening>().0.insert(key);
    }
    let opening = cx.open_window(
        window_options(bounds, screen.as_ref()),
        move |window, cx| {
            #[cfg(target_os = "linux")]
            crate::x11::give_icon(window);
            let view = cx.new(|cx| {
                CompareView::new(subject, comparison, key, link, preferences, window, cx)
            });
            cx.new(|cx| Root::new(view, window, cx))
        },
    );

    // GPUI opens a window on the next turn of its loop (gpui-pre 0.3.16):
    // what needs the window waits for it here.
    cx.spawn(async move |cx| {
        let opened = opening.await;
        cx.update(|cx| {
            if let Some(key) = key {
                cx.default_global::<Opening>().0.remove(&key);
            }
            match opened {
            Ok(window) => {
                if let Some(key) = key {
                    cx.default_global::<Opened>()
                        .0
                        .insert(key, AnyWindowHandle::from(window));
                }
                cx.activate(true);
                // The old one after the new: it held nothing to lose, and
                // GPUI ends a Linux process when its last window closes.
                if let Some((handle, _)) = replacing {
                    if let Err(error) = handle.update(cx, |_, window, _| window.remove_window()) {
                        tracing::warn!(%error, "could not close the Compare window it replaced");
                    }
                }
            }
            Err(error) => tracing::warn!(%error, "could not open the Compare window"),
            }
        });
    })
    .detach();
}

/// The Compare window's options: at `bounds` on `screen`.
pub(crate) fn window_options(bounds: Bounds<Pixels>, screen: Option<&Screen>) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: Some(TitlebarOptions {
            // The name comes with the text, a moment later.
            title: Some(
                Title::Compare {
                    name: title::NAME_PENDING,
                }
                .text()
                .into(),
            ),
            ..Default::default()
        }),
        window_min_size: Some(MIN_SIZE),
        display_id: screen.as_ref().map(|screen| screen.id),
        // What the desktop matches to `wipemark.desktop`: the dock's and
        // Alt+Tab's icon, `WM_CLASS` on X11, `app_id` on Wayland (D605).
        app_id: Some(crate::title::APP_ID.into()),
        ..Default::default()
    }
}

/// Which screen the window goes on, and the rectangle it takes there:
/// centred over the main window, and kept on its screen.
fn place(main: AnyWindowHandle, cx: &mut App) -> (Option<Screen>, Bounds<Pixels>) {
    let main = main
        .update(cx, |_, window, cx| {
            let chrome = window.bounds().size.height - window.viewport_size().height;
            screen::of_window(window, cx).map(|screen| (screen, window.bounds(), chrome))
        })
        .ok()
        .flatten();

    let Some((screen, over, chrome)) = main else {
        let Some(screen) = screen::primary(cx) else {
            return (
                None,
                Bounds::new(gpui::point(px(0.0), px(0.0)), DEFAULT_SIZE),
            );
        };
        let frame = screen::centred(DEFAULT_SIZE, screen.visible);
        return (
            Some(screen.clone()),
            screen::contained(frame, screen.visible),
        );
    };

    // Frames — what a person sees centred — and only the last line
    // converts back to the content rectangle GPUI is handed. See
    // `settings::place`.
    let wanted = screen::centred(placement::frame_of_size(DEFAULT_SIZE, chrome), over);
    let frame = screen::contained(wanted, screen.visible);
    (Some(screen.clone()), placement::content_of(frame, chrome))
}

/// The marks one side paints: the rows to mark, ascending, and which
/// side they are on.
///
/// The library asks for the visible rows once per frame; the rows are
/// sorted, so the answer is two binary searches and a slice. The colour
/// is read from the theme *at paint time* rather than stored, which is
/// what makes a theme switch repaint the marks with everything else.
///
/// The original's marker is a button: `»`, pointing at the result, on
/// every row the result does not have — a click on it puts that
/// paragraph back in the result ([`CompareView::revert`]). The result's
/// is a `+`.
pub struct Marks {
    rows: Vec<u32>,
    side: Side,
}

impl Marks {
    pub fn new(rows: Vec<u32>, side: Side) -> Self {
        debug_assert!(rows.windows(2).all(|pair| pair[0] < pair[1]));
        Self { rows, side }
    }

    /// The rows within `visible`, which is what the library will paint.
    pub fn within(&self, visible: Range<usize>) -> &[u32] {
        let start = self
            .rows
            .partition_point(|&row| (row as usize) < visible.start);
        let end = self
            .rows
            .partition_point(|&row| (row as usize) < visible.end);
        &self.rows[start..end]
    }
}

impl LineDecorationProvider for Marks {
    fn line_decorations(&self, rows: Range<usize>, cx: &App) -> Vec<LineDecoration> {
        let tint = line_tint(self.side, cx.theme());
        let (icon, color) = gutter_icon(self.side, cx.theme());
        self.within(rows)
            .iter()
            .map(|&row| {
                LineDecoration::new(row as usize)
                    .with_background(tint)
                    .with_gutter_icon(icon.clone(), color)
            })
            .collect()
    }

    /// Both sides mark their rows with an icon, so the gutter keeps the
    /// icons' column for every row and does not widen as a marked row
    /// scrolls in.
    fn has_gutter_icons(&self) -> bool {
        true
    }
}

/// The icon in the gutter beside a marked row of `side`, and its colour:
/// on the original a `»` toward the result in the danger red — the button
/// a click puts the paragraph back by — and on the result a `+` in the
/// success green.
fn gutter_icon(side: Side, theme: &Theme) -> (SharedString, Hsla) {
    match side {
        Side::Original => (IconName::AnglesRight.path(), theme.danger),
        Side::Result => (IconName::Plus.path(), theme.success),
    }
}

/// The gutter column a hit is over, if it is over one.
fn gutter_column(hit: &InputHit) -> Option<GutterColumn> {
    match hit.area {
        InputHitArea::Gutter { column, .. } => column,
        _ => None,
    }
}

/// The gutter of `state` beside `row`, in the window: from the first to
/// the last point of the row's bounds — which span the pane — that the
/// editor's own hit test puts in the gutter, the row's height. The library
/// publishes no bounds of its gutter; its hit test is what says where it
/// is. `None` while the row is not laid out.
#[cfg(test)]
fn gutter_beside(state: &EditorState, row: usize) -> Option<Bounds<Pixels>> {
    let rows = state.row_bounds(row)?;
    let y = rows.top() + rows.size.height / 2.0;
    let gutter: Vec<Pixels> = (0..)
        .map(|step| rows.left() + px(step as f32))
        .take_while(|&x| x < rows.right())
        .filter(|&x| {
            state
                .hit_test(gpui::point(x, y))
                .is_some_and(|hit| matches!(hit.area, InputHitArea::Gutter { .. }))
        })
        .collect();
    Some(Bounds::from_corners(
        gpui::point(*gutter.first()?, rows.top()),
        gpui::point(*gutter.last()? + px(1.0), rows.bottom()),
    ))
}

/// The tint across a whole line that differs, for `side`: the side's
/// colour — the danger red on the original, the success green on the
/// result — at a sixth of its strength, over whatever the row has under it.
/// What a mark within that line stands out from (D798).
fn line_tint(side: Side, theme: &Theme) -> Hsla {
    match side {
        Side::Original => theme.danger.opacity(0.16),
        Side::Result => theme.success.opacity(0.16),
    }
}

/// The marks within a line one side paints: the words — or characters
/// — of a changed passage that the other side does not have.
///
/// The library's document-colour provider, which is the one public road
/// to a colour behind a range of text; see the module docs. It is
/// asked with this side's own text and reads the other side's *now*,
/// so the answer is for the two texts as they stand when the question
/// is put — and it is put on the background executor, because the
/// comparison is. The colour is chosen when it is asked, from the
/// theme of the moment, and the library keeps the answer as painted —
/// so a theme switch that moves the colour asks both sides again
/// ([`CompareView::retint`], D797).
pub struct Inline {
    side: Side,
    grain: Grain,
    /// The original, as read. Never changes while the window lives.
    original: Arc<str>,
    /// The result's editor, whose text is read when the question is
    /// put.
    result: Entity<EditorState>,
}

impl Inline {
    pub fn new(side: Side, grain: Grain, original: Arc<str>, result: Entity<EditorState>) -> Self {
        Self {
            side,
            grain,
            original,
            result,
        }
    }
}

impl DocumentColorProvider for Inline {
    fn document_colors(
        &self,
        text: &Rope,
        _: &mut Window,
        cx: &mut App,
    ) -> Task<anyhow::Result<Vec<ColorInformation>>> {
        // `text` is this side's own text. The original's is what was
        // read, so the rope is not walked again for it.
        let original = self.original.clone();
        let result: String = match self.side {
            Side::Original => self.result.read(cx).value().to_string(),
            Side::Result => text.to_string(),
        };
        let (side, grain) = (self.side, self.grain);
        let color = tone(side, cx.theme());
        cx.background_executor().spawn(async move {
            let diff = Diff::of(&original, &result);
            let spans = diff.spans(grain, &original, &result);
            let (text, spans) = match side {
                Side::Original => (&*original, spans.removed),
                Side::Result => (result.as_str(), spans.added),
            };
            Ok(per_line(text, &spans)
                .into_iter()
                .map(|range| ColorInformation { range, color })
                .collect())
        })
    }
}

/// The colour behind a mark within a line, for `side`, in the theme as
/// it stands.
///
/// The hue is the side's — the danger red the original's line marks
/// use, the success green the result's — at a lightness the theme's
/// text reads over: the library recolours text it paints a colour
/// behind, black over a light one and white over a dark one (by HSL
/// lightness, at 0.5), so a light theme gets a light tint and a dark
/// theme a dark one. Opaque, so what it covers of the line tint does not
/// shift the shade.
///
/// The light theme's is the side's hue at saturation 0.55 and lightness
/// 0.80, as it always was (D799). The dark theme's is set per side,
/// because a red and a green of one lightness are far apart in luminance:
/// each carries white text at 4.5:1 or better, stands 3:1 off the editor's
/// ground and 2.5:1 off its own line's tint, and keeps its lightness at
/// least 0.05 under the 0.5 where the library would turn the text black
/// (D798; `the_dark_word_marks_meet_wcag_contrast` measures it).
fn tone(side: Side, theme: &Theme) -> Color {
    let base = match side {
        Side::Original => theme.danger,
        Side::Result => theme.success,
    };
    let (s, l) = match (theme.is_dark(), side) {
        (false, _) => (0.55, 0.80),
        (true, Side::Original) => (0.80, 0.45),
        (true, Side::Result) => (0.55, 0.32),
    };
    let tint = Hsla {
        h: base.h,
        s,
        l,
        a: 1.0,
    };
    let rgba: Rgba = tint.into();
    Color {
        red: rgba.r,
        green: rgba.g,
        blue: rgba.b,
        alpha: rgba.a,
    }
}

/// Both sides' [`tone`], original's first, in `theme`.
fn tones(theme: &Theme) -> [Color; 2] {
    [tone(Side::Original, theme), tone(Side::Result, theme)]
}

/// Byte spans of `text`, cut into one range per line in the editor's
/// own coordinates — a row, and a column counted in characters — with
/// the newline left out.
///
/// One per line and not one per span, because the library paints a
/// range only while *all* of it is laid out: a span reaching across
/// lines would vanish whole the moment either end scrolled out of
/// view. Empty pieces — a span that was only a newline — are not
/// answered, there being nothing to see.
pub fn per_line(text: &str, spans: &[Range<usize>]) -> Vec<lsp_types::Range> {
    let starts: Vec<usize> = std::iter::once(0)
        .chain(text.match_indices('\n').map(|(at, _)| at + 1))
        .collect();
    let mut out = Vec::new();
    for span in spans {
        let mut from = span.start;
        while from < span.end {
            let row = starts.partition_point(|&start| start <= from) - 1;
            let line_end = starts.get(row + 1).map_or(text.len(), |next| next - 1);
            let to = span.end.min(line_end);
            if to > from {
                let column = text[starts[row]..from].chars().count();
                let width = text[from..to].chars().count();
                out.push(lsp_types::Range::new(
                    Position::new(row as u32, column as u32),
                    Position::new(row as u32, (column + width) as u32),
                ));
            }
            from = line_end + 1;
        }
    }
    out
}

/// What keeps the two panes level while they wrap their lines (E7-11,
/// D670): the comparison the lines are paired by, the padding last worked
/// out from it, and what each pane's spacers were last worked out from.
///
/// Both panes' spacer providers share one. The library asks a pane for its
/// spacers when its own rows move — an edit, a rewrap at a new width; a
/// pane padded against the other one's rows must also be asked when
/// *those* move, which only this window can tell: see
/// [`CompareView::keep_level`].
struct Level {
    original: WeakEntity<EditorState>,
    result: WeakEntity<EditorState>,
    /// The comparison, and a number that moves with it.
    diff: RefCell<(Diff, u64)>,
    /// Both sides' padding as last worked out, and what from — one pass
    /// over both texts serves both panes' questions.
    padding: RefCell<Option<(LevelKey, Padding)>>,
    /// What each pane's spacers were last worked out from: original, result.
    asked: [Cell<Option<LevelKey>>; 2],
    /// Each pane's rows as last read: the pane's version then, and the
    /// number this level knows those rows by — see [`Level::rows`].
    rows: [Cell<Option<(usize, u64)>>; 2],
    /// Whether a pane has been handed its spacers since its version was
    /// last read.
    answered: [Cell<bool>; 2],
    /// The last number handed to a pane's rows.
    numbered: Cell<u64>,
}

/// What a padding is worked out from: the rows of both panes, by the
/// numbers [`Level::rows`] gives them, and the comparison's number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LevelKey {
    original: u64,
    result: u64,
    diff: u64,
}

impl Level {
    fn new(original: &Entity<EditorState>, result: &Entity<EditorState>, diff: Diff) -> Self {
        Self {
            original: original.downgrade(),
            result: result.downgrade(),
            diff: RefCell::new((diff, 0)),
            padding: RefCell::new(None),
            asked: [Cell::new(None), Cell::new(None)],
            rows: [Cell::new(None), Cell::new(None)],
            answered: [Cell::new(false), Cell::new(false)],
            numbered: Cell::new(0),
        }
    }

    /// The number `side`'s rows go by: a new one whenever the pane's
    /// `display_map().version()` moves, but for the move its own spacers
    /// make (D756).
    ///
    /// gpui-kit counts a pane's spacers in its version (#3466): the answer
    /// a pane is handed moves its version as it lands, when it differs from
    /// the spacers the pane had, and its rows of text stay as they were.
    /// Read as rows, every padding that lands would make a pane look
    /// padded against rows that have moved and be asked again, a frame
    /// later, for the same answer. The library sets an answer as soon as
    /// it is handed over, in the pane's layout after its rewrap, and the
    /// end of that same frame reads both panes
    /// ([`CompareView::keep_level`]): a pane answered since its last read
    /// has had nothing else move its version, so the version it reads now
    /// keeps the number its rows had.
    fn rows(&self, side: Side, pane: &EditorState) -> u64 {
        let version = pane.display_map().version();
        let answered = self.answered[side as usize].replace(false);
        let rows = &self.rows[side as usize];
        let number = match rows.get() {
            Some((seen, number)) if seen == version || answered => number,
            _ => {
                let number = self.numbered.get() + 1;
                self.numbered.set(number);
                number
            }
        };
        rows.set(Some((version, number)));
        number
    }

    /// A fresh comparison to pair the lines by.
    fn set_diff(&self, diff: Diff) {
        let mut held = self.diff.borrow_mut();
        let number = held.1 + 1;
        *held = (diff, number);
    }

    /// What the padding would be worked out from now; `None` once a pane
    /// is gone.
    fn key(&self, cx: &App) -> Option<LevelKey> {
        let (original, result) = (self.original.upgrade()?, self.result.upgrade()?);
        Some(LevelKey {
            original: self.rows(Side::Original, original.read(cx)),
            result: self.rows(Side::Result, result.read(cx)),
            diff: self.diff.borrow().1,
        })
    }

    /// Whether `side`'s spacers were worked out from rows or a comparison
    /// that have moved since.
    fn stale(&self, side: Side, cx: &App) -> bool {
        self.asked[side as usize].get() != self.key(cx)
    }

    /// `side`'s spacers, for both panes' rows and the comparison as they
    /// are now: a paired line padded by the rows its partner wraps taller,
    /// and the lines one side has and the other has not standing against
    /// blank rows filled with a muted tint.
    fn spacers(&self, side: Side, cx: &App) -> Vec<Spacer> {
        let (Some(original), Some(result), Some(key)) =
            (self.original.upgrade(), self.result.upgrade(), self.key(cx))
        else {
            return Vec::new();
        };
        let mut padding = self.padding.borrow_mut();
        if padding.as_ref().map(|(was, _)| *was) != Some(key) {
            let began = std::time::Instant::now();
            let (original, result) = (original.read(cx), result.read(cx));
            let worked = self.diff.borrow().0.padding(
                Rows {
                    lines: original.text().lines_len(),
                    rows: |line| rows_taken(original, line),
                },
                Rows {
                    lines: result.text().lines_len(),
                    rows: |line| rows_taken(result, line),
                },
            );
            tracing::trace!(
                micros = began.elapsed().as_micros() as u64,
                lines = original.text().lines_len() + result.text().lines_len(),
                "the padding worked out"
            );
            *padding = Some((key, worked));
        }
        self.asked[side as usize].set(Some(key));
        // The library sets what this returns as soon as it has it.
        self.answered[side as usize].set(true);
        let filler = cx.theme().muted.opacity(0.6);
        let Some((_, padding)) = padding.as_ref() else {
            return Vec::new();
        };
        padding
            .side(side)
            .iter()
            .map(|pad| {
                let spacer = if pad.above {
                    Spacer::above(pad.line, pad.rows)
                } else {
                    Spacer::below(pad.line, pad.rows)
                };
                if pad.filler {
                    spacer.with_background(filler)
                } else {
                    spacer
                }
            })
            .collect()
    }
}

/// How many display rows a pane's buffer `line` takes once wrapped, its
/// spacers apart; none past its last line.
fn rows_taken(pane: &EditorState, line: usize) -> usize {
    pane.display_map()
        .buffer_line_to_display_row_range(line)
        .map_or(0, |rows| rows.len())
}

/// One pane's spacers, out of the window's [`Level`].
struct Padded {
    level: Rc<Level>,
    side: Side,
}

impl SpacerProvider for Padded {
    fn spacers(&self, lines: Range<usize>, cx: &App) -> Vec<Spacer> {
        let mut spacers = self.level.spacers(self.side, cx);
        spacers.retain(|spacer| lines.contains(&spacer.line()));
        spacers
    }
}

/// Less than this, in pixels, and two scroll offsets are one.
const HALF_PIXEL: f32 = 0.5;

/// One pane's scrolling as the window last saw it.
#[derive(Debug, Default, Clone, Copy)]
struct Track {
    /// The vertical offset the pane last reported.
    seen: Option<f32>,
    /// An offset the window asked of this pane and has not yet seen
    /// land.
    asked: Option<Asked>,
    /// How many times this pane has led the other — what the tests
    /// count a feedback loop by.
    #[cfg(test)]
    leads: u32,
}

/// A scroll the window asked of a pane: from where, to where.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Asked {
    from: f32,
    to: f32,
    /// The horizontal offset asked with it, when one was (a follow puts
    /// the column back to the start, D383).
    x: Option<Pixels>,
    /// Whether a frame has been painted since the ask was made — an ask
    /// that has had its frame is gone by the end of the next, consumed by
    /// its landing or dropped (D391, D432).
    painted: bool,
}

impl Asked {
    /// Whether a pane that moved from `from` to `now` did what was
    /// asked — all of it, or the part of it the pane's own end let it
    /// do. A scroll asked past the last line stops at the last line,
    /// and that is still the asked-for scroll arriving, not a person
    /// scrolling the follower. A move the other way, or past what was
    /// asked, is somebody else's (D382).
    fn lands(self, now: f32) -> bool {
        let wanted = self.to - self.from;
        let went = now - self.from;
        went != 0.0 && went.signum() == wanted.signum() && went.abs() <= wanted.abs() + HALF_PIXEL
    }
}

/// Where an editor's viewport stands, as a row and the fraction of it
/// scrolled past — `None` before the editor has been laid out.
///
/// Every display row is one line high, so this is the offset divided by
/// the line height, to the pixel. Unwrapped, a display row is a buffer
/// row; wrapped, both panes are padded to the same display rows, and a
/// display row is the place both stand at (D672).
fn top_of(state: &EditorState) -> Option<f64> {
    let line_height = f64::from(f32::from(state.line_height()?));
    Some((-f64::from(f32::from(state.scroll_offset().y)) / line_height).max(0.0))
}

/// The vertical offset that puts `top` — a row and a fraction — at the
/// top of an editor's viewport; `None` before it has been laid out.
/// Offsets go negative downwards, the library's way, and the library
/// clamps whatever it is handed to the text's length.
fn offset_for(state: &EditorState, top: f64) -> Option<f32> {
    let line_height = f64::from(f32::from(state.line_height()?));
    Some((-(top.max(0.0) * line_height)) as f32)
}

/// Where the window is between being opened and having something to
/// show.
enum State {
    Reading,
    Ready,
    Refused(Refusal),
}

/// The view inside the window.
struct CompareView {
    /// Where the keyboard lands until a pane is clicked — without one,
    /// ⌘W reaches nothing. See the same note on `SettingsView`.
    focus: FocusHandle,
    state: State,
    /// What the window was opened on, until it has been read.
    subject: Option<Subject>,
    /// What to call it: the titlebar's name.
    name: String,
    /// The original as it was read, and what every comparison is
    /// against. Shared with the background task that compares.
    original_text: Arc<str>,
    /// What Layer A made of the original, cleaned with the read on the
    /// background executor — or a rewrite as the window opened it: what
    /// Reset puts back, so it never cleans on the thread that draws.
    cleaned_text: Arc<str>,
    /// Whether the result has been edited away from `cleaned_text`, as
    /// of the latest comparison — what Reset is offered on.
    edited: bool,
    /// Where Save writes (S1) — worked out from what the window was opened
    /// on, and moved by a Save that cleans to wherever that wrote.
    target: Result<Target, NoTarget>,
    /// The saving, as this window keeps it.
    saving: Saving,
    /// Whether the result is a clean's or a rewrite's — what the banner
    /// and Reset say.
    kind: MadeKind,
    /// The left pane: the same editor as the right, read-only — which
    /// still focuses, selects, copies and searches, by mouse and by
    /// key, and refuses every change a person makes. Not *disabled*:
    /// in this library a disabled field swallows every mouse-down, so
    /// the pane could be neither selected nor scrolled by its bar
    /// (`the_original_selects_with_the_mouse`).
    original: Entity<EditorState>,
    /// The original's line marks, once a comparison has put any there:
    /// `None` until then, so an editor that has compared nothing yet
    /// carries no collection at all — the library reserves the icons'
    /// column in the gutter only while a provider says it has gutter icons.
    original_marks: Option<LineDecorationCollection>,
    /// The right pane, toolbar and all.
    result: Entity<ResultEditor>,
    /// What the window was opened with — see [`Comparison`] — but for
    /// `gutters`, which follows the row while the window is open (D462).
    comparison: Comparison,
    /// The latest comparison, which the cursor is followed by.
    diff: Diff,
    /// The result's text `diff` was made against: a `»` pressed while the
    /// result has moved on from it — typing not settled yet — waits for
    /// the comparison that catches up rather than editing by stale rows.
    diffed: Arc<str>,
    /// The original's `»` under the pointer, by its row, and where its
    /// column of the gutter stands beside that row in the pane — what the
    /// pointer cursor and the tooltip are put over.
    reverting: Option<(usize, Bounds<Pixels>)>,
    /// While long lines wrap, what keeps the two panes level: both panes'
    /// spacers come from it (D670). `None` while they do not wrap.
    level: Option<Rc<Level>>,
    /// When the panes' frame began, for the trace line that says how long
    /// they took to lay out and paint (E7-11's resize measurement, D677).
    frame_began: Rc<Cell<Option<std::time::Instant>>>,
    /// How many times the end of a frame found a pane padded against rows
    /// that had moved, and asked it again — what the tests tell a frame of
    /// lag by, GPUI's test mode painting until nothing is dirty (D673).
    #[cfg(test)]
    late: Cell<u32>,
    /// Which recomputation is the current one; an older one that
    /// finishes late is thrown away.
    generation: u64,
    /// The result's cursor row as last followed.
    followed: u32,
    /// The original's scrolling, as the window last saw it.
    original_track: Track,
    /// The result's scrolling, as the window last saw it.
    result_track: Track,
    /// The colours of the marks within a line, original's and result's, in
    /// the theme the window last saw — what a theme update is compared
    /// against before both sides are asked again (D797).
    tones: [Color; 2],
    /// Where each pane's top stood in every frame painted — `(original,
    /// result)` — for a test to see what a frame showed, not what the
    /// frames after it settled on (D449).
    #[cfg(test)]
    frames: Frames,
    /// Dropped with the view.
    _subscriptions: Vec<Subscription>,
}

/// A question about where a save writes, and why it is asked.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Question {
    /// The result's home changed after this window read it (D413).
    Changed,
    /// A file is already where a Save that cleans would write (D261).
    Exists(std::path::PathBuf),
    /// The row was cleaned after this window opened, and its result is
    /// here, by this name (D441).
    CleanedSince(String),
}

/// Where each pane's top stood in every frame painted — `(original,
/// result)`.
#[cfg(test)]
type Frames = Rc<std::cell::RefCell<Vec<(Option<f64>, Option<f64>)>>>;

/// What a window keeps about saving its result (E7-9).
struct Saving {
    /// The row the window was opened from, and the number a Save that
    /// cleans is filed under — the row's id, or this window's own for one
    /// opened by `--compare=`.
    key: u64,
    link: Option<Link>,
    /// What a Save that cleans cleans as: the original, as it arrived.
    arrival: Option<drop::Arrival>,
    /// The original's own file, which a save never writes over.
    original: Option<std::path::PathBuf>,
    /// What a save writes in.
    encoding: Encoding,
    /// What the result's home held when the window last read or wrote it.
    seen: Seen,
    /// The text the window opened on, and then the text it last saved —
    /// what "unsaved" is measured against.
    saved: Arc<str>,
    /// Whether the result's home holds `saved` — `false` until a Save that
    /// cleans has written it.
    written: bool,
    /// Whether the pane differs from `saved` now.
    dirty: bool,
    /// When this window last saved.
    saved_at: Option<chrono::DateTime<chrono::Local>>,
    saver: Saver,
    /// Why the last save wrote nothing, as the line under the result says.
    not_saved: Option<String>,
    /// The text the save under way is writing.
    writing: Option<Arc<str>>,
    /// Whether the save under way is a Save that cleans, waiting in the
    /// application's line — whose `Finished` for this window's number is
    /// then this window's, and no one else's.
    in_line: bool,
    /// The question a save or a close waits on.
    question: Option<(Entity<dialog::Choose>, Subscription)>,
    /// A question that came while another stood, asked once that one is
    /// answered — one question at a time, and a standing one never
    /// replaced (D445).
    held: Option<Question>,
    /// Answered when the write under way on the background executor has
    /// ended — what a quit waits for rather than writing beside it (D440).
    in_flight: Option<flume::Receiver<()>>,
    /// A close is waiting for the save under way, or the one it asked.
    closing: bool,
    /// "Discard": the next close is not asked about.
    discarded: bool,
    /// A window opened by `--compare=` has no row of the main window's to
    /// tell: it writes its own journal row, once it has saved (D412).
    writer: Option<journal::Writer>,
    recorded: bool,
    /// A test holds a write here until it says go — the one way to see a
    /// save still under way while another is asked for.
    #[cfg(test)]
    gate: Option<flume::Receiver<()>>,
}

impl Saving {
    fn new(key: Option<u64>, link: Option<Link>, autosave: bool, cx: &App) -> Self {
        Self {
            key: key.unwrap_or_else(clean::number),
            writer: key
                .is_none()
                .then(|| journal::working(cx).map(|work| work.journal.writer()))
                .flatten(),
            link,
            arrival: None,
            original: None,
            encoding: Encoding::Utf8,
            seen: Seen::Nothing,
            saved: Arc::from(""),
            written: false,
            dirty: false,
            saved_at: None,
            saver: Saver::new(autosave),
            not_saved: None,
            writing: None,
            in_line: false,
            question: None,
            held: None,
            in_flight: None,
            closing: false,
            discarded: false,
            recorded: false,
            #[cfg(test)]
            gate: None,
        }
    }
}

impl CompareView {
    fn new(
        subject: Subject,
        comparison: Comparison,
        key: Option<u64>,
        link: Option<Link>,
        preferences: Option<Entity<Preferences>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let target = save_target(&subject.made, &subject.handed, link.is_some());
        let saving = Saving::new(key, link, comparison.autosave, cx);

        let original = cx.new(|cx| {
            // The same editor as the result's, for the same reasons —
            // see `ResultEditor::new`. Where its gutter and scroll bar
            // sit is `apply_gutters`'s, below; whether it wraps is
            // `wrap`'s.
            EditorState::new(window, cx)
                .language("text")
                .line_number(true)
                .folding(false)
                .soft_wrap(false)
        });
        let result = cx.new(|cx| ResultEditor::new("", window, cx));

        let changed = cx.subscribe_in(
            &result,
            window,
            |view, _, event: &ResultEvent, window, cx| match event {
                ResultEvent::Changed => {
                    // The result's rows moved with its text, before the
                    // frame that lays it out: the original, padded against
                    // them, is asked again in that same frame (D673).
                    view.refresh_level(Side::Original, cx);
                    view.recompute(window, cx);
                    view.typed(window, cx);
                }
                // The toolbar's Wrap long lines is both sides' (D670).
                ResultEvent::Wrapped(on) => view.wrap(*on, window, cx),
            },
        );
        let result_state = result.read(cx).state().clone();
        // Everything the result's editor says: a scroll, which the
        // original is scrolled after, then a cursor that changed line,
        // which the original's cursor follows — in that order, so the
        // follow has the last word on the original (D383).
        let led_by_result = cx.observe_in(&result_state, window, |view, state, window, cx| {
            view.look(cx);
            let row = state.read(cx).cursor_position().line;
            if row != view.followed {
                view.followed = row;
                view.follow(row, window, cx);
            }
        });
        let led_by_original = cx.observe_in(&original, window, |view, _, _, cx| {
            view.look(cx);
        });
        let mut subscriptions = vec![changed, led_by_result, led_by_original];
        // Where the line numbers sit is the one row an open window
        // follows (D462): the setters it takes cost no undo entry, no
        // jump and no `Window`. Every other row stays as it was opened.
        if let Some(preferences) = preferences {
            subscriptions.push(cx.observe(&preferences, |view, preferences, cx| {
                let gutters = preferences.read(cx).comparison().gutters;
                if gutters != view.comparison.gutters {
                    view.apply_gutters(gutters, cx);
                }
            }));
        }
        // A Save that cleans waits in the application's line like any
        // clean, and ends there (D411).
        if let Some(line) = Cleaner::existing(cx) {
            subscriptions.push(cx.subscribe_in(
                &line,
                window,
                |view, _, event: &cleaner::Event, window, cx| {
                    if let cleaner::Event::Finished(id, outcome) = event {
                        if *id == view.saving.key && view.saving.saver.running() {
                            view.cleaned(outcome, window, cx);
                        }
                    }
                },
            ));
        }
        // The window's own close button: closing with unsaved edits saves
        // them or asks, as ⌘W does (S3).
        // Through `chrome`, so the title bar this window draws for itself
        // under client-side decorations saves or asks the same way (D592).
        let this = cx.entity().downgrade();
        crate::chrome::on_should_close(window, cx, move |window, cx| {
            this.update(cx, |view, cx| view.may_close(window, cx))
                .unwrap_or(true)
        });
        // ⌘Q and the tray's Quit ask no window: what autosave would have
        // saved a moment later is saved now, or waited for (D440).
        subscriptions.push(cx.on_app_quit(|view, cx| view.at_quit(cx)));
        // A theme that moves the colour of a mark within a line: both sides
        // are asked again, the library keeping the colour it was answered
        // in (F35, D797).
        subscriptions.push(cx.observe_global::<Theme>(|view, cx| view.retint(cx)));

        let mut view = Self {
            focus,
            state: State::Reading,
            subject: Some(subject),
            name: String::new(),
            original_text: Arc::from(""),
            cleaned_text: Arc::from(""),
            edited: false,
            kind: MadeKind::Cleaned,
            original,
            original_marks: None,
            result,
            comparison,
            diff: Diff::of("", ""),
            diffed: Arc::from(""),
            reverting: None,
            level: None,
            frame_began: Rc::default(),
            #[cfg(test)]
            late: Cell::new(0),
            generation: 0,
            followed: 0,
            original_track: Track::default(),
            result_track: Track::default(),
            tones: tones(cx.theme()),
            #[cfg(test)]
            frames: Rc::default(),
            target,
            saving,
            _subscriptions: subscriptions,
        };
        view.apply_gutters(comparison.gutters, cx);
        let line_menu = Self::line_menu(Side::Result, cx);
        view.result.update(cx, |result, cx| {
            result.set_context_menu(line_menu, cx);
            result.set_soft_wrap(comparison.wrap, window, cx)
        });
        view.wrap(comparison.wrap, window, cx);
        view.read(window, cx);
        view
    }

    /// Wrap long lines on both sides, each pane padded against the other so
    /// that paired lines start level — or neither (D670). The result's own
    /// wrapping is its toolbar's, which says so before this is called; this
    /// makes the original follow it, and puts the padding on or takes it off.
    fn wrap(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.original
            .update(cx, |state, cx| state.set_soft_wrap(on, window, cx));
        let result = self.result.read(cx).state().clone();
        let level = on.then(|| Rc::new(Level::new(&self.original, &result, self.diff.clone())));
        for (side, state) in [(Side::Original, &self.original), (Side::Result, &result)] {
            let provider = level
                .clone()
                .map(|level| -> Rc<dyn SpacerProvider> { Rc::new(Padded { level, side }) });
            state.update(cx, |state, cx| state.set_spacer_provider(provider, cx));
        }
        self.level = level;
        cx.notify();
    }

    /// Ask `side` for its spacers again at the next layout, while the panes
    /// are padded.
    fn refresh_level(&self, side: Side, cx: &mut App) {
        if self.level.is_some() {
            self.editor(side, cx)
                .update(cx, |state, cx| state.refresh_spacers(cx));
        }
    }

    /// Ask again any pane whose spacers were worked out from rows or a
    /// comparison that have moved since — the other pane's rewrap, which
    /// the library cannot tell it about (D673). The end of a frame, where
    /// both panes have been laid out.
    fn keep_level(&self, cx: &mut App) {
        let Some(level) = &self.level else {
            return;
        };
        for side in [Side::Original, Side::Result] {
            if level.stale(side, cx) {
                #[cfg(test)]
                self.late.set(self.late.get() + 1);
                self.refresh_level(side, cx);
            }
        }
    }

    /// Lay both panes' gutters out as `gutters` says: the original's
    /// side, scroll bar and column order, and the result's order (D461,
    /// D463). The one place this window's layout is set — at the opening
    /// and when the row is flipped with the window open — so a window
    /// opened one way and one flipped to it are one state (D462). Nothing
    /// here moves the text, a scroll offset or the undo history: the
    /// library's setters assign and repaint.
    fn apply_gutters(&mut self, gutters: Gutters, cx: &mut Context<Self>) {
        self.comparison.gutters = gutters;
        for side in [Side::Original, Side::Result] {
            let layout = gutters.layout(side);
            self.editor(side, cx).update(cx, |state, cx| {
                state.set_gutter_side(layout.gutter, cx);
                state.set_scrollbar_placement(layout.scroll_bar, cx);
                state.set_gutter_order(layout.order, cx);
            });
        }
        cx.notify();
    }

    /// Read the subject and clean it on the background executor, then
    /// fill both panes.
    fn read(&mut self, window: &Window, cx: &Context<Self>) {
        let Some(subject) = self.subject.take() else {
            return;
        };
        cx.spawn_in(window, async move |view, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move { subject.read() })
                .await;
            view.update_in(cx, |view, window, cx| view.loaded(loaded, window, cx))
                .ok();
        })
        .detach();
    }

    /// The text arrived, or a reason it did not.
    fn loaded(
        &mut self,
        loaded: Result<Loaded, Refusal>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match loaded {
            Ok(Loaded {
                name,
                text,
                opened,
                cleaned,
                kind,
                arrival,
                encoding,
                seen,
            }) => {
                self.kind = kind;
                window.set_window_title(&Title::Compare { name: &name }.text());
                self.name = name;
                self.original_text = Arc::from(text.as_str());
                self.cleaned_text = Arc::from(cleaned.as_str());
                self.saving.original = match &arrival.handed {
                    Handed::Path(path) => Some(path.clone()),
                    _ => None,
                };
                self.saving.arrival = Some(arrival);
                self.saving.encoding = encoding;
                self.saving.seen = seen;
                self.saving.saved = Arc::from(opened.as_str());
                self.saving.written = !matches!(self.target, Ok(Target::Clean));
                // The finer marks, if the page asks for any — installed
                // before the texts go in, so the first question the
                // library puts (it puts one when a text is set) already
                // has somewhere to go.
                if self.comparison.grain != Grain::Lines {
                    let result_state = self.result.read(cx).state().clone();
                    let inline = |side| -> Rc<dyn DocumentColorProvider> {
                        Rc::new(Inline::new(
                            side,
                            self.comparison.grain,
                            self.original_text.clone(),
                            result_state.clone(),
                        ))
                    };
                    let removed = inline(Side::Original);
                    let added = inline(Side::Result);
                    self.original.update(cx, |original, _| {
                        original.lsp_mut().document_color_provider = Some(removed);
                    });
                    self.result
                        .update(cx, |result, cx| result.colour(Some(added), cx));
                }
                self.original.update(cx, |original, cx| {
                    original.set_value(text, window, cx);
                });
                // The cleaned text, not a copy of the original — or the
                // result as it stands where it was written. Announces
                // `Changed`, which is what recomputes the marks.
                self.result.update(cx, |result, cx| {
                    result.set_text(&opened, window, cx);
                });
                self.state = State::Ready;
                // The keyboard goes to the side being written in.
                self.result
                    .update(cx, |result, cx| result.focus(window, cx));
            }
            Err(refusal) => {
                tracing::info!(?refusal, "nothing to compare");
                self.state = State::Refused(refusal);
            }
        }
        self.offer_save(cx);
        cx.notify();
    }

    /// Put the result back to what cleaning made of the original — the
    /// text kept from the read, so nothing is cleaned here, on the
    /// thread that draws — or a rewrite as the window opened it. It is an
    /// edit like any other, saved as edits are — by autosave a moment
    /// later, or by Save (D414) — and so one the history keeps: Undo
    /// brings back what it replaced, which by then may be gone from the
    /// result's file (`reset_can_be_undone_and_the_undo_is_saved`).
    fn reset(&self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.cleaned_text.to_string();
        self.result.update(cx, |result, cx| {
            result.replace_text(&text, window, cx);
            result.focus(window, cx);
        });
    }

    /// Compare again, once the typing has settled, off the foreground
    /// thread — and only apply the answer if nothing changed meanwhile.
    fn recompute(&mut self, window: &Window, cx: &Context<Self>) {
        self.generation += 1;
        let mine = self.generation;
        cx.spawn_in(window, async move |view, cx| {
            cx.background_executor().timer(SETTLE).await;
            let texts = view
                .update(cx, |view, cx| {
                    (view.generation == mine).then(|| {
                        (
                            view.original_text.clone(),
                            view.cleaned_text.clone(),
                            Arc::<str>::from(view.result.read(cx).text(cx).as_ref()),
                        )
                    })
                })
                .ok()
                .flatten();
            let Some((original, cleaned, result)) = texts else {
                return;
            };
            let compared = result.clone();
            let (diff, edited) = cx
                .background_executor()
                .spawn(async move { (Diff::of(&original, &compared), *cleaned != *compared) })
                .await;
            view.update_in(cx, |view, window, cx| {
                if view.generation != mine {
                    return;
                }
                view.edited = edited;
                view.apply(diff, result, window, cx);
            })
            .ok();
        })
        .detach();
    }

    /// A fresh comparison, of the original against `result`: hand each
    /// side its marks, and put the finer question to the original again
    /// where the answer could have moved.
    fn apply(&mut self, diff: Diff, result: Arc<str>, window: &mut Window, cx: &mut Context<Self>) {
        let removed: Rc<dyn LineDecorationProvider> =
            Rc::new(Marks::new(diff.removed_rows(), Side::Original));
        let added: Rc<dyn LineDecorationProvider> =
            Rc::new(Marks::new(diff.added_rows(), Side::Result));
        match &self.original_marks {
            Some(marks) => marks.set_provider(removed, cx),
            None => {
                self.original_marks = Some(self.original.update(cx, |original, cx| {
                    original.create_line_decorations_collection(removed, cx)
                }));
            }
        }
        self.result
            .update(cx, |result, cx| result.decorate(Some(added), cx));
        // Only where a changed passage is or was: with none on either
        // side the finer answer is empty both times, and the original
        // is spared the edit — and its selection the collapse.
        let moved = self.diff.has_changed_passages() || diff.has_changed_passages();
        if let Some(level) = &self.level {
            level.set_diff(diff.clone());
        }
        self.diff = diff;
        self.diffed = result;
        self.reverting = None;
        if self.comparison.grain != Grain::Lines && moved {
            self.repaint_original(window, cx);
        }
        cx.notify();
    }

    /// Put the finer question to the original's editor again.
    ///
    /// The library asks a document-colour provider only when the text
    /// it is over changes, and the original's never does — it is the
    /// other side that moves. The one public road to that question is
    /// an edit, so this is an edit of nothing at the cursor: the text
    /// is untouched, the editor is read-only so its history is nobody's
    /// and nothing listens to its changes, and what it costs is a
    /// selection in the original, which collapses to its end. See the
    /// module docs, and `the_original_is_asked_again_when_the_marks_move`.
    ///
    /// The collapsed selection is a caret the editor would bring into
    /// view at the next frame — a scroll nobody asked for, which would
    /// pull the original away and, with the sides scrolling together,
    /// the result after it, out from under the person typing there. So
    /// the original's offset is put back as it stood, which replaces
    /// that scroll before it is drawn: a recompute moves neither pane
    /// (D390).
    ///
    /// Put back where the original is *going*, when it is going somewhere:
    /// an ask of it not landed yet — the result has just led — is a scroll
    /// the editor holds until its next layout, and putting the old offset
    /// back over it cancelled that follow (D432).
    fn repaint_original(&self, window: &mut Window, cx: &mut Context<Self>) {
        let going = self.original_track.asked;
        self.original.update(cx, |original, cx| {
            let stood = original.scroll_offset();
            original.insert("", window, cx);
            let back = match going {
                Some(asked) => gpui::point(asked.x.unwrap_or(stood.x), px(asked.to)),
                None => stood,
            };
            original.set_scroll_offset(back, cx);
        });
    }

    /// Put the finer question to both sides again when the theme has moved
    /// the colour a mark within a line is painted in (F35, D797).
    ///
    /// The library keeps a document colour as it was answered, and asks
    /// again only when the text under it changes — so a window open across
    /// a switch to Dark went on painting the light theme's marks, light
    /// boxes with black text in a dark window, until the next keystroke;
    /// on the original, whose text never changes, for good. `refresh` is
    /// the library's own "ask again at the next frame": no edit, so neither
    /// the result's undo history nor the original's selection is touched.
    /// A theme update that moves neither colour — the same theme put again,
    /// a font — asks nothing.
    fn retint(&mut self, cx: &mut Context<Self>) {
        let now = tones(cx.theme());
        if now == self.tones {
            return;
        }
        self.tones = now;
        if self.comparison.grain == Grain::Lines {
            return;
        }
        self.original.update(cx, |state, cx| state.refresh(cx));
        let result = self.result.read(cx).state().clone();
        result.update(cx, |state, cx| state.refresh(cx));
    }

    /// Put the original's cursor on the line that stands where the
    /// result's row does, so the original scrolls to it — and hand the
    /// keyboard straight back to whoever had it. See the module docs.
    fn follow(&mut self, row: u32, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.state, State::Ready) || !self.comparison.follow {
            return;
        }
        let target = self.diff.original_row_of(row as usize);
        let had_focus = window.focused(cx);
        self.original.update(cx, |original, cx| {
            original.set_cursor_position(
                Position {
                    line: u32::try_from(target).unwrap_or(u32::MAX),
                    character: 0,
                },
                window,
                cx,
            );
        });
        if let Some(handle) = had_focus {
            window.focus(&handle, cx);
        }
        // With the sides scrolling together, the caret just placed does
        // not get to scroll the original by itself: the original stands
        // where the result's top puts it, which is where the caret's
        // line is in view anyway, and the result is never moved by a
        // follow (D383). The column goes back to the start, where the
        // caret was put.
        if self.comparison.sync_scroll {
            if let Some(top) = self.top_of(Side::Result, cx) {
                let there = self.across(Side::Result, top);
                self.drive(Side::Original, there, Some(px(0.0)), cx);
            }
        }
    }

    /// Where `top` on `side` stands on the other side. Padded, the two
    /// panes have the same rows, and it stands at the same place (D672);
    /// unwrapped, a changed passage is crossed in proportion (D380, D381).
    fn across(&self, side: Side, top: f64) -> f64 {
        if self.level.is_some() {
            top
        } else {
            self.diff.position_across(side, top)
        }
    }

    /// The editor on `side`.
    fn editor(&self, side: Side, cx: &App) -> Entity<EditorState> {
        match side {
            Side::Original => self.original.clone(),
            Side::Result => self.result.read(cx).state().clone(),
        }
    }

    fn track(&mut self, side: Side) -> &mut Track {
        match side {
            Side::Original => &mut self.original_track,
            Side::Result => &mut self.result_track,
        }
    }

    /// Where `side`'s viewport stands, as a row and a fraction of the
    /// next — see [`top_of`].
    fn top_of(&self, side: Side, cx: &App) -> Option<f64> {
        top_of(self.editor(side, cx).read(cx))
    }

    /// Whether `side` has scrolled since the window last looked, and if
    /// it has — and the scroll is not the landing of one this window
    /// asked for — scroll the other side after it. See the module docs,
    /// "The two sides stay in step".
    ///
    /// Asked from two places. An editor's notification: a wheel and a
    /// drag on the scroll bar arrive with one at once, and a scroll the
    /// library applies while it lays the text out — the keyboard's, a
    /// caret brought into view, the other side's lead landing — with
    /// the one it makes after a frame in which its text moved. And the
    /// end of every frame the panes are painted in, a second look that
    /// finds nothing new unless a scroll arrived without a notification.
    /// A pane's place is its offset whether it wraps or not — padded, the
    /// two panes have the same rows — so neither road waits for the other
    /// (D672).
    fn scrolled(&mut self, side: Side, cx: &mut Context<Self>) -> bool {
        let y = f32::from(self.editor(side, cx).read(cx).scroll_offset().y);
        let track = self.track(side);
        if track.seen == Some(y) {
            // A blink, an edit, a selection: anything but a scroll.
            return false;
        }
        track.seen = Some(y);
        if track.asked.take().is_some_and(|asked| asked.lands(y)) {
            // The other side's lead, arriving: not a lead of its own.
            return false;
        }
        if !matches!(self.state, State::Ready) || !self.comparison.sync_scroll {
            return false;
        }
        let Some(top) = self.top_of(side, cx) else {
            return false;
        };
        #[cfg(test)]
        {
            self.track(side).leads += 1;
        }
        let there = self.across(side, top);
        self.drive(side.other(), there, None, cx);
        true
    }

    /// Look at both panes, the result first: if the result led, the
    /// original's own move in the same look is only recorded, never a
    /// lead of its own — two panes that moved in one frame end where
    /// the result put them, at once and without a flicker (D383, D392).
    /// The editors' notifications and the end of a frame all come here,
    /// so whichever pane happened to notify first, the result is asked
    /// first.
    fn look(&mut self, cx: &mut Context<Self>) {
        if self.scrolled(Side::Result, cx) {
            self.record(Side::Original, cx);
        } else if self.scrolled(Side::Original, cx) {
            self.record(Side::Result, cx);
        }
    }

    /// Take note of where `side` stands without letting it lead: the
    /// side the other one has just led. Its new ask stays, to be
    /// matched when it lands.
    fn record(&mut self, side: Side, cx: &App) {
        let y = f32::from(self.editor(side, cx).read(cx).scroll_offset().y);
        self.track(side).seen = Some(y);
    }

    /// The end of a frame the panes were painted in: look at both, then
    /// drop every ask that has had its frame — the frame that laid the
    /// pane out at what was asked. A landing is consumed by the look
    /// before this; whatever is still here did not land as a landing is
    /// looked for — the pane was already there, or at its end (D391), or
    /// its landing was taken note of on another road — and, kept, would
    /// take the pane's next real move in its direction for its landing:
    /// one scroll unfollowed (D432).
    ///
    /// And, while the panes are padded, ask again whichever one's spacers
    /// were worked out from the other's rows before they moved (D673).
    fn painted(&mut self, cx: &mut Context<Self>) {
        self.keep_level(cx);
        self.look(cx);
        for side in [Side::Result, Side::Original] {
            let track = self.track(side);
            if let Some(asked) = track.asked.as_mut() {
                if asked.painted {
                    track.asked = None;
                } else {
                    asked.painted = true;
                }
            }
        }
    }

    /// Scroll `side` so that `top` — a row and a fraction — stands at
    /// the top of its viewport, and remember what was asked so that its
    /// landing is not taken for a lead.
    ///
    /// The pane keeps its own horizontal scroll unless `x` is given;
    /// given, the offset is set even where it would not move, so that
    /// it replaces whatever scroll the library had already queued for
    /// the pane — the caret's own, after a follow (D383). A landing of
    /// an earlier ask that the window has not looked at yet is taken
    /// as landed first, so the new ask is measured from where the pane
    /// now is and the old one is not mistaken for the pane's own move.
    fn drive(&mut self, side: Side, top: f64, x: Option<Pixels>, cx: &mut Context<Self>) {
        let editor = self.editor(side, cx);
        let (now, to) = {
            let state = editor.read(cx);
            let Some(to) = offset_for(state, top) else {
                return;
            };
            (state.scroll_offset(), to)
        };
        let from = f32::from(now.y);
        let track = self.track(side);
        // An earlier ask that has landed unseen is consumed here, whether
        // or not a new one is made: a lead that asks nothing — the pane is
        // already where the other side puts it — left it behind, to take
        // the pane's next real move for its landing (D432).
        if track.seen != Some(from) && track.asked.is_some_and(|asked| asked.lands(from)) {
            track.seen = Some(from);
            track.asked = None;
        }
        if x.is_none() && (to - from).abs() < HALF_PIXEL {
            return;
        }
        track.asked = Some(Asked {
            from,
            to,
            x,
            painted: false,
        });
        editor.update(cx, |state, cx| {
            state.set_scroll_offset(gpui::point(x.unwrap_or(now.x), px(to)), cx);
        });
    }

    /// The line under the panes: the same text, or how far apart they
    /// are.
    fn summary(&self) -> String {
        if self.diff.is_same() {
            return t(Message::CompareSame);
        }
        t_args(
            Message::CompareChanged,
            &args!("added" => self.diff.added(), "removed" => self.diff.removed()),
        )
    }

    /// A pane's title strip.
    fn caption(message: Message, cx: &App) -> AnyElement {
        let theme = cx.theme();
        h_flex()
            .h(px(28.0))
            .flex_shrink_0()
            .items_center()
            .px_2()
            .border_b_1()
            .border_color(theme.border)
            .text_xs()
            .font_semibold()
            .text_color(theme.muted_foreground)
            .child(SharedString::from(t(message)))
            .into_any_element()
    }

    /// The two panes, side by side, with a handle between them.
    fn panes(&self, cx: &Context<Self>) -> AnyElement {
        let theme = cx.theme();
        let left = v_flex()
            .size_full()
            .border_r_1()
            .border_color(theme.border)
            .child(spot(
                || "compare-original-caption".to_owned(),
                Self::caption(Message::CompareOriginal, cx),
            ))
            // A blank strip the height of the result's toolbar. The two
            // sides are read across, line against line, and without it
            // every line on the left sits a toolbar higher than its
            // counterpart on the right — which reads as an offset in
            // the diff rather than as chrome.
            .child(
                div()
                    .h(TOOLBAR_HEIGHT)
                    .flex_shrink_0()
                    .border_b_1()
                    .border_color(theme.border),
            )
            .child(spot(
                || "compare-original-editor".to_owned(),
                div()
                    .relative()
                    .flex_1()
                    .min_h(px(0.0))
                    .child(result::with_context_menu(
                        result::pane(&self.original, cx).readonly(true),
                        &self.original,
                        Self::line_menu(Side::Original, cx),
                    ))
                    .child(Self::revert_presses(cx))
                    .when_some(self.reverting, |pane, (row, cell)| {
                        pane.child(
                            div()
                                .id(("compare-revert", row))
                                .absolute()
                                .left(cell.origin.x)
                                .top(cell.origin.y)
                                .w(cell.size.width)
                                .h(cell.size.height)
                                .cursor_pointer()
                                .debug_selector(|| REVERT.into())
                                .tip(t(Message::CompareRevertTooltip)),
                        )
                    }),
            ));
        let right = v_flex()
            .size_full()
            .child(spot(
                || "compare-result-caption".to_owned(),
                Self::caption(Message::CompareResult, cx),
            ))
            .child(spot(
                || "compare-result-editor".to_owned(),
                div().flex_1().min_h(px(0.0)).child(self.result.clone()),
            ));

        // Laid out before both editors and painted after them: how long the
        // two panes took, a trace line with no text in it — what a window
        // resize costs, rewrap and padding included (D677).
        let began = self.frame_began.clone();
        let before = canvas(
            move |_, _, _| began.set(Some(std::time::Instant::now())),
            |_, _, _, _| (),
        )
        .absolute()
        .size_0();
        let began = self.frame_began.clone();
        let wrapped = self.level.is_some();

        // Painted after both editors, so what it reads is what they
        // were just painted at — see `scrolled`. Read once the frame is
        // done rather than inside it: a scroll asked for while a frame
        // paints would be forgotten with the frame.
        let view = cx.entity().downgrade();
        let after = canvas(
            |_, _, _| (),
            move |_, _, window, cx| {
                if let Some(at) = began.take() {
                    tracing::trace!(
                        micros = at.elapsed().as_micros() as u64,
                        width = f32::from(window.viewport_size().width),
                        wrapped,
                        "the panes laid out and painted"
                    );
                }
                #[cfg(test)]
                if let Some(view) = view.upgrade() {
                    let view = view.read(cx);
                    let tops = (
                        view.top_of(Side::Original, cx),
                        view.top_of(Side::Result, cx),
                    );
                    view.frames.borrow_mut().push(tops);
                }
                cx.defer(move |cx| {
                    view.update(cx, |view, cx| view.painted(cx)).ok();
                });
            },
        )
        .absolute()
        .size_0();

        div()
            .size_full()
            .child(before)
            .child(
                h_resizable("compare-split")
                    .child(resizable_panel().child(spot(|| "compare-original".to_owned(), left)))
                    .child(resizable_panel().child(spot(|| "compare-result".to_owned(), right))),
            )
            .child(after)
            .into_any_element()
    }

    /// Where the original's `»` buttons are heard: over the original's
    /// pane, painted after its editor so that a press is this window's
    /// before the editor's, and only while nothing is drawn over the pane.
    ///
    /// The library paints a gutter icon and nothing more, so the button is
    /// read off the editor's own hit test: a press in the icons' column
    /// beside a row the result does not have puts that
    /// paragraph back ([`CompareView::revert`]) and goes no further — the
    /// editor never sees it, so the caret stays where it was. Anywhere else
    /// — a line number, the text, a spacer row — the press is the editor's,
    /// as before. A move is followed to put the pointer cursor and the
    /// tooltip over the `»` it is on; a scroll takes them away until the
    /// next move.
    fn revert_presses(cx: &Context<Self>) -> AnyElement {
        let view = cx.entity().downgrade();
        canvas(
            |bounds, window, _| window.insert_hitbox(bounds, gpui::HitboxBehavior::Normal),
            move |bounds, hitbox, window, _| {
                let (pressed, over) = (view.clone(), hitbox.clone());
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    if !phase.bubble()
                        || event.button != MouseButton::Left
                        || !over.is_hovered(window)
                    {
                        return;
                    }
                    let taken = pressed
                        .update(cx, |view, cx| view.press(event.position, window, cx))
                        .unwrap_or(false);
                    if taken {
                        cx.stop_propagation();
                    }
                });
                let (moved, over) = (view.clone(), hitbox);
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if !phase.bubble() {
                        return;
                    }
                    let at = (over.is_hovered(window) && event.pressed_button.is_none())
                        .then_some(event.position);
                    moved
                        .update(cx, |view, cx| view.hover(at, bounds.origin, cx))
                        .ok();
                });
                let scrolled = view.clone();
                window.on_mouse_event(move |_: &ScrollEvent, phase, _, cx| {
                    if phase.bubble() {
                        scrolled
                            .update(cx, |view, cx| view.hover(None, bounds.origin, cx))
                            .ok();
                    }
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .into_any_element()
    }

    /// The row of the original whose `»` is at `position`, in the window:
    /// the icons' column of the gutter, beside a row of text — not a
    /// spacer — that the result does not have.
    fn revert_row_at(&self, position: gpui::Point<Pixels>, cx: &App) -> Option<usize> {
        if !matches!(self.state, State::Ready) {
            return None;
        }
        let hit = self.original.read(cx).hit_test(position)?;
        if gutter_column(&hit) != Some(GutterColumn::Icons) || hit.spacer {
            return None;
        }
        hit.row.filter(|&row| self.diff.takes_out(row))
    }

    /// Where the `»` of `row` can be pressed, in the window: the icons'
    /// column of the gutter — found by the editor's own hit test, the one
    /// thing the library says about its columns, across the row's bounds,
    /// which span the pane — beside the row's text, every wrapped line of
    /// it.
    fn revert_cell(&self, row: usize, cx: &App) -> Option<Bounds<Pixels>> {
        let state = self.original.read(cx);
        let rows = state.row_bounds(row)?;
        let y = rows.top() + rows.size.height / 2.0;
        let (left, right) = (f32::from(rows.left()), f32::from(rows.right()));
        let column: Vec<f32> = (0..)
            .map(|step| left + step as f32)
            .take_while(|&x| x < right)
            .filter(|&x| {
                state
                    .hit_test(gpui::point(px(x), y))
                    .is_some_and(|hit| gutter_column(&hit) == Some(GutterColumn::Icons))
            })
            .collect();
        let (first, last) = (*column.first()?, *column.last()?);
        Some(Bounds::from_corners(
            gpui::point(px(first), rows.top()),
            gpui::point(px(last + 1.0), rows.bottom()),
        ))
    }

    /// The pointer moved to `at` over the original's pane — or left it, or
    /// the pane scrolled, with `None`: the `»` under it, if any, gets the
    /// pointer cursor and the tooltip, placed in the pane at `origin`.
    fn hover(
        &mut self,
        at: Option<gpui::Point<Pixels>>,
        origin: gpui::Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let under = at.and_then(|at| {
            let row = self.revert_row_at(at, cx)?;
            match self.reverting {
                Some((was, cell)) if was == row && cell.contains(&(at - origin)) => {
                    Some((row, cell))
                }
                _ => {
                    let cell = self.revert_cell(row, cx)?;
                    Some((row, Bounds::new(cell.origin - origin, cell.size)))
                }
            }
        });
        if under != self.reverting {
            self.reverting = under;
            cx.notify();
        }
    }

    /// A press at `position`, in the window, on the original's pane: on a
    /// `»`, that paragraph goes back in the result and the press is taken.
    fn press(
        &self,
        position: gpui::Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(row) = self.revert_row_at(position, cx) else {
            return false;
        };
        self.revert(row, window, cx);
        true
    }

    /// Put `row` of the original back in the result, over the paragraph it
    /// stands beside there — or in where it stood, when the result took it
    /// out — as one edit of the result's history: Undo takes it back, and
    /// it goes the road typing goes, so the comparison, autosave and the
    /// journal hear of it as of any edit. Once the next comparison lands
    /// the two stand level unmarked. Nothing while the result has moved on
    /// from the comparison its rows are read by.
    fn revert(&self, row: usize, window: &mut Window, cx: &mut Context<Self>) {
        let current = self.result.read(cx).text(cx);
        if *current != *self.diffed {
            tracing::debug!(
                row,
                "a paragraph not put back: the comparison is catching up"
            );
            return;
        }
        let Some((bytes, text)) = self.diff.revert(row, &self.original_text, &current) else {
            return;
        };
        tracing::info!(row, "a paragraph of the original put back in the result");
        self.result.update(cx, |result, cx| {
            result.replace_range(bytes, &text, window, cx)
        });
    }

    /// The right-click menu of `side`'s editor, before the library's own
    /// items ([`result::with_context_menu`] adds them): on a line number,
    /// the paragraph's items ([`CompareView::line_items`]) and a separator;
    /// anywhere else — the text, a spacer, the icons — nothing, the menu
    /// as it was.
    fn line_menu(side: Side, cx: &Context<Self>) -> result::ContextMenu {
        let view = cx.entity().downgrade();
        Rc::new(move |menu, hit, _, cx| {
            let items = view
                .upgrade()
                .map(|view| view.read(cx).line_items(side, hit, cx))
                .unwrap_or_default();
            let menu = items
                .iter()
                .fold(menu, |menu, item| menu.menu(t(item.label()), item.action()));
            if items.is_empty() {
                menu
            } else {
                menu.separator()
            }
        })
    }

    /// What a right-click at `hit` on `side`'s editor offers for the
    /// paragraph it is on — only on a line number, beside a row of text
    /// rather than a spacer, once the text is read.
    ///
    /// On the original: a changed paragraph can be put back in the result,
    /// as its `»` does, and any paragraph copied. On the result: a rewrite
    /// paired with a paragraph of the original can have that paragraph put
    /// back over it or copied — while the comparison has caught up with
    /// the typing, since its pairs are read by rows — and any other
    /// paragraph copied.
    fn line_items(&self, side: Side, hit: Option<InputHit>, cx: &App) -> Vec<LineItem> {
        let Some(row) = hit
            .filter(|hit| gutter_column(hit) == Some(GutterColumn::LineNumbers) && !hit.spacer)
            .and_then(|hit| hit.row)
        else {
            return Vec::new();
        };
        if !matches!(self.state, State::Ready) {
            return Vec::new();
        }
        match side {
            Side::Original if self.diff.takes_out(row) => {
                vec![LineItem::PutBack(row), LineItem::Copy(side, row)]
            }
            Side::Original => vec![LineItem::Copy(side, row)],
            Side::Result => {
                let settled = *self.result.read(cx).text(cx) == *self.diffed;
                match self.diff.partner_of(row).filter(|_| settled) {
                    Some(original) => vec![
                        LineItem::PutOriginalBack(original),
                        LineItem::CopyOriginal(original),
                    ],
                    None => vec![LineItem::Copy(side, row)],
                }
            }
        }
    }

    /// Put `row` of `side`'s text on the clipboard, without its line
    /// ending — the line-number menu's Copy.
    fn copy_paragraph(&self, side: Side, row: usize, cx: &App) {
        let text = match side {
            Side::Original => self.original_text.to_string(),
            Side::Result => self.result.read(cx).text(cx).to_string(),
        };
        let Some(line) = text.split_inclusive('\n').nth(row) else {
            return;
        };
        let line = line.strip_suffix('\n').unwrap_or(line);
        let line = line.strip_suffix('\r').unwrap_or(line);
        tracing::info!(row, ?side, "a paragraph copied from the line-number menu");
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(line.to_owned()));
    }

    /// The middle of the window: reading, refused, or the panes.
    fn body(&self, cx: &Context<Self>) -> AnyElement {
        let theme = cx.theme();
        match &self.state {
            State::Reading => div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .text_color(theme.muted_foreground)
                .child(SharedString::from(t(Message::CompareReading)))
                .into_any_element(),
            State::Refused(refusal) => h_flex()
                .flex_1()
                .items_center()
                .justify_center()
                .gap_2()
                .px_4()
                .text_sm()
                .text_color(theme.warning)
                .child(
                    Icon::new(IconName::TriangleExclamation)
                        .small()
                        .color(theme.warning),
                )
                // Wrapped inside the window rather than centred past both
                // of its edges (D749).
                .child(
                    div()
                        .min_w_0()
                        .debug_selector(|| REFUSAL.into())
                        .child(SharedString::from(refusal.sentence())),
                )
                .into_any_element(),
            State::Ready => div()
                .flex_1()
                .min_h(px(0.0))
                .child(self.panes(cx))
                .into_any_element(),
        }
    }
}

/// Saving an edited result (E7-9): what an edit does, what Save does, what
/// the answer to a question does, and what closing does. See the module
/// docs, "Saving", and `save` for where a save goes.
impl CompareView {
    /// The pane's text now.
    fn current(&self, cx: &App) -> Arc<str> {
        Arc::from(self.result.read(cx).text(cx).as_ref())
    }

    /// The text changed: whether it differs from what was last saved — and,
    /// while this window autosaves, a save once typing has been quiet for
    /// [`save::QUIET`] (S3, D415). Every road in is an edit: typing, a
    /// paste, Undo, Reset.
    fn typed(&mut self, window: &Window, cx: &mut Context<Self>) {
        if !matches!(self.state, State::Ready) {
            return;
        }
        let dirty = *self.current(cx) != *self.saving.saved;
        if dirty != self.saving.dirty {
            self.saving.dirty = dirty;
            if dirty {
                // An edit after a refusal is a new try; the line under the
                // result says what is true now.
                self.saving.not_saved = None;
            }
            self.offer_save(cx);
            cx.notify();
        }
        if !dirty {
            return;
        }
        let Some(edit) = self.saving.saver.edited() else {
            return;
        };
        cx.spawn_in(window, async move |view, cx| {
            cx.background_executor().timer(save::QUIET).await;
            view.update_in(cx, |view, window, cx| {
                if view.saving.dirty && view.saving.saver.quiet(edit) {
                    view.begin(None, window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Save, or ⌘S (S2): a save now, or after the one under way.
    fn save_pressed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.save_unavailable().is_some() || self.saving.question.is_some() {
            return;
        }
        if self.saving.saver.ask() {
            self.begin(None, window, cx);
        }
        cx.notify();
    }

    /// Start the save the saver has just started: the pane's text, to the
    /// target, on the background executor or through the line of cleans —
    /// never a write on the thread that draws.
    fn begin(&mut self, force: Option<save::Force>, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.current(cx);
        let target = match &self.target {
            Ok(target) => target.clone(),
            Err(_) => {
                self.after_save(true, window, cx);
                return;
            }
        };
        // Nothing to write: the home holds this text already.
        if self.saving.written && *text == *self.saving.saved && force.is_none() {
            self.after_save(true, window, cx);
            return;
        }
        // A home this window never read is written only on the person's
        // Overwrite (D441): `None` below would mean exactly that.
        if self.saving.seen == Seen::Unread && force.is_none() {
            let name = self.home_name();
            self.ask(Question::CleanedSince(name), false, window, cx);
            return;
        }
        self.saving.writing = Some(text.clone());
        self.saving.not_saved = None;
        self.offer_save(cx);
        cx.notify();
        match target {
            Target::File(path) => {
                let original = self.saving.original.clone();
                let encoding = self.saving.encoding;
                let seen = match (&force, self.saving.seen) {
                    (None, Seen::File(stamp)) => Some(stamp),
                    _ => None,
                };
                #[cfg(test)]
                let gate = self.saving.gate.clone();
                let (done, ended) = flume::bounded(1);
                self.saving.in_flight = Some(ended);
                cx.spawn_in(window, async move |view, cx| {
                    #[cfg(test)]
                    if let Some(gate) = gate {
                        let _ = gate.recv_async().await;
                    }
                    let saved = cx
                        .background_executor()
                        .spawn(async move {
                            let saved = save::save_file(
                                &path,
                                original.as_deref(),
                                encoding,
                                &text,
                                seen.as_ref(),
                            )
                            .map(Seen::File);
                            // Said from here, not from the window's side: a
                            // quit waits on it with the windows gone (D440).
                            let _ = done.send(());
                            saved
                        })
                        .await;
                    view.update_in(cx, |view, window, cx| view.saved(saved, window, cx))
                        .ok();
                })
                .detach();
            }
            Target::Item(queue, item) => {
                let seen = match (&force, self.saving.seen) {
                    (None, Seen::Item(digest)) => Some(digest),
                    _ => None,
                };
                let (done, ended) = flume::bounded(1);
                self.saving.in_flight = Some(ended);
                cx.spawn_in(window, async move |view, cx| {
                    let saved = cx
                        .background_executor()
                        .spawn(async move {
                            let saved = save::save_item(&queue, item, &text, seen).map(Seen::Item);
                            let _ = done.send(());
                            saved
                        })
                        .await;
                    view.update_in(cx, |view, window, cx| view.saved(saved, window, cx))
                        .ok();
                })
                .detach();
            }
            // The main window's row, in memory: the row's owner takes it,
            // on this thread, at once.
            Target::Row => {
                let took = self
                    .saving
                    .link
                    .clone()
                    .is_some_and(|link| (link.told)(Told::Text(text.to_string()), cx));
                let saved = if took {
                    Ok(Seen::Nothing)
                } else {
                    Err(NotSaved::Gone)
                };
                self.saved(saved, window, cx);
            }
            // A clean of this text, in the application's one line, by the
            // plan taken when it starts (D411); its end comes back as the
            // line's `Finished` for this window's number.
            Target::Clean => {
                // Cleaned since the window opened — from the main window, a
                // Clean all, another Compare window: the result is there,
                // and a clean now would only be refused over it. Asked
                // about at once, before anything is cleaned or written
                // (D441).
                let home = self.saving.link.as_ref().and_then(|link| (link.home)(cx));
                if let Some((to, aside)) = home {
                    self.saving.writing = None;
                    let name = match to {
                        CleanedTo::File(path) => {
                            if let Some(aside) = aside {
                                self.saving.original = Some(aside);
                            }
                            let name = file_name(&path);
                            self.target = Ok(Target::File(path));
                            name
                        }
                        CleanedTo::Text(_) => {
                            self.target = Ok(Target::Row);
                            self.name.clone()
                        }
                    };
                    self.saving.seen = Seen::Unread;
                    self.saving.written = true;
                    self.ask(Question::CleanedSince(name), false, window, cx);
                    return;
                }
                let replacing = match force {
                    Some(save::Force::Replacing(path)) => Some(path),
                    _ => None,
                };
                // The row's own Clean is greyed while it is rewritten; a
                // Save that cleans keeps the same rule.
                let may = self
                    .saving
                    .link
                    .clone()
                    .is_none_or(|link| (link.told)(Told::Cleans, cx));
                if !may {
                    self.saved(Err(NotSaved::Busy), window, cx);
                    return;
                }
                // Named for the row when the plain name is taken (D635): the
                // row's own tag, or — a window `--compare=` opened, whose
                // journal row is written only once it has saved — this
                // window's own number.
                let key = self.saving.key;
                let tag = match &self.saving.link {
                    Some(link) => (link.tag)(cx),
                    None => journal::Tag::Number(key),
                };
                let asked = match (Cleaner::existing(cx), self.saving.arrival.clone()) {
                    (Some(line), Some(arrival)) => line.update(cx, |line, cx| {
                        line.ask_with(key, arrival, tag, replacing, Some(text), cx)
                    }),
                    _ => false,
                };
                if asked {
                    self.saving.in_line = true;
                } else {
                    self.saved(Err(NotSaved::Busy), window, cx);
                }
            }
        }
    }

    /// A save over a file, or into a row, ended.
    fn saved(
        &mut self,
        saved: Result<Seen, NotSaved>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.saving.in_flight = None;
        let Some(text) = self.saving.writing.take() else {
            return;
        };
        match saved {
            Ok(seen) => {
                self.wrote(text, seen, cx);
                self.tell_saved(cx);
                self.after_save(true, window, cx);
            }
            Err(NotSaved::Changed) => self.ask(Question::Changed, false, window, cx),
            Err(why) => {
                let sentence = self.why(&why);
                self.saving.not_saved = Some(sentence);
                self.after_save(false, window, cx);
            }
        }
    }

    /// A Save that cleaned ended in the line (D411) — what the row heard
    /// too, and wrote in its journal.
    fn cleaned(&mut self, outcome: &clean::Outcome, window: &mut Window, cx: &mut Context<Self>) {
        if !self.saving.in_line {
            return;
        }
        self.saving.in_line = false;
        let Some(text) = self.saving.writing.take() else {
            return;
        };
        self.record_clean(outcome);
        use clean::{Refusal as Refused, Verdict};
        match &outcome.verdict {
            Verdict::Cleaned | Verdict::Partly(_) => {
                // Where it went is where the next save goes: over that
                // file, or into the row that holds a paste's result.
                let seen = match &outcome.written {
                    Some(path) => {
                        self.target = Ok(Target::File(path.clone()));
                        if let Some(aside) = &outcome.set_aside {
                            self.saving.original = Some(aside.clone());
                        }
                        Seen::File(Stamp::of(&wipemark_intake::text::encode(
                            &text,
                            self.saving.encoding,
                        )))
                    }
                    None => {
                        self.target = if self.saving.link.is_some() {
                            Ok(Target::Row)
                        } else {
                            Err(NoTarget::NoRow)
                        };
                        Seen::Nothing
                    }
                };
                self.wrote(text, seen, cx);
                self.after_save(true, window, cx);
            }
            // The text is the original's: a result identical to its
            // original is never written (D262). Not a failure — the next
            // edit is saved as ever.
            Verdict::NothingFound => {
                self.saving.not_saved = Some(t(Message::CompareNotSavedSame));
                self.after_save(true, window, cx);
            }
            Verdict::NotCleaned(Refused::Exists(path)) => {
                self.ask(Question::Exists(path.clone()), false, window, cx)
            }
            Verdict::NotCleaned(refusal) => {
                self.saving.not_saved = Some(wording::refused_in(&wording::window, refusal));
                self.after_save(false, window, cx);
            }
            Verdict::Failed(failure) => {
                self.saving.not_saved = Some(wording::failed_in(&wording::window, failure));
                self.after_save(false, window, cx);
            }
        }
    }

    /// The result's home holds `text` now, as `seen`.
    fn wrote(&mut self, text: Arc<str>, seen: Seen, cx: &App) {
        let dirty = *self.current(cx) != *text;
        let saving = &mut self.saving;
        saving.seen = seen;
        saving.saved = text;
        saving.written = true;
        // The queue's clock, which a footage test holds still.
        saving.saved_at = Some(crate::queue::local_now());
        saving.not_saved = None;
        saving.dirty = dirty;
    }

    /// Tell whoever keeps the row that its result was saved, edited: the
    /// main window's row, through the link, or this window's own journal
    /// row (D412, D417). A Save that cleans is told by the line instead.
    ///
    /// The mark names what it is about — the clean's result or the
    /// rewrite's, and where it lives — so a row asked for something else
    /// since is not marked for this (D442).
    fn tell_saved(&self, cx: &mut App) {
        let home = match &self.target {
            Ok(Target::File(path)) => Home::File(path.clone()),
            Ok(Target::Item(_, item)) => Home::Item(*item),
            // The row took the text itself, and marked it; a Save that
            // cleans is told by the line.
            Ok(Target::Row | Target::Clean) | Err(_) => return,
        };
        let action = self.action();
        if let Some(link) = self.saving.link.clone() {
            (link.told)(Told::Saved { action, home }, cx);
        } else if let (true, Some(writer)) = (self.saving.recorded, &self.saving.writer) {
            writer.edited(self.saving.key, journal::now_ms(), action);
        }
    }

    /// What the result in this window is the result of, as the journal
    /// names it.
    fn action(&self) -> Action {
        match self.kind {
            MadeKind::Cleaned => Action::Clean,
            MadeKind::Rewritten { .. } => Action::Rewrite,
        }
    }

    /// ⌘Q, or the tray's Quit: GPUI asks no window, and gives the quit
    /// callbacks 200 milliseconds (D440). What autosave would have saved a
    /// moment later is saved now — **on this thread, synchronously**, the
    /// one write this window makes here, for the reason `settings.rs`
    /// gives for its own: a task queued at quit has nothing left to run
    /// on, and the text is under [`TEXT_LIMIT`]. Only while the window
    /// autosaves and is not stopped, no question stands, the pane holds
    /// edits, and the result lives in a file or the batch queue's row — by
    /// the stamp the window holds, so a home that changed is not written
    /// (nobody is there to be asked) and a log line says so. A save under
    /// way is waited for, not written beside. What comes back is what the
    /// quit awaits: that save's end, and the journal's writer done with
    /// the mark.
    ///
    /// Not flushed: autosave off (the person saves by hand, and a quit
    /// cannot ask); a Save that cleans (a clean in the application's line,
    /// whose row and journal the main window moves — neither runs after a
    /// quit begins); a cleaned paste's row (its text lives in memory and
    /// goes with the process, as the cleaned text itself does, D419).
    fn at_quit(&mut self, cx: &mut Context<Self>) -> impl std::future::Future<Output = ()> {
        let waits = self.flush_at_quit(cx);
        async move {
            for wait in waits {
                let _ = wait.recv_async().await;
            }
        }
    }

    /// [`Self::at_quit`]'s work: what there is to wait for.
    fn flush_at_quit(&mut self, cx: &mut Context<Self>) -> Vec<flume::Receiver<()>> {
        let saving = &self.saving;
        if !matches!(self.state, State::Ready)
            || !saving.saver.autosaves()
            || saving.saver.stopped()
            || saving.question.is_some()
        {
            return Vec::new();
        }
        if saving.saver.running() {
            // Two writers on one file are worse than an edit lost.
            return saving.in_flight.clone().into_iter().collect();
        }
        let text = self.current(cx);
        if *text == *saving.saved {
            return Vec::new();
        }
        let written = match (&self.target, saving.seen) {
            (Ok(Target::File(path)), Seen::File(stamp)) => save::save_file(
                path,
                saving.original.as_deref(),
                saving.encoding,
                &text,
                Some(&stamp),
            )
            .map(Seen::File),
            (Ok(Target::Item(queue, item)), Seen::Item(digest)) => {
                save::save_item(queue, *item, &text, Some(digest)).map(Seen::Item)
            }
            _ => return Vec::new(),
        };
        match written {
            Ok(seen) => {
                self.wrote(text, seen, cx);
                self.tell_saved(cx);
            }
            Err(why) => {
                let home = match &self.target {
                    Ok(Target::File(path)) => wipemark_log::Elided::from(path.to_string_lossy()),
                    _ => wipemark_log::Elided::from("row"),
                };
                tracing::info!(%home, ?why, "an edit was not written at quit");
                return Vec::new();
            }
        }
        let flushed = match &self.saving.link {
            Some(link) => (link.flushed)(cx),
            None => self.saving.writer.as_ref().map(journal::Writer::flushed),
        };
        flushed.into_iter().collect()
    }

    /// A window opened by `--compare=` has no row of the main window's: its
    /// Save that cleans is a row of its own in the journal, as a launch
    /// flag's — every document has a status, whoever asked (D412).
    fn record_clean(&mut self, outcome: &clean::Outcome) {
        if self.saving.link.is_some() {
            return;
        }
        let (Some(writer), Some(arrival)) = (&self.saving.writer, &self.saving.arrival) else {
            return;
        };
        let (phase, recorded, delivered) = journal::clean_end(outcome);
        let mut entry = journal::entry_of(arrival);
        entry.outcome = Some(recorded);
        entry.result = Some(delivered);
        let now = journal::now_ms();
        let row = journal::Written {
            origin: wipemark_store::entry::Origin::LaunchFlag,
            action: journal::clean_action(&arrival.intake),
            phase,
            item: None,
            arrived: now,
            ended: Some(now),
            entry,
        };
        if self.saving.recorded {
            writer.change(self.saving.key, row);
        } else {
            writer.record(self.saving.key, row);
            self.saving.recorded = true;
        }
    }

    /// Whatever a save came to: the save asked meanwhile, a close that
    /// waited for it, and the strip and the line under the result.
    fn after_save(&mut self, ok: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.saving.dirty = *self.current(cx) != *self.saving.saved;
        if self.saving.saver.ended(ok) {
            if self.saving.dirty && self.target.is_ok() {
                self.begin(None, window, cx);
                return;
            }
            self.saving.saver.ended(true);
        }
        if !ok {
            // A close waits for a save that wrote; one that did not keeps
            // the window open, its reason under the result.
            self.saving.closing = false;
        }
        if self.saving.closing && !self.saving.dirty && !self.saving.saver.running() {
            crate::chrome::close_later(window, cx);
            return;
        }
        self.offer_save(cx);
        cx.notify();
    }

    /// The sentence for why a save wrote nothing.
    fn why(&self, why: &NotSaved) -> String {
        let name = || self.home_name();
        match why {
            NotSaved::Changed => t_args(Message::CompareNotSavedChanged, &args!("name" => name())),
            NotSaved::Link => t_args(Message::CompareNotSavedLink, &args!("name" => name())),
            NotSaved::Original => t(Message::CompareNotSavedOriginal),
            NotSaved::Gone => t(Message::CompareNotSavedGone),
            NotSaved::Busy => t(Message::CompareNotSavedBusy),
            NotSaved::Unreadable => {
                t_args(Message::CompareNotSavedUnreadable, &args!("name" => name()))
            }
            // The operating system's own sentence, as the queue's row
            // says a failed write.
            NotSaved::Write { message, .. } => message.clone(),
        }
    }

    /// The name of the file a save writes over — never a whole path.
    fn home_name(&self) -> String {
        match &self.target {
            Ok(Target::File(path)) => file_name(path),
            _ => self.name.clone(),
        }
    }

    /// Ask what to do about a home that changed under a save — or, for a
    /// Save that cleans, a file already where the result goes, or a result
    /// a clean wrote after this window opened (D413, D441). Until it is
    /// answered nothing is saved on its own. One question at a time: while
    /// another stands, this one is held and asked once that one is
    /// answered — never put over it (D445). `closing` is whether the
    /// window closes once the question is answered by a write or by Keep
    /// theirs — a close that asked Save first.
    fn ask(
        &mut self,
        question: Question,
        closing: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The save asked a question rather than writing: autosave waits for
        // the answer.
        self.saving.saver.ended(false);
        self.saving.writing = None;
        let (title, body, name) = match &question {
            Question::Changed => (
                Message::CompareChangedTitle,
                Message::CompareChangedBody,
                self.home_name(),
            ),
            Question::Exists(path) => (
                Message::CompareExistsTitle,
                Message::CompareExistsBody,
                file_name(path),
            ),
            Question::CleanedSince(name) => (
                Message::CompareCleanedSinceTitle,
                Message::CompareCleanedSinceBody,
                name.clone(),
            ),
        };
        self.saving.not_saved = Some(match &question {
            Question::Changed => t_args(
                Message::CompareNotSavedChanged,
                &args!("name" => name.clone()),
            ),
            Question::Exists(path) => {
                wording::refused_in(&wording::window, &clean::Refusal::Exists(path.clone()))
            }
            Question::CleanedSince(_) => t_args(body, &args!("name" => name.clone())),
        });
        if self.saving.question.is_some() {
            self.saving.held = Some(question);
            self.offer_save(cx);
            cx.notify();
            return;
        }
        // A close waiting for the save waits no longer, unless it is the
        // close that asked for this question.
        self.saving.closing = closing;
        let dialog = cx.new(|cx| {
            dialog::Choose::new(
                t(title),
                vec![
                    t_args(body, &args!("name" => name)),
                    t(Message::CompareChangedChoices),
                ],
                t(Message::CompareChangedOverwrite),
                t(Message::CompareChangedKeep),
                t(Message::CompareChangedCancel),
                // Enter is Cancel: Overwrite writes over somebody's text.
                dialog::Pick::Dismissed,
                window,
                cx,
            )
        });
        let answered = cx.subscribe_in(
            &dialog,
            window,
            move |view, _, pick: &dialog::Pick, window, cx| {
                view.saving.question = None;
                match pick {
                    dialog::Pick::First => {
                        let force = match &question {
                            Question::Exists(path) => save::Force::Replacing(path.clone()),
                            Question::Changed | Question::CleanedSince(_) => save::Force::Overwrite,
                        };
                        if view.saving.saver.ask() {
                            view.begin(Some(force), window, cx);
                        }
                    }
                    dialog::Pick::Second => {
                        let exists = match &question {
                            Question::Exists(path) => Some(path.clone()),
                            _ => None,
                        };
                        view.keep_theirs(exists, window, cx);
                    }
                    // Both as they are; the line says why nothing was
                    // saved, and Save asks again. A close that asked for
                    // this does not happen.
                    dialog::Pick::Dismissed => view.saving.closing = false,
                }
                view.focus_result(window, cx);
                view.offer_save(cx);
                cx.notify();
            },
        );
        self.saving.question = Some((dialog, answered));
        self.offer_save(cx);
        cx.notify();
    }

    /// "Keep theirs": the file's text — or the row's — in this window, the
    /// edits here let go, and autosave as before (D413). For a file that
    /// was already where a Save that cleans would go, that file is the
    /// result's home from now on. A close that asked for the question
    /// closes once their text is in.
    fn keep_theirs(
        &mut self,
        exists: Option<std::path::PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let from = match (&exists, &self.target) {
            (Some(path), _) | (None, Ok(Target::File(path))) => RewriteFrom::File(path.clone()),
            (None, Ok(Target::Item(queue, item))) => RewriteFrom::Item(Arc::clone(queue), *item),
            // A cleaned paste's row, in memory: its text, as it stands.
            (None, Ok(Target::Row)) => {
                let theirs = self.saving.link.as_ref().and_then(|link| (link.home)(cx));
                if let Some((CleanedTo::Text(text), _)) = theirs {
                    let encoding = self.saving.encoding;
                    self.took_theirs(None, text, encoding, Seen::Nothing, window, cx);
                }
                return;
            }
            _ => return,
        };
        let encoding = self.saving.encoding;
        cx.spawn_in(window, async move |view, cx| {
            let read = cx
                .background_executor()
                .spawn(async move {
                    match &from {
                        RewriteFrom::File(path) => file_text(path)
                            .map(|(text, encoding, stamp)| (text, encoding, Seen::File(stamp))),
                        RewriteFrom::Item(..) => rewritten_text(&from).map(|text| {
                            let seen = Seen::Item(save::digest_of(&text));
                            (text, encoding, seen)
                        }),
                    }
                })
                .await;
            view.update_in(cx, |view, window, cx| match read {
                Ok((text, encoding, seen)) => {
                    view.took_theirs(exists, text, encoding, seen, window, cx);
                }
                Err(_) => {
                    let name = view.home_name();
                    view.saving.closing = false;
                    view.saving.not_saved = Some(t_args(
                        Message::CompareNotSavedUnreadable,
                        &args!("name" => name),
                    ));
                    view.offer_save(cx);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Their text, read: in the pane, and the home it came from the one
    /// the next save goes to.
    fn took_theirs(
        &mut self,
        exists: Option<std::path::PathBuf>,
        text: String,
        encoding: Encoding,
        seen: Seen,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(path) = exists {
            self.target = Ok(Target::File(path));
        }
        self.saving.encoding = encoding;
        self.saving.seen = seen;
        self.saving.saved = Arc::from(text.as_str());
        self.saving.written = true;
        self.saving.not_saved = None;
        self.saving.saver.resume();
        self.result
            .update(cx, |result, cx| result.set_text(&text, window, cx));
        if self.saving.closing {
            crate::chrome::close_later(window, cx);
            return;
        }
        self.offer_save(cx);
        cx.notify();
    }

    /// Whether the window may close now (S3). With nothing unsaved, yes.
    /// While this window autosaves, it saves first and closes once that
    /// save has written; otherwise it asks — Save, Discard, Cancel. A save
    /// that could not write keeps the window open, the reason under the
    /// result, because closing would lose what it could not keep. With
    /// nowhere to save, edits are asked about too — Copy and close,
    /// Discard, Cancel (D446). A save under way with nothing typed since
    /// it began is waited for rather than asked about (D445).
    /// Whether closing this window now would lose nothing: what
    /// [`may_close`](Self::may_close) answers yes to without asking or
    /// saving — no edit unsaved, no save under way, no question standing.
    /// What a reopen to come forward asks (D596): Compare never loses an
    /// edit to one (D415, D440).
    /// Whether this window holds an edit a quit would lose (D788): unsaved,
    /// and not what [`Self::flush_at_quit`] writes — autosave off or
    /// stopped, a question standing, or no file or row it writes to at quit.
    /// What an update's restart waits for.
    pub fn holds_unkept_edits(&self, cx: &App) -> bool {
        let saving = &self.saving;
        if saving.discarded || !matches!(self.state, State::Ready) {
            return false;
        }
        if *self.current(cx) == *saving.saved {
            return false;
        }
        let flushed = saving.saver.autosaves()
            && !saving.saver.stopped()
            && saving.question.is_none()
            && matches!(
                (&self.target, saving.seen),
                (Ok(Target::File(_)), Seen::File(_)) | (Ok(Target::Item(..)), Seen::Item(_))
            );
        !flushed
    }

    fn loses_nothing(&self, cx: &App) -> bool {
        if self.saving.discarded || !matches!(self.state, State::Ready) {
            return true;
        }
        let dirty = *self.current(cx) != *self.saving.saved;
        !dirty && !self.saving.saver.running() && self.saving.question.is_none()
    }

    fn may_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.saving.discarded || !matches!(self.state, State::Ready) {
            return true;
        }
        let current = self.current(cx);
        let dirty = *current != *self.saving.saved;
        if self.target.is_err() {
            if !dirty {
                return true;
            }
            if self.saving.question.is_none() {
                self.ask_nowhere(window, cx);
            }
            return false;
        }
        if !dirty && !self.saving.saver.running() {
            return true;
        }
        if self.saving.question.is_some() {
            return false;
        }
        if self.saving.saver.running() && self.saving.writing.as_deref() == Some(&*current) {
            self.saving.closing = true;
            return false;
        }
        if self.saving.saver.autosaves() && !self.saving.saver.stopped() {
            self.saving.closing = true;
            if self.saving.saver.ask() {
                self.begin(None, window, cx);
            }
            return false;
        }
        self.ask_close(window, cx);
        false
    }

    /// Ask before closing with edits nothing saved: Save (what Enter
    /// answers), Discard, Cancel. A question that came while this one
    /// stood is asked once it is answered — after Save in place of a second
    /// write, which would only come back to the same question, and with
    /// the close kept; after Cancel as it is; after Discard not at all,
    /// the window gone (D445).
    fn ask_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let dialog = cx.new(|cx| {
            dialog::Choose::new(
                t(Message::CompareCloseTitle),
                vec![t(Message::CompareCloseBody)],
                t(Message::CompareCloseSave),
                t(Message::CompareCloseDiscard),
                t(Message::CompareCloseCancel),
                dialog::Pick::First,
                window,
                cx,
            )
        });
        let answered = cx.subscribe_in(
            &dialog,
            window,
            |view, _, pick: &dialog::Pick, window, cx| {
                view.saving.question = None;
                let held = view.saving.held.take();
                match (pick, held) {
                    (dialog::Pick::First, Some(held)) => view.ask(held, true, window, cx),
                    (dialog::Pick::First, None) => {
                        view.saving.closing = true;
                        if view.saving.saver.ask() {
                            view.begin(None, window, cx);
                        }
                    }
                    (dialog::Pick::Second, _) => {
                        view.saving.discarded = true;
                        crate::chrome::close_later(window, cx);
                        return;
                    }
                    (dialog::Pick::Dismissed, Some(held)) => view.ask(held, false, window, cx),
                    (dialog::Pick::Dismissed, None) => {}
                }
                view.focus_result(window, cx);
                view.offer_save(cx);
                cx.notify();
            },
        );
        self.saving.question = Some((dialog, answered));
        cx.notify();
    }

    /// Ask before closing with edits and nowhere to save them (D446):
    /// **Copy and close** — the pane's text on the clipboard, then the
    /// window closes; what Enter answers, because nothing is lost —
    /// Discard, or Cancel.
    fn ask_nowhere(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let reason = self.save_unavailable().unwrap_or_default();
        let dialog = cx.new(|cx| {
            dialog::Choose::new(
                t(Message::CompareCloseNowhereTitle),
                vec![t_args(
                    Message::CompareCloseNowhereBody,
                    &args!("reason" => reason),
                )],
                t(Message::CompareCloseCopy),
                t(Message::CompareCloseDiscard),
                t(Message::CompareCloseCancel),
                dialog::Pick::First,
                window,
                cx,
            )
        });
        let answered = cx.subscribe_in(
            &dialog,
            window,
            |view, _, pick: &dialog::Pick, window, cx| {
                view.saving.question = None;
                match pick {
                    dialog::Pick::First => {
                        // The person's own text: no catalogue touches it on
                        // the way to the clipboard.
                        let text = view.current(cx).to_string();
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
                        view.saving.discarded = true;
                        crate::chrome::close_later(window, cx);
                    }
                    dialog::Pick::Second => {
                        view.saving.discarded = true;
                        crate::chrome::close_later(window, cx);
                    }
                    dialog::Pick::Dismissed => {
                        view.focus_result(window, cx);
                        cx.notify();
                    }
                }
            },
        );
        self.saving.question = Some((dialog, answered));
        cx.notify();
    }

    /// Give the keyboard back to the result once a question is answered.
    fn focus_result(&self, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.state, State::Ready) {
            self.result
                .update(cx, |result, cx| result.focus(window, cx));
        }
    }

    /// Why Save does nothing now, or `None` when it does something.
    fn save_unavailable(&self) -> Option<String> {
        match &self.state {
            State::Reading => return Some(t(Message::CompareSaveReading)),
            State::Refused(_) => return Some(t(Message::CompareSaveRefused)),
            State::Ready => {}
        }
        match &self.target {
            Err(NoTarget::Original) => return Some(t(Message::CompareSaveNowhere)),
            Err(NoTarget::NoRow) => return Some(t(Message::CompareSaveRefused)),
            Ok(_) => {}
        }
        if self.saving.writing.is_some() {
            return Some(t(Message::CompareStatusSaving));
        }
        // Nothing has been written for the result yet: Save is a Clean of
        // the pane's text, edited or not (D411).
        if self.saving.written && !self.saving.dirty && self.saving.not_saved.is_none() {
            return Some(t(Message::CompareSaveUnsaved));
        }
        None
    }

    /// Hand the result's strip the window's Save, greyed with its reason
    /// when it would do nothing.
    fn offer_save(&self, cx: &mut Context<Self>) {
        let offer = Offer {
            action: Box::new(SaveCompare),
            context: CONTEXT,
            label: SharedString::from(t(Message::CompareSave)),
            unavailable: self.save_unavailable().map(SharedString::from),
        };
        self.result
            .update(cx, |result, cx| result.offer(Some(offer), cx));
    }

    /// The line under the result (S4): saving, not saved and why, unsaved
    /// changes, or when it was saved — and nothing for a result as it was
    /// opened.
    fn save_status(&self) -> Option<String> {
        if !matches!(self.state, State::Ready) || self.target.is_err() {
            return None;
        }
        if self.saving.writing.is_some() {
            return Some(t(Message::CompareStatusSaving));
        }
        if let Some(why) = &self.saving.not_saved {
            return Some(t_args(
                Message::CompareStatusNotSaved,
                &args!("reason" => why.clone()),
            ));
        }
        if self.saving.dirty {
            return Some(t(Message::CompareStatusUnsaved));
        }
        self.saving.saved_at.map(|at| {
            t_args(
                Message::CompareStatusSaved,
                &args!("time" => at.format("%H:%M").to_string()),
            )
        })
    }

    /// The banner's second line: where an edit is saved, and when (S3).
    fn where_saved(&self, cx: &App) -> Option<String> {
        if !matches!(self.state, State::Ready) {
            return None;
        }
        let place = match &self.target {
            Err(NoTarget::Original) => return Some(t(Message::CompareSaveNowhere)),
            Err(NoTarget::NoRow) => return None,
            Ok(Target::File(path)) => t_args(
                Message::CompareSaveToFile,
                &args!("name" => file_name(path)),
            ),
            Ok(Target::Item(..) | Target::Row) => t(Message::CompareSaveToRow),
            Ok(Target::Clean) => self.where_a_clean_goes(cx)?,
        };
        let when = if self.saving.saver.autosaves() {
            t(Message::CompareSaveWhenTyping)
        } else {
            t(Message::CompareSaveWhenPressed)
        };
        Some(format!("{place} {when}"))
    }

    /// Where a Save that cleans would write, by the plan the Retention page
    /// gives now — taken again when it starts, so a change made meanwhile
    /// applies, as it does to a clean (D279).
    fn where_a_clean_goes(&self, cx: &App) -> Option<String> {
        use crate::retention::{Plan, Written};
        let arrival = self.saving.arrival.as_ref()?;
        let plan = Cleaner::existing(cx)?.read(cx).plan_of(&arrival.intake, cx);
        Some(match plan {
            Plan::File(Written::Beside(path)) => t_args(
                Message::CompareSaveAsClean,
                &args!("name" => file_name(&path)),
            ),
            Plan::File(Written::Into { folder, name })
            | Plan::Loose {
                result: Written::Into { folder, name },
                ..
            } => {
                let name = name.unwrap_or_else(|| file_name(&folder));
                t_args(Message::CompareSaveAsClean, &args!("name" => name))
            }
            Plan::File(Written::Over { file, .. }) => t_args(
                Message::CompareSaveAsCleanInPlace,
                &args!("name" => file_name(&file)),
            ),
            Plan::File(Written::AsText) | Plan::Loose { .. } => t(Message::CompareSaveAsCleanRow),
            Plan::EachFileIn(_) => return None,
        })
    }
}

/// A path's last name, for a sentence — never the whole path.
fn file_name(path: &std::path::Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned())
}

/// What this window does, since two panes of text do not say — as it
/// was opened, so a line about following is there only while the
/// original follows.
/// The banner's lines: what the result pane is, and — for a rewrite whose
/// paragraphs did not all pass — how many kept their cleaned original. A
/// rewrite is never called better here: it is the most diverged candidate
/// that passed the checks, and that is all the banner says of it.
pub fn banner_lines(kind: MadeKind) -> Vec<String> {
    match kind {
        MadeKind::Cleaned => vec![t(Message::ComparePending)],
        // Every paragraph kept its cleaned original (D711): the result is
        // not a rewrite, and the banner does not call it one. Since D712 no
        // such result is written; this is a file an earlier build wrote,
        // its row read back from the journal as `partly`.
        MadeKind::Rewritten {
            kept: Some((kept, chunks)),
        } if kept > 0 && kept == chunks => vec![t(Message::CompareNotRewrittenBanner)],
        MadeKind::Rewritten { kept } => {
            let mut lines = vec![t(Message::CompareRewrittenBanner)];
            if let Some((kept, chunks)) = kept.filter(|(kept, _)| *kept > 0) {
                lines.push(t_args(
                    Message::CompareRewrittenKept,
                    &args!("kept" => kept, "chunks" => chunks),
                ));
            }
            lines
        }
    }
}

fn help(comparison: Comparison, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let mut lines = vec![Message::CompareHelpMarks, Message::CompareHelpRevert];
    match comparison.grain {
        Grain::Lines => {}
        Grain::Words => lines.push(Message::CompareHelpWords),
        Grain::Characters => lines.push(Message::CompareHelpCharacters),
    }
    if comparison.follow {
        lines.push(Message::CompareHelpFollows);
    }
    if comparison.sync_scroll {
        lines.push(Message::CompareHelpScrolls);
    }
    lines.extend([
        Message::CompareHelpToolbar,
        Message::CompareHelpSave,
        Message::CompareHelpSettings,
        if comparison.autosave {
            Message::CompareHelpClose
        } else {
            Message::CompareHelpCloseAsks
        },
    ]);
    v_flex()
        .w(px(300.0))
        .gap_1()
        .text_xs()
        .text_color(theme.muted_foreground)
        .children(
            lines
                .into_iter()
                .map(|line| div().child(SharedString::from(t(line)))),
        )
}

impl Focusable for CompareView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for CompareView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let ready = matches!(self.state, State::Ready);
        let comparison = self.comparison;

        let mut banner = banner_lines(self.kind);
        banner.extend(self.where_saved(cx));
        let status = self.save_status();
        let failed = self.saving.not_saved.is_some();

        let content = v_flex()
            .id("compare")
            .track_focus(&self.focus)
            .key_context(CONTEXT)
            // ⌘W is the close button's road: closing with unsaved edits
            // saves them or asks (S3).
            .on_action(cx.listener(|view, _: &CloseCompare, window, cx| {
                if view.may_close(window, cx) {
                    // Once the key's own dispatch has returned, through
                    // the platform's close (F23, D752).
                    crate::chrome::close_later(window, cx);
                }
            }))
            .on_action(cx.listener(|view, _: &SaveCompare, window, cx| {
                view.save_pressed(window, cx);
            }))
            // The line-number menu's items, from either pane's editor.
            .on_action(cx.listener(|view, put: &PutParagraphBack, window, cx| {
                view.revert(put.row, window, cx);
            }))
            .on_action(cx.listener(|view, copy: &CopyParagraph, _, cx| {
                view.copy_paragraph(copy.side, copy.row, cx);
            }))
            .relative()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            // The banner: what the result is, and that nothing here is
            // saved or written — and the one control that is the
            // window's rather than the editor's.
            .child(spot(
                || "compare-banner".to_owned(),
                h_flex()
                    .w_full()
                    .flex_shrink_0()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py_2()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(Icon::new(IconName::CircleInfo).small().color(muted))
                    .child(
                        v_flex()
                            .flex_1()
                            // The explanation takes what the controls
                            // leave and wraps in it (F27, D748). A flex
                            // item is never narrower than its content
                            // unless told so, and a line of text, unwrapped,
                            // is its content: without this the sentences
                            // kept their length and pushed Back to … past
                            // the window's right edge.
                            .min_w_0()
                            .debug_selector(|| BANNER_TEXT.into())
                            .text_xs()
                            .text_color(muted)
                            .children(banner.into_iter().enumerate().map(|(at, line)| {
                                spot(
                                    move || format!("compare-banner-line-{at}"),
                                    div().child(SharedString::from(line)),
                                )
                            })),
                    )
                    // The controls keep their width: gpui-component's
                    // button is never narrower than its label, and the
                    // explanation, which starts from nothing (`flex_1`),
                    // is what gives (D748).
                    .child(spot(
                        || "compare-reset".to_owned(),
                        Button::new("compare-reset")
                            .debug_selector(|| BANNER_RESET.into())
                            .small()
                            .outline()
                            .icon(IconName::RotateLeft)
                            .label(SharedString::from(t(match self.kind {
                                MadeKind::Cleaned => Message::CompareReset,
                                MadeKind::Rewritten { .. } => Message::CompareResetRewritten,
                            })))
                            .tip(SharedString::from(t(match self.kind {
                                MadeKind::Cleaned => Message::CompareResetTooltip,
                                MadeKind::Rewritten { .. } => Message::CompareResetRewrittenTooltip,
                            })))
                            // Offered once the result has moved away
                            // from the cleaned text — not from the
                            // original, which it differs from whenever
                            // cleaning found anything.
                            .disabled(!ready || !self.edited)
                            .on_click(cx.listener(|view, _: &ClickEvent, window, cx| {
                                view.reset(window, cx);
                            })),
                    ))
                    .child(spot(
                        || "compare-help".to_owned(),
                        Popover::new("compare-help")
                            .anchor(Anchor::TopRight)
                            .trigger(
                                Button::new("compare-help-trigger")
                                    .debug_selector(|| BANNER_HELP.into())
                                    .small()
                                    .ghost()
                                    .icon(IconName::CircleQuestion)
                                    .tip(SharedString::from(t(Message::CompareHelp))),
                            )
                            .content(move |_, _, cx| help(comparison, cx)),
                    )),
            ))
            .child(self.body(cx))
            .child(spot(
                || "compare-footer".to_owned(),
                h_flex()
                    .w_full()
                    .flex_shrink_0()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py_1p5()
                    .border_t_1()
                    .border_color(theme.border)
                    .text_xs()
                    .text_color(muted)
                    .child(Icon::new(IconName::CodeCompare).small().color(muted))
                    .child(spot(
                        || "compare-summary".to_owned(),
                        div().flex_none().debug_selector(|| SUMMARY.into()).child(
                            SharedString::from(if ready { self.summary() } else { String::new() }),
                        ),
                    ))
                    // Under the result: whether it is saved (S4).
                    .child(div().flex_1())
                    .children(status.map(|status| {
                        spot(
                            || "compare-status".to_owned(),
                            div()
                                // Why a save failed is a whole sentence: it
                                // wraps rather than run off the window's
                                // edge, and the count beside it keeps its
                                // words (D749).
                                .min_w_0()
                                .debug_selector(|| STATUS.into())
                                .when(failed, |line| line.text_color(theme.warning))
                                .child(SharedString::from(status)),
                        )
                    })),
            ))
            .children(self.saving.question.as_ref().map(|(question, _)| {
                deferred(question.clone()).with_priority(dialog::MODAL_PRIORITY)
            }));
        // Where the desktop draws no frame, the window's own title bar,
        // reading what the platform's title reads (D590).
        let name = if self.name.is_empty() {
            title::NAME_PENDING
        } else {
            &self.name
        };
        crate::chrome::framed(content, || Title::Compare { name }.text(), window)
    }
}

#[cfg(test)]
mod footage_tests;

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::path::PathBuf;

    use gpui::TestAppContext;
    use wipemark_intake::{Encoding, Format, Kind};

    use super::*;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(label: &str) -> Self {
            let directory = std::env::temp_dir()
                .join(format!("wipemark-compare-{label}-{}", std::process::id()));
            std::fs::create_dir_all(&directory).expect("scratch directory");
            Self(directory)
        }

        fn file(&self, name: &str, bytes: &[u8]) -> PathBuf {
            let path = self.0.join(name);
            std::fs::write(&path, bytes).expect("scratch file");
            path
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).ok();
        }
    }

    fn of(handed: Handed) -> Subject {
        Subject {
            intake: Some(wipemark_intake::of(&handed)),
            handed,
            made: Made::Cleaned,
        }
    }

    /// The three roads in — characters, bytes, a file — all end as the
    /// same text, decoded the way the queue's Clean decodes it.
    #[test]
    fn text_arrives_the_same_way_by_every_road() {
        let scratch = Scratch::new("roads");
        let path = scratch.file("note.txt", "one\ntwo\n".as_bytes());
        let utf16 = scratch.file("wide.txt", &[0xff, 0xfe, b'h', 0, b'i', 0, b'\n', 0]);

        let typed = of(Handed::Text("one\ntwo\n".to_owned())).read().unwrap();
        let bytes = of(Handed::Bytes {
            name: None,
            bytes: b"one\ntwo\n".to_vec(),
        })
        .read()
        .unwrap();
        let file = of(Handed::Path(path)).read().unwrap();
        assert_eq!(typed.text, "one\ntwo\n");
        assert_eq!(bytes.text, typed.text);
        assert_eq!(file.text, typed.text);
        assert_eq!(file.name, "note.txt", "a file is called by its name");

        // Decoded strictly, as the queue decodes it: the byte order mark is
        // the text's first character, and the result keeps it as the
        // queue's written file does.
        let wide = of(Handed::Path(utf16)).read().unwrap();
        assert_eq!(
            wide.text, "\u{FEFF}hi\n",
            "a UTF-16 file was not decoded as such"
        );
    }

    /// A path examined on the way in — the command line's road — reads
    /// the same as one the queue examined first.
    #[test]
    fn a_path_not_yet_examined_is_examined_on_the_way_in() {
        let scratch = Scratch::new("unexamined");
        let path = scratch.file("later.md", b"# Title\n");
        let loaded = Subject {
            handed: Handed::Path(path),
            intake: None,
            made: Made::Cleaned,
        }
        .read()
        .unwrap();
        assert_eq!(loaded.text, "# Title\n");
        assert_eq!(loaded.name, "later.md");
    }

    #[test]
    fn what_is_not_text_is_refused_by_name() {
        let scratch = Scratch::new("refusals");
        let png = scratch.file("p.png", b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR");
        assert_eq!(of(Handed::Path(png)).read(), Err(Refusal::NotText));

        let folder = scratch.0.clone();
        assert_eq!(of(Handed::Path(folder)).read(), Err(Refusal::NotText));

        let gone = Subject {
            handed: Handed::Path(scratch.0.join("nowhere.txt")),
            intake: None,
            made: Made::Cleaned,
        };
        assert!(
            matches!(gone.read(), Err(Refusal::Unreadable | Refusal::NotText)),
            "a path that leads nowhere was read"
        );

        let intake = Intake {
            kind: Kind::Text,
            format: Some(Format::PlainText),
            ..wipemark_intake::of_text("")
        };
        assert!(Subject::comparable(&intake));
        assert!(!Subject::comparable(&wipemark_intake::of(&Handed::Bytes {
            name: Some("p.png".to_owned()),
            bytes: b"\x89PNG\r\n\x1a\n".to_vec(),
        })));
    }

    /// The ceiling is checked before the read, on the size, so the file
    /// past it is never loaded to be refused.
    #[test]
    fn a_text_past_the_limit_is_refused_with_its_size() {
        let big = "x".repeat(TEXT_LIMIT as usize + 1);
        let refused = of(Handed::Text(big)).read();
        assert_eq!(
            refused,
            Err(Refusal::TooBig {
                size: TEXT_LIMIT + 1
            })
        );
        let sentence = Refusal::TooBig {
            size: TEXT_LIMIT + 1,
        }
        .sentence();
        assert!(
            sentence.contains(&drop::size_label(TEXT_LIMIT)),
            "the refusal did not name the limit: {sentence}"
        );
    }

    /// A span is answered one line at a time, in characters and not
    /// bytes, with the newline left out — and a span that was only a
    /// newline is not answered at all.
    #[test]
    fn finer_marks_never_reach_across_a_line() {
        let text = "ab\ncd\n";
        let ranges = per_line(text, &[1..4, 9..9]);
        assert_eq!(
            ranges,
            vec![
                lsp_types::Range::new(Position::new(0, 1), Position::new(0, 2)),
                lsp_types::Range::new(Position::new(1, 0), Position::new(1, 1)),
            ]
        );
        assert!(
            per_line(text, &[2..3, 5..6]).is_empty(),
            "a newline was painted"
        );
        assert!(per_line("", &[]).is_empty());

        // Columns count characters: the é is two bytes and one column.
        let ranges = per_line("éa", std::slice::from_ref(&(2..3)));
        assert_eq!(
            ranges,
            vec![lsp_types::Range::new(
                Position::new(0, 1),
                Position::new(0, 2)
            )]
        );

        // The last line has no newline to stop at.
        let ranges = per_line("x\nyz", std::slice::from_ref(&(2..4)));
        assert_eq!(
            ranges,
            vec![lsp_types::Range::new(
                Position::new(1, 0),
                Position::new(1, 2)
            )]
        );
    }

    /// A window on `text`, read and ready, the way `open` builds one —
    /// a `Root` first, for the reason `result::tests::window_with`
    /// gives.
    fn window_with<'a>(
        cx: &'a mut TestAppContext,
        text: &str,
        comparison: Comparison,
    ) -> (Entity<CompareView>, &'a mut gpui::VisualTestContext) {
        window_on(cx, of(Handed::Text(text.to_owned())), comparison)
    }

    /// A window on `subject`, read and ready — any road in, a file
    /// included.
    fn window_on(
        cx: &mut TestAppContext,
        subject: Subject,
        comparison: Comparison,
    ) -> (Entity<CompareView>, &mut gpui::VisualTestContext) {
        window_keyed(cx, subject, comparison, None, None)
    }

    /// [`window_on`], opened from row `key` with `link` back to it — or,
    /// with neither, as `--compare=` opens one.
    fn window_keyed(
        cx: &mut TestAppContext,
        subject: Subject,
        comparison: Comparison,
        key: Option<u64>,
        link: Option<Link>,
    ) -> (Entity<CompareView>, &mut gpui::VisualTestContext) {
        cx.update(gpui_component::init);
        let slot: Rc<std::cell::RefCell<Option<Entity<CompareView>>>> = Rc::default();
        let held = slot.clone();
        let (_, cx) = cx.add_window_view(move |window, cx| {
            let view =
                cx.new(|cx| CompareView::new(subject, comparison, key, link, None, window, cx));
            *held.borrow_mut() = Some(view.clone());
            Root::new(view, window, cx)
        });
        // The read, on the background executor, and the frame after.
        cx.run_until_parked();
        let view = slot.take().expect("the window builder ran");
        assert!(
            cx.update(|_, cx| matches!(view.read(cx).state, State::Ready)),
            "the text was not read"
        );
        (view, cx)
    }

    /// Let every timer in the window fire — the settle before a
    /// comparison, and the library's own before it asks a provider —
    /// and everything they started run.
    fn settle(cx: &gpui::VisualTestContext) {
        for _ in 0..3 {
            cx.executor().advance_clock(Duration::from_secs(1));
            cx.run_until_parked();
        }
    }

    /// A provider that only counts how often it is asked.
    struct Counting(Rc<Cell<u32>>);

    impl DocumentColorProvider for Counting {
        fn document_colors(
            &self,
            _: &Rope,
            _: &mut Window,
            _: &mut App,
        ) -> Task<anyhow::Result<Vec<ColorInformation>>> {
            self.0.set(self.0.get() + 1);
            Task::ready(Ok(Vec::new()))
        }
    }

    /// Each side's provider answers for its own side, over the two
    /// texts as they stand when it is asked: the original marks the
    /// word the result no longer has, the result the word the original
    /// never had, and neither marks the rest of the line.
    #[gpui::test]
    async fn the_finer_marks_are_answered_for_each_side(cx: &mut TestAppContext) {
        let (view, cx) = window_with(cx, "the cat sat\non the mat\n", Comparison::default());
        let (original, result) = cx.update(|_, cx| {
            let view = view.read(cx);
            (view.original.clone(), view.result.clone())
        });
        cx.update(|window, cx| {
            result.update(cx, |result, cx| {
                result.set_text("the dog sat\non the mat\n", window, cx)
            });
        });
        settle(cx);

        let (removed, added) = cx.update(|_, cx| {
            (
                original.read(cx).lsp().document_color_provider.clone(),
                result
                    .read(cx)
                    .state()
                    .read(cx)
                    .lsp()
                    .document_color_provider
                    .clone(),
            )
        });
        let removed = removed.expect("the original was given a provider");
        let added = added.expect("the result was given a provider");

        let cat = Position::new(0, 4)..Position::new(0, 7);
        let answered = cx
            .update(|window, cx| {
                removed.document_colors(&Rope::from("the cat sat\non the mat\n"), window, cx)
            })
            .await
            .expect("answered");
        assert_eq!(answered.len(), 1, "the original marked more than the word");
        assert_eq!(answered[0].range, lsp_types::Range::new(cat.start, cat.end));

        let answered = cx
            .update(|window, cx| {
                added.document_colors(&Rope::from("the dog sat\non the mat\n"), window, cx)
            })
            .await
            .expect("answered");
        assert_eq!(answered.len(), 1, "the result marked more than the word");
        assert_eq!(answered[0].range, lsp_types::Range::new(cat.start, cat.end));
        assert_eq!(answered[0].color.alpha, 1.0, "the tint is not opaque");
    }

    /// The road to the original's finer marks, and its economy. The
    /// library asks the original's provider only on an edit; after a
    /// comparison that could have moved the marks the window makes one
    /// of nothing, and after one that could not — no changed passage
    /// before or after — it does not. Without the empty edit in
    /// `repaint_original` the first count stays at nought and this
    /// goes red.
    #[gpui::test]
    fn the_original_is_asked_again_when_the_marks_move(cx: &mut TestAppContext) {
        let (view, cx) = window_with(cx, "the cat sat\n", Comparison::default());
        let (original, result) = cx.update(|_, cx| {
            let view = view.read(cx);
            (view.original.clone(), view.result.clone())
        });
        settle(cx);

        let asked = Rc::new(Cell::new(0u32));
        let counting: Rc<dyn DocumentColorProvider> = Rc::new(Counting(asked.clone()));
        cx.update(|_, cx| {
            original.update(cx, |original, _| {
                original.lsp_mut().document_color_provider = Some(counting);
            });
        });

        // A line put in: no passage changed, nothing finer to move.
        cx.update(|window, cx| {
            result.update(cx, |result, cx| {
                result.set_text("the cat sat\nand purred\n", window, cx)
            });
        });
        settle(cx);
        assert_eq!(asked.get(), 0, "the original was asked for nothing new");

        // A word changed: the original's marks could have moved.
        cx.update(|window, cx| {
            result.update(cx, |result, cx| {
                result.set_text("the dog sat\nand purred\n", window, cx)
            });
        });
        settle(cx);
        assert_eq!(asked.get(), 1, "the original was not asked again");
        assert_eq!(
            cx.update(|_, cx| original.read(cx).value()).as_ref(),
            "the cat sat\n",
            "the empty edit was not empty"
        );
    }

    /// D797 (F35): the library keeps a mark within a line in the colour it
    /// was answered in, so a theme that moves the tone puts the finer
    /// question to both sides again — and a theme update that moves no
    /// tone puts it to neither. Without the window's watch on the theme
    /// both counts stay at nought, and a window open across a switch to
    /// Dark goes on painting the light theme's marks.
    #[gpui::test]
    fn a_theme_switch_puts_the_finer_question_to_both_sides_again(cx: &mut TestAppContext) {
        let (view, cx) = window_with(cx, "the cat sat\n", Comparison::default());
        let (original, result) = cx.update(|_, cx| {
            let view = view.read(cx);
            (view.original.clone(), view.result.clone())
        });
        cx.update(|window, cx| {
            result.update(cx, |result, cx| {
                result.set_text("the dog sat\n", window, cx)
            });
        });
        settle(cx);

        let (left, right) = (Rc::new(Cell::new(0u32)), Rc::new(Cell::new(0u32)));
        cx.update(|_, cx| {
            let counting: Rc<dyn DocumentColorProvider> = Rc::new(Counting(left.clone()));
            original.update(cx, |original, _| {
                original.lsp_mut().document_color_provider = Some(counting);
            });
            let counting: Rc<dyn DocumentColorProvider> = Rc::new(Counting(right.clone()));
            result.read(cx).state().clone().update(cx, |state, _| {
                state.lsp_mut().document_color_provider = Some(counting);
            });
        });

        // The theme the window opened in, put again: no tone moved.
        cx.update(|window, cx| Theme::change(gpui_component::ThemeMode::Light, Some(window), cx));
        settle(cx);
        assert_eq!(
            (left.get(), right.get()),
            (0, 0),
            "a theme update that moved no tone asked again"
        );

        cx.update(|window, cx| Theme::change(gpui_component::ThemeMode::Dark, Some(window), cx));
        settle(cx);
        assert!(left.get() >= 1, "the original kept the light theme's marks");
        assert!(right.get() >= 1, "the result kept the light theme's marks");
    }

    /// WCAG 2.x relative luminance of an opaque sRGB colour.
    fn luminance(colour: Rgba) -> f32 {
        let linear = |channel: f32| {
            if channel <= 0.04045 {
                channel / 12.92
            } else {
                ((channel + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(colour.r) + 0.7152 * linear(colour.g) + 0.0722 * linear(colour.b)
    }

    /// WCAG 2.x contrast ratio, 1 to 21.
    fn contrast(one: Rgba, other: Rgba) -> f32 {
        let (one, other) = (luminance(one), luminance(other));
        (one.max(other) + 0.05) / (one.min(other) + 0.05)
    }

    /// `top` over an opaque `under`, blended as the window blends it: in
    /// the sRGB values themselves, GPUI drawing into a BGRA8Unorm surface.
    fn over(top: Hsla, under: Rgba) -> Rgba {
        let top: Rgba = top.into();
        let mix = |a: f32, b: f32| a * top.a + b * (1.0 - top.a);
        Rgba {
            r: mix(top.r, under.r),
            g: mix(top.g, under.g),
            b: mix(top.b, under.b),
            a: 1.0,
        }
    }

    /// A mark within a line as the library paints it: the provider's
    /// colour, through the `Rgba` the library makes of it.
    fn mark_of(side: Side, theme: &Theme) -> Rgba {
        let colour = tone(side, theme);
        Rgba {
            r: colour.red,
            g: colour.green,
            b: colour.blue,
            a: colour.alpha,
        }
    }

    /// The text the library paints over a mark — black over a colour of
    /// HSL lightness 0.5 or more, white under it (gpui-component
    /// `split_runs_by_bg_segments`, `input/base/element.rs:3953`).
    fn text_over(mark: Rgba) -> Rgba {
        let lightness = Hsla::from(mark).l;
        if lightness >= 0.5 {
            gpui::black().into()
        } else {
            gpui::white().into()
        }
    }

    /// What the panes are painted on: the highlight theme's editor
    /// background, or the field's, as the library's editor style takes it
    /// — in the dark theme a translucent one, over the window's own.
    fn editor_ground(theme: &Theme) -> Rgba {
        let editor = theme
            .highlight_theme
            .style
            .editor_background
            .unwrap_or_else(|| theme.input_background());
        over(editor, theme.background.into())
    }

    /// The theme `mode` puts on screen, as the application has it.
    fn theme_in(mode: gpui_component::ThemeMode, cx: &TestAppContext) -> Theme {
        cx.update(|cx| {
            gpui_component::init(cx);
            crate::theme::keep_the_editors_ground(cx);
            Theme::change(mode, None, cx);
            cx.theme().clone()
        })
    }

    /// D798 (F35): in the dark theme a mark within a line carries its text
    /// at WCAG AA (4.5:1, SC 1.4.3), stands out from the editor's ground
    /// at 3:1 (SC 1.4.11), and from the tint of the line it is painted on
    /// at 2.5:1 — every colour read from the theme the window paints with,
    /// the text the one the library picks. Not 3:1 from the line: with
    /// light text that cannot be had on the result's side (4.5:1 for the
    /// text caps the mark's luminance at 0.183, 3:1 off a green line needs
    /// 0.186). The old dark tone, `s 0.55, l 0.30`, had the original's
    /// mark at 1.4:1 from its line and 1.8:1 from the ground, and this was
    /// red.
    #[gpui::test]
    fn the_dark_word_marks_meet_wcag_contrast(cx: &TestAppContext) {
        let theme = theme_in(gpui_component::ThemeMode::Dark, cx);
        assert!(theme.is_dark());
        let ground = editor_ground(&theme);
        for side in [Side::Original, Side::Result] {
            let mark = mark_of(side, &theme);
            let text = text_over(mark);
            let line = over(line_tint(side, &theme), ground);
            let (reads, from_line, from_ground) = (
                contrast(text, mark),
                contrast(mark, line),
                contrast(mark, ground),
            );
            eprintln!(
                "dark {side:?}: text on mark {reads:.2}, mark on its line {from_line:.2}, \
                 mark on the ground {from_ground:.2}"
            );
            assert!(reads >= 4.5, "{side:?}: text on its mark at {reads:.2}:1");
            assert!(
                from_line >= 2.5,
                "{side:?}: mark on its line at {from_line:.2}:1"
            );
            assert!(
                from_ground >= 3.0,
                "{side:?}: mark on the ground at {from_ground:.2}:1"
            );
        }
    }

    /// D799 (F35): the light theme's marks are what they were — the side's
    /// hue at saturation 0.55 and lightness 0.80, black text on them — and
    /// their text still reads at AA.
    #[gpui::test]
    fn the_light_word_marks_are_as_they_were(cx: &TestAppContext) {
        let theme = theme_in(gpui_component::ThemeMode::Light, cx);
        assert!(!theme.is_dark());
        let ground = editor_ground(&theme);
        for side in [Side::Original, Side::Result] {
            let base = match side {
                Side::Original => theme.danger,
                Side::Result => theme.success,
            };
            let was: Rgba = Hsla {
                h: base.h,
                s: 0.55,
                l: 0.80,
                a: 1.0,
            }
            .into();
            let mark = mark_of(side, &theme);
            assert_eq!(mark, was, "{side:?}: the light theme's mark moved");
            let text = text_over(mark);
            assert_eq!(
                text,
                gpui::black().into(),
                "{side:?}: the light text changed"
            );
            let line = over(line_tint(side, &theme), ground);
            eprintln!(
                "light {side:?}: text on mark {:.2}, mark on its line {:.2}, \
                 mark on the ground {:.2}",
                contrast(text, mark),
                contrast(mark, line),
                contrast(mark, ground),
            );
            assert!(
                contrast(text, mark) >= 4.5,
                "{side:?}: light text on its mark"
            );
        }
    }

    /// The two sides are read across, line against line: the first
    /// line of the original sits level with the first line of the
    /// result. The blank strip over the original is what does it —
    /// take it out and the original starts a toolbar higher, and this
    /// goes red.
    #[gpui::test]
    fn the_first_lines_sit_level(cx: &mut TestAppContext) {
        let (view, cx) = window_with(cx, "one\ntwo\n", Comparison::default());
        settle(cx);
        let (left, right) = cx.update(|_, cx| {
            let view = view.read(cx);
            (
                view.original.read(cx).row_bounds(0),
                view.result.read(cx).state().read(cx).row_bounds(0),
            )
        });
        let left = left.expect("the original was painted");
        let right = right.expect("the result was painted");
        assert_eq!(
            left.origin.y, right.origin.y,
            "the original's first line is not level with the result's"
        );
    }

    /// A comparison puts the line marks on both sides — the library's
    /// line-decoration collection, one per editor, with a provider in
    /// it — and the window holds the original's, so the next comparison
    /// replaces what it is asked rather than stacking a second one. Take
    /// out either `create_line_decorations_collection` and this goes red.
    #[gpui::test]
    fn a_comparison_puts_line_marks_on_both_sides(cx: &mut TestAppContext) {
        let (view, cx) = window_with(cx, "one\ntwo\n", Comparison::default());
        cx.update(|window, cx| {
            let result = view.read(cx).result.clone();
            result.update(cx, |result, cx| result.set_text("one\n2\n", window, cx));
        });
        settle(cx);
        cx.update(|_, cx| {
            let view = view.read(cx);
            assert!(
                view.original_marks
                    .as_ref()
                    .is_some_and(|marks| marks.has_provider(cx)),
                "the original has no line marks"
            );
            assert!(
                view.result.read(cx).is_decorated(cx),
                "the result has no line marks"
            );
            assert_eq!(view.diff.removed_rows(), vec![1]);
            assert_eq!(view.diff.added_rows(), vec![1]);
        });
    }

    /// Lines only: no provider is put on either side, so the library
    /// has nothing to ask and nothing to paint.
    #[gpui::test]
    fn lines_alone_put_no_provider_on_either_side(cx: &mut TestAppContext) {
        let comparison = Comparison {
            grain: Grain::Lines,
            ..Comparison::default()
        };
        let (view, cx) = window_with(cx, "a\n", comparison);
        cx.update(|_, cx| {
            let view = view.read(cx);
            assert!(view
                .original
                .read(cx)
                .lsp()
                .document_color_provider
                .is_none());
            assert!(view
                .result
                .read(cx)
                .state()
                .read(cx)
                .lsp()
                .document_color_provider
                .is_none());
        });
    }

    // -- the result is the cleaned text ---------------------------------

    /// What each pane holds, as it stands.
    fn panes_of(view: &Entity<CompareView>, cx: &mut gpui::VisualTestContext) -> (String, String) {
        cx.update(|_, cx| {
            let view = view.read(cx);
            (
                view.original.read(cx).value().to_string(),
                view.result.read(cx).text(cx).to_string(),
            )
        })
    }

    const MARKED: &str = "# Notes\n\nA zero\u{200B}width space.\n";

    /// Opened on a text with a zero-width space, the original keeps it
    /// and the result is what Layer A makes of it — the space gone, the
    /// line marked, and Reset not yet offered because nothing has been
    /// edited. Put the copy of the original back into `loaded` and this
    /// goes red. A text with nothing to clean still opens on itself.
    #[gpui::test]
    fn the_result_is_the_cleaned_text_and_the_original_is_not(cx: &mut TestAppContext) {
        let (view, cx) = window_with(cx, MARKED, Comparison::default());
        settle(cx);
        let (original, result) = panes_of(&view, cx);
        assert_eq!(original, MARKED, "the original is not what arrived");
        assert!(original.contains('\u{200B}'));
        assert!(
            !result.contains('\u{200B}'),
            "the result still carries the zero-width space: {result:?}"
        );
        assert_eq!(
            result,
            wipemark_core::clean(MARKED, &Options::default()).text,
            "the result is not Layer A at its defaults"
        );
        cx.update(|_, cx| {
            let view = view.read(cx);
            assert!(!view.diff.is_same(), "the cleaned line was not marked");
            assert_eq!(view.diff.removed(), 1);
            assert_eq!(view.diff.added(), 1);
            assert!(!view.edited, "Reset is offered on an untouched result");
        });
    }

    /// Nothing to clean: the result is the original, line for line, and
    /// the summary says so.
    #[gpui::test]
    fn a_text_with_nothing_to_clean_opens_on_itself(cx: &mut TestAppContext) {
        let plain = "# Notes\n\nNothing hidden here.\n";
        let (view, cx) = window_with(cx, plain, Comparison::default());
        settle(cx);
        let (original, result) = panes_of(&view, cx);
        assert_eq!(original, plain);
        assert_eq!(result, plain);
        let summary = cx.update(|_, cx| view.read(cx).summary());
        assert_eq!(summary, t(Message::CompareSame));
    }

    /// Reset throws the edits away and lands on the cleaned text — not
    /// on the original, which still has the zero-width space. Point
    /// `reset` back at the original and this goes red.
    #[gpui::test]
    fn reset_returns_to_the_cleaned_text_not_the_original(cx: &mut TestAppContext) {
        let (view, cx) = window_with(cx, MARKED, Comparison::default());
        settle(cx);
        let result = cx.update(|_, cx| view.read(cx).result.clone());
        cx.update(|window, cx| {
            result.update(cx, |result, cx| result.set_text("edited\n", window, cx));
        });
        settle(cx);
        assert!(
            cx.update(|_, cx| view.read(cx).edited),
            "an edit did not offer Reset"
        );

        cx.update(|window, cx| view.update(cx, |view, cx| view.reset(window, cx)));
        settle(cx);
        let (original, result) = panes_of(&view, cx);
        assert_eq!(
            result,
            wipemark_core::clean(MARKED, &Options::default()).text,
            "Reset did not return to the cleaned text"
        );
        assert!(
            !result.contains('\u{200B}'),
            "Reset returned to the original"
        );
        assert_eq!(original, MARKED, "Reset touched the original");
        assert!(
            !cx.update(|_, cx| view.read(cx).edited),
            "Reset is still offered after it ran"
        );
    }

    /// R5: a rewritten row's window opens on the rewrite as it was
    /// delivered — `the_result_is_what_the_queue_writes`'s twin — says how
    /// many paragraphs kept their original, and Reset returns to the
    /// rewrite, not to a clean of the original.
    #[gpui::test]
    fn reset_returns_to_the_rewrite_not_the_clean(cx: &mut TestAppContext) {
        let scratch = Scratch::new("rewritten");
        let rewrite = "# Notes\n\nA rewritten line, as it was delivered.\n";
        let delivered = scratch.file("notes.rewritten.md", rewrite.as_bytes());
        let subject = Subject {
            handed: Handed::Text(MARKED.to_owned()),
            intake: None,
            made: Made::Rewritten {
                from: RewriteFrom::File(delivered),
                kept: Some((1, 3)),
            },
        };
        let (view, cx) = window_on(cx, subject, Comparison::default());
        settle(cx);
        let (original, result) = panes_of(&view, cx);
        assert_eq!(original, MARKED);
        assert_eq!(result, rewrite, "the pane is not the delivered rewrite");
        let kind = cx.update(|_, cx| view.read(cx).kind);
        let lines = banner_lines(kind);
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert!(
            lines[1].contains('1') && lines[1].contains('3'),
            "{lines:?}"
        );

        let editor = cx.update(|_, cx| view.read(cx).result.clone());
        cx.update(|window, cx| {
            editor.update(cx, |editor, cx| editor.set_text("edited\n", window, cx));
        });
        settle(cx);
        cx.update(|window, cx| view.update(cx, |view, cx| view.reset(window, cx)));
        settle(cx);
        let (_, result) = panes_of(&view, cx);
        assert_eq!(result, rewrite, "Reset did not return to the rewrite");
        assert_ne!(
            result,
            wipemark_core::clean(MARKED, &Options::default()).text,
            "Reset returned to the clean"
        );
    }

    /// The rewrite video's pair (`fixtures/compare/team-update/`): the
    /// demo's team update as `media/screenshots/make-demo.sh` writes it,
    /// and Gemma 4 12B's rewrite of it from October, transcribed from the
    /// README's still. What the window counted then is the claim: every
    /// paragraph one changed line, paired with the original's line for line
    /// and marked by word, the heading and the blank lines the same, and the
    /// footer "7 lines added, 7 lines removed". A paragraph split or joined
    /// in the transcription, a lost blank line or a changed heading goes
    /// red here; the words themselves are checked against the still.
    #[gpui::test]
    fn the_team_update_rewrite_is_what_the_october_window_counted(cx: &mut TestAppContext) {
        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/compare/team-update");
        let original = std::fs::read_to_string(fixture.join("original.md")).expect("original");
        let rewritten = std::fs::read_to_string(fixture.join("rewritten.md")).expect("rewrite");
        // make-demo.sh's bytes: a zero-width space ends the first paragraph
        // and a soft hyphen is inside "understand".
        assert_eq!(original.len(), 1348);
        let hidden: Vec<(usize, char)> = original
            .char_indices()
            .filter(|(_, c)| !c.is_ascii())
            .collect();
        assert_eq!(hidden, [(245, '\u{200B}'), (1132, '\u{AD}')]);
        assert!(
            rewritten.is_ascii(),
            "the rewrite carries a hidden character"
        );
        assert_eq!(original.lines().count(), 15);
        assert_eq!(rewritten.lines().count(), 15);
        assert!(original.ends_with(".\n") && rewritten.ends_with(".\n"));

        let diff = Diff::of(&original, &rewritten);
        let paragraphs: Vec<usize> = (1..=7).map(|n| 2 * n).collect();
        let hunks: Vec<(Range<usize>, Range<usize>)> = diff
            .hunks()
            .iter()
            .map(|hunk| (hunk.removed.clone(), hunk.added.clone()))
            .collect();
        assert_eq!(
            hunks,
            paragraphs
                .iter()
                .map(|&row| (row..row + 1, row..row + 1))
                .collect::<Vec<_>>(),
            "not seven paragraphs, each one line against one"
        );
        let level: Vec<(usize, usize)> = paragraphs.iter().map(|&row| (row, row)).collect();
        assert_eq!(
            diff.pairs(),
            level,
            "a paragraph is not paired with its own"
        );
        assert_eq!(diff.alike(), level, "a paragraph is not marked by word");
        assert_eq!((diff.added(), diff.removed()), (7, 7));
        let english = wipemark_i18n::Localizer::for_languages(
            &["en-US".parse().expect("a tag")],
            wipemark_i18n::Rendering::PlainText,
        );
        assert_eq!(
            english.format_args(
                Message::CompareChanged,
                &args!("added" => diff.added(), "removed" => diff.removed())
            ),
            "7 lines added, 7 lines removed"
        );

        // The window, opened on the two files as a row's Compare opens a
        // rewrite, counts the same.
        let scratch = Scratch::new("team-update");
        let handed = scratch.file("team-update.md", original.as_bytes());
        let delivered = scratch.file("team-update.rewritten.md", rewritten.as_bytes());
        let subject = Subject {
            intake: Some(wipemark_intake::of(&Handed::Path(handed.clone()))),
            handed: Handed::Path(handed),
            made: Made::Rewritten {
                from: RewriteFrom::File(delivered),
                kept: None,
            },
        };
        let (view, cx) = window_on(cx, subject, Comparison::default());
        settle(cx);
        assert_eq!(panes_of(&view, cx), (original, rewritten));
        let summary = cx.update(|_, cx| view.read(cx).summary());
        assert_eq!(
            summary,
            t_args(
                Message::CompareChanged,
                &args!("added" => 7, "removed" => 7)
            )
        );
    }

    /// Compare refuses what the queue's Clean refuses, in the sentence the
    /// queue's row shows for the same file (D282): a file that is not
    /// valid UTF-8 past its head, and one in an eight-bit encoding intake
    /// does not name — where the lenient decode used to open both with
    /// replacement characters the queue would never write.
    #[gpui::test]
    fn what_the_queue_will_not_decode_is_refused_in_its_words(cx: &mut TestAppContext) {
        use wipemark_intake::Encoding;

        use crate::clean::{clean_one, Verdict};
        use crate::drop::Arrival;
        use crate::retention::{self, Homes, Retention, Source};

        cx.update(gpui_component::init);
        let scratch = Scratch::new("strict");
        let homes = Homes {
            results: scratch.0.join("results"),
            kept: scratch.0.join("kept"),
        };
        let mut invalid = MARKED.as_bytes().to_vec();
        invalid.extend_from_slice(&[b'a'; wipemark_intake::HEAD]);
        invalid.extend_from_slice(b"\xff\xfe tail\n");
        let latin1 = b"Caf\xe9 au lait, cr\xe8me br\xfbl\xe9e.\n".to_vec();
        for (name, bytes, encoding) in [
            ("invalid.md", invalid, Encoding::Utf8),
            ("latin1.txt", latin1, Encoding::Other),
        ] {
            let source = scratch.file(name, &bytes);
            let handed = Handed::Path(source.clone());
            let arrival = Arrival {
                intake: wipemark_intake::of(&handed),
                handed,
            };
            assert_eq!(arrival.intake.encoding, Some(encoding), "{name}");
            let plan = retention::plan(&Source::of(&arrival.intake), &Retention::default(), &homes);
            let outcome = clean_one(&arrival, &plan, 1, "1", chrono::Utc::now());
            assert!(
                matches!(outcome.verdict, Verdict::NotCleaned(_)),
                "{name}: {:?}",
                outcome.verdict
            );
            let row_says = wording::said_in(&wording::window, &outcome);

            let slot: Rc<std::cell::RefCell<Option<Entity<CompareView>>>> = Rc::default();
            let held = slot.clone();
            let subject = of(Handed::Path(source));
            let (_, window) = cx.add_window_view(move |window, cx| {
                let view = cx.new(|cx| {
                    CompareView::new(subject, Comparison::default(), None, None, None, window, cx)
                });
                *held.borrow_mut() = Some(view.clone());
                Root::new(view, window, cx)
            });
            window.run_until_parked();
            let view = slot.take().expect("the window builder ran");
            let shown = window.update(|_, cx| match &view.read(cx).state {
                State::Refused(refusal) => refusal.sentence(),
                _ => panic!("{name}: opened what the queue will not decode"),
            });
            assert_eq!(shown, row_says, "{name}");
        }
    }

    /// Layer A is deterministic, so the window's result is the text the
    /// queue's Clean writes beside the same file — the file cleaned
    /// through `clean::clean_one` under the default plan, then opened
    /// here by its path, in UTF-8 and in UTF-16LE with its mark.
    #[gpui::test]
    fn the_result_is_what_the_queue_writes(cx: &mut TestAppContext) {
        use wipemark_intake::Encoding;

        use crate::clean::{clean_one, Verdict};
        use crate::drop::Arrival;
        use crate::retention::{self, Homes, Plan, Retention, Source, Written};

        let scratch = Scratch::new("queue-writes");
        let homes = Homes {
            results: scratch.0.join("results"),
            kept: scratch.0.join("kept"),
        };
        let mut sources = Vec::new();
        for (name, encoding) in [("utf8.md", Encoding::Utf8), ("utf16.md", Encoding::Utf16Le)] {
            let text = match encoding {
                Encoding::Utf8 => MARKED.to_owned(),
                _ => format!("\u{FEFF}{MARKED}"),
            };
            let source = scratch.file(name, &wipemark_intake::text::encode(&text, encoding));
            let handed = Handed::Path(source.clone());
            let arrival = Arrival {
                intake: wipemark_intake::of(&handed),
                handed,
            };
            let plan = retention::plan(&Source::of(&arrival.intake), &Retention::default(), &homes);
            assert!(
                matches!(&plan, Plan::File(Written::Beside(_))),
                "the default plan is not beside the file: {plan:?}"
            );
            let outcome = clean_one(&arrival, &plan, 1, "1", chrono::Utc::now());
            assert!(
                matches!(outcome.verdict, Verdict::Cleaned),
                "{name}: {:?}",
                outcome.verdict
            );
            let written = outcome.written.expect("the queue wrote a result");
            let bytes = std::fs::read(&written).expect("the written result");
            let encoding = arrival.intake.encoding.expect("an encoding");
            let queue_wrote = wipemark_intake::text::decode(&bytes, encoding).expect("decodes");
            sources.push((source, queue_wrote));
        }

        for (source, queue_wrote) in sources {
            let (view, window) = window_on(cx, of(Handed::Path(source)), Comparison::default());
            settle(window);
            let (original, result) = panes_of(&view, window);
            assert!(original.contains('\u{200B}'));
            assert!(!result.contains('\u{200B}'));
            assert_eq!(
                result, queue_wrote,
                "the window shows a result the queue did not write"
            );
        }
    }

    /// Press the left button at `from`, drag to `to` and let go — a
    /// person's drag, through the window's own mouse events.
    fn drag(cx: &mut gpui::VisualTestContext, from: gpui::Point<Pixels>, to: gpui::Point<Pixels>) {
        use gpui::{Modifiers, MouseButton};
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
    }

    /// Two points across the middle of row 0 of the original's text, from
    /// where its text starts: a sixth and three fifths of the row's width
    /// on. The row spans the gutter too, on whichever side the gutter is,
    /// so a point measured off the row's own left could land in a gutter
    /// on the right (E7-10, D466); measured off the text, both stay in it.
    fn across_the_original(
        view: &Entity<CompareView>,
        cx: &mut gpui::VisualTestContext,
    ) -> (gpui::Point<Pixels>, gpui::Point<Pixels>) {
        let row = cx.update(|_, cx| {
            view.read(cx)
                .original
                .read(cx)
                .row_bounds(0)
                .expect("the original painted its first row")
        });
        let text = text_left(view, Side::Original, cx);
        let y = row.origin.y + row.size.height / 2.0;
        (
            gpui::point(text + row.size.width / 6.0, y),
            gpui::point(text + row.size.width * 0.6, y),
        )
    }

    /// The original is read with the mouse as well as shown: a drag
    /// across a line selects some of it and puts the keyboard there, so
    /// it can be copied and searched. Built `.disabled(true)` — which in
    /// this library swallows every mouse-down over the field — the
    /// selection stays empty and this goes red.
    #[gpui::test]
    fn the_original_selects_with_the_mouse(cx: &mut TestAppContext) {
        let line = "word ".repeat(80);
        let (view, cx) = window_with(cx, &format!("{line}\n{line}\n"), Comparison::default());
        settle(cx);
        let (from, to) = across_the_original(&view, cx);
        drag(cx, from, to);

        let (selected, focused) = cx.update(|window, cx| {
            let original = view.read(cx).original.read(cx);
            (
                original.selected_range(),
                original.focus_handle(cx).is_focused(window),
            )
        });
        assert!(
            !selected.is_empty(),
            "a drag across the original selected nothing: {selected:?}"
        );
        assert!(focused, "a click on the original did not focus it");
    }

    /// And it is still the original: with the keyboard in it, nothing a
    /// person types, deletes, pastes, cuts or undoes changes a byte of
    /// it. The focus is asserted first, so the keystrokes cannot have
    /// gone somewhere else and passed for refused.
    #[gpui::test]
    fn typing_into_the_original_changes_nothing(cx: &mut TestAppContext) {
        let text = format!("{}\n", "word ".repeat(80));
        let (view, cx) = window_with(cx, &text, Comparison::default());
        settle(cx);
        let (from, to) = across_the_original(&view, cx);
        drag(cx, from, to);
        assert!(
            cx.update(|window, cx| view
                .read(cx)
                .original
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)),
            "the original never took the keyboard; the keystrokes would prove nothing"
        );

        cx.write_to_clipboard(gpui::ClipboardItem::new_string("pasted".to_owned()));
        cx.simulate_input("x");
        cx.simulate_keystrokes("backspace delete enter tab");
        cx.dispatch_action(gpui_component::input::Paste);
        cx.dispatch_action(gpui_component::input::Cut);
        cx.dispatch_action(gpui_component::input::Undo);
        cx.run_until_parked();

        let original = cx.update(|_, cx| view.read(cx).original.read(cx).value().to_string());
        assert_eq!(original, text, "a keystroke changed the original");
    }

    // -- where the gutters sit (E7-10) ----------------------------------

    /// What each choice asks of each pane. Facing the middle: the
    /// original's gutter on its right and its bar on its left, the
    /// result's as before, and on both the marker before the numbers from
    /// the text outward — so the numbers stand at the divider (D461,
    /// D463). Both on the left: the library's defaults on both, sides and
    /// order alike (D464). The order has no public geometry to measure —
    /// the library keeps a marker's x to itself — so this is its gate;
    /// put `LIBRARY_ORDER` in the middle's result and it goes red.
    #[test]
    fn each_choice_lays_out_both_panes() {
        let numbers_at_the_divider = |order: [GutterColumn; 3]| {
            let at = |column| order.iter().position(|c| *c == column);
            at(GutterColumn::Icons) < at(GutterColumn::LineNumbers)
                && order.last() == Some(&GutterColumn::LineNumbers)
        };
        let original = Gutters::Middle.layout(Side::Original);
        let result = Gutters::Middle.layout(Side::Result);
        assert_eq!(original.gutter, Edge::Right);
        assert!(original.scroll_bar.is_left());
        assert_eq!(result.gutter, Edge::Left);
        assert!(!result.scroll_bar.is_left());
        assert!(
            numbers_at_the_divider(original.order),
            "{:?}",
            original.order
        );
        assert!(numbers_at_the_divider(result.order), "{:?}", result.order);

        for side in [Side::Original, Side::Result] {
            assert_eq!(
                Gutters::Left.layout(side),
                Layout {
                    gutter: Edge::Left,
                    scroll_bar: ScrollbarPlacement::default(),
                    order: LIBRARY_ORDER,
                },
                "both on the left is not the library's own layout on {side:?}"
            );
        }
        assert_eq!(Gutters::default(), Gutters::Middle);
        for gutters in Gutters::ALL {
            assert_eq!(Gutters::parse(gutters.id()), Some(gutters));
        }
    }

    /// `side`'s input bounds as last painted: the editor inside its
    /// padding, gutter included.
    fn pane_of(
        view: &Entity<CompareView>,
        side: Side,
        cx: &mut gpui::VisualTestContext,
    ) -> Bounds<Pixels> {
        cx.update(|_, cx| view.read(cx).editor(side, cx).read(cx).input_bounds())
    }

    /// Where `side`'s text starts: the left of row 0's first character,
    /// in the window — the library's `range_to_bounds`, which places a
    /// range where the text is painted, past whatever gutter is before it.
    fn text_left(
        view: &Entity<CompareView>,
        side: Side,
        cx: &mut gpui::VisualTestContext,
    ) -> Pixels {
        cx.update(|_, cx| {
            view.read(cx)
                .editor(side, cx)
                .read(cx)
                .range_to_bounds(&(0..0))
                .expect("row 0 is laid out")
                .left()
        })
    }

    /// Whether two insets are the same, but for the last bits of an `f32`:
    /// each is a pane's text less its pane's left edge, both read in the
    /// window, where the two panes stand hundreds of pixels apart and the
    /// last digits are rounding (on gpui-kit main, 47.199997 against
    /// 47.200012). A hundredth of a pixel is no inset a reader can see.
    fn level(a: Pixels, b: Pixels) -> bool {
        (f32::from(a) - f32::from(b)).abs() < 0.01
    }

    /// Which side of its pane `side`'s gutter is on, as the library reads
    /// it back.
    fn gutter_of(view: &Entity<CompareView>, side: Side, cx: &mut gpui::VisualTestContext) -> Edge {
        cx.update(|_, cx| {
            view.read(cx)
                .editor(side, cx)
                .read(cx)
                .presentation()
                .gutter_side()
        })
    }

    /// Where a person grabs `side`'s vertical scroll bar, by the window's
    /// layout: on the pane's outer edge — the left for the original
    /// facing the middle, the right otherwise — four pixels outside the
    /// input bounds, inside the padding the track overlays, and near the
    /// top of the track, where the thumb is while the pane is scrolled to
    /// the top. A drag from here is a drag of the thumb.
    fn thumb_of(
        view: &Entity<CompareView>,
        side: Side,
        cx: &mut gpui::VisualTestContext,
    ) -> gpui::Point<Pixels> {
        let left = cx.update(|_, cx| {
            view.read(cx)
                .comparison
                .gutters
                .layout(side)
                .scroll_bar
                .is_left()
        });
        let pane = pane_of(view, side, cx);
        let x = if left {
            pane.left() - px(4.0)
        } else {
            pane.right() + px(4.0)
        };
        gpui::point(x, pane.top() + px(12.0))
    }

    /// A point in `side`'s gutter, by the library's own reading of which
    /// side that is: eight pixels in from the pane's edge there, on the
    /// outermost column, level with [`thumb_of`].
    fn in_gutter(
        view: &Entity<CompareView>,
        side: Side,
        cx: &mut gpui::VisualTestContext,
    ) -> gpui::Point<Pixels> {
        let pane = pane_of(view, side, cx);
        let x = match gutter_of(view, side, cx) {
            Edge::Right => pane.right() - px(8.0),
            Edge::Left => pane.left() + px(8.0),
        };
        gpui::point(x, thumb_of(view, side, cx).y)
    }

    /// Show every scroll bar always, so a press lands on one without a
    /// scroll first to reveal it, and paint a frame with them shown.
    fn bars_shown(cx: &mut gpui::VisualTestContext) {
        cx.update(|_, cx| {
            Theme::set_scrollbar_mode(gpui_component::scroll::ScrollbarMode::Always, cx)
        });
        cx.update(|window, _| window.refresh());
        settle(cx);
    }

    /// Facing the middle, the default: the original's text starts at its
    /// left, just clear of the scroll bar's track, and its gutter is at
    /// its right; the result's text starts past its gutter; and the
    /// original's text ends before its pane's right edge by at least the
    /// result's gutter-to-text inset — measured by the caret at the end of
    /// a line longer than the pane, which the editor scrolls into view
    /// inside the text and so before the gutter. Without
    /// `.gutter_side(Right)` in `apply_gutters` the original's text starts
    /// a gutter in: red.
    #[gpui::test]
    fn the_original_s_gutter_faces_the_middle(cx: &mut TestAppContext) {
        let line = "word ".repeat(80);
        let (view, cx) = window_with(cx, &format!("{line}\n{line}\n"), Comparison::default());
        settle(cx);

        let original = pane_of(&view, Side::Original, cx);
        let result = pane_of(&view, Side::Result, cx);
        let original_inset = text_left(&view, Side::Original, cx) - original.left();
        let result_inset = text_left(&view, Side::Result, cx) - result.left();
        assert_eq!(gutter_of(&view, Side::Original, cx), Edge::Right);
        assert_eq!(gutter_of(&view, Side::Result, cx), Edge::Left);
        assert!(
            original_inset >= px(0.0) && original_inset < original.size.width / 5.0,
            "the original's text does not start at its left: {original_inset:?} into {:?}",
            original.size.width
        );
        assert!(
            result_inset > original_inset,
            "the result's text does not start past a gutter: {result_inset:?}, the original's {original_inset:?}"
        );

        // The caret at the end of row 0, brought into view.
        let end = line.len();
        cx.update(|window, cx| {
            view.read(cx).original.clone().update(cx, |state, cx| {
                state.set_cursor_position(Position::new(0, end as u32), window, cx)
            })
        });
        settle(cx);
        let caret = cx.update(|_, cx| {
            view.read(cx)
                .original
                .read(cx)
                .range_to_bounds(&(end..end))
                .expect("the caret's row is laid out")
                .left()
        });
        assert!(
            original.right() - caret >= result_inset,
            "the original's text runs into its right-hand gutter: the caret at {caret:?}, \
             the pane ends at {:?}, a gutter is {result_inset:?}",
            original.right()
        );
    }

    /// Facing the middle, the original's scroll bar is on its outer edge:
    /// a drag down from its left edge moves its thumb and scrolls it, and
    /// the same drag in its gutter, at its right edge, scrolls nothing —
    /// it is a drag over the text's line ends, and selects from the end of
    /// one row to the end of another, the mirror of what a drag in a
    /// gutter on the left selects (D465). The result's bar is on its
    /// right, as ever. Scrolling together is off, so each pane's offset is
    /// its own doing. Without the original's
    /// `set_scrollbar_placement(BottomLeft)` the left edge drags nothing:
    /// red.
    #[gpui::test]
    fn the_original_s_scroll_bar_is_on_its_outer_edge(cx: &mut TestAppContext) {
        let text = numbered(0, 300);
        let comparison = Comparison {
            sync_scroll: false,
            ..Comparison::default()
        };
        let (view, cx) = window_with(cx, &text, comparison);
        bars_shown(cx);

        let gutter = in_gutter(&view, Side::Original, cx);
        drag(cx, gutter, gutter + gpui::point(px(0.0), px(120.0)));
        settle(cx);
        assert_eq!(
            offsets(&view, cx).0,
            0.0,
            "a drag in the original's gutter scrolled it"
        );

        let thumb = thumb_of(&view, Side::Original, cx);
        assert!(
            thumb.x < pane_of(&view, Side::Original, cx).left(),
            "the original's bar is not on its left"
        );
        drag(cx, thumb, thumb + gpui::point(px(0.0), px(120.0)));
        settle(cx);
        let (left, right) = offsets(&view, cx);
        assert!(
            left < 0.0,
            "a drag of the original's left edge did not scroll it"
        );
        assert_eq!(right, 0.0, "the result moved with scrolling together off");

        let thumb = thumb_of(&view, Side::Result, cx);
        assert!(
            thumb.x > pane_of(&view, Side::Result, cx).right(),
            "the result's bar is not on its right"
        );
        drag(cx, thumb, thumb + gpui::point(px(0.0), px(120.0)));
        settle(cx);
        assert!(
            offsets(&view, cx).1 < 0.0,
            "a drag of the result's right edge did not scroll it"
        );
    }

    /// Both on the left is the layout before E7-10: each text right of
    /// its gutter, by the same inset, and the original's scroll bar on its
    /// right edge, where a drag scrolls it.
    #[gpui::test]
    fn both_on_the_left_is_today_s_layout(cx: &mut TestAppContext) {
        let text = numbered(0, 300);
        let comparison = Comparison {
            gutters: Gutters::Left,
            sync_scroll: false,
            ..Comparison::default()
        };
        let (view, cx) = window_with(cx, &text, comparison);
        bars_shown(cx);

        assert_eq!(gutter_of(&view, Side::Original, cx), Edge::Left);
        assert_eq!(gutter_of(&view, Side::Result, cx), Edge::Left);
        let original =
            text_left(&view, Side::Original, cx) - pane_of(&view, Side::Original, cx).left();
        let result = text_left(&view, Side::Result, cx) - pane_of(&view, Side::Result, cx).left();
        assert!(
            original > px(0.0),
            "the original's text is not past a gutter"
        );
        assert!(
            level(original, result),
            "the two texts are not inset alike: {original:?} and {result:?}"
        );

        let thumb = thumb_of(&view, Side::Original, cx);
        assert!(
            thumb.x > pane_of(&view, Side::Original, cx).right(),
            "the original's bar is not on its right"
        );
        drag(cx, thumb, thumb + gpui::point(px(0.0), px(120.0)));
        settle(cx);
        assert!(
            offsets(&view, cx).0 < 0.0,
            "a drag of the original's right edge did not scroll it"
        );
    }

    /// The row flipped with a window open moves its gutters at once
    /// (D462): the original's text moves right of a gutter on its left,
    /// and nothing goes into the result's history — an edit typed before
    /// the flip is still the first thing Undo takes back. Without the
    /// observer's call to `apply_gutters` the original's text stays at
    /// its left edge: red.
    #[gpui::test]
    fn flipping_the_row_moves_an_open_window_s_gutters(cx: &mut TestAppContext) {
        let scratch = Scratch::new("gutters-flip");
        let comparison = Comparison {
            autosave: false,
            ..Comparison::default()
        };
        let (view, preferences, cx) = saving_window(
            cx,
            &scratch,
            of(Handed::Text("one\ntwo\n".to_owned())),
            comparison,
            None,
            None,
        );
        settle(cx);
        let before =
            text_left(&view, Side::Original, cx) - pane_of(&view, Side::Original, cx).left();
        let result = text_left(&view, Side::Result, cx) - pane_of(&view, Side::Result, cx).left();

        cx.update(|window, cx| {
            let pane = view.read(cx).result.clone();
            pane.update(cx, |pane, cx| pane.focus(window, cx));
        });
        cx.simulate_input("typed ");
        cx.run_until_parked();
        let typed = panes_of(&view, cx).1;

        cx.update(|_, cx| {
            preferences.update(cx, |preferences, cx| {
                preferences.place_gutters(Gutters::Left, cx)
            })
        });
        settle(cx);
        assert_eq!(gutter_of(&view, Side::Original, cx), Edge::Left);
        let after =
            text_left(&view, Side::Original, cx) - pane_of(&view, Side::Original, cx).left();
        assert!(
            after > before,
            "the original's text did not move right of a gutter: {before:?} then {after:?}"
        );
        assert!(
            level(after, result),
            "a window flipped to the left is not one opened so: {after:?} and {result:?}"
        );
        assert_eq!(panes_of(&view, cx).1, typed, "the flip changed the result");

        cx.dispatch_action(gpui_component::input::Undo);
        cx.run_until_parked();
        assert_eq!(
            panes_of(&view, cx).1,
            "one\ntwo\n",
            "the first Undo after the flip did not take back the typing"
        );
    }

    // -- the two sides scroll together ----------------------------------

    /// `n` numbered lines from `from`, each ending in a newline.
    fn numbered(from: usize, n: usize) -> String {
        (from..from + n).map(|i| format!("line {i}\n")).collect()
    }

    /// The page's rows, but long lines unwrapped: the panes this window
    /// keeps in step by the row map — D380's, which padded panes no longer
    /// need (D672). The default since D677, said where a test depends on it.
    fn unwrapped() -> Comparison {
        Comparison {
            wrap: false,
            ..Comparison::default()
        }
    }

    /// The page's rows with long lines wrapped on both sides, padded level
    /// (D670).
    fn wrapped() -> Comparison {
        Comparison {
            wrap: true,
            ..Comparison::default()
        }
    }

    /// A window on `original` whose result has been edited to `result`,
    /// compared and painted, both panes at the top.
    fn window_over<'a>(
        cx: &'a mut TestAppContext,
        original: &str,
        result: &str,
        comparison: Comparison,
    ) -> (Entity<CompareView>, &'a mut gpui::VisualTestContext) {
        let (view, cx) = window_with(cx, original, comparison);
        cx.update(|window, cx| {
            let pane = view.read(cx).result.clone();
            pane.update(cx, |pane, cx| pane.set_text(result, window, cx));
        });
        settle(cx);
        (view, cx)
    }

    /// Each pane's vertical offset, in pixels — `(original, result)`.
    fn offsets(view: &Entity<CompareView>, cx: &mut gpui::VisualTestContext) -> (f32, f32) {
        cx.update(|_, cx| {
            let view = view.read(cx);
            (
                f32::from(view.original.read(cx).scroll_offset().y),
                f32::from(view.result.read(cx).state().read(cx).scroll_offset().y),
            )
        })
    }

    /// How many times each pane has led — `(original, result)`.
    fn leads(view: &Entity<CompareView>, cx: &mut gpui::VisualTestContext) -> (u32, u32) {
        cx.update(|_, cx| {
            let view = view.read(cx);
            (view.original_track.leads, view.result_track.leads)
        })
    }

    /// The line height both panes are laid out at.
    fn line_height(view: &Entity<CompareView>, cx: &mut gpui::VisualTestContext) -> f32 {
        cx.update(|_, cx| {
            let view = view.read(cx);
            let left = view.original.read(cx).line_height().expect("laid out");
            let right = view
                .result
                .read(cx)
                .state()
                .read(cx)
                .line_height()
                .expect("laid out");
            assert_eq!(left, right, "the two panes are not one line height");
            f32::from(left)
        })
    }

    /// Turn the wheel over one pane by `pixels` (negative scrolls down),
    /// the way a touchpad does, and let every frame it starts finish.
    fn wheel(
        view: &Entity<CompareView>,
        side: Side,
        pixels: f32,
        cx: &mut gpui::VisualTestContext,
    ) {
        let over = cx.update(|_, cx| {
            let editor = view.read(cx).editor(side, cx);
            editor.read(cx).input_bounds().center()
        });
        cx.simulate_event(gpui::ScrollEvent {
            position: over,
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.0), px(pixels))),
            ..Default::default()
        });
        settle(cx);
    }

    /// Scrolling the result scrolls the original to the line that
    /// stands where the result's top line does — three rows further up,
    /// past three lines the result put in — and keeps the part of a row
    /// the result is scrolled into, so the two move by pixels and not a
    /// row at a time. Take `Side::Result` out of `scrolled`'s callers
    /// and the original stays at the top: red.
    #[gpui::test]
    fn scrolling_the_result_scrolls_the_original(cx: &mut TestAppContext) {
        let original = numbered(0, 200);
        let result = format!("{}{original}", numbered(1000, 3));
        let (view, cx) = window_over(cx, &original, &result, unwrapped());
        let height = line_height(&view, cx);

        wheel(&view, Side::Result, -(10.25 * height), cx);
        let (left, right) = offsets(&view, cx);
        assert_eq!(
            right,
            -(10.25 * height),
            "the wheel did not scroll the result"
        );
        assert_eq!(
            left,
            -(7.25 * height),
            "the original is not level with the result"
        );
        assert_eq!(leads(&view, cx), (0, 1));
    }

    /// And the other way: scrolling the original scrolls the result.
    /// Take `Side::Original` out of `scrolled`'s callers and the result
    /// stays at the top: red.
    #[gpui::test]
    fn scrolling_the_original_scrolls_the_result(cx: &mut TestAppContext) {
        let original = numbered(0, 200);
        let result = format!("{}{original}", numbered(1000, 3));
        let (view, cx) = window_over(cx, &original, &result, unwrapped());
        let height = line_height(&view, cx);

        wheel(&view, Side::Original, -(20.5 * height), cx);
        let (left, right) = offsets(&view, cx);
        assert_eq!(
            left,
            -(20.5 * height),
            "the wheel did not scroll the original"
        );
        assert_eq!(
            right,
            -(23.5 * height),
            "the result is not level with the original"
        );
        assert_eq!(leads(&view, cx), (1, 0));
    }

    /// A scroll the library applies while it lays the text out — the
    /// keyboard's, a caret brought into view — arrives after the frame,
    /// not with the key. Here each side is scrolled the way a key would
    /// scroll it, by an offset handed to the editor, and the other side
    /// follows. Take `Side::Original` or `Side::Result` out of
    /// `scrolled`'s callers and this goes red with the matching test
    /// above.
    #[gpui::test]
    fn a_scroll_the_library_applies_is_followed_too(cx: &mut TestAppContext) {
        let original = numbered(0, 200);
        let result = format!("{}{original}", numbered(1000, 3));
        let (view, cx) = window_over(cx, &original, &result, unwrapped());
        let height = line_height(&view, cx);

        for (side, rows, other) in [
            (Side::Original, 40.0, 43.0),
            (Side::Result, 80.0, 77.0),
            (Side::Original, 2.0, 5.0),
        ] {
            cx.update(|_, cx| {
                let editor = view.read(cx).editor(side, cx);
                editor.update(cx, |editor, cx| {
                    editor.set_scroll_offset(gpui::point(px(0.0), px(-(rows * height))), cx)
                });
            });
            settle(cx);
            let (left, right) = offsets(&view, cx);
            let (led, followed) = match side {
                Side::Original => (left, right),
                Side::Result => (right, left),
            };
            assert_eq!(led, -(rows * height), "{side:?} was not scrolled");
            assert_eq!(followed, -(other * height), "{side:?} was not followed");
        }
    }

    /// Inside a passage that changed, the result moves in proportion
    /// through its own lines: forty lines of the original became ten,
    /// so twenty lines into the forty is five into the ten (D380). Put
    /// `position_across` back to holding at the passage's first line
    /// and the result stands five lines short: red.
    /// How a pane was moved, for [`level_in_the_frame`].
    #[derive(Debug, Clone, Copy)]
    enum Input {
        /// Its vertical scroll bar's thumb, dragged.
        Thumb,
        /// The wheel turned over it.
        Wheel,
    }

    /// Move `leader` by `input`, a step at a time, and say, for each step,
    /// whether the **first frame painted after it** already showed the
    /// other pane level — where the map puts it — or showed the leader
    /// moved and the follower where it was: one frame behind. In a test,
    /// GPUI paints a dirty window at every flush until nothing is dirty, so
    /// what the panes settle on hides a frame late; the view's `frames`,
    /// written in the paint, does not (D449). A step is real time apart
    /// from the last, past the scroll bar's 120 Hz throttle, so every move
    /// is told at once rather than by its trailing timer.
    ///
    /// Padded, level is the same offset on both panes (D672); unwrapped, it
    /// is the row map's (D380).
    fn level_in_the_frame(
        view: &Entity<CompareView>,
        leader: Side,
        input: Input,
        padded: bool,
        cx: &mut gpui::VisualTestContext,
    ) -> Vec<Vec<bool>> {
        let height = line_height(view, cx);
        let frames = cx.update(|_, cx| view.read(cx).frames.clone());
        let (from, over) = match input {
            Input::Thumb => (thumb_of(view, leader, cx), None),
            Input::Wheel => {
                let over = pane_of(view, leader, cx).center();
                (over, Some(over))
            }
        };
        if over.is_none() {
            cx.simulate_mouse_down(from, gpui::MouseButton::Left, gpui::Modifiers::default());
        }
        let mut level = Vec::new();
        for step in 1..=6 {
            std::thread::sleep(Duration::from_millis(20));
            frames.borrow_mut().clear();
            match over {
                None => cx.simulate_mouse_move(
                    from + gpui::point(px(0.0), px(9.0 * step as f32)),
                    gpui::MouseButton::Left,
                    gpui::Modifiers::default(),
                ),
                Some(over) => cx.simulate_event(gpui::ScrollEvent {
                    position: over,
                    delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.0), px(-1.5 * height))),
                    ..Default::default()
                }),
            }
            let painted = frames.borrow().clone();
            assert!(
                !painted.is_empty(),
                "{leader:?} {input:?} step {step}: no frame was painted"
            );
            let diff = cx.update(|_, cx| view.read(cx).diff.clone());
            let each = painted
                .into_iter()
                .map(|tops| {
                    let (Some(original), Some(result)) = tops else {
                        panic!("{leader:?} {input:?} step {step}: a pane was not laid out");
                    };
                    let (led, followed) = match leader {
                        Side::Original => (original, result),
                        Side::Result => (result, original),
                    };
                    assert!(
                        led > 0.0,
                        "{leader:?} {input:?} step {step}: the leader did not move"
                    );
                    let wanted = if padded {
                        led
                    } else {
                        diff.position_across(leader, led)
                    };
                    (followed - wanted).abs() * f64::from(height) < 0.5
                })
                .collect();
            level.push(each);
        }
        if over.is_none() {
            cx.simulate_mouse_up(
                from + gpui::point(px(0.0), px(54.0)),
                gpui::MouseButton::Left,
                gpui::Modifiers::default(),
            );
        }
        settle(cx);
        level
    }

    /// The owner's point (C16, D449): the two panes stand level in the very
    /// frame either one is moved — by its scroll bar's thumb, dragged, or by
    /// the wheel — with the gutters facing the middle (the original's bar on
    /// its left) and both on the left, and with long lines wrapped and
    /// padded as well as unwrapped. Padded, there is no frame of lag left
    /// for a wrapping pane that leads: its place is its offset (D672, which
    /// takes back D449's exception). Measured on the first frame painted
    /// after each step, not on what the frames after it settle on; see
    /// [`level_in_the_frame`].
    #[gpui::test]
    fn both_panes_stand_level_in_the_frame_a_scroll_bar_is_dragged(cx: &mut TestAppContext) {
        let original = numbered(0, 400);
        let result = format!("{}{original}", numbered(1000, 3));
        let mut seen = Vec::new();
        for wrap in [false, true] {
            for gutters in [Gutters::Middle, Gutters::Left] {
                for leader in [Side::Original, Side::Result] {
                    for input in [Input::Thumb, Input::Wheel] {
                        let comparison = Comparison {
                            gutters,
                            wrap,
                            ..Comparison::default()
                        };
                        let (view, cx) = window_over(cx, &original, &result, comparison);
                        bars_shown(cx);
                        let level = level_in_the_frame(&view, leader, input, wrap, cx);
                        seen.push((wrap, gutters, leader, input, level));
                    }
                }
            }
        }
        for (wrap, gutters, leader, input, level) in &seen {
            eprintln!(
                "wrap {wrap}, {gutters:?} {leader:?} {input:?}: {}",
                said(level)
            );
        }
        for (wrap, gutters, leader, input, level) in seen {
            assert!(
                level.iter().all(|frames| frames[0]),
                "wrap {wrap}, {gutters:?}, {leader:?} led by {input:?}: the other pane was a frame behind ({level:?})"
            );
        }
    }

    /// What each step's frames showed, in a line: "same frame", or how many
    /// frames the follower took to stand level.
    fn said(level: &[Vec<bool>]) -> String {
        if level.iter().all(|frames| frames[0]) {
            return "same frame".to_owned();
        }
        let late: Vec<String> = level
            .iter()
            .map(|frames| match frames.iter().position(|level| *level) {
                Some(at) => at.to_string(),
                None => "never".to_owned(),
            })
            .collect();
        format!("frames late, per step: {}", late.join(" "))
    }

    #[gpui::test]
    fn with_the_row_off_a_drag_moves_one_pane(cx: &mut TestAppContext) {
        let original = numbered(0, 400);
        let off = Comparison {
            sync_scroll: false,
            ..Comparison::default()
        };
        for leader in [Side::Original, Side::Result] {
            let (view, cx) = window_over(cx, &original, &original, off);
            bars_shown(cx);
            let from = thumb_of(&view, leader, cx);
            cx.simulate_mouse_down(from, gpui::MouseButton::Left, gpui::Modifiers::default());
            for step in 1..=4 {
                std::thread::sleep(Duration::from_millis(20));
                cx.simulate_mouse_move(
                    from + gpui::point(px(0.0), px(12.0 * step as f32)),
                    gpui::MouseButton::Left,
                    gpui::Modifiers::default(),
                );
            }
            cx.simulate_mouse_up(
                from + gpui::point(px(0.0), px(48.0)),
                gpui::MouseButton::Left,
                gpui::Modifiers::default(),
            );
            settle(cx);
            let (left, right) = offsets(&view, cx);
            let (moved, still) = match leader {
                Side::Original => (left, right),
                Side::Result => (right, left),
            };
            assert!(moved < 0.0, "{leader:?}: the drag did not move its pane");
            assert_eq!(
                still, 0.0,
                "{leader:?}: the other pane followed with the row off"
            );
        }
    }

    #[gpui::test]
    fn inside_a_changed_passage_the_other_side_moves_in_proportion(cx: &mut TestAppContext) {
        let head = numbered(0, 10);
        let tail = numbered(500, 200);
        let original = format!("{head}{}{tail}", numbered(100, 40));
        let result = format!("{head}{}{tail}", numbered(900, 10));
        let (view, cx) = window_over(cx, &original, &result, unwrapped());
        let height = line_height(&view, cx);

        wheel(&view, Side::Original, -(30.0 * height), cx);
        let (left, right) = offsets(&view, cx);
        assert_eq!(left, -(30.0 * height));
        assert_eq!(
            right,
            -(15.0 * height),
            "the result did not move in proportion"
        );

        // Past the passage the two move line for line again, thirty
        // lines apart.
        wheel(&view, Side::Original, -(30.0 * height), cx);
        let (left, right) = offsets(&view, cx);
        assert_eq!(left, -(60.0 * height));
        assert_eq!(right, -(30.0 * height));
    }

    /// One scroll, one lead. The result has lost every line of the
    /// original past the hundredth, so a scroll of the original to its
    /// hundred-and-fiftieth line asks the result for more than it has:
    /// the result stops at its own end, short of what was asked. That
    /// is still the ask arriving, not a person scrolling the result —
    /// take the landing check (`Asked::lands`) out and the result's
    /// stop is taken for a lead, which drags the original back up to
    /// where the result's end stands: red.
    #[gpui::test]
    fn a_follower_that_stops_short_does_not_lead_back(cx: &mut TestAppContext) {
        let original = numbered(0, 300);
        let result = numbered(0, 100);
        let (view, cx) = window_over(cx, &original, &result, unwrapped());
        let height = line_height(&view, cx);

        wheel(&view, Side::Original, -(150.0 * height), cx);
        let (left, right) = offsets(&view, cx);
        assert_eq!(left, -(150.0 * height), "the original was dragged back");
        assert!(
            right > -(100.0 * height),
            "the result went past its end: {right}"
        );
        assert!(right < 0.0, "the result did not move");
        assert_eq!(leads(&view, cx), (1, 0), "a follower led back");

        // And a person scrolling the result afterwards still leads it:
        // the ask that stopped short is not held against the next move.
        wheel(&view, Side::Result, 10.0 * height, cx);
        let (left, right) = offsets(&view, cx);
        assert_eq!(leads(&view, cx), (1, 1));
        let top = -right / height;
        assert!(
            (-left / height - top).abs() < 0.01,
            "the original is not level with the result: {left} against {right}"
        );
    }

    /// The Compare page's row off: each pane scrolls on its own. Take
    /// the check out of `scrolled` and the original follows: red.
    #[gpui::test]
    fn with_the_row_off_each_side_scrolls_alone(cx: &mut TestAppContext) {
        let original = numbered(0, 200);
        let comparison = Comparison {
            sync_scroll: false,
            ..Comparison::default()
        };
        let (view, cx) = window_over(cx, &original, &original, comparison);
        let height = line_height(&view, cx);

        wheel(&view, Side::Result, -(12.0 * height), cx);
        assert_eq!(offsets(&view, cx), (0.0, -(12.0 * height)));
        wheel(&view, Side::Original, -(5.0 * height), cx);
        assert_eq!(offsets(&view, cx), (-(5.0 * height), -(12.0 * height)));
        assert_eq!(leads(&view, cx), (0, 0));
    }

    /// The cursor and the scrolling together (D383). The result's caret
    /// goes to a line inside thirty lines the result put in; the result
    /// scrolls to show it, the original's caret goes to the line the
    /// insertion stands in front of — and the original's scroll is the
    /// result's, through the map, not the caret's own. Without that,
    /// the original scrolls only as far as its caret, forty-odd lines
    /// short of where the result is, and then leads the result back up
    /// there — the result's caret out of sight: red.
    #[gpui::test]
    fn the_cursor_follow_does_not_drag_the_result(cx: &mut TestAppContext) {
        the_cursor_follow_leaves_the_result_where_it_is(cx, unwrapped());
    }

    /// The same, padded (D672): the original's caret on the partner line and
    /// the original at the result's own offset.
    #[gpui::test]
    fn the_cursor_follow_keeps_padded_panes_at_one_offset(cx: &mut TestAppContext) {
        the_cursor_follow_leaves_the_result_where_it_is(cx, wrapped());
    }

    fn the_cursor_follow_leaves_the_result_where_it_is(
        cx: &mut TestAppContext,
        comparison: Comparison,
    ) {
        let original = numbered(0, 300);
        let result = format!(
            "{}{}{}",
            numbered(0, 100),
            numbered(1000, 30),
            numbered(100, 200)
        );
        let (view, cx) = window_over(cx, &original, &result, comparison);
        let height = line_height(&view, cx);

        cx.update(|window, cx| {
            let editor = view.read(cx).editor(Side::Result, cx);
            editor.update(cx, |editor, cx| {
                editor.set_cursor_position(Position::new(120, 0), window, cx)
            });
        });
        settle(cx);

        let (shown, caret) = cx.update(|_, cx| {
            let view = view.read(cx);
            let original = view.original.read(cx);
            (
                view.editor(Side::Result, cx).read(cx).visible_row_range(),
                original.cursor_position().line,
            )
        });
        let shown = shown.expect("laid out");
        assert!(
            shown.contains(&120),
            "the result's caret is out of sight: {shown:?}"
        );
        assert_eq!(caret, 100, "the original's caret did not follow");
        let (left, right) = offsets(&view, cx);
        let top = f64::from(-right / height);
        let expected = if comparison.wrap {
            top
        } else {
            cx.update(|_, cx| view.read(cx).diff.position_across(Side::Result, top))
        };
        assert!(
            (f64::from(-left / height) - expected).abs() < 0.01,
            "the original is not where the result's top puts it: {left} for {right}"
        );
        assert_eq!(leads(&view, cx).0, 0, "the original led the result");
    }

    /// A recompute moves neither pane (D390). A selection in the
    /// original near the top, the result scrolled far below it, then an
    /// edit on the line the result's caret already stood on — no follow
    /// runs — and the recompute's empty edit collapses that selection
    /// to a caret the editor would bring into view. Take out the offset
    /// `repaint_original` puts back and the original jumps to the
    /// caret and pulls the result after it: red.
    #[gpui::test]
    fn a_recompute_moves_neither_pane(cx: &mut TestAppContext) {
        let original = numbered(0, 400);
        let result = original.replacen("line 5\n", "line five\n", 1);
        let (view, cx) = window_over(cx, &original, &result, Comparison::default());
        let height = line_height(&view, cx);

        // The result's caret on row 300, the result scrolled so that
        // row is in view; the original follows.
        cx.update(|window, cx| {
            let editor = view.read(cx).editor(Side::Result, cx);
            editor.update(cx, |editor, cx| {
                editor.set_cursor_position(Position::new(300, 0), window, cx)
            });
        });
        settle(cx);
        let before = offsets(&view, cx);
        assert!(
            before.1 < -(200.0 * height),
            "the result did not scroll: {before:?}"
        );
        // Then a selection in the original near row 10, far above what
        // either pane shows; neither pane moves for it.
        cx.update(|_, cx| {
            let original = view.read(cx).original.clone();
            original.update(cx, |original, cx| {
                let text = original.value();
                let start = text.match_indices('\n').nth(9).expect("ten lines").0 + 1;
                original.set_selected_range(start..start + 4, cx);
            });
        });
        settle(cx);
        // Selecting brought the selection into view; the wheel takes the
        // result back down to its caret, and the original follows,
        // keeping its selection off screen.
        let selected = offsets(&view, cx).1;
        wheel(&view, Side::Result, before.1 - selected, cx);
        assert_eq!(
            offsets(&view, cx),
            before,
            "the panes are not back at the caret"
        );

        // The keystroke's own frame first — the editor keeps its caret
        // in view as it types, and the original follows that — then
        // the settle and the recompute, which must move nothing.
        cx.update(|window, cx| {
            let editor = view.read(cx).editor(Side::Result, cx);
            editor.update(cx, |editor, cx| editor.insert("x", window, cx));
        });
        cx.run_until_parked();
        let typed = offsets(&view, cx);
        assert!(typed.1 < -(200.0 * height), "{typed:?}");
        settle(cx);
        assert_eq!(offsets(&view, cx), typed, "a recompute moved a pane");
    }

    /// An ask that had its frame and moved nothing is dropped (D391).
    /// The result, shorter than the original, stands at its end; the
    /// original scrolls on, and the ask it makes of the result moves
    /// nothing. Lines typed at the result's bottom then move its end and
    /// its caret down: that move is the result's own and leads the
    /// original. Kept, the old ask would take it for its landing and
    /// the original would stay where it was: red.
    #[gpui::test]
    fn an_ask_that_moved_nothing_does_not_hide_the_next_move(cx: &mut TestAppContext) {
        let original = numbered(0, 300);
        let result = numbered(0, 100);
        let (view, cx) = window_over(cx, &original, &result, unwrapped());
        let height = line_height(&view, cx);

        wheel(&view, Side::Original, -(150.0 * height), cx);
        let at_end = offsets(&view, cx).1;
        wheel(&view, Side::Original, -(10.0 * height), cx);
        assert_eq!(
            offsets(&view, cx).1,
            at_end,
            "the result was not at its end"
        );

        // Sixty lines put in at the result's bottom, the way a paste
        // lands but without moving the view: the result's end moves
        // down and the result stays where it stood.
        cx.update(|window, cx| {
            let editor = view.read(cx).editor(Side::Result, cx);
            editor.update(cx, |editor, cx| {
                let end = editor.value().len();
                editor.set_selected_range(end..end, cx);
                editor.insert("more\n".repeat(60), window, cx);
            });
        });
        settle(cx);
        let (left_before, right_before) = offsets(&view, cx);
        assert_eq!(right_before, at_end, "putting lines in moved the result");
        let leads_before = leads(&view, cx);

        // One real scroll of the result, down, the old ask's way.
        wheel(&view, Side::Result, -(5.0 * height), cx);
        let (left, right) = offsets(&view, cx);
        assert_eq!(
            right,
            right_before - 5.0 * height,
            "the wheel did not scroll the result"
        );
        assert_eq!(
            leads(&view, cx),
            (leads_before.0, leads_before.1 + 1),
            "the result's own move did not lead"
        );
        assert!(left != left_before, "the original did not follow: {left}");
    }

    /// Both panes moved in one frame: the result wins, at once (D383,
    /// D392). Each is handed an offset in the same update; the original
    /// paints first and notifies first. Look at the original first, as
    /// its own notification did before, and it leads the result away
    /// from where it was put: red.
    #[gpui::test]
    fn two_panes_moved_in_one_frame_end_where_the_result_put_them(cx: &mut TestAppContext) {
        let original = numbered(0, 300);
        let result = format!("{}{original}", numbered(1000, 3));
        let (view, cx) = window_over(cx, &original, &result, unwrapped());
        let height = line_height(&view, cx);

        cx.update(|_, cx| {
            let view = view.read(cx);
            let (left, right) = (
                view.editor(Side::Original, cx),
                view.editor(Side::Result, cx),
            );
            left.update(cx, |editor, cx| {
                editor.set_scroll_offset(gpui::point(px(0.0), px(-(90.0 * height))), cx)
            });
            right.update(cx, |editor, cx| {
                editor.set_scroll_offset(gpui::point(px(0.0), px(-(40.0 * height))), cx)
            });
        });
        settle(cx);
        assert_eq!(
            offsets(&view, cx),
            (-(37.0 * height), -(40.0 * height)),
            "the panes did not end where the result put them"
        );
        assert_eq!(leads(&view, cx), (0, 1), "the original led too");
    }

    /// An ask is gone by the end of the frame that lays it out, whatever
    /// happened on the way (D432, the follow-ups of E7-8, A-L2). Two roads
    /// that left one behind, each followed by the original's next real
    /// move — up, inside the stale ask — which must lead:
    ///
    /// 1. A lead that asks nothing — the original already stands where the
    ///    result puts it — when the original's earlier ask has landed and no
    ///    look has seen it. `drive` takes the landing note and must consume
    ///    the ask; kept, it took the move for its landing: red.
    /// 2. An ask whose landing was taken note of without being consumed.
    ///    Dropped only when it moved nothing (D391's old rule), it outlived
    ///    its frame and took the move for its landing: red.
    #[gpui::test]
    fn an_ask_is_gone_by_the_end_of_the_frame_that_lays_it_out(cx: &mut TestAppContext) {
        let original = numbered(0, 300);
        let (view, cx) = window_over(cx, &original, &original, Comparison::default());
        let height = line_height(&view, cx);

        // 1. The original at row 50, by an ask that landed and that no look
        // has seen; then a lead that asks nothing.
        view.update(cx, |view, cx| view.drive(Side::Original, 50.0, None, cx));
        settle(cx);
        assert_eq!(offsets(&view, cx).0, -(50.0 * height));
        view.update(cx, |view, cx| {
            view.original_track.seen = Some(0.0);
            view.original_track.asked = Some(Asked {
                from: 0.0,
                to: -(50.0 * height),
                x: None,
                painted: false,
            });
            view.drive(Side::Original, 50.0, None, cx);
        });
        let before = leads(&view, cx);
        wheel(&view, Side::Original, 10.0 * height, cx);
        assert_eq!(
            leads(&view, cx).0,
            before.0 + 1,
            "the original's move was taken for a landing of an ask left behind"
        );
        let (left, right) = offsets(&view, cx);
        assert_eq!(left, -(40.0 * height));
        assert_eq!(right, left, "the result did not follow");

        // 2. An ask whose landing was noted and not consumed, then frames.
        view.update(cx, |view, _| {
            view.original_track.seen = Some(left);
            view.original_track.asked = Some(Asked {
                from: 0.0,
                to: left,
                x: None,
                painted: false,
            });
        });
        for _ in 0..2 {
            cx.update(|window, _| window.refresh());
            settle(cx);
        }
        let before = leads(&view, cx);
        wheel(&view, Side::Original, 10.0 * height, cx);
        assert_eq!(
            leads(&view, cx).0,
            before.0 + 1,
            "an ask outlived its frame and took the original's move"
        );
        let (left, right) = offsets(&view, cx);
        assert_eq!(left, -(30.0 * height));
        assert_eq!(right, left, "the result did not follow");
    }

    /// A recompute does not cancel a follow on its way (D432, A-L4). The
    /// result has just led and its ask of the original has not landed —
    /// the editor holds it until its next layout — when a recompute's empty
    /// edit puts the original's offset back. Put back as it stood, as
    /// before, and the follow is lost: the original stays at the top while
    /// the result is far below: red.
    #[gpui::test]
    fn a_recompute_does_not_cancel_a_follow_on_its_way(cx: &mut TestAppContext) {
        let original = numbered(0, 300);
        let (view, cx) = window_over(cx, &original, &original, Comparison::default());
        let height = line_height(&view, cx);
        cx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.drive(Side::Original, 50.0, None, cx);
                view.repaint_original(window, cx);
            });
        });
        settle(cx);
        assert_eq!(
            offsets(&view, cx).0,
            -(50.0 * height),
            "the recompute cancelled the follow"
        );
    }

    // -- long lines wrapped on both sides, padded level (E7-11) --------

    /// `n` paragraphs, each one long line of `words` words after its
    /// number, so that each wraps over several rows.
    fn paragraphs(from: usize, n: usize, words: usize) -> String {
        (from..from + n)
            .map(|i| format!("{i} {}\n", "word ".repeat(words)))
            .collect()
    }

    /// The display row each of `lines` starts at, on `side`.
    fn starts(
        view: &Entity<CompareView>,
        side: Side,
        lines: impl IntoIterator<Item = usize>,
        cx: &mut gpui::VisualTestContext,
    ) -> Vec<usize> {
        cx.update(|_, cx| {
            let editor = view.read(cx).editor(side, cx);
            let state = editor.read(cx);
            lines
                .into_iter()
                .map(|line| {
                    let rows = state.display_map().buffer_line_to_display_row_range(line);
                    rows.expect("a line of the pane").start
                })
                .collect()
        })
    }

    /// How many display rows `line` takes on `side`, and the pane's rows.
    fn rows_of(
        view: &Entity<CompareView>,
        side: Side,
        line: usize,
        cx: &mut gpui::VisualTestContext,
    ) -> (usize, usize) {
        cx.update(|_, cx| {
            let editor = view.read(cx).editor(side, cx);
            let state = editor.read(cx);
            (
                rows_taken(state, line),
                state.display_map().display_row_count(),
            )
        })
    }

    /// Thirty paragraphs, and the same with the fourth and the eleventh
    /// rewritten longer and a new one put in after the fifteenth.
    fn rewritten() -> (String, String) {
        let original = paragraphs(0, 30, 40);
        let mut lines: Vec<String> = original.lines().map(|line| format!("{line}\n")).collect();
        lines[3] = format!("3 {}\n", "longer ".repeat(90));
        lines[10] = format!("10 {}\n", "longer ".repeat(70));
        lines.insert(15, format!("new {}\n", "added ".repeat(60)));
        (original, lines.concat())
    }

    /// The owner's ask (D670): with long lines wrapped, every line starts
    /// level with the line it is paired with — shared lines one for one,
    /// a rewritten paragraph beside the paragraph it replaced, however much
    /// taller it wraps — and a paragraph only the result has stands beside
    /// blank rows. The two panes take the same rows. Take the padding away
    /// and every line below the fourth paragraph drifts: red. With marks of
    /// whole lines too, where no empty edit of the original follows a
    /// comparison and the padding moves with the comparison's number alone.
    #[gpui::test]
    fn paired_lines_start_level_when_both_wrap(cx: &mut TestAppContext) {
        paired_lines_start_level(cx, Grain::Words);
    }

    #[gpui::test]
    fn paired_lines_start_level_marked_by_whole_lines(cx: &mut TestAppContext) {
        paired_lines_start_level(cx, Grain::Lines);
    }

    fn paired_lines_start_level(cx: &mut TestAppContext, grain: Grain) {
        let (original, result) = rewritten();
        let comparison = Comparison { grain, ..wrapped() };
        let (view, cx) = window_over(cx, &original, &result, comparison);
        let (wrapped, _) = rows_of(&view, Side::Original, 0, cx);
        assert!(wrapped > 1, "a paragraph did not wrap");
        let (taller, _) = rows_of(&view, Side::Result, 3, cx);
        assert!(taller > rows_of(&view, Side::Original, 3, cx).0);

        // Line i of the original stands beside line i of the result above
        // the new paragraph, and beside line i + 1 below it.
        let pairs: Vec<(usize, usize)> = (0..30)
            .map(|line| (line, if line < 15 { line } else { line + 1 }))
            .collect();
        let left = starts(&view, Side::Original, pairs.iter().map(|pair| pair.0), cx);
        let right = starts(&view, Side::Result, pairs.iter().map(|pair| pair.1), cx);
        assert_eq!(left, right, "a paired line does not start level");
        assert_eq!(
            rows_of(&view, Side::Original, 0, cx).1,
            rows_of(&view, Side::Result, 0, cx).1,
            "the two panes do not take the same rows"
        );

        // The new paragraph's rows are blank on the original.
        let new_rows = cx.update(|_, cx| {
            let editor = view.read(cx).editor(Side::Result, cx);
            let rows = editor
                .read(cx)
                .display_map()
                .buffer_line_to_display_row_range(15);
            rows.expect("the new paragraph")
        });
        cx.update(|_, cx| {
            let original = view.read(cx).original.read(cx);
            let map = original.display_map();
            assert!(new_rows.clone().all(|row| map.is_spacer_row(row)));
        });
    }

    /// A comparison that lands makes both panes' spacers stale (D670): the
    /// pairs move with it, whatever else does or does not move — after an
    /// edit of the result its rows move too, but a comparison that lands with
    /// marks of whole lines moves nothing else, and without its number the
    /// padding would stay that of the comparison before: red.
    #[gpui::test]
    fn a_new_comparison_pads_both_panes_again(cx: &mut TestAppContext) {
        let (original, result) = rewritten();
        let (view, cx) = window_over(cx, &original, &result, wrapped());
        cx.update(|_, cx| {
            let level = view.read(cx).level.clone().expect("padded");
            assert!(!level.stale(Side::Original, cx));
            assert!(!level.stale(Side::Result, cx));
            level.set_diff(Diff::of("a\n", "b\n"));
            assert!(level.stale(Side::Original, cx));
            assert!(level.stale(Side::Result, cx));
        });
    }

    /// A padding that lands moves its pane's version — gpui-kit counts a
    /// pane's spacers in it (#3466) — and not the pane's rows (D756): a
    /// comparison that pairs the lines anew is asked for once a pane, at
    /// the end of the frame it lands in, and the frame its padding lands
    /// in asks no pane again. Read the version as the rows and the pane
    /// whose padding moved is asked a second time, a frame later, for the
    /// same answer: red. Marks of whole lines, so that no empty edit of
    /// the original (`repaint_original`) moves its rows as well.
    #[gpui::test]
    fn a_padding_that_lands_asks_no_pane_again(cx: &mut TestAppContext) {
        let (original, result) = rewritten();
        let comparison = Comparison {
            grain: Grain::Lines,
            ..wrapped()
        };
        let (view, cx) = window_over(cx, &original, &result, comparison);
        let version = |cx: &mut gpui::VisualTestContext| {
            cx.update(|_, cx| view.read(cx).original.read(cx).display_map().version())
        };
        let (before, late) = (version(cx), cx.update(|_, cx| view.read(cx).late.get()));

        // Line for line: the paragraph only the result has no longer
        // stands beside blank rows, and the original's padding moves.
        cx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.apply(
                    Diff::of(&original, &original),
                    Arc::from(original.as_str()),
                    window,
                    cx,
                )
            })
        });
        settle(cx);
        assert_ne!(version(cx), before, "the original's padding did not move");
        assert_eq!(
            cx.update(|_, cx| view.read(cx).late.get()),
            late + 2,
            "a pane was asked again for the padding it had just been handed"
        );
    }

    /// Unwrapped, nothing is padded (D670): the toolbar's Wrap long lines
    /// is both sides', and turning it off takes the padding with it — and
    /// turning it on puts both back. A window opens as the row says.
    #[gpui::test]
    fn the_toolbar_wraps_both_panes_and_pads_them(cx: &mut TestAppContext) {
        let (original, result) = rewritten();
        let (view, cx) = window_over(cx, &original, &result, unwrapped());
        let lines_of = |side, cx: &mut gpui::VisualTestContext| {
            cx.update(|_, cx| {
                let editor = view.read(cx).editor(side, cx);
                editor.read(cx).text().lines_len()
            })
        };
        assert_eq!(
            rows_of(&view, Side::Original, 0, cx),
            (1, lines_of(Side::Original, cx))
        );
        assert_eq!(
            rows_of(&view, Side::Result, 0, cx),
            (1, lines_of(Side::Result, cx))
        );

        let toggle = |cx: &mut gpui::VisualTestContext| {
            cx.update(|window, cx| {
                let pane = view.read(cx).result.clone();
                pane.update(cx, |pane, cx| {
                    pane.toggle(result::View::SoftWrap, window, cx)
                });
            });
            settle(cx);
        };
        toggle(cx);
        let (left, total_left) = rows_of(&view, Side::Original, 0, cx);
        let (right, total_right) = rows_of(&view, Side::Result, 0, cx);
        assert!(left > 1 && right > 1, "the toolbar wrapped one side only");
        assert_eq!(total_left, total_right, "the panes are not padded");

        toggle(cx);
        assert_eq!(
            rows_of(&view, Side::Original, 0, cx),
            (1, lines_of(Side::Original, cx))
        );
        assert_eq!(
            rows_of(&view, Side::Result, 0, cx),
            (1, lines_of(Side::Result, cx))
        );
    }

    /// An edit that makes a paragraph wrap taller is padded on the original
    /// in the very frame the result is laid out with it (D673): the result's
    /// rows move with its text, and the original is asked again before that
    /// frame — the end of the frame finds nothing to ask again. Leave the
    /// original to the end-of-frame look and it stands a frame behind, which
    /// GPUI's test mode hides by painting again, and `late` says: red.
    #[gpui::test]
    fn an_edit_is_padded_level_in_its_own_frame(cx: &mut TestAppContext) {
        let original = paragraphs(0, 20, 40);
        let (view, cx) = window_over(cx, &original, &original, wrapped());
        let before = rows_of(&view, Side::Result, 3, cx).0;
        let late = cx.update(|_, cx| view.read(cx).late.get());
        cx.update(|window, cx| {
            let editor = view.read(cx).editor(Side::Result, cx);
            editor.update(cx, |state, cx| {
                state.set_cursor_position(Position::new(3, 2), window, cx);
                state.insert("more ".repeat(60), window, cx);
            });
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        assert!(
            rows_of(&view, Side::Result, 3, cx).0 > before,
            "the edit did not wrap taller"
        );
        assert_eq!(
            starts(&view, Side::Original, 0..20, cx),
            starts(&view, Side::Result, 0..20, cx),
            "the original was a frame behind the edit"
        );
        assert_eq!(
            cx.update(|_, cx| view.read(cx).late.get()),
            late,
            "the end of the frame had to ask the original again: it was a frame behind the edit"
        );
    }

    /// A pane that wraps again pads the other by the next frame (D673): the
    /// original is laid out first, against the result's rows before they
    /// moved, and the look at the end of the frame asks it again. Without
    /// that look nothing asks it, and it stays padded against rows that are
    /// gone: red.
    #[gpui::test]
    fn a_rewrap_pads_the_other_pane_by_the_next_frame(cx: &mut TestAppContext) {
        let (original, result) = rewritten();
        let (view, cx) = window_over(cx, &original, &result, unwrapped());
        let late = cx.update(|_, cx| view.read(cx).late.get());
        cx.update(|window, cx| {
            let pane = view.read(cx).result.clone();
            pane.update(cx, |pane, cx| {
                pane.toggle(result::View::SoftWrap, window, cx)
            });
        });
        settle(cx);
        let pairs = (0..30).map(|line| (line, if line < 15 { line } else { line + 1 }));
        let (left, right): (Vec<usize>, Vec<usize>) = pairs.unzip();
        assert_eq!(
            starts(&view, Side::Original, left, cx),
            starts(&view, Side::Result, right, cx)
        );
        // The original, laid out first, was caught at the end of the frame:
        // the frame of lag D673 owns to.
        assert!(cx.update(|_, cx| view.read(cx).late.get()) > late);
    }

    /// Padded, the two panes have the same rows and scroll at one offset
    /// (D672): the original leads the result there and the result the
    /// original, and neither leads back.
    #[gpui::test]
    fn padded_panes_scroll_at_one_offset(cx: &mut TestAppContext) {
        let (original, result) = rewritten();
        let (view, cx) = window_over(cx, &original, &result, wrapped());
        let height = line_height(&view, cx);

        wheel(&view, Side::Original, -(20.0 * height), cx);
        assert_eq!(offsets(&view, cx), (-(20.0 * height), -(20.0 * height)));

        wheel(&view, Side::Result, -(10.0 * height), cx);
        assert_eq!(offsets(&view, cx), (-(30.0 * height), -(30.0 * height)));
        assert_eq!(leads(&view, cx), (1, 1));
    }

    /// A line far below what either pane has laid out stands level at once
    /// (D672, which takes back D384's estimate): padded, a row's place is
    /// its index, laid out or not.
    #[gpui::test]
    fn a_line_far_below_stands_level_at_once(cx: &mut TestAppContext) {
        let (original, result) = rewritten();
        let (view, cx) = window_over(cx, &original, &result, wrapped());
        let height = line_height(&view, cx);
        let far = starts(&view, Side::Original, [28], cx)[0];
        wheel(&view, Side::Original, -(far as f32 * height), cx);
        let top = |side, line, cx: &mut gpui::VisualTestContext| {
            cx.update(|_, cx| {
                let editor = view.read(cx).editor(side, cx);
                let bounds = editor.read(cx).row_bounds(line);
                bounds.map(|bounds| bounds.origin.y)
            })
        };
        let left = top(Side::Original, 28, cx).expect("laid out");
        assert_eq!(top(Side::Result, 29, cx), Some(left));
    }

    /// Two panes moved in one frame end where the result put them (D392),
    /// padded too: both turned before a frame is drawn, the result is looked
    /// at first and the original's own move is only noted.
    #[gpui::test]
    fn two_padded_panes_moved_in_one_frame_end_where_the_result_put_them(cx: &mut TestAppContext) {
        use gpui::InputEvent as _;

        let (original, result) = rewritten();
        let (view, cx) = window_over(cx, &original, &result, wrapped());
        let height = line_height(&view, cx);
        let leads_before = leads(&view, cx);
        let over = |side: Side, cx: &mut gpui::VisualTestContext| {
            cx.update(|_, cx| {
                let editor = view.read(cx).editor(side, cx);
                editor.read(cx).input_bounds().center()
            })
        };
        let (right, left) = (over(Side::Result, cx), over(Side::Original, cx));
        let turn = |at: gpui::Point<Pixels>, pixels: f32| {
            gpui::ScrollEvent {
                position: at,
                delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.0), px(pixels))),
                ..Default::default()
            }
            .to_platform_input()
        };
        cx.update(|window, cx| {
            window.dispatch_event(turn(right, -(20.0 * height)), cx);
            window.dispatch_event(turn(left, -(50.0 * height)), cx);
        });
        settle(cx);
        assert_eq!(
            offsets(&view, cx),
            (-(20.0 * height), -(20.0 * height)),
            "the panes did not end where the result put them"
        );
        assert_eq!(leads(&view, cx).0, leads_before.0, "the original led");
    }

    // -- the original's » puts a paragraph back -------------------------

    /// Eight paragraphs, and the same with the third and the sixth
    /// rewritten — each its own changed passage, paired with its rewrite.
    fn two_rewritten() -> (String, String) {
        let original = paragraphs(0, 8, 40);
        let mut lines: Vec<String> = original.lines().map(|line| format!("{line}\n")).collect();
        lines[2] = format!("2 {}\n", "longer ".repeat(50));
        lines[5] = format!("5 {}\n", "other ".repeat(30));
        (original, lines.concat())
    }

    /// `result` with its line `row` swapped for the original's line `row`.
    fn with_line(result: &str, original: &str, row: usize) -> String {
        let mut lines: Vec<&str> = result.split_inclusive('\n').collect();
        lines[row] = original.split_inclusive('\n').nth(row).expect("the line");
        lines.concat()
    }

    /// Where the original's `»` beside `row` is pressed: the middle of the
    /// window's cell for it — held against what the library says on its
    /// own: within the row's bounds as painted, every wrapped line of it,
    /// within the gutter, and over the icons' column beside that row.
    fn revert_marker(
        view: &Entity<CompareView>,
        row: usize,
        cx: &mut gpui::VisualTestContext,
    ) -> gpui::Point<Pixels> {
        cx.update(|_, cx| {
            let view = view.read(cx);
            let cell = view.revert_cell(row, cx).expect("the row's » is laid out");
            let state = view.original.read(cx);
            let rows = state.row_bounds(row).expect("the row is laid out");
            let gutter = gutter_beside(state, row).expect("the original has a gutter");
            assert!(
                cell.top() == rows.top() && cell.bottom() == rows.bottom(),
                "the » of row {row} at {cell:?} is not beside its row at {rows:?}"
            );
            assert!(
                cell.left() >= gutter.left() && cell.right() <= gutter.right() + px(1.0),
                "the » of row {row} at {cell:?} is outside the gutter at {gutter:?}"
            );
            let at = cell.center();
            let hit = state.hit_test(at).expect("over the original");
            assert_eq!(gutter_column(&hit), Some(GutterColumn::Icons));
            assert_eq!(hit.row, Some(row));
            assert!(!hit.spacer);
            at
        })
    }

    /// A press and a release of the left button at `at`.
    fn click(at: gpui::Point<Pixels>, cx: &mut gpui::VisualTestContext) {
        use gpui::Modifiers;
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
    }

    /// The rows the latest comparison marks on the original.
    fn removed_now(view: &Entity<CompareView>, cx: &mut gpui::VisualTestContext) -> Vec<u32> {
        cx.update(|_, cx| view.read(cx).diff.removed_rows())
    }

    /// The original's marker is the button: a `»` from the shipped glyphs,
    /// in the original's red, on every row the result does not have — and
    /// the result keeps its `+`.
    #[gpui::test]
    fn the_original_s_marker_is_the_revert_button(cx: &TestAppContext) {
        cx.update(gpui_component::init);
        cx.update(|cx| {
            let marked = |side| {
                Marks::new(vec![1, 3], side)
                    .line_decorations(0..5, cx)
                    .into_iter()
                    .map(|mark| {
                        let icon = mark
                            .gutter_icon()
                            .map(|(icon, color)| (icon.clone(), color));
                        (mark.row(), icon)
                    })
                    .collect::<Vec<_>>()
            };
            let button = (
                SharedString::from("icons/angles-right.svg"),
                cx.theme().danger,
            );
            assert_eq!(
                marked(Side::Original),
                [(1, Some(button.clone())), (3, Some(button))]
            );
            let plus = (SharedString::from("icons/plus.svg"), cx.theme().success);
            assert_eq!(
                marked(Side::Result),
                [(1, Some(plus.clone())), (3, Some(plus))]
            );
            for side in [Side::Original, Side::Result] {
                assert!(
                    Marks::new(vec![1], side).has_gutter_icons(),
                    "the {side:?} pane's icons would not be painted"
                );
            }
        });
        use gpui::AssetSource as _;
        for glyph in ["icons/angles-right.svg", "icons/plus.svg"] {
            assert!(
                crate::assets::WipemarkAssets
                    .load(glyph)
                    .ok()
                    .flatten()
                    .is_some(),
                "{glyph} is not among the shipped glyphs"
            );
        }
    }

    /// The owner's ask: a click on the `»` beside a changed paragraph of
    /// the original puts exactly that paragraph back in the result — the
    /// other rewritten one stays rewritten, and the pair it was no longer
    /// marked — as one edit, which one Undo takes back, marks and all.
    /// Ignore the row the press is beside — revert the first changed one —
    /// and the third paragraph comes back instead of the sixth: red.
    #[gpui::test]
    fn the_revert_marker_puts_back_its_paragraph_and_nothing_else(cx: &mut TestAppContext) {
        let (original, result) = two_rewritten();
        let (view, cx) = window_over(cx, &original, &result, wrapped());
        assert_eq!(removed_now(&view, cx), [2, 5]);

        let at = revert_marker(&view, 5, cx);
        click(at, cx);
        assert_eq!(
            panes_of(&view, cx).1,
            with_line(&result, &original, 5),
            "the press did not put back the sixth paragraph, and it alone"
        );
        settle(cx);
        assert_eq!(
            removed_now(&view, cx),
            [2],
            "the reverted pair is still marked"
        );
        assert_eq!(cx.update(|_, cx| view.read(cx).diff.added_rows()), [2]);

        cx.update(|window, cx| {
            let pane = view.read(cx).result.clone();
            pane.update(cx, |pane, cx| {
                pane.perform(result::Command::Undo, window, cx)
            });
        });
        cx.run_until_parked();
        assert_eq!(
            panes_of(&view, cx).1,
            result,
            "one Undo did not take it back"
        );
        settle(cx);
        assert_eq!(removed_now(&view, cx), [2, 5]);
    }

    /// The `»` stands beside its own paragraph, wrapped over several rows
    /// and padded level, with the panes scrolled far down — and a press
    /// there puts back that paragraph. Placed by the row map of the top of
    /// the document, the cell would miss the row by the scroll: red.
    #[gpui::test]
    fn the_revert_marker_stands_on_its_paragraph_wrapped_and_scrolled(cx: &mut TestAppContext) {
        let original = paragraphs(0, 30, 40);
        let mut lines: Vec<String> = original.lines().map(|line| format!("{line}\n")).collect();
        for row in [3, 10, 20] {
            lines[row] = format!("{row} {}\n", "longer ".repeat(60));
        }
        let result = lines.concat();
        let (view, cx) = window_over(cx, &original, &result, wrapped());
        let (rows, _) = rows_of(&view, Side::Original, 20, cx);
        assert!(rows > 1, "the paragraph did not wrap");

        let height = line_height(&view, cx);
        cx.update(|_, cx| {
            let to = gpui::point(px(0.0), px(-(120.0 * height)));
            let original = view.read(cx).original.clone();
            original.update(cx, |state, cx| state.set_scroll_offset(to, cx));
        });
        settle(cx);
        assert!(
            cx.update(|_, cx| view.read(cx).original.read(cx).row_bounds(3).is_none()),
            "the panes did not scroll past the fourth paragraph"
        );

        let at = revert_marker(&view, 20, cx);
        click(at, cx);
        assert_eq!(panes_of(&view, cx).1, with_line(&result, &original, 20));
        settle(cx);
        assert_eq!(removed_now(&view, cx), [3, 10]);
    }

    /// A press on a changed row's line number is the editor's, as before:
    /// the caret goes to that row of the original and the result is not
    /// touched — and a move there puts no button under the pointer, while
    /// one over the `»` does. Take the column out of `revert_row_at` and
    /// the line number reverts the paragraph: red.
    #[gpui::test]
    fn a_press_on_a_line_number_is_still_the_editor_s(cx: &mut TestAppContext) {
        let (original, result) = two_rewritten();
        let (view, cx) = window_over(cx, &original, &result, wrapped());
        let number = cx.update(|_, cx| {
            let state = view.read(cx).original.read(cx);
            let gutter = gutter_beside(state, 5).expect("a gutter");
            let y = gutter.top() + gutter.size.height / 2.0;
            (0..)
                .map(|step| gutter.left() + px(step as f32))
                .take_while(|&x| x < gutter.right())
                .map(|x| gpui::point(x, y))
                .find(|&at| {
                    state
                        .hit_test(at)
                        .is_some_and(|hit| gutter_column(&hit) == Some(GutterColumn::LineNumbers))
                })
                .expect("the row's line number")
        });

        cx.simulate_mouse_move(number, None, gpui::Modifiers::none());
        cx.run_until_parked();
        assert_eq!(cx.update(|_, cx| view.read(cx).reverting), None);

        click(number, cx);
        assert_eq!(panes_of(&view, cx).1, result, "a line number reverted");
        let (line, focused) = cx.update(|window, cx| {
            let state = view.read(cx).original.read(cx);
            (
                state.cursor_position().line,
                state.focus_handle(cx).is_focused(window),
            )
        });
        assert_eq!(line, 5, "the caret did not go to the line pressed");
        assert!(focused, "the press did not reach the original");

        let at = revert_marker(&view, 2, cx);
        cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
        cx.run_until_parked();
        assert_eq!(
            cx.update(|_, cx| view.read(cx).reverting.map(|(row, _)| row)),
            Some(2),
            "the » under the pointer is not the button"
        );
    }

    // -- the menu on a line number ----------------------------------------

    /// The editor of `side`'s pane.
    fn editor_of(view: &Entity<CompareView>, side: Side, cx: &App) -> Entity<EditorState> {
        let view = view.read(cx);
        match side {
            Side::Original => view.original.clone(),
            Side::Result => view.result.read(cx).state().clone(),
        }
    }

    /// A point on `row`'s line number in `side`'s pane — the first the
    /// editor's own hit test puts in the line numbers' column, halfway
    /// down the row.
    fn line_number(
        view: &Entity<CompareView>,
        side: Side,
        row: usize,
        cx: &mut gpui::VisualTestContext,
    ) -> gpui::Point<Pixels> {
        cx.update(|_, cx| {
            let editor = editor_of(view, side, cx);
            let state = editor.read(cx);
            let gutter = gutter_beside(state, row).expect("a gutter");
            let y = gutter.top() + gutter.size.height / 2.0;
            (0..)
                .map(|step| gutter.left() + px(step as f32))
                .take_while(|&x| x < gutter.right())
                .map(|x| gpui::point(x, y))
                .find(|&at| {
                    state.hit_test(at).is_some_and(|hit| {
                        gutter_column(&hit) == Some(GutterColumn::LineNumbers)
                            && hit.row == Some(row)
                    })
                })
                .expect("the row's line number")
        })
    }

    /// A point in `row`'s text in `side`'s pane, beside the gutter — on
    /// whichever side of it the pane's text is.
    fn in_the_text(
        view: &Entity<CompareView>,
        side: Side,
        row: usize,
        cx: &mut gpui::VisualTestContext,
    ) -> gpui::Point<Pixels> {
        cx.update(|_, cx| {
            let editor = editor_of(view, side, cx);
            let state = editor.read(cx);
            let gutter = gutter_beside(state, row).expect("a gutter");
            let y = gutter.top() + px(4.0);
            [gutter.right() + px(24.0), gutter.left() - px(24.0)]
                .map(|x| gpui::point(x, y))
                .into_iter()
                .find(|&at| {
                    state.hit_test(at).is_some_and(|hit| {
                        matches!(hit.area, InputHitArea::Text { .. }) && hit.row == Some(row)
                    })
                })
                .expect("the row's text beside the gutter")
        })
    }

    /// What the line-number menu offers for a right-click at `at` on
    /// `side`'s pane — read off the editor's hit test there, as the
    /// library hands it to the builder.
    fn offered(
        view: &Entity<CompareView>,
        side: Side,
        at: gpui::Point<Pixels>,
        cx: &mut gpui::VisualTestContext,
    ) -> Vec<LineItem> {
        cx.update(|_, cx| {
            let hit = editor_of(view, side, cx).read(cx).hit_test(at);
            view.read(cx).line_items(side, hit, cx)
        })
    }

    /// A right-click at `at`, the menu it opens left open, then `keys` to
    /// it — `down` to an item, `enter` to choose it.
    fn right_click_and(at: gpui::Point<Pixels>, keys: &str, cx: &mut gpui::VisualTestContext) {
        use gpui::Modifiers;
        cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
        cx.run_until_parked();
        cx.simulate_keystrokes(keys);
        cx.run_until_parked();
    }

    /// A right-click at `at` on `side`'s line number, then the `n`th item
    /// of ours (from 1) chosen. Where the menu is gpui-kit's in-window
    /// popup it is driven by the keyboard; on macOS and Windows it is the
    /// system's own menu, which a test cannot drive, so the item offered
    /// there is dispatched from the pane's editor, as the menu would.
    fn choose(
        view: &Entity<CompareView>,
        side: Side,
        at: gpui::Point<Pixels>,
        n: usize,
        cx: &mut gpui::VisualTestContext,
    ) {
        if cfg!(any(target_os = "macos", target_os = "windows")) {
            let item = offered(view, side, at, cx)[n - 1];
            cx.update(|window, cx| {
                let focus = editor_of(view, side, cx).read(cx).focus_handle(cx);
                focus.focus(window, cx);
                window.dispatch_action(item.action(), cx);
            });
            cx.run_until_parked();
        } else {
            right_click_and(at, &format!("{}enter", "down ".repeat(n)), cx);
        }
    }

    /// The `row`th line of `text`, without its line ending.
    fn line_of(text: &str, row: usize) -> String {
        text.lines().nth(row).expect("the line").to_owned()
    }

    /// The owner's ask: a right-click on a changed paragraph's line number
    /// in the original opens a menu for that paragraph, whose first item
    /// puts exactly that paragraph back in the result — the other rewrite
    /// stays — as one edit one Undo takes back. A kept paragraph's number
    /// offers its Copy alone; the text offers nothing of ours. Read the
    /// row one off, or drop the column filter, and this goes red.
    #[gpui::test]
    fn a_line_number_s_menu_puts_back_its_paragraph(cx: &mut TestAppContext) {
        let (original, result) = two_rewritten();
        let (view, cx) = window_over(cx, &original, &result, wrapped());
        assert_eq!(removed_now(&view, cx), [2, 5]);

        let number = line_number(&view, Side::Original, 5, cx);
        assert_eq!(
            offered(&view, Side::Original, number, cx),
            [LineItem::PutBack(5), LineItem::Copy(Side::Original, 5)]
        );
        let kept = line_number(&view, Side::Original, 4, cx);
        assert_eq!(
            offered(&view, Side::Original, kept, cx),
            [LineItem::Copy(Side::Original, 4)]
        );
        let text = in_the_text(&view, Side::Original, 5, cx);
        assert_eq!(offered(&view, Side::Original, text, cx), []);

        choose(&view, Side::Original, number, 1, cx);
        assert_eq!(
            panes_of(&view, cx).1,
            with_line(&result, &original, 5),
            "the menu did not put back the sixth paragraph, and it alone"
        );
        settle(cx);
        assert_eq!(
            removed_now(&view, cx),
            [2],
            "the reverted pair is still marked"
        );

        cx.update(|window, cx| {
            let pane = view.read(cx).result.clone();
            pane.update(cx, |pane, cx| {
                pane.perform(result::Command::Undo, window, cx)
            });
        });
        cx.run_until_parked();
        assert_eq!(
            panes_of(&view, cx).1,
            result,
            "one Undo did not take it back"
        );
        settle(cx);
        assert_eq!(removed_now(&view, cx), [2, 5]);
    }

    /// The result's line number of a rewrite offers the paragraph of the
    /// original it stands beside: put back over it, from this side — the
    /// same edit the original's menu makes — or copied. A line the result
    /// kept offers its own Copy. Map the result's row to the original's by
    /// the row itself rather than its pair, and the wrong paragraph comes
    /// back: red.
    #[gpui::test]
    fn the_result_s_line_number_puts_the_original_back(cx: &mut TestAppContext) {
        let original = paragraphs(0, 8, 40);
        let mut lines: Vec<String> = original.lines().map(|line| format!("{line}\n")).collect();
        // The fourth paragraph taken out: the result's rows below it are
        // one less than the original's they pair with.
        lines.remove(3);
        lines[4] = format!("5 {}\n", "other ".repeat(30));
        let result = lines.concat();
        let (view, cx) = window_over(cx, &original, &result, wrapped());
        assert_eq!(cx.update(|_, cx| view.read(cx).diff.partner_of(4)), Some(5));

        let number = line_number(&view, Side::Result, 4, cx);
        assert_eq!(
            offered(&view, Side::Result, number, cx),
            [LineItem::PutOriginalBack(5), LineItem::CopyOriginal(5)]
        );
        let kept = line_number(&view, Side::Result, 1, cx);
        assert_eq!(
            offered(&view, Side::Result, kept, cx),
            [LineItem::Copy(Side::Result, 1)]
        );

        choose(&view, Side::Result, number, 2, cx);
        assert_eq!(
            cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text())),
            Some(line_of(&original, 5)),
            "Copy the original paragraph copied something else"
        );
        assert_eq!(panes_of(&view, cx).1, result, "a Copy edited the result");

        choose(&view, Side::Result, number, 1, cx);
        let mut back = lines.clone();
        back[4] = format!("{}\n", line_of(&original, 5));
        assert_eq!(
            panes_of(&view, cx).1,
            back.concat(),
            "the original paragraph did not come back over its rewrite"
        );
        settle(cx);
        assert_eq!(
            removed_now(&view, cx),
            [3],
            "only the paragraph taken out is left"
        );
    }

    /// Copy this paragraph puts the paragraph clicked on on the clipboard,
    /// its line ending left off, and touches neither pane — from either.
    #[gpui::test]
    fn copy_this_paragraph_copies_the_line_clicked(cx: &mut TestAppContext) {
        let (original, result) = two_rewritten();
        let (view, cx) = window_over(cx, &original, &result, wrapped());
        let clipboard = |cx: &mut gpui::VisualTestContext| {
            cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
        };

        let kept = line_number(&view, Side::Original, 4, cx);
        choose(&view, Side::Original, kept, 1, cx);
        assert_eq!(clipboard(cx), Some(line_of(&original, 4)));

        let changed = line_number(&view, Side::Original, 2, cx);
        choose(&view, Side::Original, changed, 2, cx);
        assert_eq!(clipboard(cx), Some(line_of(&original, 2)));

        let theirs = line_number(&view, Side::Result, 7, cx);
        choose(&view, Side::Result, theirs, 1, cx);
        assert_eq!(clipboard(cx), Some(line_of(&result, 7)));
        assert_eq!(panes_of(&view, cx), (original, result));
    }

    /// A right-click in the text opens the library's own menu, as before:
    /// nothing of ours above it, so its first item on the read-only
    /// original is Select All, and on the result Paste. Let the text hand
    /// the builder its row and the original's first item puts the paragraph
    /// back instead: red.
    #[gpui::test]
    #[cfg_attr(
        any(target_os = "macos", target_os = "windows"),
        ignore = "the menu is the system's own there, which a test cannot read"
    )]
    fn a_right_click_in_the_text_keeps_the_library_s_menu(cx: &mut TestAppContext) {
        let (original, result) = two_rewritten();
        let (view, cx) = window_over(cx, &original, &result, wrapped());

        let text = in_the_text(&view, Side::Original, 5, cx);
        right_click_and(text, "down enter", cx);
        assert_eq!(
            panes_of(&view, cx).1,
            result,
            "the text's menu put something back"
        );
        let selected = cx.update(|_, cx| view.read(cx).original.read(cx).selected_range());
        assert_eq!(
            selected,
            0..original.len(),
            "the first item was not Select All"
        );

        cx.update(|_, cx| cx.write_to_clipboard(gpui::ClipboardItem::new_string("pasted".into())));
        let theirs = in_the_text(&view, Side::Result, 5, cx);
        assert_eq!(offered(&view, Side::Result, theirs, cx), []);
        right_click_and(theirs, "down enter", cx);
        let now = panes_of(&view, cx).1;
        assert!(
            now.contains("pasted") && now.len() == result.len() + "pasted".len(),
            "the first item of the result's text menu was not Paste"
        );
    }

    /// The original's `»`, as pictures: the window on seven short
    /// paragraphs, three of them rewritten, wrapped and padded level, with
    /// the pointer on the `»` of the `WIPEMARK_COMPARE_REVERT`th changed
    /// paragraph (the second by default) and its tooltip up —
    /// `revert.png` — and then pressed, that paragraph put back and its pair
    /// no longer marked — `revert-after.png` — into `WIPEMARK_COMPARE_SHOTS`,
    /// in the dark theme with `WIPEMARK_COMPARE_DARK`. Ignored for the reason
    /// `compare_screenshots` is; `scripts/verify/e7-11/shots.sh` runs it
    /// with `REVERT=1`.
    ///
    /// With `WIPEMARK_COMPARE_MENU` instead: the same window right-clicked
    /// on that paragraph's line number in the original, its menu open —
    /// `compare-line-menu-light.png` or `-dark.png` — and where the gutter
    /// and the menu stand, as an ImageMagick geometry, in
    /// `compare-line-menu-<theme>.crop` (`MENU=1` in the script). On Linux
    /// the menu is the library's drawn fallback, a `PopupMenu` in the
    /// window; on macOS and Windows the library hands the same items to the
    /// system's menu, which no picture of the window holds.
    #[test]
    #[ignore]
    fn compare_revert_screenshots() {
        use gpui::{AppContext as _, HeadlessAppContext, Modifiers, PlatformInput};

        let out = std::path::PathBuf::from(
            std::env::var("WIPEMARK_COMPARE_SHOTS").expect("WIPEMARK_COMPARE_SHOTS"),
        );
        let which: usize = std::env::var("WIPEMARK_COMPARE_REVERT")
            .ok()
            .and_then(|which| which.parse().ok())
            .unwrap_or(2);
        let dark = std::env::var_os("WIPEMARK_COMPARE_DARK").is_some();
        let kept = [
            "The harbour was quiet in the early hours, before the first ferry left. Gulls \
             stood on the posts of the old pier and watched the water.",
            "The café by the slipway opened its shutters, and the smell of coffee drifted \
             out across the square.",
            "The harbour master counted the boats twice and wrote the total on a board by \
             the door.",
            "By noon the market was empty again, and only the gulls were left to argue over \
             what had been dropped.",
        ];
        let changed = [
            (
                "Fishing boats came in one by one and tied up along the old stone wall. The \
                 tide turned just after nine, and the water began to creep up the wall.",
                "Fishing boats arrived one after another and moored along the ancient stone \
                 wall. The tide turned shortly after nine, and the water started to climb.",
            ),
            (
                "Two men argued about a net that had been mended badly the week before. \
                 Neither of them would admit who had done the mending.",
                "Two men quarrelled over a net that had been repaired poorly the previous \
                 week. Neither would confess to having carried out the repair.",
            ),
            (
                "It was, everyone agreed later, a good morning for the whole town.",
                "Everyone agreed afterwards that it had been a fine morning for the whole town.",
            ),
        ];
        let text = |rewritten: bool| {
            let pick =
                |pair: &(&'static str, &'static str)| if rewritten { pair.1 } else { pair.0 };
            [
                kept[0],
                pick(&changed[0]),
                kept[1],
                pick(&changed[1]),
                kept[2],
                pick(&changed[2]),
                kept[3],
            ]
            .map(|paragraph| format!("{paragraph}\n"))
            .join("\n")
        };
        let original = text(false);
        let rewritten = text(true);
        std::fs::create_dir_all(&out).expect("the folder");

        let mut cx = crate::footage::context();
        cx.update(gpui_component::init);
        let comparison = Comparison {
            wrap: true,
            autosave: false,
            ..Comparison::default()
        };
        let slot: Rc<std::cell::RefCell<Option<Entity<CompareView>>>> = Rc::default();
        let held = slot.clone();
        let subject = of(Handed::Text(original));
        let window = cx
            .open_window(size(px(1100.0), px(640.0)), move |window, cx| {
                if dark {
                    crate::theme::ThemePreference::Dark.apply(Some(window), cx);
                }
                let view = cx
                    .new(|cx| CompareView::new(subject, comparison, None, None, None, window, cx));
                *held.borrow_mut() = Some(view.clone());
                cx.new(|cx| Root::new(view, window, cx))
            })
            .expect("a window");
        let any: gpui::AnyWindowHandle = window.into();
        let view = slot.take().expect("the view");
        let frame = |cx: &mut HeadlessAppContext| {
            for _ in 0..4 {
                cx.run_until_parked();
                cx.advance_clock(Duration::from_millis(400));
                cx.update_window(any, |_, window, cx| window.draw(cx).clear(cx))
                    .expect("drawn");
            }
        };
        let send = |cx: &mut HeadlessAppContext, input: PlatformInput| {
            cx.update_window(any, |_, window, cx| {
                window.dispatch_event(input, cx);
            })
            .expect("dispatched");
        };
        let save = |cx: &mut HeadlessAppContext, file: &str| {
            let image = cx.capture_screenshot(any).expect("a picture");
            let path = out.join(file);
            let writer = std::io::BufWriter::new(std::fs::File::create(&path).expect("file"));
            let mut encoder = png::Encoder::new(writer, image.width(), image.height());
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            encoder
                .write_header()
                .and_then(|mut png| png.write_image_data(image.as_raw()))
                .expect("written");
            eprintln!("{}", path.display());
        };
        frame(&mut cx);
        cx.update_window(any, |_, window, cx| {
            let pane = view.read(cx).result.clone();
            pane.update(cx, |pane, cx| pane.set_text(&rewritten, window, cx));
        })
        .expect("the rewrite");
        frame(&mut cx);

        let (row, at) = cx
            .update_window(any, |_, _, cx| {
                let view = view.read(cx);
                let row = view.diff.removed_rows()[which - 1] as usize;
                let cell = view.revert_cell(row, cx).expect("the » is laid out");
                // On the button's first line, where the `»` is drawn.
                let line = view.original.read(cx).line_height().unwrap_or(px(20.0));
                (row, gpui::point(cell.center().x, cell.top() + line / 2.0))
            })
            .expect("the button");
        eprintln!("the » of row {row}, at {at:?}");
        if std::env::var_os("WIPEMARK_COMPARE_MENU").is_some() {
            let (number, gutter) = cx
                .update_window(any, |_, _, cx| {
                    let view = view.read(cx);
                    let state = view.original.read(cx);
                    let gutter = gutter_beside(state, row).expect("a gutter");
                    let line = state.line_height().unwrap_or(px(20.0));
                    let y = gutter.top() + line / 2.0;
                    let number = (0..)
                        .map(|step| gutter.left() + px(step as f32))
                        .take_while(|&x| x < gutter.right())
                        .map(|x| gpui::point(x, y))
                        .filter(|&at| {
                            state.hit_test(at).is_some_and(|hit| {
                                gutter_column(&hit) == Some(GutterColumn::LineNumbers)
                                    && hit.row == Some(row)
                            })
                        })
                        .last()
                        .expect("the row's line number");
                    (number, gutter)
                })
                .expect("the line number");
            eprintln!("the line number of row {row}, at {number:?}");
            send(
                &mut cx,
                PlatformInput::MouseDown(gpui::MouseDownEvent {
                    button: MouseButton::Right,
                    position: number,
                    modifiers: Modifiers::default(),
                    click_count: 1,
                    first_mouse: false,
                }),
            );
            send(
                &mut cx,
                PlatformInput::MouseUp(gpui::MouseUpEvent {
                    button: MouseButton::Right,
                    position: number,
                    modifiers: Modifiers::default(),
                    click_count: 1,
                }),
            );
            frame(&mut cx);
            frame(&mut cx);
            let theme = if dark { "dark" } else { "light" };
            save(&mut cx, &format!("compare-line-menu-{theme}.png"));
            // The gutter with the paragraph's rows and the menu beside it,
            // in the picture's pixels (the window at scale 2).
            let scale = 2.0;
            let (left, top) = (f32::from(gutter.left()) - 120.0, f32::from(number.y) - 40.0);
            let (width, height) = (f32::from(number.x) - left + 280.0, 270.0);
            let geometry = format!(
                "{}x{}+{}+{}",
                (width * scale) as u32,
                (height * scale) as u32,
                (left.max(0.0) * scale) as u32,
                (top.max(0.0) * scale) as u32
            );
            std::fs::write(
                out.join(format!("compare-line-menu-{theme}.crop")),
                &geometry,
            )
            .expect("the crop");
            return;
        }
        let moved = gpui::MouseMoveEvent {
            position: at,
            pressed_button: None,
            modifiers: Modifiers::default(),
        };
        send(&mut cx, PlatformInput::MouseMove(moved.clone()));
        frame(&mut cx);
        send(&mut cx, PlatformInput::MouseMove(moved));
        frame(&mut cx);
        save(&mut cx, "revert.png");

        send(
            &mut cx,
            PlatformInput::MouseDown(gpui::MouseDownEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }),
        );
        send(
            &mut cx,
            PlatformInput::MouseUp(gpui::MouseUpEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::default(),
                click_count: 1,
            }),
        );
        frame(&mut cx);
        frame(&mut cx);
        save(&mut cx, "revert-after.png");
    }

    /// The visual check of E7-11 (the coordinator's task, 2026-10-12): the
    /// window on `fixtures/compare/long-paragraphs/` — the original, and the
    /// rewrite put in the result — drawn by GPUI's own renderer to a picture,
    /// with no display: long lines unwrapped; only the result wrapped, as the
    /// window was before E7-11; and both wrapped and padded level (D670).
    /// Ignored: it needs a GPU adapter (lavapipe in the container) and writes
    /// `unwrapped.png`, `result-wrapped.png` and `padded.png`, at the top and
    /// then with the original scrolled `WIPEMARK_COMPARE_SCROLL` lines down and
    /// the result placed by the window's own scrolling together, into the
    /// folder `WIPEMARK_COMPARE_SHOTS` names; in the dark theme with
    /// `WIPEMARK_COMPARE_DARK` set. `scripts/verify/e7-11/shots.sh` runs it, on
    /// Linux and on macOS (`crate::footage`, D848).
    #[test]
    #[ignore]
    fn compare_screenshots() {
        use gpui::{AppContext as _, HeadlessAppContext};

        let out = std::path::PathBuf::from(
            std::env::var("WIPEMARK_COMPARE_SHOTS").expect("WIPEMARK_COMPARE_SHOTS"),
        );
        let lines_down: f32 = std::env::var("WIPEMARK_COMPARE_SCROLL")
            .ok()
            .and_then(|lines| lines.parse().ok())
            .unwrap_or(40.0);
        let dark = std::env::var_os("WIPEMARK_COMPARE_DARK").is_some();
        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/compare/long-paragraphs");
        let original = std::fs::read_to_string(fixture.join("original.txt")).expect("original");
        let rewritten = std::fs::read_to_string(fixture.join("rewritten.txt")).expect("rewrite");
        std::fs::create_dir_all(&out).expect("the folder");

        for (name, wrap, padded) in [
            ("unwrapped", false, false),
            ("result-wrapped", true, false),
            ("padded", true, true),
        ] {
            let mut cx = crate::footage::context();
            cx.update(gpui_component::init);
            let comparison = Comparison {
                wrap: padded,
                // The pasted rewrite would be saved as a clean, which needs
                // the application's line: not this picture's business.
                autosave: false,
                ..Comparison::default()
            };
            let slot: Rc<std::cell::RefCell<Option<Entity<CompareView>>>> = Rc::default();
            let held = slot.clone();
            let subject = of(Handed::Text(original.clone()));
            let window = cx
                .open_window(size(px(1400.0), px(820.0)), move |window, cx| {
                    if dark {
                        crate::theme::ThemePreference::Dark.apply(Some(window), cx);
                    }
                    let view = cx.new(|cx| {
                        CompareView::new(subject, comparison, None, None, None, window, cx)
                    });
                    *held.borrow_mut() = Some(view.clone());
                    cx.new(|cx| Root::new(view, window, cx))
                })
                .expect("a window");
            let any: gpui::AnyWindowHandle = window.into();
            let view = slot.take().expect("the view");
            let frame = |cx: &mut HeadlessAppContext| {
                for _ in 0..4 {
                    cx.run_until_parked();
                    cx.advance_clock(Duration::from_millis(400));
                    cx.update_window(any, |_, window, cx| window.draw(cx).clear(cx))
                        .expect("drawn");
                }
            };
            frame(&mut cx);
            cx.update_window(any, |_, window, cx| {
                let pane = view.read(cx).result.clone();
                pane.update(cx, |pane, cx| {
                    pane.set_text(&rewritten, window, cx);
                    if wrap && !padded {
                        // The window before E7-11: the result's own button.
                        pane.set_soft_wrap(true, window, cx);
                    }
                });
            })
            .expect("the rewrite");
            frame(&mut cx);
            let save = |cx: &mut HeadlessAppContext, file: String| {
                let image = cx.capture_screenshot(any).expect("a picture");
                let path = out.join(file);
                let writer = std::io::BufWriter::new(std::fs::File::create(&path).expect("file"));
                let mut encoder = png::Encoder::new(writer, image.width(), image.height());
                encoder.set_color(png::ColorType::Rgba);
                encoder.set_depth(png::BitDepth::Eight);
                encoder
                    .write_header()
                    .and_then(|mut png| png.write_image_data(image.as_raw()))
                    .expect("written");
                eprintln!("{}", path.display());
            };
            save(&mut cx, format!("{name}.png"));
            cx.update_window(any, |_, _, cx| {
                view.update(cx, |view, cx| {
                    let height = view
                        .editor(Side::Original, cx)
                        .read(cx)
                        .line_height()
                        .map_or(20.0, f32::from);
                    let to = gpui::point(px(0.0), px(-(lines_down * height)));
                    view.editor(Side::Original, cx)
                        .update(cx, |state, cx| state.set_scroll_offset(to, cx));
                });
            })
            .expect("scrolled");
            frame(&mut cx);
            save(&mut cx, format!("{name}-scrolled.png"));
        }
    }

    // -- saving an edited result (E7-9) ---------------------------------

    use crate::retention::{Destination, Homes};
    use crate::settings::Preferences;

    /// A window on `subject` that can save: the application's line of
    /// cleans over preferences whose folders are `scratch`'s — made before
    /// the window, as `main` makes it before any window opens — and the
    /// window opened as row `key`'s with `link` back to it, or, with
    /// neither, as `--compare=` opens one.
    fn saving_window<'a>(
        cx: &'a mut TestAppContext,
        scratch: &Scratch,
        subject: Subject,
        comparison: Comparison,
        key: Option<u64>,
        link: Option<Link>,
    ) -> (
        Entity<CompareView>,
        Entity<Preferences>,
        &'a mut gpui::VisualTestContext,
    ) {
        cx.update(gpui_component::init);
        cx.update(init);
        cx.update(dialog::init);
        let homes = Homes {
            results: scratch.0.join("results"),
            kept: scratch.0.join("kept"),
        };
        type Held = (Entity<CompareView>, Entity<Preferences>);
        let slot: Rc<std::cell::RefCell<Option<Held>>> = Rc::default();
        let held = slot.clone();
        let (_, cx) = cx.add_window_view(move |window, cx| {
            // One set of preferences and one line for every window of a
            // test, as the application has: a second set would start a
            // second MCP supervisor, and dropping it would wake this
            // thread from that one.
            let preferences = match Cleaner::existing(cx) {
                Some(line) => line.read(cx).preferences().clone(),
                None => {
                    let preferences = cx.new(|cx| Preferences::for_tests(homes, cx));
                    Cleaner::shared(&preferences, cx);
                    preferences
                }
            };
            let view = cx.new(|cx| {
                CompareView::new(
                    subject,
                    comparison,
                    key,
                    link,
                    Some(preferences.clone()),
                    window,
                    cx,
                )
            });
            *held.borrow_mut() = Some((view.clone(), preferences));
            Root::new(view, window, cx)
        });
        cx.run_until_parked();
        let (view, preferences) = slot.take().expect("the window builder ran");
        assert!(
            cx.update(|_, cx| matches!(view.read(cx).state, State::Ready)),
            "the text was not read"
        );
        (view, preferences, cx)
    }

    /// A link that remembers what it was told, and answers `took` — and
    /// lets a Save that cleans go ahead without remembering the question.
    fn listening(took: bool) -> (Link, Rc<std::cell::RefCell<Vec<Told>>>) {
        let heard: Rc<std::cell::RefCell<Vec<Told>>> = Rc::default();
        let recorder = heard.clone();
        let link = Link {
            told: Rc::new(move |told, _| {
                if told == Told::Cleans {
                    return true;
                }
                recorder.borrow_mut().push(told);
                took
            }),
            home: Rc::new(|_| None),
            flushed: Rc::new(|_| None),
            tag: Rc::new(|_| journal::Tag::Id(27)),
        };
        (link, heard)
    }

    /// A row being rewritten — or in the line already — is not cleaned by
    /// a Save in its Compare window, as its own Clean is greyed then
    /// (D411): nothing is written, and the line under the result says
    /// why. Take the question out of `begin` and the edit lands beside
    /// the file mid-rewrite: red.
    #[gpui::test]
    fn a_save_that_cleans_waits_while_the_row_is_rewritten(cx: &mut TestAppContext) {
        let scratch = Scratch::new("save-busy");
        let source = scratch.file("x.md", MARKED.as_bytes());
        let link = Link {
            told: Rc::new(|told, _| told != Told::Cleans),
            home: Rc::new(|_| None),
            flushed: Rc::new(|_| None),
            tag: Rc::new(|_| journal::Tag::Id(27)),
        };
        let (view, _, cx) = saving_window(
            cx,
            &scratch,
            of(Handed::Path(source)),
            Comparison::default(),
            Some(13),
            Some(link),
        );
        type_in(&view, "mine\n", cx);
        quiet(cx);
        assert!(
            !scratch.0.join("x.cleaned.md").exists(),
            "a Save cleaned a row being rewritten"
        );
        assert_eq!(
            line_under_the_result(&view, cx),
            t_args(
                Message::CompareStatusNotSaved,
                &args!("reason" => t(Message::CompareNotSavedBusy))
            )
        );
    }

    /// Put `text` in the result, as typing it would.
    fn type_in(view: &Entity<CompareView>, text: &str, cx: &mut gpui::VisualTestContext) {
        cx.update(|window, cx| {
            let pane = view.read(cx).result.clone();
            pane.update(cx, |pane, cx| pane.set_text(text, window, cx));
        });
        cx.run_until_parked();
    }

    /// Let typing be quiet for `by`, and everything that starts run.
    fn wait(cx: &gpui::VisualTestContext, by: Duration) {
        cx.executor().advance_clock(by);
        cx.run_until_parked();
    }

    /// Long enough for autosave to fire.
    fn quiet(cx: &gpui::VisualTestContext) {
        wait(cx, save::QUIET + Duration::from_millis(100));
    }

    /// Clean `source` beside itself as the queue would, and its result.
    fn cleaned_beside(source: &std::path::Path, homes: &Homes) -> PathBuf {
        use crate::clean::{clean_one, Verdict};
        use crate::retention::{self, Retention, Source};
        let handed = Handed::Path(source.to_owned());
        let arrival = drop::Arrival {
            intake: wipemark_intake::of(&handed),
            handed,
        };
        let plan = retention::plan(&Source::of(&arrival.intake), &Retention::default(), homes);
        let outcome = clean_one(&arrival, &plan, 1, "1", chrono::Utc::now());
        assert!(
            matches!(outcome.verdict, Verdict::Cleaned),
            "{:?}",
            outcome.verdict
        );
        outcome.written.expect("written beside")
    }

    fn homes_of(scratch: &Scratch) -> Homes {
        Homes {
            results: scratch.0.join("results"),
            kept: scratch.0.join("kept"),
        }
    }

    fn line_under_the_result(
        view: &Entity<CompareView>,
        cx: &mut gpui::VisualTestContext,
    ) -> String {
        cx.update(|_, cx| view.read(cx).save_status())
            .unwrap_or_default()
    }

    /// A cleaned row opens on its result as it stands, and an edit is saved
    /// over that file a moment after typing stops (S1, S3): in the encoding
    /// it arrived in — UTF-16LE with its mark here — the original
    /// untouched, the row told so it marks its journal entry, and the line
    /// under the result saying when. Reset is an edit like any other and
    /// is saved too (D414). Point `saved` at the original, or drop the
    /// encoding, and the bytes here are red.
    #[gpui::test]
    fn a_cleaned_file_is_saved_over_its_result_in_its_encoding(cx: &mut TestAppContext) {
        let scratch = Scratch::new("save-cleaned");
        let marked = format!("\u{FEFF}{MARKED}");
        let source_bytes = wipemark_intake::text::encode(&marked, Encoding::Utf16Le);
        let source = scratch.file("notes.md", &source_bytes);
        let result = cleaned_beside(&source, &homes_of(&scratch));
        let (link, heard) = listening(true);
        let subject = Subject {
            handed: Handed::Path(source.clone()),
            intake: None,
            made: Made::CleanedTo(CleanedTo::File(result.clone())),
        };
        let (view, _, cx) = saving_window(
            cx,
            &scratch,
            subject,
            Comparison::default(),
            Some(7),
            Some(link),
        );
        let cleaned = wipemark_core::clean(&marked, &Options::default()).text;
        assert_eq!(panes_of(&view, cx).1, cleaned, "not opened on the result");
        assert_eq!(
            line_under_the_result(&view, cx),
            "",
            "a fresh window said something"
        );

        let edited = "\u{FEFF}# Notes\n\nEdited by hand.\n";
        type_in(&view, edited, cx);
        assert_eq!(
            line_under_the_result(&view, cx),
            t(Message::CompareStatusUnsaved)
        );
        quiet(cx);
        assert_eq!(
            std::fs::read(&result).expect("result"),
            wipemark_intake::text::encode(edited, Encoding::Utf16Le),
            "the edit is not over the result, in its encoding"
        );
        assert_eq!(
            std::fs::read(&source).expect("source"),
            source_bytes,
            "the original moved"
        );
        assert_eq!(
            *heard.borrow(),
            vec![Told::Saved {
                action: Action::Clean,
                home: Home::File(result.clone())
            }],
            "the row was not told"
        );
        assert!(
            line_under_the_result(&view, cx).starts_with(
                &t_args(Message::CompareStatusSaved, &args!("time" => ""))
                    .trim_end()
                    .to_owned()
            ),
            "{}",
            line_under_the_result(&view, cx)
        );

        // Reset: back to what cleaning makes, and saved like any edit.
        cx.update(|window, cx| view.update(cx, |view, cx| view.reset(window, cx)));
        quiet(cx);
        assert_eq!(
            std::fs::read(&result).expect("result"),
            wipemark_intake::text::encode(&cleaned, Encoding::Utf16Le),
            "Reset was not saved"
        );
    }

    /// A paragraph put back by its `»` goes the road typing goes: the
    /// result's file has it a moment later, autosave writing it as it
    /// writes an edit, and the Undo of it as well. Make the press set the
    /// text rather than edit it, and the Undo brings nothing back: red.
    #[gpui::test]
    fn a_reverted_paragraph_is_saved_as_typing_is(cx: &mut TestAppContext) {
        let (plain, rewritten) = two_rewritten();
        let marked = plain.replacen("word", "wo\u{200B}rd", 1);
        let scratch = Scratch::new("revert-saved");
        let source = scratch.file("notes.txt", marked.as_bytes());
        let result = cleaned_beside(&source, &homes_of(&scratch));
        std::fs::write(&result, &rewritten).expect("the rewrite over the result");
        let (link, _) = listening(true);
        let subject = Subject {
            handed: Handed::Path(source.clone()),
            intake: None,
            made: Made::CleanedTo(CleanedTo::File(result.clone())),
        };
        let (view, _, cx) = saving_window(cx, &scratch, subject, wrapped(), Some(7), Some(link));
        settle(cx);
        assert_eq!(panes_of(&view, cx).1, rewritten, "not opened on the result");
        assert_eq!(removed_now(&view, cx), [0, 2, 5]);

        let at = revert_marker(&view, 5, cx);
        click(at, cx);
        quiet(cx);
        let reverted = with_line(&rewritten, &marked, 5);
        assert_eq!(
            std::fs::read_to_string(&result).expect("result"),
            reverted,
            "the paragraph put back was not saved"
        );
        assert_eq!(removed_now(&view, cx), [0, 2]);

        cx.update(|window, cx| {
            let pane = view.read(cx).result.clone();
            pane.update(cx, |pane, cx| {
                pane.perform(result::Command::Undo, window, cx)
            });
        });
        quiet(cx);
        assert_eq!(
            std::fs::read_to_string(&result).expect("result"),
            rewritten,
            "the undone put-back was not saved"
        );
    }

    /// Reset is saved like any edit (D414) — so with autosave on, the
    /// edits it let go are gone from the result's file a moment after one
    /// click. They are one Undo away instead: Undo brings the typed text
    /// back into the pane, and autosave writes it over the file again.
    /// Put `set_text`, which forgets the history, back into `reset` and
    /// Undo brings nothing back: red.
    #[gpui::test]
    fn reset_can_be_undone_and_the_undo_is_saved(cx: &mut TestAppContext) {
        let scratch = Scratch::new("reset-undo");
        let source = scratch.file("notes.md", MARKED.as_bytes());
        let result = cleaned_beside(&source, &homes_of(&scratch));
        let (link, _) = listening(true);
        let subject = Subject {
            handed: Handed::Path(source.clone()),
            intake: None,
            made: Made::CleanedTo(CleanedTo::File(result.clone())),
        };
        let (view, _, cx) = saving_window(
            cx,
            &scratch,
            subject,
            Comparison::default(),
            Some(7),
            Some(link),
        );
        let cleaned = wipemark_core::clean(MARKED, &Options::default()).text;

        // Typed, not set: an edit the editor's history holds.
        cx.update(|window, cx| {
            let pane = view.read(cx).result.clone();
            pane.update(cx, |pane, cx| pane.focus(window, cx));
        });
        cx.simulate_input("Typed by hand. ");
        cx.run_until_parked();
        quiet(cx);
        let typed = panes_of(&view, cx).1;
        assert_ne!(typed, cleaned, "nothing was typed");
        assert_eq!(
            std::fs::read_to_string(&result).expect("result"),
            typed,
            "the typing was not saved"
        );

        cx.update(|window, cx| view.update(cx, |view, cx| view.reset(window, cx)));
        quiet(cx);
        assert_eq!(
            std::fs::read_to_string(&result).expect("result"),
            cleaned,
            "Reset was not saved"
        );

        cx.dispatch_action(gpui_component::input::Undo);
        cx.run_until_parked();
        assert_eq!(
            panes_of(&view, cx).1,
            typed,
            "Undo did not bring back what Reset let go"
        );
        quiet(cx);
        assert_eq!(
            std::fs::read_to_string(&result).expect("result"),
            typed,
            "the undone Reset was not saved"
        );
        assert_eq!(
            std::fs::read(&source).expect("source"),
            MARKED.as_bytes(),
            "the original moved"
        );
    }

    /// Nothing written yet: Save is a Clean of the pane's text, by the
    /// plan the row's Clean takes when it starts (D411). A file already
    /// where the result goes is left byte for byte, unasked, and the save
    /// takes the row's own name, `x.cleaned-<id>.md`, as a clean does
    /// (D635); from then on Save writes over that file, the row's own,
    /// whatever its name. The original is never written. Ask the line
    /// without the text and the result is the clean's, not the edit: red.
    #[gpui::test]
    fn an_unwritten_row_saves_as_a_clean_would(cx: &mut TestAppContext) {
        let scratch = Scratch::new("save-unwritten");
        let source = scratch.file("x.md", MARKED.as_bytes());
        let taken = scratch.file("x.cleaned.md", b"somebody's own file");
        let (link, heard) = listening(true);
        let (view, _, cx) = saving_window(
            cx,
            &scratch,
            of(Handed::Path(source.clone())),
            Comparison::default(),
            Some(11),
            Some(link),
        );
        assert_eq!(
            cx.update(|_, cx| view.read(cx).target.clone()),
            Ok(Target::Clean)
        );
        // Save is offered on what cleaning made, untouched: it is a Clean.
        let offered = cx.update(|_, cx| view.read(cx).result.read(cx).offered());
        assert_eq!(
            offered,
            Some(true),
            "Save was not offered on an unwritten result"
        );

        type_in(&view, "# Notes\n\nMine.\n", cx);
        quiet(cx);
        let own = scratch.0.join("x.cleaned-27.md");
        assert_eq!(
            std::fs::read(&taken).expect("taken"),
            b"somebody's own file"
        );
        assert!(
            cx.update(|_, cx| view.read(cx).saving.question.is_none()),
            "a taken name was asked about rather than passed by"
        );
        assert_eq!(std::fs::read(&own).expect("own"), b"# Notes\n\nMine.\n");
        assert_eq!(std::fs::read(&source).expect("source"), MARKED.as_bytes());
        assert_eq!(
            cx.update(|_, cx| view.read(cx).target.clone()),
            Ok(Target::File(own.clone())),
            "the next save does not go where this one went"
        );
        assert!(
            heard.borrow().is_empty(),
            "a Save that cleans is the line's to tell"
        );

        // From now on, over that file — the row's own — told to the row.
        type_in(&view, "# Notes\n\nMine, again.\n", cx);
        quiet(cx);
        assert_eq!(
            std::fs::read(&own).expect("own"),
            b"# Notes\n\nMine, again.\n"
        );
        assert_eq!(
            std::fs::read(&taken).expect("taken"),
            b"somebody's own file"
        );
        assert_eq!(
            *heard.borrow(),
            vec![Told::Saved {
                action: Action::Clean,
                home: Home::File(own.clone())
            }]
        );
        assert_eq!(std::fs::read(&source).expect("source"), MARKED.as_bytes());
    }

    /// Answer the question the window is asking.
    fn answer(view: &Entity<CompareView>, pick: dialog::Pick, cx: &mut gpui::VisualTestContext) {
        let question = cx.update(|_, cx| {
            view.read(cx)
                .saving
                .question
                .as_ref()
                .map(|(question, _)| question.clone())
                .expect("a question")
        });
        cx.update(|_, cx| question.update(cx, |question, cx| question.answer(pick, cx)));
        cx.run_until_parked();
    }

    /// In place: Save that cleans sets the original aside first, and the
    /// next save writes over the source's name — never over the original
    /// beside it, which is what the window shows on the left.
    #[gpui::test]
    fn in_place_a_save_never_reaches_the_original(cx: &mut TestAppContext) {
        let scratch = Scratch::new("save-in-place");
        let source = scratch.file("x.md", MARKED.as_bytes());
        let (view, preferences, cx) = saving_window(
            cx,
            &scratch,
            of(Handed::Path(source.clone())),
            Comparison::default(),
            Some(12),
            None,
        );
        preferences.update(cx, |preferences, cx| {
            preferences.select_destination(Destination::Replace, cx)
        });
        type_in(&view, "first\n", cx);
        quiet(cx);
        let aside = scratch.0.join("x.original.md");
        assert_eq!(std::fs::read(&aside).expect("set aside"), MARKED.as_bytes());
        assert_eq!(std::fs::read(&source).expect("source"), b"first\n");

        type_in(&view, "second\n", cx);
        quiet(cx);
        assert_eq!(std::fs::read(&source).expect("source"), b"second\n");
        assert_eq!(
            std::fs::read(&aside).expect("set aside"),
            MARKED.as_bytes(),
            "a save reached the original"
        );
    }

    /// A file somebody changed after the window read it is asked about,
    /// never written over unasked (D413): Cancel leaves both and stops
    /// autosave — an edit after it saves nothing — and Keep theirs puts
    /// their text in the window and autosaves again from there. Take the
    /// check out of `save_file` and their text is overwritten: red.
    #[gpui::test]
    fn a_file_changed_on_disk_is_asked_about_not_overwritten(cx: &mut TestAppContext) {
        let scratch = Scratch::new("save-changed");
        let source = scratch.file("x.md", MARKED.as_bytes());
        let result = cleaned_beside(&source, &homes_of(&scratch));
        let subject = Subject {
            handed: Handed::Path(source.clone()),
            intake: None,
            made: Made::CleanedTo(CleanedTo::File(result.clone())),
        };
        let (view, _, cx) =
            saving_window(cx, &scratch, subject, Comparison::default(), Some(3), None);
        std::fs::write(&result, b"theirs\n").expect("theirs");

        type_in(&view, "mine\n", cx);
        quiet(cx);
        assert_eq!(
            std::fs::read(&result).expect("result"),
            b"theirs\n",
            "overwritten unasked"
        );
        assert!(
            cx.update(|_, cx| view.read(cx).saving.question.is_some()),
            "not asked"
        );

        answer(&view, dialog::Pick::Dismissed, cx);
        type_in(&view, "mine, more\n", cx);
        quiet(cx);
        assert_eq!(
            std::fs::read(&result).expect("result"),
            b"theirs\n",
            "autosaved past a Cancel"
        );

        // Save asks again; Keep theirs puts their text here.
        cx.update(|window, cx| view.update(cx, |view, cx| view.save_pressed(window, cx)));
        cx.run_until_parked();
        answer(&view, dialog::Pick::Second, cx);
        assert_eq!(
            panes_of(&view, cx).1,
            "theirs\n",
            "their text is not in the window"
        );
        type_in(&view, "theirs, and mine\n", cx);
        quiet(cx);
        assert_eq!(
            std::fs::read(&result).expect("result"),
            b"theirs, and mine\n",
            "autosave did not resume after Keep theirs"
        );
    }

    /// Autosave waits for typing to be quiet, and not a moment less; one
    /// save at a time, and an edit typed while one is under way is saved
    /// after it — the last edit wins (S3, D415). Drop `again` from the
    /// saver and the second edit is never written: red.
    #[gpui::test]
    fn autosave_waits_for_quiet_and_the_last_edit_wins(cx: &mut TestAppContext) {
        let scratch = Scratch::new("save-quiet");
        let source = scratch.file("x.md", MARKED.as_bytes());
        let result = cleaned_beside(&source, &homes_of(&scratch));
        let before = std::fs::read(&result).expect("result");
        let subject = Subject {
            handed: Handed::Path(source),
            intake: None,
            made: Made::CleanedTo(CleanedTo::File(result.clone())),
        };
        let (view, _, cx) =
            saving_window(cx, &scratch, subject, Comparison::default(), Some(4), None);
        let (go, gate) = flume::unbounded();
        cx.update(|_, cx| view.update(cx, |view, _| view.saving.gate = Some(gate)));

        // The owner's "a second or two", held here as written numbers so
        // the constant cannot move without this test saying so.
        type_in(&view, "one\n", cx);
        wait(cx, Duration::from_millis(1300));
        assert!(
            cx.update(|_, cx| view.read(cx).saving.writing.is_none()),
            "saved before typing was quiet"
        );
        wait(cx, Duration::from_millis(300));
        assert_eq!(
            cx.update(|_, cx| view.read(cx).saving.writing.as_deref().map(str::to_owned)),
            Some("one\n".to_owned()),
            "not saving once typing was quiet"
        );
        assert_eq!(
            line_under_the_result(&view, cx),
            t(Message::CompareStatusSaving)
        );

        // Typed while that save is held: a second is asked, not started.
        type_in(&view, "two\n", cx);
        quiet(cx);
        assert_eq!(std::fs::read(&result).expect("result"), before);
        go.send(()).expect("go");
        cx.run_until_parked();
        assert_eq!(std::fs::read(&result).expect("result"), b"one\n");
        assert_eq!(
            cx.update(|_, cx| view.read(cx).saving.writing.as_deref().map(str::to_owned)),
            Some("two\n".to_owned()),
            "the edit typed meanwhile was not saved after"
        );
        go.send(()).expect("go");
        cx.run_until_parked();
        assert_eq!(std::fs::read(&result).expect("result"), b"two\n");
        assert!(!line_under_the_result(&view, cx).is_empty());
        assert!(!cx.update(|_, cx| view.read(cx).saving.dirty));
    }

    /// A save that fails stops autosave and says why, under the result
    /// (S3): a result that became a symbolic link is refused (D287), an
    /// edit after it saves nothing on its own, and a Save that succeeds
    /// resumes. Make `ended` keep autosaving after a failure and the edit
    /// after it is written through: red.
    #[cfg(unix)]
    #[gpui::test]
    fn a_failed_save_stops_autosave_and_says_why(cx: &mut TestAppContext) {
        let scratch = Scratch::new("save-fails");
        let source = scratch.file("x.md", MARKED.as_bytes());
        let result = cleaned_beside(&source, &homes_of(&scratch));
        let cleaned = std::fs::read(&result).expect("result");
        let subject = Subject {
            handed: Handed::Path(source),
            intake: None,
            made: Made::CleanedTo(CleanedTo::File(result.clone())),
        };
        let (view, _, cx) =
            saving_window(cx, &scratch, subject, Comparison::default(), Some(5), None);
        // The result becomes a link to a file with the same bytes.
        let elsewhere = scratch.file("elsewhere.md", &cleaned);
        std::fs::remove_file(&result).expect("remove");
        std::os::unix::fs::symlink(&elsewhere, &result).expect("link");

        type_in(&view, "edited\n", cx);
        quiet(cx);
        let line = line_under_the_result(&view, cx);
        let why = t_args(
            Message::CompareNotSavedLink,
            &args!("name" => "x.cleaned.md"),
        );
        assert_eq!(
            line,
            t_args(Message::CompareStatusNotSaved, &args!("reason" => why)),
            "the line does not say why"
        );
        assert!(cx.update(|_, cx| view.read(cx).saving.saver.stopped()));
        type_in(&view, "edited, more\n", cx);
        quiet(cx);
        assert_eq!(
            std::fs::read(&elsewhere).expect("elsewhere"),
            cleaned,
            "written through a link"
        );
        assert!(std::fs::symlink_metadata(&result)
            .expect("link")
            .file_type()
            .is_symlink());

        // Put the file back as it was read: Save writes, and autosave is back.
        std::fs::remove_file(&result).expect("unlink");
        std::fs::write(&result, &cleaned).expect("restore");
        cx.update(|window, cx| view.update(cx, |view, cx| view.save_pressed(window, cx)));
        cx.run_until_parked();
        assert_eq!(std::fs::read(&result).expect("result"), b"edited, more\n");
        assert!(!cx.update(|_, cx| view.read(cx).saving.saver.stopped()));
        type_in(&view, "after\n", cx);
        quiet(cx);
        assert_eq!(std::fs::read(&result).expect("result"), b"after\n");
    }

    /// An update's restart waits for an edit a quit would lose (D788):
    /// unsaved with autosave off — and not one autosave writes at quit, nor
    /// one saved. Make it answer from `loses_nothing` alone and the autosaved
    /// window holds the update up for nothing: red.
    #[gpui::test]
    fn an_edit_a_quit_would_lose_holds_an_update(cx: &mut TestAppContext) {
        let scratch = Scratch::new("update-edits");
        let rewrite = scratch.file("x.rewritten.md", b"rewritten\n");
        let subject = Subject {
            handed: Handed::Text(MARKED.to_owned()),
            intake: None,
            made: Made::Rewritten {
                from: RewriteFrom::File(rewrite.clone()),
                kept: None,
            },
        };
        let manual = Comparison {
            autosave: false,
            ..Comparison::default()
        };
        let (view, _, cx) = saving_window(cx, &scratch, subject, manual, Some(6), None);
        assert!(!cx.update(|_, cx| view.read(cx).holds_unkept_edits(cx)));
        type_in(&view, "rewritten, edited\n", cx);
        assert!(cx.update(|_, cx| view.read(cx).holds_unkept_edits(cx)));
        cx.dispatch_action(SaveCompare);
        cx.run_until_parked();
        assert!(!cx.update(|_, cx| view.read(cx).holds_unkept_edits(cx)));
    }

    /// With autosave on, a quit writes the edit: nothing for an update to
    /// wait for, though the window does hold an edit.
    #[gpui::test]
    fn an_edit_autosave_keeps_holds_no_update(cx: &mut TestAppContext) {
        let scratch = Scratch::new("update-autosaved");
        let rewrite = scratch.file("x.rewritten.md", b"rewritten\n");
        let subject = Subject {
            handed: Handed::Text(MARKED.to_owned()),
            intake: None,
            made: Made::Rewritten {
                from: RewriteFrom::File(rewrite.clone()),
                kept: None,
            },
        };
        let (view, _, cx) =
            saving_window(cx, &scratch, subject, Comparison::default(), Some(7), None);
        type_in(&view, "rewritten, again\n", cx);
        assert!(!cx.update(|_, cx| view.read(cx).loses_nothing(cx)));
        assert!(!cx.update(|_, cx| view.read(cx).holds_unkept_edits(cx)));
    }

    /// Save on the strip and ⌘S are one road: the strip dispatches the
    /// window's action, which the window answers (S2). With autosave off
    /// an edit is not saved until then, and Save is greyed with its reason
    /// while there is nothing to save. Take the window's `SaveCompare`
    /// listener out and neither saves: red.
    #[gpui::test]
    fn the_strip_s_save_is_the_window_s_action(cx: &mut TestAppContext) {
        let scratch = Scratch::new("save-strip");
        let rewrite = scratch.file("x.rewritten.md", b"rewritten\n");
        let subject = Subject {
            handed: Handed::Text(MARKED.to_owned()),
            intake: None,
            made: Made::Rewritten {
                from: RewriteFrom::File(rewrite.clone()),
                kept: None,
            },
        };
        let manual = Comparison {
            autosave: false,
            ..Comparison::default()
        };
        let (view, _, cx) = saving_window(cx, &scratch, subject, manual, Some(6), None);
        let strip = cx.update(|_, cx| view.read(cx).result.clone());
        assert_eq!(
            cx.update(|_, cx| strip.read(cx).offered()),
            Some(false),
            "nothing to save"
        );

        type_in(&view, "rewritten, edited\n", cx);
        quiet(cx);
        assert_eq!(
            std::fs::read(&rewrite).expect("rewrite"),
            b"rewritten\n",
            "autosaved while off"
        );
        assert_eq!(cx.update(|_, cx| strip.read(cx).offered()), Some(true));
        cx.update(|window, cx| strip.update(cx, |strip, cx| strip.press_offer(window, cx)));
        cx.run_until_parked();
        assert_eq!(
            std::fs::read(&rewrite).expect("rewrite"),
            b"rewritten, edited\n"
        );

        type_in(&view, "by the key\n", cx);
        cx.dispatch_action(SaveCompare);
        cx.run_until_parked();
        assert_eq!(std::fs::read(&rewrite).expect("rewrite"), b"by the key\n");
    }

    /// Closing with autosave saves first and then closes; without it,
    /// closing asks — Save, Discard, Cancel (S3). Make `may_close` say yes
    /// with edits unsaved and the edit is lost: red.
    #[gpui::test]
    fn closing_saves_with_autosave_and_asks_without(cx: &mut TestAppContext) {
        let scratch = Scratch::new("save-close");
        let rewrite = scratch.file("x.rewritten.md", b"rewritten\n");
        let subject = || Subject {
            handed: Handed::Text(MARKED.to_owned()),
            intake: None,
            made: Made::Rewritten {
                from: RewriteFrom::File(rewrite.clone()),
                kept: None,
            },
        };

        let (view, _, window) =
            saving_window(cx, &scratch, subject(), Comparison::default(), None, None);
        type_in(&view, "closing\n", window);
        assert!(!window.simulate_close(), "closed with an edit unsaved");
        window.run_until_parked();
        assert_eq!(std::fs::read(&rewrite).expect("rewrite"), b"closing\n");
        let handle = window.window_handle();
        assert!(
            !cx.windows().contains(&handle),
            "the window stayed open after its save"
        );

        let manual = Comparison {
            autosave: false,
            ..Comparison::default()
        };
        let (view, _, window) = saving_window(cx, &scratch, subject(), manual, None, None);
        type_in(&view, "discarded\n", window);
        assert!(!window.simulate_close(), "closed without asking");
        window.run_until_parked();
        answer(&view, dialog::Pick::Second, window);
        assert_eq!(
            std::fs::read(&rewrite).expect("rewrite"),
            b"closing\n",
            "Discard saved"
        );
        let handle = window.window_handle();
        assert!(!cx.windows().contains(&handle), "Discard did not close");

        let (view, _, window) = saving_window(cx, &scratch, subject(), manual, None, None);
        type_in(&view, "kept\n", window);
        assert!(!window.simulate_close());
        window.run_until_parked();
        answer(&view, dialog::Pick::First, window);
        assert_eq!(std::fs::read(&rewrite).expect("rewrite"), b"kept\n");
        let handle = window.window_handle();
        assert!(!cx.windows().contains(&handle), "Save did not close");
    }

    /// A rewritten paste is saved into the batch queue's row that is its
    /// one home (S1, D410), and a row that changed since it was read is
    /// asked about like a file.
    #[gpui::test]
    fn a_rewritten_paste_is_saved_into_its_row(cx: &mut TestAppContext) {
        use wipemark_pipeline::cost::Executor;
        let scratch = Scratch::new("save-item");
        let queue = Arc::new(
            wipemark_queue::Queue::on(
                Arc::new(wipemark_store::Store::in_memory().expect("memory")),
                wipemark_queue::Durability::Memory { detail: None },
                // An answer that changes the text — its words backwards: a
                // job that rewrote nothing writes nothing into the row (D712).
                Arc::new(wipemark_engine::fake::FakeEngine::answering(|req, _| {
                    let text = crate::mcp::protocol::tests::swapped(req);
                    text.split(' ').rev().collect::<Vec<_>>().join(" ")
                })),
            )
            .expect("opens"),
        );
        let events = queue.events();
        let item = queue
            .push(wipemark_queue::Request {
                source: wipemark_queue::Source::Text(MARKED.to_owned()),
                format: wipemark_pipeline::prepare::TextFormat::Plain,
                destination: wipemark_queue::Destination::Row,
                options: wipemark_pipeline::Options::for_executor(Executor::LocalCpu),
            })
            .expect("pushed");
        loop {
            match events
                .recv_timeout(Duration::from_secs(60))
                .expect("an event")
            {
                wipemark_queue::QueueEvent::Ended { item: ended, .. } if ended == item => break,
                _ => {}
            }
        }
        let delivered = queue.result(item).expect("reads").expect("a result")["text"]
            .as_str()
            .expect("a text")
            .to_owned();
        let (link, heard) = listening(true);
        let subject = Subject {
            handed: Handed::Text(MARKED.to_owned()),
            intake: None,
            made: Made::Rewritten {
                from: RewriteFrom::Item(Arc::clone(&queue), item),
                kept: None,
            },
        };
        let (view, _, cx) = saving_window(
            cx,
            &scratch,
            subject,
            Comparison::default(),
            Some(8),
            Some(link),
        );
        assert_eq!(panes_of(&view, cx).1, delivered);

        type_in(&view, "edited in the row\n", cx);
        quiet(cx);
        let stored = queue.result(item).expect("reads").expect("a result");
        assert_eq!(stored["text"].as_str(), Some("edited in the row\n"));
        assert_eq!(
            *heard.borrow(),
            vec![Told::Saved {
                action: Action::Rewrite,
                home: Home::Item(item)
            }]
        );

        // Somebody else's save in the row since: asked, not overwritten.
        assert!(queue.save_text(item, "theirs\n").expect("saves"));
        type_in(&view, "mine\n", cx);
        quiet(cx);
        assert_eq!(
            queue.result(item).expect("reads").expect("a result")["text"].as_str(),
            Some("theirs\n")
        );
        assert!(cx.update(|_, cx| view.read(cx).saving.question.is_some()));
    }

    /// A cleaned paste's home is its row in the main window: the save goes
    /// there through the link, and a row that will not take it is a reason
    /// under the result, not a save said done.
    #[gpui::test]
    fn a_cleaned_paste_is_saved_into_its_row(cx: &mut TestAppContext) {
        let scratch = Scratch::new("save-row");
        for took in [true, false] {
            let (link, heard) = listening(took);
            let subject = Subject {
                handed: Handed::Text(MARKED.to_owned()),
                intake: None,
                made: Made::CleanedTo(CleanedTo::Text("cleaned\n".to_owned())),
            };
            let (view, _, window) = saving_window(
                cx,
                &scratch,
                subject,
                Comparison::default(),
                Some(9),
                Some(link),
            );
            assert_eq!(panes_of(&view, window).1, "cleaned\n");
            type_in(&view, "pasted, edited\n", window);
            quiet(window);
            assert_eq!(
                *heard.borrow(),
                vec![Told::Text("pasted, edited\n".to_owned())]
            );
            let line = line_under_the_result(&view, window);
            if took {
                assert!(!window.update(|_, cx| view.read(cx).saving.dirty), "{line}");
                // Copy all on the strip copies the text the row was told —
                // the text the row's Copy the result hands out from now on
                // (D631; `result_text` in the queue's tests).
                window.update(|w, cx| {
                    let pane = view.read(cx).result.clone();
                    pane.update(cx, |pane, cx| pane.press_copy_all(w, cx));
                });
                window.run_until_parked();
                assert_eq!(
                    window
                        .update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()))
                        .as_deref(),
                    Some("pasted, edited\n"),
                    "Copy all and the row's Copy the result disagree"
                );
            } else {
                assert_eq!(
                    line,
                    t_args(
                        Message::CompareStatusNotSaved,
                        &args!("reason" => t(Message::CompareNotSavedGone))
                    )
                );
            }
        }
    }

    /// A cleaned file's window with an edit autosave has not reached yet.
    fn quitting_window<'a>(
        cx: &'a mut TestAppContext,
        scratch: &Scratch,
        comparison: Comparison,
    ) -> (
        Entity<CompareView>,
        PathBuf,
        Rc<std::cell::RefCell<Vec<Told>>>,
        &'a mut gpui::VisualTestContext,
    ) {
        let source = scratch.file("x.md", MARKED.as_bytes());
        let result = cleaned_beside(&source, &homes_of(scratch));
        let (link, heard) = listening(true);
        let subject = Subject {
            handed: Handed::Path(source),
            intake: None,
            made: Made::CleanedTo(CleanedTo::File(result.clone())),
        };
        let (view, _, cx) = saving_window(cx, scratch, subject, comparison, Some(21), Some(link));
        (view, result, heard, cx)
    }

    /// ⌘Q, or the tray's Quit, within the quiet after an edit: GPUI asks no
    /// window, so the window saves what autosave would have saved a moment
    /// later, in its quit callback (D440) — the file holds the edit and the
    /// row was told. Take the `on_app_quit` registration out and the edit
    /// is lost: red.
    #[gpui::test]
    fn quitting_saves_an_edit_autosave_has_not_reached_yet(cx: &mut TestAppContext) {
        let scratch = Scratch::new("quit-saves");
        let (view, result, heard, cx) = quitting_window(cx, &scratch, Comparison::default());
        type_in(&view, "edited, then quit\n", cx);
        assert!(
            cx.update(|_, cx| view.read(cx).saving.writing.is_none()),
            "saved before the quit"
        );
        cx.cx.update(|cx| cx.shutdown());
        assert_eq!(
            std::fs::read(&result).expect("result"),
            b"edited, then quit\n",
            "the edit was lost at quit"
        );
        assert_eq!(
            *heard.borrow(),
            vec![Told::Saved {
                action: Action::Clean,
                home: Home::File(result.clone())
            }],
            "the row was not told"
        );
    }

    /// With autosave off the person saves by hand, and a quit cannot ask:
    /// nothing is written (D440).
    #[gpui::test]
    fn quitting_with_autosave_off_writes_nothing(cx: &mut TestAppContext) {
        let scratch = Scratch::new("quit-manual");
        let manual = Comparison {
            autosave: false,
            ..Comparison::default()
        };
        let (view, result, heard, cx) = quitting_window(cx, &scratch, manual);
        let before = std::fs::read(&result).expect("result");
        type_in(&view, "never saved\n", cx);
        cx.cx.update(|cx| cx.shutdown());
        assert_eq!(std::fs::read(&result).expect("result"), before);
        assert!(heard.borrow().is_empty());
    }

    /// A file that changed on disk since the window read it is not written
    /// at quit — nobody is there to be asked (D440, D413). Skip the stamp
    /// in the quit's write and their text is replaced: red.
    #[gpui::test]
    fn quitting_never_writes_over_a_file_changed_on_disk(cx: &mut TestAppContext) {
        let scratch = Scratch::new("quit-changed");
        let (view, result, heard, cx) = quitting_window(cx, &scratch, Comparison::default());
        std::fs::write(&result, b"theirs\n").expect("theirs");
        type_in(&view, "mine\n", cx);
        cx.cx.update(|cx| cx.shutdown());
        assert_eq!(
            std::fs::read(&result).expect("result"),
            b"theirs\n",
            "written over at quit"
        );
        assert!(heard.borrow().is_empty(), "a save said done");
    }

    /// Whether the window is asking a question.
    fn asking(view: &Entity<CompareView>, cx: &mut gpui::VisualTestContext) -> bool {
        cx.update(|_, cx| view.read(cx).saving.question.is_some())
    }

    /// A window opened on a waiting row, the row then cleaned from the main
    /// window: the result is there, and the window's Save that cleans would
    /// only be refused over it — which set the row to *Not cleaned* over a
    /// good result. It asks the row where its result lives first, and asks
    /// the person (D441): Cancel leaves the row *Cleaned* and its result
    /// byte for byte; Overwrite writes the edit there and the row is told.
    /// Skip the `home` question and the row reads *Not cleaned*: red.
    #[gpui::test]
    fn a_row_cleaned_since_the_window_opened_is_asked_about_not_refused(cx: &mut TestAppContext) {
        use crate::queue::tests::{queue_with, statuses, Scratch as Rows};

        let rows = Rows::new("cleaned-since");
        let source = rows.file("x.md", MARKED.as_bytes());
        let (queue, _, qcx) = queue_with(cx, &rows, None);
        queue.update(qcx, |queue, cx| queue.hand(vec![source.clone()], cx));
        qcx.run_until_parked();
        let id = qcx.update(|_, cx| queue.read(cx).ids()[0]);
        let subject = qcx
            .update(|_, cx| queue.read(cx).subject_of(id))
            .expect("the row");
        let link = crate::queue::link_to(id, &queue);
        let scratch = Scratch::new("cleaned-since-window");
        let (view, _, cx) = saving_window(
            &mut qcx.cx,
            &scratch,
            subject,
            Comparison::default(),
            Some(id),
            Some(link),
        );
        assert_eq!(
            cx.update(|_, cx| view.read(cx).target.clone()),
            Ok(Target::Clean)
        );

        // Cleaned from the main window after the window opened.
        queue.update(cx, |queue, cx| queue.clean(&[id], cx));
        cx.run_until_parked();
        assert_eq!(statuses(&queue, cx), vec!["cleaned"]);
        let result = source.with_file_name("x.cleaned.md");
        let cleaned = std::fs::read(&result).expect("the clean's result");

        type_in(&view, "# Notes\n\nMine.\n", cx);
        quiet(cx);
        assert!(
            asking(&view, cx),
            "the cleaned-since question was not asked"
        );
        assert_eq!(
            statuses(&queue, cx),
            vec!["cleaned"],
            "the row was cleaned over"
        );
        assert_eq!(
            line_under_the_result(&view, cx),
            t_args(
                Message::CompareStatusNotSaved,
                &args!("reason" => t_args(
                    Message::CompareCleanedSinceBody,
                    &args!("name" => "x.cleaned.md")
                ))
            )
        );

        answer(&view, dialog::Pick::Dismissed, cx);
        assert_eq!(statuses(&queue, cx), vec!["cleaned"]);
        assert_eq!(std::fs::read(&result).expect("result"), cleaned);
        assert_eq!(
            cx.update(|_, cx| queue.read(cx).status_words(id))
                .map(|(word, _)| word),
            Some(t(Message::QueueStatusCleaned)),
            "Cancel marked the row"
        );

        // Save asks again, and Overwrite writes the edit over that result.
        cx.update(|window, cx| view.update(cx, |view, cx| view.save_pressed(window, cx)));
        cx.run_until_parked();
        assert!(asking(&view, cx));
        answer(&view, dialog::Pick::First, cx);
        assert_eq!(
            std::fs::read(&result).expect("result"),
            b"# Notes\n\nMine.\n"
        );
        assert_eq!(std::fs::read(&source).expect("source"), MARKED.as_bytes());
        assert_eq!(statuses(&queue, cx), vec!["cleaned"]);
        assert_eq!(
            cx.update(|_, cx| queue.read(cx).status_words(id))
                .map(|(word, _)| word),
            Some(t(Message::QueueStatusCleanedEdited)),
            "the row was not told"
        );
    }

    /// A Save that cleans writes the person's text, and its row says so
    /// wherever its verdict is said: "Cleaned, then edited", with the
    /// sentence that nothing checked the edits (D447). Make
    /// `wording::edited` hand back its argument and the row reads plainly
    /// *Cleaned*: red.
    #[gpui::test]
    fn a_save_that_cleans_says_then_edited_on_its_row(cx: &mut TestAppContext) {
        use crate::queue::tests::{queue_with, statuses, Scratch as Rows};

        let rows = Rows::new("then-edited");
        let source = rows.file("x.md", MARKED.as_bytes());
        let (queue, _, qcx) = queue_with(cx, &rows, None);
        queue.update(qcx, |queue, cx| queue.hand(vec![source.clone()], cx));
        qcx.run_until_parked();
        let id = qcx.update(|_, cx| queue.read(cx).ids()[0]);
        let subject = qcx
            .update(|_, cx| queue.read(cx).subject_of(id))
            .expect("the row");
        let link = crate::queue::link_to(id, &queue);
        let scratch = Scratch::new("then-edited-window");
        let (view, _, cx) = saving_window(
            &mut qcx.cx,
            &scratch,
            subject,
            Comparison::default(),
            Some(id),
            Some(link),
        );
        type_in(
            &view,
            "# Notes\n\nA zero\u{200B}width space, typed back.\n",
            cx,
        );
        quiet(cx);
        assert_eq!(statuses(&queue, cx), vec!["cleaned"]);
        let (word, sentence) = cx
            .update(|_, cx| queue.read(cx).status_words(id))
            .expect("the row");
        assert_eq!(word, t(Message::QueueStatusCleanedEdited));
        assert!(
            sentence.ends_with(&t(Message::QueueStatusEditedTooltip)),
            "{sentence}"
        );
        let (_, outcome, edited) = cx
            .update(|_, cx| queue.read(cx).report_of(id))
            .expect("a report");
        assert!(edited && outcome.edited);
    }

    /// One question at a time (D445). Autosave off, a Save held in flight,
    /// an edit after it, the file changed by somebody else, ⌘W: the close
    /// question stands — and the changed-file question the save comes back
    /// with does not replace it. Save on the close question asks that one
    /// next, with no second write; Overwrite writes the edit, and the
    /// window closes. Let `ask` put its question over a standing one and
    /// the close question is gone: red.
    #[gpui::test]
    fn a_close_question_is_not_replaced_by_a_changed_file(cx: &mut TestAppContext) {
        let scratch = Scratch::new("one-question");
        let source = scratch.file("x.md", MARKED.as_bytes());
        let result = cleaned_beside(&source, &homes_of(&scratch));
        let subject = Subject {
            handed: Handed::Path(source),
            intake: None,
            made: Made::CleanedTo(CleanedTo::File(result.clone())),
        };
        let manual = Comparison {
            autosave: false,
            ..Comparison::default()
        };
        let (view, _, window) = saving_window(cx, &scratch, subject, manual, Some(22), None);
        let (go, gate) = flume::unbounded();
        window.update(|_, cx| view.update(cx, |view, _| view.saving.gate = Some(gate)));

        type_in(&view, "first\n", window);
        window.update(|window, cx| view.update(cx, |view, cx| view.save_pressed(window, cx)));
        window.run_until_parked();
        type_in(&view, "second\n", window);
        std::fs::write(&result, b"theirs\n").expect("theirs");
        assert!(!window.simulate_close(), "closed with a save under way");
        window.run_until_parked();
        let close = window.update(|_, cx| {
            view.read(cx)
                .saving
                .question
                .as_ref()
                .map(|(question, _)| question.entity_id())
        });
        assert!(close.is_some(), "the close was not asked about");

        go.send(()).expect("go");
        window.run_until_parked();
        assert_eq!(
            window.update(|_, cx| view
                .read(cx)
                .saving
                .question
                .as_ref()
                .map(|(question, _)| question.entity_id())),
            close,
            "the close question was replaced"
        );
        assert_eq!(std::fs::read(&result).expect("result"), b"theirs\n");

        // Save: the held question, not a second write.
        answer(&view, dialog::Pick::First, window);
        assert!(
            asking(&view, window),
            "the changed-file question was dropped"
        );
        assert_ne!(
            window.update(|_, cx| view
                .read(cx)
                .saving
                .question
                .as_ref()
                .map(|(question, _)| question.entity_id())),
            close
        );
        assert_eq!(std::fs::read(&result).expect("result"), b"theirs\n");

        // Overwrite: the edit, and the window gone.
        answer(&view, dialog::Pick::First, window);
        go.send(()).expect("go");
        window.run_until_parked();
        assert_eq!(std::fs::read(&result).expect("result"), b"second\n");
        let handle = window.window_handle();
        assert!(
            !cx.windows().contains(&handle),
            "the window stayed open after Overwrite"
        );
    }

    /// Closing with edits and nowhere to save them asks (D446): the result
    /// is the original's own file, nothing set aside. Copy and close puts
    /// the edited text on the clipboard and closes; Cancel keeps the
    /// window. Put the `target.is_err()` short-cut back into `may_close`
    /// and the edits vanish unasked: red.
    #[gpui::test]
    fn closing_with_nowhere_to_save_asks_and_can_copy(cx: &mut TestAppContext) {
        let scratch = Scratch::new("close-nowhere");
        let source = scratch.file("x.md", b"cleaned already\n");
        let subject = || Subject {
            handed: Handed::Path(source.clone()),
            intake: None,
            made: Made::CleanedTo(CleanedTo::File(source.clone())),
        };
        let (view, _, window) = saving_window(
            cx,
            &scratch,
            subject(),
            Comparison::default(),
            Some(23),
            None,
        );
        assert_eq!(
            window.update(|_, cx| view.read(cx).target.clone()),
            Err(NoTarget::Original)
        );
        type_in(&view, "edited where nothing saves\n", window);
        assert!(!window.simulate_close(), "closed and let the edits go");
        window.run_until_parked();
        assert!(asking(&view, window));
        answer(&view, dialog::Pick::Dismissed, window);
        let handle = window.window_handle();
        assert!(window.windows().contains(&handle), "Cancel closed");

        assert!(!window.simulate_close());
        window.run_until_parked();
        answer(&view, dialog::Pick::First, window);
        assert_eq!(
            window.read_from_clipboard().and_then(|item| item.text()),
            Some("edited where nothing saves\n".to_owned()),
            "the edits are not on the clipboard"
        );
        assert!(
            !cx.windows().contains(&handle),
            "Copy and close stayed open"
        );
        assert_eq!(
            std::fs::read(&source).expect("source"),
            b"cleaned already\n"
        );

        // Nothing typed: closes at once.
        let (_, _, window) = saving_window(
            cx,
            &scratch,
            subject(),
            Comparison::default(),
            Some(24),
            None,
        );
        assert!(window.simulate_close(), "asked with nothing typed");
    }

    /// The marks answer for the visible rows only, and the rows keep
    /// their side: what the original paints is "removed", what the
    /// result paints is "added".
    #[test]
    fn marks_are_cut_to_the_visible_rows() {
        let marks = Marks::new(vec![2, 5, 9, 40], Side::Original);
        assert_eq!(marks.within(0..3), &[2]);
        assert_eq!(marks.within(3..10), &[5, 9]);
        assert_eq!(marks.within(10..40), &[] as &[u32]);
        assert_eq!(marks.within(0..100), &[2, 5, 9, 40]);
        assert_eq!(
            Marks::new(Vec::new(), Side::Result).within(0..10),
            &[] as &[u32]
        );
    }

    // -- brought forward on Linux (F2, D596) -----------------------------

    /// The Compare window open on row `key`, and the view in it.
    fn open_on(cx: &mut TestAppContext, key: u64) -> (AnyWindowHandle, Entity<CompareView>) {
        let window = cx.update(|cx| cx.global::<Opened>().0[&key]);
        let view = window
            .update(cx, |root, _, cx| {
                root.downcast::<Root>()
                    .expect("a Root")
                    .read(cx)
                    .view()
                    .clone()
                    .downcast::<CompareView>()
                    .expect("a Compare view")
            })
            .expect("the window is open");
        (window, view)
    }

    /// D596: under Wayland a Compare window open on a row and behind
    /// another is closed and a new one opened on the subject asked for, at
    /// the rectangle it had — while it holds nothing to lose. With an edit
    /// not saved the same window stays, the edit in it: Compare never
    /// loses an edit to coming forward (D415, D440). Make `open_with`
    /// activate the window it has and the first half is red; make
    /// `loses_nothing` say yes and the second is.
    #[gpui::test]
    fn an_open_compare_window_is_reopened_only_when_it_loses_nothing(cx: &mut TestAppContext) {
        struct Main;
        impl Render for Main {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
            }
        }
        cx.update(gpui_component::init);
        let main: AnyWindowHandle = cx.add_window(|_, _| Main).into();
        let manual = Comparison {
            autosave: false,
            ..Comparison::default()
        };
        let subject = || of(Handed::Text(MARKED.to_owned()));
        let open = |cx: &mut TestAppContext, forward: Forward| {
            cx.update(|cx| open_with(Some(7), subject(), manual, None, None, main, forward, cx));
            cx.run_until_parked();
        };
        let behind = |cx: &mut TestAppContext| {
            main.update(cx, |_, window, _| window.activate_window())
                .expect("the main window is open");
            cx.run_until_parked();
        };

        open(cx, Forward::Activate);
        let (first, _) = open_on(cx, 7);
        let rect = first
            .update(cx, |_, window, _| window.bounds())
            .expect("open");

        behind(cx);
        open(cx, Forward::Reopen);
        let (second, view) = open_on(cx, 7);
        assert_ne!(
            second, first,
            "a window with nothing to lose was not reopened"
        );
        assert!(
            !cx.windows().contains(&first),
            "the window it replaced is open"
        );
        assert_eq!(
            second
                .update(cx, |_, window, _| window.bounds())
                .expect("open"),
            rect,
            "the rectangle moved"
        );

        let mut window = gpui::VisualTestContext::from_window(second, cx);
        type_in(&view, "an edit\n", &mut window);
        behind(cx);
        open(cx, Forward::Reopen);
        let (third, view) = open_on(cx, 7);
        assert_eq!(third, second, "reopened over an edit not saved");
        assert_eq!(
            &*view.read_with(cx, |view, cx| view.current(cx)),
            "an edit\n",
            "the edit was lost"
        );
    }

    /// GPUI opens a window on the next turn of its loop (gpui-pre 0.3.16),
    /// so a second ask for the same row before the first window is open
    /// sees no window yet. It opens nothing: one row, one window. Take the
    /// `Opening` check out of `open_with` and this is red.
    #[gpui::test]
    fn two_asks_before_the_window_opens_open_one(cx: &mut TestAppContext) {
        struct Main;
        impl Render for Main {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
            }
        }
        cx.update(gpui_component::init);
        let main: AnyWindowHandle = cx.add_window(|_, _| Main).into();
        let subject = || of(Handed::Text(MARKED.to_owned()));
        let before = cx.windows().len();
        cx.update(|cx| {
            for _ in 0..2 {
                open_with(
                    Some(9),
                    subject(),
                    Comparison::default(),
                    None,
                    None,
                    main,
                    Forward::Activate,
                    cx,
                );
            }
        });
        cx.run_until_parked();
        assert_eq!(cx.windows().len(), before + 1, "two windows on one row");
        let (window, _) = open_on(cx, 9);
        assert!(cx.windows().contains(&window));
    }

    /// D592 in this window: the title bar's close, under client-side
    /// decorations, is the desktop's — with an edit not saved it keeps the
    /// window and asks, as `may_close` does. gpui-component's own default
    /// for that button, `remove_window`, would have dropped the edit.
    #[gpui::test]
    fn the_title_bars_close_asks_before_an_edit_goes(cx: &mut TestAppContext) {
        let manual = Comparison {
            autosave: false,
            ..Comparison::default()
        };
        let (view, window) = window_with(cx, MARKED, manual);
        type_in(&view, "kept by the question\n", window);
        let handle = window.window_handle();
        window.update(crate::chrome::close);
        window.run_until_parked();
        assert!(
            cx.windows().contains(&handle),
            "closed over an edit not saved"
        );
        assert!(
            view.read_with(cx, |view, _| view.saving.question.is_some()),
            "closed without asking"
        );
    }

    /// F23 (D752): ⌘W closes Compare once the key's own dispatch has
    /// returned. On the owner's Mac the key's release reached the window
    /// 42 ms after its press; removed inside the press, the window was gone
    /// from GPUI by then, and GPUI logged `ERROR main : window not found`.
    /// Put `window.remove_window()` back in `CloseCompare` and this is red.
    #[gpui::test]
    fn the_key_that_closes_compare_finds_it_when_let_go(cx: &mut TestAppContext) {
        cx.update(init);
        let (_view, window) = window_with(cx, MARKED, Comparison::default());
        let handle = window.window_handle();
        crate::chrome::press_and_let_go(window, "secondary-w");
        assert!(
            !window.cx.windows().contains(&handle),
            "⌘W left Compare open"
        );
    }

    /// F23 (D752), the question's road: Discard closes Compare once the
    /// answer's own event has returned — the click's release, or the key's
    /// that chose it, finds the window, as ⌘W's does. Put
    /// `window.remove_window()` back at Discard and this is red.
    #[gpui::test]
    fn discard_closes_compare_after_the_event_that_chose_it(cx: &mut TestAppContext) {
        let manual = Comparison {
            autosave: false,
            ..Comparison::default()
        };
        let (view, window) = window_with(cx, MARKED, manual);
        type_in(&view, "let go of\n", window);
        let handle = window.window_handle();
        window.update(crate::chrome::close);
        window.run_until_parked();
        let question = window.update(|_, cx| {
            view.read(cx)
                .saving
                .question
                .as_ref()
                .map(|(question, _)| question.clone())
                .expect("the close asked")
        });
        window.update(|_, cx| {
            question.update(cx, |question, cx| question.answer(dialog::Pick::Second, cx))
        });
        assert!(
            window.cx.windows().contains(&handle),
            "Discard took the window away inside the event that chose it"
        );
        window.run_until_parked();
        assert!(
            !window.cx.windows().contains(&handle),
            "Discard left Compare open"
        );
    }

    // -- words that fit the window (F27) --------------------------------

    /// Wider than anything the window says in any language: what each part
    /// measures with nothing pressing on it.
    const ROOMY: Size<Pixels> = size(px(4000.0), px(720.0));

    /// The window in `cx` resized to `at` and drawn: its width, and where
    /// each of `selectors` was painted.
    fn parts_at<const N: usize>(
        at: Size<Pixels>,
        selectors: [&'static str; N],
        cx: &mut gpui::VisualTestContext,
    ) -> (Pixels, [Bounds<Pixels>; N]) {
        cx.simulate_resize(at);
        cx.run_until_parked();
        let width = cx.update(|window, _| window.viewport_size().width);
        assert_eq!(width, at.width, "the window was not resized");
        let parts = selectors.map(|selector| {
            cx.debug_bounds(selector)
                .unwrap_or_else(|| panic!("no {selector} was painted"))
        });
        (width, parts)
    }

    /// Every miss, said, so that one red run names all of them.
    #[derive(Default)]
    struct Misses(Vec<String>);

    impl Misses {
        fn unless(&mut self, held: bool, said: impl FnOnce() -> String) {
            if !held {
                self.0.push(said());
            }
        }
    }

    /// The window's default width and its least.
    const WIDTHS: [Size<Pixels>; 2] = [DEFAULT_SIZE, MIN_SIZE];

    /// Every kind of banner a window opens with: what the result is, and
    /// where an edit of it goes. Row 36 of the owner's run is the rewrite
    /// with nothing kept.
    fn banner_subjects(scratch: &Scratch) -> Vec<(&'static str, Subject)> {
        let source = scratch.file("notes.md", MARKED.as_bytes());
        let delivered = scratch.file("notes.rewritten.md", b"# Notes\n\nA rewritten line.\n");
        let rewritten = |kept| Subject {
            handed: Handed::Path(source.clone()),
            intake: None,
            made: Made::Rewritten {
                from: RewriteFrom::File(delivered.clone()),
                kept,
            },
        };
        vec![
            ("a clean not written yet", of(Handed::Path(source.clone()))),
            ("a rewrite (row 36)", rewritten(None)),
            (
                "a rewrite that kept one paragraph of three",
                rewritten(Some((1, 3))),
            ),
            (
                "a rewrite that kept every paragraph",
                rewritten(Some((3, 3))),
            ),
            (
                "a clean that is the original itself",
                Subject {
                    handed: Handed::Path(source.clone()),
                    intake: None,
                    made: Made::CleanedTo(CleanedTo::File(source.clone())),
                },
            ),
        ]
    }

    /// F27 (D748): the banner of every kind of window, at the default
    /// width and at the least. The explanation wraps beside the controls,
    /// Back to … keeps the width its label needs, and nothing of the row
    /// goes past the window's right edge.
    fn banner_misses(language: &str, misses: &mut Misses, cx: &mut TestAppContext) {
        let scratch = Scratch::new(&format!("banner-{language}"));
        for (what, subject) in banner_subjects(&scratch) {
            let (_, _, cx) =
                saving_window(cx, &scratch, subject, Comparison::default(), None, None);
            let parts = [BANNER_TEXT, BANNER_RESET, BANNER_HELP];
            let (_, [roomy_text, roomy_reset, _]) = parts_at(ROOMY, parts, cx);
            for at in WIDTHS {
                let (width, [text, reset, help]) = parts_at(at, parts, cx);
                let here = format!("{language}, {what}, {} pt wide", f32::from(width));
                misses.unless(help.right() <= width, || {
                    format!(
                        "{here}: the help button ends at {:?}, past the window's edge",
                        help.right()
                    )
                });
                misses.unless(
                    (reset.size.width - roomy_reset.size.width).abs() < px(0.5),
                    || {
                        format!(
                            "{here}: Back to … is {:?} wide, and its label needs {:?}",
                            reset.size.width, roomy_reset.size.width
                        )
                    },
                );
                misses.unless(text.right() <= reset.left(), || {
                    format!(
                        "{here}: the explanation ends at {:?}, under Back to … at {:?}",
                        text.right(),
                        reset.left()
                    )
                });
                // Wrapped, not cut: every line is still there, and at the
                // least width every sentence takes more than one.
                misses.unless(text.size.height >= roomy_text.size.height, || {
                    format!("{here}: the explanation lost a line")
                });
                misses.unless(
                    at != MIN_SIZE || text.size.height > roomy_text.size.height,
                    || format!("{here}: the explanation did not wrap"),
                );
            }
        }
    }

    /// D749 under the panes: whatever the line says of a save that did not
    /// happen stays inside the window, and the count of lines beside it
    /// keeps its words.
    fn status_misses(language: &str, misses: &mut Misses, cx: &mut TestAppContext) {
        let scratch = Scratch::new(&format!("status-{language}"));
        let (_, subject) = banner_subjects(&scratch).swap_remove(1);
        let (view, _, cx) = saving_window(cx, &scratch, subject, Comparison::default(), None, None);
        for why in [
            NotSaved::Busy,
            NotSaved::Changed,
            NotSaved::Link,
            NotSaved::Original,
            NotSaved::Gone,
            NotSaved::Unreadable,
        ] {
            cx.update(|_, cx| {
                view.update(cx, |view, cx| {
                    view.saving.not_saved = Some(view.why(&why));
                    cx.notify();
                });
            });
            let (_, [roomy_summary, _]) = parts_at(ROOMY, [SUMMARY, STATUS], cx);
            for at in WIDTHS {
                let (width, [summary, status]) = parts_at(at, [SUMMARY, STATUS], cx);
                let here = format!(
                    "{language}, not saved ({why:?}), {} pt wide",
                    f32::from(width)
                );
                misses.unless(status.right() <= width, || {
                    format!(
                        "{here}: the status ends at {:?}, past the window's edge",
                        status.right()
                    )
                });
                misses.unless(summary.right() <= status.left(), || {
                    format!("{here}: the status runs over the count of lines")
                });
                misses.unless(
                    (summary.size.width - roomy_summary.size.width).abs() < px(0.5),
                    || format!("{here}: the count of lines was squeezed"),
                );
            }
        }
    }

    /// D749 in the middle of the window: every refusal's sentence wraps
    /// inside it, rather than centred past both of its edges.
    fn refusal_misses(language: &str, misses: &mut Misses, cx: &mut TestAppContext) {
        let (view, cx) = window_with(cx, MARKED, Comparison::default());
        for refusal in [
            Refusal::NotText,
            Refusal::TooBig { size: 9 << 30 },
            Refusal::Unreadable,
            Refusal::Undecodable {
                encoding: Encoding::Utf8,
                offset: 1_048_576,
            },
            Refusal::Unable(clean::Unable::UnnamedEncoding),
            Refusal::Unable(clean::Unable::Unread),
        ] {
            let what = format!("{refusal:?}");
            cx.update(|_, cx| {
                view.update(cx, |view, cx| {
                    view.state = State::Refused(refusal);
                    cx.notify();
                });
            });
            for at in WIDTHS {
                let (width, [sentence]) = parts_at(at, [REFUSAL], cx);
                misses.unless(sentence.left() >= px(0.0) && sentence.right() <= width, || {
                    format!(
                        "{language}, refused ({what}), {} pt wide: the sentence runs from {:?} to {:?}",
                        f32::from(width),
                        sentence.left(),
                        sentence.right()
                    )
                });
            }
        }
    }

    /// A selector made at run time, for `debug_bounds`, which takes only
    /// `'static` ones.
    fn selector(selector: String) -> &'static str {
        Box::leak(selector.into_boxed_str())
    }

    /// Drag the handle between the two panes to `x` — a person's drag:
    /// pressed on the handle, moved a little so the drag starts, then to
    /// `x`, and let go.
    fn drag_split(x: Pixels, cx: &mut gpui::VisualTestContext) {
        use gpui::{point, Modifiers, MouseButton};
        let pane = cx
            .debug_bounds(result::STRIP)
            .expect("the result's strip was painted");
        let y = pane.bottom() + px(100.0);
        let handle = pane.left() - px(2.0);
        cx.simulate_mouse_down(point(handle, y), MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(
            point(handle + px(10.0), y),
            MouseButton::Left,
            Modifiers::none(),
        );
        cx.simulate_mouse_move(point(x, y), MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(point(x, y), MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
    }

    /// D758 on the result's strip, as drawn now in a window `width` wide:
    /// every control painted ends inside the result's pane, every control
    /// not painted is a line of the more menu — opened with a click, and
    /// inside the window — and nothing is both. The more button is there
    /// exactly when something was left off. The controls left off.
    fn strip_misses(
        here: &str,
        width: Pixels,
        controls: &[result::Control],
        misses: &mut Misses,
        cx: &mut gpui::VisualTestContext,
    ) -> Vec<result::Control> {
        let pane = cx
            .debug_bounds(result::STRIP)
            .expect("the result's strip was painted");
        misses.unless(pane.right() <= width, || {
            format!(
                "{here}: the result's pane ends at {:?}, past the window's edge",
                pane.right()
            )
        });
        let mut hidden = Vec::new();
        for &control in controls {
            match cx.debug_bounds(control.id()) {
                Some(button) => misses.unless(
                    button.left() >= pane.left() && button.right() <= pane.right(),
                    || {
                        format!(
                            "{here}: {control:?} runs from {:?} to {:?}, outside the pane's {:?} to {:?}",
                            button.left(),
                            button.right(),
                            pane.left(),
                            pane.right()
                        )
                    },
                ),
                None => hidden.push(control),
            }
        }
        let more = cx.debug_bounds(result::MORE);
        misses.unless(hidden.is_empty() == more.is_none(), || {
            format!("{here}: the more button is {more:?} with {hidden:?} left off the strip")
        });
        let Some(more) = more else {
            return hidden;
        };
        misses.unless(
            more.left() >= pane.left() && more.right() <= pane.right(),
            || format!("{here}: the more button is {more:?}, outside the pane {pane:?}"),
        );

        cx.simulate_click(more.center(), gpui::Modifiers::default());
        cx.run_until_parked();
        for &control in controls {
            let line = cx.debug_bounds(selector(result::line_selector(control)));
            if hidden.contains(&control) {
                misses.unless(
                    line.is_some_and(|line| line.left() >= px(0.0) && line.right() <= width),
                    || format!("{here}: {control:?} is off the strip, and its line in the menu is {line:?}"),
                );
            } else {
                misses.unless(line.is_none(), || {
                    format!("{here}: {control:?} is both a button and a line of the menu")
                });
            }
        }
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        if let Some(&first) = hidden.first() {
            misses.unless(
                cx.debug_bounds(selector(result::line_selector(first)))
                    .is_none(),
                || format!("{here}: Escape left the more menu open"),
            );
        }
        hidden
    }

    /// D758: the result's strip at a roomy width, at the window's least,
    /// and with the split dragged narrow at its default. Roomy, every
    /// control is a button and there is no more button; narrower, what
    /// does not fit is a line of the more menu, the rest stays inside the
    /// pane. Before, at 640 pt Show whitespace ended at 660 px.
    fn toolbar_misses(language: &str, misses: &mut Misses, cx: &mut TestAppContext) {
        let scratch = Scratch::new(&format!("toolbar-{language}"));
        let (_, subject) = banner_subjects(&scratch).swap_remove(1);
        let (view, _, cx) = saving_window(cx, &scratch, subject, Comparison::default(), None, None);
        let controls = cx.update(|_, cx| view.read(cx).result.read(cx).controls());
        misses.unless(controls.first() == Some(&result::Control::Offer), || {
            format!("{language}: the strip does not start with Save: {controls:?}")
        });

        let (width, _) = parts_at(ROOMY, [result::STRIP], cx);
        let here = format!("{language}, {} pt wide", f32::from(width));
        let hidden = strip_misses(&here, width, &controls, misses, cx);
        misses.unless(hidden.is_empty(), || {
            format!("{here}: {hidden:?} left off a strip with room for all")
        });

        let (width, _) = parts_at(MIN_SIZE, [result::STRIP], cx);
        let here = format!("{language}, {} pt wide", f32::from(width));
        strip_misses(&here, width, &controls, misses, cx);

        let (width, _) = parts_at(DEFAULT_SIZE, [result::STRIP], cx);
        drag_split(width - px(150.0), cx);
        let pane = cx
            .debug_bounds(result::STRIP)
            .expect("the result's strip was painted");
        let here = format!(
            "{language}, {} pt wide, the result's pane dragged to {} pt",
            f32::from(width),
            f32::from(pane.size.width)
        );
        misses.unless(pane.size.width < px(200.0), || {
            format!("{here}: the split did not move")
        });
        let hidden = strip_misses(&here, width, &controls, misses, cx);
        misses.unless(!hidden.is_empty(), || {
            format!("{here}: nothing was left off a narrow strip")
        });
    }

    /// Set by the test below for the child process it starts.
    const WORDS_ISOLATED: &str = "WIPEMARK_TEST_COMPARE_WORDS_ISOLATED";

    /// F27 (D748, D749): what the Compare window says fits it, in every
    /// language the binary ships — German and Russian say the same things
    /// in longer words — at its default width and at its least. Run in a
    /// process of its own, because the language is the process's
    /// (`language::tests::switching_language_retranslates_the_selector_and_the_window`
    /// says why). Take `min_w_0` off the banner's explanation and Back to …
    /// ends past the window's right edge at 1120 pt, in every language and
    /// for every kind of result; off the status or the refusal and their
    /// sentences run off the window: red. D758 on the result's strip, too:
    /// let its row paint every button and Show whitespace ends at 660 px at
    /// 640 pt, nine buttons past the pane dragged to 150 pt; let the more
    /// menu list every control and each kept one is a button and a line at
    /// once: red.
    #[test]
    fn compare_s_words_fit_its_window_in_every_language() {
        const BODY: &str = "compare::tests::compare_s_words_fit_its_window_in_a_process_of_its_own";
        let output = std::process::Command::new(std::env::current_exe().expect("the test binary"))
            .args(["--exact", BODY, "--ignored", "--test-threads=1"])
            .env(WORDS_ISOLATED, "1")
            .output()
            .expect("the test binary runs");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && stdout.contains("test result: ok. 1 passed"),
            "the window's words did not fit it:\n{stdout}\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    /// The body of the test above. Ignored so that a run of the suite
    /// never moves the language beside the tests that read English; under
    /// a plain `--ignored` run, without the variable, it does nothing.
    #[gpui::test]
    #[ignore = "moves the process-wide language; run in its own process by compare_s_words_fit_its_window_in_every_language"]
    fn compare_s_words_fit_its_window_in_a_process_of_its_own(cx: &mut TestAppContext) {
        use wipemark_i18n::LanguagePreference;
        if std::env::var_os(WORDS_ISOLATED).is_none() {
            return;
        }
        let shipped = wipemark_i18n::available_languages();
        assert!(shipped.len() >= 3, "{shipped:?}");
        let mut misses = Misses::default();
        for language in shipped {
            let tag = language.id.to_string();
            let chosen = LanguagePreference::parse(&tag).expect("a shipped tag");
            assert_eq!(wipemark_i18n::select(&chosen).to_string(), tag);
            banner_misses(&tag, &mut misses, cx);
            status_misses(&tag, &mut misses, cx);
            refusal_misses(&tag, &mut misses, cx);
            toolbar_misses(&tag, &mut misses, cx);
        }
        wipemark_i18n::select(&LanguagePreference::System);
        assert!(misses.0.is_empty(), "\n{}", misses.0.join("\n"));
    }
}
