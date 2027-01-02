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
//! For a mate ([`Edits::made`]) the first two are read off the document
//! the gesture answers: the statement its mates make ([`establishes`]),
//! and the mated copy's pose before and after ([`Edits::gesture`]). The
//! third holds because a mate is tried only on a copy that no proven row
//! reads ([`Asking::resting`]): a row changes only with what its cells are
//! read in. Where one does, and the edit door takes a mate that would
//! establish the first, the finding says that it was not tried, and why
//! ([`Untried`]). That withholds sound mates and offers no
//! unsound one. To ask those rows again instead costs a replay of the
//! copy for each mate tried, some 0.3 s where it was measured: over 16
//! pairs of blocks standing on one named level, each copy read by one
//! proven row, five times the rest of the check.
//!
//! A variable edit ([`Edits::one_variable`]) is asked the first, its
//! row's proof again. The other two follow from what it is: the two
//! variables are of equal value, so every number stands; and a proof is a
//! theorem for every value of the variables, so it holds where two of
//! them are one.
//!
//! No candidate is judged from the row's residual: a solve is an ordinary
//! expression, which does not say that it came from two poses.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use super::stated::{self, Completed, Stated};
use super::whole::Asking;
use super::{
    Axes, Canceled, Component, Construction, Decided, Map, MateEdit, MatePose, NamedCell, Origin,
    Reading, Recourse, Rung, Untried, Walked, constructions, one_axis, replay, stated_by_the_mates,
};
use crate::node::RecipeNodeId;
use crate::{
    DocEdit, EvalOptions, Evaluation, Formula, Maintenance, MateSense, ProfileDoc, Recording,
    VarId, VarKind,
};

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
///
/// It is a cut edited, and a mate outside the cut can state something of
/// two poses in it, so its statements are read completed
/// ([`stated::Completed`]).
struct Edited {
    doc: ProfileDoc,
    /// The cut's parts, which no edit here changes.
    parts: Option<Arc<dyn crate::part::PartResolver>>,
    stated: Stated,
    /// The nodes asked for, and the replay of what they read.
    replayed: Option<(BTreeSet<RecipeNodeId>, replay::Replay)>,
}

/// **The row an edit is looked for**: the node that decided it, itself,
/// and its place among that node's rows at its site.
pub(super) type Row<'r> = (RecipeNodeId, &'r Decided, usize);

/// **The edits a check's findings name**, over one cut: each made and
/// checked once however many of the cut's rows it answers.
pub(super) struct Edits<'a> {
    /// The cut, its named variables named afresh ([`to_edit`]).
    doc: ProfileDoc,
    resolver: Option<Arc<dyn crate::part::PartResolver>>,
    tol: geom_core::Tol,
    stop: &'a crate::Stop,
    session: &'a replay::Session<'a>,
    /// Each mate made: the edit as named, or `None` where it is refused or
    /// moves the copy.
    mates: HashMap<MateEdit, Option<MateEdit>>,
    /// Each variable edit made, `None` where the doors refuse it.
    variables: BTreeMap<[VarId; 2], Option<Edited>>,
    /// What the cut's rows are read in, evaluated where it stands, with
    /// the nodes it was asked for; none until a mate is made.
    standing: Option<(BTreeSet<RecipeNodeId>, Evaluation<f64>)>,
}

/// **`cut` as the edit doors take it**: each of `named` holding a name,
/// since a door asks whether a variable has one, and a mint that has
/// minted what it holds. The names are the variables' own ids and not the
/// person's, which no finding reads off here.
fn to_edit(cut: &ProfileDoc, named: &[VarId]) -> ProfileDoc {
    use crate::mint::Minted;
    let mut doc = cut.clone();
    // Where the cut holds the ids of each kind, since a door that drew one
    // again would write it twice.
    let of_kind = |kind: &fn(crate::MintId) -> Minted| -> Vec<Minted> {
        let kind = kind(crate::MintId::new(0, 0));
        match kind {
            Minted::Node(_) => cut.nodes.keys().copied().map(Minted::Node).collect(),
            Minted::Var(_) => cut.vars.keys().copied().map(Minted::Var).collect(),
            Minted::Step(_)
            | Minted::Constraint(_)
            | Minted::Section(_)
            | Minted::Strut(_)
            | Minted::File(_) => {
                let one = core::mem::discriminant(&kind);
                (cut.nodes.values().flat_map(crate::Node::mints))
                    .filter(|minted| core::mem::discriminant(minted) == one)
                    .collect()
            }
            Minted::Char(_) => (cut.vars.values())
                .filter_map(|var| var.def().text())
                .flat_map(crate::Text::ids)
                .copied()
                .map(Minted::Char)
                .collect(),
        }
    };
    doc.mint = crate::mint::Mint::holding(Minted::KINDS.iter().flat_map(of_kind));
    let names = doc.var_names_mut();
    for &var in named {
        let (ordinal, digest) = (var.0.ordinal(), var.0.digest());
        if let Ok(name) = crate::VarName::new(format!("v{ordinal}_{digest:x}")) {
            names.insert(var, name);
        }
    }
    doc
}

