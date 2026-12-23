//! **The edit a finding names, checked** (`[intent.checked]`: "a finding
//! names a particular edit only where the document with that edit made
//! would establish what the finding says is missing"). Each candidate is
//! made through the public edit doors on a copy of the document, whose
//! own rules refuse a mate the placement cannot carry
//! ([`crate::mate::solve::admits`]'s reading, asked by every door that
//! writes a bundle), and is named only where, with it made:
//!
//! 1. what the finding says is missing is established;
//! 2. every copy stands where it stood;
//! 3. no coincidence the check proved is unproven.
//!
//! For a mate ([`Edits::made`]) the three are read off the document the
//! gesture answers: the statement its mates make ([`establishes`]), the
//! mated copy's pose before and after ([`Edits::gesture`]), and each
//! proven row the copy is under, asked again ([`Edits::keeps`]). A
//! variable edit ([`Edits::one_variable`]) is asked the first, its row's
//! proof again. The other two follow from what it is: the two variables
//! are of equal value, so every number stands; and a proof is a theorem
//! for every value of the variables, so it holds where two of them are
//! one.
//!
//! Two bounds on that, each of which only withholds a mate and never
//! offers one unchecked:
//!
//! - A mate is tried only on a copy that at most [`RESTING_MOST`] proven
//!   rows read. The finding then says that it was not tried, and why
//!   ([`Untried`]).
//! - A proven row is asked again off its two cells alone, so a mate is
//!   withheld where only the replay of the row's own operation could
//!   prove it again.
//!
//! No candidate is judged from the row's residual: a solve is an ordinary
//! expression, which does not say that it came from two poses.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::stated::{self, Stated};
use super::{
    Axes, Canceled, Component, Construction, Heading, Map, MateEdit, MatePose, NamedCell,
    NamedCoincidence, Origin, Recourse, Traced, Untried, Walked, constructions, one_axis, replay,
    stated_by_the_mates,
};
use crate::node::RecipeNodeId;
use crate::{
    DocEdit, EvalOptions, Evaluation, Formula, Maintenance, MateSense, ProfileDoc, Recording,
    VarId, VarKind,
};

/// **How many proven rows may read a copy that a mate is tried on.**
/// Each mate tried replays, in the document with it made, the copy and
/// what stands on it, so the cost of a check's mates grows with the rows
/// that read each copy times the copies. REASON
const RESTING_MOST: usize = 8;

/// **A cell where a mate would read it**: the first copy it is read
/// through, and its face there. A cell in a family's member has none
/// ([`family`]).
struct Seat {
    /// The placement whose copy the cell is in, `None` for a cell read
    /// where it was built.
    placement: Option<RecipeNodeId>,
    /// The body the face is read in where it stands: that copy, or the
    /// cell's own read.
    body: VarId,
    /// The face's name there.
    name: crate::StableName,
}

/// Where a mate would read `cell`, whose construction is `at`; `None`
/// for a cell that is no entity, or in a member of a family.
fn seat(
    doc: &ProfileDoc,
    cell: &NamedCell,
    at: &Construction,
    tol: geom_core::Tol,
) -> Option<Seat> {
    let NamedCell::Entity { input, name } = cell else {
        return None;
    };
    let mut copied = None;
    super::walk(doc, *input, name, tol, &mut copied).ok()?;
    let seat = match (at.maps.first(), copied) {
        (Some(Map::World(placement)), Some((body, name))) => Seat {
            placement: Some(*placement),
            body,
            name,
        },
        _ => Seat {
            placement: None,
            body: *input,
            name: name.clone(),
        },
    };
    (!family(doc, seat.body)).then_some(seat)
}

/// Whether `body` is read as a family of bodies, which no mate's side
/// reads: the edit door takes one there and the placement refuses it.
fn family(doc: &ProfileDoc, body: VarId) -> bool {
    let read = doc.through_sources(body);
    !read.is_indexed() && doc.yielding(read.read).is_some()
}

