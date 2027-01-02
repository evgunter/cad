//! **Role-typed pick seats**: the state every modal tool that consumes
//! node picks is built out of — its pick rule and survival step — and
//! the sentences a seated tool says about a held pick: the still-empty
//! refusal ([`SeatError`]), the drop notice ([`SeatEvent`]) and the
//! panel line ([`seat_line`]). The placement editor's panel line is composed
//! by the same function (`picks_line`); its drop notice and refusals
//! are its own (`crate::placement`), and the blend tool's held-picks
//! line is drawn in its panel (`crate::pane`), not here.
//!
//! **What a creation tool's commit waits for is a [`SeatError`]**,
//! wherever the picks it waits on are held: the seated tools', the
//! boolean tool's member list, the loft tool's section list, the shell
//! tool's body, the blend tool's edge set
//! ([`EdgeRole`]) and the profile-on-a-face form's latch
//! ([`FaceRole::DrawnOn`]). Those commits are drawn by
//! `crate::pane::create`'s one withheld commit row, which takes the
//! formed op and reads the fault off it, so none of those forms has a
//! string of its own to say it with. The placement editor, the add-variable
//! form and the selection's own buttons gate their controls apart.
//!
//! # Why one value and not one per tool
//!
//! The combining tools differ in exactly two
//! things: how many seats they have and what those seats MEAN. Everything
//! else — fill the first empty seat, replace the last when both are
//! full, drop a pick whose node left the document, refuse typed until a
//! needed seat is filled — is one behaviour, and a second copy of it is
//! a second place for it to drift.
//!
//! A union's or an intersect's member list is not seats: it holds any
//! number of picks, each appended, and so does a subtraction's tool list
//! beside its body kept; the boolean tool keeps both
//! (`crate::combine::BooleanTool`) and says their drops and their empty
//! refusals in this module's words, naming [`Seat::Member`],
//! [`Seat::SubtractFrom`] and [`Seat::SubtractTool`]. A loft's sections
//! are a list of the same shape (`crate::combine::LoftTool`), each pick
//! appended in skin order, said as [`Seat::LoftSection`]; it waits on
//! [`SeatError::Empty`] while it holds none and [`SeatError::OnlyOne`]
//! while it holds one. The shell tool's body is [`Seat::ShelledBody`],
//! held beside an ordered list of its faces (`crate::facelist`); it
//! waits on [`SeatError::Empty`] for the body alone, since a shell
//! opening no face is the sealed hollow. The draft tool's is
//! [`Seat::DraftedBody`], held the same way beside its walls, and it waits
//! on [`SeatError::NoFace`] for one.
//!
//! # The picks are ROLES
//!
//! A seat means a particular thing, and no pair here is symmetric — not
//! even a subtraction's body kept and a tool, whose order is the
//! difference between `A ∖ B` and `B ∖ A`. So seats fill in order: in
//! a [`Seats`], a further pick replaces the LAST one, and in the boolean
//! tool's subtraction it appends a tool. A drop empties the seat it was
//! in without promoting the survivor: moving a node between seats that
//! mean different things is not a correction, it is a different edit.
//!
//! **The placement editor is the deliberate exception and stays outside this
//! module**: its two picks are an interchangeable pair (`a`/`b` of one
//! mate), so its survival step promotes the survivor into the one-pick
//! step — meaningful there, wrong here. Its picks are also faces rather
//! than nodes, so it shares neither the state nor the rule; the
//! divergence is stated in both module docs and neither is the other's
//! accident. **What it does share is the panel line**: a held pick is
//! still a role and what fills it, so the placement panel composes its line
//! through `picks_line` — the same empty-state sentence, item shape
//! and mark — and a picked node is called what [`seat_line`] calls it.
//!
//! # Kinds ROUTE a pick; they still do not judge one
//!
//! No tool decides whether a seat's contents are legal — that is the
//! session door's job ([`crate::session::Refusal::WrongNodeKind`], one
//! arm for every creation seat), so a wrong-kind pick still refuses
//! typed at the commit rather than being silently ignored at pick
//! time, and the verdict lives in one place.
//!
//! What the kinds do decide here is WHICH SEAT a pick lands in, where
//! a tool's two seats want different kinds: a pick the seat it would
//! land in cannot hold, and the other seat can, goes to the other seat
//! rather than displacing a pick that was fine. [`Seats::pick`] states
//! the rule; the kinds themselves come from [`Seat::wants`], and the
//! classification is the commit door's ([`crate::session::admits_read`]
//! of the read the pick makes), widened by one case: a split picked
//! alone may still become either half, so a body seat can hold it.
//!
//! # A seat holds a read
//!
//! A pick is a node and the output of it the seat reads (`Port`): the
//! node alone, one output of a node that defines several, or a split's
//! half by its port. A viewport pick names the output it hit; a graph
//! pick of a split names none, so a body seat holding it waits for its
//! half ([`Seats::choose_half`]) and its commit refuses
//! [`SeatError::HalfUnchosen`] until then. At a seat reading one member
//! ([`Seat::reads_member`]) a family is read whole by a graph pick, and
//! by a viewport pick on a drawn member where the seat takes every
//! member ([`Seat::takes_every`]); elsewhere that viewport pick reads
//! the member by its indices. The member row chooses one member, or
//! every member again ([`Seats::choose_member`]).
//! A member read keeps its output, so a split of a family reads one
//! half of one member.
//!
//! **What is shared is the classifier, not the table.** Which kind a
//! seat wants is stated here AND at each door's own `require_kind`
//! call, so the two can drift. What holds them together is a test:
//! `every_seats_wanted_kind_is_the_one_its_door_refuses_by`
//! (`tests/combine_ops.rs`) drives every seat's op with a node of the
//! wrong kind and asserts the refusal names exactly [`Seat::wants`] — the
//! kind of a plain read; a member read at a boolean seat is a read of a
//! family, and the door gates it on [`NodeKindWanted::Instances`]
//! (`every_seat_reads_a_member_exactly_where_its_door_takes_one`). That
//! row is what makes "a seat cannot steer a pick into a seat the door
//! would reject" a fact rather than an intention.
//!
//! The routing is deliberately narrow: it moves a pick only when the
//! seat it would otherwise land in cannot hold it AND another seat
//! can. A pick that fits nowhere lands where the plain rule puts it
//! and refuses at the commit, which is the case the typed refusal
//! exists for.
//!
//! # Survival
//!
//! [`Seats::reconcile`] is the consumer's obligation — the application
//! calls it once per frame ([`crate::tools::Tools::reconcile`] is where
//! that happens). It asks the document in hand whether it holds each
//! picked node, and that is the whole question within one document's
//! history: a `RecipeNodeId` names one authored node, so an insert after
//! an undo past the pick's own mints the picked id again only where it is
//! the same insert (`crates/editor-core/IDENTITY.md`, DI1). A replaced
//! document (`NewDocument`, an open) drops the picks whole
//! ([`crate::tools::Tools::document_replaced`]).
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::{
    BodyRead, Doc, Formula, HeldNodes, Node, Operand, ProfileProgram, RecipeNodeId, Speaker,
    SpokenNode,
};
use pncad::select::SplitHalf;

