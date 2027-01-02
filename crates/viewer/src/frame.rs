//! The per-frame policies the viewport runs — as values, so they are
//! replayable.
//!
//! # What that sentence decides, and what it therefore excludes
//!
//! A policy belongs here when it is a pure function of ONE frame: hand
//! it the values that frame holds and it answers the same way every
//! time, with no window, no session and no process around it. That is
//! what makes a rule about the chrome testable at all, and these rules
//! used to sit inside [`crate::app::ViewerBehavior::viewport_ui`] and
//! `ViewerApp::perform_batch` — `app`-gated code no test can execute,
//! so the crate's own claim that "everything between event conversion
//! and painting is exercised by `tests/`" was false about exactly the
//! decisions most likely to be wrong.
//!
//! What is here is all of that shape. **What the chrome has to say and
//! which of its two channels says it**: the [`Subject`] / [`Message`] /
//! [`StatusUpdate`] / [`RankedVerdict`] / [`Badge`] vocabulary, the doors
//! that build one, the two that spend one — [`deliver`] for a policy's
//! [`StatusUpdate`], [`apply`] for the ranking's [`RankedVerdict`], and
//! the types decide which, not the caller — and [`frame_status`]'s
//! ranking over a frame's news. **The toolbar
//! badge for the landed product** ([`product_badge`]) and the rest of
//! the badge family beside it.
//! **What a folded event stream amounts to**
//! ([`folded_is_a_camera_event`], [`fold_status`]), **what a frame says
//! about work outstanding** ([`progress`]), and **where a file dialog
//! opens** ([`dialog_dir`]).
//!
//! The frame loop still decides WHEN to call one. It no longer decides
//! what one MEANS.
//!
//! **The exclusions are the other half of the charter**, and they are
//! where this module has drifted before. A concern that reads AMBIENT
//! PROCESS STATE is a function of the machine rather than of the
//! frame, and cannot be replayed from any value a test builds: that is
//! [`crate::platform`]. A concern that carries state ACROSS frames is
//! not a function of one frame at all — the id pass's query
//! bookkeeping remembers what it asked and what it asked about, which
//! is the whole of why it works: that is [`crate::idpass`]. Both are
//! CONSUMED here — [`cursor_status`] takes an [`IdStep`] and turns it
//! into news — and neither is decided here.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).
//!
//! # Two questions, and they are not the same question
//!
//! Something the chrome has to say is sorted twice, and the two sorts
//! are INDEPENDENT.
//!
//! **Which channel it goes to.** A [`Badge`] is a READ OF HELD STATE
//! A READER CONSULTS; a [`Message`] on the status line is the OUTCOME
//! OF SOMETHING THAT JUST HAPPENED. Both halves of the badge clause
//! are load-bearing, and the second half is the one that decides the
//! hard cases.
//!
//! A badge therefore outlives the frame that raised it while the line
//! carries one frame's news. That lifetime is the CONSEQUENCE of the
//! test, not the test: it is what the split reads like from outside,
//! and it cannot sort a fact that is both true after its frame and
//! provoked by one.
//!
//! **The channel is decided by PROVENANCE** — what caused the sentence
//! to exist — and not by what it is about (Ev, 2026-09-06). Every
//! refusal is about something and caused by something, so both are
//! coherent axes; provenance wins because it is the only one a reader
//! can SEE, in whether the sentence exists on a frame where nobody
//! acted.
//!
//! **"Held state" is the mechanical shadow of that, a strong
//! indicator and not a decision procedure**, and sorting the line's
//! writers on this paragraph needs the three ways it falls short said
//! out loud:
//!
//! * **It is a property of the FACT, not of a signature.**
//!   [`unindexed_refusal`] takes a `&NotIndexed` and nothing else;
//!   what makes it an outcome is that [`crate::pickcache::unindexed`]
//!   raises it for a `Select` and for nothing else, so the sentence
//!   exists because the user clicked. Reading it off the door is
//!   wrong; it has to be traced to whoever raises it.
//! * **Tracing that far does not settle it either.**
//!   [`crate::idpass::Disagreement`] reads only held state — the
//!   outstanding id answer, the index, the cursor — and
//!   [`IdStep::Hold`] recomputes
//!   it on every frame the cursor holds still, so the mechanical form
//!   alone badges it. What sorts it onto the line is *a reader
//!   CONSULTS a badge*: a claim about where the pointer is this
//!   instant is something a reader is told, not something they keep
//!   open and act against.
//! * **Whether a fact is held is a choice the author makes.**
//!   `ViewerApp`'s `scene_fault` and `projection_fault` did not exist
//!   until the badges that read them did, and any outcome can be made
//!   a read by storing it. So the mechanical form CONSTRAINS the
//!   answer and never supplies it: what it rules out is a badge with
//!   nothing to read.
//!
//! **What retires it.** Both channels carry a [`Subject`] — the
//! recurring event stream whose next event makes the thing the wrong
//! answer — and carrying one never decided which channel a fact goes
//! to. What differs is the ENFORCEMENT. A message is STORED as a
//! message, so retiring it is the chrome's own bookkeeping: [`deliver`]
//! matches the held message's subject against a
//! [`StatusUpdate::Expire`] and drops it, and [`RankedVerdict::Clear`]
//! sweeps the line whole. **No such machinery touches a badge** — its
//! subject names the event that changes the state it reads, and the
//! badge ends because the read does.
//!
//! That is not the same as saying nobody keeps a badge alive. The
//! state a badge reads may itself be bookkept by hand: `ViewerApp`
//! clears `scene_fault` where a rebuild lands and [`crate::pane::viewport`]
//! clears `projection_fault` where a matrix forms, which is the same
//! work spelled as an assignment about the SEAM instead of a verdict
//! about the chrome. [`index_badge`] needs none, because the
//! pick cache was already holding its refusal and its index; what it
//! reads beside them — the landed evaluation, through the node rows' blame —
//! is held by the session and ends with the same landing. What the split buys is that
//! no writer has to decide the fate of anyone else's sentence.
//!
//! So [`projection_badge`] is a badge — a read of the camera and the
//! viewport, true on every frame until a projection can be formed —
//! that has the subject [`Subject::Camera`]. Those two answers are not
//! rivals, and one seam's two doors cannot disagree about the second
//! one: [`SeamSubject`] is where a seam's subject is stated, once, at
//! the type of the refusal.
//!
//! # The line: news, ranked
//!
//! Every sentence on the line is something that HAPPENED — an action
//! the document refused, a pick a tool declined, a placement a later
//! edit withdrew — and which of a frame's news SHOULD win is
//! [`frame_status`]'s ranking. What stops it being the news is an
//! event about its subject: a camera verdict goes on the next camera
//! event, what the cursor said on the next cursor move, and what the
//! document said on the next act the document accepts. That last is
//! [`RankedVerdict::Clear`], which sweeps the whole line because an
//! accepted act makes every standing complaint stale; the other two
//! are [`StatusUpdate::Expire`], which retires one subject and leaves
//! the rest alone. Before this rule the only sweeper was `Clear`, so
//! refusing a camera move and then orbiting left the refusal on the
//! line for as long as the user navigated: navigation acts on nothing.
//!
//! **Every writer but one reaches the line through that ranking**, and
//! the one that does not is named below. A writer is anything that can
//! put a sentence on the line, and it goes through the ranking by
//! writing to the frame's notices — `ViewerApp`'s `notices`, which
//! `ViewerBehavior` lends the panes.
//!
//! **Nothing enforces the "but one".** The types close one route
//! around the ranking: a policy answers in [`StatusUpdate`], [`deliver`]
//! is the only door that takes one and sends its `Show` to the notices,
//! and [`apply`] takes only a [`RankedVerdict`] — so a policy's verdict
//! handed to the field-writing door does not build. They do not close
//! the field. `ViewerBehavior` lends the panes the field itself (its
//! `status`, which [`deliver`] needs for the retirements below), and
//! [`RankedVerdict`]'s variants are public, so a pane that assigned the
//! field, or handed [`apply`] a [`RankedVerdict::Show`] it built
//! itself, would put a sentence on the line the ranking never saw,
//! with nothing going red. So this is the tree as read, not a
//! guarantee. It gives no number: the writers are a grep rather than a type, and a row that
//! counted them — the way `frame_policy.rs`'s
//! `the_readme_counts_its_two_populations_correctly` counts
//! `ViewerApp::store`'s reads — would go red at every new writer and
//! not at a writer that bypassed the ranking, which is the defect.
//!
//! The membership test is stated rather than inferred: a writer is
//! outside the ranking if it **can put a SENTENCE on the line that the
//! ranking never saw**. That is not the same as reaching the field
//! outside the ranking, and the difference is a retirement. A
//! retirement says nothing, so there is nothing to weigh it against
//! and nothing to join it to; ranking one is not a stricter discipline
//! but a category error. So [`deliver`], the one door every policy's
//! verdict goes through, splits it: news to the frame's notices,
//! retirement to the field. [`cursor_status`], which returns only
//! [`StatusUpdate::Keep`] and [`StatusUpdate::Expire`], was never one
//! of these writers although its answer reaches the field directly —
//! and should it grow a `Show`, that `Show` joins the notices without
//! its call site changing.
//! [`apply`] is the other door and takes the other type: the
//! ranking's own answer, a [`RankedVerdict`], which has already been
//! weighed against everything the frame said and must not be weighed
//! again.
//!
//! **The exception is the startup initializer**, `ViewerApp::new`'s
//! `status: startup_notices(&notices)` — the preferences file's
//! complaints, and the launch directory's when it cannot be read,
//! rendered into the field before any frame has run, where
//! the session's first accepted act silently deletes them. It cannot
//! simply join the notices: a complaint about the file as it stands is
//! a read of held state, so under this module's own rule it wants a
//! BADGE, and badging it means HOLDING it and deciding what retires
//! it. That is a design question, tracked as
//! `work/vseam/startup-notices-need-holding-to-badge.md` and not
//! asserted here as done.
//!
//! # The toolbar: held state, read
//!
//! A badge is a function of the typed value it reads, so each one's
//! SILENCE is a row a test can write; each states its own [`Tone`],
//! which is the actionable-or-not rule the toolbar used to pick a
//! colour for at four call sites; and one draw at the toolbar consumes
//! them all. The members are the at-rest check ([`at_rest_badge`]),
//! the advisory checks ([`checks_badge`]), the δ the display budget
//! chose ([`delta_badge`]), the product fault ([`product_badge`]) and
//! the standing product it stands in for ([`product_entry`]), the
//! store that keeps no preferences ([`prefs_badge`]), the profiles
//! the view draws nothing of ([`outlines_badge`]), the held edges the index cannot
//! name ([`held_edges_badge`]), and the three display seams that
//! hold a refusal — the scene ([`scene_badge`]), the pick index
//! ([`index_badge`]) and the projection ([`projection_badge`]).
//! The population is every function here returning `Option<Badge>`,
//! which `frame_policy.rs` counts against the README rather than
//! against this sentence.
//!
//! # Two rules that follow, one per channel
//!
//! Both are values here rather than conditions at a call site.
//! [`fold_status`] never CLEARS for a camera fold:
//! clearing is the acting batch's verdict alone ([`batch_status`]'s
//! [`RankedVerdict::Clear`], which a policy's [`StatusUpdate`] has no
//! spelling for), because an action the document accepted is the one
//! event that makes a standing complaint stale, and a fold that
//! cleared would be deciding the fate of messages written by everyone
//! else in the same frame. And the gather's verdict badges rather than writes, because
//! a fault about the document on screen outlives every frame the
//! camera moves in.

use pncad::document::sentence;
use std::collections::BTreeMap;
use std::path::Path;

use pncad::document::{
    CheckEvidence, CheckFinding, CheckId, ChecksReport, CopyRef, Doc, DocumentId, Evaluation,
    FindingSubject, Maintenance, NamedCell, Overlap, ProductError, ProductErrorKind,
    ProfileProgram, RecipeNodeId, Run, Said, Sentence, Speaker, VarId,
};
use pncad::prelude::{EntityKind, StableName};
use pncad::quantity::LengthUnit;

use crate::axispick::AxisEvent;
use crate::blend::BlendEvent;
use crate::camera::CameraError;
use crate::camera::Folded;
use crate::display::{PruneReport, Withdrawn};
use crate::idpass::IdStep;
use crate::layout::LayoutReport;
use crate::nodes::{Judged, NodeRow};
use crate::pickcache::{IndexSeam, NotIndexed};
use crate::pickindex::{EdgeNamesRefused, PickError, PickIndex, PickIndexError, UndrawnBody};
use crate::placement::PlacementEvent;
use crate::prefs::{Notice, PrefsError, StoreError, Unusable};
use crate::recourse::Failure;
use crate::scene::FittedDelta;
use crate::scene::SceneError;
use crate::seats::SeatEvent;
use crate::session::{
    AtRestBadge, Current, EdgeSelection, FaceSelection, OpOutcome, Outstanding, Refusal, RunFar,
    Selection, SessionOp,
};
use crate::tools::{PanelRefusal, ToolKind, ToolNotice};
use crate::vocab::{partial_mirror, vocabulary};

/// **What something the chrome shows is ABOUT** — carried by a
/// [`Message`] on the line and by a [`Badge`] on the toolbar alike.
///
/// A fact does not stop being TRUE. A camera refusal is still an
/// accurate report of a move that was refused, five hundred frames of
/// orbiting later; what has changed is that the user has asked the
/// camera five hundred further questions since, and the chrome is
/// answering the wrong one. So a fact names its subject, and an EVENT
/// about that subject retires it.
///
/// **The subject is chosen by the event that retires it**, never by
/// which module wrote the sentence and never by which channel carries
/// it. That is what makes this a rule and not five special cases: each
/// variant below names a recurring event stream, and a fact is about
/// whichever stream's next event makes it the wrong answer.
///
/// **The two channels retire it differently, and that is the whole of
/// the difference.** A message is held in a field, so [`deliver`] has to
/// be told: [`StatusUpdate::Expire`] names the subject and drops what
/// the line holds about it. A badge is held nowhere — it is recomputed
/// from the state it reads on the frame it is drawn — so its subject
/// names the event that changes that state, and nothing has to act on
/// it for the badge to go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    /// **The camera and where it is pointed** — retired by the next
    /// camera event, whatever that event says. A refused move and a
    /// projection that could not be formed are both about the camera,
    /// and the fold that follows is the user asking again.
    ///
    /// Issued by [`fold_status`], on every clean fold — for the
    /// LINE. The projection is a badge ([`projection_badge`]) and
    /// needs no issuer: it is read from the camera, so a camera that
    /// projects is a camera whose badge is gone. This `Expire` never
    /// reached the projection sentence in any case, because both
    /// `land` calls run earlier in the same [`crate::app::ViewerBehavior::viewport_ui`]
    /// that writes it.
    Camera,
    /// **The cursor and what lies under it** — retired by the next
    /// cursor move, and by the pointer leaving the pane.
    ///
    /// Issued by [`cursor_status`], off the id pass's own bookkeeping:
    /// a message about what was under the cursor is stale exactly when
    /// the outstanding pick question is, which is a judgement
    /// [`crate::idpass::IdQueryLog`] already makes.
    Cursor,
    /// **The document on screen and the acts aimed at it** — retired
    /// by the next batch holding an operation [`acts`] counts: swept by
    /// [`RankedVerdict::Clear`] when that batch refused nothing, and
    /// replaced by the refusal when it did.
    ///
    /// **No [`StatusUpdate::Expire`] issuer** — see the note below,
    /// which this shares with [`Self::Display`] and
    /// [`Self::Preferences`]. What sweeps it today is
    /// [`RankedVerdict::Clear`], and `Clear` is not this subject's
    /// event in any sense a type can check: it sweeps the whole line,
    /// a `Camera` message as readily as this one, because an act the
    /// document accepted makes every standing complaint stale
    /// ([`batch_status`]).
    Document,
    /// **The picture drawn from the document** — its δ, its scene, its
    /// pick index — retired by the next rebuild of the thing the
    /// message is about: the δ the display accepts next, the scene
    /// that lands, the index build that finishes.
    ///
    /// **No [`StatusUpdate::Expire`] issuer**, and the facts that
    /// wanted one are no longer on the line: the display seams HOLD
    /// their refusals, which is what makes them reads of held state,
    /// so the scene, the pick index and the δ the budget chose all
    /// badge ([`scene_badge`], [`index_badge`], [`delta_badge`]) and
    /// retire themselves. What still wears this subject on the line is
    /// news about the picture that an event provoked — a δ the user
    /// typed, a pick the user aimed at an index that is not there —
    /// and for those `Clear` is the only sweeper there is.
    Display,
    /// **The viewer's own settings and the file they are kept in** —
    /// retired by the next write of that file.
    ///
    /// **No [`StatusUpdate::Expire`] issuer**, for [`Self::Display`]'s
    /// reason.
    ///
    /// Like [`Self::Camera`] and [`Self::Display`] it wears both
    /// channels, and for the same reason: a write that was attempted
    /// and failed is an outcome ([`store_refusal`]), while a store
    /// that can never be written at all is a read of held state that
    /// no write ever retires ([`prefs_badge`]).
    Preferences,
    /// **The open tool and the clicks aimed at it** — retired by the
    /// next change of which tool is open: a tool closed, committed or
    /// swapped for another.
    ///
    /// Issued by [`tool_status`], once per batch.
    Tool,
    /// **The drag in flight and the number it was moved to** — retired by
    /// the drag's next move, whatever that move says. A move refused for
    /// a number its value cannot take is about that number, and the next
    /// move is the person asking for another.
    ///
    /// Issued by [`drag_status`], on every batch that moves one.
    Drag,
    /// **What is drawn in the place of a node with no body yet** — retired
    /// once the picture has the node's own.
    ///
    /// Issued by [`awaited_status`], once per picture.
    Awaited {
        /// The node.
        node: RecipeNodeId,
    },
}

/// **Three of the eight subjects are observationally identical on the
/// LINE today**, and saying so is part of the vocabulary rather than a
/// caveat on it. It is a statement about messages: a badge is retired
/// by the state it reads changing and asks no issuer for anything.
///
/// [`Subject::Camera`], [`Subject::Cursor`], [`Subject::Tool`] and
/// [`Subject::Drag`] have [`StatusUpdate::Expire`] issuers
/// ([`fold_status`], [`cursor_status`], [`tool_status`] and
/// [`drag_status`]), so a message wearing any of them is retired by
/// an event and a row can see the difference. [`Subject::Document`],
/// [`Subject::Display`] and [`Subject::Preferences`] have none, so
/// nothing yet distinguishes them: each is swept by
/// [`RankedVerdict::Clear`], which is subject-blind, and by nothing
/// else.
///
/// **What each of those three states is therefore a claim about its
/// FUTURE issuer, not about behaviour today** — the event that would
/// retire it once someone marks that event. They are three names
/// because they name three different events, and the alternative
/// (one name for "swept only by `Clear`") would have to be renamed
/// three ways the first time any of them grew an issuer.
///
/// **Deliberately partial, and told when [`Subject`] grows.** Nothing
/// forces this list to be complete — completeness is what it does not
/// claim, and the three without an issuer belong out of it, and so does
/// [`Subject::Awaited`], whose issuer is told of one node. What the
/// `partial_mirror!` invocation below forces
/// (`crates/viewer/src/vocab.rs` declares the macro) is that every
/// subject is either offered at a seat of this list or named there as
/// deliberately absent with its reason. A new subject WITH an issuer
/// would otherwise miss the list with no row going red, and its
/// messages would then be swept only by [`RankedVerdict::Clear`],
/// silently. The
/// suite's own row over this list holds a different direction — that
/// the ones named here are the ones the policies it calls actually
/// issue — and cannot see a policy it does not call.
pub const SUBJECTS_WITH_AN_EXPIRY_ISSUER: [Subject; 4] = [
    Subject::Camera,
    Subject::Cursor,
    Subject::Tool,
    Subject::Drag,
];

partial_mirror! {
    Subject, bare SUBJECTS_WITH_AN_EXPIRY_ISSUER,
    offered [Camera, Cursor, Tool, Drag],
    absent [
        Document => "its event is the next act the document ACCEPTS, \
                     which nothing marks yet; what sweeps it today is \
                     the subject-blind `RankedVerdict::Clear`",
        Display => "its event is the next rebuild of the thing the \
                    message is about, which nothing marks yet; the \
                    held facts about the picture badge instead, and \
                    the news that does wear this subject is swept only \
                    by `RankedVerdict::Clear`",
        Preferences => "its event is the next write of the preferences \
                        file, which nothing marks yet; swept only by \
                        `RankedVerdict::Clear`, for `Display`'s reason",
        Awaited { node: _ } => "`awaited_status` retires it, for one node, \
                                which no list can name",
    ],
}

/// **One frame's news**: what it is about, its own words, and whether
/// anything will say it again.
///
/// The text is composed by whoever raised it, from the typed value
/// that failed — nothing here writes prose about someone else's
/// failure. What this type adds is the two halves a `String` could not
/// carry: which recurring event makes the sentence the wrong answer
/// ([`Subject`]), and whether this line is the only telling it will get
/// ([`Retold`]). **The fields are private and [`Message::new`] is the
/// only public door**, for [`Badge`]'s reason: a struct literal is a
/// second way to build one, and a value whose whole point is that a
/// decision was made in one place must not have a spelling that skips
/// it. (The one other door, [`Message::joined`], is private and builds
/// from `Message`s the public door made.)
///
/// **A message's text carries no [`NOTICE_MARK`], and that is what
/// makes a joined line readable.** [`frame_status`] puts several
/// notices on one line separated by [`NOTICE_SEPARATOR`], so a reader
/// can only find the boundaries if the mark the separator is built
/// from means "a new notice starts here" and nothing else. That is a
/// claim about every string any producer will ever hand this type,
/// which no signature can carry — so the only door enforces it
/// instead of asserting it, and the invariant belongs to the value
/// rather than to the one function that happens to join today.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    subject: Subject,
    said: Sentence,
    retold: Retold,
}

/// **Whether anything will say this notice's news again** — the one
/// property [`frame_status`]'s rank 1 reads.
///
/// A notice's NEWS is what happened and why. It is said again when a
/// surface the reader reads in words keeps carrying it — a node row's
/// fault, which evaluation raises on every run — or when the reader's
/// own repeat of the act that raised it raises it again, as a refusal
/// or a declined pick does. **A symptom is not the news**: a seat
/// drawn empty, a part drawn at its mated pose, a later refusal that
/// no drag is in flight each show THAT something is so, never that an
/// edit made it so or why.
///
/// **The burden is on [`Retold::Again`].** A door answers `Again` only
/// when it can show the retelling from what it holds — the act it
/// answers, or a surface that always carries the news — and `Never`
/// wherever it cannot. The two mistakes are not symmetric: a `Never`
/// that was not needed puts one sentence beside a refusal, and an
/// `Again` that was wrong loses the news for good, which is the defect
/// this type exists to stop.
///
/// **Decided by the door that makes the message, and never by
/// default.** [`Message::new`] takes it as an argument, so every
/// producer — in this module, the panes, the app or the id pass —
/// answers the question at the site that knows what its message is
/// about, and the ranking reads the answer without asking what refused
/// beside it. A rule over PAIRS would need a table of which refusal may
/// hide which notice, and nothing states what would fill it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Retold {
    /// **Something says it again**, so a refusal may stand in front of
    /// it: dropping it from one frame's line loses nothing the reader
    /// will not meet again.
    Again,
    /// **Dropping it means nothing will ever say it.** This frame's
    /// line is the only telling, so a refusal in the same frame does
    /// not take its place ([`frame_status`]).
    Never,
}

impl Message {
    /// The same words, about `subject`.
    #[must_use]
    fn about(self, subject: Subject) -> Self {
        Self { subject, ..self }
    }

    /// A message about `subject`, in `text`'s own words — with any
    /// [`NOTICE_MARK`] in them rewritten to the within-a-notice mark —
    /// and whether anything will say it again.
    ///
    /// **Rewritten rather than refused.** A door that panicked would
    /// be reachable from the keyboard: [`delta_not_a_number`] echoes
    /// what the user typed into the δ field, so a pasted bullet would
    /// take the application down. And a text that asks for a boundary
    /// mark is asking for a list mark one level in — it is inside a
    /// notice, which is what [`LIST_SEPARATOR`] is for — so the
    /// rewrite says what the author meant at the level they are at.
    ///
    /// **`retold` has no default.** A default is a decision nobody
    /// made, and the one this door would make — [`Retold::Again`] —
    /// is the under-admission [`frame_status`]'s rank 1 exists to
    /// stop: a producer added later would drop its news beside a
    /// refusal without ever being asked whether it could.
    ///
    /// A mention whose spelling carries the mark — a label typed with
    /// it — is rewritten as words, since only words can be rewritten;
    /// it is then no link.
    pub fn new(subject: Subject, said: impl Into<Sentence>, retold: Retold) -> Self {
        let unmarked =
            |words: &str| Sentence::from(words.replace(NOTICE_MARK, LIST_SEPARATOR.trim()));
        let mut out = Sentence::new();
        for run in said.into().runs() {
            out.append(match run {
                Run::Words(words) => unmarked(words),
                // Kept told, so the surface that draws it says it in its
                // reader's notation (`widgets::sentence`).
                Run::Told(told) => {
                    let mut kept = Sentence::new();
                    kept.told(told.clone());
                    kept
                }
                Run::ByTag(tagged) => Sentence::from(tagged.clone()),
                Run::Mention(mention) => {
                    let spelled = crate::nodes::said(&Sentence::from(mention.clone()));
                    if spelled.contains(NOTICE_MARK) {
                        unmarked(&spelled)
                    } else {
                        Sentence::from(mention.clone())
                    }
                }
            });
        }
        Self {
            subject,
            said: out,
            retold,
        }
    }

    /// **One line carrying several notices**, separated by
    /// [`NOTICE_SEPARATOR`] — the rank-2 line [`frame_status`]
    /// composes, and the startup line [`startup_notices`] composes
    /// before any frame has run.
    ///
    /// **The one place a [`NOTICE_MARK`] is written into a message's
    /// text, and the reason [`Message::new`] can rewrite every
    /// other.** It takes [`Message`]s and not strings, so the texts it
    /// joins already satisfy the invariant and nothing it produces
    /// can be read as a boundary that was not one. A joiner handed
    /// raw strings would be a second way to mint the mark, which is
    /// the same objection [`Message::new`]'s private fields answer one
    /// level up — so this is private to the module, and the public
    /// door cannot express it.
    ///
    /// The caller decides the subject, because what a joined line is
    /// ABOUT is a separate question with its own rule
    /// ([`joined_subject`]). Its [`Retold`] is [`Retold::Never`] when
    /// any notice on it is: the field is total, and `Again` would be
    /// false of a line carrying a once-only telling.
    fn joined(subject: Subject, notices: &[Message]) -> Self {
        let never = notices.iter().any(|notice| notice.retold == Retold::Never);
        Self {
            subject,
            said: Sentence::joined(
                notices.iter().map(|notice| notice.said.clone()),
                NOTICE_SEPARATOR,
            ),
            retold: if never { Retold::Never } else { Retold::Again },
        }
    }

