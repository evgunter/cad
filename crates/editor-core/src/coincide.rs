//! **The coincidence door** (D10): the one place where it is decided
//! whether a coincidence an operation decided from values holds
//! structurally — across the family, not only at the current values.
//!
//! The kernel records each value decision as a [`topo::Coincidence`]
//! keyed in the deciding operation's inputs. The evaluation names each
//! row's cells by their [`StableName`]s in those inputs' tables
//! ([`NamedCoincidence`], carried on [`crate::eval::NodeValue`]), so a
//! row survives whatever the operation, or a later one, does to its
//! cells. [`prove`] tries the door's rungs in order, and a rung may
//! only prove more than the rungs before it. The
//! `unproven-coincidence` check ([`crate::CheckId::UnprovenCoincidence`])
//! reports each row the door leaves [`Proof::Unproven`].
//!
//! **Three rungs.** The first, [`Rung::SameConstruction`], is the same
//! construction read twice. Each cell is walked from the read it
//! entered the deciding operation through, down its name's
//! carry-through segments and the maps its read passes (a placement's
//! copy, a pattern's instance, a mirror's image), to the node that
//! minted it ([`construction`]); two cells are one construction when
//! they reach one origin through one chain of maps. A reflection fixes
//! its plane, so a cell on the plane's face read through the mirror is
//! that cell read again. A plane read off a face is that face's
//! construction ([`plane`]), so a split's section face and the face its
//! tool reads are one origin. A split's halves each hold a copy of one
//! crossing, its sense against that half, and the walk reads both
//! against the `Above` half ([`crossing`]), so the two copies are one
//! construction. A row laying an edge or a vertex on a face is that
//! rung's where the one lies on the face as its minter built it
//! ([`lies_on`]): a rim on its cap, a split's crossing vertex or
//! section edge on its tool's plane. Provenance is the document's: the walk
//! reads the recipe and the names, never a stamp the kernel carries.
//!
//! **A mate is that rung's statement** (`[coincidence.structural]`):
//! the two poses a mate of a pinning bundle equates, each read in a
//! copy that holds it where that mate's side reads it
//! ([`crate::mate::reads_in`]), are one construction read twice, with
//! the sense the mate's flips state, and being one construction is the
//! equivalence the mates generate, closed over every pose kind
//! ([`stated::Stated`]). A band a revolve mints, or a wall a screw
//! sweeps, is about that node's own `axis` output
//! ([`stated::axis_of`]), so coaxiality is "one `Axis` read twice,
//! directly or as projections of one construction": two faces whose
//! planes are one class, or two cells whose axes are, are that rung's ([`stated_by_the_mates`]). A placed copy's frame is
//! the construction its bundle states (`[placement.placement]`), so no
//! replay reads the fold: the door reads what the mates state, and
//! replays where they state nothing; the replay reads two cylinders'
//! axes as the mates state them, and their radii and senses off its
//! carriers.
//! What a pose determines is stated with it: the plane of a flag, the axis
//! and the point of a pivot. What each part builds about its own flag or
//! pivot is the part's operations' to say, so the replay reads it there
//! ([`mated`]): two planes that run along one mated flag's line, at one lean
//! and one distance off it, or a rim's face and the wall about a pivot's
//! axis, each in the coordinates of its own part's pose. Only a bundle the
//! doors admit states anything ([`crate::mate::solve::admits`]). A standoff
//! equates no face's plane with another's, and a copy another bundle moves
//! holds the face where the mate does not read it, so neither is stated
//! here. An unproven row between two
//! cells with an axis names the first of one axis, one radius and one
//! sense the door did not establish ([`Axes`]).
//!
//! **A traced profile is that rung's statement too** ([`traced`]): a
//! tangency row between a face and an extrude's wall over a piece that
//! leaves the face's trace along its tangent holds where the face is
//! itself an extrude's wall, which its own construction slides along its
//! axis, and the extrude runs along that axis: a straight extrude's
//! frame's `z` one `Axis` with the face's, or, read off the replay, the
//! face's axis along the extrude's translation as a polynomial identity
//! (a profile on a cap of the face's own sweep, whose normal and
//! generator are one heading).
//! A wall that would keep the tangency but for its heading names where
//! to draw ([`Recourse::ReadTheAxis`]).
//!
//! A profile's junction no constructor made is a row of the profile
//! node itself, its cells the two pieces that meet there
//! ([`NamedCell::Piece`]); each piece is its own construction, so no
//! rung of today's proves one.
//!
//! A row the first rung leaves is read off a replay, at `Sym` with every
//! variable a symbol, of what the rows left read of the document
//! ([`replay`]): the kernel's own
//! carrier-pair verdict on the two cells' symbolic carriers, or, for
//! two planes whose verdict over their faces does not discharge, their
//! verdict over the ball enclosing them ([`Rung::CarrierVerdict`]),
//! then the deciding margin's identity
//! ([`Rung::MarginIdentity`]). A row no rung proves is
//! [`Proof::Unproven`]: it holds at the current values, and the door
//! has not shown that it holds across the family. What would prove it
//! ([`Recourse`]) is a particular edit only where the document with that
//! edit made establishes what is missing ([`edit`]): a mate where one of
//! two placed copies can still carry it, and otherwise one variable read
//! for two.
//!
//! **A row at rest the first rung leaves** is read off the replay's
//! copies: the replay folds each bundle those rows read at `Sym` like any
//! other operation, resolving the parts those nodes instance and no
//! other, and runs the carrier verdict on the two copies' faces. The census itself is not
//! re-run, so a row at rest between anything but two faces has no form
//! the door reads, and one whose replay decides the pair otherwise is
//! [`Unreplayed::OtherDecisions`]. Parts are resolved only where such a
//! row is left, and for a tangency, whose traced face may be a part's: the
//! part's document says what swept it. A node's row on a part is not replayed, and a row at
//! rest between two of a part's pieces is neither walked nor replayed
//! ([`Unreplayed::ThroughAPart`]).

use core::fmt;

use geom_core::MarginDiag;

use crate::finding::Depth;
use crate::names::{
    EntityKey, EntityRef, NameTable, NamingError, ProfileEdgeRef, RoleSeg, StableName,
};
use crate::node::{Node, RecipeNodeId};

mod ask;
mod cut;
mod edit;
mod kept;
mod mated;
mod replay;
mod stated;
mod whole;

pub(crate) use stated::meet_by_construction;

pub use kept::KeptProofs;
pub use replay::with_replay_session;

/// The nodes a replay of `row` runs with what they read
/// ([`replay::reads_of`]), for a test that times the replay alone.
#[cfg(any(test, feature = "test-support"))]
pub fn reads_of(
    doc: &crate::ProfileDoc,
    node: RecipeNodeId,
    row: &NamedCoincidence,
) -> Vec<RecipeNodeId> {
    replay::reads_of(doc, node, &Decided::of(row))
}

/// **What a contact record's positional input is**: the input a
/// [`topo::Backing::Carried`] names by its position, as the value that
/// holds the record publishes it ([`crate::Carry::cited_inputs`]).
/// A carried citation names that input's record, which cites its own
/// backing, so a chain of them ends at a row a node decided.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CitedInput {
    /// An operand the node reads, by its read.
    Read(crate::VarId),
    /// The part an instance places: its product's records.
    Part(crate::ident::DocRef),
}

/// **One coincidence an operation decided from values**, its cells
/// named in the tables of the inputs the decision read.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedCoincidence {
    /// The cells decided: for a [`topo::Relation::Meet`], the two or
    /// more cells that meet, sorted, each once; for every other
    /// relation, two, in the order the decision read them.
    pub cells: Vec<NamedCell>,
    /// What was decided between them.
    pub relation: topo::Relation,
    /// Where it was decided.
    pub site: topo::DecisionSite,
    /// The margin that decision read: Zero, or in band where a
    /// declaration bridged it ([`topo::Coincidence::margin`]).
    pub margin: MarginDiag,
    /// How that margin's Zero was discharged.
    pub discharge: topo::Discharge,
    /// Which of the node's decisions it is.
    pub origin: RowOrigin,
}

/// **Which decision of a node's evaluation a row is** (DM4: a union's
/// rows are its evaluation's decisions).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RowOrigin {
    /// The node's own operation decided it.
    Node,
    /// A union's, an intersect's or a subtract's judgement of the
    /// members at these places in its list (a subtract's kept body
    /// first, then its tools), the lesser first: one of the node's rows
    /// that are order-free modulo the members' places.
    Judged {
        /// The two members' places.
        pair: [u32; 2],
    },
    /// The fold step of a union, an intersect or a subtract of three
    /// members or more that folds in the member at this place in its
    /// list. These rows follow the member order (DM4).
    Fold {
        /// The member's place.
        step: u32,
    },
}

/// **A row as the door reads it**: its cells, what was decided between
/// them and where. The door is handed this and not the row, so no proof
/// reads the numbers the build decided by, nor which of the node's
/// decisions it was.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Decided {
    cells: Vec<NamedCell>,
    relation: topo::Relation,
    site: topo::DecisionSite,
}

impl Decided {
    /// `row`, as the door reads it.
    fn of(row: &NamedCoincidence) -> Self {
        Self {
            cells: row.cells.clone(),
            relation: row.relation,
            site: row.site,
        }
    }
}

impl NamedCoincidence {
    /// **A meeting of `cells` at one point** ([`topo::Relation::Meet`]):
    /// the cells sorted, each once.
    ///
    /// # Errors
    ///
    /// [`NamingError::Emission`] where fewer than two cells remain: a
    /// point decided on the cell it is, which states nothing.
    pub(crate) fn meet(
        mut cells: Vec<NamedCell>,
        site: topo::DecisionSite,
        (margin, discharge): (MarginDiag, topo::Discharge),
        origin: RowOrigin,
    ) -> Result<Self, NamingError> {
        cells.sort();
        cells.dedup();
        if cells.len() < 2 {
            return Err(NamingError::Emission { what: MEET_OF_ONE });
        }
        Ok(Self {
            cells,
            relation: topo::Relation::Meet,
            site,
            margin,
            discharge,
            origin,
        })
    }

    /// **Whether `self` and `other` are decided at one point**: both
    /// name one member vertex. A row naming a vertex decides at that
    /// vertex, whatever its relation; a row naming none fixes no point
    /// by its cells, so it is at one point with no other row.
    #[must_use]
    pub(crate) fn at_one_vertex(&self, other: &Self) -> bool {
        self.cells.iter().any(|c| {
            matches!(c, NamedCell::Entity { name, .. } if name.kind == crate::names::EntityKind::Vertex)
                && other.cells.contains(c)
        })
    }
}

/// A coincidence row's cell is of an input the node read, and that
/// input's table names no entity at its key ([`name_rows`]).
pub(crate) const ROW_CELL_NOT_IN_TABLE: &str =
    "a coincidence row names a cell its input's table does not name";

/// `cell`'s name in `table`, the names of one body: an output's own table
/// holds that output's body at index 0, whichever output it is.
pub(crate) fn cell_name(table: &NameTable, cell: topo::Cell) -> Option<&StableName> {
    let key = match cell {
        topo::Cell::Vertex(v) => EntityKey::Vertex(v),
        topo::Cell::Edge(e) => EntityKey::Edge(e),
        topo::Cell::Face(f) => EntityKey::Face(f),
    };
    table.name_of(&EntityRef { body: 0, key })
}