impl<'a> Edits<'a> {
    /// The edits of the rows read off `cut`, of whose variables `named`
    /// have a name.
    pub(super) fn new(
        (cut, named): (&ProfileDoc, &[VarId]),
        resolver: Option<Arc<dyn crate::part::PartResolver>>,
        tol: geom_core::Tol,
        stop: &'a crate::Stop,
        session: &'a replay::Session<'a>,
    ) -> Self {
        Self {
            doc: to_edit(cut, named),
            resolver,
            tol,
            stop,
            session,
            mates: HashMap::new(),
            variables: BTreeMap::new(),
            standing: None,
        }
    }

    /// **The edit that settles `at`**, whose cells are walked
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
        at: Row<'_>,
        whole: &Asking<'_>,
        walked: &[Result<Construction, super::Unwalked>],
        residue: &Residue,
    ) -> Result<(Option<Recourse>, Vec<Untried>), Canceled> {
        if self.stop.cancel.is_canceled() {
            return Err(Canceled);
        }
        let mut untried = Vec::new();
        if let Some(mate) = self.mate((at.1, whole), walked, residue, &mut untried)? {
            return Ok((Some(Recourse::Mate(Box::new(mate))), Vec::new()));
        }
        let variable = match residue.gap {
            Some(pair) => self.one_variable(at, whole, pair)?,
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
    /// `untried` takes each copy a proven row reads, where a mate the edit
    /// door takes would answer `row` and is not tried further.
    fn mate(
        &mut self,
        (row, whole): (&Decided, &Asking<'_>),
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
                seat: seat(&self.doc, cell, at, self.tol)?,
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
            for edit in self.candidates(kind, mated, onto) {
                for &sense in senses {
                    let edit = MateEdit {
                        sense,
                        ..edit.clone()
                    };
                    let Some(tried) = tried(&self.doc, &edit, self.tol) else {
                        continue;
                    };
                    if !establishes((&tried, whole), row, kind, self.tol) {
                        continue;
                    }
                    let proven = whole.resting(edit.placement);
                    if proven == 0 {
                        if let Some(edit) = self.made(edit, &tried, row)? {
                            return Ok(Some(edit));
                        }
                    } else if untried.iter().all(|u| u.copy != edit.copy) {
                        untried.push(Untried {
                            copy: edit.copy,
                            proven,
                        });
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
        let doc = &self.doc;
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
        // The axis a revolve or a screw outputs, which its walls are about.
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
    /// the gesture takes it and every copy stands where it stood; `None`
    /// where one of the two fails.
    /// `tried` is the document with the mate written ([`tried`]).
    fn made(
        &mut self,
        edit: MateEdit,
        tried: &ProfileDoc,
        row: &Decided,
    ) -> Result<Option<MateEdit>, Canceled> {
        if let Some(known) = self.mates.get(&edit) {
            return Ok(known.clone());
        }
        let named = self.gesture(&edit, tried, row)?.map(|drops| MateEdit {
            drops,
            ..edit.clone()
        });
        self.mates.insert(edit, named.clone());
        Ok(named)
    }

    /// **What the mate's own gesture drops** ([`Recording::constrain`]):
    /// the named variables the values it takes the place of read, where
    /// it leaves the copy standing where it stood. The mate
    /// is one placement's bundle, and every copy placed against that one
    /// is read off where it stands, so its pose is every copy's.
    ///
    /// The two poses are two results of one edit at the current values: they
    /// say whether following the finding moves the part, and decide no
    /// coincidence.
    ///
    /// The gesture reads the copy and what it is placed by, so it is run
    /// on those nodes alone: what the copy reads in `tried`.
    fn gesture(
        &mut self,
        edit: &MateEdit,
        tried: &ProfileDoc,
        row: &Decided,
    ) -> Result<Option<Vec<VarId>>, Canceled> {
        let part = only(
            &self.doc,
            &closed([edit.placement], |at| tried.upstream(at)),
        );
        let cancel = &self.stop.cancel;
        let opts = self.stop.options(EvalOptions {
            resolver: self.resolver.clone(),
            ..EvalOptions::default()
        });
        // What the row reads its cells in, and what that reads: every
        // copy a mate is tried on, and every body it is mated onto.
        let doc = &self.doc;
        let copies = closed(replay::cells_of(doc, row), |at| doc.upstream(at));
        let standing = match self.standing.take() {
            Some((held, before)) if held == copies => (held, before),
            held => {
                let before = held.map(|(_, before)| before);
                let doc = only(doc, &copies);
                let prior = before.as_ref().map(|ev| ev as _);
                let standing = crate::evaluate(&doc, prior, cancel, &opts, self.tol)
                    .unwrap_or_else(|stopped| stopped.settled_alone());
                (copies, standing)
            }
        };
        let before = &self.standing.insert(standing).1;
        let mut run = Recording::start(&part, self.tol).served_from(before);
        let mated = run.constrain(edit.placement, edit.mating(), &opts, cancel);
        if cancel.is_canceled() {
            return Err(Canceled);
        }
        let Some(mated) = mated.ok().and_then(|_| run.finish().ok()) else {
            return Ok(None);
        };
        let after = crate::evaluate(&mated.doc, Some(before), cancel, &opts, self.tol)
            .unwrap_or_else(|stopped| stopped.settled_alone());
        if cancel.is_canceled() {
            return Err(Canceled);
        }
        let pose = |doc, ev| crate::SolvedPoses::of(doc, ev).relative(edit.placement);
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
        Ok(Some(drops))
    }

    /// **The variable edit that settles `at`, whose gap is a
    /// constant times the difference of `pair`** ([`super::replay`]): the
    /// slot reading one reads the other, the named one where one of the
    /// two is named, else the one declared first; the other way round
    /// where only that passes. The one left goes with its declaration, so
    /// one that carries a tolerance is never left. An edit passes where
    /// one slot alone reads the variable it leaves, the edit doors take
    /// it, and the row, asked again of the document they answer, is
    /// proven.
    fn one_variable(
        &mut self,
        at: Row<'_>,
        whole: &Asking<'_>,
        [a, b]: [VarId; 2],
    ) -> Result<Option<Recourse>, Canceled> {
        let doc = &self.doc;
        let named = |v| doc.var_name(v).is_some();
        // `VarId`s order by their mint ordinal: declaration order.
        let (from, to) = match (named(a), named(b)) {
            (false, true) => (a, b),
            (true, false) => (b, a),
            _ if a < b => (b, a),
            _ => (a, b),
        };
        for (from, to) in [(from, to), (to, from)] {
            // Asked of the whole document: a reader outside the cut keeps
            // the variable too.
            if carries_a_tolerance(doc, from) || whole.slot_reading(from).is_none() {
                continue;
            }
            let (tol, parts) = (self.tol, &self.resolver);
            let mut edited = self.variables.remove(&[from, to]).unwrap_or_else(|| {
                read_for(doc, from, to, tol).map(|doc| Edited::of(doc, parts.clone(), tol))
            });
            let (node, row, _) = at;
            let proven = match &mut edited {
                Some(edited) => {
                    let cells = edited.cells(row, whole, tol);
                    let session = self.session;
                    if edited.first_rung(row, whole, tol) {
                        true
                    } else {
                        edited.replay(session, cells)?;
                        match edited.by_its_cells(session, at, whole, tol) {
                            Some(Ok(_)) => true,
                            Some(Err(left)) if row.site != topo::DecisionSite::CensusAtRest => {
                                let deciding = replay::reads_of(&edited.doc, node, row);
                                edited.replay(session, deciding.into_iter().collect())?;
                                edited.by_its_node(session, at, &left)?
                            }
                            Some(Err(_)) | None => false,
                        }
                    }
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
    fn of(
        doc: ProfileDoc,
        parts: Option<Arc<dyn crate::part::PartResolver>>,
        tol: geom_core::Tol,
    ) -> Self {
        Self {
            parts,
            stated: Stated::of(&doc, tol),
            doc,
            replayed: None,
        }
    }

    /// What its mates state, and those outside its cut.
    fn mates<'e>(&'e self, whole: &'e Asking<'e>) -> Completed<'e> {
        Completed {
            doc: &self.doc,
            stated: &self.stated,
            whole,
        }
    }

    /// Whether the door's first rung proves `row` here.
    fn first_rung(&self, row: &Decided, whole: &Asking<'_>, tol: geom_core::Tol) -> bool {
        let (walked, stated) = (constructions(&self.doc, row, tol), self.mates(whole));
        let traced = super::traced(
            (&self.doc, self.parts.as_deref()),
            &stated,
            row,
            &walked,
            tol,
        );
        super::first_rung(&self.doc, &stated, row, &walked, traced, tol)
    }

    /// What the replay reads `row` by.
    fn read(&self, row: &Decided, whole: &Asking<'_>, tol: geom_core::Tol) -> Reading {
        let (walked, stated) = (constructions(&self.doc, row, tol), self.mates(whole));
        let traced = super::traced(
            (&self.doc, self.parts.as_deref()),
            &stated,
            row,
            &walked,
            tol,
        );
        Reading::of(&self.doc, &stated, row, &walked, traced, tol)
    }

    /// The nodes `row`'s cells are read in, and those that the replay
    /// reads it by.
    fn cells(
        &self,
        row: &Decided,
        whole: &Asking<'_>,
        tol: geom_core::Tol,
    ) -> BTreeSet<RecipeNodeId> {
        replay::cells_read(&self.doc, row, &self.read(row, whole, tol))
            .into_iter()
            .collect()
    }

    /// Whether its replay proves the row off its cells, and what they
    /// leave where it does not; `None` for a row no replay is read for.
    fn by_its_cells(
        &self,
        session: &replay::Session<'_>,
        (node, row, _): Row<'_>,
        whole: &Asking<'_>,
        tol: geom_core::Tol,
    ) -> Option<Result<Rung, replay::FromCells>> {
        let (_, replay) = self.replayed.as_ref()?;
        session.proves_by_its_cells(
            (&self.doc, replay),
            (node, row),
            &self.read(row, whole, tol),
        )
    }

    /// Whether its replay proves the row, which its cells leave with
    /// `cells`, at the node that decided it.
    fn by_its_node(
        &self,
        session: &replay::Session<'_>,
        at: Row<'_>,
        cells: &replay::FromCells,
    ) -> Result<bool, Canceled> {
        match &self.replayed {
            Some((_, replay)) => session.proves((&self.doc, replay), at, cells),
            None => Ok(false),
        }
    }

    /// Replays `readers` and what they read, in the check's own session.
    fn replay(
        &mut self,
        session: &replay::Session<'_>,
        readers: BTreeSet<RecipeNodeId>,
    ) -> Result<(), Canceled> {
        if matches!(&self.replayed, Some((held, _)) if *held == readers) {
            return Ok(());
        }
        let asked: Vec<RecipeNodeId> = readers.iter().copied().collect();
        let held = self.replayed.as_ref().map(|(_, held)| held);
        let replay = session.edited(&self.doc, &asked, held, self.parts.clone())?;
        self.replayed = Some((readers, replay));
        Ok(())
    }
}

/// `from` and every node `next` reaches from it.
pub(super) fn closed(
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
    doc.nodes_mut()
        .retain(|id, node| node.is_space() || nodes.contains(id));
    doc
}

/// Whether a copy at `a` stands at `b`: its origin within the band, and
/// each axis turned by no more, levered over the session's box.
fn stands(
    a: &geom_core::RigidMotion<f64>,
    b: &geom_core::RigidMotion<f64>,
    tol: geom_core::Tol,
) -> bool {
    let Ok(band) = geom_core::Band::linear(tol) else {
        return false;
    };
    let arm = geom_core::tolerance::SESSION_BOX_EXTENT;
    let near = |u: geom_core::UnitVec3<f64>, v: geom_core::UnitVec3<f64>| {
        (u.get() - v.get()).norm() * arm <= band.zero()
    };
    (a.origin() - b.origin()).norm() <= band.zero()
        && near(a.u(), b.u())
        && near(a.v(), b.v())
        && near(a.w(), b.w())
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
    (edited, whole): (&ProfileDoc, &Asking<'_>),
    row: &Decided,
    kind: VarKind,
    tol: geom_core::Tol,
) -> bool {
    let walked: Walked = constructions(edited, row, tol);
    let stated = Completed {
        doc: edited,
        stated: &Stated::of(edited, tol),
        whole,
    };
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

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#[path = "completed_rows.rs"]
mod completed_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::test_support::{body_of, in_world, len};
    use crate::{Dimension, Node, ProgramStep, ProgramTarget, VarName};
    use geom_core::Tol;

    /// A `Length` variable of [`bore_and_shaft`], by its name.
    fn reads(name: &'static str) -> Formula {
        Formula::named(VarName::from_static(name), Dimension::Length)
    }

    /// A ring turned about its sketch's `y` from `lo` to `hi`, its inner
    /// wall's ends at `inner`, stood in the world.
    fn turned(
        doc: ProfileDoc,
        inner: [Formula; 2],
        outer: [Formula; 2],
        (lo, hi): (f64, f64),
    ) -> (ProfileDoc, RecipeNodeId) {
        let tol = Tol::witness();
        let [foot, top] = inner;
        let [out_foot, out_top] = outer;
        let to = |x, y| ProgramStep::LineTo(ProgramTarget::Point([x, len(y)]));
        let (doc, profile) = inserted(
            doc,
            Node::Profile(crate::ProfileProgram {
                loops: vec![
                    crate::LoopProgram::Chain(vec![
                        ProgramStep::Start([foot, len(lo)]),
                        to(out_foot, lo),
                        to(out_top, hi),
                        to(top, hi),
                        ProgramStep::LineTo(ProgramTarget::Start),
                    ])
                    .into(),
                ],
                ids: Vec::new(),
                on: None,
            }),
        );
        let zero = || Formula::zero(Dimension::Length);
        let (doc, revolve) = inserted(
            doc,
            Node::Revolve {
                profile: profile.into(),
                axis: crate::Pose2Def::moved(
                    crate::SketchAxis::Y,
                    [zero(), zero()],
                    Formula::zero(Dimension::Angle),
                )
                .into(),
                angle: Formula::turn_over(1).unwrap(),
            },
        );
        let body = body_of(&doc, revolve);
        in_world(doc, body, &geom_core::RigidMotion::identity(), tol)
    }

    fn inserted(doc: ProfileDoc, node: crate::AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
        let edit = DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        };
        let applied = crate::apply(&doc, &edit, Tol::witness()).expect("inserts");
        (applied.doc, applied.record.minted.expect("mints a node"))
    }

    /// A housing whose bore's two ends are `foot` and `top`, and a shaft
    /// of radius `shaft` in it, unioned: three variables at one half.
    fn bore_and_shaft() -> (ProfileDoc, RecipeNodeId) {
        let mut doc = ProfileDoc::empty_derived("bore_and_shaft", Tol::witness());
        for name in ["foot", "top", "shaft"] {
            let declare = DocEdit::DeclareVar {
                name: VarName::from_static(name),
                def: crate::VarDecl::Free(crate::FreeVar::continuous(Dimension::Length, 0.5)),
            };
            doc = crate::apply(&doc, &declare, Tol::witness()).unwrap().doc;
        }
        let bore = [reads("foot"), reads("top")];
        let (doc, housing) = turned(doc, bore, [len(1.0), len(1.0)], (0.0, 1.0));
        let zero = || Formula::zero(Dimension::Length);
        let (doc, shaft) = turned(
            doc,
            [zero(), zero()],
            [reads("shaft"), reads("shaft")],
            (-2.0, 1.5),
        );
        inserted(
            doc,
            Node::Union {
                members: crate::Bodies::spelled(vec![housing.into(), shaft.into()]),
            },
        )
    }

    /// **An edit on a cut mints no id again**: the mint it is handed holds
    /// every id that the document drew, each at its place. The document
    /// here draws one of each kind.
    #[test]
    fn a_cuts_mint_holds_every_id_the_document_drew() {
        let (doc, _) = bore_and_shaft();
        let (profile, side) = (doc.nodes.iter())
            .find_map(|(&id, node)| match node {
                Node::Profile(program) => Some((id, program.ids[0][1])),
                _ => None,
            })
            .unwrap();
        let section = crate::LoftSection {
            profile: profile.into(),
            station: vec![crate::StationMove::Slide {
                along: crate::Axis3::Z,
                by: len(1.0),
            }],
            id: None,
        };
        let end = crate::LoftStrutEnd::Vertex {
            piece: crate::DrawnPiece {
                step: side,
                role: crate::PieceRole::Leg,
                member: Vec::new(),
            },
        };
        let strut = crate::LoftStrut {
            ends: vec![end.clone(), end],
            id: None,
        };
        let loft = Node::Loft {
            first: profile.into(),
            first_id: None,
            then: vec![section],
            matching: crate::LoftMatch::Struts(vec![strut]),
            v_degree: Formula::count(1),
        };
        let (doc, _) = inserted(doc, loft);
        let import = Node::Import {
            file: crate::ImportFile::new(&b"no file reads it"[..]),
            uncertainty: crate::ImportUncertainty::Declared,
            id: None,
        };
        let (doc, _) = inserted(doc, import);
        let declare = DocEdit::DeclareVar {
            name: VarName::from_static("word"),
            def: crate::VarDecl::text("AB"),
        };
        let doc = crate::apply(&doc, &declare, Tol::witness()).unwrap().doc;
        let drawn = doc.mint.log();
        for kind in crate::mint::Minted::KINDS {
            let kind = kind(crate::MintId::new(0, 0));
            let same = |minted| core::mem::discriminant(minted) == core::mem::discriminant(&kind);
            assert!(drawn.iter().any(same), "the document draws no {kind}");
        }
        assert_eq!(to_edit(&doc, &[]).mint.log(), drawn);
    }

    /// **A re-asked proof answers for the edited document's own Zeros.**
    /// The bore is one cylinder on the Zero `foot − top`, and holds one
    /// of the two as its radius. Read for `shaft`, that one makes the two
    /// radii one symbol while the Zero stays open, so neither single edit
    /// proves the row; both together close it, though it is open still in
    /// the document the check replayed.
    ///
    /// Red if a proof is taken off the verdict's margin alone, or its
    /// Zeros are read in the document before the edit.
    #[test]
    fn a_re_asked_proof_answers_for_the_edited_documents_zeros() {
        let tol = Tol::witness();
        let (doc, union) = bore_and_shaft();
        let stop = crate::Stop::default();
        let ev: Evaluation<f64> = crate::test_support::evaluate(
            &doc,
            None,
            &stop.cancel,
            &stop.options(EvalOptions::default()),
            tol,
        );
        let rows: Vec<crate::coincide::NamedCoincidence> = ev
            .value(union)
            .expect("the union evaluates")
            .coincidences
            .iter()
            .filter(|row| row.site == topo::DecisionSite::CarrierLadder)
            .cloned()
            .collect();
        let [row] = rows.as_slice() else {
            panic!("the bore's one row: {rows:?}")
        };
        let var = |name| doc.var_named(name).unwrap();
        let (foot, top, shaft) = (var("foot"), var("top"), var("shaft"));
        let one = |doc: &ProfileDoc, from| read_for(doc, from, shaft, tol).expect("one slot");
        let edited = [
            ("neither", doc.clone(), false),
            ("the foot", one(&doc, foot), false),
            ("the top", one(&doc, top), false),
            ("both", one(&one(&doc, foot), top), true),
        ];
        let row = Decided::of(row);
        let one_axis = Reading {
            axis: true,
            ..Reading::default()
        };
        let answers = replay::in_session(&doc, core::iter::empty(), tol, &stop, |session| {
            edited.each_ref().map(|(what, edited, _)| {
                let cells = replay::cells_of(edited, &row);
                let replay = session
                    .edited(edited, &cells, None, None)
                    .expect("not canceled");
                let proven =
                    session.proves_by_its_cells((edited, &replay), (union, &row), &one_axis);
                (*what, matches!(proven, Some(Ok(_))))
            })
        });
        assert_eq!(answers, edited.map(|(what, _, proven)| (what, proven)));
    }
}