    /// What the message is about, and so what retires it.
    pub fn subject(&self) -> Subject {
        self.subject
    }

    /// The sentence shown on the line, its mentions kept: what the
    /// chrome draws (`widgets::sentence`).
    pub fn said(&self) -> &Sentence {
        &self.said
    }

    /// The sentence shown on the line, as text ([`crate::nodes::said`]).
    pub fn text(&self) -> String {
        crate::nodes::said(&self.said)
    }

    /// Whether anything will say its news again.
    pub fn retold(&self) -> Retold {
        self.retold
    }
}

/// **The message's own words, and only those.**
///
/// Destructured rather than field-read, so a field added to
/// [`Message`] is E0027 here and its author has to decide whether the
/// line says it. `subject` is the standing decision that it does not:
/// the subject ROUTES the message — it is what retires it
/// ([`StatusUpdate::Expire`]) and what a joined rank-2 line takes as
/// its own subject, so one recurring event can retire the joined
/// sentence. It does not RANK: [`frame_status`] ranks by SOURCE — a
/// refusal with the notices nothing will say again, else the frame's
/// notices, else the batch's own verdict — and no rank reads a
/// subject. A line that printed its own routing would be saying to
/// the user what the chrome says to itself.
///
/// `retold` is the same decision for the converse reason: it RANKS —
/// it is what lets a notice ride beside a refusal — and it is about
/// the line's future, which the line has no words for.
impl core::fmt::Display for Message {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            subject: _,
            said,
            retold: _,
        } = self;
        write!(f, "{said}")
    }
}

/// **A policy's verdict on the status line**: what one writer's events
/// should do to it, before anything has weighed it against the rest of
/// the frame.
///
/// Every policy in this module answers in this vocabulary —
/// [`fold_status`], [`cursor_status`] — and every one of them is spent
/// through [`deliver`], which is the only door that takes one. The
/// line's field is never written from a `StatusUpdate` directly: a
/// [`Self::Show`] is one candidate sentence among the frame's, and
/// only [`frame_status`]'s ranking decides which candidates the line
/// says. What the ranking answers is the other type, [`RankedVerdict`],
/// and that is the one [`apply`] takes.
///
/// **There is no `Clear` here, and that is a rule rather than a gap.**
/// Sweeping the whole line is what an act the document ACCEPTED does
/// ([`batch_status`]), and it is the ranking's answer, not a policy's:
/// a policy that could clear would be deciding the fate of sentences
/// written by writers it knows nothing about. A policy that has
/// nothing to say about its own subject any more says
/// [`Self::Expire`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StatusUpdate {
    /// Leave the line as it is.
    Keep,
    /// **An event about `Subject` happened and had nothing to say.**
    /// Whatever the line holds about that subject is now the answer to
    /// a question nobody is asking, and goes; a message about anything
    /// else is untouched.
    ///
    /// This is the whole difference between [`Self::Keep`] and a
    /// [`RankedVerdict::Clear`] that would be far too broad: a clean
    /// camera fold must retire the camera refusal it wrote a moment
    /// ago without deciding the fate of sentences written by writers
    /// it knows nothing about ([`fold_status`]).
    Expire(Subject),
    /// **One candidate sentence** — news this writer has, which joins
    /// the frame's notices and meets the ranking ([`deliver`]).
    Show(Message),
}

/// **The ranking's answer: what the line says after a whole frame.**
///
/// [`frame_status`] is the only public function that answers in it,
/// and [`apply`] is the only door that takes one. The variants are
/// public, so a hand-built `Show` still reaches [`apply`]; what the
/// type refuses is a policy's [`StatusUpdate`]. It is a separate type
/// from [`StatusUpdate`] because a `Show` means two different things
/// in the two: a policy's `Show` is one candidate that must be ranked,
/// and this `Show` is the WINNER, already weighed against everything
/// the frame said, which must reach the field and must not be ranked
/// again — handed back to the notices it would be joined with the
/// very list it won.
///
/// **The vocabularies differ in both directions, and each difference
/// is stated by the type that lacks it.** `Clear` is here and not in
/// [`StatusUpdate`]: sweeping the line is the verdict of an act the
/// document accepted, which only the batch has. `Expire` is there and
/// not here: a retirement is one writer's statement about its own
/// subject, and it reaches the field through [`deliver`] on the frame
/// its event happens, so the ranking never answers one.
///
/// **Why two three-state enums and not one**, although they share
/// `Keep` and `Show`: the shared `Show` means opposite things — a
/// candidate to be weighed, and the winner that must not be — and the
/// door a verdict takes is decided by which of the two it is. One
/// enum, or one with a shared core, puts both meanings back behind one
/// spelling, which is the defect this split exists to remove.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RankedVerdict {
    /// Leave the line as it is: the frame had no news and did not act.
    Keep,
    /// Clear it: the user acted, the document accepted it, and the
    /// frame had no news — an accepted act makes every standing
    /// complaint stale, whatever it was about.
    Clear,
    /// Show this message, replacing whatever the line held.
    Show(Message),
}

/// **Hand a policy's verdict to the frame**: what it has to SAY joins
/// the frame's notices, and what it retires goes straight to the field.
///
/// The two halves of a [`StatusUpdate`] reach the line by different
/// routes, and the difference is the whole of what this module ranks.
/// A [`StatusUpdate::Show`] is news — a sentence that competes with
/// every other sentence this frame produced, so it goes on `notices`
/// and meets [`frame_status`]'s ranking, which is what stops the same
/// frame's accepted batch from erasing it before it is painted.
/// [`StatusUpdate::Keep`] and [`StatusUpdate::Expire`] say nothing and
/// therefore compete with nothing: `Keep` is the absence of news
/// spelled as a decision, and `Expire` is a RETIREMENT, which must
/// reach the field directly because a notice cannot un-say anything.
///
/// **This is the door for every policy**, and which door a call site
/// uses is not the call site's decision: [`apply`] does not take a
/// [`StatusUpdate`], so a policy's verdict has nowhere else to go.
/// That is what makes a policy's arms safe to extend. A `Show` added
/// to [`cursor_status`] tomorrow joins the notices at
/// [`crate::pane::viewport`]'s id pass without that call site
/// changing, where a door chosen by reading the callee's arms would
/// have become a writer the ranking never saw.
///
/// **The variant that would most want the field by default is the one
/// it would be most wrong for**: a future `Show`-shaped arm is news by
/// construction. So the arms below say which side each of today's is
/// on rather than leaving it to be read off a binding's name.
///
/// A policy's verdict cannot be handed to the other door — this does
/// not build:
///
/// ```compile_fail,E0308
/// use viewer::frame::{apply, cursor_status, Message};
/// use viewer::idpass::IdStep;
///
/// let mut status: Option<Message> = None;
/// apply(&mut status, cursor_status(IdStep::Void));
/// ```
///
/// and the same call through this door does, which is what holds the
/// claim (stable rustdoc does not check the error code above):
///
/// ```
/// use viewer::frame::{cursor_status, deliver, Message};
/// use viewer::idpass::IdStep;
///
/// let (mut notices, mut status): (Vec<Message>, Option<Message>) = (Vec::new(), None);
/// deliver(&mut notices, &mut status, cursor_status(IdStep::Void));
/// ```
pub fn deliver(notices: &mut Vec<Message>, status: &mut Option<Message>, update: StatusUpdate) {
    match update {
        // News: it competes, so it must be ranked.
        StatusUpdate::Show(message) => notices.push(message),
        // Nothing to say, so nothing to rank, and nothing to write.
        StatusUpdate::Keep => {}
        // A retirement: it takes something away rather than adding to
        // what the frame has to say, and a notice cannot un-say
        // anything, so it reaches the field. It is the one arm that
        // reads the line before writing it, and it is why the field is
        // an `Option<Message>` and not an `Option<String>`: retiring a
        // message requires knowing what the message was about.
        StatusUpdate::Expire(subject) => {
            if status
                .as_ref()
                .is_some_and(|held| held.subject() == subject)
            {
                *status = None;
            }
        }
    }
}

/// **Apply the ranking's verdict to the status line**: the one place a
/// [`RankedVerdict`] becomes the field it describes.
///
/// It takes a [`RankedVerdict`] and nothing else, so what reaches the
/// field through here is only ever what [`frame_status`] decided —
/// a policy's [`StatusUpdate`] does not build here, and goes through
/// [`deliver`]. [`RankedVerdict::Keep`] is spelled as a decision rather
/// than as the absence of one: a writer that assigns the
/// `Option<Message>` itself has no way to say "I have nothing to add",
/// and the natural-looking spelling of it — assigning what it would
/// have shown — writes `None` over whatever another writer in the same
/// frame put there.
pub fn apply(status: &mut Option<Message>, verdict: RankedVerdict) {
    match verdict {
        RankedVerdict::Keep => {}
        RankedVerdict::Clear => *status = None,
        RankedVerdict::Show(message) => *status = Some(message),
    }
}

/// Whether an operation counts as an ACTION on the document, for the
/// status line's purpose.
///
/// **Hover does not.** The clear-on-a-clean-batch rule is about the
/// user having tried something that worked, so the last complaint is
/// stale. Moving the pointer is not that: it emits an operation on
/// every frame the cursor changes what it is over, refuses nothing by
/// construction, and left unfiltered it wipes the ratified
/// expression-driven affordance (G4) off the screen the instant the mouse
/// drifts over the viewport. Nor does re-reading the folder.
pub fn acts(op: &SessionOp) -> bool {
    match op {
        SessionOp::Hover(_) => false,
        // Re-reading the folder (opening Add part, Rescan) asks the
        // folder a question; it does nothing to the document, so the
        // last complaint still stands.
        SessionOp::ReadFolder => false,
        // The picture standing before a node follows the re-pick tool
        // being open (`app::ViewerApp`'s sync); opening the tool was
        // the act, and closing it after a refusal must not wipe the
        // refusal it closed on.
        SessionOp::ShowBefore { .. } => false,
        // A move of a drag is the drag going on: what was said since it
        // began (an undo refused because it is open) still stands, and
        // what an earlier move was refused for goes by [`drag_status`].
        SessionOp::PreviewGesture { .. }
        | SessionOp::PreviewVariableGesture { .. }
        | SessionOp::PreviewFreeMove { .. } => false,
        // select-pick: admitted — `acts` reads the op: a select is an act
        SessionOp::Select(_)
        | SessionOp::Follow(_)
        | SessionOp::DeleteNode { .. }
        | SessionOp::RemoveConstraint { .. }
        | SessionOp::IntoOwnSpace { .. }
        | SessionOp::SetSlot { .. }
        | SessionOp::SetSlotVariable { .. }
        | SessionOp::DeclineOffer { .. }
        | SessionOp::ProveRange { .. }
        | SessionOp::SetSlotUnit { .. }
        | SessionOp::SetSlotExpression { .. }
        | SessionOp::NegateSlot { .. }
        | SessionOp::SetVariable { .. }
        | SessionOp::Recount { .. }
        | SessionOp::SetVariableUnit { .. }
        | SessionOp::SetVariableText { .. }
        | SessionOp::DeclareVar { .. }
        | SessionOp::DeclareInto { .. }
        | SessionOp::RenameVar { .. }
        | SessionOp::DeleteVar { .. }
        | SessionOp::BeginGesture { .. }
        | SessionOp::BeginVariableGesture { .. }
        | SessionOp::CommitGesture { .. }
        | SessionOp::CommitVariableGesture { .. }
        | SessionOp::CancelGesture
        | SessionOp::Undo
        | SessionOp::Redo
        | SessionOp::CancelEvaluation
        | SessionOp::StopRange
        | SessionOp::Reevaluate
        | SessionOp::Open(_)
        | SessionOp::OpenHanded(_)
        | SessionOp::Save(_)
        | SessionOp::Overwrite(_)
        | SessionOp::SaveAsNewDocument(_)
        | SessionOp::SaveAnyway(..)
        | SessionOp::SetBodyOn { .. }
        | SessionOp::SetSpaceHidden { .. }
        | SessionOp::BeginFreeMove { .. }
        | SessionOp::CommitFreeMove { .. }
        | SessionOp::CancelFreeMove
        | SessionOp::AddMate { .. }
        | SessionOp::SetBundle { .. }
        | SessionOp::PlaceAndSetBundle { .. }
        | SessionOp::NewDocument { .. }
        | SessionOp::AddProfile { .. }
        | SessionOp::AddPath { .. }
        | SessionOp::AddDatum { .. }
        | SessionOp::DrawOnFace { .. }
        | SessionOp::DrawOnDatum { .. }
        | SessionOp::EditSteps { .. }
        | SessionOp::AddExtrude { .. }
        | SessionOp::AddRevolve { .. }
        | SessionOp::AddTube { .. }
        | SessionOp::AddHollowTube { .. }
        | SessionOp::AddLoft { .. }
        | SessionOp::AddSweep { .. }
        | SessionOp::AddBoolean { .. }
        | SessionOp::AddSplit { .. }
        | SessionOp::AddMirror { .. }
        | SessionOp::EachMember(_)
        | SessionOp::AddAssertion { .. }
        | SessionOp::AssertQuieting { .. }
        | SessionOp::AssertSolids { .. }
        | SessionOp::AssertMould { .. }
        | SessionOp::Place { .. }
        | SessionOp::AddPattern { .. }
        | SessionOp::AddFusedPattern { .. }
        | SessionOp::AddFillet { .. }
        | SessionOp::AddShell { .. }
        | SessionOp::AddDraft { .. }
        | SessionOp::AddChamfer { .. }
        | SessionOp::AddPart { .. }
        | SessionOp::AddInstance { .. }
        | SessionOp::AcceptPartVersion { .. }
        | SessionOp::SetLabel { .. }
        | SessionOp::SetBoundShape { .. }
        | SessionOp::SetLoftMatch { .. }
        | SessionOp::DrawFree { .. }
        | SessionOp::SetOpeningMode { .. }
        | SessionOp::Repick { .. }
        | SessionOp::SetProduct { .. }
        | SessionOp::AddToProduct { .. }
        | SessionOp::ProductIntoWorld
        | SessionOp::TakeFromProduct { .. }
        | SessionOp::RepointPlacements { .. } => true,
        SessionOp::CreateLabelled { creation, .. } => acts(creation.op()),
    }
}

/// **Whether `op` is one move of a drag in flight**, a value's or a free
/// move's.
fn moves_a_drag(op: &SessionOp) -> bool {
    matches!(
        op,
        SessionOp::PreviewGesture { .. }
            | SessionOp::PreviewVariableGesture { .. }
            | SessionOp::PreviewFreeMove { .. }
    )
}

/// **What a refusal of `op` is about**: the drag, where `op` is one move
/// of it, and the document otherwise.
#[must_use]
pub fn refusal_subject(op: &SessionOp) -> Subject {
    if moves_a_drag(op) {
        Subject::Drag
    } else {
        Subject::Document
    }
}

/// **What a picture retires**: the line's [`Subject::Awaited`] message
/// about a node that it no longer `awaits`.
#[must_use]
pub fn awaited_status(
    line: Option<&Message>,
    awaits: impl FnOnce(RecipeNodeId) -> bool,
) -> StatusUpdate {
    match line.map(Message::subject) {
        Some(subject @ Subject::Awaited { node }) if !awaits(node) => StatusUpdate::Expire(subject),
        _ => StatusUpdate::Keep,
    }
}

/// **What a batch that moves a drag retires**: the line's
/// [`Subject::Drag`] message, which an earlier move was refused with. A
/// move refused in this batch says its own after.
#[must_use]
pub fn drag_status(ops: &[SessionOp]) -> StatusUpdate {
    if ops.iter().any(moves_a_drag) {
        StatusUpdate::Expire(Subject::Drag)
    } else {
        StatusUpdate::Keep
    }
}

/// The status line after a batch: the refusal worth showing, or the
/// verdict that the line should be cleared or left alone.
///
/// A refusal always shows, even from a hover-only batch — a hover
/// cannot refuse today, and if one ever does, silence is the wrong
/// answer.
///
/// **Private, because it is an input to the ranking and not an answer
/// of it.** It answers in [`RankedVerdict`] — its three arms are the
/// ranking's own vocabulary, and its answer IS the ranking's when the
/// frame has no news — but a caller holding news that applied this
/// instead of [`frame_status`] would skip every notice the frame
/// produced. Outside this module the batch's verdict is spelled
/// `frame_status(&[], ops, refusal)`, which is the same answer and
/// cannot be asked of a frame with news without weighing it.
fn batch_status(
    ops: &[SessionOp],
    refusal: Option<(&Refusal, Subject)>,
    by: Speaker<'_>,
) -> RankedVerdict {
    // A refusal on the line is a sentence made once; the next batch that
    // acts retires it, so its labels stay fresh only while every op that
    // changes a label answers `acts` true (`crates/viewer/README.md`).
    match (ops.iter().any(acts), refusal) {
        (_, Some((refusal, subject))) => {
            RankedVerdict::Show(refusal_message(refusal, by).about(subject))
        }
        (true, None) => RankedVerdict::Clear,
        (false, None) => RankedVerdict::Keep,
    }
}

/// **The batch's refusal as the line will say it**: spoken again from
/// `doc`, the committed document the batch leaves
/// ([`Refusal::respoken`]), so a rename later in the same batch is the
/// label it says — unless an op in the batch replaced the document
/// (`Open`, `NewDocument`), whose ids say nothing about the refusal's,
/// and then it stands as it was raised.
#[must_use]
pub fn batch_refusal(
    refusal: Option<Refusal>,
    ops: &[SessionOp],
    doc: &Doc<ProfileProgram>,
) -> Option<Refusal> {
    let refusal = refusal?;
    Some(if ops.iter().any(SessionOp::replaces_the_document) {
        refusal
    } else {
        refusal.respoken(doc)
    })
}

/// **A [`Refusal`] as the line carries it** — the one place a refusal
/// becomes a [`Message`], whichever way it reached the frame.
///
/// A refusal is the document's answer to an act it was asked for, so
/// its subject is [`Subject::Document`]: it stops being the news when
/// the document accepts one. (A batch says a drag's move as the drag's:
/// [`refusal_subject`].) Most arrive as an operation's outcome
/// ([`batch_status`]); a refusal the chrome meets before any operation
/// could carry the value — [`crate::widgets::value_field_ops`]'s typed
/// number that [`crate::props::SlotValue::of`] refuses, the same
/// refusal a drag of that value gets from the session's gesture door —
/// goes onto the frame's notices through this same door, so the two
/// routes say one sentence rather than two spellings of it.
///
/// [`Retold::Again`] by either route: a refusal is the answer to an act
/// that did nothing, and the same act says it again. So a refusal that
/// arrives as a NOTICE stays under a batch refusal in the same frame
/// ([`frame_status`]'s rank 1), as a second refusal of one frame does
/// under [`Refusal::preferred`].
///
/// `by` says the nodes it names: the document it was raised in, so
/// each is a mention a reader can follow there, or [`Speaker::TAG`]
/// where no document on screen is the refusal's ([`refusal_speaker`]).
pub fn refusal_message(refusal: &Refusal, by: Speaker<'_>) -> Message {
    Message::new(
        Subject::Document,
        crate::shown_said(refusal, by),
        Retold::Again,
    )
}

/// **[`refusal_message`] for the file a person chose**, which it names:
/// the question on screen may be about another file.
pub fn chosen_file_refused(file: &str, refusal: &Refusal, by: Speaker<'_>) -> Message {
    let opening = Sentence::from(format!("{file} did not open"));
    Message::new(
        Subject::Document,
        Sentence::joined([opening, crate::shown_said(refusal, by)], ": "),
        Retold::Again,
    )
}

/// [`refusal_message`] in no document: for a refusal no document on
/// screen raised (a typed number the dimension cannot carry), whose
/// mentions, if any, link nowhere.
pub fn refusal_message_untargeted(refusal: &Refusal) -> Message {
    // docless-speaker: admitted — `refusal_message_untargeted` and `frame_status_untargeted` for a
    // refusal no document on screen raised; two maintenance notices whose mentions were spoken by
    // the document that raised them; `landed_speaker` with nothing landed, for a value built from
    // no run; and a value spelled in another document than the landed one, whose nodes this
    // document does not hold
    refusal_message(refusal, Speaker::TAG)
}

/// **Who says a batch's refusal** ([`refusal_message`]): `doc`, the
/// document [`batch_refusal`] spoke it again from — unless an op in the
/// batch replaced the document, whose ids say nothing about the
/// refusal's, and then no document.
pub fn refusal_speaker<'d>(ops: &[SessionOp], doc: &'d Doc<ProfileProgram>) -> Speaker<'d> {
    if ops.iter().any(SessionOp::replaces_the_document) {
        // docless-speaker: admitted — `refusal_message_untargeted` and `frame_status_untargeted`
        // for a refusal no document on screen raised; two maintenance notices whose mentions were
        // spoken by the document that raised them; `landed_speaker` with nothing landed, for a
        // value built from no run; and a value spelled in another document than the landed one,
        // whose nodes this document does not hold
        Speaker::TAG
    } else {
        Speaker::of(doc)
    }
}

/// **The status line after a whole FRAME**: what the open tool said
/// about the frame's picks, composed with what the batch of operations
/// did.
///
/// # Why this composition has to exist
///
/// A tool notice and a batch verdict are produced by the SAME frame,
/// from the SAME ops, and they disagree by construction. A pick the
/// blend tool declines is still a `Select` that the session performs
/// cleanly — so [`batch_status`] sees an acting op and no refusal,
/// answers [`RankedVerdict::Clear`], and wipes the notice that was
/// written a few lines earlier. The user's mis-aimed click moved the
/// selection to another body and the sentence explaining why it did
/// not join the blend was on screen for zero frames.
///
/// Every other notice path survived only because nothing else in its
/// frame acted: a survival drop happens on a document change the user
/// did not click for. That is luck, not a rule, so the rule is here.
///
/// # The ranking
///
/// 1. A **refusal** wins, and beside it ride only the notices nothing
///    will say again: after the refusal, joined with
///    [`NOTICE_SEPARATOR`] in the order they happened, come the
///    frame's notices whose [`Message::retold`] is [`Retold::Never`],
///    and every other notice is dropped.
/// 2. Else **every notice the frame produced**, in the order they
///    happened, joined with [`NOTICE_SEPARATOR`] — the same boundary
///    the preferences path writes between its own startup notices
///    ([`startup_notices`]). Not the last one: assigning
///    `status` from each in turn keeps the last and loses the rest,
///    which is the same keep-last defect [`batch_status`] exists to
///    stop for refusals. Not the first one either — a frame CAN drop
///    two picks (a seated tool has two seats), and both drops are news.
/// 3. Else the batch's own verdict — [`RankedVerdict::Clear`] for a
///    clean acting batch, [`RankedVerdict::Keep`] otherwise.
///
/// Joining is a SEPARATOR, not a composed sentence: each notice is
/// still its own typed value's own rendering, which is what the error
/// micro-decision asks. Nothing here writes prose about someone else's
/// failure.
///
/// # What rides beside a refusal: news nothing will say again
///
/// Two sentences about different things are worse than one about the
/// louder, so rank 1 drops what it can afford to — and what it can
/// afford to drop is exactly the news the reader will meet again.
/// **The rule: a notice rides beside a refusal when dropping it means
/// nothing will ever say it** ([`Retold`] says what counts as saying
/// it again: a surface that keeps carrying the news in words, or the
/// reader's own repeat of the act that raised it — and never a
/// symptom). Whether the state it reports could be had back is not the
/// test: an undo that would return it helps only a reader who knows to
/// undo, and that knowledge is the sentence being dropped.
///
/// It is a property of the MESSAGE, answered where the message is made
/// ([`Message::new`] has no default), not of the pair: the ranking
/// reads it without asking what refused. **Which kinds ride is not
/// listed here**, on purpose: each door that makes a notice answers
/// for its own arms and gives its reasons there — [`Withdrawal::notice`],
/// [`maintenance_notices`], [`tool_notice`], [`refusal_message`], and
/// every typed refusal door with its own one-line reason. A census here
/// would be a second copy that nothing checks against the first.
///
/// **The refusal comes first** although the notices beside it can
/// matter more. The join is reading order, not a second ranking — both
/// are on the line — and the refusal is the answer to the act the user
/// just made, which is what they are reading the line for; what else
/// the frame did follows it.
///
/// # The join is invertible, and that is the whole rule
///
/// `line.split(NOTICE_SEPARATOR)` returns exactly the texts that went
/// in, in order. A reader scanning for the boundary finds `n - 1` of
/// them in a line carrying `n` notices and no more, because
/// [`Message::new`] takes [`NOTICE_MARK`] out of every text that
/// reaches it.
///
/// **The rule lives on the type, in two halves.** "No notice contains
/// the separator" is a claim about strings, and no signature carries
/// it: a joiner cannot check what it was given without either
/// refusing a value the user caused or lying about it. What the crate
/// CAN do is make the claim true where every notice is built and
/// leave exactly one place able to write the mark — [`Message::new`]
/// takes it out, [`Message::joined`] puts it in, and `joined` takes
/// [`Message`]s rather than strings, so the only way to a boundary
/// mark is to have had two notices. Both halves are private-field
/// consequences, so this function asserts nothing and a second joiner
/// written tomorrow inherits the guarantee instead of re-deriving
/// it.
///
/// **Why not the alternatives.** Escaping at the join reads the same
/// only until it fires, and then it shows the reader a sentence its
/// author did not write, on a line whose whole job is to report
/// accurately. Making the line stop being one string — several
/// labels, one per notice — is the better answer and is not this
/// function's to give: it needs a value that carries several
/// subjects, and
/// `work/chrome/one-line-one-subject-loses-a-mixed-frames-expiry.md`
/// owns that fork. Until then the line is one string, and one string
/// needs a mark.
///
/// `refusal` comes with what it is about, which the op that raised it
/// decides ([`refusal_subject`]). `by` says it ([`refusal_speaker`]), so
/// a node it names is a link in the document on screen.
pub fn frame_status(
    notices: &[Message],
    ops: &[SessionOp],
    refusal: Option<(&Refusal, Subject)>,
    by: Speaker<'_>,
) -> RankedVerdict {
    match batch_status(ops, refusal, by) {
        RankedVerdict::Show(refused) => {
            let line: Vec<Message> = core::iter::once(refused)
                .chain(
                    notices
                        .iter()
                        .filter(|notice| notice.retold() == Retold::Never)
                        .cloned(),
                )
                .collect();
            RankedVerdict::Show(Message::joined(joined_subject(&line), &line))
        }
        verdict @ (RankedVerdict::Keep | RankedVerdict::Clear) => {
            if notices.is_empty() {
                verdict
            } else {
                RankedVerdict::Show(Message::joined(joined_subject(notices), notices))
            }
        }
    }
}