/// **The touches a door's gate recorded of the cells it made**
/// ([`topo::MadeRead::rows`]), each cell named as the door's output reads
/// it: `output`, whose own table is `table`. The cells are the door's own,
/// so no input of it names them.
///
/// # Errors
///
/// [`NamingError::Emission`] ([`ROW_CELL_NOT_IN_TABLE`]) for a cell
/// `table` does not name.
pub(crate) fn name_made(
    rows: Vec<topo::OwnRow>,
    output: crate::VarId,
    table: &NameTable,
) -> Result<Vec<NamedCoincidence>, NamingError> {
    rows.into_iter()
        .map(|row| {
            let cells = row
                .every_cell()
                .map(|cell| {
                    let name = cell_name(table, cell).cloned();
                    name.map(|name| NamedCell::Entity {
                        input: output,
                        name,
                    })
                    .ok_or(NamingError::Emission {
                        what: ROW_CELL_NOT_IN_TABLE,
                    })
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok(NamedCoincidence {
                cells,
                relation: row.relation,
                site: row.site,
                margin: row.margin,
                discharge: row.discharge,
                origin: RowOrigin::Node,
            })
        })
        .collect()
}

/// A meeting that resolves to fewer than two cells.
const MEET_OF_ONE: &str = "a coincidence meeting resolves to fewer than two cells";

/// One cell of a [`NamedCoincidence`].
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NamedCell {
    /// An entity of an input body of the deciding node, by the read it
    /// entered through and its name in that read's table.
    Entity {
        /// The read the deciding node took the entity in through.
        input: crate::VarId,
        /// Its name there.
        name: StableName,
    },
    /// The plane the deciding node cuts with: its tool read, a pose
    /// rather than a cell of any body.
    Tool {
        /// The tool read.
        input: crate::VarId,
        /// The role the tool is read through, `None` for a plane read
        /// plainly.
        role: Option<crate::pose::PoseRole>,
    },
    /// A piece of the deciding profile itself: a junction's two
    /// segments, each named by the piece it is (`names/README.md`, "N1,
    /// the profile pieces").
    Piece {
        /// The profile node.
        profile: RecipeNodeId,
        /// The piece.
        piece: ProfileEdgeRef,
    },
}

/// **What the door decided about a row.**
#[derive(Clone, Debug, PartialEq)]
pub enum Proof {
    /// The coincidence holds structurally, proved by this rung.
    Structural(Rung),
    /// No rung proves it structural. It holds at the current values;
    /// whether it holds across the family the door has not shown.
    Unproven {
        /// What separates the cells' constructions.
        residual: Residual,
        /// What would make the coincidence structural.
        recourse: Recourse,
    },
}

/// The rung of the door that proved a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rung {
    /// The cells are one construction read as many times: one origin,
    /// reached through one chain of maps, or two poses the mates make
    /// one ([`stated_by_the_mates`]).
    SameConstruction,
    /// The kernel's carrier-pair verdict, run on the two cells'
    /// carriers in the replay at `Sym`, decided them one carrier, every
    /// Zero it stands on proven by the symbolic tier, the ones the
    /// carriers' forms were chosen on among them; for two planes whose verdict over their faces did not discharge, their verdict
    /// over the ball enclosing them did.
    CarrierVerdict,
    /// A margin read in the replay at `Sym` is proven zero by the
    /// symbolic tier: the deciding margin; or what the first rung left of
    /// a statement, a traced sweep's heading off the traced face's axis
    /// ([`traced`]), or what differs between two planes each read against
    /// the pose the mates make one ([`mated`]). Every Zero a form it reads
    /// was chosen on is proven too.
    MarginIdentity,
}

/// **The door was canceled** before it decided every row: the token
/// [`prove`] was handed was canceled, in the replay or between the
/// rows it discharges. It decided nothing it can report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Canceled;

impl fmt::Display for Canceled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the coincidence door was canceled")
    }
}

impl core::error::Error for Canceled {}

/// **Why the replay at `Sym` proved nothing about a row.**
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Unreplayed {
    /// The replay produced no value at the deciding node: it refused or
    /// escalated there, or somewhere upstream.
    Refused,
    /// The replay produced a value, and took other decisions there: no
    /// row of its own at that site and ordinal names these cells, or,
    /// for an at-rest row, its carrier verdict on the two copies' faces
    /// decides them other than one carrier of the row's relation.
    OtherDecisions,
    /// The replay took the decision, and neither the carrier-pair
    /// verdict nor the margin is identically zero within the door's
    /// budget: it is a coincidence of values, as far as the door can
    /// tell.
    Numeric,
    /// The row stands on a part, which the replay does not read
    /// through. Three rows are left so:
    ///
    /// - an at-rest row the door was handed no resolver for;
    /// - a node's row where the node stands on an instance;
    /// - an at-rest row between two of a part's pieces (a cut of an
    ///   instance's copy censuses them), whose cells are spelled in the
    ///   part's document and are neither walked nor replayed here.
    ///
    /// The recourse is the assertion in each.
    ThroughAPart,
    /// The row is not replayed: an at-rest census row between cells
    /// other than two faces one carrier (the census itself is not
    /// re-run), and every row of a document of a payload the evaluator
    /// does not read.
    NotReplayed,
    /// The replay could not read one cell's body into the frame the
    /// carrier verdict is decided in (D10 `[placement.frame]`): the
    /// relative map overflowed, or the kernel refused the mapped body.
    Frame,
    /// The replay ran out of member budget
    /// ([`crate::Halted::Exhausted`]) at or before the node the
    /// row was decided at.
    Exhausted,
    /// The replay could not read the extent of the two faces that it
    /// reads their axes' data over, for the pair door's reason
    /// ([`topo::boolean::cylinder_pair_data`]).
    Extent(topo::boolean::PairUnread),
}

impl fmt::Display for Unreplayed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Refused => "the replay with every variable a symbol produced no value there",
            Self::OtherDecisions => {
                "the replay with every variable a symbol took other decisions there"
            }
            Self::Numeric => {
                "with every variable a symbol, neither the carriers' verdict nor the deciding \
                 margin is shown identically zero within the door's budget"
            }
            Self::ThroughAPart => {
                "the row stands on a part, which the replay with every variable a symbol does \
                 not read through"
            }
            Self::NotReplayed => "the row is not replayed with every variable a symbol",
            Self::Frame => {
                "the replay with every variable a symbol could not read one cell's body into \
                 the frame its carriers are decided in"
            }
            Self::Exhausted => {
                "the replay with every variable a symbol ran out of member budget before the \
                 row's node"
            }
            Self::Extent(_) => {
                "the replay with every variable a symbol could not read the two faces' extent \
                 its axes are compared over"
            }
        })
    }
}

/// **A cell's construction**, as the door reads it off the document:
/// where its carrier comes from ([`Origin`]) and the maps met on the
/// way from the read to it, outermost first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Construction {
    /// Where the cell's carrier comes from.
    pub origin: Origin,
    /// The maps between the origin and the read.
    pub maps: Vec<Map>,
}

/// **Where a cell's carrier comes from.**
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Origin {
    /// An entity, as the node that minted it named it: its role there,
    /// piece qualifiers dropped, since every piece of an entity lies on
    /// its one carrier.
    Minted(StableName),
    /// A plane read off no face ([`plane`]): the pose, through the
    /// role it is read through (`None` for the pose itself). A split's
    /// tool, every section face the split mints on it, and a mirror's
    /// plane.
    Pose(crate::VarId, Option<crate::pose::PoseRole>),
    /// A profile's piece: the step of that profile that drew it, and
    /// its role there.
    Piece(RecipeNodeId, ProfileEdgeRef),
}

/// **Why the walk reached no construction.** Each arm names where it
/// stopped: a node, the read no live operation outputs
/// ([`Self::Unread`]), or the instance a part's cell entered through
/// ([`Self::InAPart`]), whose part the walk does not enter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unwalked {
    /// The read passes this node, which neither carries the name
    /// verbatim (N1) nor minted it.
    Through(RecipeNodeId),
    /// The name's outermost segment at this node is one the partition
    /// does not place (`names::attribute`), or the name has none.
    Unclassified(RecipeNodeId),
    /// A carried segment at this node, whose kind does not carry it
    /// (an `Instance` at a node that is not a pattern, say).
    Misplaced(RecipeNodeId),
    /// The document holds no node by this id.
    Absent(RecipeNodeId),
    /// This node's operand reads a variable no live operation defines
    /// (D10: a delete leaves its readers unresolved).
    Unresolved(RecipeNodeId),
    /// The read the cell entered through is no live operation's output.
    Unread(crate::VarId),
    /// The cell is a part's, entered through this instance: it is
    /// spelled in the part's document, which the walk does not enter.
    InAPart(RecipeNodeId),
}

impl crate::Say for Unwalked {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> fmt::Result {
        match self {
            Self::Through(node) => crate::say!(
                f,
                "its read passes ",
                by.node(*node),
                ", which neither carries its name through nor minted it"
            ),
            Self::Unclassified(node) => crate::say!(
                f,
                "its name at ",
                by.node(*node),
                " has no segment the walk places"
            ),
            Self::Misplaced(node) => crate::say!(
                f,
                "its name at ",
                by.node(*node),
                " carries a segment that node does not carry"
            ),
            Self::Absent(node) => crate::say!(
                f,
                "its read passes ",
                by.node(*node),
                ", which the document does not hold"
            ),
            Self::Unresolved(node) => crate::say!(
                f,
                "its read passes ",
                by.node(*node),
                ", whose operand reads what no live operation defines"
            ),
            Self::Unread(read) => crate::say!(
                f,
                "the read it entered through, ",
                by.said_var(*read),
                ", is no live operation's output"
            ),
            Self::InAPart(instance) => crate::say!(
                f,
                "it is a piece of the part ",
                by.node(*instance),
                " instances"
            ),
        }
    }
}

/// Its sentence, each node by its tag ([`crate::Speaker::TAG`]).
impl fmt::Display for Unwalked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

/// One map a cell's read passes on the way to its minting node.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Map {
    /// A family's member, the operation at those index values.
    Member(RecipeNodeId, crate::names::MemberAt),
    /// A placement's copy (a [`crate::Node::Place`]'s).
    World(RecipeNodeId),
    /// A mirror's image (a [`crate::Node::Mirror`]'s), of a cell off
    /// its plane.
    Mirror(RecipeNodeId),
    /// A draft's (a [`crate::Node::Draft`]'s), of a wall it turned or of
    /// an edge or vertex, which a wall may have moved.
    Drafted(RecipeNodeId),
}

/// **What separates an unproven row's constructions**: each cell's
/// construction, or why the walk reached none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Residual {
    /// Each cell's construction, in the row's cell order.
    pub constructions: Vec<Result<Construction, Unwalked>>,
    /// What the replay at `Sym` made of the row.
    pub replay: Unreplayed,
    /// For a row between two cells with an axis, what of one axis, one
    /// radius and one sense the door established.
    pub axes: Option<Axes>,
    /// The row's copies no mate was tried on, where the recourse is none.
    pub untried: Vec<Untried>,
}

/// **A copy a mate was not tried on**, since a coincidence already
/// proven reads it, which the mate might unprove.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Untried {
    /// The copy.
    pub copy: crate::VarId,
    /// How many proven coincidences read it: one or more.
    pub proven: usize,
}

impl Untried {
    /// That it was not tried, and why.
    pub(crate) fn words(&self, by: crate::Speaker<'_>) -> crate::Sentence {
        crate::sentence!(
            "a mate of ",
            by.read(self.copy),
            " was not tried, because ",
            match self.proven {
                1 => "one coincidence already proven rests on it".to_owned(),
                n => format!("{n} coincidences already proven rest on it"),
            }
        )
    }
}

/// **An unproven row's axes** (`[coincidence.structural]`: "coaxiality
/// is one `Axis` read twice"): a row between two cells with an axis is
/// one axis, one radius and one sense, and the door names the first it
/// did not establish.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Axes {
    /// Each cell's axis as the pose its mates reach, in the row's cell
    /// order: a pose variable, read where it stands where one is in its
    /// class; `None` where the axis is the cell's own.
    pub reached: [Option<crate::VarId>; 2],
    /// The copy each cell is read in (its placement's output), `None`
    /// for a cell read where it was built.
    pub copies: [Option<crate::VarId>; 2],
    /// The first component not established.
    pub left: Component,
}

/// **A component of a coaxial reading** ([`Axes`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Component {
    /// The two axes are not shown one.
    Axis,
    /// The axes are one; the radii are equal only at the current values,
    /// or a wall is a cylinder only at them (its two ends' radii).
    Radius,
    /// The axes are one; the replay did not read the radii (it did not
    /// run on the row, or took other decisions there).
    RadiusUnread,
    /// The axes and the radii are one; the senses are not those the row
    /// decided.
    Sense,
}

impl crate::Say for Residual {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> fmt::Result {
        self.constructions_words(f, by)?;
        write!(f, "; {}", self.replay)
    }
}