use crate::session::{NodeKindWanted, admits, admits_read};
use crate::vocab::vocabulary;

vocabulary! {
    /// Which seat of a tool a pick (or a drop) is about — one vocabulary of
    /// roles for every seated tool, so a sentence about a held pick is
    /// composed the same way wherever it appears.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Seat {
        /// A union's or an intersect's member — one of any number, held
        /// in pick order by the boolean tool rather than in a [`Seats`].
        Member,
        /// The body a subtraction KEEPS (`from`).
        SubtractFrom,
        /// The body a subtraction REMOVES (`tool`).
        SubtractTool,
        /// The body a split cuts.
        SplitTarget,
        /// The body a pattern replicates.
        PatternBody,
        /// The pattern a part projects one instance of.
        PartInstance,
        /// The body a mirror reflects.
        MirrorBody,
        /// An assertion's first seat, held as a body.
        AssertedFirst,
        /// Its second seat, held as a body.
        AssertedSecond,
        /// A loft's section — one of two or more, held in skin order by
        /// the loft tool rather than in a [`Seats`].
        LoftSection,
        /// The body a shell hollows, held by the shell tool beside the
        /// faces it opens rather than in a [`Seats`].
        ShelledBody,
        /// The body a draft leans walls of, held by the draft tool with
        /// those walls rather than in a [`Seats`].
        DraftedBody,
        /// The body that a claim about a mould is of, held by the assertion
        /// tool with its faces rather than in a [`Seats`]
        /// (`crate::mouldtool`).
        MouldedBody,
        /// The profile a sweep carries, and the one a live node's profile
        /// or section is re-picked onto (`crate::combine::RepickTool`).
        Profile,
        /// The path a sweep is carried along, and the one a live sweep is
        /// re-picked onto (`crate::combine::RepickTool`).
        Path,
        /// The body a live node's reference is re-picked onto: a
        /// clearance's or a measure's, which reads a body whole as well
        /// as one face (`crate::combine::RepickTool`).
        Referenced,
    }

    /// Every seat, so a sweep over the vocabulary cannot silently
    /// miss one — the shape `crate::tools::ToolKind::ALL` uses, for
    /// its reason, and its readers are the same: the test suites, and
    /// nothing under `src/`.
    ///
    /// `combine_ops::every_seats_wanted_kind_is_the_one_its_door_refuses_by`
    /// is the row that sweeps it. That row used to have a second job —
    /// reading this list against a hand-written `Seat::ordinal` for
    /// holes and repeats — and no longer needs one: there is a
    /// single declaration now, so a seat this array misses is a seat
    /// the enum does not have.
    pub const ALL;
}

impl Seat {
    /// **What kind of node this seat is for.**
    ///
    /// The same vocabulary the commit door refuses by
    /// ([`crate::session::NodeKindWanted`]) rather than a second one:
    /// this table and the door's are two readings of one fact, and
    /// two spellings of it would let a tool route a pick into a seat
    /// the door rejects.
    pub fn wants(self) -> NodeKindWanted {
        match self {
            Self::PartInstance => NodeKindWanted::Instances,
            Self::LoftSection | Self::Profile => NodeKindWanted::Profile,
            Self::Path => NodeKindWanted::Path,
            Self::Member
            | Self::SubtractFrom
            | Self::SubtractTool
            | Self::SplitTarget
            | Self::PatternBody
            | Self::MirrorBody
            | Self::AssertedFirst
            | Self::AssertedSecond
            | Self::ShelledBody
            | Self::DraftedBody
            | Self::MouldedBody
            | Self::Referenced => NodeKindWanted::Body,
        }
    }

    /// **Whether a pick on a family's member reads that member**
    /// (`xs[i]`): the boolean seats, whose door writes each operand as
    /// a body read ([`crate::session::BooleanSpec`]). Every other seat
    /// reads what its pick reaches whole.
    pub fn reads_member(self) -> bool {
        match self {
            Self::Member | Self::SubtractFrom | Self::SubtractTool => true,
            Self::SplitTarget
            | Self::PatternBody
            | Self::PartInstance
            | Self::MirrorBody
            | Self::AssertedFirst
            | Self::AssertedSecond
            | Self::LoftSection
            | Self::ShelledBody
            | Self::DraftedBody
            | Self::MouldedBody
            | Self::Profile
            | Self::Path
            | Self::Referenced => false,
        }
    }

    /// **Whether the seat takes a family read whole as every member at
    /// once** (a `Bodies` seat: a union's or an intersect's member, a
    /// subtraction's tool, D10 `[repetition]`), so a pick of one there
    /// reads it whole, wherever it is picked: a pick says which body,
    /// never what the operation will do with it.
    pub fn takes_every(self) -> bool {
        match self {
            Self::Member | Self::SubtractTool => true,
            Self::SubtractFrom
            | Self::SplitTarget
            | Self::PatternBody
            | Self::PartInstance
            | Self::MirrorBody
            | Self::AssertedFirst
            | Self::AssertedSecond
            | Self::LoftSection
            | Self::ShelledBody
            | Self::DraftedBody
            | Self::MouldedBody
            | Self::Profile
            | Self::Path
            | Self::Referenced => false,
        }
    }