/// [`frame_status`] with the refusal said in no document: for a frame
/// whose refusal no document on screen raised, whose mentions, if any,
/// link nowhere. It is about the document ([`Subject::Document`]).
pub fn frame_status_untargeted(
    notices: &[Message],
    ops: &[SessionOp],
    refusal: Option<&Refusal>,
) -> RankedVerdict {
    let refusal = refusal.map(|refusal| (refusal, Subject::Document));
    // docless-speaker: admitted — `refusal_message_untargeted` and `frame_status_untargeted` for a
    // refusal no document on screen raised; two maintenance notices whose mentions were spoken by
    // the document that raised them; `landed_speaker` with nothing landed, for a value built from
    // no run; and a value spelled in another document than the landed one, whose nodes this
    // document does not hold
    frame_status(notices, ops, refusal, Speaker::TAG)
}

/// **What a joined rank-2 line is about**: the subject the frame's
/// notices SHARE, or [`Subject::Document`] when they do not.
///
/// One line holds one message, so joining several notices produces one
/// sentence that has to name one subject. When they agree there is
/// nothing to decide. When they do not, no single recurring event can
/// retire a sentence that is about several things at once — expiring
/// the whole line on a cursor move because one of its three clauses was
/// about the cursor would delete the other two — so the answer is the
/// subject whose retiring event is the broad one the line already has:
/// an act the document accepted, which sweeps everything
/// ([`Subject::Document`]).
///
/// **The notices no longer agree, and the fallback is live.** They
/// once did — a tool's declined pick, a tool's survival drop, a
/// supersession and a dropped hide are all provoked by the frame's own
/// document transition, so `Document` was the only subject on the
/// list. The sweep that routed every writer through the ranking put
/// four more on it: [`Subject::Camera`] ([`fold_status`]'s refused
/// fold, delivered at [`crate::pane::viewport::land`]),
/// [`Subject::Cursor`] (`idpass::IdNews`'s notices: a disagreement, an
/// id said beside a refused ray, or a readback that answered nothing),
/// [`Subject::Display`] (the pick index's
/// refused click and the δ field's two doors, through
/// [`PICK_INDEX_SEAM`] and [`SCENE_SEAM`]) and [`Subject::Preferences`]
/// ([`store_refusal`]).
///
/// So a frame that produces two of them reaches this arm today — a
/// create-pane refusal and a camera fold refusal are one drag apart —
/// and the consequence is a defect rather than a curiosity: the joined
/// line is about `Document`, which has no [`StatusUpdate::Expire`]
/// issuer ([`SUBJECTS_WITH_AN_EXPIRY_ISSUER`]), so the camera event
/// that would have retired the camera half no longer can. That is
/// `work/chrome/one-line-one-subject-loses-a-mixed-frames-expiry.md`,
/// which owns the fork; this function is the rule it is a consequence
/// of, and the rule is unchanged.
fn joined_subject(notices: &[Message]) -> Subject {
    let mut subjects = notices.iter().map(|notice| notice.subject());
    match subjects.next() {
        Some(first) if subjects.all(|subject| subject == first) => first,
        _ => Subject::Document,
    }
}

/// **The mark that means "a new notice starts here"** — the one
/// character a [`Message`]'s text may not carry, which
/// [`Message::new`] is what makes true.
///
/// A bullet and not punctuation, deliberately. The marks a notice's
/// own sentence uses are punctuation — a semicolon between the items
/// of a list it carries, an em-dash between a preamble and what it
/// introduces — and a boundary between two separate pieces of news
/// has to be legible as something other than more of the same
/// sentence. Any in-band mark is a claim about the text it sits in;
/// this is the claim the crate can actually hold, because no notice
/// writes prose with a bullet in it and the door makes that true
/// rather than hoping for it.
pub const NOTICE_MARK: char = '\u{2022}';

/// **What [`frame_status`] puts between two of a frame's notices**,
/// and [`startup_notices`] between two of the preferences file's.
///
/// Built from [`NOTICE_MARK`], so the joined line splits back into
/// exactly the notices it was made from: there are `n - 1` of these
/// in a line carrying `n` notices, never more, whatever any notice's
/// own text says.
///
/// It was [`LIST_SEPARATOR`] until this rule existed, and the two
/// being one spelling is what made the line ambiguous at two notices
/// — a [`Withdrawal`] joins its own causes with the same string, and
/// a preferences notice writes one inside a single sentence,
/// so a reader met a separator that might be a boundary or might be
/// the notice talking. The inner level is answered by its element
/// type rather than by a second mark
/// ([`crate::display::AdmissionFault`]).
pub const NOTICE_SEPARATOR: &str = " \u{2022} ";

/// **What ONE notice puts between the items of a list of its own** —
/// a [`Withdrawal`]'s causes, which are the items its counted preamble
/// introduces. The preferences path's startup notices were joined with
/// this and are not such a list: they are several notices and take the
/// boundary mark ([`startup_notices`]).
///
/// A level in from [`NOTICE_SEPARATOR`], and spelled differently for
/// that reason: the two levels are two questions, and one spelling
/// could not answer both. A notice's text may carry this mark freely,
/// which is exactly why the boundary between notices is not it.
pub const LIST_SEPARATOR: &str = "; ";

/// **What an accepted edit WITHDREW from the display state**, as a
/// notice for [`frame_status`]'s rank 2.
///
/// # One value, not a function per kind
///
/// A supersession, a dropped hide and a killed gesture are the same
/// class of fact — display state an accepted edit took away, each
/// carrying the [`crate::display::AdmissionFault`] the prune withdrew it on — and the
/// first two were free functions composing prose that differed in four
/// format literals.
/// They are a typed value with a `Display` here, which is the shape
/// the crate's other notices already have ([`crate::tools::ToolNotice`],
/// [`crate::prefs::Notice`]) and the shape [`crate::nodes::RowStatus`] is the model for:
/// the payload stays separate from its rendering, and the count-and-join
/// scaffolding is written once.
///
/// `None` for an empty withdrawal set, which is the `None` decision
/// held in one place rather than at each caller.
///
/// # Why the line and not a badge
///
/// It is NEWS by this module's test. It HAPPENED on the frame that
/// carries it, provoked by the act the user just took — the mate that
/// landed on their probed instance, the delete that took it, the redo
/// that stepped forward over the mate again.
///
/// Its subject is [`Subject::Document`], so what retires it is
/// [`RankedVerdict::Clear`] — and [`acts`] makes that the next thing
/// the user DOES other than hovering, which is narrower than "the next
/// act the document accepts". Three legs, each with a row:
///
/// - **A hover leaves it standing.** [`batch_status`] answers
///   [`RankedVerdict::Keep`] for a batch of nothing but
///   [`SessionOp::Hover`], so the pointer drifting over the viewport
///   does not take the sentence
///   (`a_hover_only_batch_leaves_the_status_line_alone`).
/// - **Navigation leaves it standing.** A camera fold is not a
///   [`SessionOp`] at all — [`crate::camera::CameraOp`] is its own
///   vocabulary — so it never reaches [`batch_status`], and the
///   retirement it does issue names [`Subject::Camera`] and passes a
///   `Document` message by (`a_clean_fold_keeps_a_message_it_did_not_write`,
///   and `landing_a_clean_fold_does_not_clear_a_message_it_did_not_write`
///   on the live path).
/// - **The next non-hover operation takes the line off it**, whatever
///   that operation's own verdict is: [`RankedVerdict::Clear`] where the
///   document accepted it, the refusal's own sentence where it did not
///   (`a_supersession_survives_the_accepted_edit_that_caused_it`,
///   `an_acting_frame_sweeps_the_line_a_seam_refusal_would_have_been_on`).
///
/// **That is the lifetime this fact should have, and it is TIGHTER
/// than the per-subject alternative a reader reaches for.** A
/// supersession reports something COMPLETED — an accepted edit
/// discarded a committed hand placement — so it cannot become false
/// with age, only stale, and the question is never whether it is still
/// true but whether the reader has moved on. The earliest honest
/// evidence of that is the user doing something that is not moving the
/// pointer, and that is exactly what `Clear` reads.
///
/// Making the subject the withdrawn INSTANCE instead, retired by that
/// instance's own next event, runs the wrong way: a sentence about
/// instance A would survive a selection of B, a hide of C and an edit
/// elsewhere, so the news would live longest exactly where the reader
/// has visibly left it. It would also INTRODUCE the one failure this
/// lifetime does not have — the line contradicting the picture while
/// the user re-places A by hand — because re-placing A is a non-hover
/// operation and `Clear` has already taken the sentence, where a
/// per-instance rule would have to get "A's own event" right to do the
/// same.
///
/// Retiring on the frame boundary instead is tighter still and is not
/// available: a sentence that lives one frame at sixty frames a second
/// is one nobody reads, so the frame is not a subject a reader can use
/// — which is why the fact being true of nothing after its own frame
/// does not make the frame its subject.
///
/// It reaches the line through the frame's NOTICES rather than by
/// assignment, for the reason [`frame_status`] states: the transition
/// that withdraws is an edit the document accepted, so the same
/// frame's batch verdict is [`RankedVerdict::Clear`].
///
/// **A refusal in the same frame does not hide it.** Nothing else will
/// ever say what the edit took or why — the picture shows only what is
/// left — so it is [`Retold::Never`] and rides beside the refusal,
/// which is rank 1's rule for exactly this. The two cannot come from
/// one operation (a refused op returns before the prune that fills the
/// report), but they come from one frame whenever a panel's edit lands
/// and a gesture op behind it refuses.
///
/// # The cause is the fault's own sentence
///
/// **Nothing here composes prose about why a placement or a hide
/// went.** Each entry carries the [`crate::display::AdmissionFault`] the prune
/// discarded on, and this renders it through its own `Display` — the rule the
/// rest of the crate follows. So the commonest arm names the space and
/// why it is no longer shown (`NotShown`: *every body in it is read by
/// an operation*), and a deleted node says the document does not hold
/// it — which is the delete arm's whole point, since the id alone names
/// something the graph no longer draws without saying that is why.
///
/// The frame around the faults counts where there is anything to count,
/// and never names: every [`crate::display::AdmissionFault`] names its own SUBJECT, so
/// naming the id again in the preamble would say it twice. It does not
/// promise a vocabulary for that subject: each arm says it as the
/// spoken node or the spoken space does, its kind included
/// (`InstantiatePart N`, `Place N`, `node N` for an id the document does
/// not hold, `the space of Extrude N`), which is that enum's own rule and
/// the only honest wording there.
///
/// [`crate::display::DisplayFault`]'s own arms name no id at all — they are about a
/// gesture or a frame rather than a node — and a `Withdrawn` cannot
/// carry one: the admission tests answer [`crate::display::AdmissionFault`] and
/// `Withdrawn::cause` is typed as what they answer. That used to be a
/// property of two functions' error sets with nothing in a type
/// saying so.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Withdrawal<'a> {
    /// Which of the three this is.
    pub kind: WithdrawalKind,
    /// What went. **Never empty** — the constructors are the only
    /// door and each answers `None` for an empty set, so the
    /// rendering below never has to word "nothing was withdrawn".
    withdrawn: &'a [Withdrawn],
}

vocabulary! {
    /// Which display state an accepted edit took away.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum WithdrawalKind {
        /// **A SUBSTITUTION.** The user's hand placement answered "where
        /// does this part go", and the document answers it differently —
        /// its copies placed into another space, the space's bodies
        /// copied on, the space gone — so the probe steps aside and the
        /// picture keeps the part.
        ///
        /// [`crate::display::PruneReport::superseded`] names, by the
        /// node whose gesture committed each, the pictures whose COMMITTED
        /// free-move frame a prune discarded — the G3 supersession,
        /// reported by the session rather than inferred. A frame is asked
        /// of the document alone, so it arrives on
        /// [`crate::session::OpOutcome::withdrawn`] with the edit;
        /// [`crate::display::DisplayState::prune`] is where it happens
        /// ([`crate::display::DisplayState::prune_structural`] for a value
        /// gesture's scratch), and [`crate::display::frame_check`] is the
        /// condition. A killed
        /// in-flight gesture is NOT in that list, so
        /// it is not this channel's to report; the next gesture op refuses
        /// typed instead.
        ///
        /// What it leaves behind is the space's bodies drawn where the
        /// document puts them, which the picture already says; a badge would keep
        /// saying it about a document the user has moved on from, and
        /// nobody consults a toolbar to learn where a part ended up.
        Superseded,
        /// **Not superseded by anything.** The user asked for a body or a
        /// space not to be DRAWN, and the document did not answer that
        /// question differently — it made the question unaskable: what was
        /// hidden is gone, and nothing reappears. Nothing takes the hide's
        /// place. The fault renders itself, unaltered, and what the chrome
        /// adds is the chrome's own subject — that the hide went with what
        /// it was on.
        DroppedHide,
        /// **A HIDE's mirror.** The user asked for a body the picture
        /// left out to be drawn, and the document made the question
        /// unaskable: what was shown is gone. Worded apart from a dropped
        /// hide because it is the other news — a body brought out, not
        /// one put away.
        DroppedShow,
        /// **Neither of the above, and the only one the user's hand was
        /// on.** A drag was in flight and the document stopped admitting
        /// the body under it, so the gesture ended where it stood.
        ///
        /// Nothing substituted for it: the placement it would have landed
        /// was never asked of the document, so this is not a
        /// supersession — and no hide was involved, so it is not that
        /// either. What it leaves behind is the body drawn where the
        /// document puts it, and a hand that was steering something a
        /// moment ago.
        ///
        /// **Exactly one, never a set.** A session holds one free-move
        /// gesture, so this kind has no plural to word — which is why the
        /// rendering below counts the other two and not this one, and why
        /// this kind's producer takes an `Option` rather than a slice.
        KilledGesture,
    }

    /// Every kind of withdrawal, in the order [`Withdrawal::all`]
    /// produces them — the roster
    /// `every_withdrawal_kind_has_a_producer` holds that fan-out
    /// against, so a kind cannot join this enum without a report field
    /// that reaches it. That row is its only reader: the chrome words
    /// each kind through this type's `Display` and never scans the
    /// list.
    pub const ALL;
}

impl<'a> Withdrawal<'a> {
    /// **Every withdrawal a prune reported**, in the report's own
    /// field order — the ONE door from a [`PruneReport`] to the
    /// sentences the chrome shows, and the only one outside this
    /// module.
    ///
    /// **Destructured rather than field-read**, so a fourth kind of
    /// withdrawal is E0027 *here*, at the call that words it. That is
    /// the site the omission actually happens at: the copy onto
    /// [`crate::session::OpOutcome`] was already exhaustive and the
    /// fan-out was not, so a fourth field reached the chrome's channel
    /// and was never worded — twice, once per kind added.
    ///
    /// The three producers below are PRIVATE for the same reason. A
    /// caller that could reach one could fan out by hand again, which
    /// is a list of kinds nothing holds to the report's; a caller that
    /// can only reach this one gets the report's list or a compile
    /// error. The reverse direction — a [`WithdrawalKind`] with no
    /// report field behind it — is held by
    /// `every_withdrawal_kind_has_a_producer` against
    /// [`WithdrawalKind::ALL`].
    ///
    /// Empty kinds are absent rather than silent entries, which is
    /// [`Withdrawal::of`]'s decision and not this one's: a frame that
    /// withdrew nothing yields nothing to say.
    pub fn all(report: &'a PruneReport) -> impl Iterator<Item = Self> {
        let PruneReport {
            superseded,
            dropped_hides,
            dropped_shows,
            killed_gesture,
        } = report;
        [
            Self::superseded(superseded),
            Self::dropped_hide(dropped_hides),
            Self::of(WithdrawalKind::DroppedShow, dropped_shows),
            Self::killed_gesture(killed_gesture.as_ref()),
        ]
        .into_iter()
        .flatten()
    }

    /// The frame's supersessions, or `None` when it superseded nothing.
    fn superseded(withdrawn: &'a [Withdrawn]) -> Option<Self> {
        Self::of(WithdrawalKind::Superseded, withdrawn)
    }

    /// The frame's dropped hides, or `None` when it dropped none.
    fn dropped_hide(withdrawn: &'a [Withdrawn]) -> Option<Self> {
        Self::of(WithdrawalKind::DroppedHide, withdrawn)
    }

    /// The gesture the frame killed, or `None` when it killed none.
    ///
    /// **An `Option`, not a slice**, because there is at most one
    /// gesture to kill ([`WithdrawalKind::KilledGesture`]). It becomes
    /// the one-element slice the rendering shares with the other two
    /// kinds, so the cause is rendered by its own `Display` here
    /// exactly as it is there.
    fn killed_gesture(killed: Option<&'a Withdrawn>) -> Option<Self> {
        Self::of(
            WithdrawalKind::KilledGesture,
            killed.map_or(&[][..], core::slice::from_ref),
        )
    }

    /// The `None` decision, in one place: an empty set is silence.
    fn of(kind: WithdrawalKind, withdrawn: &'a [Withdrawn]) -> Option<Self> {
        (!withdrawn.is_empty()).then_some(Self { kind, withdrawn })
    }

    /// This withdrawal as a notice for [`frame_status`]'s rank 2.
    ///
    /// **Every kind answers [`Retold`] for itself.** All three are
    /// [`Retold::Never`] today, each over its own symptom — the part
    /// drawn at its mated pose; the geometry drawn again, or the
    /// instance gone; the part no longer following the hand, and a
    /// later drag refused as having none in flight. None of
    /// those says that an edit took the placement, the hide or the drag,
    /// or which fault took it; only this sentence does.
    pub fn notice(&self) -> Message {
        let retold = match self.kind {
            WithdrawalKind::Superseded => Retold::Never,
            WithdrawalKind::DroppedHide | WithdrawalKind::DroppedShow => Retold::Never,
            WithdrawalKind::KilledGesture => Retold::Never,
        };
        Message::new(Subject::Document, self.to_string(), retold)
    }
}

/// **Every notice one operation's outcome carries**, for
/// [`frame_status`]'s rank 2 — the ONE door from an [`OpOutcome`] to
/// the frame's notices, and the call `app` makes per operation.
///
/// Three kinds of news, each provoked by the act the user just took and
/// true of the document it left: what the transition WITHDREW
/// from the display state ([`Withdrawal::all`]), then what the
/// committed edits did that the user did not ask for by name
/// ([`maintenance_notices`]), then what of the document's saved layout
/// an open or a save did not carry ([`layout_notices`]). They are notices rather than a verdict for [`Withdrawal`]'s
/// reason: the act that produced them was accepted, so the same
/// frame's batch verdict is [`RankedVerdict::Clear`], which they
/// outrank. What takes them off the line is the next frame whose batch
/// holds any operation [`acts`] counts — [`batch_status`] answers it
/// with [`RankedVerdict::Clear`] when nothing refused and with the
/// refusal otherwise; a hover-only batch keeps them.
///
/// **Destructured rather than field-read**, so a field added to
/// [`OpOutcome`] is E0027 here and its author decides whether the
/// line says it. The five this does not word are not news the line
/// owes: `committed` and `previewed` are the act itself, `minted` and
/// `made` are ids a form reads back, and `refusal` is ranked by [`frame_status`]
/// on its own, ahead of these.
pub fn outcome_notices(outcome: &OpOutcome) -> impl Iterator<Item = Message> + '_ {
    let OpOutcome {
        committed: _,
        previewed: _,
        minted: _,
        made: _,
        selects: _,
        refusal: _,
        withdrawn,
        maintenance,
        saved,
        layout,
        history,
        unnamed,
    } = outcome;
    Withdrawal::all(withdrawn)
        .map(|withdrawal| withdrawal.notice())
        .chain(maintenance_notices(maintenance))
        .chain(
            (saved.iter())
                .map(|saved| Message::new(Subject::Document, saved.to_string(), Retold::Never)),
        )
        .chain(layout_notices(layout))
        .chain(history.iter().map(|notice| {
            // Retold at every action the folder refuses, but the open's
            // is said once.
            Message::new(Subject::Document, notice.to_string(), Retold::Never)
        }))
        .chain(
            unnamed
                .iter()
                .map(|unnamed| Message::new(Subject::Document, unnamed.to_string(), Retold::Never)),
        )
}

/// **What of a document's saved layout an open or a save did not
/// carry, as notices** ([`OpOutcome::layout`]): one per frame an open
/// dropped, one per key or frame it skipped, and one for a layout not
/// read or not written, each in its own sentence
/// ([`crate::display::Unrestored`], [`crate::layout::Skipped`],
/// [`crate::layout::LayoutFault`]). One notice each rather than a
/// joined list, because a space is said by the name the saving
/// document gave it, which may hold any mark.
///
/// [`Retold::Never`]: the picture shows a space at the identity and
/// says nothing of a frame that was saved for it.
pub fn layout_notices(report: &LayoutReport) -> impl Iterator<Item = Message> + '_ {
    let LayoutReport {
        dropped,
        skipped,
        fault,
    } = report;
    let said =
        |text: String| Message::new(Subject::Document, format!("layout: {text}"), Retold::Never);
    dropped
        .iter()
        .map(move |entry| said(entry.to_string()))
        .chain(skipped.iter().map(move |entry| said(entry.to_string())))
        .chain(fault.iter().map(move |fault| said(fault.to_string())))
}

/// **One edit's maintenance rows as notices**: each row
/// [`maintenance_notice`] words, in the rows' own order, then one
/// notice per placement whose values the edit dropped
/// ([`Maintenance::values_dropped`]) — an edit that drops four values
/// is one thing to say, not four.
pub fn maintenance_notices(rows: &[Maintenance]) -> impl Iterator<Item = Message> + '_ {
    rows.iter().filter_map(maintenance_notice).chain(
        // Nothing evaluates differently in a way that names it: the
        // copy simply stops reading the values.
        Maintenance::values_dropped(rows).map(|said| {
            Message::new(
                Subject::Document,
                // docless-speaker: admitted — `refusal_message_untargeted` and
                // `frame_status_untargeted` for a refusal no document on screen raised; two
                // maintenance notices whose mentions were spoken by the document that raised
                // them; `landed_speaker` with nothing landed, for a value built from no run;
                // and a value spelled in another document than the landed one, whose nodes this
                // document does not hold
                pncad::document::Said(&said, pncad::document::Speaker::TAG).sentence(),
                Retold::Never,
            )
        }),
    )
}

/// **What a landing's prune withdrew, as notices** — the same notices
/// [`outcome_notices`] words an operation's [`OpOutcome::withdrawn`]
/// into ([`crate::session::DocSession::take_landed_withdrawals`]).
pub fn withdrawal_notices(
    report: &crate::display::PruneReport,
) -> impl Iterator<Item = Message> + '_ {
    Withdrawal::all(report).map(|withdrawal| withdrawal.notice())
}

/// **One maintenance row as a notice**, or `None` for a row the line
/// does not carry.
///
/// **The row's own sentence, unaltered.** Each arm of [`Maintenance`]
/// words itself (`Display for Maintenance`), naming the carrier and
/// what the edit removed or rewrote; nothing here composes prose about
/// it, for the rule [`Withdrawal`]'s causes follow. One notice per row
/// rather than one per kind joined with [`LIST_SEPARATOR`], because a
/// strand's own sentence writes that mark and a flat join of such
/// sentences could not be split back into its rows; the boundary mark
/// between notices is the one no sentence can carry ([`Message::new`]).
///
/// **Every arm DM7 makes the door report is worded**: a stranded
/// payload name and a stranded appearance key.
///
/// **A dropped value is not worded alone**: a mate drops one row per
/// freedom it fixes, and [`maintenance_notices`] says them once per
/// placement.
///
/// **Each worded arm answers [`Retold`] for itself**, and each
/// answers [`Retold::Never`]: none can show a retelling.
///
/// - A stranded appearance key's `AppearanceLoss` is evaluation's
///   report to the API, and nothing in this viewer draws it.
/// - A stranded payload or selected name is retold only where its
///   CARRIER fails on it, and this door cannot know that it will. Any carrier poisoned
///   by an upstream failure has a row that names the ancestor, not the
///   strand; and the carrier's
///   kind and its evaluation are not in the row. Where the retelling
///   cannot be shown, the answer is `Never` ([`Retold`]'s burden).
fn maintenance_notice(row: &Maintenance) -> Option<Message> {
    let retold = match row {
        Maintenance::Strand { .. } | Maintenance::StrandedSelection { .. } => Retold::Never,
        // The reading node's own row refuses `UnresolvedRead` at the
        // next evaluation, before any poison from upstream, naming the
        // operand.
        Maintenance::StrandedRead { .. }
        | Maintenance::StrandedAxis { .. }
        | Maintenance::StrandedStrut { .. } => Retold::Again,
        // The reader's own row refuses `SpaceMismatch` at the next
        // evaluation, naming both spaces.
        Maintenance::StrandedSpace { .. } => Retold::Again,
        // The product's gather refuses `ProductOutsideWorld` at the next
        // landing, naming the read.
        Maintenance::ProductOutsideWorld { .. } => Retold::Again,
        Maintenance::StrandedAppearance { .. } => Retold::Never,
        // Said once per placement, with the edit's other dropped
        // values ([`maintenance_notices`]).
        Maintenance::ValueDropped { .. } => return None,
        // The copy stands where it stood; the value it reads there is
        // new, which nothing else says.
        Maintenance::ValueRemeasured { .. } => Retold::Never,
        // An anonymous variable's removal is what rewriting or deleting
        // the slot it was written at means, and a typed value retires
        // one on almost every edit: one that carried no tolerance took
        // nothing the person sees with it, and rides
        // `OpOutcome::maintenance` for a reader of the API
        // (`Maintenance::is_silent_retirement`). One that carried a
        // tolerance took an analysis axis, which nothing else says.
        Maintenance::AnonymousVarRemoved { .. } if row.is_silent_retirement() => return None,
        Maintenance::AnonymousVarRemoved { .. } => Retold::Never,
        // A yield that went with its variable strands its readers
        // outside the binder, which say so where they read it.
        Maintenance::YieldRemoved { .. } => Retold::Never,
        // The variables a dropped bound read stand; nothing reads them
        // there to say so again.
        Maintenance::BoundDropped { .. } => Retold::Never,
    };
    // The sentence itself, its mentions kept: the line draws each node
    // by its name with its tag on hover (G4), never the kernel's
    // spelling.
    Some(Message::new(
        Subject::Document,
        // docless-speaker: admitted — `refusal_message_untargeted` and `frame_status_untargeted`
        // for a refusal no document on screen raised; two maintenance notices whose mentions were
        // spoken by the document that raised them; `landed_speaker` with nothing landed, for a
        // value built from no run; and a value spelled in another document than the landed one,
        // whose nodes this document does not hold
        pncad::document::Said(row, pncad::document::Speaker::TAG).sentence(),
        retold,
    ))
}