/// Its sentence, each node by its tag ([`crate::Speaker::TAG`]).
impl fmt::Display for Residual {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

impl Residual {
    /// The constructions, in words.
    fn constructions_words(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> fmt::Result {
        let n = self.constructions.len();
        let unwalked: Vec<(usize, &Unwalked)> = self
            .constructions
            .iter()
            .enumerate()
            .filter_map(|(i, c)| c.as_ref().err().map(|why| (i, why)))
            .collect();
        match (self.constructions.as_slice(), unwalked.as_slice()) {
            ([Ok(a), Ok(b)], _) => match (a.origin == b.origin, a.maps == b.maps) {
                (false, false) => {
                    f.write_str("the two cells are two constructions, placed or reflected apart")
                }
                (false, true) => f.write_str("the two cells are two constructions"),
                (true, _) => {
                    f.write_str("the two cells are one construction placed or reflected apart")
                }
            },
            ([Err(a), Err(b)], _) => crate::say!(
                f,
                "neither cell is read to a construction: the first because ",
                crate::Said(a, by),
                ", the second because ",
                crate::Said(b, by)
            ),
            ([Err(why), Ok(_)], _) => crate::say!(
                f,
                "the first cell is not read to a construction: ",
                crate::Said(why, by)
            ),
            ([Ok(_), Err(why)], _) => crate::say!(
                f,
                "the second cell is not read to a construction: ",
                crate::Said(why, by)
            ),
            (all, []) => {
                let walked: Vec<&Construction> =
                    all.iter().filter_map(|c| c.as_ref().ok()).collect();
                let mut origins: Vec<&Origin> = Vec::new();
                for c in &walked {
                    if !origins.contains(&&c.origin) {
                        origins.push(&c.origin);
                    }
                }
                let distinct = origins.len();
                let apart = walked.windows(2).any(|w| w[0].maps != w[1].maps);
                match (distinct, apart) {
                    (1, _) => write!(
                        f,
                        "the {n} cells are one construction placed or reflected apart"
                    ),
                    (d, true) => write!(
                        f,
                        "the {n} cells are {d} constructions, placed or reflected apart"
                    ),
                    (d, false) => write!(f, "the {n} cells are {d} constructions"),
                }
            }
            (_, unwalked) => {
                for (k, (i, why)) in unwalked.iter().enumerate() {
                    if k > 0 {
                        f.write_str("; ")?;
                    }
                    crate::say!(
                        f,
                        format_args!("cell {} of {n} is not read to a construction: ", i + 1),
                        crate::Said(*why, by)
                    )?;
                }
                Ok(())
            }
        }
    }
}

/// **A mate that would make an unproven row's faces, or its axes, one
/// construction**, checked ([`Recourse::Mate`]).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MateEdit {
    /// The placement that takes the mate.
    pub placement: RecipeNodeId,
    /// The copy it defines.
    pub copy: crate::VarId,
    /// The kind of the poses it equates: a plane or an axis.
    pub kind: crate::VarKind,
    /// The copy's side, read before placement.
    pub on: MatePose,
    /// The side it is mated onto.
    pub to: MatePose,
    /// The sense the copy stands in: the row's, for two planes, and for
    /// two axes, which a row decides one in either, the one that leaves
    /// the copy where it stands.
    pub sense: crate::MateSense,
    /// The copy whose own mates read [`Self::to`] already, where that is
    /// a pose and one does.
    pub reader: Option<crate::VarId>,
    /// The named variables the values the mate takes the place of read,
    /// each once: the copy no longer follows them there.
    pub drops: Vec<crate::VarId>,
}

/// **A side of a [`MateEdit`]**.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum MatePose {
    /// The plane or the axis of a face of a body.
    Face {
        /// The body the face is read in.
        body: crate::VarId,
        /// The face's name there.
        face: Box<StableName>,
    },
    /// A pose variable: a revolve's or a screw's `axis` output, or the
    /// pose another copy is mated onto.
    Read(crate::VarId),
}

impl MateEdit {
    /// **The mate as an edit door reads it**
    /// ([`crate::Recording::constrain`]), its orientation left to the
    /// gesture.
    #[must_use]
    pub fn mating(&self) -> crate::mate::Mating {
        use crate::pose::{PoseDef, RoleRead};
        let side = |pose: &MatePose| {
            RoleRead::plain(match pose {
                MatePose::Read(var) => crate::Operand::Var(*var),
                MatePose::Face { body, face } => {
                    let face = crate::Operand::select(
                        crate::BodyRead::plain(crate::Operand::Var(*body)),
                        vec![(**face).clone()],
                    );
                    crate::Operand::Pose(Box::new(if self.kind == crate::VarKind::Axis {
                        PoseDef::Axis { of: face }
                    } else {
                        PoseDef::Plane { face }
                    }))
                }
            })
        };
        crate::mate::Mating {
            on: side(&self.on),
            to: side(&self.to),
            sensed: Some(crate::mate::SenseWritten::new(self.sense)),
        }
    }

    /// The edit in words: the face mated, or the copy whose axis is, and
    /// what it is mated onto. `headed` is the row's cells as the headline
    /// has just said them, where these words end one: a face among them is
    /// said as it was there.
    fn words(
        &self,
        by: crate::Speaker<'_>,
        headed: Option<&[(&NamedCell, crate::Sentence)]>,
    ) -> crate::Sentence {
        let axis = self.kind == crate::VarKind::Axis;
        // The copy's face is read before placement, and its cell in the
        // copy.
        let said = |body: crate::VarId| {
            headed.filter(|_| !axis)?.iter().find_map(|(cell, said)| {
                matches!(cell, NamedCell::Entity { input, .. } if *input == body)
                    .then(|| said.clone())
            })
        };
        let on = match &self.on {
            MatePose::Face { body, face } if !axis => said(self.copy).unwrap_or_else(|| {
                crate::sentence!(by.through(*body).name(face), " of ", by.read(self.copy))
            }),
            MatePose::Face { .. } | MatePose::Read(_) => {
                crate::sentence!(by.read(self.copy), "'s axis")
            }
        };
        let to = match &self.to {
            MatePose::Face { body, face } => said(*body).unwrap_or_else(|| {
                let of = if axis { "the axis of " } else { "" };
                crate::sentence!(of, by.through(*body).name(face), " of ", by.read(*body))
            }),
            MatePose::Read(pose) => by.read(*pose),
        };
        let sense = self.sense.said_of(self.kind);
        let to = match self.reader {
            Some(reader) if headed.is_none() => {
                crate::sentence!(to, ", which ", by.read(reader), " reads")
            }
            _ => to,
        };
        let mate = crate::sentence!("mate ", on, " onto ", to, format_args!(", {sense}"));
        if self.drops.is_empty() {
            return mate;
        }
        crate::sentence!(
            mate,
            ", dropping ",
            crate::Sentence::joined(
                self.drops.iter().map(|&v| crate::sentence!(by.said_var(v))),
                " and "
            )
        )
    }
}

/// **What would make an unproven row structural.** An arm naming a
/// particular edit ([`Self::Mate`], [`Self::OneVariable`]) names one
/// checked: the document with it made establishes what the row is missing
/// (`[intent.checked]`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Recourse {
    /// Mate one of the row's copies onto what the other cell is read
    /// off, in place of the values that set those freedoms, or assert the
    /// coincidence where an assertion says it. Tried before
    /// [`Self::OneVariable`] (`[placement]`: a relation the placement can
    /// still carry is a mate).
    Mate(Box<MateEdit>),
    /// Build the cells as one construction of the same variables, or
    /// assert the coincidence where an assertion says it: the residual
    /// the replay read whole is a function of the variables alone that
    /// the door did not show zero. Where the residual keeps a place
    /// ([`geom_core::sym::deferred::Undischarged::KeepsAPlace`]) the
    /// assertion does not apply: the coincidence was read at a number
    /// the code chose and may not hold at another, so only the
    /// construction is offered.
    OneConstruction,
    /// Make the slot reading `from` read `to`, naming `to` first where it
    /// has no name, or assert the coincidence where an assertion says
    /// it: the residual the replay read is a constant times the
    /// difference of two free variables of one kind and equal value, or
    /// its absolute value, so read as one variable it is zero, and the
    /// slot is the one reader `from` has. This is the edit the properties
    /// pane offers when a typed value equals an existing variable's. `to`
    /// is the named one where one of the two is named, else the one the
    /// document declared first; the other where only that edit passes.
    OneVariable {
        /// The variable whose slot would read the other.
        from: crate::VarId,
        /// The variable it would read.
        to: crate::VarId,
        /// Whether the document names `to`, so the edit needs no
        /// naming step first.
        to_named: bool,
    },
    /// Make the two sizes name one row of a table, or assert the
    /// coincidence where an assertion says it: the residual the replay read
    /// is a constant times the difference of two rows' lengths, which are
    /// equal numbers and two lengths. No edit is named, since a size that
    /// names another row changes whatever else reads it, so which row it is
    /// to be is the author's to say.
    OneRow {
        /// A size that names each of the two rows.
        sizes: [crate::VarId; 2],
    },
    /// Assert the coincidence where an assertion says it, else build it
    /// as a construction the door reads: the door has no form of the
    /// row's residual to read ([`Unreplayed`] other than
    /// [`Unreplayed::Numeric`]), or the one it read keeps a value
    /// computed apart from the variables, which no construction of them
    /// exposes
    /// ([`geom_core::sym::deferred::Undischarged::KeepsAnOpaqueAtom`]).
    Assert,
    /// Assert the coincidence where an assertion says it, else build it
    /// as one construction: the form the replay read outgrew the door's
    /// budget
    /// ([`geom_core::sym::deferred::Undischarged::OverTheBudget`]), so
    /// whether it is zero is not decided there.
    Budget,
    /// Draw the profile where its straight sweep runs along the face it
    /// traces: the wall leaves that face's trace along its tangent and a
    /// slide along that face's axis would keep the tangency, but the door
    /// shows the extrude's heading that axis neither by a statement it
    /// reads nor, with every variable a symbol, as an identity: a frame
    /// spun about an axis off its `z` turns the heading by a variable,
    /// and a turn written in radians (a float `π/2`) by its rounding,
    /// which a frame read off the face's axis does not carry ([`traced`]).
    ReadTheAxis,
    /// Raise the evaluation's member budget, or lower a count: the
    /// replay ran out of it before the row ([`Unreplayed::Exhausted`]).
    MemberBudget,
}

/// **How a recourse offers the assertion that would quiet its row**
/// ([`crate::checks::quieting::Quieting`]).
#[derive(Clone, Copy)]
pub(crate) enum Claim<'a> {
    /// No assertion says the row (a blend turn's two feet, two radii
    /// written apart, a cell no measure reads): the construction, or the
    /// edit that makes it, is named alone (`[intent.checked]`).
    None,
    /// This one, in words.
    Said(&'a crate::checks::quieting::Quieting),
    /// One a control beside the words authors: the words leave it out.
    Beside,
}