    /// The seat's name, for sentences.
    pub fn name(self) -> &'static str {
        match self {
            Self::Member => "member",
            Self::SubtractFrom => "body kept",
            Self::SubtractTool => "body removed",
            Self::SplitTarget => "split target",
            Self::PatternBody => "patterned body",
            Self::PartInstance => "pattern to project",
            Self::MirrorBody => "mirrored body",
            Self::AssertedFirst => FaceRole::AssertedFirst.name(),
            Self::AssertedSecond => FaceRole::AssertedSecond.name(),
            Self::LoftSection => "loft section",
            Self::ShelledBody => "shelled body",
            Self::DraftedBody => "drafted body",
            Self::MouldedBody => "moulded body",
            Self::Profile => "profile",
            Self::Path => "path",
            Self::Referenced => "referenced body",
        }
    }
}

/// **What a face a tool or a form holds beside its seats is for** —
/// the role a held FACE plays, as [`Seat`] names a held node's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceRole {
    /// The face or datum a profile is drawn on: the profile-on-a-face
    /// form's, and a live profile's frame
    /// (`crate::combine::Repicking::Frame`).
    DrawnOn,
    /// An assertion's first seat, held as a face — the
    /// seat [`Seat::AssertedFirst`] holds as a body, and named as it is.
    AssertedFirst,
    /// Its second seat, held as a face.
    AssertedSecond,
    /// The face a live node's reference is re-picked onto: a face a
    /// profile traces, a clearance's or a measure's
    /// (`crate::combine::RepickTool`).
    Referenced,
    /// The walls a draft leans: one or more
    /// (`crate::drafttool::DraftTool`).
    Drafted,
    /// The faces that a claim about a mould is of
    /// (`crate::mouldtool::MouldSeats`).
    Moulded,
}

impl FaceRole {
    /// The role's name, for sentences.
    pub fn name(self) -> &'static str {
        match self {
            Self::DrawnOn => "face or datum to draw on",
            Self::AssertedFirst => "first seat",
            Self::AssertedSecond => "second seat",
            Self::Referenced => "referenced face",
            Self::Drafted => "walls to draft",
            Self::Moulded => "faces to claim",
        }
    }
}

/// **What a plane a tool holds beside its body seat is for** — a
/// face or a plane variable, read as a plane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaneRole {
    /// The plane a mirror reflects across.
    Mirror,
    /// The plane a split cuts along.
    Split,
    /// The plane a draft keeps the part's size in.
    Neutral,
    /// The plane a pull is square to: a draft's where it is re-picked
    /// (`crate::combine::RepickTool`), and a claim's about a mould
    /// (`crate::mouldtool::MouldSeats`).
    Pull,
}

impl PlaneRole {
    /// The role's name, for sentences.
    pub fn name(self) -> &'static str {
        match self {
            Self::Mirror => "mirror plane",
            Self::Split => "split plane",
            Self::Neutral => "neutral plane",
            Self::Pull => "pull",
        }
    }
}

/// **What a set of held EDGES is for** — the role the blend tool's edge
/// set plays, as [`Seat`] names a held node's and [`FaceRole`] a held
/// face's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeRole {
    /// The edges a blend rounds or bevels.
    Blended,
}

impl EdgeRole {
    /// The role's name, for sentences.
    pub fn name(self) -> &'static str {
        match self {
            Self::Blended => "edges to blend",
        }
    }
}

/// A typed seated-tool refusal (closed enum, D4 ¶3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeatError {
    /// A seat the commit needs is still empty.
    Empty {
        /// Which one.
        seat: Seat,
    },
    /// The second body of two is still open, and which seat it goes in is
    /// not settled ([`crate::tools::Tools::click_turns`]).
    NoOther,
    /// A list that needs two or more picks holds one: the loft tool's
    /// sections, which skin nothing until there is a second.
    OnlyOne {
        /// The list's seat.
        seat: Seat,
    },
    /// The plane the commit reads is not held yet — a split's, a
    /// mirror's or a draft's, held beside its body as a face or as a plane
    /// variable, named by the role the panel line gives it.
    NoPlane {
        /// The plane's role.
        role: PlaneRole,
    },
    /// The plane held is a curved face, which has no plane.
    CurvedPlane {
        /// The plane's role.
        role: PlaneRole,
    },
    /// A face the commit needs is not held yet — a form's or a tool's
    /// held face beside its seats, named by the role the panel line
    /// gives it.
    NoFace {
        /// The face's role.
        role: FaceRole,
    },
    /// The blend tool holds no edge: its set is the one pick it waits
    /// for.
    NoEdges {
        /// The set's role.
        role: EdgeRole,
    },
    /// A seat holds a split picked in the graph, and which of its two
    /// halves it reads is not chosen yet.
    HalfUnchosen {
        /// Which one.
        seat: Seat,
    },
    /// The re-pick tool holds what its slot already reads, so its commit
    /// would write nothing.
    AsRead,
    /// A seat of the assertion tool holds a pick the form's measure
    /// does not read: a face where it counts a body's solids, a body
    /// where it measures between two faces, or a family of copies, which
    /// no measure reads whole.
    Unread {
        /// Which one.
        seat: Seat,
        /// The measure.
        measure: crate::combine::AssertionMeasure,
        /// What the seat holds.
        held: AssertedKind,
    },
}

/// **What a pick at a seat of the assertion tool is**, as its measures
/// tell picks apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssertedKind {
    /// A face, or the plane a face lies in.
    Face,
    /// One body.
    Body,
    /// A family of bodies, as a pattern makes.
    Family,
    /// A node that defines no one body.
    Other,
}

impl AssertedKind {
    /// The pick, with its article.
    fn name(self) -> &'static str {
        match self {
            Self::Face => "a face",
            Self::Body => "a body",
            Self::Family => "a family of copies",
            Self::Other => "no single body",
        }
    }
}