/// **Destructured rather than field-read**, so a field added to
/// [`Withdrawal`] is E0027 here rather than joining a value whose
/// whole job is to word itself and going unworded.
impl core::fmt::Display for Withdrawal<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let &Self {
            kind: which,
            withdrawn,
        } = self;
        // The two kinds that are over a SET word themselves by
        // counting it. The third is over the one gesture that can be
        // in flight, so it has no plural and is NOT given one: a
        // `many` string its own constructor cannot reach is prose
        // nothing can ever print.
        let (kind, one, many) = match which {
            WithdrawalKind::Superseded => (
                "free move",
                "a committed placement was discarded",
                Some("committed placements were discarded"),
            ),
            WithdrawalKind::DroppedHide => (
                "hide",
                "a hide was dropped with what it was on",
                Some("hides were dropped with what they were on"),
            ),
            WithdrawalKind::DroppedShow => (
                "show",
                "a show was dropped with what it was on",
                Some("shows were dropped with what they were on"),
            ),
            WithdrawalKind::KilledGesture => ("free move", "the drag in flight was ended", None),
        };
        let count = withdrawn.len();
        match many.filter(|_| count > 1) {
            Some(many) => write!(f, "{kind}: {count} {many} — ")?,
            None => write!(f, "{kind}: {one} — ")?,
        }
        // Each cause rendered by its own `Display`, in the order the
        // prune found them, joined with [`LIST_SEPARATOR`] rather than
        // composed into a sentence, for the reason [`frame_status`]
        // joins notices: a list of several typed values must not
        // become one written claim about them.
        //
        // This is the WITHIN-a-notice level, so it takes the
        // within-a-notice mark. The whole rendering is one notice and
        // [`frame_status`] puts [`NOTICE_SEPARATOR`] around it, so
        // these marks cannot be read as boundaries between notices.
        //
        // The join is flat, so a cause whose own text contains
        // [`LIST_SEPARATOR`] would nest inside it and a reader could
        // not see where one cause ends. What keeps that from being a
        // hope about wording is the element type: this joins
        // [`crate::display::AdmissionFault`]s, whose sentences are the whole
        // population the claim ranges over and which cannot gain one
        // without an arm in its `Display`. A
        // [`crate::display::DisplayFault`] carrying the kernel's findings
        // is outside that enum, so this join cannot reach it.
        for (position, entry) in withdrawn.iter().enumerate() {
            if position > 0 {
                f.write_str(LIST_SEPARATOR)?;
            }
            write!(f, "{}", entry.cause)?;
        }
        Ok(())
    }
}

/// **The status line after a camera fold.**
///
/// A refusal is news: the user asked the camera for something it
/// would not do, and no other channel says so. A CLEAN fold is not
/// news at all — the camera arriving where it was sent is the
/// unremarkable case, and it is the case on every frame of a drag and
/// on the re-frame an opened document books for itself.
///
/// So the clean arm says nothing, and [`StatusUpdate::Expire`] is how
/// it says nothing. It cannot clear — [`StatusUpdate`] has no spelling
/// for [`RankedVerdict::Clear`], by design: clearing belongs to
/// [`batch_status`], where an action the document ACCEPTED
/// is what makes the last complaint stale; a camera move is not one,
/// and a fold that cleared would be deciding the fate of sentences
/// written by writers it knows nothing about — on the frame a document
/// lands, the ones that landing itself produced.
///
/// **What the clean arm DOES decide is the fate of the camera's own
/// last sentence**, and that is the whole of [`Subject`]'s rule: the
/// refusal this function wrote on an earlier frame is the answer to a
/// move the user has since asked again about, so the next camera event
/// retires it whatever that event says. Without it a refused dolly sat
/// on the line for as long as the user orbited, because orbiting acts
/// on nothing and nothing else ever swept it.
///
/// The refusal renders the operation alongside the error because a
/// camera refusal is about a MOVE: the error alone names the condition
/// without the thing that provoked it.
pub fn fold_status(folded: &Folded) -> StatusUpdate {
    match &folded.refused {
        // The same move says it again.
        Some((op, error)) => StatusUpdate::Show(Message::new(
            Subject::Camera,
            format!("camera: {error} (from {op})"),
            Retold::Again,
        )),
        None => StatusUpdate::Expire(Subject::Camera),
    }
}

/// **The status line after this frame's cursor step.**
///
/// A message about what lies under the cursor is stale exactly when
/// the outstanding pick question is, and
/// [`crate::idpass::IdQueryLog::step`] already
/// makes that judgement for the id pass: it asks again when the cursor
/// moved OR when the picture changed under a still cursor, and voids
/// the outstanding question when the pointer leaves the pane. Both are
/// events about [`Subject::Cursor`], and neither has anything to say,
/// so both retire what the cursor last said.
///
/// [`IdStep::Hold`] is the one arm that is not an event: the
/// outstanding answer still describes this cursor, so a disagreement
/// reported about it is still about the cursor the user is pointing
/// with.
///
/// This is a policy over a value, not a report: it never SHOWS
/// anything. What the cursor has to say is `idpass::IdNews`'s — a
/// disagreement, an id said beside a refused ray, or a readback that
/// answered nothing — raised where the two picking paths are compared.
pub fn cursor_status(step: IdStep) -> StatusUpdate {
    match step {
        IdStep::Hold => StatusUpdate::Keep,
        IdStep::Ask { .. } | IdStep::Void => StatusUpdate::Expire(Subject::Cursor),
    }
}

/// **How loudly a badge is drawn, and what the colour MEANS.**
///
/// The toolbar's badges are drawn in two colours and the split is a
/// real rule: `weak` for a report a reader need not act on, the
/// theme's `actionable` for a verdict they may. The node rows follow
/// the same rule, stated by [`crate::nodes::RowStatus::tone`]
/// — a poisoned row is [`Tone::Advisory`], deliberately QUIET, so the
/// eye goes to the failed row a reader can do something about. A
/// badge, a row, and a pane message drawn through
/// `widgets::message_toned` each hand over a `Tone` rather than a
/// style, and `app::toned` is where a tone becomes one: `weak` for
/// `Advisory`, the theme's `actionable` for `Actionable`.
///
/// **Meaning is the words', salience is the colour's.** Every badge
/// says its own words, so what a verdict MEANS never depends on the
/// colour being read. Which row is LOUD does, and a theme claiming
/// [`crate::theme::Safety::ColorblindSafe`] keeps it: the actionable
/// colour stays apart from the panel, plain text and weak text under
/// the three dichromacies (`crates/viewer/GUI-DESIGN.md`, Colour (G5)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// A report. The reader may want to know; there is nothing to do
    /// about it.
    Advisory,
    /// A verdict a reader may need to act on.
    Actionable,
}

/// **What a reader can do with a badge beyond reading it.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Affordance {
    /// A label. Its [`Badge::detail`], where it has one, is a tooltip.
    Read,
    /// **A control, not a label** — the argument the checks
    /// badge carries, and the reason this is part of the value rather
    /// than a shape the toolbar picks: the findings were once reachable
    /// only by hovering the badge, which is a poor home for text a
    /// reader needs to keep open while they act on it, because a
    /// tooltip is gone the moment the pointer moves toward the feature
    /// it names. The badge opens a window instead, and the window is
    /// where the sentences live.
    ///
    /// What opening it MEANS is the toolbar's: the draw hands back the
    /// click and the caller decides, so this type never names a window.
    Opens,
}

/// **A read of held state, badged on the toolbar.**
///
/// A badge is a function of state the application HOLDS, so it is
/// recomputed on the frame it is drawn and it ends when that state
/// ends. That is the channel test the module header states, and this
/// type is one half of it as a value; the other half is [`Message`],
/// which reports an outcome.
///
/// Being a read is why a badge survives a mouse drag with nobody
/// arranging it: the status line is swept by the next acting batch,
/// while a badge is redrawn from the same state it was drawn from
/// before.
///
/// # What its [`Subject`] means
///
/// The same thing it means on a [`Message`] — the recurring event
/// whose next occurrence makes this the wrong answer — reached by a
/// different road. Nothing retires a badge, because nothing stores
/// one: the subject names the event that changes the state the badge
/// READS, and the badge goes because the read does. So the field is
/// not consulted by [`deliver`] or by any other retiring machinery, and
/// what it buys is that a seam's two channels answer one question
/// once ([`SeamSubject`]) instead of a badge and a line message about
/// the same seam being free to disagree.
///
/// # What being a value buys
///
/// The family was four members implemented four ways, and the
/// differences were not cosmetic. **Where the `None` decision lives
/// decides whether a row can assert it**: [`product_badge`]'s carve-out
/// for the arms another channel carries was testable because it was a
/// function, while a rule inside a `ui` closure is one no test can
/// reach. Every member is a function here, so every member's silence —
/// and the checks badge's presence — is a row.
///
/// The other three differences go the same way: the [`Tone`] rule is
/// stated by the value instead of picked per site, the affordance is
/// stated instead of implied by which widget a call site reached for,
/// and each label is composed once from the typed value it reads.
///
/// # The prefix is the chrome's own subject
///
/// A badge label opens by naming which badge it is — *at rest*,
/// *checks*, *δ*, *scene*, *pick index*, *projection* — and that is
/// not the chrome writing prose about another value's failure. The
/// failure's own words are the typed value's, rendered through its own
/// `Display` and unaltered; what the chrome adds is which of the
/// badges the reader is looking at, which is a fact about the toolbar
/// and about nothing else.
/// [`product_badge`] adds nothing at all, because
/// [`ProductError`]'s `Display` already opens every arm with
/// "product: ".
/// # The constructors are the only door
///
/// The fields are private. Public fields would have left every call
/// site able to struct-literal a badge with any subject, tone and
/// affordance it liked, which is exactly the "four badges each picked
/// a colour at the call site" state this type exists to end — a rule
/// that can be spelled around is a convention, and the point of
/// making this a value was to stop it being one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Badge {
    subject: Subject,
    said: Sentence,
    tone: Tone,
    detail: Option<String>,
    affordance: Affordance,
}

impl Badge {
    /// What the badge is about, and so what ends it.
    ///
    /// **Read it to ask which event stream a badge belongs to.** It is
    /// what a door answers when it adds a badge and what the rows
    /// assert about the answer; nothing in the draw path consults it,
    /// and it has no production reader today. That is the shape a
    /// subject has on this channel — see the type's own docs — and not
    /// an oversight to be closed by finding one.
    pub fn subject(&self) -> Subject {
        self.subject
    }

    /// The words, carrying their own subject: a sentence, so a node it
    /// names is a link where it is drawn (`app::draw_badge`).
    pub fn said(&self) -> &Sentence {
        &self.said
    }

    /// [`Badge::said`] spelled as text, as the viewer names a node
    /// ([`crate::nodes::said`]).
    pub fn label(&self) -> String {
        crate::nodes::said(&self.said)
    }

    /// Whether a reader may need to act on it.
    pub fn tone(&self) -> Tone {
        self.tone
    }

    /// What hovering says, where there is more than the label.
    pub fn detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }

    /// Whether the badge is a control.
    pub fn affordance(&self) -> Affordance {
        self.affordance
    }

    /// A badge that only reports.
    fn read(subject: Subject, said: impl Into<Sentence>, tone: Tone) -> Self {
        Self {
            subject,
            said: said.into(),
            tone,
            detail: None,
            affordance: Affordance::Read,
        }
    }

    /// This badge with a tooltip.
    fn detailed(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// This badge as a control a reader opens.
    fn opens(mut self) -> Self {
        self.affordance = Affordance::Opens;
        self
    }
}

/// **A seam's subject, read off the type of its refusal.**
///
/// A seam can speak on both channels — the pick index badges the
/// build it is holding a refusal for ([`index_badge`]) and puts a
/// refused CLICK on the line ([`unindexed_refusal`]) — and the crate's
/// rule is that one seam must not speak with two voices. A subject
/// written as a literal at each door is a convention: two doors, two
/// literals, and nothing but a reader to notice when they drift.
///
/// **What this buys, exactly.** A door answers from the type it was
/// handed rather than from what its author thought, so a door and its
/// refusal cannot disagree; and where one seam's refusal arrives as
/// two types, both impls name ONE constant below, so the seam's
/// subject is one edit and the two channels move together. That is
/// what [`tool_news`] buys for its call sites by having one door,
/// done for a seam that needs two.
///
/// **What it does not buy.** It covers a seam's own refusal TYPE, so
/// a door whose input is not one — [`tool_news`]'s panel refusal,
/// [`startup_notices`]' notices — spells its subject at the door. And a shared
/// [`Subject`] is not a shared seam: the scene (which the δ field's
/// doors share, [`SCENE_SEAM`]) and the pick index
/// ([`PICK_INDEX_SEAM`]) are separate seams under
/// [`Subject::Display`], which is the coarser question of what retires
/// a fact.
///
/// Not public: the doors below are the API, and a caller that could
/// read this could also assign a subject without one.
trait SeamSubject {
    /// The event stream whose next event makes this seam's refusal the
    /// wrong answer.
    const SUBJECT: Subject;
}

/// **The pick-index seam's subject**, named by every type its build
/// answers arrive as. One edit here moves both channels; that is
/// the "by construction" the trait's argument rests on, and it is written
/// as a constant because a seam whose two impls each spelled a literal
/// would be back to the convention. A built index's refusal to NAME an
/// edge ([`EdgeNamesRefused`]) is not one of them: its subject is the
/// document's, and its impl says why.
const PICK_INDEX_SEAM: Subject = Subject::Display;

/// **The scene seam's subject**, named by the rebuild's refusal and by
/// the δ field's two doors — the δ on screen and the mesh drawn at it
/// are one seam, and [`delta_not_a_number`] never reaches a
/// [`SceneError`] to be typed by.
const SCENE_SEAM: Subject = Subject::Display;

/// The camera and the viewport it is projected into.
impl SeamSubject for CameraError {
    const SUBJECT: Subject = Subject::Camera;
}

/// The picture drawn from the document — the build that lands next is
/// what ends it.
impl SeamSubject for SceneError {
    const SUBJECT: Subject = SCENE_SEAM;
}

/// The pick index seam, on the badge channel.
impl SeamSubject for PickIndexError {
    const SUBJECT: Subject = PICK_INDEX_SEAM;
}

/// The pick index seam, on the badge channel: a copy a built index
/// holds undrawn.
impl SeamSubject for UndrawnBody {
    const SUBJECT: Subject = PICK_INDEX_SEAM;
}

/// The pick index seam, on the line: the same seam, so the same
/// constant, which is the whole reason this is not a literal at a
/// door.
impl SeamSubject for NotIndexed {
    const SUBJECT: Subject = PICK_INDEX_SEAM;
}

/// **The document, not the pick-index seam.** The index reads the
/// names off the evaluation's tables, so an index rebuilt over the same
/// evaluation refuses the same edge again; what can change the answer is
/// an edit the document accepts. The refused load says it on the line
/// through [`tool_notice`], which is [`Subject::Document`] too, so the
/// one fault wears one subject on both channels.
impl SeamSubject for EdgeNamesRefused {
    const SUBJECT: Subject = Subject::Document;
}

// # The subject-assigning doors
//
// **A subject is a decision, so it lives where a decision can be
// asserted.** A writer that chose its subject at its own site would
// choose it inside an `app`-gated draw path no headless row executes,
// where the choice is unfalsifiable — a reviewer could change `Camera`
// to `Preferences` and the whole suite would stay green. That is the
// same argument `Badge` makes about the `None` decision, applied to
// the half of a `Message` that a `String` could not carry.
//
// So each door below answers the subject from the TYPED refusal it is
// handed, and the writer hands its refusal over rather than picking.
// Most are pinned twice over: the door takes one error type, so
// calling the wrong door does not compile.

/// **What a pick against a missing index says** — the one seam
/// refusal that stays on the line, and the boundary the channel test
/// is visible at.
///
/// What it REPORTS is seam state, which reads like a badge. What it
/// IS, is an outcome: [`crate::pickcache::unindexed`] answers `Some` for a
/// SELECT and `None` for an observation, so half its input is this
/// frame's own pick stream and the sentence exists because the user
/// clicked and got no answer. A badge would be lit whenever the index
/// is absent, clicked or not — and the seam state itself is already
/// read by two badges that would then say it a second way
/// ([`index_badge`] for a build that refused, [`Progress::Indexing`]
/// for one under way, whose hover text is this very sentence).
///
/// Its subject is the pick index seam's own ([`SeamSubject`]), because
/// a `Building` refusal stops being the answer when the build lands —
/// the same event that ends the badge. Which is the point: the
/// subject agrees with the badge's and the CHANNEL still differs,
/// because the two questions are independent.
///
/// Ruled (Ev, 2026-09-06) against the worked example that named this a
/// badge. As a badge it would be lit for the whole index window
/// whether or not anyone clicked, it would say what the spinner's
/// hover text already says, and it would undo half of #1843 — which
/// asked for the indicator AND a pick path that distinguishes "not
/// indexed yet" from "nothing under the cursor".
///
/// [`Retold::Again`]: the same click says it again until the build lands.
pub fn unindexed_refusal(refusal: &NotIndexed) -> Message {
    Message::new(NotIndexed::SUBJECT, refusal.to_string(), Retold::Again)
}

/// **What a δ the display refused says** — [`Subject::Display`], the
/// picture keeping the δ it had until the next one is accepted.
///
/// The error's own words, whole: [`SceneError`] states the condition a
/// δ has to meet, and no prefix here says it a second way.
///
/// [`Retold::Again`]: the same δ says it again.
pub fn delta_refusal(error: &SceneError) -> Message {
    Message::new(SceneError::SUBJECT, crate::shown(error), Retold::Again)
}

/// **What a δ field holding something that is not a number says.**
///
/// [`SCENE_SEAM`], the same constant [`delta_refusal`] reaches through
/// [`SeamSubject`]: the δ field's two refusals are one seam's, and
/// this one is not type-pinned because the text never reached
/// [`crate::scene::DisplayTolerance`] — the parser's words are what
/// there is.
///
/// [`Retold::Again`]: the same text says it again.
pub fn delta_not_a_number(typed: &str, error: &core::num::ParseFloatError) -> Message {
    Message::new(
        SCENE_SEAM,
        format!("display δ: {typed:?} is not a number ({error})"),
        Retold::Again,
    )
}

/// **What a preferences store that could not be written says** —
/// [`Subject::Preferences`], retired by the next write of that file.
///
/// [`Retold::Never`]: nothing is sure to write again. A write happens
/// only when a preference CHANGES — `ViewerApp::remember_dir` returns
/// early for the directory it already holds, and the theme writes only
/// on a new choice — so repeating the Open or Save As that failed to
/// write never says it again, and a later launch that reads the old
/// file cleanly never says the change was not kept.
pub fn store_refusal(error: &StoreError) -> Message {
    Message::new(Subject::Preferences, error.to_string(), Retold::Never)
}

/// **Something startup has to say before the first frame**: what
/// `app::ViewerApp::new` collects from the preferences store and the
/// launch directory, each as the type its source produced it.
///
/// The arms are the sources, so a new startup complaint is a new arm
/// here and [`startup_notices`] reads every one of them the same way.
#[derive(Debug)]
pub enum StartupNotice {
    /// What the preferences file said while still loading: its own
    /// complaints and the theme, preset and unit resolutions.
    Preferences(Notice),
    /// A preferences document that is not a TOML table at all.
    PrefsUnparsed(PrefsError),
    /// A preferences store that could not be read.
    PrefsUnread(StoreError),
    /// A launch directory that could not be read, so a file dialog
    /// falls through it ([`dialog_dir`]).
    LaunchDirUnreadable(std::io::Error),
}

impl std::fmt::Display for StartupNotice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Preferences(notice) => write!(f, "{notice}"),
            Self::PrefsUnparsed(error) => write!(f, "{error}"),
            Self::PrefsUnread(error) => write!(f, "{error}"),
            Self::LaunchDirUnreadable(error) => write!(
                f,
                "launch directory unreadable ({error}); a file dialog opens where its \
                 backend chooses until one is used"
            ),
        }
    }
}

/// **What startup had to say**, and `None` when it had nothing.
///
/// [`Subject::Preferences`], for the whole line: a [`Message`] has one
/// subject, and this line is the settings file's but for
/// [`StartupNotice::LaunchDirUnreadable`]. That arm is no preference, and
/// takes the line's subject because nothing in a run retires it: the
/// launch directory is read once, at startup. Whoever makes a write of the
/// settings file expire this subject splits that arm out first.
///
/// **Typed by source, not by sentence**: the
/// door takes [`StartupNotice`]s, so every sentence through it arrives
/// as one of startup's source types, rendered by that type's own
/// `Display`, and gets this subject and this [`Retold`]. The arms are
/// public over public types, so the type bounds where a sentence came
/// from and how it is spelled, not who may build one —
/// `Notice::UnknownKey` takes any text. Bare text does not build:
///
/// ```compile_fail,E0308
/// use viewer::frame::startup_notices;
///
/// startup_notices(&["preferences: unknown setting `x`".to_string()]);
/// ```
///
/// where a preferences notice does, which is what holds the claim
/// (stable rustdoc does not check the error code above):
///
/// ```
/// use viewer::frame::{startup_notices, StartupNotice};
/// use viewer::prefs::Notice;
///
/// startup_notices(&[StartupNotice::Preferences(Notice::UnknownKey("x".into()))]);
/// ```
///
/// # Several notices, not the items of one notice's list
///
/// Each of these becomes its own [`Message`] and the line between them
/// is [`NOTICE_SEPARATOR`], the same boundary [`frame_status`] writes.
/// Nothing counts them and no preamble introduces them: an unknown
/// key, an unresolved theme name and an unresolved preset name are
/// separate pieces of news that happen to share a subject, where a
/// [`Withdrawal`]'s causes are the items a single counted sentence
/// carries. Reading them as one notice's list was the category error,
/// and [`LIST_SEPARATOR`] between them was its rendering.
///
/// **So the guarantee is the one the outer level already holds**, and
/// it is needed here rather than merely available. A notice may write
/// a [`LIST_SEPARATOR`] inside one sentence — `Notice::UnknownTheme`
/// and [`StartupNotice::LaunchDirUnreadable`] among them — so a flat
/// join on that mark made a two-notice line read as four items,
/// reachable with no error path at all from a file naming a theme and
/// a preset the registries no longer hold. No second mark could have
/// been chosen instead: a [`Notice`] echoes what the user's file said
/// — a key, a theme or preset name, a unit symbol — and a TOML key or
/// string may hold any character, so nothing is out of band here. Nor
/// can the guarantee rest on the arms' sentences, for the same reason. What holds the line is [`Message::new`] taking
/// the boundary mark out of every text that reaches it and
/// [`Message::joined`] being the only thing that writes one — a claim
/// about the door rather than about anybody's sentences.
pub fn startup_notices(notices: &[StartupNotice]) -> Option<Message> {
    let notices: Vec<Message> = notices
        .iter()
        // Never ranked — it is the field's initial value, set before any
        // frame — so the answer decides nothing today. It is `Never`
        // because nothing is sure to say it again: these are the file's
        // complaints and the launch directory's, and neither is
        // promised at the next launch.
        .map(|notice| Message::new(Subject::Preferences, notice.to_string(), Retold::Never))
        .collect();
    (!notices.is_empty()).then(|| Message::joined(Subject::Preferences, &notices))
}

/// **Where a file dialog opens**, from the candidates its signature
/// takes: the current document's own directory, the directory the last
/// dialog returned a path in, and the directory the viewer was launched
/// from — in that order, the first that `is_dir` confirms.
///
/// The order is by how recently a person pointed at the place. The
/// document's directory is where THIS work lives; the last dialog's is
/// where they went most recently, and it outlives the session through
/// the preferences (`crate::prefs::Prefs::last_dir`); the launch
/// directory is where they were when they started. `None` — reached
/// only when every candidate is absent or gone — leaves the dialog to
/// its backend's own default, whatever that is.
///
/// **A candidate that is not a directory falls through** rather than
/// refusing. A remembered directory deleted since is the ordinary way
/// a preferences file goes stale, and a dialog refused over it would
/// cost a person the save to protect a memory. `is_dir` is handed in
/// rather than read here so the rule is a function of its arguments —
/// `Path::is_dir` at the one live caller, a table in the rows that
/// exercise it.
///
/// A document's directory is its [`containing_dir`].
pub fn dialog_dir<'a>(
    document: Option<&'a Path>,
    last: Option<&'a Path>,
    launch: Option<&'a Path>,
    is_dir: impl Fn(&Path) -> bool,
) -> Option<&'a Path> {
    [document.and_then(containing_dir), last, launch]
        .into_iter()
        .flatten()
        .find(|dir| is_dir(dir))
}

/// **The directory a file lives in, as a place a dialog can open**:
/// its `parent`, or `None` when that parent is EMPTY. The parent of a
/// bare relative file name is `""`, which names no directory — as a
/// dialog candidate it would stop the search before the candidates
/// behind it, and as a remembered directory it would overwrite a real
/// one with nothing.
pub fn containing_dir(path: &Path) -> Option<&Path> {
    path.parent().filter(|dir| !dir.as_os_str().is_empty())
}

/// **What a cursor action the pick index refused says.**
///
/// [`Subject::Document`], not [`Subject::Cursor`]: the refusal is the
/// answer to an operation the user aimed at the document through the
/// cursor, and moving the pointer does not answer it. The cursor
/// subject is for a message ABOUT what lies under the pointer, which
/// is `idpass::IdNews`'s.
///
/// The refusal's own words, each tied face among them: a tie says
/// each face and the node it was hit on, so two copies of one body
/// read apart on the line.
///
/// `landed` is the landed document the index was built against and its
/// evaluation: each node is said as that document holds it, each name
/// within the table that evaluation holds it in ([`Speaker::within`]).
///
/// [`Retold::Again`]: the same click says it again.
pub fn pick_refusal(
    error: &PickError,
    landed: (&Doc<ProfileProgram>, &Evaluation<f64>),
) -> Message {
    let (doc, evaluation) = landed;
    let by = Speaker::of(doc).within(evaluation);
    let subject = match error {
        PickError::NotYet { node } => Subject::Awaited { node: *node },
        _ => Subject::Document,
    };
    Message::new(subject, Said(error, by).sentence(), Retold::Again)
}