impl Recourse {
    /// **The recourse of `row` at `depth`**, said by `by`, `part` the
    /// instance the row entered through ([`cells_apart`]): the headline names the
    /// acts, and the whole says why each answers the row, once, and
    /// spells the assertion. Nothing where the assertion is the only act
    /// and a control beside the words is it.
    pub(crate) fn words_at(
        &self,
        (row, part): (&NamedCoincidence, Option<RecipeNodeId>),
        claim: Claim<'_>,
        by: crate::spoken::Speaker<'_>,
        depth: Depth,
    ) -> crate::Sentence {
        let why = |said: &'static str| if depth.whole() { said } else { "" };
        // The headline has just said the coincidence, so it says `it`.
        let assert = match claim {
            Claim::Said(claim) if depth.whole() => {
                Some(crate::sentence!("assert ", claim.said(by)))
            }
            Claim::Said(_) => Some(crate::Sentence::from("assert it")),
            Claim::None | Claim::Beside => None,
        };
        let or_assert = |edit: crate::Sentence| match &assert {
            Some(assert) => crate::sentence!(edit, ", or ", assert.clone()),
            None => edit,
        };
        // A row whose assertion is the act, and whose construction is
        // named only where nothing says it.
        let either = |reason: &'static str| match (&assert, claim) {
            (Some(assert), _) => crate::sentence!("Recourse: ", assert.clone(), why(reason)),
            (None, Claim::Beside) => crate::Sentence::new(),
            (None, _) => crate::sentence!(
                "Recourse: build them as one construction",
                why(" the door reads"),
                why(reason)
            ),
        };
        match self {
            Self::Mate(edit) => {
                let headed = (!depth.whole()).then(|| {
                    let cells: Vec<&NamedCell> = row.cells.iter().collect();
                    let said = cells_apart(&cells, part, by);
                    cells.into_iter().zip(said).collect::<Vec<_>>()
                });
                or_assert(crate::sentence!(
                    "Recourse: ",
                    edit.words(by, headed.as_deref()),
                    why(if edit.kind == crate::VarKind::Axis {
                        ", so the two axes are one whatever the values"
                    } else {
                        ", so the coincidence holds whatever the values"
                    })
                ))
            }
            Self::OneConstruction => or_assert(crate::sentence!(
                "Recourse: build them as one construction of the same variables",
                why(", so the coincidence holds whatever their values")
            )),
            &Self::OneRow { sizes: [a, b] } => or_assert(crate::sentence!(
                "Recourse: make ",
                by.said_var(a),
                " and ",
                by.said_var(b),
                " name one row of a table",
                why(", so the two lengths are one and the coincidence holds whatever it is")
            )),
            &Self::OneVariable { from, to, to_named } => {
                // A second slot reads an anonymous variable only once it
                // is named (VR2).
                let edit = if to_named {
                    crate::sentence!(
                        "Recourse: make the slot reading ",
                        by.said_var(from),
                        " read ",
                        by.said_var(to)
                    )
                } else {
                    crate::sentence!(
                        "Recourse: name ",
                        by.said_var(to),
                        " and make the slot reading ",
                        by.said_var(from),
                        " read it"
                    )
                };
                or_assert(crate::sentence!(
                    edit,
                    why(
                        ", so the two equal values are one variable and the coincidence holds \
                         whatever it is"
                    )
                ))
            }
            Self::Assert => {
                either("; the door cannot read what decided it as a function of the variables")
            }
            Self::Budget => either(
                "; what decided it, read as a function of the variables, outgrew the door's budget",
            ),
            Self::ReadTheAxis => crate::sentence!(
                "Recourse: draw the profile on the face the traced face's sweep was drawn on",
                why(
                    " or a face mated flat onto its cap, or on a frame whose z is read off the \
                     traced face's axis, which no turn's rounding tilts, so the sweep runs along \
                     the face and keeps the tangency the profile draws whatever the values"
                )
            ),
            Self::MemberBudget => crate::sentence!(
                "Recourse: raise the evaluation's member budget, or lower a count",
                why(", so the replay reaches the row")
            ),
        }
    }
}

/// A relation as the clause between the cells of a two-cell row.
pub(crate) const fn relation_words(relation: topo::Relation) -> &'static str {
    match relation {
        topo::Relation::SameOriented => "lines up with",
        topo::Relation::SameOpposite => "rests against",
        topo::Relation::OnCarrier => "lies on",
        topo::Relation::CommonFoot => "ends on its turn's third edge at one point with",
        topo::Relation::Tangent { aligned: true } => "continues tangent into",
        topo::Relation::Tangent { aligned: false } => "turns back tangent into",
        topo::Relation::SurfaceTangent => "is tangent to",
        topo::Relation::RimJunction => "joins smoothly on a rim both end on with",
        topo::Relation::Coaxial => "shares an axis with",
        topo::Relation::SameRadius => "shares a radius with",
        topo::Relation::AxesMeet => "has an axis meeting the axis of",
        topo::Relation::CoRuled => "is ruled along one direction with",
        topo::Relation::Meet => "shares one point with",
    }
}

/// **Each of `cells` as a headline or a button says it**, in order: an
/// entity by its own words, without the history its name carries, a tool
/// by its plane, a piece as the profile pane numbers it. Two different
/// cells that would read alike are said as two (`names::words::beside`), and two
/// bodies that hold one feature as two copies of it.
///
/// `part` is the instance the cells entered through, where they are named
/// in a part's document ([`crate::checks::FindingSubject::through_a_part`]).
#[must_use]
pub fn cells_apart(
    cells: &[&NamedCell],
    part: Option<RecipeNodeId>,
    by: crate::spoken::Speaker<'_>,
) -> Vec<crate::Sentence> {
    use crate::names::words::beside;
    let entities: Vec<beside::Entity<'_>> = cells
        .iter()
        .filter_map(|cell| match cell {
            NamedCell::Entity { input, name } => Some(beside::Entity {
                read: *input,
                member: 0,
                name,
            }),
            NamedCell::Tool { .. } | NamedCell::Piece { .. } => None,
        })
        .collect();
    let mut entities = beside::told_apart(&entities, part, by).into_iter();
    let mut said: Vec<crate::Sentence> = cells
        .iter()
        .map(|cell| match cell {
            NamedCell::Entity { .. } => entities.next().unwrap_or_default(),
            NamedCell::Tool { .. } | NamedCell::Piece { .. } => cell_words(cell, part, by),
        })
        .collect();
    beside::such(
        &mut said,
        |i, j| cells[i] == cells[j],
        |i| match cells[i] {
            NamedCell::Entity { name, .. } => name.kind.noun(),
            NamedCell::Tool { .. } => "plane",
            NamedCell::Piece { .. } => "piece",
        },
    );
    said
}

/// **A row's statement in words, as its headline says it**: its cells
/// ([`cells_apart`]) and how they stand.
pub(crate) fn headline_words(
    row: &NamedCoincidence,
    part: Option<RecipeNodeId>,
    by: crate::spoken::Speaker<'_>,
) -> crate::Sentence {
    let cells: Vec<&NamedCell> = row.cells.iter().collect();
    stated(cells_apart(&cells, part, by), row)
}

/// `cells`, a row's in words, and how they stand: two and the clause
/// between them, or every cell of a meeting of three or more.
fn stated(mut cells: Vec<crate::Sentence>, row: &NamedCoincidence) -> crate::Sentence {
    let last = cells
        .pop()
        .unwrap_or_else(|| unreachable!("a coincidence row holds two cells or more: {row:?}"));
    match cells.as_slice() {
        [first] => crate::sentence!(
            first,
            format_args!(" {} ", relation_words(row.relation)),
            last
        ),
        _ => crate::sentence!(
            crate::Sentence::joined(cells, ", "),
            " and ",
            last,
            " share one point"
        ),
    }
}

/// **A row's statement in words, whole**: each cell by its whole name and
/// each read as `by` says it. Two copies of one body hold names alike
/// (`names::words`), so where a cell's words are another's, each is said
/// with the body it is read in. `part` is as [`cells_apart`]'s.
///
/// # Panics
///
/// On a row of fewer than two cells, which no constructor makes
/// ([`NamedCoincidence::meet`]).
pub(crate) fn statement_words(
    row: &NamedCoincidence,
    part: Option<RecipeNodeId>,
    by: crate::spoken::Speaker<'_>,
) -> crate::Sentence {
    let words: Vec<crate::Sentence> = row.cells.iter().map(|c| cell_words(c, part, by)).collect();
    // The read that tells a cell from the ones said alike, where one does.
    let told_by = |i: usize| match &row.cells[i] {
        NamedCell::Entity { input, .. } => row
            .cells
            .iter()
            .enumerate()
            .any(|(j, other)| {
                words[j] == words[i]
                    && matches!(other, NamedCell::Entity { input: theirs, .. } if theirs != input)
            })
            .then(|| by.read(*input)),
        NamedCell::Tool { .. } | NamedCell::Piece { .. } => None,
    };
    let cell = |i: usize| match told_by(i) {
        Some(read) => crate::sentence!(words[i].clone(), " in ", read),
        None => words[i].clone(),
    };
    let mut said: Vec<crate::Sentence> = (0..row.cells.len()).map(cell).collect();
    if let [_, NamedCell::Entity { name, .. }] = row.cells.as_slice()
        && words[0] == words[1]
    {
        let kind = name.kind.noun();
        said[1] = match told_by(1) {
            Some(read) => crate::sentence!(format_args!("the same {kind} in "), read),
            None => crate::sentence!(format_args!("another {kind} of that name")),
        };
    }
    stated(said, row)
}

/// A row's cell in words, `part` as [`cells_apart`]'s.
fn cell_words(
    cell: &NamedCell,
    part: Option<RecipeNodeId>,
    by: crate::spoken::Speaker<'_>,
) -> crate::Sentence {
    match cell {
        NamedCell::Entity { input, name } => {
            let by = part.map_or_else(|| by.through(*input), |instance| by.at(instance));
            crate::sentence!(by.name(name))
        }
        NamedCell::Tool {
            input,
            role: Some(role),
        } => crate::sentence!(format_args!("the {role} of "), by.read(*input)),
        NamedCell::Tool { input, role: None } => {
            crate::sentence!("the plane of ", by.read(*input))
        }
        NamedCell::Piece { profile, piece } => crate::names::words::piece(piece, *profile, by),
    }
}

/// A decision site in words.
pub(crate) const fn site_words(site: topo::DecisionSite) -> &'static str {
    match site {
        topo::DecisionSite::PlaneLadder => "a pair of planes its margins read as one",
        topo::DecisionSite::CarrierLadder => "a pair of carriers its margins read as one",
        topo::DecisionSite::TangentWitness => "a tangency verified along its locus",
        topo::DecisionSite::RimJunction => {
            "a rim both faces end on, read as one circle with its wedge routed"
        }
        topo::DecisionSite::CoaxialSphere => "a sphere's centre read on a cylinder's axis",
        topo::DecisionSite::SphereOnTorusAxis => "a sphere's centre read on a torus's axis",
        topo::DecisionSite::CoaxialCylinderTorus => "a cylinder read coaxial with a torus",
        topo::DecisionSite::CoaxialTori => "two tori read on one axis",
        topo::DecisionSite::CrossingCylinders => {
            "two cylinders read as one radius with meeting axes"
        }
        topo::DecisionSite::SplitOn => "a split's on-plane verdict where its pieces touch",
        topo::DecisionSite::BatteryTurn => "a blend turn's two feet read as one point",
        topo::DecisionSite::BatteryJoint => "a blend chain's joint read as tangent",
        topo::DecisionSite::BatterySupportAxis => {
            "a blend's two supports read as sharing the axis its band is minted on"
        }
        topo::DecisionSite::VertexFusion => "a vertex its margin read on another operand's cell",
        topo::DecisionSite::MintedEdgesMeet => {
            "two edges a boolean minted on a carried touch's cells, read meeting at one point"
        }
        topo::DecisionSite::CarrierJoin => {
            "two edges joined, both read on one family of a chart or one on the other's carrier"
        }
        topo::DecisionSite::CensusAtRest => "two cells at rest the census read as one",
        topo::DecisionSite::ProfileJunction => "a profile junction no constructor made",
        topo::DecisionSite::SmoothJoin => "two faces a sweep read joined smoothly, one carrier",
        topo::DecisionSite::ArcOnFace => "an arc a boolean read lying in a face and parted",
        topo::DecisionSite::LineOnFace => "a line a boolean read lying in a face and parted",
    }
}

/// **The door**: whether each row a node of `doc` decided holds
/// structurally. `nodes` holds each deciding node with its rows in
/// decision order, as its value carries them (a placement stands for
/// the at-rest census's rows on its copies); the answer is one [`Proof`] per
/// row, in the same shape. The rungs are tried in order (module docs)
/// at the door's one strength ([`replay`]'s budget). What the rows the
/// first rung leaves read of the document is replayed, at `tol`, its
/// parts resolved through `resolver` (those the evaluation read,
/// [`crate::Evaluation::parts_as_read`]); where no row asks, nothing is.
///
/// Each row is proved on a document holding what it reads and nothing
/// else ([`cut`]), within a member budget of its own, so its proof does
/// not depend on what is asked beside it. The edit an
/// unproven row names does: it is checked to unprove none of the rows
/// asked, so a caller that offers one asks every row of the document.
///
/// # Errors
///
/// [`Canceled`] once `stop`'s token is canceled, which the replay checks
/// between nodes and the door between the margins it discharges.
///
/// # Panics
///
/// When a proof reads a node the replay was not asked for: a broken rule
/// of the door's own, which no document reaches.
pub fn prove<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    nodes: &[(RecipeNodeId, &[NamedCoincidence])],
    resolver: Option<&std::sync::Arc<dyn crate::part::PartResolver>>,
    tol: geom_core::Tol,
    stop: &crate::Stop,
) -> Result<Vec<Vec<Proof>>, Canceled> {
    prove_keeping(doc, nodes, resolver, tol, stop, &KeptProofs::default())
}