impl core::fmt::Display for SeatError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let (unpicked, how) = match self {
            Self::Empty { seat } => (seat.name(), ""),
            Self::NoOther => ("other body", ""),
            Self::OnlyOne { seat } => {
                return write!(f, "one {} picked: pick a second", seat.name());
            }
            Self::NoFace {
                role: FaceRole::DrawnOn,
            } => (FaceRole::DrawnOn.name(), ": click one in the viewport"),
            Self::NoFace { role } => (role.name(), ""),
            Self::NoPlane { role } => (role.name(), ": pick a face or a datum"),
            Self::CurvedPlane { role } => {
                return write!(
                    f,
                    "a curved face has no plane: pick a flat one for the {}",
                    role.name()
                );
            }
            Self::NoEdges { role } => (role.name(), ""),
            Self::HalfUnchosen { seat } => {
                return write!(
                    f,
                    "the {} is a split: choose its above or below half",
                    seat.name()
                );
            }
            Self::AsRead => {
                return f.write_str("this is what it reads already: change what is picked");
            }
            Self::Unread {
                seat,
                measure,
                held,
            } => {
                use crate::combine::AssertionMeasure as M;
                let (reads, pick) = match measure {
                    M::Solids => ("one body", "a body in the recipe graph"),
                    M::Gap | M::Distance => ("two faces", "a face in the picture"),
                    M::AxesApart => ("two round faces", "a round face in the picture"),
                    M::Clearance => ("a body or a face at each seat", "a face in the picture"),
                    // Of no seat that this refusal names (`AssertionMeasure::seats`).
                    M::Releases | M::LeastDraft => unreachable!(
                        "a claim about a mould reads no seat of two, so none holds what it cannot \
                         read"
                    ),
                };
                // A pick fills the second seat once the first is held,
                // so only a second seat takes another pick in place.
                let first = match seat {
                    Seat::AssertedSecond => "",
                    _ => "press Cancel, open the assertion tool again and ",
                };
                return write!(
                    f,
                    "{} reads {reads}, and the {} holds {}: {first}pick {pick}",
                    measure.label(),
                    seat.name(),
                    held.name()
                );
            }
        };
        unpicked_yet(f, unpicked, how)
    }
}

/// **The one sentence a pick still to make is said in**: `no <what>
/// picked yet`, then `how` — every seated tool's ([`SeatError`]) and the
/// placement editor's (`PlacementError::{NoDoor, SeatEmpty}`).
pub(crate) fn unpicked_yet(
    f: &mut core::fmt::Formatter<'_>,
    what: impl core::fmt::Display,
    how: &str,
) -> core::fmt::Result {
    write!(f, "no {what} picked yet{how}")
}

impl core::error::Error for SeatError {}

/// A typed tool event the chrome renders — every state change that was
/// not the direct echo of an op.
#[derive(Debug, PartialEq, Eq)]
pub enum SeatEvent {
    /// A held pick's node is no longer in the document; the tool
    /// dropped it and the seat is open again.
    PickLost {
        /// Which seat was emptied.
        seat: Seat,
        /// The node that was held, by the last label the document gave
        /// it ([`Seats::respeak`]).
        node: SpokenNode,
    },
}

/// Each node as the seat kept it, mentioned in the speaker's document.
impl pncad::document::Say for SeatEvent {
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::PickLost { seat, node } => pick_gone(f, seat.name(), by.mention(node)),
        }
    }
}

/// Its sentence, each node as the seat kept it.
impl core::fmt::Display for SeatEvent {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // docless-speaker: admitted — a type's `Display` (`display_said(self, Speaker::TAG, f)`):
        // its spelling with no document, which no pane paints; a painted surface says the value by
        // its document (`Said`), and the painted-run check reads what it paints
        crate::nodes::display_said(self, Speaker::TAG, f)
    }
}

/// **The drop notice of a pick whose node or variable left the
/// document**: its role and what it held, by the last label the
/// document gave it. [`SeatEvent`]'s, and a held plane variable's
/// (`crate::combine::PlaneEvent`); a held FACE that stops resolving is
/// said by `crate::placement::pick_lost`.
pub(crate) fn pick_gone(
    f: &mut editor_core::Sentence,
    role: &str,
    held: impl pncad::document::Put,
) -> core::fmt::Result {
    pncad::document::say!(
        f,
        format_args!("the {role} pick ("),
        held,
        ") is no longer in the document; the tool dropped it"
    )
}

/// Two role-typed seats filled in order.
///
/// The roles travel WITH the seats rather than being re-supplied per
/// call: a drop's event has to name the role, and a value that knew its
/// picks but not what they were for could not compose that sentence.
///
/// A one-seat tool is this value with its second role unused — see
/// [`Seats::one`], which names the same seat twice. The arity is read
/// off the roles in one place (`arity`), and what reads it is
/// [`Seats::pick`] (a one-seat tool REPLACES its pick rather than
/// filling a second slot) and every walk over the seats — the panel
/// line, [`Seats::is_empty`], [`Seats::reconcile`] — which goes one
/// entry per SEAT rather than per slot.
///
/// So the second slot of a one-seat value is never set (only `pick`
/// writes a slot, and on that value it writes the first), and nothing
/// reads it either: an invariant held twice rather than relied on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seats {
    roles: [Seat; 2],
    /// Each seat's pick, its node as the document last spoke it
    /// ([`Seats::respeak`]).
    held: [Option<SpokenNode>; 2],
    /// Which output of its node each seat reads.
    ports: [Port; 2],
    /// **The drawn part each viewport pick hit**: the node whose drawn
    /// part was under the pointer, a copy or a body drawn as itself,
    /// which the seat reads as it is ([`crate::world::seat_read`]).
    /// `None` for a graph pick, which hit no part. Where the person aimed, for a preview drawn where they
    /// aimed.
    through: [Option<RecipeNodeId>; 2],
}

/// **Which output of its node a pick reads** — a seat's, or a boolean
/// member's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Output {
    /// The node read alone: its one output.
    Alone,
    /// One output of a node that defines several and is not a split (a
    /// revolve's body).
    Port(u8),
    /// A split's half, read by its port.
    Half(SplitHalf),
    /// A split picked in the graph, its half not chosen yet.
    HalfPending,
}

impl Output {
    /// The output a read naming `port`, or naming none, reads.
    pub(crate) fn named(port: Option<u8>) -> Self {
        port.map_or(Self::Alone, Self::Port)
    }