/// **What a tool did on its own** — a survival drop or a declined pick
/// ([`ToolNotice`]) — as a notice, [`Subject::Document`] like
/// [`tool_news`], in the words [`ToolNotice::said`] gives it; a
/// viewport click the open tool took nothing from
/// ([`ToolNotice::Missed`]) is [`Subject::Tool`], retired with the tool.
///
/// **The one door a tool event reaches the line through**, because the
/// event's arm is what says whether anything will say it again, and a
/// door that took the rendered text could not read it.
///
/// A **survival drop** is a pick the tool HELD, taken because an
/// accepted edit left it naming nothing. The panel draws the seat empty
/// from then on and a commit refuses that it is — the symptom, never
/// that a pick was held and what took it — so it is [`Retold::Never`]
/// and rides beside a refusal ([`frame_status`]). A **declined pick**
/// took nothing: the held picks are untouched and the same pick says
/// the same sentence again, so it is [`Retold::Again`] — and so is a
/// miss.
pub fn tool_notice(
    notice: &ToolNotice,
    landed: Option<(&Doc<ProfileProgram>, &Evaluation<f64>)>,
) -> Message {
    // A miss is about the open tool, so it retires with it.
    let subject = match notice {
        ToolNotice::Missed { .. }
        | ToolNotice::Axis(
            AxisEvent::Missed(_)
            | AxisEvent::Refused(_)
            | AxisEvent::NotALine(_)
            | AxisEvent::Waits(_),
        ) => Subject::Tool,
        ToolNotice::Axis(AxisEvent::Gone(_))
        | ToolNotice::Place(_)
        | ToolNotice::OnFace(_)
        | ToolNotice::Blend(_)
        | ToolNotice::Shell(_)
        | ToolNotice::Draft(_)
        | ToolNotice::Mirror(_)
        | ToolNotice::Split(_)
        | ToolNotice::Assertion(_)
        | ToolNotice::Repick(..)
        | ToolNotice::Seated { .. } => Subject::Document,
    };
    let retold = match notice {
        ToolNotice::Place(
            PlacementEvent::PickLost { .. }
            | PlacementEvent::Reloaded { .. }
            | PlacementEvent::PlacementGone { .. }
            | PlacementEvent::NotPlaceable { .. }
            | PlacementEvent::ChangeDropped { .. },
        ) => Retold::Never,
        ToolNotice::Place(
            PlacementEvent::NotADatum { .. } | PlacementEvent::MovesWithTheCopy { .. },
        ) => Retold::Again,
        // A pick answers: the same picks say it again.
        ToolNotice::OnFace(crate::onface::OnFaceEvent::DatumOver(_)) => Retold::Again,
        ToolNotice::OnFace(crate::onface::OnFaceEvent::DatumGone(_)) => Retold::Never,
        ToolNotice::Mirror(event) | ToolNotice::Split(event) => plane_retold(event),
        ToolNotice::Assertion(crate::combine::AssertionEvent::FaceLost { .. }) => Retold::Never,
        ToolNotice::Assertion(crate::combine::AssertionEvent::SeveralCopies { .. }) => {
            Retold::Again
        }
        ToolNotice::Assertion(crate::combine::AssertionEvent::Mould(event)) => match event {
            crate::mouldtool::MouldEvent::Pull(event)
            | crate::mouldtool::MouldEvent::PullLost(event) => plane_retold(event),
            crate::mouldtool::MouldEvent::Faces(event) => faces_retold(event),
            crate::mouldtool::MouldEvent::Curved(_) => Retold::Again,
        },
        ToolNotice::Seated {
            event: SeatEvent::PickLost { .. },
            ..
        } => Retold::Never,
        ToolNotice::Blend(event) => blend_retold(event),
        ToolNotice::Shell(event) => faces_retold(event),
        ToolNotice::Draft(event) => match event {
            crate::drafttool::DraftEvent::Neutral(event)
            | crate::drafttool::DraftEvent::NeutralLost(event) => plane_retold(event),
            crate::drafttool::DraftEvent::Walls(event) => faces_retold(event),
            crate::drafttool::DraftEvent::Curved { .. } => Retold::Again,
        },
        // A declined click, like the blend tool's other-target pick:
        // the same miss says it again.
        ToolNotice::Missed { .. }
        | ToolNotice::Axis(
            AxisEvent::Missed(_)
            | AxisEvent::Refused(_)
            | AxisEvent::NotALine(_)
            | AxisEvent::Waits(_),
        ) => Retold::Again,
        ToolNotice::Axis(AxisEvent::Gone(_)) => Retold::Never,
        // Each holder's event, retold as its own tool's is.
        ToolNotice::Repick(event, _) => match event {
            crate::combine::RepickEvent::Seat(SeatEvent::PickLost { .. })
            | crate::combine::RepickEvent::FaceLost { .. }
            | crate::combine::RepickEvent::FrameGone(_)
            | crate::combine::RepickEvent::NodeGone { .. } => Retold::Never,
            // A declined pick: the same pick says it again.
            crate::combine::RepickEvent::Refused(_) | crate::combine::RepickEvent::NotAFrame(_) => {
                Retold::Again
            }
            crate::combine::RepickEvent::Plane(event) => plane_retold(event),
            crate::combine::RepickEvent::Blend(event) => blend_retold(event),
            crate::combine::RepickEvent::Faces(event) => faces_retold(event),
        },
    };
    Message::new(
        subject,
        Said(notice, landed_speaker(landed)).sentence(),
        retold,
    )
}

/// A held plane's event, retold: a drop never, a declined variable
/// again, by the same pick.
fn plane_retold(event: &crate::combine::PlaneEvent) -> Retold {
    match event {
        crate::combine::PlaneEvent::PlaneLost { .. }
        | crate::combine::PlaneEvent::DefinedLost { .. } => Retold::Never,
        crate::combine::PlaneEvent::NotAPlane { .. } => Retold::Again,
    }
}

/// A held edge set's event, retold: a drop never, a declined pick
/// again.
fn blend_retold(event: &BlendEvent) -> Retold {
    match event {
        BlendEvent::TargetLost { .. } | BlendEvent::EdgesLost { .. } => Retold::Never,
        BlendEvent::OtherTarget { .. }
        | BlendEvent::NoEdgesOnTarget { .. }
        | BlendEvent::EdgesUnnamed { .. }
        | BlendEvent::TargetHasNoValue { .. }
        | BlendEvent::Unindexed { .. }
        | BlendEvent::RimUnanswered { .. } => Retold::Again,
    }
}

/// A held face list's event, retold: a drop never, a declined pick
/// again.
fn faces_retold(event: &crate::facelist::FaceListEvent) -> Retold {
    match event {
        crate::facelist::FaceListEvent::TargetLost { .. }
        | crate::facelist::FaceListEvent::FacesLost { .. } => Retold::Never,
        crate::facelist::FaceListEvent::OtherTarget { .. }
        | crate::facelist::FaceListEvent::FacesHeld { .. } => Retold::Again,
    }
}

/// **What a change of the open tool retires**: the line's
/// [`Subject::Tool`] messages, when the tool open now is not the one
/// open when the line was last written.
pub fn tool_status(before: Option<ToolKind>, now: Option<ToolKind>) -> StatusUpdate {
    if before == now {
        StatusUpdate::Keep
    } else {
        StatusUpdate::Expire(Subject::Tool)
    }
}

/// **What a tool has to say** that is not one of its own events: a
/// panel's refusal at its button ([`PanelRefusal`]), a modal tool's
/// or a form's. [`Subject::Document`], retired the way that
/// subject says. A tool's own events go through [`tool_notice`]
/// instead, whose arms answer [`Retold`] from the event — a viewport
/// click the open tool took nothing from among them
/// ([`ToolNotice::Missed`]).
///
/// **[`Retold::Again`], answered here**: the refusal is the answer to a
/// click on that button, and the same click says it again.
///
/// **Type-pinned to a panel, not to its words**: [`PanelRefusal`] is
/// built only by [`ToolKind::refuses`](crate::tools::ToolKind::refuses)
/// and [`FormKind::refuses`](crate::tools::FormKind::refuses), so every
/// sentence through this door opens with a panel's name and gets this
/// subject and this [`Retold`]. What follows the name is whatever the
/// site passed to `refuses`. Bare text does not build:
///
/// ```compile_fail,E0308
/// use viewer::frame::tool_news;
///
/// tool_news(&"the camera has no finite projection".to_string());
/// ```
///
/// where a panel's refusal does, which is what holds the claim (stable
/// rustdoc does not check the error code above):
///
/// ```
/// use viewer::frame::tool_news;
/// use viewer::tools::ToolKind;
///
/// tool_news(&ToolKind::Place.refuses(&"no landed evaluation to derive frames from"));
/// ```
pub fn tool_news(refusal: &PanelRefusal) -> Message {
    Message::new(Subject::Document, refusal.to_string(), Retold::Again)
}

/// **What the chrome badges about the at-rest check**, and `None`
/// exactly when [`crate::session::DocSession::at_rest`] is — its own
/// `None`, passed through; that doc says when.
///
/// Nothing at rest refuses, so the badge counts what the check found,
/// and it is [`Tone::Advisory`] whatever it counts: red is for a node
/// that failed to evaluate, and an overlap between copies that evaluated
/// is a finding about a document that works. A loud overlap, or a
/// finding the check could not look at, leads the badge, because only
/// the reader can answer it. The badge says "clear" only
/// where the check could look at everything, and counts what it could
/// not look at by finding: a scalar that runs no census, a `⊔` that did
/// not gather and a malformed body are no pair.
pub fn at_rest_badge(at_rest: Option<&AtRestBadge>) -> Option<Badge> {
    let AtRestBadge {
        loud,
        quiet,
        could_not_look,
    } = *at_rest?;
    // A loud overlap leads: it is what the reader acts on. "Clear" is
    // said only where nothing is open: never beside what the check
    // could not look at.
    let interference = format!("interference: {loud} loud, {quiet} quiet");
    let blind = format!("{could_not_look} finding(s) the check could not look at");
    let text = match (loud, quiet, could_not_look) {
        (0, 0, 0) => "at rest: clear".to_owned(),
        (0, _, 0) => format!("at rest: clear ({interference})"),
        (_, _, 0) => format!("at rest: {interference}"),
        (0, 0, _) => format!("at rest: {blind}"),
        _ => format!("at rest: {interference}; {blind}"),
    };
    Some(Badge::read(Subject::Document, text, Tone::Advisory))
}

/// **How much a check's finding asks of the person reading it** — a
/// check's severity, in the chrome. It orders the Checks window and is
/// what the checks badge counts by; it never colours the badge, which
/// only a broken requirement does (the badge's own doc says why).
///
/// Distinct from the registry's [`pncad::document::Severity`], which is
/// a per-run knob saying whether a check runs and whether it refuses:
/// this one is a fixed property of what each check reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CheckSeverity {
    /// Work in progress the document has not used yet, or a finding an
    /// assertion already quiets: worth knowing, nothing is wrong.
    Note,
    /// A result that holds at today's values and that nothing has shown
    /// holds across the family, or that the document does not say was
    /// meant: a body in more pieces than it states.
    Caution,
    /// What the geometry says is probably not what was meant, or a check
    /// that could not look: copies that overlap, a body whose pieces
    /// cannot be counted, a pair the census could not look at.
    Warning,
}

impl CheckSeverity {
    /// The word the Checks window and the badge say it with.
    pub fn word(self) -> &'static str {
        match self {
            Self::Note => "note",
            Self::Caution => "caution",
            Self::Warning => "warning",
        }
    }

    /// `count` findings of this severity, in words.
    fn counted(self, count: usize) -> String {
        let plural = if count == 1 { "" } else { "s" };
        format!("{count} {}{plural}", self.word())
    }
}

/// **The severity of `finding`**: its evidence's or its check's, or
/// [`CheckSeverity::Note`] for a finding an assertion quiets — checked and intended, which the
/// window still lists, naming the assertion.
pub fn check_severity(finding: &CheckFinding) -> CheckSeverity {
    if finding.quiet.is_some() {
        return CheckSeverity::Note;
    }
    match (finding.check, &finding.evidence) {
        // Made and not yet used: every feature is, for a moment, the
        // tip of a chain nothing reads.
        (CheckId::Unused, _) => CheckSeverity::Note,
        (CheckId::UnprovenCoincidence, _)
        | (CheckId::Connectedness, CheckEvidence::Connectedness { .. }) => CheckSeverity::Caution,
        // A body the connectedness check could not count, and the at-rest
        // check's every finding.
        (CheckId::Connectedness | CheckId::AtRest, _) => CheckSeverity::Warning,
    }
}

/// What [`checks_badge`] says while nothing is found and a check still
/// runs.
pub const CHECKS_PENDING: &str = "checks: pending";

/// **How many requirements stand where** ([`crate::nodes::Judged`]), of
/// those that are not met: what [`checks_badge`] counts ahead of the
/// findings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RequirementCount {
    /// The part does not meet them.
    pub broken: usize,
    /// They were asked and have no answer.
    pub undecided: usize,
    /// Their answers are owed.
    pub pending: usize,
}

impl RequirementCount {
    /// The count over `rows` (`DocSession::requirement_rows`).
    #[must_use]
    pub fn of(rows: &[(RecipeNodeId, NodeRow)]) -> Self {
        let mut count = Self::default();
        for held in rows.iter().filter_map(|(_, row)| row.requirement()) {
            match held.judged() {
                Judged::Broken => count.broken += 1,
                Judged::Undecided => count.undecided += 1,
                Judged::Pending => count.pending += 1,
                Judged::Holds => {}
            }
        }
        count
    }

    /// The broken and the undecided, each counted by name: `1
    /// requirement broken`, `2 requirements undecided`.
    fn counted(self) -> impl Iterator<Item = String> {
        [
            (self.broken, Judged::Broken),
            (self.undecided, Judged::Undecided),
        ]
        .into_iter()
        .filter(|(count, _)| *count > 0)
        .map(|(count, judged)| {
            let plural = if count == 1 { "" } else { "s" };
            format!("{count} requirement{plural} {}", judged.word())
        })
    }
}

/// **What the chrome badges about the document's requirements and the
/// advisory checks**: always a badge, so whether anything is flagged can
/// be read at a glance.
///
/// **The requirements come first, by name**, a broken one apart from one
/// that could not be decided, then the findings by [`CheckSeverity`],
/// highest first: `checks: 1 requirement broken, 1 warning, 2 notes`.
///
/// **What each tone means.** [`Tone::Actionable`] says that a
/// requirement is broken, the tone its box in the graph has
/// ([`Judged::tone`]): the author asked for something and the part does
/// not have it. The node evaluated, so it is no failure, and
/// [`failed_badge`] does not name it. [`Tone::Advisory`] is everything
/// else: a finding remarks on a document that works, whatever its
/// severity, and a requirement that is undecided or pending is not
/// known to be broken.
///
/// **A requirement whose own inputs failed is not counted here.** It
/// has no answer because of a failure, which [`failed_badge`] says
/// ([`crate::nodes::NodeRow::requirement`]).
///
/// With no requirement to count, no report reads `checks: not run`
/// where nothing has landed or the product gave the registry no subject
/// (the product's own badge says why), and `checks: refused` where the
/// registry was run and refused (`refused`, its own words, which the
/// badge's hover says); an EMPTY report reads `checks: clear`. Beside a
/// requirement they read `others not run` and `others refused`.
/// The report's SKIPPED checks do not count: "not checked" is a
/// different answer from "checked and found something", and the window
/// is where that distinction is drawn.
///
/// It REPORTS rather than blocks: the scene below is drawn either way.
/// It [`Affordance::Opens`] the Checks window, where each requirement
/// and each finding is said — never here.
///
/// **A check still running at rest** ([`ChecksReport::pending`]) is
/// not a finding, and nor is a requirement whose answer is owed: alone
/// the badge says pending, and alongside anything counted it says more
/// may come.
///
/// A landing's own checks run at rest too, and until they are in, every
/// one of them is pending, so the badge says the same of them as of the
/// coincidence door that follows them.
///
/// **`pending` is whether it may say so.** The Checks window's own rows
/// lose nothing while it does not, so a caller for whom the wait is still
/// short leaves it out, where there is anything else to say
/// ([`checks_say`]).
pub fn checks_badge(
    report: Option<&ChecksReport>,
    refused: Option<&str>,
    requirements: RequirementCount,
    pending: bool,
) -> Badge {
    let pending = pending
        && (requirements.pending > 0 || report.is_some_and(|report| !report.pending.is_empty()));
    let mut counts: BTreeMap<core::cmp::Reverse<CheckSeverity>, usize> = BTreeMap::new();
    for finding in report.iter().flat_map(|report| &report.findings) {
        *counts
            .entry(core::cmp::Reverse(check_severity(finding)))
            .or_default() += 1;
    }
    let found = requirements
        .counted()
        .chain(
            counts
                .into_iter()
                .map(|(core::cmp::Reverse(severity), count)| severity.counted(count)),
        )
        .collect::<Vec<_>>()
        .join(", ");
    // What the registry did where it made no report.
    let unmade = match (report, refused) {
        (Some(_), _) => None,
        (None, Some(_)) => Some("refused"),
        (None, None) => Some("not run"),
    };
    let more = if pending { ", more pending" } else { "" };
    let words = match (found.is_empty(), unmade) {
        (true, None) if pending => CHECKS_PENDING.to_owned(),
        (true, None) => "checks: clear".to_owned(),
        (true, Some(unmade)) => format!("checks: {unmade}{more}"),
        (false, None) => format!("checks: {found}{more}"),
        (false, Some(unmade)) => format!("checks: {found}, others {unmade}{more}"),
    };
    let detail = match (report, refused) {
        (None, Some(refusal)) => format!("the checks could not run: {refusal}"),
        _ => "show what the checks found".to_owned(),
    };
    let tone = if requirements.broken > 0 {
        Judged::Broken.tone()
    } else {
        Tone::Advisory
    };
    Badge::read(Subject::Document, words, tone)
        .opens()
        .detailed(detail)
}

/// Whether [`checks_badge`] has more to say than that checks are pending
/// or that they found nothing: a count, or why there is no report.
#[must_use]
pub fn checks_say(report: Option<&ChecksReport>, requirements: RequirementCount) -> bool {
    requirements.counted().next().is_some()
        || report.is_none_or(|report| !report.findings.is_empty())
}

/// **What the toolbar says of the parts whose file is not what the
/// assembly draws** ([`crate::parts::PartApart`]): each part once, by its
/// file's name and how many copies of it stand here, or by its first
/// copy, a link to it, where it has no file. `None` while every part's
/// file is what is drawn.
///
/// [`Tone::Advisory`], whatever became of the file: the pinned version is
/// what the document asks for and what is drawn, so nothing is wrong with
/// the document or the picture. It is said where a person looks who
/// changed a part and opened the assembly to see it. The accept of
/// another version is offered beside it.
#[must_use]
pub fn parts_badge(parts: &[crate::parts::PartApart], doc: &Doc<ProfileProgram>) -> Option<Badge> {
    use crate::parts::Standing;
    let by = Speaker::of(doc);
    let one = |part: &crate::parts::PartApart| -> Option<Sentence> {
        let copies = match part.instances.len() {
            1 => "1 copy".to_owned(),
            n => format!("{n} copies"),
        };
        let became = match part.standing {
            Standing::Current => return None,
            Standing::Behind if part.drawn => "holds another version than the one used here",
            Standing::Behind => "holds another version than the one this document asks for",
            Standing::Gone => "is gone, and the version kept of it is drawn",
            Standing::GoneOrDamaged => {
                "is gone or does not open, and the version kept of it is drawn"
            }
            Standing::Damaged => "does not open, and the version kept of it is drawn",
        };
        let named = match &part.file {
            Some(file) => Sentence::from(file.as_str()),
            None => {
                let first = *part.instances.first()?;
                sentence!("the file of ", by.node(first))
            }
        };
        Some(sentence!(named, format_args!(" ({copies}) {became}")))
    };
    let said: Vec<Sentence> = parts.iter().filter_map(one).collect();
    if said.is_empty() {
        return None;
    }
    let badge = Badge::read(
        Subject::Document,
        sentence!("parts: ", Sentence::joined(said, "; ")),
        Tone::Advisory,
    );
    let why: Vec<&str> = parts
        .iter()
        .filter_map(|part| part.why.as_deref())
        .collect();
    Some(if why.is_empty() {
        badge
    } else {
        badge.detailed(why.join("\n"))
    })
}

/// **One requirement as the Checks window lists it**: where it stands,
/// the label of the button that selects it, what was asked and found,
/// and why it has no answer.
#[derive(Debug, Clone, PartialEq)]
pub struct RequirementRow {
    /// The requirement.
    pub node: RecipeNodeId,
    /// Where it stands.
    pub judged: Judged,
    /// Its name.
    pub button: String,
    /// What was asked and what was found
    /// ([`crate::nodes::Requirement::said`]).
    pub said: String,
    /// Why it has no answer, where it has none.
    pub why: Option<Sentence>,
}

/// **The requirements the Checks window lists ahead of the findings**:
/// every one of `rows` that does not hold, the broken first, then the
/// undecided, then the pending, each kind in document order; said in
/// `notation`.
#[must_use]
pub fn requirement_rows(
    rows: &[(RecipeNodeId, NodeRow)],
    notation: crate::props::Notation,
) -> Vec<RequirementRow> {
    let mut listed: Vec<RequirementRow> = rows
        .iter()
        .filter_map(|(node, row)| {
            let held = row.requirement()?;
            (held.judged() != Judged::Holds).then(|| RequirementRow {
                node: *node,
                judged: held.judged(),
                button: row.name.clone(),
                said: held.said(notation),
                why: held.why(),
            })
        })
        .collect();
    listed.sort_by_key(|row| row.judged);
    listed
}

/// **The document's product, as the toolbar always says it** (D10
/// `[operations]`), beside `checks:`: each body the product reads, named
/// as the document names it — the original body down its copies
/// ([`crate::world::copy_source`]), by its node, or as the output it is
/// where its node defines several (a split's half) — each a link to it,
/// or `product: none` and what that means. It is the one place a
/// document says, before another document adds it, whether it is a part.
///
/// "none" is said by the predicate the Add part chooser greys a row by:
/// the slot is empty ([`Doc::product`]). A set slot is never "none"; one
/// whose read names no body (it is gone) says nothing here, and the red
/// badge says it once the run lands.
///
/// [`Tone::Advisory`]: an empty product is no fault, only a fact, and a
/// fact always on screen never appears suddenly. `None` while the
/// product is broken: the red badge ([`product_badge`]) stands in its
/// place and says why, so `broken` is that badge's presence.
///
/// **Bounded.** Each body is named once, with how many copies of it the
/// product reads where that is more than one (`Extrude 1 ×2`); past
/// [`PRODUCT_NAMED`] bodies the rest are counted; and the toolbar draws
/// it no wider than its empty form, cut with an ellipsis. Its hover
/// names every body.
#[must_use]
pub fn product_entry(doc: &Doc<ProfileProgram>, broken: bool) -> Option<Badge> {
    if broken {
        return None;
    }
    if doc.product().is_none() {
        return Some(
            Badge::read(Subject::Document, sentence!(PRODUCT_NONE), Tone::Advisory).detailed(
                format!("{PRODUCT_MEANS}. It reads none: select a body and add it to the product"),
            ),
        );
    }
    // Each body by the variable it is, down the copies of it: two
    // copies of one body are one body, a split's two halves two.
    let mut bodies: Vec<(pncad::document::VarId, usize)> = Vec::new();
    for var in crate::world::product_reads(doc) {
        let mut body = var;
        while let Some(source) = doc
            .operation_of(body)
            .and_then(|copy| crate::world::copy_source(doc, copy, 0))
        {
            body = source.body_var;
        }
        match bodies.iter_mut().find(|(read, _)| *read == body) {
            Some((_, copies)) => *copies += 1,
            None => bodies.push((body, 1)),
        }
    }
    if bodies.is_empty() {
        return None;
    }
    let by = Speaker::of(doc);
    // A node with one body output is named; one with several (a
    // split's halves) has the body named as the output it is.
    let bodies_out = |node: RecipeNodeId| {
        doc.node(node).map_or(0, |node| {
            node.outputs()
                .iter()
                .filter(|port| {
                    port.kind == pncad::document::PortKind::Of(pncad::document::VarKind::Body)
                })
                .count()
        })
    };
    let body_said = |var: pncad::document::VarId| match doc.operation_of(var) {
        Some(node) if bodies_out(node) <= 1 => sentence!(by.node(node)),
        _ => by.output(var),
    };
    let named = |&(var, copies): &(pncad::document::VarId, usize)| match copies {
        1 => body_said(var),
        n => sentence!(body_said(var), format_args!(" ×{n}")),
    };
    let shown = bodies.iter().take(PRODUCT_NAMED).map(named);
    let said = match bodies.len().checked_sub(PRODUCT_NAMED) {
        Some(rest) if rest > 0 => sentence!(
            "product: ",
            Sentence::joined(shown, ", "),
            format_args!(" and {rest} more")
        ),
        _ => sentence!("product: ", Sentence::joined(shown, ", ")),
    };
    let all = crate::nodes::said_in(doc, &Sentence::joined(bodies.iter().map(named), ", "));
    let detail = format!("{PRODUCT_MEANS}. It reads {all}");
    Some(Badge::read(Subject::Document, said, Tone::Advisory).detailed(detail))
}

/// How many bodies [`product_entry`] names before it counts the rest.
pub const PRODUCT_NAMED: usize = 3;

/// What [`product_entry`] says of a document whose product reads
/// nothing.
pub const PRODUCT_NONE: &str =
    "product: none — this document exports nothing and cannot be added as a part";

/// What the product is, as [`product_entry`]'s hover says it.
const PRODUCT_MEANS: &str = "the product is what this document makes: what Add part… puts into \
     another document, and what export writes";

/// **The Checks window's line for the checks still running at rest**
/// ([`ChecksReport::pending`]), `None` when none is.
pub fn pending_line(report: &ChecksReport) -> Option<String> {
    (!report.pending.is_empty()).then(|| {
        format!(
            "pending (running at rest, cancelled by the next edit): {}",
            report
                .pending
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        )
    })
}

/// **The Checks window's line while its rows are of an earlier document**
/// than the one shown.
pub const BEHIND_LINE: &str = "these were found before the last change";

/// **The Checks window's line for the checks turned off**, `None` where
/// none is.
pub fn skipped_line(report: &ChecksReport) -> Option<String> {
    (!report.skipped.is_empty()).then(|| {
        format!(
            "not run (severity Off): {}",
            report
                .skipped
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        )
    })
}

/// **One row of the Checks window**: the node a finding is about, the
/// label of the button that selects it, the finding's headline and the
/// cells it names, and, under the row's fold ([`DETAILS`]), the finding
/// whole and the faces only that names.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckRow {
    /// Which finding of its report the row is: what its fold is kept open
    /// by as rows come and go.
    pub key: RowKey,
    /// How much the finding asks of the reader ([`check_severity`]):
    /// the window lists the highest first.
    pub severity: CheckSeverity,
    /// What the button selects: the node the finding is about (for a
    /// copy's finding the operation defining the body its placement
    /// places, [`crate::world::original_of`]; the deciding node of an
    /// unproven coincidence), or the variable an unused finding names.
    pub select: Selection,
    /// That node or variable, spoken.
    pub button: String,
    /// What a person acts on ([`CheckFinding::headline`]), its copies
    /// spoken, each node it names a mention in the landed document the
    /// report was spoken from.
    pub headline: Sentence,
    /// The cells an unproven coincidence names, each a button that
    /// selects it: a face or an edge as itself, any other cell as the
    /// node whose table names it. Empty for every other finding.
    pub cells: Vec<NamedButton>,
    /// The finding whole: the headline with what it stands on, but for
    /// the faces bounding an overlap, which [`Self::bounds`] names below
    /// it ([`CheckFinding::whole_above_its_faces`]).
    pub whole: Sentence,
    /// The faces bounding an overlap, each a button that selects it as a
    /// cell's does. Empty for every other finding.
    pub bounds: Vec<NamedButton>,
    /// The acts the finding offers ([`crate::recourse::offers`]).
    pub offers: Vec<crate::recourse::Offer>,
}