/// **[`prove`], given again each answer `kept` holds that is the answer
/// now**, and keeping there each one it proves ([`KeptProofs`]). It
/// answers what [`prove`] does.
///
/// # Errors
///
/// As [`prove`]'s. What was answered before the token was canceled is
/// kept.
///
/// # Panics
///
/// As [`prove`]'s.
pub fn prove_keeping<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    nodes: &[(RecipeNodeId, &[NamedCoincidence])],
    resolver: Option<&std::sync::Arc<dyn crate::part::PartResolver>>,
    tol: geom_core::Tol,
    stop: &crate::Stop,
    kept: &KeptProofs,
) -> Result<Vec<Vec<Proof>>, Canceled> {
    let rows = decided(nodes);
    match P::evaluable(doc) {
        Some(doc) => {
            ask::Door::new((doc, &rows), resolver, (tol, kept::Limits::of(stop)), kept).prove(stop)
        }
        None => Ok(by_the_recipe(doc, &rows, tol)),
    }
}

/// **The answers [`prove_keeping`] would give without proving anything**:
/// each row's, `None` for one it would have to prove. `stop` is the one
/// they would be proved under, for its budgets alone.
///
/// # Panics
///
/// As [`prove`]'s.
#[must_use]
pub fn proved_already<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    nodes: &[(RecipeNodeId, &[NamedCoincidence])],
    resolver: Option<&std::sync::Arc<dyn crate::part::PartResolver>>,
    tol: geom_core::Tol,
    stop: &crate::Stop,
    kept: &KeptProofs,
) -> Vec<Vec<Option<Proof>>> {
    let rows = decided(nodes);
    match P::evaluable(doc) {
        Some(doc) => {
            ask::Door::new((doc, &rows), resolver, (tol, kept::Limits::of(stop)), kept).already()
        }
        None => by_the_recipe(doc, &rows, tol)
            .into_iter()
            .map(|proofs| proofs.into_iter().map(Some).collect())
            .collect(),
    }
}

/// The rows of `nodes` as the door reads them.
fn decided(nodes: &[(RecipeNodeId, &[NamedCoincidence])]) -> whole::Rows {
    nodes
        .iter()
        .map(|&(node, rows)| (node, rows.iter().map(Decided::of).collect()))
        .collect()
}

/// The answers of a document no evaluator reads: its first rung alone.
fn by_the_recipe<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    rows: &whole::Rows,
    tol: geom_core::Tol,
) -> Vec<Vec<Proof>> {
    let stated = stated::Stated::of(doc, tol);
    let answer = |row: &Decided| {
        let walked = constructions(doc, row, tol);
        let traced = traced((doc, None), &stated, row, &walked, tol);
        if first_rung(doc, &stated, row, &walked, traced, tol) {
            return Proof::Structural(Rung::SameConstruction);
        }
        let left = replay::Left::unread(Unreplayed::NotReplayed);
        let (component, axes) = left_of(doc, &stated, (row, &walked), &left);
        let recourse = recourse_of(drawn(doc, traced), component, left.recourse, None);
        unproven((walked, axes), left.replay, recourse, Vec::new())
    };
    rows.iter()
        .map(|(_, rows)| rows.iter().map(answer).collect())
        .collect()
}

/// **What of one axis, one radius and one sense is left of a row the
/// replay left with `left`**, and its axes where it has two.
fn left_of<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    stated: &dyn stated::Mates,
    (row, walked): (&Decided, &Walked),
    left: &replay::Left,
) -> (Option<Component>, Option<Axes>) {
    // An axis row the first rung left has two axes; a curved wall pair
    // whose axes the mates make one, and whose radii the replay never
    // read, is left at its radius unread.
    let component = left.component.or_else(|| {
        if axis_row(row) {
            Some(Component::Axis)
        } else {
            (row.site == topo::DecisionSite::CarrierLadder && axes_one(doc, stated, walked))
                .then_some(Component::RadiusUnread)
        }
    });
    let axes = component.map(|left| axes(doc, stated, walked, left));
    (component, axes)
}

/// **What the recipe says of a row that the replay reads it by.**
#[derive(Clone, Debug, Default)]
struct Reading {
    /// Whether the mates make the two cells' axes one.
    axis: bool,
    /// A traced sweep whose heading is left to the replay.
    heading: Option<Heading>,
    /// The poses the mates make one, each beside one of the two cells.
    mated: Vec<mated::Mated>,
}

impl Reading {
    /// What `doc` and its mates say of `row`.
    fn of(
        doc: &crate::ProfileDoc,
        stated: &dyn stated::Mates,
        row: &Decided,
        walked: &Walked,
        traced: Traced,
        tol: geom_core::Tol,
    ) -> Self {
        Self {
            axis: axes_one(doc, stated, walked),
            heading: match traced {
                Traced::HeadingUnread(heading) => Some(heading),
                Traced::No | Traced::Stated => None,
            },
            mated: mated::of(doc, stated, row, walked, tol),
        }
    }

    /// The operations the replay reads by it, beside the cells' own.
    fn reads(&self, doc: &crate::ProfileDoc) -> Vec<RecipeNodeId> {
        let heading = (self.heading.into_iter()).flat_map(|h| [h.sweep, h.profile]);
        let mated = self.mated.iter().flat_map(|mated| mated.reads(doc));
        heading.chain(mated).collect()
    }
}

/// Whether a row's two cells' axes are one by the mates.
fn axes_one<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    stated: &dyn stated::Mates,
    walked: &Walked,
) -> bool {
    matches!(walked.as_slice(), [Ok(a), Ok(b)] if one_axis(doc, stated, a, b))
}

/// **What would settle an unproven row**: `edit`, one checked to, where
/// there is one, else `replayed`, what the replay left it with; and for a
/// row left at a heading that is `drawn` ([`drawn`]), where to draw.
fn recourse_of(
    drawn: bool,
    left: Option<Component>,
    replayed: Recourse,
    edit: Option<Recourse>,
) -> Recourse {
    if !edits_settle(drawn, left) {
        return if drawn {
            Recourse::ReadTheAxis
        } else {
            Recourse::Assert
        };
    }
    match edit {
        Some(edit) => edit,
        None if (left, &replayed) == (Some(Component::Axis), &Recourse::Assert) => {
            Recourse::OneConstruction
        }
        None => replayed,
    }
}

/// Whether an edit could settle a row left so: a heading that is `drawn`
/// ([`drawn`]) is settled by where its sweep is drawn, and a construction
/// makes two axes one but changes no sense the row decided.
fn edits_settle(drawn: bool, left: Option<Component>) -> bool {
    !drawn && left != Some(Component::Sense)
}

/// **Whether a row is left at a heading that where its sweep is drawn
/// decides**: a straight extrude's is, and only part of a leaning one's.
fn drawn<P: crate::program::ProfilePayload>(doc: &crate::doc::Doc<P>, traced: Traced) -> bool {
    match traced {
        Traced::HeadingUnread(heading) => doc
            .node(heading.sweep)
            .is_some_and(|at| crate::eval::slots::runs_along_its_normal(doc, at)),
        Traced::No | Traced::Stated => false,
    }
}

/// An unproven row's answer.
fn unproven(
    (constructions, axes): (Walked, Option<Axes>),
    replay: Unreplayed,
    recourse: Recourse,
    untried: Vec<Untried>,
) -> Proof {
    Proof::Unproven {
        residual: Residual {
            constructions,
            replay,
            axes,
            untried,
        },
        recourse,
    }
}

/// **What of one axis, one radius and one sense a row between two
/// cells with an axis is left**, `left` the first component not
/// established: each cell's axis as the pose its mates reach
/// ([`stated::Mates::reached`]), and the copy each cell is read in.
fn axes<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    stated: &dyn stated::Mates,
    constructions: &[Result<Construction, Unwalked>],
    left: Component,
) -> Axes {
    let cell = |i: usize| constructions.get(i).and_then(|c| c.as_ref().ok());
    let reached = |i| cell(i).and_then(|c| stated.reached(&stated::Key::axis(doc, c)));
    // The outermost copy the cell is read through.
    let copy = |i| {
        cell(i)
            .and_then(|c| {
                c.maps.iter().find_map(|m| match m {
                    Map::World(p) => Some(*p),
                    Map::Member(..) | Map::Mirror(_) | Map::Drafted(_) => None,
                })
            })
            .and_then(|p| doc.output(p, 0))
    };
    Axes {
        reached: [reached(0), reached(1)],
        copies: [copy(0), copy(1)],
        left,
    }
}

/// **The door's first rung**, over `row`'s cells walked to their
/// constructions: one construction read twice, a cell its face's minter
/// built on it ([`on_by_construction`]), two poses the mates make one
/// ([`stated_by_the_mates`]), or a wall a traced profile swept tangent
/// (`traced`, [`traced`]).
fn first_rung<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    stated: &dyn stated::Mates,
    row: &Decided,
    constructions: &[Result<Construction, Unwalked>],
    traced: Traced,
    tol: geom_core::Tol,
) -> bool {
    one_construction(constructions)
        || on_by_construction(doc, row, constructions, tol)
        || stated_by_the_mates(doc, stated, row, constructions, tol)
        || traced == Traced::Stated
}

/// **How far a row is the trace statement's**, the least to the most
/// ([`traced`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Traced {
    /// The row is no wall leaving a traced face's trace along its
    /// tangent, by a sweep along that face's generators.
    No,
    /// It is, but no statement the door reads makes the extrude's
    /// heading one `Axis` with the face's: the replay reads whether the
    /// sweep runs along the face's slide ([`Heading`]).
    HeadingUnread(Heading),
    /// It is, and the heading is that `Axis`: the row holds.
    Stated,
}

/// **A traced sweep whose heading the replay reads**: the extrude, the
/// profile it sweeps, and the place among its traced faces
/// ([`crate::DrawnOn::faces`]) of the face its piece leaves along.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Heading {
    /// The extrude, whose translation the heading is.
    sweep: RecipeNodeId,
    /// The profile node.
    profile: RecipeNodeId,
    /// The traced face's place.
    face: usize,
}