    /// **The output a pick of `node` reads at a seat wanting `wanted`**:
    /// the one `port` names (a split's half, by its port), else a
    /// split's half still to choose when the seat takes a body, else the
    /// node alone.
    fn of_pick(
        doc: &Doc<ProfileProgram>,
        node: RecipeNodeId,
        port: Option<u8>,
        wanted: NodeKindWanted,
    ) -> Self {
        let split = matches!(doc.node(node), Some(Node::Split { .. }));
        match port {
            Some(port) if split => {
                SplitHalf::of_output_body(u32::from(port)).map_or(Self::Port(port), Self::Half)
            }
            Some(port) => Self::Port(port),
            None if split && wanted == NodeKindWanted::Body => Self::HalfPending,
            None => Self::Alone,
        }
    }

    /// **The variable read of `node` at this output**: its port, else
    /// the node named alone (a split still waiting for its half
    /// included).
    pub(crate) fn read(self, node: RecipeNodeId) -> Operand {
        match self {
            Self::Port(port) => Operand::output(node, port),
            Self::Half(half) => Operand::output(node, half.port()),
            Self::Alone | Self::HalfPending => Operand::Node(node),
        }
    }
}

/// **Which members of a family a pick reads**, at a seat reading one
/// member ([`Seat::reads_member`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Members {
    /// The read as it is: no family, or a seat that reads one whole.
    Plain,
    /// A family read whole where one member may be chosen.
    Every,
    /// One member, by its index values (`xs[i]`,
    /// [`crate::world::members_of`]).
    One(Vec<i64>),
}

impl Members {
    /// **What a pick reads at `seat`** — the one decision. Not a family
    /// read (`family` false, or a seat reading no member): plain. A seat
    /// taking every member ([`Seat::takes_every`]), or a graph pick
    /// (`drawn` none): every member. Otherwise the member drawn where the
    /// viewport pick hit.
    fn picked(seat: Seat, family: bool, drawn: Option<&[i64]>) -> Self {
        match drawn {
            _ if !(family && seat.reads_member()) => Self::Plain,
            Some(at) if !seat.takes_every() => Self::One(at.to_vec()),
            _ => Self::Every,
        }
    }
}

/// **How a port's members were chosen**, which a re-seat asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Chosen {
    /// By the pick, decided again ([`Members::picked`]) at each seat it
    /// is moved to.
    Picked {
        /// Whether the pick reached a family.
        family: bool,
        /// The member drawn where a viewport pick hit; none for a graph
        /// pick.
        drawn: Option<Vec<i64>>,
    },
    /// By the panel's member row, kept wherever it is moved.
    Row,
}

/// **What a pick reads of its node**: the output, and at a seat reading
/// one member, which members — a split of a family reads one half of
/// one member (`split.above[i]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Port {
    /// The output read.
    pub(crate) output: Output,
    /// The members read of it.
    pub(crate) members: Members,
    /// How they were chosen.
    chosen: Chosen,
}

impl Port {
    /// The node alone, as it is.
    pub(crate) const ALONE: Self = Self {
        output: Output::Alone,
        members: Members::Plain,
        chosen: Chosen::Picked {
            family: false,
            drawn: None,
        },
    };

    /// **What a pick on `picked` reads at `seat`**, of the node and port
    /// the seat reads it as (`read`, [`crate::world::seat_read`]): its
    /// output ([`Output::of_pick`]) and its members ([`Members::picked`]),
    /// for a family from the member drawn where a viewport pick hit
    /// (`body`, [`crate::world::seat_member`]). A list that shows the
    /// family goes on showing the others ([`crate::lists::Plan`]).
    pub(crate) fn at_seat(
        doc: &Doc<ProfileProgram>,
        picked: RecipeNodeId,
        (node, port): (RecipeNodeId, Option<u8>),
        body: Option<u32>,
        seat: Seat,
    ) -> Self {
        let output = Output::of_pick(doc, node, port, seat.wants());
        // A split's half still to choose is a family where either is.
        let read = match output {
            Output::HalfPending => Operand::output(node, SplitHalf::Above.port()),
            output => output.read(node),
        };
        let family = admits_read(doc, &read, NodeKindWanted::Instances);
        let drawn = body
            .filter(|_| family)
            .and_then(|body| crate::world::seat_member(doc, picked, body))
            .map(|(_, at)| at);
        Self {
            output,
            members: Members::picked(seat, family, drawn.as_deref()),
            chosen: Chosen::Picked { family, drawn },
        }
    }

    /// **This port moved to `seat`** by a change of operation: members
    /// the pick chose are decided again for the new seat
    /// ([`Members::picked`]), and members the row chose are kept.
    pub(crate) fn reseated(self, seat: Seat) -> Self {
        let members = match &self.chosen {
            Chosen::Picked { family, drawn } => Members::picked(seat, *family, drawn.as_deref()),
            Chosen::Row => self.members.clone(),
        };
        Self { members, ..self }
    }

    /// **The variable `node` is read by at this port** ([`Output::read`]):
    /// for a member read, the family's.
    pub(crate) fn read(&self, node: RecipeNodeId) -> Operand {
        self.output.read(node)
    }

    /// **The body read of `node` at this port**: [`Self::read`], one
    /// member of it indexed ([`crate::combine::member_read`]).
    pub(crate) fn body_read(&self, node: RecipeNodeId) -> BodyRead<Formula> {
        match &self.members {
            Members::One(at) => crate::combine::member_read(self.read(node), at),
            Members::Plain | Members::Every => BodyRead::plain(self.read(node)),
        }
    }

    /// This port with its half chosen, where it waits for one.
    pub(crate) fn chosen(self, half: SplitHalf) -> Self {
        let output = match self.output {
            Output::HalfPending => Output::Half(half),
            other => other,
        };
        Self { output, ..self }
    }

    /// This port reading one member (`Some`), or every member again
    /// (`None`), where it reads a family; chosen in the row, so a re-seat
    /// keeps it.
    pub(crate) fn chosen_member(self, at: Option<Vec<i64>>) -> Self {
        match self.members {
            Members::Plain => self,
            Members::Every | Members::One(_) => Self {
                members: at.map_or(Members::Every, Members::One),
                chosen: Chosen::Row,
                ..self
            },
        }
    }