/// **What the replay left of a row**, which the edit has to answer.
pub(super) struct Residue {
    /// The first component of one axis, one radius and one sense left,
    /// for two cells with an axis.
    pub(super) left: Option<Component>,
    /// The pose a mate reads off each of the row's two faces.
    pub(super) reads: [Option<VarKind>; 2],
    /// The row's two axes, where it has them.
    pub(super) axes: Option<Axes>,
    /// The two variables whose difference the row's gap is a constant
    /// times.
    pub(super) gap: Option<[VarId; 2]>,
}

/// **One of a row's two cells, as a side of a mate**.
struct Side<'a> {
    /// Where a mate would read it.
    seat: Seat,
    /// Its construction.
    at: &'a Construction,
    /// The pose its axis's mates reach.
    reached: Option<VarId>,
    /// The copy it is read in.
    copy: Option<VarId>,
}

/// **An edited document and what the check reads of it**: its mates'
/// statements, and its replay as far as a row has asked for one.
struct Edited {
    doc: ProfileDoc,
    stated: Stated,
    /// The nodes asked for, and the replay of what they read.
    replayed: Option<(BTreeSet<RecipeNodeId>, replay::Replay)>,
}

/// A row by its place: its node's among the nodes, and its own among
/// that node's rows.
type At = (usize, usize);