/// **The first rung's statement by a traced profile**
/// (`[coincidence.structural]`): a tangency row between a face `F` and an
/// extrude's wall over a piece that leaves a crossing of `F`'s trace
/// along its tangent ([`leaves_along_a_trace`]), where the extrude's
/// slide is a motion of `F`'s. Three things are read, none of them per
/// carrier:
///
/// 1. the step's own equality, the piece's heading the trace's tangent;
/// 2. the extrude's heading along `F`'s slide: for one straight by
///    construction ([`crate::eval::slots::runs_along_its_normal`]), its
///    frame's `z` ([`stated::frame_z`]) one `Axis` with `F`'s
///    ([`stated::Stated`]), or else, read off the replay at `Sym`, `F`'s
///    axis along the extrude's translation as a polynomial identity
///    (`replay`'s `swept_along`);
/// 3. the symmetry `F`'s construction states: `F` is an extrude's wall,
///    which its own extrude slides along its generators, and an axis
///    read off it runs along them. A part's `F` was extruded in the part,
///    whose document `parts` holds.
///
/// `F` is the face the profile traces, read where the wall is read,
/// or another face of its carrier ([`stated::carrier`]).
fn traced<P: crate::program::ProfilePayload>(
    (doc, parts): (&crate::doc::Doc<P>, PartsRead<'_>),
    stated: &dyn stated::Mates,
    row: &Decided,
    constructions: &[Result<Construction, Unwalked>],
    tol: geom_core::Tol,
) -> Traced {
    let ([Ok(a), Ok(b)], topo::Relation::SurfaceTangent, Some(doc)) =
        (constructions, row.relation, P::evaluable(doc))
    else {
        return Traced::No;
    };
    swept_tangent((doc, parts), stated, a, b, tol).max(swept_tangent(
        (doc, parts),
        stated,
        b,
        a,
        tol,
    ))
}

/// **How far `wall` is an extrude's wall over a piece leaving `face`'s
/// trace along its tangent, slid along `face`'s generators** ([`traced`]).
fn swept_tangent(
    (doc, parts): (&crate::ProfileDoc, PartsRead<'_>),
    stated: &dyn stated::Mates,
    wall: &Construction,
    face: &Construction,
    tol: geom_core::Tol,
) -> Traced {
    let Origin::Minted(name) = &wall.origin else {
        return Traced::No;
    };
    let [RoleSeg::Lateral(run)] = name.path.as_slice() else {
        return Traced::No;
    };
    if stated::in_a_part(doc, wall) {
        return Traced::No;
    }
    let Some(extrude @ Node::Extrude { profile, .. }) = doc.node(name.node) else {
        return Traced::No;
    };
    let Some((at, Node::Profile(program))) = doc
        .operation_of(*profile)
        .and_then(|p| Some((p, doc.node(p)?)))
    else {
        return Traced::No;
    };
    let Some(on) = &program.on else {
        return Traced::No;
    };
    let (_, written) = program.walk();
    let straight = crate::eval::slots::runs_along_its_normal(doc, extrude);
    run.pieces()
        .iter()
        .map(|piece| {
            let Some((place, traced)) =
                leaves_along_a_trace(program, &written, piece).and_then(|place| {
                    let select = doc
                        .selection(*on.faces.get(place)?)
                        .filter(|s| !s.body.is_indexed())?;
                    let [name] = select.names.as_slice() else {
                        return None;
                    };
                    Some((place, construction(doc, select.body.read, name, tol).ok()?))
                })
            else {
                return Traced::No;
            };
            let read_here = Construction {
                origin: traced.origin.clone(),
                maps: wall.maps.iter().chain(&traced.maps).cloned().collect(),
            };
            if stated::carrier(doc, &read_here) != stated::carrier(doc, face)
                || !slides_along_its_generators(doc, parts, &traced, tol)
            {
                return Traced::No;
            }
            let heading = straight
                .then(|| stated::frame_z(doc, stated, on.frame, tol))
                .flatten();
            if heading.is_some_and(|z| stated.sense(&z, &stated::Key::axis(doc, &traced)).is_some())
            {
                Traced::Stated
            } else {
                Traced::HeadingUnread(Heading {
                    sweep: name.node,
                    profile: at,
                    face: place,
                })
            }
        })
        .max()
        .unwrap_or(Traced::No)
}

/// **The face a profile piece leaves along the tangent of its trace**,
/// by its place in [`crate::DrawnOn::faces`]: the leg of the step after
/// an [`crate::ProgramStep::AlongTrace`], at the crossing the step
/// before that ran onto, where that leg departs along the bound direction
/// by construction ([`departs_along_its_heading`]), so its heading at the
/// crossing is the trace's tangent at every value. `None` for any other
/// piece.
fn leaves_along_a_trace(
    program: &crate::ProfileProgram,
    written: &crate::WrittenAt,
    piece: &crate::names::ProfileEdgeRef,
) -> Option<usize> {
    use crate::{LoopEntry, LoopProgram, ProgramArcData, ProgramStep, ProgramTarget};
    let crate::names::ProfileEdgeRef::Piece {
        step,
        role: profile::PieceRole::Leg,
        ..
    } = piece
    else {
        return None;
    };
    let (loop_, at) = program
        .ids
        .iter()
        .enumerate()
        .find_map(|(l, ids)| ids.iter().position(|s| s == step).map(|i| (l, i)))?;
    // A block's steps are its body's, drawn once per member alike.
    let (LoopEntry::Drawn(lp) | LoopEntry::Each { body: lp, .. }) = program.loops.get(loop_)?;
    let LoopProgram::Chain(steps) = lp else {
        return None;
    };
    // Its step and the two drawn before it, read where the kernel draws them
    // (`written`, the program's `walk`).
    let (loop_, at) = (
        crate::program::program_index(loop_),
        crate::program::program_index(at),
    );
    let (reach, along, leg) = written.kernel_loops(loop_).find_map(|(_, drawn)| {
        let k = drawn.kernel_steps(at).next()?;
        let before = |back: usize| Some(&steps[drawn.step(k.checked_sub(back)?)? as usize]);
        Some((before(2)?, before(1)?, before(0)?))
    })?;
    let ProgramStep::AlongTrace { .. } = along else {
        return None;
    };
    if !departs_along_its_heading(leg) {
        return None;
    }
    let face = match reach {
        ProgramStep::LineTo(ProgramTarget::OnTrace { face, .. })
        | ProgramStep::ArcTo(ProgramArcData::Center {
            target: ProgramTarget::OnTrace { face, .. },
            ..
        }) => *face,
        _ => return None,
    };
    usize::try_from(face).ok()
}

/// **Whether the leg `step` draws from a bound direction departs along
/// it by construction**, at every value of the document's variables. A
/// leg aimed at written data (a point, the start, an arc's centre)
/// departs where that data puts it, and the replay checks only that
/// today's values agree with the direction, within the band.
///
/// Every step answers, and every arc mode and target: `false` for one
/// that draws no leg, or none from a bound direction.
fn departs_along_its_heading(step: &crate::ProgramStep) -> bool {
    use crate::{ProgramArcData as A, ProgramStep as S, ProgramTarget as T};
    match step {
        S::Line(_) => true,
        S::LineTo(target) => match target {
            // A length along the heading: to a trace's crossing
            // ([`crate::trace`]), or to a coordinate
            // ([`profile::Step::LineToCoordinate`]).
            T::OnTrace { .. } | T::AtX(_) | T::AtY(_) => true,
            T::Point(_) | T::Start | T::StartArriving => false,
        },
        S::ArcTo(spec) => match spec {
            A::Sweep { .. } | A::ArcLen { .. } | A::End { .. } => true,
            A::Bulge { .. } | A::Via { .. } | A::Center { .. } => false,
            // A fillet's side, and no leg.
            A::Radius { .. } => false,
        },
        S::EllipseTo { .. } => false,
        // Its departure is its arrival reflected across the chord.
        S::ArcOnto(_) => false,
        // A fillet's sides, which are no `Leg`.
        S::Fillet(_)
        | S::FilletArc { .. }
        | S::ArcFillet { .. }
        | S::ArcFilletArc { .. }
        | S::FarEndTo(_)
        | S::CloseTo => false,
        S::Start(_)
        | S::At(_)
        | S::Angle(_)
        | S::Toward { .. }
        | S::Tangent
        | S::Cusp
        | S::Turn(_)
        | S::AlongTrace { .. } => false,
    }
}

/// **Whether `face`'s construction slides it along its generators**:
/// an extrude's wall, whose own extrude is that slide, so an axis read
/// off it runs along them. A `Lateral` is a screw's wall too, which no
/// slide carries along itself, so the node that minted it is asked. A
/// part's face is named in the part's ids, so the walk goes on in the
/// part's document, from the body that the part exports; one that `parts`
/// does not hold answers `false`.
fn slides_along_its_generators(
    doc: &crate::ProfileDoc,
    parts: PartsRead<'_>,
    face: &Construction,
    tol: geom_core::Tol,
) -> bool {
    let Origin::Minted(name) = &face.origin else {
        return false;
    };
    if let Some(part) = stated::part_of(doc, face) {
        let Some(part) = parts.and_then(|parts| parts.resolve(&part, tol).ok()) else {
            return false;
        };
        let read = part
            .product()
            .map(|body| construction(&part, body, name, tol));
        return match read {
            Some(Ok(within)) => slides_along_its_generators(&part, parts, &within, tol),
            Some(Err(_)) | None => false,
        };
    }
    matches!(name.path.as_slice(), [RoleSeg::Lateral(_)])
        && matches!(doc.node(name.node), Some(Node::Extrude { .. }))
}

/// The parts that a cut instances, as they were read; `None` where the
/// door was handed no resolver.
type PartsRead<'a> = Option<&'a dyn crate::part::PartResolver>;

/// Each cell of a row walked to its construction, or why it was not.
type Walked = Vec<Result<Construction, Unwalked>>;

/// Each cell's construction.
fn constructions<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    row: &Decided,
    tol: geom_core::Tol,
) -> Vec<Result<Construction, Unwalked>> {
    row.cells
        .iter()
        .map(|cell| match cell {
            NamedCell::Entity { input, name } => construction(doc, *input, name, tol),
            NamedCell::Tool { input, role } => Ok(plane(
                doc,
                &crate::pose::RoleRead {
                    read: *input,
                    role: *role,
                },
                tol,
            )),
            NamedCell::Piece { profile, piece } => Ok(Construction {
                origin: Origin::Piece(*profile, piece.clone()),
                maps: Vec::new(),
            }),
        })
        .collect()
}

/// The first rung: every cell one construction, read as many times.
fn one_construction(constructions: &[Result<Construction, Unwalked>]) -> bool {
    match constructions {
        [Ok(first), rest @ ..] if !rest.is_empty() => {
            rest.iter().all(|c| c.as_ref().is_ok_and(|c| c == first))
        }
        _ => false,
    }
}

/// **The first rung's laying of an edge or a vertex on a face**: a row
/// that lays one cell on the other's face ([`topo::Relation::OnCarrier`])
/// where the one lies on that face as its minter built it ([`lies_on`]).
fn on_by_construction<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    row: &Decided,
    constructions: &[Result<Construction, Unwalked>],
    tol: geom_core::Tol,
) -> bool {
    use crate::names::EntityKind;
    let face = |cell: &NamedCell| matches!(cell, NamedCell::Entity { name, .. } if name.kind == EntityKind::Face);
    let ([Ok(a), Ok(b)], [ka, kb]) = (constructions, row.cells.as_slice()) else {
        return false;
    };
    row.relation == topo::Relation::OnCarrier
        && ((face(ka) && lies_on(doc, b, a, tol)) || (face(kb) && lies_on(doc, a, b, tol)))
}

/// **The first rung's statement by the mates** (`[coincidence.structural]`):
/// the row's two cells are poses the mates' equivalence makes one
/// ([`stated::Stated`]). Two faces decided on one plane are one where
/// their planes are in one class, with the sense the class states
/// between them. A row laying an edge or a vertex on a face holds where
/// it lies, as its minter built it ([`lies_on`]), on a face of that
/// face's plane class. A coaxial row, or a sphere's centre on an axis,
/// holds where the two cells' axes ([`stated::axis_of`]) are in one
/// class: the same `Axis` read twice, directly or as projections of
/// one construction.
fn stated_by_the_mates<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    stated: &dyn stated::Mates,
    row: &Decided,
    constructions: &[Result<Construction, Unwalked>],
    tol: geom_core::Tol,
) -> bool {
    use crate::names::EntityKind;
    use stated::Key;
    let kind = |cell: &NamedCell| match cell {
        NamedCell::Entity { name, .. } => Some(name.kind),
        NamedCell::Tool { .. } | NamedCell::Piece { .. } => None,
    };
    let ([Ok(a), Ok(b)], [ka, kb]) = (constructions, row.cells.as_slice()) else {
        return false;
    };
    let face = Some(EntityKind::Face);
    let on = |face: &Construction, other: &Construction| {
        stated
            .class(&Key::plane(face))
            .into_iter()
            .any(|(g, _)| lies_on(doc, other, &g, tol))
    };
    match (row.relation, kind(ka), kind(kb)) {
        _ if axis_row(row) => one_axis(doc, stated, a, b),
        (topo::Relation::SameOpposite | topo::Relation::SameOriented, k, l)
            if k == face && l == face =>
        {
            stated.sense(&Key::plane(a), &Key::plane(b))
                == Some(row.relation == topo::Relation::SameOpposite)
        }
        (topo::Relation::OnCarrier, k, l) => (k == face && on(a, b)) || (l == face && on(b, a)),
        _ => false,
    }
}