/// **Which finding of a report a row is**: its check, what it is about,
/// the cells it names, and which of the report's findings that share all
/// three, in report order. No two rows of one report have one key.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RowKey {
    check: pncad::document::CheckId,
    subject: FindingSubject,
    cells: Vec<NamedCell>,
    nth: usize,
}

/// **A face, an edge or a cell a finding names, as its button.**
#[derive(Debug, Clone, PartialEq)]
pub struct NamedButton {
    /// The button's label: the entity in its own words, unlike every
    /// other button's of its row ([`pncad::document::coincide::cells_apart`]).
    pub label: String,
    /// Its whole name, where that says more: what the button's hover
    /// says.
    pub whole: Option<String>,
    /// What the button selects.
    pub select: Selection,
}

/// `label` as the button of the entity or node `named` selects.
fn named_button(
    landed: &Doc<ProfileProgram>,
    label: &Sentence,
    (whole, select): (String, Selection),
) -> NamedButton {
    let label = crate::nodes::said_in(landed, label);
    NamedButton {
        whole: (whole != label).then_some(whole),
        label,
        select,
    }
}

/// The heading of a Checks row's fold, which holds the finding whole.
pub const DETAILS: &str = "details";

/// An overlap's bounding faces as the selections that show them, each on
/// the copy whose face it is ([`cell_selection`]).
fn overlap_bounds(
    finding: &CheckFinding,
    by: Speaker<'_>,
    landed: &Doc<ProfileProgram>,
) -> Vec<NamedButton> {
    let CheckEvidence::Interference { finding } = &finding.evidence else {
        return Vec::new();
    };
    let faces = match &finding.overlap {
        Overlap::Bounded { faces } => faces.clone(),
        Overlap::Added { added, reached } => vec![added.clone(), reached.clone()],
        Overlap::Unlocalized(_) => return Vec::new(),
    };
    // Between a part's pieces the names are the part's: each selects the
    // instance they entered through.
    let part = CopyRef::pair_through(finding.a, finding.b);
    faces
        .iter()
        .zip(pncad::document::faces_apart(&faces, part, by))
        .filter_map(|(site, label)| {
            let named = match part {
                Some(instance) => (
                    crate::nodes::said_in(
                        landed,
                        &pncad::document::sentence!(by.at(instance).name(&site.face)),
                    ),
                    Selection::Node(instance),
                ),
                None => cell_selection(site.copy.var, &site.face, by, landed)?,
            };
            Some(named_button(landed, &label, named))
        })
        .collect()
}

/// **The entity `name`, read through `input`, as its button selects
/// it**: its whole name and the selection. A face or an edge read off a drawn body
/// is said as the pick its button makes, on that body. A placement's
/// piece names no body index the read can say, so it selects the node, as
/// a vertex or a body does. `None` where `landed` holds no node for the
/// read.
fn cell_selection(
    input: VarId,
    name: &StableName,
    by: Speaker<'_>,
    landed: &Doc<ProfileProgram>,
) -> Option<(String, Selection)> {
    let on = crate::world::read_body(landed, input)
        .filter(|_| matches!(name.kind, EntityKind::Face | EntityKind::Edge));
    let Some(on) = on else {
        let node = landed.operation_of(input)?;
        return Some((
            crate::nodes::said_in(
                landed,
                &pncad::document::sentence!(by.through(input).name(name)),
            ),
            Selection::Node(node),
        ));
    };
    let label = crate::nodes::said_in(
        landed,
        &Said(&crate::nodes::PickedName::new(name, on), by).sentence(),
    );
    let (node, body, name) = (on.node(), on.body(), name.clone());
    Some(match name.kind {
        EntityKind::Face => (label, Selection::Face(FaceSelection { name, node, body })),
        _ => (label, Selection::Edge(EdgeSelection { name, node, body })),
    })
}

/// An unproven coincidence's cells as the buttons that select them: its
/// row's, then those of the fold rows
/// it reports with it that its row does not name, each once. A cell
/// named at an operand READ shows as the node defining that read in
/// `landed`; a read `landed` holds no node for has no node to select
/// and is left out.
fn coincidence_cells(
    finding: &CheckFinding,
    by: Speaker<'_>,
    landed: &Doc<ProfileProgram>,
) -> Vec<NamedButton> {
    let CheckEvidence::UnprovenCoincidence { row, restated, .. } = &finding.evidence else {
        return Vec::new();
    };
    // A row between a part's pieces names its cells in the part's
    // document: each selects the instance they entered through.
    let part = finding.subject.through_a_part();
    let mut cells: Vec<&NamedCell> = Vec::new();
    let restated = restated.iter().filter(|_| part.is_none());
    for cell in row
        .cells
        .iter()
        .chain(restated.flat_map(|(r, _, _)| r.cells.iter()))
    {
        if !cells.contains(&cell) {
            cells.push(cell);
        }
    }
    let said = |sentence: Sentence| crate::nodes::said_in(landed, &sentence);
    cells
        .iter()
        .zip(pncad::document::coincide::cells_apart(&cells, part, by))
        .filter_map(|(cell, label)| {
            let named = match (cell, part) {
                (NamedCell::Entity { name, .. }, Some(instance)) => (
                    said(pncad::document::sentence!(by.at(instance).name(name))),
                    Selection::Node(instance),
                ),
                (NamedCell::Tool { .. } | NamedCell::Piece { .. }, Some(_)) => return None,
                (NamedCell::Entity { input, name }, None) => {
                    cell_selection(*input, name, by, landed)?
                }
                (NamedCell::Tool { input, .. }, None) => {
                    let node = landed.operation_of(*input)?;
                    (
                        said(pncad::document::sentence!(by.node(node))),
                        Selection::Node(node),
                    )
                }
                (NamedCell::Piece { profile, .. }, None) => (
                    said(pncad::document::sentence!(by.node(*profile))),
                    Selection::Node(*profile),
                ),
            };
            Some(named_button(landed, &label, named))
        })
        .collect()
}

/// **The node a finding is about**, as its row's button selects it: for
/// a copy's finding the operation defining the body its placement
/// places ([`crate::world::original_of`]), for an overlap the earlier
/// copy's placement's, for a census finding the operation the census
/// was taken over. `None` for a variable's finding.
pub fn finding_node(finding: &CheckFinding, landed: &Doc<ProfileProgram>) -> Option<RecipeNodeId> {
    Some(match finding.subject {
        FindingSubject::Var(_) => return None,
        FindingSubject::Output { read, .. } => {
            let node = landed
                .operation_of(read)
                .unwrap_or_else(|| unreachable!("a body in pieces is an operation's output"));
            crate::world::original_of(landed, node)
        }
        FindingSubject::Node(node) => node,
        // An overlap's row is the earlier copy's, as a contact's is; the
        // findings beside it are the `⊔`'s whose census decided them, or
        // the body the product slot reads.
        FindingSubject::Census { read } => {
            let node = match &finding.evidence {
                CheckEvidence::Interference { finding } => finding.a.node,
                _ => landed.operation_of(read).unwrap_or_else(|| {
                    unreachable!("a census is taken over an operation's output")
                }),
            };
            crate::world::original_of(landed, node)
        }
        // The earlier copy's, as its gather found it: the row's cells
        // name both.
        FindingSubject::Copies { a, .. } => a.node,
    })
}

/// `finding`'s key, `earlier` those of the report's findings before it.
fn row_key(finding: &CheckFinding, earlier: &[RowKey]) -> RowKey {
    let cells = match &finding.evidence {
        CheckEvidence::UnprovenCoincidence { row, .. } => row.cells.clone(),
        _ => Vec::new(),
    };
    let mut key = RowKey {
        check: finding.check,
        subject: finding.subject.clone(),
        cells,
        nth: 0,
    };
    while earlier.contains(&key) {
        key.nth += 1;
    }
    key
}

/// **The Checks window's rows**, the most severe first
/// ([`check_severity`]), each body spoken from `landed`, each
/// with the acts its finding offers where `current` is the run the
/// report is of ([`crate::recourse::offers`]); none while it is not.
///
/// The report is the landed run's: its placements' ids are spelled in the
/// document that run was over, which the committed one passes while a
/// run is outstanding. `landed` must be that run's document, with the run
/// (`DocSession::landed_pair`): a copy's face is said in its part's words,
/// which the run holds. [`ChecksReport::speaker`] refuses another
/// document, but not another version of this one, since a document's id
/// survives every edit: the landed-against-committed choice is the
/// caller's, and `ViewerApp::checks_window` makes it.
///
/// **A finding is said once.** Where the assertion it carries is drawn
/// as a control, its headline's recourse leaves that act out
/// ([`CheckFinding::headline_beside_its_assertion`]).
pub fn check_rows(
    report: &ChecksReport,
    (landed, evaluation): (&Doc<ProfileProgram>, &Evaluation<f64>),
    current: Option<Current<'_>>,
) -> Vec<CheckRow> {
    check_rows_after(report, (landed, evaluation), current, &[])
}

/// **[`check_rows`], after `before`**, the rows last read: while there is
/// no `current`, a finding that had a row among them keeps the acts it had
/// there, for the window to draw in their place and not to be pressed.
pub fn check_rows_after(
    report: &ChecksReport,
    (landed, evaluation): (&Doc<ProfileProgram>, &Evaluation<f64>),
    current: Option<Current<'_>>,
    before: &[CheckRow],
) -> Vec<CheckRow> {
    let by = report.speaker(landed).within(evaluation);
    let mut keys: Vec<RowKey> = Vec::new();
    let mut rows: Vec<CheckRow> = report
        .findings
        .iter()
        .map(|finding| {
            let key = row_key(finding, &keys);
            keys.push(key.clone());
            // Read off `current` only where the finding is its own.
            let ran = current.and_then(|current| current.finding(finding));
            let stood = before.iter().find(|row| row.key == key);
            let offers = match (ran, current, stood) {
                (Some(ran), ..) => crate::recourse::offers(Failure::Run(ran)).drawn,
                (None, None, Some(stood)) => stood.offers.clone(),
                (None, ..) => Vec::new(),
            };
            // Where the carried assertion is drawn as its control, the
            // headline leaves that act out.
            let headline = if ran.is_some() || !offers.is_empty() {
                finding.headline_beside_its_assertion(by)
            } else {
                finding.headline(by)
            };
            let (select, button) = match finding_node(finding, landed) {
                Some(node) => (
                    Selection::Node(node),
                    crate::nodes::said_in(landed, &pncad::document::sentence!(by.node(node))),
                ),
                None => {
                    let FindingSubject::Var(var) = finding.subject else {
                        unreachable!("only a variable's finding is about no node")
                    };
                    (
                        Selection::Variable(var),
                        crate::nodes::said_in(landed, &by.read(var)),
                    )
                }
            };
            CheckRow {
                key,
                severity: check_severity(finding),
                select,
                button,
                headline,
                cells: coincidence_cells(finding, by, landed),
                whole: finding.whole_above_its_faces(by),
                bounds: overlap_bounds(finding, by, landed),
                offers,
            }
        })
        .collect();
    // Stable, so findings of one severity keep the registry's order.
    rows.sort_by_key(|row| core::cmp::Reverse(row.severity));
    rows
}

/// **One row of what the selection says about placements**
/// ([`placement_offers`]): the fact it states, and the step beside it.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacementOffer {
    /// The fact: "bracket (2 copies) copies B, which this body is built
    /// on".
    pub said: String,
    /// The button's label: "Re-point bracket onto G".
    pub label: String,
    /// What the button does.
    pub op: SessionOp,
}

/// **What the selection says about the copies it is on or built on, and
/// the steps it offers** (Ev, PR 6353 and PR 6915), read off the
/// committed document, one row per fact:
/// - a pick on a placed copy, or a body built on one, is said to be on
///   that placed copy, with a button to its original body
///   ([`crate::world::built_on_copy`]);
/// - a body that reads, at any depth, as a body, one that placements
///   read through a source says so of each source, with a button that
///   redefines the source onto it (`bracket = G`;
///   [`crate::world::repoint_offer`], [`SessionOp::RepointPlacements`]).
///   A source defined as another source follows it and has no row.
///
/// Both read off one walk ([`crate::world::placement_reading`]).
pub fn placement_offers(
    doc: &Doc<ProfileProgram>,
    standing: &crate::world::RunStanding,
    node: RecipeNodeId,
    tol: pncad::geom_core::Tol,
) -> Vec<PlacementOffer> {
    let by = Speaker::of(doc);
    let offer = match crate::world::placement_reading(doc, standing, node, tol) {
        None => return Vec::new(),
        Some(crate::world::PlacementReading::Offer(offer)) => offer,
        Some(crate::world::PlacementReading::OnCopy { copy, original }) => {
            // A copy with no label is said as the copy it is, its source
            // included; a label says neither.
            let unlabelled = crate::nodes::named_as_copy(doc, copy).filter(|_| copy != node);
            let said = if let Some(of) = unlabelled {
                format!(
                    "on {}: it belongs to that {} alone",
                    crate::nodes::name_of(doc, copy),
                    if of.pattern { "pattern" } else { "copy" }
                )
            } else if let Some(of) = crate::nodes::named_as_copy(doc, node).filter(|_| copy == node)
            {
                format!(
                    "{}: a feature on it belongs to this {} alone",
                    crate::nodes::name_of(doc, node),
                    if of.pattern { "pattern" } else { "copy" }
                )
            } else if copy == node {
                format!(
                    "a placed copy of {}: a feature on it belongs to this copy alone",
                    crate::nodes::said_in(doc, &pncad::document::sentence!(by.node(original)))
                )
            } else {
                format!(
                    "on the placed copy {} of {}: it belongs to that copy alone",
                    crate::nodes::said_in(doc, &pncad::document::sentence!(by.node(copy))),
                    crate::nodes::said_in(doc, &pncad::document::sentence!(by.node(original)))
                )
            };
            return vec![PlacementOffer {
                said,
                label: format!(
                    "Go to the original body, {}",
                    crate::nodes::said_in(doc, &pncad::document::sentence!(by.node(original)))
                ),
                op: SessionOp::Follow(crate::session::Selection::Node(original)),
            }];
        }
    };
    offer
        .rows
        .into_iter()
        .map(|row| {
            let said = repointed(by, doc, row.source, &row.placements);
            PlacementOffer {
                said: if said.says_its_source {
                    format!("{} copies a body this one is built on", said.counted)
                } else {
                    format!(
                        "{} copies {}, which this body is built on",
                        said.counted,
                        crate::nodes::said_in(doc, &pncad::document::sentence!(by.read(row.body)))
                    )
                },
                label: repoint_label(
                    &said.named,
                    &crate::nodes::said_in(doc, &pncad::document::sentence!(by.node(node))),
                ),
                op: SessionOp::RepointPlacements {
                    source: row.source,
                    onto: node.into(),
                },
            }
        })
        .collect()
}

/// **The source a re-point redefines, as the offer's sentence and a
/// re-point button say it** ([`repointed`]).
struct Repointed {
    /// In the sentence: `bracket (2 copies)`, or, for an anonymous
    /// source, `the copy C1`, or `the copy of B` where the copy has no
    /// label.
    counted: String,
    /// On the button: `bracket`, `the copy C1` or `the copy of B`.
    named: String,
    /// Whether the words name the body copied already.
    says_its_source: bool,
}

/// [`Repointed`] of `source`, which `placements` read.
fn repointed(
    by: Speaker<'_>,
    doc: &Doc<ProfileProgram>,
    source: pncad::document::VarId,
    placements: &[RecipeNodeId],
) -> Repointed {
    match doc.var_name(source) {
        Some(name) => {
            let count = placements.len();
            let plural = if count == 1 { "y" } else { "ies" };
            Repointed {
                counted: format!("{name} ({count} cop{plural})"),
                named: name.to_string(),
                says_its_source: false,
            }
        }
        None => {
            let unlabelled = placements
                .first()
                .is_some_and(|&copy| crate::nodes::named_as_copy(doc, copy).is_some());
            let copy = placements
                .first()
                .map_or_else(|| by.read(source), |&copy| sentence!(by.node(copy)));
            let named = crate::nodes::said_in(
                doc,
                &if unlabelled {
                    copy
                } else {
                    sentence!("the copy ", copy)
                },
            );
            Repointed {
                counted: named.clone(),
                named,
                says_its_source: unlabelled,
            }
        }
    }
}

/// **The one verb of a re-point button**: "Re-point bracket onto G".
fn repoint_label(what: &str, onto: &str) -> String {
    format!("Re-point {what} onto {onto}")
}

/// What a re-point button with no body to re-point onto says it waits for.
pub const SELECT_A_BODY_TO_RE_POINT_ONTO: &str = "select the body it should copy";

/// **A re-point button of a named source's row or a placement's "copy
/// of" row** ([`repoint_button`]): its label, and what it does or why it
/// is disabled.
#[derive(Debug, Clone, PartialEq)]
pub struct RepointButton {
    /// "Re-point bracket onto G", in the offer's verb; "Re-point
    /// bracket…" while no body is selected to re-point onto.
    pub label: String,
    /// The re-point, or why it is disabled: the refusal's own words, or
    /// [`SELECT_A_BODY_TO_RE_POINT_ONTO`] with no body selected, or a
    /// copy this source makes.
    pub op: Result<SessionOp, String>,
}

/// **The button that re-points `source` onto the selected body `onto`**
/// ([`SessionOp::RepointPlacements`]), asking the check the offer's rows
/// ask ([`crate::world::repoint_check`]), so a re-point the offer withholds
/// is a disabled button here, saying why. `None` where `source` reads
/// that body already: the re-point would change nothing.
pub fn repoint_button(
    doc: &Doc<ProfileProgram>,
    source: pncad::document::VarId,
    onto: Option<RecipeNodeId>,
    tol: pncad::geom_core::Tol,
) -> Option<RepointButton> {
    let by = Speaker::of(doc);
    let placements = doc.placements_of_var(source);
    let said = repointed(by, doc, source, &placements);
    // The copy itself is selected as its editor opens: it is what would
    // be re-pointed, and no answer to what onto.
    let Some(node) = onto.filter(|node| !placements.contains(node)) else {
        return Some(RepointButton {
            label: format!("Re-point {}…", said.named),
            op: Err(SELECT_A_BODY_TO_RE_POINT_ONTO.to_owned()),
        });
    };
    let read = doc.through_sources(source);
    if read.at.is_empty() && crate::world::read_var(doc, &node.into()) == Some(read.read) {
        return None;
    }
    Some(RepointButton {
        label: repoint_label(
            &said.named,
            &crate::nodes::said_in(doc, &pncad::document::sentence!(by.node(node))),
        ),
        op: crate::world::repoint_check(doc, source, node, tol)
            .map(|()| SessionOp::RepointPlacements {
                source,
                onto: node.into(),
            })
            .map_err(|refusal| crate::shown(&refusal)),
    })
}

/// **What the chrome badges about the δ the display budget chose**,
/// and `None` the moment the user picks their own.
///
/// Shown while the δ on screen is the one the budget CHOSE when the
/// document opened. A read of held state, like its sibling badges,
/// which is why it is a badge and not a line: "this δ was chosen for
/// you" has to outlive a mouse drag.
///
/// [`Tone::Advisory`] — a δ chosen by the budget is a report, and the
/// remedy, if a reader wants one, is the δ field beside it.
///
/// **Both halves of the `None` are here**: a δ the user set
/// ([`crate::scene::FittedDelta`] absent) and a fit with nothing to
/// say (`wording` absent, which is a fit that did not move δ). The
/// second was a second condition at the call site.
///
/// **The δ is rendered, not formatted**, in `unit` — the working
/// notation's length unit
/// ([`crate::scene::DisplayTolerance::render_in`]). The badge's whole
/// sentence is which δ the picture is at, and the δ it announces is the
/// budget's own choice — `constant / TRIANGLE_BUDGET`, a quotient with
/// no short spelling — so a fixed precision would read it as zero. A
/// label wide enough for the render is the price, and a badge is a
/// label rather than a fixed-width field.
pub fn delta_badge(fitted: Option<&FittedDelta>, unit: LengthUnit) -> Option<Badge> {
    let fitted = fitted?;
    let wording = fitted.wording(unit)?;
    Some(
        Badge::read(
            Subject::Display,
            format!(
                "δ {} {} chosen",
                fitted.delta.render_in(unit),
                unit.symbol()
            ),
            Tone::Advisory,
        )
        .detailed(wording),
    )
}

/// **Where the chrome reports a gather refusal**, and whether it is a
/// refusal at all — the whole of what this crate decides about a
/// [`ProductError`], and the answer [`product_badge`] gates on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BadgeSite {
    /// This frame badges it: a gather-level fault no per-node badge
    /// can carry — a graft the kernel
    /// refused, a validity verdict on the assembled product, an
    /// evaluation of the wrong document.
    Frame,
    /// The node's status carries it AT the node, with the typed cause,
    /// so the frame stays silent.
    NodeStatus,
    /// No channel at all, because the class is one
    /// [`ProductErrorKind::means_no_body`] claims. What that means
    /// about the document is stated there and nowhere else.
    NotAFault,
}

/// Which channel reports a refusal of this class, if any. The at-rest
/// badge ([`at_rest_badge`]) is not one: it reads the at-rest check, which
/// never runs on a product that did not gather.
///
/// **The local policy is the three the node rows own.**
/// [`crate::nodes::RowStatus`] has exactly three non-`Ok` states —
/// `Failed`, `Poisoned`, `Unevaluated` — and
/// [`ProductErrorKind::ReadFailed`], [`ProductErrorKind::ReadPoisoned`]
/// and [`ProductErrorKind::UnknownNode`] — the classes of
/// [`ProductError::Read`], by the read's standing — are those same
/// three states seen from the gather.
/// [`ProductErrorKind::StrandedProduct`] is the first of them seen
/// from the recipe: a product read whose body is gone reads nothing,
/// and its node's row is `Failed` on that unresolved read. That count is a MEASUREMENT of another module's enum,
/// so it does not stand on this `match` being exhaustive:
/// `the_tree_still_has_exactly_the_three_states_this_policy_pairs_with`
/// is its guard, and a fourth non-`Ok` state reds there. A node's
/// status badges each AT the node and carries the typed cause with it, and a
/// node that failed on its own account is already named on the toolbar
/// by [`failed_badge`], as a link to that node; a product badge would
/// be a second, wordier copy of the same failure, and its words are the
/// node's status's. The rows' own tone goes further:
/// [`crate::nodes::RowStatus::tone`] makes a poisoned row
/// [`Tone::Advisory`], reserving [`Tone::Actionable`] for the row a
/// reader can act on, and the graph and the node's status draw that
/// value; a badge
/// shouting about the same poisoning would have the chrome saying both
/// things at once. That is a decision about THIS chrome and not a
/// classification of the refusal, which is why it is decided here.
///
/// **Whether what is left is a fault at all is not this crate's to
/// decide**, and it is not re-derived here:
/// [`ProductErrorKind::means_no_body`] is that reading's one home, and
/// the classes it claims reach [`BadgeSite::NotAFault`] through the
/// call rather than by being named again. Such a document's product is
/// said by the toolbar's standing entry ([`product_entry`]), quietly.
///
/// They are asked in that order because they are independent, which
/// is what [`ProductErrorKind::means_no_body`]'s contract says a
/// `false` does and does not appoint: a class a node's status already badges
/// is the status's, whichever way the cited rule answers it.
///
/// **The match does not hold the citation live.** Moving
/// [`ProductErrorKind::EmptyProduct`] into the first arm would leave a
/// call that can never answer `true` — a dead citation, which nothing
/// reds on and only
/// `the_gather_verdict_badges_only_the_faults_nothing_else_carries`
/// catches.
fn badge_site(kind: ProductErrorKind) -> BadgeSite {
    match kind {
        ProductErrorKind::ReadFailed
        | ProductErrorKind::ReadPoisoned
        | ProductErrorKind::UnknownNode => BadgeSite::NodeStatus,
        ProductErrorKind::EvaluationOfAnotherDocument
        | ProductErrorKind::EmptyProduct
        | ProductErrorKind::StrandedProduct
        | ProductErrorKind::ProductOutsideWorld
        // The node the slot reads evaluated (a split whose yielded half
        // holds an empty member's half, or a family that is no one
        // value); the read alone refuses, so no node's status has it to badge.
        | ProductErrorKind::ReadRefused
        | ProductErrorKind::Frame
        | ProductErrorKind::Graft
        | ProductErrorKind::ProductInvalid
        | ProductErrorKind::ContactLineage => {
            if kind.means_no_body() {
                BadgeSite::NotAFault
            } else {
                BadgeSite::Frame
            }
        }
    }
}

/// **What the chrome badges about the landed product**, and `None`
/// when there is nothing to say. Its nodes are said as `doc` holds
/// them: the landed document the gather was taken of.
///
/// The gather's verdict is a READ: computed once for a landed pair,
/// held by the session, and consulted by a reader deciding what to do
/// about the product on screen. It is not the outcome of anything the
/// reader just did — the frame an Open lands on is exactly the frame
/// that also re-frames the camera, so the line is the one place a
/// fault raised by a landing cannot survive the landing.
///
/// **Its meaning is in its own words.** It is [`Tone::Actionable`],
/// the tone the at-rest refusal and the failed nodes already carry,
/// and that tone's stated contract is that no MEANING rests on its
/// colour — every badge using it says its own words, and the colour
/// carries only salience. This badge satisfies it,
/// because [`ProductError`]'s sentence opens every arm with
/// "product: ".
///
/// It is **not** simply louder than the line it left, and the argument
/// must not lean on that: chromatically it is far more salient than an
/// uncoloured label, and in LUMINANCE contrast it is lower in both
/// palettes. What justifies the home is the channel test — this is a
/// read the reader consults, not an outcome they provoked — and what
/// justifies the colour is that it is the spelling its sibling badges
/// already use for a verdict a reader may need to act on.
///
/// # The arms that stay silent, and why
///
/// [`badge_site`] decides it: a
/// refusal another channel already carries, and a class that is no
/// fault at all, are both `None` here, and the argument for each is
/// there. What is left is what this channel is FOR — the
/// gather-level faults no per-node badge can carry.
pub fn product_badge(fault: Option<&ProductError>, doc: &Doc<ProfileProgram>) -> Option<Badge> {
    fault
        .filter(|fault| badge_site(fault.kind()) == BadgeSite::Frame)
        .map(|fault| Badge::read(Subject::Document, fault.spoken(doc), Tone::Actionable))
}