/// The check's nodes, each with its rows.
type Nodes<'a> = &'a [(RecipeNodeId, &'a [NamedCoincidence])];

/// The edits a gesture records, and the named variables it drops.
type Gesture = (Vec<DocEdit<crate::ProfileProgram>>, Vec<VarId>);

/// **The edits a check's findings name**, each made and checked once
/// however many rows it answers.
pub(super) struct Edits<'a> {
    doc: &'a ProfileDoc,
    resolver: Option<&'a std::sync::Arc<dyn crate::part::PartResolver>>,
    tol: geom_core::Tol,
    stop: &'a crate::Stop,
    nodes: Nodes<'a>,
    /// Whether the check proved each row.
    proven: &'a [Vec<bool>],
    open: replay::Open<'a>,
    /// Each mate made: the edit as named, or `None` where it moves the
    /// copy or unproves a row.
    mates: HashMap<MateEdit, Option<MateEdit>>,
    /// Each variable edit made, `None` where the doors refuse it.
    variables: BTreeMap<[VarId; 2], Option<Edited>>,
    /// The copies the check's unproven rows are read in, evaluated where
    /// they stand; none until a mate is made.
    standing: std::cell::OnceCell<Evaluation<f64>>,
    /// The proven rows that read each copy a mate was considered on.
    resting: BTreeMap<RecipeNodeId, Vec<At>>,
    /// The nodes that read each node.
    readers: BTreeMap<RecipeNodeId, Vec<RecipeNodeId>>,
}

impl<'a> Edits<'a> {
    /// The edits of a check of `doc` that `proven` answers, its replay
    /// `open`.
    pub(super) fn new(
        (doc, resolver, tol, stop): (
            &'a ProfileDoc,
            Option<&'a std::sync::Arc<dyn crate::part::PartResolver>>,
            geom_core::Tol,
            &'a crate::Stop,
        ),
        (nodes, proven): (Nodes<'a>, &'a [Vec<bool>]),
        open: replay::Open<'a>,
    ) -> Self {
        let mut readers: BTreeMap<RecipeNodeId, Vec<RecipeNodeId>> = BTreeMap::new();
        for node in doc.ids() {
            for read in doc.upstream(node) {
                readers.entry(read).or_default().push(node);
            }
        }
        Self {
            doc,
            resolver,
            tol,
            stop,
            nodes,
            proven,
            open,
            mates: HashMap::new(),
            variables: BTreeMap::new(),
            standing: std::cell::OnceCell::new(),
            resting: BTreeMap::new(),
            readers,
        }
    }

    /// **The edit that settles the row at `at`**, whose cells are walked
    /// to `walked` and whose replay left `residue`: a mate first, then
    /// one variable for two (`[placement]`: a relation the placement can
    /// still carry is a mate). `None` where no candidate passes. Beside it,
    /// where it is no mate, the copies none was tried on.
    ///
    /// # Errors
    ///
    /// [`Canceled`] once the check's token is canceled.
    pub(super) fn settling(
        &mut self,
        at: At,
        walked: &[Result<Construction, super::Unwalked>],
        residue: &Residue,
    ) -> Result<(Option<Recourse>, Vec<Untried>), Canceled> {
        if self.stop.cancel.is_canceled() {
            return Err(Canceled);
        }
        let mut untried = Vec::new();
        let row = &self.nodes[at.0].1[at.1];
        if let Some(mate) = self.mate(row, walked, residue, &mut untried)? {
            return Ok((Some(Recourse::Mate(Box::new(mate))), Vec::new()));
        }
        let variable = match residue.gap {
            Some(pair) => self.one_variable(at, pair)?,
            None => None,
        };
        Ok((variable, untried))
    }

    /// **The mate that would establish what `row` is missing**: one axis
    /// where the axis is left, else one plane, for two faces the replay
    /// read as poses of that kind. Each copy is tried as the one to mate:
    /// first the one no axis mate reaches yet, then the one placed later,
    /// since what stood first is what the later was placed against.
    /// `None` where no copy can carry one, or none passes ([`Self::made`]);
    /// `untried` takes each copy too many proven rows read
    /// ([`RESTING_MOST`]).
    fn mate(
        &mut self,
        row: &NamedCoincidence,
        walked: &[Result<Construction, super::Unwalked>],
        residue: &Residue,
        untried: &mut Vec<Untried>,
    ) -> Result<Option<MateEdit>, Canceled> {
        let kind = match residue.left {
            Some(Component::Axis) => VarKind::Axis,
            None if matches!(
                row.relation,
                topo::Relation::SameOriented | topo::Relation::SameOpposite
            ) =>
            {
                VarKind::Plane
            }
            _ => return Ok(None),
        };
        // A sphere's centre on an axis states no direction: a mate of the
        // axis its revolve happens to be about would turn it.
        if residue.reads != [Some(kind); 2] {
            return Ok(None);
        }
        let ([Ok(a), Ok(b)], [ca, cb]) = (walked, row.cells.as_slice()) else {
            return Ok(None);
        };
        let side = |i: usize, cell, at| {
            Some(Side {
                seat: seat(self.doc, cell, at, self.tol)?,
                at,
                reached: residue.axes.and_then(|axes| axes.reached[i]),
                copy: residue.axes.and_then(|axes| axes.copies[i]),
            })
        };
        let (Some(a), Some(b)) = (side(0, ca, a), side(1, cb, b)) else {
            return Ok(None);
        };
        let place = |side: &Side<'_>| (side.reached.is_none(), side.seat.placement);
        let sides = if place(&b) > place(&a) {
            [(&b, &a), (&a, &b)]
        } else {
            [(&a, &b), (&b, &a)]
        };
        // A plane row decides its sense; one axis is either.
        let senses: &[MateSense] = match (kind, row.relation) {
            (VarKind::Plane, topo::Relation::SameOpposite) => &[MateSense::Opposed],
            (VarKind::Plane, _) => &[MateSense::Same],
            _ => &[MateSense::Same, MateSense::Opposed],
        };
        for (mated, onto) in sides {
            let candidates = self.candidates(kind, mated, onto);
            let Some(MateEdit {
                placement, copy, ..
            }) = candidates.first()
            else {
                continue;
            };
            let proven = self.resting(*placement).len();
            if proven > RESTING_MOST {
                let copy = Untried {
                    copy: *copy,
                    proven,
                };
                if !untried.contains(&copy) {
                    untried.push(copy);
                }
                continue;
            }
            for edit in candidates {
                for &sense in senses {
                    let edit = MateEdit {
                        sense,
                        ..edit.clone()
                    };
                    let Some(tried) = tried(self.doc, &edit, self.tol) else {
                        continue;
                    };
                    if establishes(&tried, row, kind, self.tol)
                        && let Some(edit) = self.made(edit, &tried)?
                    {
                        return Ok(Some(edit));
                    }
                }
            }
        }
        Ok(None)
    }

    /// The mates of `kind` that would put `mated`'s copy onto `onto`, in
    /// the order they are tried: a pose variable before a face, the pose
    /// the other copy's mates already reach first. Each is of the sense
    /// `Same` until one is tried.
    fn candidates(&self, kind: VarKind, mated: &Side<'_>, onto: &Side<'_>) -> Vec<MateEdit> {
        let doc = self.doc;
        let Some(placement) = mated.seat.placement else {
            return Vec::new();
        };
        let source = match doc.node(placement) {
            Some(crate::Node::Place { source, .. }) => doc.through_sources(source.read).read,
            Some(_) => mated.seat.body,
            None => return Vec::new(),
        };
        let face = |body: VarId, side: &Side<'_>| {
            (!family(doc, body)).then(|| MatePose::Face {
                body,
                face: Box::new(side.seat.name.clone()),
            })
        };
        // The axis a revolve outputs, which its bands are about.
        let output = |side: &Side<'_>| match stated::axis_of(doc, side.at).origin {
            Origin::Pose(read, None) if kind == VarKind::Axis => Some(MatePose::Read(read)),
            _ => None,
        };
        let on = [output(mated), face(source, mated)];
        let to = [
            onto.reached
                .filter(|_| kind == VarKind::Axis)
                .map(MatePose::Read),
            output(onto),
            face(onto.seat.body, onto),
        ];
        on.iter()
            .flatten()
            .flat_map(|on| {
                to.iter().flatten().map(|to| MateEdit {
                    placement,
                    copy: mated.seat.body,
                    kind,
                    on: on.clone(),
                    to: to.clone(),
                    sense: MateSense::Same,
                    reader: matches!(to, MatePose::Read(_))
                        .then_some(onto.copy)
                        .flatten(),
                    drops: Vec::new(),
                })
            })
            .collect()
    }

    /// **`edit` made**: answered with the named variables it drops where
    /// the gesture takes it, every copy stands where it stood and every
    /// proven row is proven still; `None` where one of the three fails.
    /// `tried` is the document with the mate written ([`tried`]).
    fn made(&mut self, edit: MateEdit, tried: &ProfileDoc) -> Result<Option<MateEdit>, Canceled> {
        if let Some(known) = self.mates.get(&edit) {
            return Ok(known.clone());
        }
        let named = match self.gesture(&edit, tried)? {
            Some((edits, drops)) => self.keeps(edit.placement, edits)?.then(|| MateEdit {
                drops,
                ..edit.clone()
            }),
            None => None,
        };
        self.mates.insert(edit, named.clone());
        Ok(named)
    }

    /// **The edits the mate's own gesture records**
    /// ([`Recording::constrain`]), with the named variables the values it
    /// drops read, where they leave the copy standing where it stood. The mate
    /// is one placement's bundle, and every copy placed against that one
    /// is read off where it stands, so its pose is every copy's.
    ///
    /// The two poses are two results of one edit at the current values: they
    /// say whether following the finding moves the part, and decide no
    /// coincidence.
    ///
    /// The gesture reads the copy and what it is placed by, so it is run
    /// on those nodes alone: what the copy reads in `tried`.
    fn gesture(&self, edit: &MateEdit, tried: &ProfileDoc) -> Result<Option<Gesture>, Canceled> {
        let part = only(self.doc, &closed([edit.placement], |at| tried.upstream(at)));
        let cancel = &self.stop.cancel;
        let opts = self.stop.options(EvalOptions {
            resolver: self.resolver.cloned(),
            ..EvalOptions::default()
        });
        let before = self.standing.get_or_init(|| {
            let doc = only(self.doc, &self.copies());
            crate::evaluate(&doc, None, cancel, &opts, self.tol)
        });
        let mut run = Recording::start(&part, self.tol).served_from(before);
        let mated = run.constrain(edit.placement, edit.mating(), &opts, cancel);
        if cancel.is_canceled() {
            return Err(Canceled);
        }
        let Some(mated) = mated.ok().and_then(|_| run.finish().ok()) else {
            return Ok(None);
        };
        let after = crate::evaluate(&mated.doc, Some(before), cancel, &opts, self.tol);
        if cancel.is_canceled() {
            return Err(Canceled);
        }
        let pose = |doc, ev| crate::SolvedPoses::of(doc, ev).relative_map(edit.placement);
        let (Some(from), Some(to)) = (pose(&part, before), pose(&mated.doc, &after)) else {
            return Ok(None);
        };
        if !stands(&from, &to, self.tol) {
            return Ok(None);
        }
        let mut drops = Vec::new();
        for row in &mated.maintenance {
            if let Maintenance::ValueDropped { by, .. } = row
                && self.doc.var_name(by.id()).is_some()
                && !drops.contains(&by.id())
            {
                drops.push(by.id());
            }
        }
        Ok(Some((mated.edits, drops)))
    }

    /// **Whether every row the check proved is proven with `edits`
    /// made**, a mate on `placement`. A row changes only with what its
    /// cells are read in, so the rows asked are those that read the copy
    /// ([`Self::resting`]).
    ///
    /// Each is read off its two cells' own bodies
    /// ([`replay::Open::proves_by_its_cells`]). The operation that decided
    /// it is not replayed, which would cost each mate about what the check
    /// costs, so a row only that replay could prove (a meeting of cells at
    /// a point) is taken as unproven, and the mate is not named.
    fn keeps(
        &mut self,
        placement: RecipeNodeId,
        edits: Vec<DocEdit<crate::ProfileProgram>>,
    ) -> Result<bool, Canceled> {
        let rows = self.resting(placement).to_vec();
        if rows.is_empty() {
            return Ok(true);
        }
        let mut whole = Recording::start(self.doc, self.tol);
        for edit in edits {
            if whole.apply(edit).is_err() {
                return Ok(false);
            }
        }
        let Ok(whole) = whole.finish() else {
            return Ok(false);
        };
        let mut edited = Edited::of(whole.doc, self.tol);
        // The rows no statement of the edited document's settles are
        // replayed together.
        let rows: Vec<At> = rows
            .into_iter()
            .filter(|&(n, k)| !edited.first_rung(&self.nodes[n].1[k], self.tol))
            .collect();
        if rows.is_empty() {
            return Ok(true);
        }
        let readers: BTreeSet<RecipeNodeId> = rows
            .iter()
            .flat_map(|&(n, k)| edited.cells(&self.nodes[n].1[k], self.tol))
            .collect();
        if !edited.replay(&self.open, readers)? {
            return Ok(false);
        }
        for at in rows {
            if self.stop.cancel.is_canceled() {
                return Err(Canceled);
            }
            if !self.by_its_cells(&edited, at) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// The rows the check proved that read `placement`'s copy: with a
    /// cell in it or in what is built on it.
    fn resting(&mut self, placement: RecipeNodeId) -> &[At] {
        if !self.resting.contains_key(&placement) {
            let below = self.below(placement);
            let rows = self
                .nodes
                .iter()
                .enumerate()
                .flat_map(|(n, (_, rows))| (0..rows.len()).map(move |k| (n, k)))
                .filter(|&(n, k)| {
                    self.proven[n][k]
                        && replay::cells_of(self.doc, &self.nodes[n].1[k])
                            .iter()
                            .any(|node| below.contains(node))
                })
                .collect();
            self.resting.insert(placement, rows);
        }
        &self.resting[&placement]
    }

    /// Whether `edited`'s replay proves the row at `at` off its cells.
    fn by_its_cells(&self, edited: &Edited, (n, k): At) -> bool {
        let (node, rows) = self.nodes[n];
        edited.replayed.as_ref().is_some_and(|(_, replay)| {
            self.open.proves_by_its_cells(
                (&edited.doc, replay),
                (node, &rows[k]),
                edited.read(&rows[k], self.tol),
            )
        })
    }

    /// Whether `edited`'s replay proves the row at `at`.
    fn replayed(&self, edited: &Edited, (n, k): At) -> Result<bool, Canceled> {
        let (node, rows) = self.nodes[n];
        let row = &rows[k];
        let Some((_, replay)) = &edited.replayed else {
            return Ok(false);
        };
        let ordinal = rows[..k].iter().filter(|r| r.site == row.site).count();
        let (one, heading) = edited.read(row, self.tol);
        self.open
            .proves((&edited.doc, replay), (node, row, ordinal), (one, heading))
    }

    /// What the check's unproven rows read their cells in, and what that
    /// reads: every copy a mate is tried on, and every body it is mated
    /// onto.
    fn copies(&self) -> BTreeSet<RecipeNodeId> {
        let cells = self
            .nodes
            .iter()
            .zip(self.proven)
            .flat_map(|((_, rows), proven)| rows.iter().zip(proven))
            .filter(|&(_, &proven)| !proven)
            .flat_map(|(row, _)| replay::cells_of(self.doc, row));
        closed(cells, |at| self.doc.upstream(at))
    }

    /// `node` and every node downstream of it.
    fn below(&self, node: RecipeNodeId) -> BTreeSet<RecipeNodeId> {
        closed([node], |at| {
            self.readers.get(&at).cloned().unwrap_or_default()
        })
    }

    /// **The variable edit that settles the row at `at`, whose gap is a
    /// constant times the difference of `pair`** ([`super::replay`]): the
    /// slot reading one reads the other, the named one where one of the
    /// two is named, else the one declared first; the other way round
    /// where only that passes. The one left goes with its declaration, so
    /// one that carries a tolerance is never left. An edit passes where
    /// one slot alone reads the variable it leaves, the edit doors take
    /// it, and the row, asked again of the document they answer, is
    /// proven.
    fn one_variable(&mut self, at: At, [a, b]: [VarId; 2]) -> Result<Option<Recourse>, Canceled> {
        let doc = self.doc;
        let named = |v| doc.var_name(v).is_some();
        // `VarId`s order by their mint ordinal: declaration order.
        let (from, to) = match (named(a), named(b)) {
            (false, true) => (a, b),
            (true, false) => (b, a),
            _ if a < b => (b, a),
            _ => (a, b),
        };
        for (from, to) in [(from, to), (to, from)] {
            if carries_a_tolerance(doc, from) {
                continue;
            }
            let tol = self.tol;
            let mut edited = self
                .variables
                .remove(&[from, to])
                .unwrap_or_else(|| read_for(doc, from, to, tol).map(|doc| Edited::of(doc, tol)));
            let (node, rows) = self.nodes[at.0];
            let row = &rows[at.1];
            let proven = match &mut edited {
                Some(edited) => {
                    let cells: BTreeSet<RecipeNodeId> = edited.cells(row, tol).collect();
                    let whole = cells.iter().copied().chain([node]).collect();
                    edited.first_rung(row, tol)
                        || (edited.replay(&self.open, cells)? && self.by_its_cells(edited, at))
                        || (row.site != topo::DecisionSite::CensusAtRest
                            && edited.replay(&self.open, whole)?
                            && self.replayed(edited, at)?)
                }
                None => false,
            };
            self.variables.insert([from, to], edited);
            if proven {
                return Ok(Some(Recourse::OneVariable {
                    from,
                    to,
                    to_named: named(to),
                }));
            }
        }
        Ok(None)
    }
}

impl Edited {
    /// `doc`, not yet replayed.
    fn of(doc: ProfileDoc, tol: geom_core::Tol) -> Self {
        Self {
            stated: Stated::of(&doc, tol),
            doc,
            replayed: None,
        }
    }

    /// Whether the door's first rung proves `row` here.
    fn first_rung(&self, row: &NamedCoincidence, tol: geom_core::Tol) -> bool {
        let walked = constructions(&self.doc, row, tol);
        let traced = super::traced(&self.doc, &self.stated, row, &walked, tol);
        super::first_rung(&self.doc, &self.stated, row, &walked, traced, tol)
    }

    /// What the replay reads `row` with: whether its two axes are one by
    /// the mates, and the traced sweep's heading left unread.
    fn read(&self, row: &NamedCoincidence, tol: geom_core::Tol) -> (bool, Option<Heading>) {
        let walked = constructions(&self.doc, row, tol);
        let one = matches!(
            walked.as_slice(),
            [Ok(a), Ok(b)] if one_axis(&self.doc, &self.stated, a, b)
        );
        let heading = match super::traced(&self.doc, &self.stated, row, &walked, tol) {
            Traced::HeadingUnread(heading) => Some(heading),
            Traced::No | Traced::Stated => None,
        };
        (one, heading)
    }

    /// The nodes `row`'s cells are read in, and the profile its heading
    /// is read off.
    fn cells(
        &self,
        row: &NamedCoincidence,
        tol: geom_core::Tol,
    ) -> impl Iterator<Item = RecipeNodeId> {
        let heading = self.read(row, tol).1;
        replay::cells_of(&self.doc, row)
            .into_iter()
            .chain(heading.map(|h| h.profile))
    }

    /// Replays `readers` and what they read, in the check's own session;
    /// `false` where the check replayed nothing.
    fn replay(
        &mut self,
        open: &replay::Open<'_>,
        mut readers: BTreeSet<RecipeNodeId>,
    ) -> Result<bool, Canceled> {
        if let Some((held, _)) = &self.replayed {
            if readers.is_subset(held) {
                return Ok(true);
            }
            readers.extend(held);
        }
        let asked: Vec<RecipeNodeId> = readers.iter().copied().collect();
        self.replayed = open
            .replay(
                &self.doc,
                &asked,
                self.replayed.as_ref().map(|(_, held)| held),
            )?
            .map(|replay| (readers, replay));
        Ok(self.replayed.is_some())
    }
}

/// `from` and every node `next` reaches from it.
fn closed(
    from: impl IntoIterator<Item = RecipeNodeId>,
    next: impl Fn(RecipeNodeId) -> Vec<RecipeNodeId>,
) -> BTreeSet<RecipeNodeId> {
    let mut seen = BTreeSet::new();
    let mut stack: Vec<RecipeNodeId> = from.into_iter().collect();
    while let Some(at) = stack.pop() {
        if seen.insert(at) {
            stack.extend(next(at));
        }
    }
    seen
}

/// **`doc` with no operation but `nodes`**, which are closed upstream: a
/// document each of them evaluates in as in `doc`. Its spaces stay, and
/// so does every variable.
fn only(doc: &ProfileDoc, nodes: &BTreeSet<RecipeNodeId>) -> ProfileDoc {
    let mut doc = doc.clone();
    doc.nodes
        .retain(|id, node| node.is_space() || nodes.contains(id));
    doc
}

/// Whether a copy at `a` stands at `b`: its origin within the band, and
/// each axis turned by no more, levered over the session's box.
fn stands(a: &geom_core::Affine3<f64>, b: &geom_core::Affine3<f64>, tol: geom_core::Tol) -> bool {
    let Ok(band) = geom_core::Band::linear(tol) else {
        return false;
    };
    let arm = geom_core::tolerance::SESSION_BOX_EXTENT;
    let near = |u: geom_core::Vec3<f64>, v: geom_core::Vec3<f64>, arm: f64| {
        (u - v).norm() * arm <= band.zero()
    };
    near(a.translation, b.translation, 1.0)
        && near(a.linear.c0, b.linear.c0, arm)
        && near(a.linear.c1, b.linear.c1, arm)
        && near(a.linear.c2, b.linear.c2, arm)
}

/// `doc` with `edit`'s mate written, where the edit door takes it: a copy
/// with a freedom for the mate gives up the values that set it, and one
/// whose other mates fix any of it refuses.
fn tried(doc: &ProfileDoc, edit: &MateEdit, tol: geom_core::Tol) -> Option<ProfileDoc> {
    let add = DocEdit::AddConstraint {
        placement: edit.placement,
        mate: Box::new(edit.mating().oriented(crate::Orientation::IDENTITY)),
        fresh: Vec::new(),
    };
    Some(crate::apply(doc, &add, tol).ok()?.doc)
}

/// **Whether `edited`, the document with a mate of `kind` written
/// ([`tried`]), establishes what `row` is missing**: its mates state the
/// row's two planes, or its two axes, one construction. No statement
/// reads an orientation, so the one the gesture seats the copy at says
/// the same.
fn establishes(
    edited: &ProfileDoc,
    row: &NamedCoincidence,
    kind: VarKind,
    tol: geom_core::Tol,
) -> bool {
    let walked: Walked = constructions(edited, row, tol);
    let stated = Stated::of(edited, tol);
    match (kind, walked.as_slice()) {
        (VarKind::Axis, [Ok(a), Ok(b)]) => one_axis(edited, &stated, a, b),
        _ => stated_by_the_mates(edited, &stated, row, &walked, tol),
    }
}

/// Whether `var` declares how far it may stray, which goes with it.
fn carries_a_tolerance(doc: &ProfileDoc, var: VarId) -> bool {
    matches!(
        doc.var(var).and_then(crate::Var::free),
        Some(crate::FreeVar::Continuous {
            distribution: Some(_),
            ..
        })
    )
}

/// **`doc` with the one slot reading `from` reading `to`**, named first
/// where it has no name (VR2: a second slot reads a variable only once it
/// is named). `None` where several slots read `from`, or the edit doors
/// refuse.
fn read_for(doc: &ProfileDoc, from: VarId, to: VarId, tol: geom_core::Tol) -> Option<ProfileDoc> {
    let (node, slot) = doc.the_slot_reading(from)?;
    let dimension = doc.var(to)?.kind().dimension()?;
    let named = match doc.var_name(to) {
        Some(_) => None,
        None => Some(named_afresh(doc, to, tol)?),
    };
    let read = DocEdit::SetParam {
        node,
        slot,
        value: Formula::var(to, dimension).into(),
        fresh: Vec::new(),
    };
    let edited = crate::apply(named.as_ref().unwrap_or(doc), &read, tol).ok()?;
    Some(edited.doc)
}

/// `doc` with the unnamed `var` given a name nothing in it holds.
fn named_afresh(doc: &ProfileDoc, var: VarId, tol: geom_core::Tol) -> Option<ProfileDoc> {
    // One name more than there are variables to hold them.
    (0..=doc.var_ids().len()).find_map(|k| {
        let name = crate::VarName::new(format!("shared{k}")).ok()?;
        let rename = DocEdit::RenameVar {
            var: var.into(),
            name: Some(name),
        };
        crate::apply(doc, &rename, tol)
            .ok()
            .map(|applied| applied.doc)
    })
}