/// **The axis the first rung reads a cell whose construction is
/// `cell` about** ([`stated::axis_of`]): its node's `axis` output for a
/// band a revolve of `doc` mints or a wall a screw of it sweeps, else the
/// cell's own. Public so the arm is checked against what an evaluation
/// builds, as the door reads it.
#[must_use]
pub fn axis_of<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    cell: &Construction,
) -> Construction {
    stated::axis_of(doc, cell)
}

/// **Whether a row is about two cells' axes alone**: a coaxial row,
/// or a sphere's centre read on an axis (its sphere a band about the
/// axis it is on, [`stated::axis_of`]).
fn axis_row(row: &Decided) -> bool {
    row.relation == topo::Relation::Coaxial
        || matches!(
            row.site,
            topo::DecisionSite::CoaxialSphere | topo::DecisionSite::SphereOnTorusAxis
        )
}

/// **Whether two cells' axes are one `Axis` read twice** by the mates'
/// equivalence ([`stated::Stated`]), whatever their senses.
fn one_axis<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    stated: &dyn stated::Mates,
    a: &Construction,
    b: &Construction,
) -> bool {
    stated
        .sense(&stated::Key::axis(doc, a), &stated::Key::axis(doc, b))
        .is_some()
}

/// **Whether `cell` lies on the face `face`, as their minter built
/// them**: both read through one chain of maps to one minting node,
/// which minted the edge or vertex `cell` in `face`'s closure. A rim
/// edge or a cap vertex lies on its cap; a rim edge on the wall it
/// bounds; an extrude's strut or cap vertex on each wall whose run it
/// bounds, read off the profile's pieces ([`crate::ProfilePieces::bounds`]).
/// A part's entity is minted at its instance, where the walk stops, so
/// the two names are read on inside the part: there a carried entity
/// stands where the one it carries does, so a cell carried alike with
/// a face lies on it where the two carried names do, and the profile
/// pieces are the part's, which this document does not hold. Anything
/// else is `false`, whether or not it lies there.
fn lies_on<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    cell: &Construction,
    face: &Construction,
    tol: geom_core::Tol,
) -> bool {
    if on_its_tool(doc, cell, face, tol) {
        return true;
    }
    let (Origin::Minted(cell_name), Origin::Minted(face_name)) = (&cell.origin, &face.origin)
    else {
        return false;
    };
    if cell.maps != face.maps {
        return false;
    }
    // A walk that stopped at an instance holds the part's names, whose
    // profiles this document does not hold.
    if stated::in_a_part(doc, cell) {
        return on_face(cell_name, face_name, &|_, _, _| false);
    }
    // The profile an extrude at `node` of this document sweeps.
    let bounds =
        |node: RecipeNodeId, run: &crate::names::PieceRun, v: &crate::names::ProfileVertexRef| {
            let Some(doc) = P::evaluable(doc) else {
                return false;
            };
            let Some(Node::Extrude { profile, .. }) = doc.node(node) else {
                return false;
            };
            let Some(Node::Profile(program)) = doc.operation_of(*profile).and_then(|p| doc.node(p))
            else {
                return false;
            };
            // Its blocks' members are the document's to list.
            program
                .pieces_listed(doc.nominal_env(), tol, doc)
                .is_some_and(|pieces| pieces.bounds(run, v))
        };
    on_face(cell_name, face_name, &bounds)
}

/// **Whether `cell` is a split's crossing vertex or section edge and
/// `face` its tool's plane** ([`plane`]), or, for a section edge, the
/// operand face it runs across: each lies there as the split built it,
/// read through the maps above the split. A half's copy of an operand
/// vertex the tool happens to pass through (`OnToolVertex`) lies there
/// by its values alone, and is not one.
fn on_its_tool<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    cell: &Construction,
    face: &Construction,
    tol: geom_core::Tol,
) -> bool {
    let Origin::Minted(name) = &cell.origin else {
        return false;
    };
    let seg = name.path.first();
    if !matches!(
        seg,
        Some(RoleSeg::CrossingVertex { .. } | RoleSeg::SectionEdge { .. })
    ) {
        return false;
    }
    let Some(Node::Split { target, tool }) = doc.node(name.node) else {
        return false;
    };
    let below = |on: Construction| Construction {
        origin: on.origin,
        maps: cell.maps.iter().cloned().chain(on.maps).collect(),
    };
    if *face == below(plane(doc, tool, tol)) {
        return true;
    }
    match seg {
        Some(RoleSeg::SectionEdge { face: across }) => {
            construction(doc, target.read, across, tol).is_ok_and(|on| *face == below(on))
        }
        _ => false,
    }
}

/// [`lies_on`] by the two minted names. `bounds` answers whether a
/// vertex bounds a wall's run, off the profile of the extrude a name's
/// node is; inside a part it answers `false`.
fn on_face(
    cell: &StableName,
    face: &StableName,
    bounds: &dyn Fn(RecipeNodeId, &crate::names::PieceRun, &crate::names::ProfileVertexRef) -> bool,
) -> bool {
    use crate::names::attribute::{SegOrigin, origin};
    if cell.node != face.node || face.kind != crate::names::EntityKind::Face {
        return false;
    }
    let ([seg], [wall]) = (cell.path.as_slice(), face.path.as_slice()) else {
        return false;
    };
    match (seg, wall) {
        (RoleSeg::RimEdge(end, _) | RoleSeg::CapVertex(end, _), RoleSeg::Cap(cap, _)) => {
            // Every region's cap at one end is on the one end plane.
            end == cap
        }
        (RoleSeg::RimEdge(_, run), RoleSeg::Lateral(wall)) => run == wall,
        (RoleSeg::LateralEdge(v) | RoleSeg::CapVertex(_, v), RoleSeg::Lateral(wall)) => {
            bounds(cell.node, wall, v)
        }
        (carried, carrying) => {
            let (SegOrigin::Carried(of, _), SegOrigin::Carried(on, _)) =
                (origin(carried), origin(carrying))
            else {
                return false;
            };
            let mut same = carried.clone();
            same.each_name_mut(&mut |held| {
                if let crate::names::HoldMut::Shared(held) = held {
                    *held = on.clone().into();
                }
            });
            same == *carrying && on_face(of, on, bounds)
        }
    }
}

/// **The construction of a plane**: a plane read off a face is that
/// face's ([`construction`]), its sense aside, so a flip of one is the
/// face's too. Any other plane — a frame's coordinate plane, a slid or
/// spun one — is its pose ([`Origin::Pose`]), and so is one read off a
/// face the walk does not reach: two reads of one pose are still one
/// plane.
fn plane<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    plane: &crate::pose::RoleRead<crate::VarId>,
    tol: geom_core::Tol,
) -> Construction {
    use crate::pose::PoseDef;
    let pose = || Construction {
        origin: Origin::Pose(plane.read, plane.role),
        maps: Vec::new(),
    };
    if plane.role.is_some() {
        return pose();
    }
    match doc.var(plane.read).and_then(|var| var.def().pose()) {
        Some(PoseDef::Flip { pose }) => self::plane(doc, pose, tol),
        Some(PoseDef::Plane { face }) => {
            match doc.selection(*face).map(|s| (s, s.names.as_slice())) {
                Some((select, [name])) if !select.body.is_indexed() => {
                    construction(doc, select.body.read, name, tol).unwrap_or_else(|_| pose())
                }
                _ => pose(),
            }
        }
        Some(
            PoseDef::Axis { .. }
            | PoseDef::Point { .. }
            | PoseDef::Flag { .. }
            | PoseDef::Cut { .. }
            | PoseDef::Pivot { .. }
            | PoseDef::PivotAt { .. }
            | PoseDef::Slide { .. }
            | PoseDef::Spin { .. }
            | PoseDef::Through { .. }
            | PoseDef::FaceChart { .. }
            | PoseDef::Carried { .. },
        )
        | None => pose(),
    }
}

/// **The construction of the entity `name` names in `read`'s value**:
/// the walk down from the read to the node that minted it.
///
/// At each node the walk either passes a name-carrying edge
/// ([`crate::names::verbatim_edge`], N1), which adds no name segment,
/// or reads the name's outermost segment there. A `Part` and a split
/// that leaves the entity intact pass it through whole. A mirror is a
/// map: the cell is its source's, read through the mirror, except that
/// a reflection fixes its plane, so a cell of the plane's own
/// construction ([`plane`]), or one lying on that face ([`lies_on`]),
/// is the source's cell read again. A draft is a map of the walls it
/// turned and of every edge and vertex; a face it left alone is the
/// source's cell read again. A minted role ends the walk,
/// except a split's section face, which lies on the split's tool
/// ([`plane`]), and a crossing vertex, read against the split's
/// `Above` half ([`crossing`]). A carried segment names the entity in the read that
/// segment says — a `From`'s own read, an `Instance`'s pattern input,
/// a one-body operation's target — where the walk continues.
///
/// # Errors
///
/// [`Unwalked`], naming the node the walk stopped at.
pub fn construction<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    read: crate::VarId,
    name: &StableName,
    tol: geom_core::Tol,
) -> Result<Construction, Unwalked> {
    walk(doc, read, name, tol, &mut None)
}

/// [`construction`]'s walk, answering in `copied` the entity as the
/// first copy it passes holds it: that copy's read and its name there.
fn walk<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    read: crate::VarId,
    name: &StableName,
    tol: geom_core::Tol,
    copied: &mut Option<(crate::VarId, StableName)>,
) -> Result<Construction, Unwalked> {
    use crate::names::VerbatimEdge;
    use crate::names::attribute::{CarriedAs, SegOrigin, origin};
    let node = |at: RecipeNodeId| doc.node(at).ok_or(Unwalked::Absent(at));
    let mut maps = Vec::new();
    let (mut read, mut name) = (read, name.clone());
    let mut at = doc.operation_of(read).ok_or(Unwalked::Unread(read))?;
    loop {
        // A `⊔`'s name of a member's entity, read in that member, is
        // the member's own name.
        if matches!(doc.node(name.node), Some(Node::Assemble { .. }))
            && let [RoleSeg::From { read: member, of }] = name.path.as_slice()
            && *member == read
        {
            name = (**of).clone();
            continue;
        }
        // A pick is its piece of the copy, where the copy holds it.
        if doc.pick(read).is_some() {
            copied.get_or_insert_with(|| (read, name.clone()));
            read = piece(doc, read, &mut maps)?;
            at = operation(doc, at, read)?;
            continue;
        }
        if at != name.node {
            read = match crate::names::verbatim_edge(doc, node(at)?) {
                // A copy carries its source's names verbatim.
                Some(VerbatimEdge::Copied { source }) => {
                    copied.get_or_insert_with(|| (read, name.clone()));
                    maps.push(Map::World(at));
                    doc.through_sources(source).read
                }
                Some(VerbatimEdge::Intact { target }) => target,
                Some(VerbatimEdge::Reflected { body, plane }) => {
                    let source = walk(doc, body, &name, tol, copied)?;
                    let fixed = self::plane(doc, plane, tol);
                    if source != fixed && !lies_on(doc, &source, &fixed, tol) {
                        maps.push(Map::Mirror(at));
                    }
                    maps.extend(source.maps);
                    return Ok(Construction {
                        origin: source.origin,
                        maps,
                    });
                }
                Some(VerbatimEdge::Drafted { body, walls }) => {
                    let member = match maps.last() {
                        Some(Map::Member(family, values)) if *family == at => values.as_slice(),
                        _ => &[],
                    };
                    if !left_alone(doc, walls, &name, member) {
                        maps.push(Map::Drafted(at));
                    }
                    body.ok_or(Unwalked::Unread(walls))?
                }
                Some(VerbatimEdge::Continued { body }) => body.ok_or(Unwalked::Through(at))?,
                None => return Err(Unwalked::Through(at)),
            };
            at = operation(doc, at, read)?;
            continue;
        }
        let seg = name.path.first().ok_or(Unwalked::Unclassified(at))?;
        let of = match origin(seg) {
            SegOrigin::Minted => {
                return match (seg, node(at)?) {
                    (RoleSeg::SectionFace, Node::Split { tool, .. }) => {
                        let tool = plane(doc, tool, tol);
                        maps.extend(tool.maps);
                        Ok(Construction {
                            origin: tool.origin,
                            maps,
                        })
                    }
                    (RoleSeg::SectionFace, _) => Err(Unwalked::Misplaced(at)),
                    (RoleSeg::CrossingVertex { .. }, Node::Split { .. }) => {
                        let half = split_half(doc, read).ok_or(Unwalked::Misplaced(at))?;
                        Ok(Construction {
                            origin: Origin::Minted(crossing(name, half, at)?),
                            maps,
                        })
                    }
                    _ => {
                        let mut minted = name;
                        minted
                            .path
                            .truncate(crate::names::role::fragment_tail_start(&minted.path));
                        Ok(Construction {
                            origin: Origin::Minted(minted),
                            maps,
                        })
                    }
                };
            }
            SegOrigin::Unclassified => return Err(Unwalked::Unclassified(at)),
            // A part's entity enters at its instance, where the walk stops:
            // what is under the mark is spelled in the part's ids.
            SegOrigin::Carried(of, CarriedAs::OfPart) => {
                let held = StableName {
                    path: vec![seg.clone()],
                    ..name.clone()
                };
                copied.get_or_insert_with(|| (read, held));
                maps.push(Map::World(at));
                return Ok(Construction {
                    origin: Origin::Minted(of.clone()),
                    maps,
                });
            }
            SegOrigin::Carried(of, _) => of.clone(),
        };
        // A member is its operation at one value of its indices: its
        // name is that operation's own, read on at the same node.
        if let RoleSeg::Member { at: values, .. } = seg {
            maps.push(Map::Member(at, values.clone()));
            name = of;
            continue;
        }
        read = carried_read(seg, node(at)?, at)?;
        at = operation(doc, at, read)?;
        name = of;
    }
}