    /// Whether this port holds a split whose half is still to choose.
    pub(crate) fn awaits_half(&self) -> bool {
        self.output == Output::HalfPending
    }

    /// Whether this port reads one member of a family.
    pub(crate) fn reads_one_member(&self) -> bool {
        matches!(self.members, Members::One(_))
    }

    /// Whether this port reads a family whose member a panel may
    /// choose: whole, or one member.
    pub(crate) fn reads_family(&self) -> bool {
        self.members != Members::Plain
    }
}

/// **A family member's index values as an indexed read spells them**:
/// `[1]`, `[0, 2]`.
pub(crate) fn member_said(at: &[i64]) -> String {
    let at: Vec<String> = at.iter().map(ToString::to_string).collect();
    format!("[{}]", at.join(", "))
}

/// **A pick as the panel says it**: the node said by `by`, a node `by`
/// does not hold as the tool kept it (`kept`, its last label), the
/// member it reads (`[1]`, or the family whole), and the half it reads
/// or still waits for. A family read whole is "every member" where the
/// seat takes them all at once ([`Seat::takes_every`]).
pub(crate) fn pick_said(
    by: Speaker<'_>,
    kept: &SpokenNode,
    port: &Port,
    seat: Seat,
) -> pncad::document::Sentence {
    let held = HeldNodes::of_nodes(by.document(), [kept.clone()]);
    let member = match &port.members {
        Members::One(at) => member_said(at),
        Members::Every if seat.takes_every() => ", every member".to_owned(),
        Members::Every | Members::Plain => String::new(),
    };
    let half = match port.output {
        Output::Half(half) => format!(", {} half", half.name()),
        Output::HalfPending => ", half not chosen".to_owned(),
        Output::Alone | Output::Port(_) => String::new(),
    };
    pncad::document::sentence!(by.or_held(&held).node(kept.id()), member, half)
}

impl Seats {
    /// Two empty seats in their roles.
    pub const fn new(roles: [Seat; 2]) -> Self {
        Self {
            roles,
            held: [None, None],
            ports: [Port::ALONE, Port::ALONE],
            through: [None, None],
        }
    }

    /// One empty seat: the role twice, so a pick always lands in it and
    /// a reconcile can only ever drop it once (both slots hold the same
    /// `Option`'s worth of state because only the first is ever set).
    pub const fn one(role: Seat) -> Self {
        Self::new([role, role])
    }

    /// The pick in seat `i` (0 or 1).
    pub fn held(&self, i: usize) -> Option<RecipeNodeId> {
        self.held.get(i)?.as_ref().map(SpokenNode::id)
    }

    /// **The read seat `i` holds**: its node's port where the pick
    /// named one (a split's half), else the node read alone — for a
    /// member read, its family ([`Self::body_read`] says the member).
    pub fn read(&self, i: usize) -> Option<Operand> {
        let node = self.held(i)?;
        Some(self.ports[i].read(node))
    }

    /// **The body read seat `i` holds**: [`Self::read`], indexed where
    /// the seat reads one member of a family.
    pub fn body_read(&self, i: usize) -> Option<BodyRead<Formula>> {
        let node = self.held(i)?;
        Some(self.ports[i].body_read(node))
    }

    /// **The half a seat holding a split reads**, chosen after a graph
    /// pick named the split alone; a no-op on a seat holding anything
    /// else.
    pub fn choose_half(&mut self, i: usize, half: SplitHalf) {
        if let Some(port) = self.ports.get_mut(i) {
            *port = core::mem::replace(port, Port::ALONE).chosen(half);
        }
    }

    /// **The member a seat holding a family reads**, by its index
    /// values ([`crate::world::members_of`]), chosen in place of the
    /// family whole or of another member; a no-op on a seat holding
    /// anything else.
    pub fn choose_member(&mut self, i: usize, at: Vec<i64>) {
        if let Some(port) = self.ports.get_mut(i) {
            *port = core::mem::replace(port, Port::ALONE).chosen_member(Some(at));
        }
    }

    /// Whether seat `i` holds a split whose half is still to choose.
    pub fn awaits_half(&self, i: usize) -> bool {
        self.ports.get(i).is_some_and(Port::awaits_half)
    }

    /// Whether seat `i` reads a family, whole or one member: a seat
    /// whose member a panel may choose.
    pub fn reads_family(&self, i: usize) -> bool {
        self.ports.get(i).is_some_and(Port::reads_family)
    }

    /// **Seat `i`'s pick as the panel says it** ([`pick_said`]) by
    /// `by`, a node `by` does not hold by the label the seat kept: the
    /// item [`seat_line`] composes; `None` for an open seat.
    pub(crate) fn said(&self, by: Speaker<'_>, i: usize) -> Option<pncad::document::Sentence> {
        let kept = self.held[i].as_ref()?;
        Some(pick_said(by, kept, &self.ports[i], self.roles[i]))
    }

    /// Seat `i`'s role.
    pub fn role(&self, i: usize) -> Seat {
        self.roles[i]
    }

    /// Whether any seat holds a pick.
    pub fn is_empty(&self) -> bool {
        self.each().all(|(_, held)| held.is_none())
    }

    /// **How many seats this value has**: one when its role names
    /// itself twice ([`Seats::one`]), else two — the one place the
    /// arity is read off the roles.
    fn arity(&self) -> usize {
        if self.roles[0] == self.roles[1] { 1 } else { 2 }
    }