/// **What the chrome badges about the nodes that failed on their own
/// account**: each row drawn `Failed`
/// ([`crate::nodes::failed_rows`], the graph's own reading, not a second
/// one), named as a link to its node, every one of them; `None` while
/// the landed run failed nothing, or before a run has landed.
///
/// It says WHERE, never what: the failure's words are its node's
/// status (`crate::pane::status`), and following a name selects the
/// node, which opens that status and brings its row on screen.
/// A row a failure merely reached (`Poisoned`) is not named — it points
/// at a named one. Every failure is named rather than the first and a
/// count, because a tooltip cannot hold a link.
///
/// [`Tone::Actionable`]: the row can be scrolled out of sight while the
/// failure takes geometry out of the picture, and this is the part of a
/// failure that is always on screen. A read of the landed run, so it
/// stands until a run lands without the failure, on Open included.
pub fn failed_badge(landed: Option<(&Doc<ProfileProgram>, &Evaluation<f64>)>) -> Option<Badge> {
    let (doc, evaluation) = landed?;
    let failed = crate::nodes::failed_rows(doc, evaluation);
    if failed.is_empty() {
        return None;
    }
    let by = landed_speaker(landed);
    let names = failed
        .into_iter()
        .map(|node| pncad::document::sentence!(by.node(node)));
    Some(Badge::read(
        Subject::Document,
        pncad::document::sentence!("failed: ", Sentence::joined(names, ", ")),
        Tone::Actionable,
    ))
}

/// **What the chrome badges about the scene the picture is drawn
/// from**, and `None` while the last rebuild stands.
///
/// A read of held state: `ViewerApp` keeps the refusal until a rebuild
/// succeeds, and draws nothing meanwhile — never the picture from before
/// the refusal — so the viewport is empty for exactly as long as this is
/// `Some`.
/// It was a line message, where an accepted act's
/// [`RankedVerdict::Clear`] swept it off a picture that had not been
/// rebuilt and the line then said nothing about a scene it still could
/// not build.
///
/// [`Tone::Actionable`]: it is the picture declining to follow the
/// document, and the reader is the only one who can answer it. The
/// error's own words, behind this badge naming itself.
pub fn scene_badge(error: Option<&SceneError>) -> Option<Badge> {
    error.map(|error| {
        Badge::read(
            SceneError::SUBJECT,
            format!("scene: {}", crate::shown(error)),
            Tone::Actionable,
        )
    })
}

/// **What the chrome badges about the pick-index seam**: a refusal of
/// the whole index the cache holds, or the drawn copies the index it
/// holds could not draw that nothing else reports; `None` when there is
/// neither.
///
/// Both are [`Tone::Actionable`], in their own words. The cache holds
/// its refusal under its one-attempt-per (generation, δ) policy and its
/// index until the next attempt, so the badge stands for exactly as
/// long as what it reads. Nodes are said from the landed document, the
/// one the index was built against.
///
/// It says the SEAM refused. What a pick against a missing index gets
/// is [`unindexed_refusal`], on the line, because that is an outcome —
/// the two carry one subject and neither states it ([`SeamSubject`]).
///
/// **A whole refusal is a fault of the index itself** (its id map, a
/// body drawn twice, names of another document): nothing is drawn or
/// picked until an index builds, and the label says so.
///
/// **An undrawn copy is badged only when no node row reports it.** A
/// copy whose node's row is `Failed` or `Poisoned`
/// ([`crate::nodes::cause_row`]) has no value, so nothing of it can be
/// drawn, and that row is the notice; this badge adds nothing to it. A
/// copy with a value that could not be drawn — not a body, no such
/// body, a tessellation or indexing refusal — and a copy with no value
/// whose standing names no failed row (a run that never
/// reached it) are on screen nowhere else, so each is said here, naming
/// the copy. The label carries the first; the tooltip carries every one.
pub fn index_badge(
    error: Option<&PickIndexError>,
    index: Option<&PickIndex>,
    landed: Option<(&Doc<ProfileProgram>, &Evaluation<f64>)>,
) -> Option<Badge> {
    let by = landed_speaker(landed);
    if let Some(error) = error {
        let said = Said(error, by);
        return Some(Badge::read(
            PickIndexError::SUBJECT,
            pncad::document::sentence!(
                "pick index: ",
                said,
                " — nothing is drawn or picked until the index builds"
            ),
            Tone::Actionable,
        ));
    }
    let unreported: Vec<Sentence> = index?
        .undrawn()
        .iter()
        .filter(|copy| {
            landed.is_none_or(|(_, evaluation)| {
                crate::nodes::cause_row(copy.node(), evaluation).is_none()
            })
        })
        .map(|copy| Said(copy, by).sentence())
        .collect();
    let first = unreported.first()?;
    let label = match unreported.len() {
        1 => pncad::document::sentence!("picture: ", first),
        n => pncad::document::sentence!(
            "picture: ",
            first,
            format_args!(" (and {} more copies not drawn)", n - 1)
        ),
    };
    let detail = unreported
        .iter()
        .map(|said| crate::nodes::said_landed(landed.map(|(doc, _)| doc), said))
        .collect::<Vec<_>>()
        .join("\n");
    Some(Badge::read(UndrawnBody::SUBJECT, label, Tone::Actionable).detailed(detail))
}

/// **The speaker for a value built from the landed run**: each node as
/// the landed document holds it, each name within its evaluation's
/// tables — and each node by its tag where nothing has landed.
pub fn landed_speaker<'a>(
    landed: Option<(&'a Doc<ProfileProgram>, &'a Evaluation<f64>)>,
) -> Speaker<'a> {
    // docless-speaker: admitted — `refusal_message_untargeted` and `frame_status_untargeted` for a
    // refusal no document on screen raised; two maintenance notices whose mentions were spoken by
    // the document that raised them; `landed_speaker` with nothing landed, for a value built from
    // no run; and a value spelled in another document than the landed one, whose nodes this
    // document does not hold
    landed.map_or(Speaker::TAG, |(doc, evaluation)| {
        Speaker::of(doc).within(evaluation)
    })
}

/// **What the chrome badges about a camera that cannot be
/// projected**, and `None` while the view matrix forms.
///
/// [`Subject::Camera`] ([`SeamSubject`]) and a badge: the two answers
/// are to different questions. It is read from the camera and the
/// viewport it is drawn into, both held, and it is true on every frame
/// until the camera moves somewhere a projection can be formed from —
/// which is also the event its subject names.
///
/// **What the line could not do with it.** The status line is painted
/// in the toolbar, EARLIER in the same frame's `ui` than the pane that
/// writes this, and `perform_batch` runs after both — so the sentence
/// was never drawn on the frame it was written, and on a frame whose
/// batch acted cleanly `RankedVerdict::Clear` wiped it before any
/// frame could draw it. The chrome then said nothing about a picture
/// it could not draw, for as long as the user kept acting. A badge is
/// read where it is drawn, so no ordering decides whether it appears.
///
/// The clean fold's `Expire(Camera)` was NOT what silenced it: both
/// `land` calls run earlier in the same `viewport_ui` invocation,
/// which rewrote the refusal after the expiry.
pub fn projection_badge(error: Option<&CameraError>) -> Option<Badge> {
    error.map(|error| {
        Badge::read(
            CameraError::SUBJECT,
            format!("projection: {error}"),
            Tone::Actionable,
        )
    })
}

/// **What the chrome badges about committed outlines the viewport draws
/// nothing of**, and `None` when it drew every one.
///
/// A profile or a path is drawn from its value at the display
/// tolerance, or where it failed from what its evaluation kept,
/// and what empties it is a point the flattener cannot
/// compute — a vertex's own position, an arc's frame, or a point along
/// an arc (`crate::sketch::committed`) — a fact about the document at
/// this tolerance, so the subject is the document and the tone
/// [`Tone::Advisory`]: there is no camera move that brings it back.
///
/// **What it does not do is HOLD.** The three display seams above
/// keep a refusal until the seam succeeds; this is a per-frame count
/// its writer re-takes, zeroed by the frame entry point
/// (`<crate::app::ViewerApp as eframe::App>::ui`) before the panes
/// draw whether or not the viewport is one of them. So it needs no
/// sweeper, which is the defect
/// `work/vseam/projection-fault-has-no-sweeper.md` records against the
/// field beside it. It outlives the view it describes by exactly one
/// frame: the toolbar draws BEFORE the panes, so on the frame the
/// viewport stops drawing this badge paints the count the previous
/// frame made, and the zero written after that frame's panes takes it
/// on the next.
pub fn outlines_badge(undrawn: usize) -> Option<Badge> {
    (undrawn > 0).then(|| {
        let noun = if undrawn == 1 { "outline" } else { "outlines" };
        Badge::read(
            Subject::Document,
            format!("outlines: {undrawn} {noun} with a point the viewport cannot draw"),
            Tone::Advisory,
        )
    })
}

/// **A value whose ids are spelled in one document, carried past the
/// frame that made it.** Ids are not document-scoped, so the frame that
/// draws it speaks its nodes only from that document
/// ([`Spelled::speaker`]); by its tag from any other, or when no
/// document was landed where it was made.
#[derive(Clone, Debug, PartialEq)]
pub struct Spelled<T> {
    /// The document whose ids `value` is spelled in.
    pub doc: Option<DocumentId>,
    /// The value.
    pub value: T,
}

impl<T> Spelled<T> {
    /// `value`, spelled in `landed`, the landed document where it was
    /// made.
    pub fn in_landed(value: T, landed: Option<&Doc<ProfileProgram>>) -> Self {
        Self {
            doc: landed.map(Doc::id),
            value,
        }
    }

    /// Who says `value`'s nodes when `landed` is the landed document
    /// now: that document if it is the one `value` is spelled in, the
    /// tag otherwise.
    pub fn speaker<'a>(&self, landed: Option<&'a Doc<ProfileProgram>>) -> Speaker<'a> {
        match landed {
            Some(doc) if self.doc == Some(doc.id()) => Speaker::of(doc),
            // docless-speaker: admitted — `refusal_message_untargeted` and
            // `frame_status_untargeted` for a refusal no document on screen raised; two maintenance
            // notices whose mentions were spoken by the document that raised them; `landed_speaker`
            // with nothing landed, for a value built from no run; and a value spelled in another
            // document than the landed one, whose nodes this document does not hold
            Some(_) | None => Speaker::TAG,
        }
    }
}

/// **What the chrome badges about a held edge set whose body the index
/// cannot wholly name**, and `None` while it can, or while nothing is
/// held.
///
/// The held mark lights the drawn edges whose names a tool holds
/// ([`crate::marks::HeldEdges::mark`]), and a drawn edge with no name
/// cannot be told held or not, so the mark may be short by it. This is
/// what says so. Per-frame and unlatched, for [`outlines_badge`]'s
/// reasons: the viewport writes it from the marks it composes. The
/// refusal is the naming layer's bug report, which no reader can act
/// on, so [`Tone::Advisory`]; its subject is the document's
/// (`SeamSubject for EdgeNamesRefused` says why).
///
/// The refusal was made by the last frame's viewport, so its node is
/// said from `landed` only while that is the document it is spelled in
/// ([`Spelled`]): an `Open` between the two frames would otherwise say
/// one document's id as another's node.
pub fn held_edges_badge(
    refused: Option<&Spelled<EdgeNamesRefused>>,
    landed: Option<&Doc<ProfileProgram>>,
) -> Option<Badge> {
    refused.map(|refused| {
        Badge::read(
            EdgeNamesRefused::SUBJECT,
            pncad::document::sentence!(
                "held edges: the mark may leave some out — ",
                Said(&refused.value, refused.speaker(landed))
            ),
            Tone::Advisory,
        )
    })
}

/// **What the chrome badges about a store that keeps nothing**, and
/// `None` while preferences are kept.
///
/// **A badge, by the provenance rule**, and by the same argument Ev
/// ruled on for the absent file chooser (#2275, 2026-09-10): the store's usability is
/// settled when the store is built and true for the whole run, so the
/// sentence exists on a frame where nobody acted. That is a read of
/// held state a reader consults, and a whole-run environmental fact
/// has no correct sentence on a line that carries one frame's news.
/// What DOES belong on the line is [`store_refusal`] — a write that
/// was attempted and failed, which is an outcome and which a store
/// that keeps nothing never produces.
///
/// [`Subject::Preferences`], the settings and the file they are kept
/// in: the event that would make this the wrong answer is a write of
/// that file, and a store this badge is drawn for is one no write ever
/// reaches. It is [`Tone::Advisory`] and the tone is the whole of the
/// judgement here — the theme still applies on screen, nothing in the
/// session can give the store somewhere to write, and so there is
/// nothing for a reader to act on. It is a [`Affordance::Read`] label
/// for the same reason: there is no window of findings behind it.
///
/// The words are [`Unusable`]'s own, rendered unaltered; the
/// "preferences: " opening is this badge naming itself, as its
/// siblings do.
pub fn prefs_badge(unusable: Option<&Unusable>) -> Option<Badge> {
    unusable.map(|unusable| {
        Badge::read(
            Subject::Preferences,
            format!("preferences: {unusable}"),
            Tone::Advisory,
        )
    })
}

/// What the toolbar has to say about work the picture is waiting on.
///
/// **One state, not a badge per seam.** The chrome had three
/// conditions and grew a fourth when the pick index moved onto its own
/// seam; expressing that as a second `if` beside the first would have
/// given the toolbar two indicators that can both be lit, for one
/// wait, with no rule anywhere saying which the reader should believe.
/// The rule is here instead, and it is a total function of what the
/// session owes and what the index seam is doing.
///
/// **Two of its names are [`Outstanding`]'s, because they are the same
/// facts.** `Progress::Evaluating` holds exactly when
/// `Outstanding::Evaluating` does, `Progress::Canceling` exactly when
/// `Outstanding::Canceling` does, `Progress::Canceled` exactly when
/// `Outstanding::Canceled` does, and `Progress::Exhausted` exactly when
/// `Outstanding::Exhausted` does; `Current` is the one session
/// state the index seam splits, into [`Self::Indexing`] and no state
/// at all. Where two vocabularies share a spelling for two meanings
/// the spelling is the defect, and [`RankedVerdict`] exists to remove
/// one; here a second spelling would be the defect, telling a reader
/// the states differ where they do not. Nor is this [`Outstanding`]
/// beside an [`IndexSeam`]: an evaluation outranks the index build
/// behind it, so the ten pairs are eight states, and the two pairs the
/// chrome does not tell apart have no variant to be drawn from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    /// A run is in flight: the picture is older than the document and
    /// someone is doing something about it. How far it has come, where
    /// something of it was seen ([`how_far_line`] says it).
    Evaluating(Option<RunFar>),
    /// The run was told to stop, and the operation it is in goes on to its
    /// end ([`Outstanding::Canceling`]): work that is still being done, and
    /// that no button stops.
    Canceling,
    /// The picture is older than the document and **no EVALUATION is
    /// running** — what a cancel leaves behind. A spinner over that
    /// alone would be a lie about work nobody is doing.
    ///
    /// `index` is whether a seam BELOW the evaluation is nonetheless
    /// busy — an index build, or the display fit the index waits on —
    /// and it is carried here rather than answered by a second
    /// indicator because this is the one state where the seams
    /// disagree about whether anything is happening: a build submitted
    /// before the cancel is still running, and it will change the
    /// picture. The rule the payload buys is **the spinner follows the
    /// work, never the name** — so a canceled evaluation with a live
    /// index build spins, and the status line's own *still being
    /// indexed* refusal agrees with the toolbar instead of describing
    /// the same moment a second way.
    Canceled {
        /// Whether an index build is on its way behind the cancel.
        index: IndexSeam,
    },
    /// [`Self::Canceled`]'s state, reached because the run ran out of
    /// its member budget rather than by a cancel
    /// ([`Outstanding::Exhausted`]): the recourse is a smaller count,
    /// not a re-evaluation.
    Exhausted {
        /// Whether an index build is on its way behind the run.
        index: IndexSeam,
        /// Where the run ran out.
        out: crate::session::OutOfBudget,
    },
    /// The document is evaluated and its index is being built: the
    /// picture is the last one that finished, and picks are refused
    /// until this lands ([`crate::pickcache::unindexed`]).
    Indexing,
}

/// The one state, from what the session owes and what the index seam
/// is doing ([`crate::pickcache::PickCache::index_seam`]).
///
/// **Evaluation outranks indexing**, because an index built for a
/// generation the session has already moved past is about to be
/// discarded by [`crate::pickcache::PickCache::land`] anyway — restart
/// without cancel means both can be in flight at once, and naming the
/// index build there would tell a reader the wait was nearly over when
/// a whole evaluation is still ahead of it.
pub fn progress(outstanding: Outstanding, index: IndexSeam) -> Option<Progress> {
    match (outstanding, index) {
        (Outstanding::Evaluating(far), _) => Some(Progress::Evaluating(far)),
        (Outstanding::Canceling, _) => Some(Progress::Canceling),
        (Outstanding::Canceled, index) => Some(Progress::Canceled { index }),
        (Outstanding::Exhausted(out), index) => Some(Progress::Exhausted { index, out }),
        (Outstanding::Current, IndexSeam::Building) => Some(Progress::Indexing),
        (Outstanding::Current, IndexSeam::Idle) => None,
    }
}

/// **How far a run of `doc` has come, in words**: the features settled of all
/// there are and, where `named`, the one being worked out, by the name that
/// the recipe graph gives it, with how many more are worked out beside it.
#[must_use]
pub fn how_far_line(doc: &Doc<ProfileProgram>, far: RunFar, named: bool) -> String {
    let pncad::document::HowFar { settled, of } = far.count;
    let features = if of == 1 { "feature" } else { "features" };
    let done = format!("{settled} of {of} {features} done");
    let Some(at) = far.at.filter(|_| named) else {
        return done;
    };
    let at = crate::nodes::name_of(doc, at);
    match far.beside {
        0 => format!("{done}, working out {at}"),
        more => format!("{done}, working out {at} and {more} more"),
    }
}

/// What [`how_far_line`]'s count counts, said on hover.
pub const HOW_FAR_COUNTS: &str = "Every feature of the document counts once, a pattern too, \
     however long it takes, and a space does not count. One that is refused is done, and so is one \
     that an edit left as it was.";

/// **Whether a folded event stream is a camera event at all**: it
/// applied a camera operation, refused one, or both — a fold stops at
/// its first refusal and keeps what it applied before it
/// ([`Folded::applied`] is a prefix of the input). So `true` does not
/// say whether the camera moved: a fold whose FIRST operation refused
/// moved nothing, and one that refused later moved as far as it got.
///
/// The stream carries cursor events too, and a stream that denotes no
/// camera operation is not a camera event.
///
/// **What this buys is a statement, not a fix.** It once stopped an
/// erasure: landing a no-op fold cleared the status line on every frame
/// the pointer was inside the viewport. [`fold_status`] closed that at
/// the other end, so the guard is now near-redundant behaviourally —
/// it saves one call and a `Camera` copy. It is kept because
/// [`crate::pane::viewport::land`] is where a camera event becomes
/// application state — the camera the fold reached, and the refusal
/// that stopped it — and calling it on frames with no camera event
/// hands any writer later added to it per-frame behaviour nobody asked
/// for.
pub fn folded_is_a_camera_event(folded: &Folded) -> bool {
    !folded.applied.is_empty() || folded.refused.is_some()
}