/// **The read of the piece `pick` picks, in the `⊔` that holds it**: the
/// walk down from the copy, each step of the pick's path one operand of
/// the `⊔` reached, pushing on `maps` every placement it stands through,
/// those between two steps among them. So a piece read by its pick and
/// the same piece read in the whole copy are placed by one chain, and
/// two pieces a copy holds by two paths are not.
///
/// # Errors
///
/// [`Unwalked::InAPart`] where the path enters an instance's part, whose
/// placements this document does not hold. [`Unwalked::Through`] at
/// anything else that is not the `⊔` holding the next step: the doors
/// admit no such path (`edit::pick_fault`), and a node that came to keep
/// its operand's pieces would place them by a map this walk does not
/// know.
fn piece<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    pick: crate::VarId,
    maps: &mut Vec<Map>,
) -> Result<crate::VarId, Unwalked> {
    use crate::names::VerbatimEdge;
    let (mut read, path) = doc
        .pick_path(pick)
        .filter(|&(copy, _)| doc.pick(copy).is_none())
        .ok_or(Unwalked::Unread(pick))?;
    for step in path {
        loop {
            // What is copied may be a piece itself, by a path of its own.
            if doc.pick(read).is_some() {
                read = piece(doc, read, maps)?;
                continue;
            }
            let at = doc.operation_of(read).ok_or(Unwalked::Unread(read))?;
            let node = doc.node(at).ok_or(Unwalked::Absent(at))?;
            if let crate::Node::InstantiatePart { .. } = node {
                return Err(Unwalked::InAPart(at));
            }
            if let Some(VerbatimEdge::Copied { source }) = crate::names::verbatim_edge(doc, node) {
                maps.push(Map::World(at));
                read = doc.through_sources(source).read;
                continue;
            }
            match node {
                crate::Node::Assemble { members }
                    if members.reads().any(|member| member.read == step) =>
                {
                    break;
                }
                _ => return Err(Unwalked::Through(at)),
            }
        }
        read = step;
    }
    Ok(read)
}

/// **Whether a draft is shown to have left the entity `name` alone**: a
/// face that is none of the `walls` it selects, which holds its surface.
///
/// `name` is spelled as the drafted body's table spells it, and `walls`
/// as the table evaluation resolves them in does, which for one member of
/// a family is the member's own. So each wall is compared in the body's
/// spelling ([`crate::mate::member::spelled_in_member`]), `member` the
/// member of the draft's own family the walk reads. A wall with no such
/// spelling, a selection that is no more, an edge and a vertex show
/// nothing.
fn left_alone<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    walls: crate::VarId,
    name: &StableName,
    member: &[(crate::VarId, u32)],
) -> bool {
    name.kind == crate::names::EntityKind::Face
        && doc.selection(walls).is_some_and(|select| {
            let body = doc.selected_body(select);
            select.names.iter().all(|wall| {
                crate::mate::member::spelled_in_member(doc, &body, wall, member)
                    .is_some_and(|wall| wall != *name)
            })
        })
}

/// **The half of a split the read `read` reads**: the split's output
/// port it is, through a selection of it. `None` for any other read.
fn split_half<P>(doc: &crate::doc::Doc<P>, read: crate::VarId) -> Option<crate::SplitHalf> {
    let read = doc.selection(read).map_or(read, |select| select.body.read);
    match doc.var(read)?.def() {
        crate::var::VarDef::Output { port, .. } => crate::SplitHalf::ALL
            .into_iter()
            .find(|half| half.port() == *port),
        _ => None,
    }
}

/// **A split's crossing vertex as one construction across its halves**:
/// the split, the crossed edge and the sense read against the
/// [`crate::SplitHalf::Above`] half. Each half holds its own copy of a
/// crossing, its sense against that half, so the `Below` copy's sense
/// is the `Above` copy's read the other way (`Sense::other_half`). A
/// crossing holds one piece of the edge on each side, so its sense
/// always crosses.
///
/// # Errors
///
/// [`Unwalked::Misplaced`] at `at` for a `Below` copy whose sense no
/// split reads on its line, which has no other half's read.
fn crossing(
    mut name: StableName,
    half: crate::SplitHalf,
    at: RecipeNodeId,
) -> Result<StableName, Unwalked> {
    if half == crate::SplitHalf::Below
        && let Some(RoleSeg::CrossingVertex { edge, sense }) = name.path.first_mut()
    {
        *sense = sense.other_half(edge).ok_or(Unwalked::Misplaced(at))?;
    }
    Ok(name)
}

/// **The operation defining the read `read`** that `at` takes (D10).
///
/// # Errors
///
/// [`Unwalked::Unresolved`] where no live operation defines it.
fn operation<P>(
    doc: &crate::doc::Doc<P>,
    at: RecipeNodeId,
    read: crate::VarId,
) -> Result<RecipeNodeId, Unwalked> {
    doc.read_operation(read).ok_or(Unwalked::Unresolved(at))
}

/// **The read a carried segment at `at` names its entity in**, by the
/// segment and the node together: a `From`'s own read, a split's
/// target.
///
/// # Errors
///
/// [`Unwalked::Misplaced`] for a segment `at`'s kind does not carry.
fn carried_read<P>(
    seg: &RoleSeg,
    node: &Node<P>,
    at: RecipeNodeId,
) -> Result<crate::VarId, Unwalked> {
    let misplaced = Unwalked::Misplaced(at);
    match (seg, node) {
        (RoleSeg::From { read, .. }, _) => Ok(*read),
        // Every other carried segment is a split's, carried from its
        // target.
        (_, Node::Split { target, .. }) => Ok(target.read),
        _ => Err(misplaced),
    }
}

/// The deciding node's inputs a row's cells are keyed in: the read
/// and table each [`topo::Operand`] names, and the node's tool, if it
/// cuts with one.
pub(crate) struct RowInputs<'a> {
    /// Operand A's read and table (a one-body operation's input).
    pub a: (crate::VarId, &'a NameTable),
    /// Operand B's, for an operation that reads two bodies.
    pub b: Option<(crate::VarId, &'a NameTable)>,
    /// The tool read, for an operation that cuts with one.
    pub tool: Option<crate::pose::RoleRead<crate::VarId>>,
}

/// **The kernel's rows, named**: each cell by its name in the input
/// table its key is in.
///
/// # Errors
///
/// [`NamingError::Emission`] for a tool cell of a node that reads no
/// tool (`work/intent/a-pose-defined-split-tool-names-no-tool-cell.md`),
/// or ([`ROW_CELL_NOT_IN_TABLE`]) a cell the input's table does not
/// name.
///
/// # Panics
///
/// For operand B's cell of a node that reads one body: the kernel
/// records only the operands it was handed.
pub(crate) fn name_rows(
    rows: &[topo::Coincidence],
    inputs: &RowInputs<'_>,
) -> Result<Vec<NamedCoincidence>, NamingError> {
    const UNNAMED: &str = "a coincidence row names a cell no input of its node names";
    let name = |cell: &topo::RowCell| -> Result<NamedCell, NamingError> {
        let unnamed = || NamingError::Emission { what: UNNAMED };
        match *cell {
            topo::RowCell::Tool => inputs
                .tool
                .map(|read| NamedCell::Tool {
                    input: read.read,
                    role: read.role,
                })
                .ok_or_else(unnamed),
            topo::RowCell::Input { input, cell } => {
                let (node, table) = match input {
                    topo::Operand::A => inputs.a,
                    topo::Operand::B => inputs.b.unwrap_or_else(|| {
                        unreachable!(
                            "a coincidence row names operand B's {cell:?} for a node that reads \
                             one body, though the kernel records only the operands it is handed"
                        )
                    }),
                };
                let name = cell_name(table, cell).ok_or(NamingError::Emission {
                    what: ROW_CELL_NOT_IN_TABLE,
                })?;
                Ok(NamedCell::Entity {
                    input: node,
                    name: name.clone(),
                })
            }
        }
    };
    rows.iter()
        .map(|row| {
            let cells = row
                .every_cell()
                .map(|cell| name(&cell))
                .collect::<Result<Vec<_>, _>>()?;
            if row.relation == topo::Relation::Meet {
                return NamedCoincidence::meet(
                    cells,
                    row.site,
                    (row.margin, row.discharge),
                    RowOrigin::Node,
                );
            }
            Ok(NamedCoincidence {
                cells,
                relation: row.relation,
                site: row.site,
                margin: row.margin,
                discharge: row.discharge,
                origin: RowOrigin::Node,
            })
        })
        .collect()
}

/// **A profile's decided junctions, as rows** (D1's profile tangency):
/// each tangent joint validation decided Zero that no constructor made,
/// its two cells the pieces the arriving and leaving segments are. The
/// rows come in canonical order: loops region by region, joints
/// ascending.
///
/// # Panics
///
/// For a canonical segment `pieces` does not name: the pieces and the
/// validated profile were built from one program by one pass, so this
/// is a kernel bug.
pub(crate) fn name_junctions<T: geom_core::Real>(
    profile: RecipeNodeId,
    validated: &profile::ValidatedProfile<T>,
    pieces: &crate::eval::ProfilePieces,
) -> Vec<NamedCoincidence> {
    let mut rows = Vec::new();
    for (loop_index, lp) in validated.loops().enumerate() {
        let n = lp.segments().len();
        let piece = |segment: usize| -> NamedCell {
            let Some(piece) = pieces
                .edges
                .get(loop_index)
                .and_then(|edges| edges.get(segment))
            else {
                unreachable!(
                    "profile {profile:?}'s junction names segment {segment} of loop {loop_index}, \
                     which its pieces do not hold, though the pieces and the validated profile \
                     are built from one program by one pass"
                )
            };
            NamedCell::Piece {
                profile,
                piece: piece.clone(),
            }
        };
        for decided in lp.decided_joints() {
            let joint = decided.joint;
            let relation = match decided.carriers {
                profile::JointCarriers::Same => topo::Relation::SameOriented,
                profile::JointCarriers::Tangent => topo::Relation::Tangent {
                    aligned: !decided.reverses,
                },
            };
            rows.push(NamedCoincidence {
                cells: vec![piece((joint + n - 1) % n), piece(joint)],
                relation,
                site: topo::DecisionSite::ProfileJunction,
                margin: decided.margin,
                discharge: topo::Discharge::of(decided.margin),
                origin: RowOrigin::Node,
            });
        }
    }
    rows
}