    /// Each seat's role and what it holds, in seat order — one entry
    /// per SEAT, so a one-seat tool's unused second slot is not one.
    fn each(&self) -> impl Iterator<Item = (Seat, Option<RecipeNodeId>)> + '_ {
        (0..self.arity()).map(|i| (self.roles[i], self.held(i)))
    }

    /// Fill the first empty seat; with both full, REPLACE the second
    /// (the module docs' pick rule) — **unless the seat that would
    /// take the pick cannot hold this KIND of node and the other seat
    /// can**, in which case it lands in the seat it can only have
    /// been meant for.
    ///
    /// The narrow condition is the point (module docs): a pick that
    /// fits both seats, or neither, follows the plain rule, so the
    /// roles still fill in order and a re-pick still replaces the
    /// last. What the routing removes is the one move that could only
    /// ever refuse — a pick clicked into a seat of another kind — where
    /// the other seat is the only thing the click can have meant.
    ///
    /// **A pick on a copy seats the copy** ([`crate::world::seat_read`];
    /// Ev, PR 6353): a placement's row, or the copy it draws, is a pick
    /// of that copy, which is what a tool authors against — a split's
    /// half by its port. `body` is the output a viewport pick hit; a
    /// graph pick names none, and a split picked so waits for its half
    /// ([`Seats::choose_half`]).
    pub fn pick(&mut self, doc: &Doc<ProfileProgram>, node: RecipeNodeId) {
        self.pick_at(doc, node, None);
    }

    /// [`Seats::pick`] of the output `body` a viewport pick hit.
    pub fn pick_at(&mut self, doc: &Doc<ProfileProgram>, node: RecipeNodeId, body: Option<u32>) {
        // A viewport pick names the body it hit; a graph pick names none.
        let through = body.map(|_| node);
        let picked = node;
        let read = crate::world::seat_read(doc, node, body);
        let (node, port) = read;
        let state = |seat: Seat| Port::at_seat(doc, picked, read, body, seat);
        // **A one-seat tool has one seat, and its role names itself
        // twice to say so** (`Seats::one`) — so a pick can only
        // land in the first slot, and the second is not a seat to
        // route to or to reconcile.
        //
        // Stated here rather than left to the rule below, which is
        // written over the first EMPTY slot: on a one-seat tool that
        // sends a second pick to a slot nothing reads, and the pick
        // is then a click that silently did nothing.
        let said = Some(doc.spoken(node));
        if self.arity() == 1 {
            self.held[0] = said;
            self.ports[0] = state(self.roles[0]);
            self.through[0] = through;
            return;
        }
        let plain = usize::from(self.held[0].is_some());
        let other = 1 - plain;
        let fits = |seat: usize| admits_pick(doc, node, port, self.roles[seat].wants());
        let seat = if fits(other) && !fits(plain) {
            other
        } else {
            plain
        };
        self.held[seat] = said;
        self.ports[seat] = state(self.roles[seat]);
        self.through[seat] = through;
    }

    /// Empty every seat — the chrome's "start the picks over" door.
    ///
    /// Recorded ergonomic limit of the pick rule: once both seats are
    /// full, a further pick that the SECOND seat's kind admits replaces
    /// the second, so a wrong first pick of a kind both seats admit is
    /// corrected by clearing and re-picking, not by a third click.
    /// (A pick only the first seat admits is routed there — see
    /// [`Seats::pick`] — which is this limit's other half, lifted.) A
    /// per-seat re-pick affordance is chrome a later unit can add
    /// without touching this value.
    pub fn clear(&mut self) {
        self.held = [None, None];
        self.ports = [Port::ALONE, Port::ALONE];
        self.through = [None, None];
    }

    /// **The held picks' nodes, spoken again from `doc`**, the shown
    /// document after an operation ([`SpokenNode::respoken`]'s rule): a
    /// node `doc` holds takes its label now, and one it no longer holds
    /// keeps the last it had, which is what a drop names it by.
    pub fn respeak(&mut self, doc: &Doc<ProfileProgram>) {
        respeak_each(&mut self.held, doc);
        self.drop_stale_through(doc);
    }

    /// **A drawn part that no longer draws its seat's pick is forgotten**:
    /// gone from the document, or no longer the node the seat holds. The
    /// pick stands; where it was aimed is no longer drawn.
    fn drop_stale_through(&mut self, doc: &Doc<ProfileProgram>) {
        for i in 0..2 {
            let held = self.held(i);
            if let Some(part) = self.through[i]
                && (doc.node(part).is_none()
                    || Some(crate::world::seat_read(doc, part, None).0) != held)
            {
                self.through[i] = None;
            }
        }
    }

    /// Re-read the held picks against the document, dropping any whose
    /// node is gone (module docs: the survival semantics). Returns the
    /// typed drops.
    pub fn reconcile(&mut self, doc: &Doc<ProfileProgram>) -> Vec<SeatEvent> {
        let mut events = Vec::new();
        for i in 0..self.arity() {
            if self.held[i]
                .as_ref()
                .is_some_and(|node| doc.node(node.id()).is_none())
                && let Some(node) = self.held[i].take()
            {
                self.ports[i] = Port::ALONE;
                self.through[i] = None;
                events.push(SeatEvent::PickLost {
                    seat: self.roles[i],
                    node,
                });
            }
        }
        self.drop_stale_through(doc);
        events
    }

    /// **The drawn part seat `i`'s viewport pick hit** (the field's
    /// rule), `None` for a graph pick or an empty seat.
    pub fn through(&self, i: usize) -> Option<RecipeNodeId> {
        self.through.get(i).copied().flatten()
    }

    /// Seat `i`'s pick, or the typed "still empty" refusal naming it.
    ///
    /// # Errors
    ///
    /// [`SeatError::Empty`] when that seat holds nothing.
    pub fn require(&self, i: usize) -> Result<RecipeNodeId, SeatError> {
        self.held(i).ok_or(SeatError::Empty {
            seat: self.roles[i],
        })
    }

    /// Seat `i`'s read, or the typed refusal naming it: still empty, or
    /// a split whose half is not chosen.
    ///
    /// # Errors
    ///
    /// [`SeatError::Empty`] when that seat holds nothing,
    /// [`SeatError::HalfUnchosen`] when it holds a split read alone.
    pub fn require_read(&self, i: usize) -> Result<Operand, SeatError> {
        self.require(i)?;
        if self.awaits_half(i) {
            return Err(SeatError::HalfUnchosen {
                seat: self.roles[i],
            });
        }
        self.read(i).ok_or(SeatError::Empty {
            seat: self.roles[i],
        })
    }

    /// Seat `i`'s body read ([`Self::body_read`]), or the typed refusal
    /// naming it.
    ///
    /// # Errors
    ///
    /// [`Self::require_read`]'s.
    pub fn require_body_read(&self, i: usize) -> Result<BodyRead<Formula>, SeatError> {
        let node = self.require(i)?;
        if self.awaits_half(i) {
            return Err(SeatError::HalfUnchosen {
                seat: self.roles[i],
            });
        }
        Ok(self.ports[i].body_read(node))
    }
}