/// **The two channels, as policy over values.**
///
/// Both rules this module states about the chrome are silent when they
/// break: a cleared line looks exactly like a line nobody wrote to,
/// and a fault with no home looks exactly like a document with no
/// fault.
///
/// Everything here is a pure function of a value, and the values are
/// built by hand — `frame` is a vocabulary, so it is read and tested
/// with no session and no window in existence
/// (`crates/viewer/README.md`). The other half, where a real fold meets
/// a real landing, is `pane::viewport`'s: that is the driver, and the
/// rows that need one live there.
#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]

    use super::*;

    use bvh::Aabb;
    use pncad::document::{NodeStanding, RecipeNodeId, SpokenNode};

    /// A document holding no node, so every node a badge names is said
    /// by its tag.
    fn empty_doc() -> Doc<ProfileProgram> {
        Doc::empty_derived("frame-tests", pncad::geom_core::Tol::witness())
    }

    use crate::camera::{Camera, CameraOp, CameraOpError};
    use crate::display::{AdmissionFault, Held};
    use crate::nodes::RowStatus;

    /// A run of `doc`.
    fn evaluated(doc: &Doc<ProfileProgram>) -> Evaluation<f64> {
        editor_core::test_support::evaluate::<f64>(
            doc,
            None,
            &pncad::document::CancelToken::new(),
            &pncad::document::EvalOptions::default(),
            pncad::geom_core::Tol::witness(),
        )
    }

    /// **One unproven coincidence between `cells`, about `subject`,
    /// reported over `doc`**: the Checks window's rows are read from
    /// this. Built by hand, the one fixture here that does: a run of the
    /// checks leaving a coincidence unproven needs a geometry that does,
    /// and a row's cells are all `coincidence_cells` reads of it.
    fn coincidence_report(
        doc: &Doc<ProfileProgram>,
        subject: RecipeNodeId,
        cells: Vec<NamedCell>,
    ) -> ChecksReport {
        let row = editor_core::coincide::NamedCoincidence {
            cells,
            relation: topo::Relation::SameOpposite,
            site: topo::DecisionSite::PlaneLadder,
            margin: geom_core::predicate::MarginDiag::value(0.0),
            discharge: topo::Discharge::Numeric,
            origin: editor_core::coincide::RowOrigin::Node,
        };
        let residual = editor_core::coincide::Residual {
            constructions: Vec::new(),
            replay: editor_core::coincide::Unreplayed::Refused,
            axes: None,
            untried: Vec::new(),
        };
        ChecksReport {
            document: doc.id(),
            findings: vec![CheckFinding {
                check: pncad::document::CheckId::UnprovenCoincidence,
                subject: FindingSubject::Node(subject),
                evidence: CheckEvidence::UnprovenCoincidence {
                    row: Box::new(row),
                    residual: Box::new(residual),
                    recourse: editor_core::coincide::Recourse::Assert,
                    restated: Vec::new(),
                    quieting: None,
                },
                quiet: None,
            }],
            skipped: Vec::new(),
            pending: Vec::new(),
        }
    }

    /// **A row between a part's pieces selects what this document
    /// holds**: its copies are the part's reads, which `landed` does not
    /// resolve, so the row's button selects the node the copy was found
    /// at and each cell the instance it entered through.
    #[test]
    fn a_checks_row_between_a_parts_pieces_selects_its_nodes() {
        let tol = pncad::geom_core::Tol::witness();
        let (doc, block, boss) = crate::test_support::boss_on_block("part-row", tol);
        let foreign = |n: u32| pncad::document::VarId::new(9_000 + n, 0x5eed);
        assert!(
            doc.operation_of(foreign(0)).is_none() && doc.operation_of(foreign(1)).is_none(),
            "premise: the part's reads are none of this document's"
        );
        let copy = |n: u32| pncad::document::CopyRef {
            var: foreign(n),
            member: 0,
            node: block,
            through: Some(boss),
        };
        let name = pncad::prelude::StableName {
            kind: EntityKind::Face,
            node: block,
            path: Vec::new(),
        };
        let cell = |n| NamedCell::Entity {
            input: foreign(n),
            name: name.clone(),
        };
        let mut report = coincidence_report(&doc, block, vec![cell(0), cell(1)]);
        report.findings[0].subject = FindingSubject::Copies {
            a: copy(0),
            b: copy(1),
        };
        let rows = check_rows(&report, (&doc, &evaluated(&doc)), None);
        assert_eq!(
            rows.iter()
                .map(|row| (
                    row.select.clone(),
                    row.cells.iter().map(|c| c.select.clone()).collect()
                ))
                .collect::<Vec<_>>(),
            [(
                Selection::Node(block),
                vec![Selection::Node(boss), Selection::Node(boss)]
            )],
            "the row selects the node its copy was found at (the block), each cell the instance \
             it entered through (the boss)"
        );
    }

    /// **A Checks cell read off a split's half is on that half's
    /// body**: the second half is the split's body 1, and the cell's
    /// button both says it (its label) and selects it (its pick), read
    /// through the window's rows as the window draws them.
    #[test]
    fn a_checks_cell_on_a_splits_second_half_is_on_body_one() {
        let tol = pncad::geom_core::Tol::witness();
        let (doc, block, _) = crate::test_support::boss_on_block("cell-half", tol);
        let tool = editor_core::test_support::plane_on(
            &doc,
            block,
            [0.0, 0.0, 0.001],
            [0.0, 0.0, 1.0],
            tol,
        );
        let (doc, split) = crate::test_support::inserted(
            &doc,
            pncad::document::Node::Split {
                target: block.into(),
                tool,
            },
            tol,
        );
        let name = pncad::prelude::StableName {
            kind: EntityKind::Face,
            node: split,
            path: Vec::new(),
        };
        let halves = doc.outputs(split);
        let cell = |half: usize| NamedCell::Entity {
            input: halves[half],
            name: name.clone(),
        };
        let report = coincidence_report(&doc, split, vec![cell(0), cell(1)]);
        let rows = check_rows(&report, (&doc, &evaluated(&doc)), None);
        let face = |body| {
            Selection::Face(FaceSelection {
                name: name.clone(),
                node: split,
                body,
            })
        };
        assert_eq!(
            rows.iter()
                .flat_map(|row| &row.cells)
                .map(|cell| (cell.label.as_str(), cell.select.clone()))
                .collect::<Vec<_>>(),
            [
                ("the face of Split in Split's above", face(0)),
                ("the face of Split in Split's below", face(1)),
            ],
            "each half's button says its half and selects it"
        );
    }

    /// A camera — any camera. Nothing here reads it: [`fold_status`]
    /// judges what a fold REFUSED, and [`Folded`] has to carry one.
    fn a_camera() -> Camera {
        let unit = Aabb {
            min_x: 0.0,
            min_y: 0.0,
            min_z: 0.0,
            max_x: 1.0,
            max_y: 1.0,
            max_z: 1.0,
        };
        Camera::framing(Some(unit), 16.0 / 9.0).expect("a unit box frames")
    }

    /// A fold that applied everything it was given — the shape
    /// `fold_recorded` returns for a drag that worked, and for the
    /// re-frame an opened document books for itself.
    fn a_clean_fold() -> Folded {
        Folded {
            camera: a_camera(),
            applied: vec![CameraOp::Orbit {
                yaw: 0.2,
                pitch: 0.1,
            }],
            refused: None,
        }
    }

    #[test]
    fn a_clean_fold_keeps_a_message_it_did_not_write() {
        // The defect this closes: the camera is the fastest-moving
        // writer the line has, and one that assigned on every clean
        // fold decided the fate of every other writer's sentence.
        let folded = a_clean_fold();
        assert!(
            folded_is_a_camera_event(&folded),
            "the fold applied an orbit, so it is a camera event and the \
             frame loop lands it — a fold that is no camera event never \
             reaches the line at all, and this row would be asserting \
             about a case that cannot happen"
        );
        assert_eq!(fold_status(&folded), StatusUpdate::Expire(Subject::Camera));

        let elsewhere = Message::new(Subject::Document, "someone else's news", Retold::Again);
        let mut notices = Vec::new();
        let mut status = Some(elsewhere.clone());
        deliver(&mut notices, &mut status, fold_status(&folded));
        assert!(notices.is_empty(), "a clean fold is not news");
        assert_eq!(
            status,
            Some(elsewhere),
            "and it retires nothing it did not write"
        );
    }

    /// Through this module's own doors, in the order a frame runs
    /// them: the refused fold is delivered, the ranking puts it up,
    /// and the next frame's clean fold is delivered. `pane::viewport`'s
    /// `landing_a_clean_fold_retires_the_camera_refusal_it_landed_before`
    /// drives the same property through `land`, which is the caller.
    #[test]
    fn a_clean_fold_retires_the_camera_refusal_it_did_write() {
        // The item's own reproduction: refuse a camera operation, then
        // navigate. Nothing acts, so nothing clears, and before the
        // subject rule the refusal sat on the line for as long as the
        // user orbited.
        let mut notices = Vec::new();
        let mut status = None;
        deliver(&mut notices, &mut status, fold_status(&a_refused_fold()));
        apply(&mut status, frame_status_untargeted(&notices, &[], None));
        assert!(
            status
                .as_ref()
                .is_some_and(|held| held.subject() == Subject::Camera),
            "a refused fold is news about the camera, and the ranking \
             puts it up: {status:?}"
        );

        deliver(&mut Vec::new(), &mut status, fold_status(&a_clean_fold()));
        assert_eq!(
            status, None,
            "the next camera event retires a camera verdict whatever \
             that event says"
        );
    }

    #[test]
    fn expiry_reaches_one_subject_and_no_other() {
        // The two ways this can be wrong, and they fail in opposite
        // directions: a message retired by an event about something
        // else, and a message that survives an event about itself.
        for (held, event, survives) in [
            (Subject::Camera, Subject::Camera, false),
            (Subject::Camera, Subject::Cursor, true),
            (Subject::Cursor, Subject::Camera, true),
            (Subject::Cursor, Subject::Cursor, false),
            (Subject::Document, Subject::Camera, true),
            (Subject::Display, Subject::Display, false),
            (Subject::Preferences, Subject::Document, true),
        ] {
            let mut status = Some(Message::new(
                held,
                "the sentence on the line",
                Retold::Again,
            ));
            deliver(&mut Vec::new(), &mut status, StatusUpdate::Expire(event));
            assert_eq!(
                status.is_some(),
                survives,
                "a message about {held:?} met an event about {event:?}"
            );
        }
    }

    #[test]
    fn a_cursor_that_has_not_moved_retires_nothing() {
        // `IdStep::Hold` is the one arm that is not an event: the
        // outstanding answer still describes this cursor, so what the
        // cursor said is still about the cursor the user is pointing
        // with.
        let disagreement = Message::new(Subject::Cursor, "picking paths disagree", Retold::Again);
        let mut status = Some(disagreement.clone());
        deliver(&mut Vec::new(), &mut status, cursor_status(IdStep::Hold));
        assert_eq!(status, Some(disagreement));

        // And both of the other two ARE events, including the pointer
        // leaving the pane — where the id log voids the outstanding
        // question rather than asking a new one.
        for event in [IdStep::Ask { serial: 7 }, IdStep::Void] {
            let mut status = Some(Message::new(
                Subject::Cursor,
                "picking paths disagree",
                Retold::Again,
            ));
            deliver(&mut Vec::new(), &mut status, cursor_status(event));
            assert_eq!(status, None, "{event:?} is a cursor event");
        }
    }

    /// **`deliver` splits a verdict by whether it has anything to
    /// SAY**: news joins the frame's notices and meets the ranking, a
    /// retirement reaches the field directly because a notice cannot
    /// un-say anything.
    ///
    /// The two halves are asserted against each other rather than
    /// separately: the same call that must not touch the field must
    /// also have pushed, and the same call that must not push must
    /// have touched the field. Either assertion alone passes for a
    /// `deliver` that does nothing at all.
    ///
    /// **The `Show` block starts from a non-empty `notices`** so that
    /// APPEND is what is asserted and not merely arrival. A vector
    /// seeded with nothing cannot tell an append from a replacement or
    /// an insert at the front, and [`frame_status`]'s rank 2 joins its
    /// notices *"in the order they happened"* — so the order is a
    /// contract and not an accident of how a `Vec` happens to grow.
    #[test]
    fn deliver_sends_news_to_the_notices_and_retirements_to_the_field() {
        let held = Message::new(
            Subject::Camera,
            "camera: refused a moment ago",
            Retold::Again,
        );
        let earlier = Message::new(
            Subject::Document,
            "extrude: refused earlier this frame",
            Retold::Again,
        );

        // News. The field is left alone — the ranking has not run yet,
        // and writing it here is the defect: this frame's accepted
        // batch would clear it before the toolbar painted it.
        let mut notices = vec![earlier.clone()];
        let mut status = Some(held.clone());
        let news = Message::new(Subject::Camera, "camera: dolly refused", Retold::Again);
        deliver(&mut notices, &mut status, StatusUpdate::Show(news.clone()));
        assert_eq!(
            notices,
            vec![earlier, news],
            "a Show is news and joins the frame, AFTER what the frame \
             already had to say"
        );
        assert_eq!(status, Some(held.clone()), "and does not write the field");

        // A retirement. Nothing to say, so nothing to rank — and it
        // must reach the field, which is the one thing a notice cannot
        // do.
        let mut notices = Vec::new();
        let mut status = Some(held.clone());
        deliver(
            &mut notices,
            &mut status,
            StatusUpdate::Expire(Subject::Camera),
        );
        assert!(notices.is_empty(), "an Expire adds nothing to the frame");
        assert_eq!(status, None, "and retires what it was about");

        // `Keep` is the absence of news spelled as a decision: neither
        // route is taken, and a `deliver` call that answers `Keep` is a
        // no-op on BOTH sides. `notices` starts non-empty so the
        // assertion can fail for a `Keep` that sweeps the frame's news
        // as well as for one that adds to it — an empty vector cannot
        // tell "did not push" from "cleared what was there".
        let mut notices = vec![Message::new(
            Subject::Document,
            "news from earlier this frame",
            Retold::Again,
        )];
        let mut status = Some(held.clone());
        let before = notices.clone();
        deliver(&mut notices, &mut status, StatusUpdate::Keep);
        assert_eq!(
            notices, before,
            "a Keep neither adds to the frame nor sweeps it"
        );
        assert_eq!(status, Some(held), "and leaves the field exactly as it was");
    }

    /// A fold the camera refused: a dolly by zero, which is not a
    /// factor.
    fn a_refused_fold() -> Folded {
        Folded {
            camera: a_camera(),
            applied: Vec::new(),
            refused: Some((
                CameraOp::Dolly { factor: 0.0 },
                CameraOpError::NonPositiveDolly { factor: 0.0 },
            )),
        }
    }

    /// **A refused fold is a `Show` about the camera, in the refusal's
    /// own words.** Where it goes from there is [`deliver`]'s, and
    /// `pane::viewport`'s
    /// `landing_a_refused_fold_is_news_and_joins_the_frames_notices`
    /// is the row on that path.
    #[test]
    fn a_refused_fold_is_news_about_the_camera() {
        let folded = a_refused_fold();
        assert!(
            folded_is_a_camera_event(&folded),
            "a refusal is a camera event too"
        );
        let StatusUpdate::Show(message) = fold_status(&folded) else {
            panic!("a refused fold is news: {:?}", fold_status(&folded));
        };
        assert_eq!(
            message.subject(),
            Subject::Camera,
            "a camera verdict is about the camera: {message}"
        );
        assert!(
            message.text().contains("camera:") && message.text().contains("dolly by a factor"),
            "the refusal names the move that provoked it: {message}"
        );
    }

    /// **The toolbar always says the product, quietly, unless it is
    /// broken**: the nodes that made the bodies it reads, each said as
    /// the document says it; `product: none` with the act on hover for
    /// an empty slot; nothing where the red badge stands in its place.
    #[test]
    fn the_product_entry_names_what_the_product_reads_or_says_none() {
        let tol = pncad::geom_core::Tol::witness();
        // The block's copy is the product; the boss is placed beside it,
        // outside the product.
        let (part, block, _) = crate::test_support::boss_on_block("frame-product-entry", tol);
        let named = product_entry(&part, false).expect("a product is said");
        let block = crate::nodes::said(&sentence!(Speaker::of(&part).node(block)));
        assert_eq!(
            named.label(),
            format!("product: {block}"),
            "the feature the product reads, not the copy placing it"
        );
        assert_eq!(named.tone(), Tone::Advisory, "a fact, not a fault");
        assert!(
            named
                .detail()
                .is_some_and(|detail| detail.contains("what Add part… puts into")),
            "its hover says what the product is: {:?}",
            named.detail()
        );

        let none = product_entry(&empty_doc(), false).expect("an empty product is said");
        assert_eq!(none.label(), PRODUCT_NONE);
        assert_eq!(none.tone(), Tone::Advisory, "an empty product is no fault");
        assert!(
            none.detail()
                .is_some_and(|detail| detail.contains("select a body and add it to the product")),
            "its hover says where the act is: {:?}",
            none.detail()
        );

        assert!(
            product_entry(&part, true).is_none(),
            "the red badge stands in its place"
        );

        // A set slot whose read is gone is never "none": the chooser
        // offers it, so the entry does not say it cannot be added.
        let product = part.product().expect("the part has a product");
        let copy = part.operation_of(product).expect("the product is a copy");
        let (stranded, _) = crate::test_support::edited(
            &part,
            pncad::document::DocEdit::DeleteNode { id: copy },
            tol,
        );
        assert!(stranded.product().is_some(), "the premise: the slot is set");
        assert!(
            product_entry(&stranded, false).is_none(),
            "a set slot that names no body is the red badge's to say"
        );
    }

    #[test]
    fn the_gather_verdict_badges_only_the_faults_nothing_else_carries() {
        let node = RecipeNodeId::new(0, test_utils::refusal::tagged(2));

        // A declared contact the graft has no image for. Not a node
        // failure, so no per-node badge carries it — which is why this
        // channel exists at all.
        let lineage = ProductError::ContactLineage { node, what: "face" };
        let badge = product_badge(Some(&lineage), &empty_doc()).expect("a lineage fault badges");
        assert_eq!(
            badge.label(),
            crate::nodes::said(&lineage.spoken(&empty_doc())),
            "the fault renders itself"
        );
        assert_eq!(
            badge.tone(),
            Tone::Actionable,
            "a product the gather refused is a verdict a reader acts on"
        );
        assert_eq!(badge.affordance(), Affordance::Read, "it opens nothing");
        assert!(
            badge.label().starts_with("product: "),
            "and says what it is about, so the colour carries nothing \
             alone: {}",
            badge.label()
        );

        // The silent arms, each paired with the silence it gets:
        // `badge_site` is where the argument for both lives. (Plain
        // backticks: a bracketed link in a `//` comment is checked by
        // nothing, so it must not wear the spelling rustdoc gates.)
        for (quiet, site) in [
            (ProductError::EmptyProduct, BadgeSite::NotAFault),
            (
                ProductError::Read(NodeStanding::Failed { node }),
                BadgeSite::NodeStatus,
            ),
            (
                ProductError::Read(NodeStanding::Poisoned {
                    node,
                    through: RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
                }),
                BadgeSite::NodeStatus,
            ),
        ] {
            assert_eq!(
                badge_site(quiet.kind()),
                site,
                "which channel reports it: {quiet}"
            );
            assert_eq!(
                product_badge(Some(&quiet), &empty_doc()),
                None,
                "another channel already carries this: {quiet}"
            );
        }
        assert_eq!(product_badge(None, &empty_doc()), None);

        // And the classes this channel is FOR, by name rather than by
        // the one sample above — the half of the policy a badge that
        // went silent would not fail.
        for kind in [
            ProductErrorKind::EvaluationOfAnotherDocument,
            ProductErrorKind::Graft,
            ProductErrorKind::ProductInvalid,
            ProductErrorKind::ContactLineage,
        ] {
            assert_eq!(
                badge_site(kind),
                BadgeSite::Frame,
                "no per-node badge carries it: {kind:?}"
            );
        }
    }

    /// **The guard for the count [`badge_site`]'s doc states about
    /// another module's enum.**
    ///
    /// That policy leaves a class to the node rows because a row has a
    /// status to carry it, one for one. A fourth
    /// non-`Ok` [`RowStatus`] would be a state nothing here pairs
    /// with, and the count in the prose would be silently wrong — so
    /// the `match` below is exhaustive over `RowStatus` and reds on a
    /// new variant, at the claim rather than a schedule away from it.
    #[test]
    fn the_tree_still_has_exactly_the_three_states_this_policy_pairs_with() {
        let non_ok = |status: &RowStatus| match status {
            // A row with no result carries no status, so no class is
            // left to it.
            // An outline only unfinished is no fault, and leaves the
            // product as it is.
            // One being worked out has none yet.
            RowStatus::Ok
            | RowStatus::NoResult
            | RowStatus::Underway { .. }
            | RowStatus::Unfinished { .. } => 0_usize,
            RowStatus::Failed { .. } | RowStatus::Poisoned { .. } | RowStatus::Unevaluated => 1,
        };
        let states: usize = [
            RowStatus::Ok,
            RowStatus::Failed {
                failure: Box::new(pncad::document::Failure::said(
                    RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
                    Sentence::new(),
                )),
                carried: Vec::new(),
                site: Vec::new(),
            },
            RowStatus::Poisoned {
                through: RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
                message: None,
            },
            RowStatus::Unevaluated,
            RowStatus::NoResult,
            RowStatus::Unfinished {
                line: Sentence::new(),
            },
        ]
        .iter()
        .map(non_ok)
        .sum();
        // Every class, inline in the row the way this crate's suites
        // hold a complete variant list (`crates/viewer/README.md`).
        // It is hand-written and can be: a class cannot be added
        // without [`badge_site`]'s `match` refusing to compile, so
        // whoever adds one is already standing at the site that sends
        // them here, and no schedule fires sooner than that.
        let left_to_the_tree = [
            ProductErrorKind::EvaluationOfAnotherDocument,
            ProductErrorKind::UnknownNode,
            ProductErrorKind::ReadFailed,
            ProductErrorKind::ReadPoisoned,
            ProductErrorKind::EmptyProduct,
            ProductErrorKind::StrandedProduct,
            ProductErrorKind::ProductOutsideWorld,
            ProductErrorKind::Graft,
            ProductErrorKind::ProductInvalid,
            ProductErrorKind::ContactLineage,
        ]
        .into_iter()
        .filter(|kind| badge_site(*kind) == BadgeSite::NodeStatus)
        // The row state each class reaches the pane as.
        .map(|kind| match kind {
            ProductErrorKind::ReadFailed => 0,
            ProductErrorKind::ReadPoisoned => 1,
            ProductErrorKind::UnknownNode => 2,
            other => unreachable!("{other:?} is not a class a node's status draws"),
        })
        .collect::<std::collections::BTreeSet<_>>()
        .len();
        assert_eq!(
            left_to_the_tree, states,
            "every class this policy leaves to the node rows is left to a row status"
        );
    }

    #[test]
    fn keep_clear_and_show_are_three_different_sentences() {
        // `Keep` is a decision, not the absence of one — the whole
        // reason the ranking answers in a vocabulary instead of
        // assigning the field.
        let held = Message::new(Subject::Document, "held", Retold::Again);
        let mut status = Some(held.clone());
        apply(&mut status, RankedVerdict::Keep);
        assert_eq!(status, Some(held));
        // `Show` replaces whatever was held, whatever it was about:
        // the ranking's winner is the line.
        let news = Message::new(Subject::Camera, "news", Retold::Again);
        apply(&mut status, RankedVerdict::Show(news.clone()));
        assert_eq!(status, Some(news));
        // `Clear` is the broad one, and deliberately: an act the
        // document accepted makes every standing complaint stale, not
        // only the ones about the document. It takes a camera message
        // with it.
        apply(&mut status, RankedVerdict::Clear);
        assert_eq!(status, None);
    }

    /// The two withdrawal notices' text: the constructor's `None`
    /// decision and the value's own `Display`, spelled once for the
    /// rows below that are about WORDING. The rows about the value
    /// itself — its subject, its silence — name `Withdrawal` directly.
    fn superseded_text(withdrawn: &[Withdrawn]) -> Option<String> {
        Withdrawal::superseded(withdrawn).map(|withdrawal| withdrawal.to_string())
    }

    /// The dropped-hide half of [`superseded_text`].
    fn dropped_hide_text(withdrawn: &[Withdrawn]) -> Option<String> {
        Withdrawal::dropped_hide(withdrawn).map(|withdrawal| withdrawal.to_string())
    }

    /// A withdrawal on `instance`, whose copy is placed into the world —
    /// a fault whose `Display` names the instance and says why the probe
    /// cannot move it. The rows below are about the rendering, which is
    /// the same whichever fault a withdrawal carries.
    fn pinned(instance: u64) -> Withdrawn {
        Withdrawn {
            held: Held::Node(RecipeNodeId::new(0, test_utils::refusal::tagged(instance))),
            cause: AdmissionFault::InTheWorld {
                node: crate::test_support::spoken(
                    RecipeNodeId::new(0, test_utils::refusal::tagged(instance)),
                    Some("Instance"),
                )
                .into(),
            },
        }
    }

    #[test]
    fn a_supersession_survives_the_accepted_edit_that_caused_it() {
        // The defect this closes: the value reached the chrome and the
        // chrome dropped it. The trap underneath is that the operation
        // which supersedes is one the document ACCEPTED, so the frame's
        // own batch verdict is `Clear` — a supersession written to the
        // line instead of to the notices is erased by its own cause.
        let notice = superseded_text(&[pinned(7)]).expect("a supersession is news");
        assert!(
            notice.contains("Instance is in the world"),
            "the notice names which of the user's placements went, by its \
             kind (GUI-DESIGN G4): {notice}"
        );

        let acting = [SessionOp::Undo];
        assert_eq!(
            batch_status(&acting, None, Speaker::TAG),
            RankedVerdict::Clear,
            "the frame this row is about CLEARS the line on its own — without \
             that, the composition below would be asserting about a case \
             where nothing had to survive anything"
        );
        let message = Withdrawal::superseded(&[pinned(7)])
            .expect("a supersession is news")
            .notice();
        assert_eq!(
            message.subject(),
            Subject::Document,
            "a supersession is about the document that superseded it, so \
             the act the document accepts next is what retires it"
        );
        assert_eq!(message.text(), notice);
        let verdict = frame_status_untargeted(core::slice::from_ref(&message), &acting, None);
        assert_eq!(verdict, RankedVerdict::Show(message.clone()));

        let mut status = None;
        apply(&mut status, verdict);
        assert_eq!(status, Some(message));
    }

    #[test]
    fn a_supersession_says_the_cause_in_the_faults_own_words() {
        // The whole point of carrying the fault rather than the id: the
        // sentence names where the copy lives AND what the probe moves,
        // and neither string is written here — both come from
        // `AdmissionFault`'s `Display`.
        let cause = AdmissionFault::InTheWorld {
            node: crate::test_support::spoken(
                RecipeNodeId::new(0, test_utils::refusal::tagged(3)),
                Some("Instance"),
            )
            .into(),
        };
        let notice = superseded_text(&[pinned(3)]).expect("news");
        assert!(
            notice.ends_with(&cause.to_string()),
            "the fault renders itself, verbatim: {notice}"
        );
        assert!(
            notice.contains("Free-move moves another shown space"),
            "so what the typed value already knew reaches the line: {notice}"
        );

        // The delete arm, which is the other thing the bare id could
        // not say: an instance that is GONE says so, rather than being
        // named as if the graph still drew it.
        let gone = superseded_text(&[Withdrawn {
            held: Held::Node(RecipeNodeId::new(0, test_utils::refusal::tagged(4))),
            cause: AdmissionFault::NoSuchNode {
                node: SpokenNode::absent(RecipeNodeId::new(0, test_utils::refusal::tagged(4)))
                    .into(),
            },
        }])
        .expect("news");
        assert_eq!(
            gone,
            "free move: a committed placement was discarded — node is not in the document"
        );
    }

    /// A dropped hide of a body the document no longer holds.
    fn gone_body(tag: u64) -> Withdrawn {
        Withdrawn {
            held: Held::Node(RecipeNodeId::new(0, test_utils::refusal::tagged(tag))),
            cause: AdmissionFault::NoSuchNode {
                node: SpokenNode::absent(RecipeNodeId::new(0, test_utils::refusal::tagged(tag)))
                    .into(),
            },
        }
    }

    #[test]
    fn a_dropped_hide_is_its_own_sentence_not_a_supersession() {
        // Re-showing nothing is NOT a supersession. Nothing replaced the
        // user's choice — it stopped being expressible — so the word
        // "superseded" and the free-move preamble are both absent.
        let gone = gone_body(4);
        let notice = dropped_hide_text(core::slice::from_ref(&gone)).expect("news");
        assert_eq!(
            notice, "hide: a hide was dropped with what it was on — node is not in the document",
            "its own preamble, not the free-move one, and the fault rendering itself"
        );

        // Both facts can arrive on one frame, and they are ranked
        // together as two notices rather than merged into one claim.
        let notices = [
            Withdrawal::superseded(&[pinned(7)]).expect("news").notice(),
            Message::new(Subject::Document, notice.clone(), Retold::Again),
        ];
        let RankedVerdict::Show(shown) =
            frame_status_untargeted(&notices, &[SessionOp::Undo], None)
        else {
            panic!("two withdrawals are news");
        };
        assert!(shown.text().contains("free move:") && shown.text().contains("hide:"));
        assert_eq!(
            shown.subject(),
            Subject::Document,
            "two notices that agree on a subject are joined under it"
        );

        assert_eq!(dropped_hide_text(&[]), None);
    }

    #[test]
    fn a_frame_that_drops_two_hides_says_so_in_the_plural() {
        // Reachable in production: one delete taking a hidden body and
        // the hidden space it was minted with.
        let id = pncad::document::VarId::new(0, test_utils::refusal::tagged(6));
        let doc = pncad::document::ProfileDoc::empty(
            pncad::document::DocumentId::derive("dropped-hides"),
            pncad::geom_core::Tol::witness(),
        );
        let space = Withdrawn {
            held: Held::Space(id),
            cause: AdmissionFault::NotASpace {
                space: Box::new(crate::spaces::Stands::at(&doc, id)),
            },
        };
        let two = [gone_body(3), space];
        assert_eq!(
            dropped_hide_text(&two).expect("two dropped hides are news"),
            format!(
                "hide: 2 hides were dropped with what they were on — {}{LIST_SEPARATOR}{}",
                two[0].cause, two[1].cause,
            ),
            "the plural agrees, and the two faults are joined by the one separator"
        );
    }

    #[test]
    fn every_superseded_instance_is_named_and_none_means_silence() {
        // Not the first and not the last: one transition can discard
        // several probes (a mate lands on two probed instances, a
        // delete takes a subtree), and each is an instance the user
        // placed by hand and no longer has.
        let one = superseded_text(&[pinned(3)]).expect("one supersession is news");
        assert_eq!(
            one,
            "free move: a committed placement was discarded — \
             Instance is in the world, so the \
             free-move probe refuses. Free-move moves another shown space"
        );

        let two = [pinned(3), pinned(11)];
        let both = superseded_text(&two).expect("two supersessions are still news");
        assert_eq!(
            both,
            format!(
                "free move: 2 committed placements were discarded — {}{LIST_SEPARATOR}{}",
                two[0].cause, two[1].cause,
            ),
            "every word of the preamble agreeing with itself in number, and \
             the two faults joined by the one separator rather than composed \
             into a written claim about them. Asserted as the exact join and \
             not as a separator COUNT, which a fault whose own text contains \
             the separator would satisfy while reading as three causes"
        );

        // Silence has exactly one meaning here: nothing was discarded.
        assert_eq!(superseded_text(&[]), None);
    }

    #[test]
    fn a_killed_gesture_is_its_own_sentence_and_has_no_plural() {
        let killed = pinned(3);
        let notice = Withdrawal::killed_gesture(Some(&killed))
            .expect("a drag the document ended is news")
            .to_string();
        assert_eq!(
            notice,
            format!("free move: the drag in flight was ended — {}", killed.cause),
            "the drag the user's hand was on, and the fault that ended it \
             rendered by its own `Display` — the same shape the other two \
             kinds use, and a sentence neither of them can say"
        );
        assert_ne!(
            notice,
            superseded_text(core::slice::from_ref(&killed)).expect("news"),
            "NOT the supersession's sentence: nothing substituted for a \
             placement the document was never asked for, so the two must \
             not read alike when both are on one line"
        );

        // The plural this kind has no way to reach is also the plural it
        // is given no words for: one gesture is in flight at a time, so
        // `Option` is the whole domain and a set-shaped door would be a
        // count no caller could produce.
        assert_eq!(Withdrawal::killed_gesture(None), None);
        assert_eq!(
            Withdrawal::killed_gesture(Some(&killed))
                .expect("news")
                .notice()
                .subject(),
            Subject::Document,
            "a killed gesture is about the document that ended it, so the \
             next act the document accepts is what retires it — the same \
             retirement as its two siblings, which is what lets one line \
             carry all three"
        );
    }

    /// **The fan-out is the report's list, in both directions.**
    ///
    /// One direction is the compiler's and is not asserted here: a
    /// fourth field on `PruneReport` is E0027 inside `Withdrawal::all`,
    /// which is the call that words it.
    ///
    /// This row holds the OTHER direction, which no compile error
    /// reaches — a `WithdrawalKind` that `all` never produces. The
    /// chrome's only door to a withdrawal is `all`, so a kind absent
    /// from it is a sentence the crate can spell and nothing can ever
    /// say. Asserting against `WithdrawalKind::ALL` rather than against
    /// a written list of three is what makes a FOURTH variant red here
    /// instead of quietly agreeing: `ALL` is projected from the enum's
    /// own declaration.
    ///
    /// Where it goes red: drop any arm from `all` (the kind's entry
    /// disappears), reorder them (the order is the report's field
    /// order and the chrome shows them in it), or add a variant to
    /// `WithdrawalKind` with no report field behind it.
    #[test]
    fn every_withdrawal_kind_has_a_producer() {
        let report = PruneReport {
            superseded: vec![pinned(7)],
            dropped_hides: vec![pinned(11)],
            dropped_shows: vec![pinned(13)],
            killed_gesture: Some(pinned(3)),
        };
        let produced: Vec<WithdrawalKind> = Withdrawal::all(&report)
            .map(|withdrawal| withdrawal.kind)
            .collect();
        assert_eq!(
            produced,
            WithdrawalKind::ALL,
            "a report carrying every kind fans out to every kind, in the \
             order the report declares them"
        );

        // And each kind words itself apart: the notices are what the
        // user reads off one line, so two kinds rendering alike would
        // make the fan-out complete and useless.
        let mut sentences: Vec<String> = Withdrawal::all(&report)
            .map(|withdrawal| withdrawal.notice().text().to_string())
            .collect();
        assert_eq!(sentences.len(), WithdrawalKind::ALL.len());
        sentences.sort();
        sentences.dedup();
        assert_eq!(
            sentences.len(),
            WithdrawalKind::ALL.len(),
            "no two kinds say the same thing"
        );

        // An empty report is silence, not three empty sentences —
        // `Withdrawal::of`'s decision, executed through the one door
        // rather than asserted of each constructor.
        assert_eq!(Withdrawal::all(&PruneReport::default()).count(), 0);
    }
}