/// **Whether a seat wanting `wanted` can hold this pick**, for routing
/// only ([`Seats::pick`]): a port read is the variable it names, and a
/// split read alone may still become either half, so a body seat can
/// hold it until its half is chosen.
fn admits_pick(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    port: Option<u8>,
    wanted: NodeKindWanted,
) -> bool {
    match port {
        Some(port) => crate::session::admits_read(doc, &Operand::output(node, port), wanted),
        None => {
            admits(doc, node, wanted)
                || (wanted == NodeKindWanted::Body
                    && matches!(doc.node(node), Some(Node::Split { .. })))
        }
    }
}

/// **Whether a seat wanting `wanted` has a use for what `selection`
/// picks**: a face, an edge or a vertex is asked as the node whose body
/// it is on ([`crate::session::Selection::seat_node`]).
///
/// Wider than the commit's gate at a body seat: any node holding a body
/// or several is one, since such a pick is seated, and what one seat
/// cannot read of it (a split's half unchosen, a family where one body is
/// wanted) is chosen or refused from there, in words.
pub(crate) fn has_a_use(
    doc: &Doc<ProfileProgram>,
    selection: &crate::session::Selection,
    wanted: NodeKindWanted,
) -> bool {
    selection.seat_node().is_some_and(|node| match wanted {
        NodeKindWanted::Body => doc
            .outputs(node)
            .into_iter()
            .filter_map(|var| doc.var(var))
            .any(|var| {
                matches!(
                    var.kind(),
                    pncad::document::VarKind::Body | pncad::document::VarKind::Bodies
                )
            }),
        NodeKindWanted::Instances | NodeKindWanted::Profile | NodeKindWanted::Path => {
            admits(doc, node, wanted)
        }
    })
}

/// **Each held node spoken again from `doc`** ([`SpokenNode::respoken`]):
/// the seats' picks and the placement editor's.
pub(crate) fn respeak_each(held: &mut [Option<SpokenNode>], doc: &Doc<ProfileProgram>) {
    for node in held.iter_mut().flatten() {
        *node = node.respoken(doc);
    }
}

/// **The line a seated tool's panel shows for its held picks**: each
/// seat's role and the feature it holds, in the order the tool's
/// [`Seats`] declares them — so a reader can tell which pick is in
/// which role, the fact that decides what a subtraction removes.
///
/// Takes the value that owns the roles rather than a list of them: a
/// panel that re-listed its tool's roles could name them in another
/// order, or name ones the tool no longer has, and still compile.
///
/// Each item is said in the words a seat's drop notice uses
/// ([`SeatEvent`]): the role by [`Seat::name`] and the pick by `by`,
/// the landed speaker the chrome speaks
/// ([`crate::frame::landed_speaker`]), a node it no longer holds by the
/// label the seat kept — the label the drop notice says — so the panel
/// and the notice about the same pick call it one thing.
pub fn seat_line(seats: &Seats, by: Speaker<'_>) -> pncad::document::Sentence {
    picks_line(seated(seats, by))
}

/// **One item of a held-picks line**: the seat's role, and the pick it
/// holds, `None` while it is open.
pub(crate) type Seated = (String, Option<pncad::document::Sentence>);

/// [`seat_line`]'s items.
pub(crate) fn seated(seats: &Seats, by: Speaker<'_>) -> Vec<Seated> {
    (0..seats.arity())
        .map(|i| (seats.roles[i].name().to_owned(), seats.said(by, i)))
        .collect()
}

/// **The composition of the seated tools' held-picks line**: [`NONE_PICKED`] while nothing is held, else one
/// `role: pick` item per seat, [`NONE_PICKED`] for an open one, joined on `"; "`.
/// [`seat_line`] reaches it for the tools whose state is [`Seats`], and
/// the boolean panel for its member list. Each caller spells its own
/// items; the shape, the empty sentence and the mark are this function's.
/// A mate row's seats are said a side at a time instead, each a word and
/// a swatch ([`crate::placement::PlacementEditor::seats`]).
///
/// **The mark is a literal, and this function is its only spelling.**
/// It is deliberately not [`crate::frame::LIST_SEPARATOR`], which it
/// shares two characters with: that constant is what ONE notice puts
/// between the items of a list of its own — items a counted preamble
/// introduces, inside an enclosing sentence. This is a panel label,
/// not a notice: it reaches no [`crate::frame::Message`], nothing
/// counts the picks and no preamble introduces them. Reading the
/// constant here would put a line outside that population under its
/// edits (`crates/viewer/README.md`, "The third consumer was the
/// second level misread"). Nor does the mark earn a constant of its
/// own: nothing splits a panel line back into its items, so there is
/// no hold for a name to carry.
/// **What a panel says of a pick it does not hold**: an open seat in a
/// held-picks line ([`open_pick`]), a line holding nothing at all, and
/// a form's latch row with no face latched
/// (`crate::drafts::latch_said`). The one spelling of an empty pick in
/// a panel; what a commit waiting on that pick says is its
/// [`SeatError`].
pub(crate) const NONE_PICKED: &str = "none picked";

/// **An open pick, named by its role** — `role: none picked`, the item a
/// held-picks line gives an open seat, and the blend tool's edge line
/// with no edge held.
pub(crate) fn open_pick(role: impl crate::nodes::Plain) -> String {
    format!("{role}: {NONE_PICKED}")
}

pub(crate) fn picks_line<R: crate::nodes::Plain>(
    picks: impl IntoIterator<Item = (R, Option<pncad::document::Sentence>)>,
) -> pncad::document::Sentence {
    use pncad::document::Sentence;
    let picks: Vec<_> = picks.into_iter().collect();
    if picks.iter().all(|(_, held)| held.is_none()) {
        return Sentence::from(NONE_PICKED);
    }
    Sentence::joined(
        picks.into_iter().map(|(role, held)| match held {
            Some(held) => {
                let mut item = Sentence::from(format!("{role}: "));
                item.append(held);
                item
            }
            None => Sentence::from(open_pick(role)),
        }),
        "; ",
    )
}
