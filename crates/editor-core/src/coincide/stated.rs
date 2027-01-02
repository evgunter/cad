//! **What the document's mates state** (`[coincidence.structural]`: "a
//! mate is that rung's statement", and "being one construction is the
//! equivalence the document's constructions and mates generate").
//!
//! A pose's construction ([`Key`]) is the construction of what it is
//! read off, by its kind: a face's plane is that face's construction
//! ([`super::construction`]); a carrier's axis is the axis of its
//! cell, except that a band a revolve mints and a wall a screw sweeps are
//! about that node's own `axis` output, which is that rung's "projection of
//! one construction" ([`axis_of`]; the caps are not); such an
//! `axis` output is itself; a flag's plane and a pivot's axis and point
//! are those of the cell each is read off ([`pose_at`]); any other pose is
//! the pose, through the role it is read through. Each mate of a pinning
//! bundle equates its two sides' keys, and those of each role the two
//! poses offer, each read in every copy that holds it where the mate reads
//! it ([`crate::mate::reads_in`]), with the sense its flips state
//! ([`crate::mate::poses_equated`]); [`Stated`] closes those statements
//! transitively. Rung one and the replay read this one class function.

use super::{Construction, Map, Origin, construction};
use crate::names::RoleSeg;
use crate::node::{Node, RecipeNodeId};

/// **A pose's construction, of one kind**: two keys of one kind in one
/// class ([`Mates::sense`]) are one pose read twice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Key {
    /// The pose kind.
    kind: crate::VarKind,
    /// What it is read off.
    at: Construction,
}

impl Key {
    /// The plane of a face whose construction is `at`.
    pub(crate) fn plane(at: &Construction) -> Self {
        Self {
            kind: crate::VarKind::Plane,
            at: at.clone(),
        }
    }

    /// The axis of a cell whose construction is `at` ([`axis_of`]).
    pub(crate) fn axis<P: crate::program::ProfilePayload>(
        doc: &crate::doc::Doc<P>,
        at: &Construction,
    ) -> Self {
        Self {
            kind: crate::VarKind::Axis,
            at: axis_of(doc, at),
        }
    }

    /// `kind`, read off `at`.
    pub(super) fn of(kind: crate::VarKind, at: Construction) -> Self {
        Self { kind, at }
    }

    /// The pose this is a role of, with the role: a frame's `z`, say, is
    /// one with another's where the two frames are.
    fn framed(&self) -> Option<(crate::pose::PoseRole, Self)> {
        let Origin::Pose(read, Some(role)) = &self.at.origin else {
            return None;
        };
        let of = Self {
            kind: role.of(),
            at: Construction {
                origin: Origin::Pose(*read, None),
                maps: self.at.maps.clone(),
            },
        };
        Some((*role, of))
    }
}

/// **What one mate states of two poses**: that they are one, or
/// opposite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Statement {
    /// The placement that holds the mate.
    maker: RecipeNodeId,
    /// What the two are: one kind, since poses of two are never one.
    kind: crate::VarKind,
    poses: [Construction; 2],
    opposite: bool,
    /// For each pose read in a copy only since its bundle is the identity
    /// ([`crate::mate::reads_in`]), that copy: moved, it holds the pose no
    /// more.
    stood: [Option<RecipeNodeId>; 2],
}

impl Statement {
    /// The two poses, as what they are read off.
    fn keys(&self) -> [Key; 2] {
        self.poses.clone().map(|at| Key::of(self.kind, at))
    }
}

/// **The equivalence the mates generate** over pose constructions:
/// each key's parent and its sense against that parent (`true` where
/// the two are opposite), the root its own parent.
#[derive(Clone, Debug, Default)]
pub(crate) struct Stated {
    /// Every key a mate side reaches.
    keys: Vec<Key>,
    /// Each key's parent, and whether it is opposite that parent.
    parent: Vec<(usize, bool)>,
    /// What each mate states.
    statements: Vec<Statement>,
}

/// **What is asked of the mates**: a document's own statements
/// ([`Stated`]), or the whole document's, each question recorded
/// ([`super::whole::Asking`]).
pub(crate) trait Mates {
    /// **Whether `a` and `b` are one pose read twice**, and their sense
    /// (`Some(true)` where opposite): one key, or two in one class, or
    /// two reads through one role of two frames (or planes, or axes) in
    /// one class with no flip between them. `None` where the mates
    /// state no such thing.
    fn sense(&self, a: &Key, b: &Key) -> Option<bool>;

    /// **Every key in `key`'s class**, with its sense against `key`:
    /// `key` alone where no mate reaches it.
    fn class(&self, key: &Key) -> Vec<(Construction, bool)>;

    /// **The pose `key`'s class reaches**: a pose variable read plainly
    /// where it stands (a revolve's `axis` output, say) in it, else one
    /// read in a copy. `None` where no mate reaches the key, or its
    /// class holds no pose: the key is read off its cell alone.
    fn reached(&self, key: &Key) -> Option<crate::VarId>;
}

/// **How a flag or a pivot is written**: which definition, and each cell
/// it reads by the body and the name it is selected by. Two written alike
/// are one pose. Names and not constructions are compared: a split's two
/// halves hold their section edges by one construction, and the faces of
/// the two lie on its two sides.
type Spelled = (
    core::mem::Discriminant<crate::pose::PoseDef>,
    Vec<(crate::VarId, Vec<crate::names::StableName>)>,
);

/// A flag or a pivot a mate reads, as it is written.
#[derive(Clone, Debug)]
struct Written {
    /// The placement that holds the mate.
    maker: RecipeNodeId,
    spelled: Spelled,
    /// Its construction in the copy the mate reads it in.
    at: Construction,
}

/// How the flag or pivot `pose` is written, where it reads cells alone;
/// `None` for one that reads poses, and for a pose of any other kind.
fn spelled<P>(doc: &crate::doc::Doc<P>, pose: crate::VarId) -> Option<Spelled> {
    use crate::pose::PoseDef;
    let def = doc.var(pose)?.def().pose()?;
    let cells: Vec<crate::VarId> = match def {
        PoseDef::Flag { face, edge } => vec![*face, *edge],
        PoseDef::Pivot { of } => vec![*of],
        PoseDef::PivotAt { face, vertex } => vec![*face, *vertex],
        PoseDef::Plane { .. }
        | PoseDef::Axis { .. }
        | PoseDef::Point { .. }
        | PoseDef::Cut { .. }
        | PoseDef::Slide { .. }
        | PoseDef::Spin { .. }
        | PoseDef::Through { .. }
        | PoseDef::Flip { .. }
        | PoseDef::FaceChart { .. }
        | PoseDef::Carried { .. } => return None,
    };
    let cells = (cells.into_iter()).map(|cell| {
        let select = doc.selection(cell).filter(|s| !s.body.is_indexed())?;
        Some((select.body.read, select.names.clone()))
    });
    Some((core::mem::discriminant(def), cells.collect::<Option<_>>()?))
}

impl Stated {
    /// **What `doc`'s mates state**: every mate of a bundle the doors
    /// admit ([`crate::mate::solve::admits`]) equates each copy of its
    /// `on` side with each of its `to` side. A bundle they refuse
    /// (overconstrained, unpinned, or a mate refused on its own, as a
    /// load or a rebind can leave one) places no copy, so states
    /// nothing.
    ///
    /// # Panics
    ///
    /// Where two admitted statements equate one pose with itself and
    /// with its opposite ([`Self::union`]).
    pub(crate) fn of<P: crate::program::ProfilePayload>(
        doc: &crate::doc::Doc<P>,
        tol: geom_core::Tol,
    ) -> Self {
        let mut stated = Self::default();
        let mut written = Vec::new();
        for placement in doc.placements() {
            let Some(bundle) = doc.node(placement).and_then(crate::mate::solve::bundle_of) else {
                continue;
            };
            if !crate::mate::solve::admits(doc, placement, bundle) {
                continue;
            }
            for mate in bundle.iter().filter_map(crate::mate::Constraint::mate) {
                stated.mated(doc, placement, mate, &mut written, tol);
            }
        }
        stated
    }

    /// **What one mate of `placement` states**: that its two poses are
    /// one; that each pose the two determine alike is one, which is a role
    /// of both ([`Self::roles`]); and that each of the two is one with a pose
    /// written alike that an earlier mate reads ([`Self::alike`], `written`
    /// the poses met so far).
    fn mated<P: crate::program::ProfilePayload>(
        &mut self,
        doc: &crate::doc::Doc<P>,
        placement: RecipeNodeId,
        mate: &crate::mate::Mate,
        written: &mut Vec<Written>,
        tol: geom_core::Tol,
    ) {
        let Some(kind) = crate::mate::side_kind(doc, mate.on) else {
            return;
        };
        let (on, to, flipped) = crate::mate::poses_equated(doc, mate);
        let held = sides(doc, placement, [on, to], tol);
        self.equate(placement, kind, &held, flipped);
        if on.role.is_none() && to.role.is_none() {
            self.roles(doc, (placement, kind), [on.read, to.read], flipped, tol);
        }
        for held in held.iter().flatten() {
            self.alike(doc, placement, held, written);
        }
    }

    /// States each pose of `kind` on one side one with each on the other.
    fn equate(
        &mut self,
        maker: RecipeNodeId,
        kind: crate::VarKind,
        [on, to]: &[Vec<Held>; 2],
        opposite: bool,
    ) {
        for a in on {
            for b in to {
                self.state(Statement {
                    maker,
                    kind,
                    poses: [a, b].map(|held| held.at.clone()),
                    opposite: opposite ^ a.turned ^ b.turned,
                    stood: [a.stood, b.stood],
                });
            }
        }
    }

    /// **The roles of two poses of `kind` that a mate of `maker` equates**,
    /// opposite where `flipped`: a flag's plane, a pivot's axis and point. A
    /// role that neither side reads off anything but the pose is left to the
    /// two poses' own class ([`Key::framed`]).
    fn roles<P: crate::program::ProfilePayload>(
        &mut self,
        doc: &crate::doc::Doc<P>,
        (maker, kind): (RecipeNodeId, crate::VarKind),
        poses: [crate::VarId; 2],
        flipped: bool,
        tol: geom_core::Tol,
    ) {
        use crate::pose::{PoseRole, RoleRead};
        for role in (PoseRole::ALL.into_iter()).filter(|role| role.of() == kind) {
            let reads = poses.map(|read| RoleRead {
                read,
                role: Some(role),
            });
            let held = sides(doc, maker, reads, tol);
            let own = held.iter().zip(reads).all(|(held, read)| {
                let own = Origin::Pose(read.read, read.role);
                held.iter().all(|held| held.at.origin == own)
            });
            if own {
                continue;
            }
            // A point has no sense, so no statement gives it one.
            let over = flipped && role.flip_reverses().unwrap_or(false);
            self.equate(maker, role.kind(), &held, over);
        }
    }

    /// **A flag or a pivot written as an earlier one is, in the same copy,
    /// is that one**: each reads the same cells by the same definition. What
    /// is held says which pose it is, so one that a mate reads through a
    /// role, whose construction is a cell's or that role's, is none.
    fn alike<P>(
        &mut self,
        doc: &crate::doc::Doc<P>,
        maker: RecipeNodeId,
        held: &Held,
        written: &mut Vec<Written>,
    ) {
        let Origin::Pose(pose, None) = held.at.origin else {
            return;
        };
        let (Some(var), Some(spelled)) = (doc.var(pose), spelled(doc, pose)) else {
            return;
        };
        let before = (written.iter())
            .find(|w| w.spelled == spelled && w.at.maps == held.at.maps)
            .cloned();
        match before {
            // One that the edited document may hold without the other is
            // stated by each ([`Completed::stands`]).
            Some(before) if before.at != held.at => {
                for maker in [before.maker, maker] {
                    self.state(Statement {
                        maker,
                        kind: var.kind(),
                        poses: [before.at.clone(), held.at.clone()],
                        opposite: false,
                        stood: [None; 2],
                    });
                }
            }
            Some(_) => {}
            None => written.push(Written {
                maker,
                spelled,
                at: held.at.clone(),
            }),
        }
    }

    /// Takes `statement` in.
    fn state(&mut self, statement: Statement) {
        self.union(&statement);
        self.statements.push(statement);
    }

    /// **Every statement that makes `key`'s class** what it is: none where
    /// no mate reaches it.
    pub(crate) fn stating(&self, key: &Key) -> Vec<Statement> {
        let Some((root, _)) = self.find(key) else {
            return Vec::new();
        };
        let of = |statement: &&Statement| {
            let [first, _] = statement.keys();
            let held = self.find(&first);
            held.is_some_and(|(at, _)| at == root)
        };
        self.statements.iter().filter(of).cloned().collect()
    }

    /// The index of `key`, where a mate reaches it.
    fn index(&self, key: &Key) -> Option<usize> {
        self.keys.iter().position(|k| k == key)
    }

    /// `key`'s root and its sense against it.
    fn find(&self, key: &Key) -> Option<(usize, bool)> {
        self.index(key).map(|i| self.root(i))
    }

    /// The root of key `i` and its sense against it.
    fn root(&self, mut i: usize) -> (usize, bool) {
        let mut parity = false;
        loop {
            let (up, opposite) = self.parent[i];
            if up == i {
                return (i, parity);
            }
            parity ^= opposite;
            i = up;
        }
    }

    /// The index of `key`, added as its own class where it is new.
    fn insert(&mut self, key: Key) -> usize {
        self.index(&key).unwrap_or_else(|| {
            self.keys.push(key);
            self.parent.push((self.keys.len() - 1, false));
            self.keys.len() - 1
        })
    }

    /// Joins the classes of `statement`'s two poses.
    ///
    /// # Panics
    ///
    /// Where the classes already hold the two one pose of the other sense.
    /// No document's statements do, since some arrangement of its copies
    /// makes every one of them true at once, and in it a pose is not its own
    /// opposite. Place the copies in the order they read each other. A
    /// bundle the doors admit holds one mate, or a point's and a direction's
    /// ([`crate::mate::SubgroupFamily::transverse`]: no other two repeat no
    /// equation), and nothing places its copy before it, so the copy can be
    /// laid with each `on` pose on its `to` pose, in whichever sense. The
    /// copies that one `to` pose is read in all stand where it does
    /// ([`crate::mate::reads_in`]). There:
    ///
    /// - the mate's own statement is true, since the copy was so laid;
    /// - so is that of each role, which the two poses determine, in the sense
    ///   that the pose turned over gives it ([`Self::roles`]);
    /// - so is that of two poses written alike, which are one reading of one
    ///   body ([`Self::alike`]);
    /// - and a statement joins poses of one kind alone. A kind either has a
    ///   sense, in which a pose and its opposite differ, or is a point, which
    ///   no statement calls opposite.
    ///
    /// A key names a plane without its sense: a split's two section faces are
    /// read off its tool's one plane and face opposite ways, so in a copy that
    /// holds both halves one key is read off two opposite faces. The
    /// arrangement stands, since it lays poses on keys, each key read one
    /// way, and nothing here asks which way the cell faces. What such a
    /// statement may get wrong is the sense between two faces that are one
    /// plane, as it says. The first rung holds that sense to the one the row
    /// decided ([`super::stated_by_the_mates`]), so at worst a true pair is
    /// left a finding.
    ///
    /// The mates that complete a cut are those of the document it was cut
    /// from, with the edit made ([`Completed`]), so they are one document's.
    fn union(&mut self, statement: &Statement) {
        let [ia, ib] = statement.keys().map(|key| self.insert(key));
        let ((ra, pa), (rb, pb)) = (self.root(ia), self.root(ib));
        if ra != rb {
            self.parent[rb] = (ra, pa ^ pb ^ statement.opposite);
        } else if pa ^ pb != statement.opposite {
            unreachable!(
                "the mates state {:?} and {:?} one pose in both senses, though some arrangement \
                 of the copies makes every statement true",
                self.keys[ia], self.keys[ib]
            );
        }
    }
}

impl Mates for Stated {
    fn sense(&self, a: &Key, b: &Key) -> Option<bool> {
        if a == b {
            return Some(false);
        }
        if let (Some((ra, pa)), Some((rb, pb))) = (self.find(a), self.find(b))
            && ra == rb
        {
            return Some(pa != pb);
        }
        // A role read of two poses one class equates, unflipped.
        match (a.framed(), b.framed()) {
            (Some((ra, ba)), Some((rb, bb))) if ra == rb && a.kind == b.kind => {
                (self.sense(&ba, &bb) == Some(false)).then_some(false)
            }
            _ => None,
        }
    }

    fn class(&self, key: &Key) -> Vec<(Construction, bool)> {
        let Some((root, parity)) = self.find(key) else {
            return vec![(key.at.clone(), false)];
        };
        (0..self.keys.len())
            .filter_map(|i| {
                let (r, p) = self.root(i);
                (r == root).then(|| (self.keys[i].at.clone(), p != parity))
            })
            .collect()
    }

    fn reached(&self, key: &Key) -> Option<crate::VarId> {
        self.find(key)?;
        let poses: Vec<(crate::VarId, bool)> = self
            .class(key)
            .into_iter()
            .filter_map(|(at, _)| match at.origin {
                Origin::Pose(read, None) => Some((read, at.maps.is_empty())),
                _ => None,
            })
            .collect();
        poses
            .iter()
            .find(|(_, here)| *here)
            .or(poses.first())
            .map(|(read, _)| *read)
    }
}

/// **The axis of the cell whose construction is `cell`**: a band a
/// revolve of this document mints, and a wall a screw of it sweeps, is
/// about that node's `axis` output, read through the cell's maps (the
/// minter's own statement, beside [`super::lies_on`]'s "a rim lies on its
/// cap"). `coincidence_door`'s pin checks it for every corpus revolve
/// against the symbolic evaluation. A screw's wall is a fit, whose axis no
/// symbol states, so `a_document_sweeps_along_a_screw` checks it on built
/// bodies, at their values. Any other cell's axis is its own. A part's entity is named
/// in the part's ids, which this document does not hold, so a band
/// the walk stopped at an instance for is its own wall's, piece by
/// piece: [`carrier`] cannot read the part's loop, so it does not
/// merge that wall's pieces into one carrier.
pub(crate) fn axis_of<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    cell: &Construction,
) -> Construction {
    let cell = carrier(doc, cell);
    let Origin::Minted(name) = &cell.origin else {
        return cell;
    };
    let about = match name.path.as_slice() {
        [RoleSeg::Band(_)] => true,
        // An extrude names its walls alike, and defines no axis.
        [RoleSeg::Lateral(_)] => name.kind == crate::names::EntityKind::Face,
        _ => false,
    };
    if !about || in_a_part(doc, &cell) {
        return cell;
    }
    match axis_output(doc, name.node) {
        Some(axis) => Construction {
            origin: Origin::Pose(axis, None),
            maps: cell.maps,
        },
        None => cell,
    }
}

/// **The carrier a swept face is on, named once**: the faces an extrude
/// or a revolve of `doc` sweeps over the pieces of one circle-form loop (`circle`,
/// `circle_split`: every piece an arc of one carrier), named by the
/// loop's first piece. A `rectangle`'s pieces are four lines, so each
/// is its own, and so is a piece whose loop this document cannot read
/// (a part's). Any other cell is its own.
pub(crate) fn carrier<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    cell: &Construction,
) -> Construction {
    use crate::names::ProfileEdgeRef;
    use profile::PieceRole;
    let Origin::Minted(name) = &cell.origin else {
        return cell.clone();
    };
    let one_carrier = |step: &crate::StepId| {
        !in_a_part(doc, cell)
            && P::evaluable(doc).is_some_and(|doc| on_one_carrier(doc, name.node, step))
    };
    // A circle form's piece is its loop's first.
    let first = |run: &crate::names::PieceRun| {
        crate::names::PieceRun::new(
            run.pieces()
                .iter()
                .map(|piece| match piece {
                    ProfileEdgeRef::Piece {
                        step,
                        role: PieceRole::Piece(_),
                        member,
                    } if one_carrier(step) => ProfileEdgeRef::Piece {
                        step: *step,
                        role: PieceRole::Piece(0),
                        member: member.clone(),
                    },
                    other => other.clone(),
                })
                .collect(),
        )
        .unwrap_or_else(|| run.clone())
    };
    let path = match name.path.as_slice() {
        [RoleSeg::Band(run)] => vec![RoleSeg::Band(first(run))],
        [RoleSeg::Lateral(run)] => vec![RoleSeg::Lateral(first(run))],
        _ => return cell.clone(),
    };
    Construction {
        origin: Origin::Minted(crate::names::StableName {
            path,
            ..name.clone()
        }),
        maps: cell.maps.clone(),
    }
}

/// **Whether `step` of the profile `sweep` sweeps is a circle form**,
/// whose pieces are arcs of one carrier: the loops
/// [`crate::LoopEntry::carrier_radius`] answers one radius for.
fn on_one_carrier(doc: &crate::ProfileDoc, sweep: RecipeNodeId, step: &crate::StepId) -> bool {
    let (Some(Node::Extrude { profile, .. }) | Some(Node::Revolve { profile, .. })) =
        doc.node(sweep)
    else {
        return false;
    };
    let Some(Node::Profile(program)) = doc.operation_of(*profile).and_then(|p| doc.node(p)) else {
        return false;
    };
    program
        .ids
        .iter()
        .zip(&program.loops)
        .any(|(ids, loop_)| ids.contains(step) && loop_.carrier_radius().is_some())
}

/// **Whether the walk to `cell` stopped at a part's instance**, so its
/// name is in the part's ids, which this document does not hold.
pub(crate) fn in_a_part<P>(doc: &crate::doc::Doc<P>, cell: &Construction) -> bool {
    part_of(doc, cell).is_some()
}

/// **The part whose instance the walk to `cell` stopped at**, `None` where
/// it ended in this document.
pub(super) fn part_of<P>(
    doc: &crate::doc::Doc<P>,
    cell: &Construction,
) -> Option<crate::ident::DocRef> {
    let Some(Map::World(at)) = cell.maps.last() else {
        return None;
    };
    match doc.node(*at) {
        Some(Node::InstantiatePart { doc_ref, .. }) => Some(*doc_ref),
        _ => None,
    }
}

/// **The `axis` output of the node `node`**: a revolve's or a screw's.
fn axis_output<P>(doc: &crate::doc::Doc<P>, node: RecipeNodeId) -> Option<crate::VarId> {
    doc.output(node, doc.node(node)?.axis_port()?)
}

/// **A pose where it is read**.
pub(super) struct PoseAt {
    /// Its construction.
    at: Construction,
    /// Whether it is turned over against that construction.
    turned: bool,
    /// The body it is read off, `None` for one read off no body.
    pub(super) body: Option<crate::VarId>,
}

/// **A pose read where it stands, and the body it is read off**: a
/// face's plane or a carrier's centre is its cell's construction, a
/// carrier's axis its cell's axis ([`axis_of`]), read off the
/// selection's body; a revolve's or a screw's `axis` output is itself, read
/// off that node's body; a flag or a pivot is itself, read off its first cell's
/// body. A role of one is what the definition read it off: a flag's plane
/// its face's, or the plane it cuts, and its line the axis that a direction
/// was taken with; a pivot's axis and point its cell's.
/// Any other pose is itself through its role, read off no body, or off the
/// body what it cuts is where it is a cut. `None` where the selection is not
/// one entity or the walk stops.
pub(super) fn pose_at<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    read: crate::pose::RoleRead<crate::VarId>,
    tol: geom_core::Tol,
) -> Option<PoseAt> {
    use crate::pose::{PoseDef, PoseRole};
    let own = |body| PoseAt {
        at: Construction {
            origin: Origin::Pose(read.read, read.role),
            maps: Vec::new(),
        },
        turned: false,
        body,
    };
    // A member read's construction is its member's, which the walk
    // from the family does not reach by the member's own name.
    let select = |of: crate::VarId| doc.selection(of).filter(|select| !select.body.is_indexed());
    let entity = |of: crate::VarId| {
        let select = select(of)?;
        let [name] = select.names.as_slice() else {
            return None;
        };
        Some(PoseAt {
            at: construction(doc, select.body.read, name, tol).ok()?,
            turned: false,
            body: Some(select.body.read),
        })
    };
    let axis = |of| {
        entity(of).map(|cell| PoseAt {
            at: axis_of(doc, &cell.at),
            ..cell
        })
    };
    let body = |of| select(of).map(|select| select.body.read);
    let def = match doc.var(read.read).map(crate::Var::def)? {
        crate::var::VarDef::Pose(def) => def,
        crate::var::VarDef::Output { node, .. }
            if read.role.is_none() && axis_output(doc, *node) == Some(read.read) =>
        {
            return Some(own(doc.output(*node, 0)));
        }
        _ => return Some(own(None)),
    };
    // Each kind of definition is listed, so that a new one is read here as
    // someone decides and not as the last arm falls.
    match (def, read.role) {
        (PoseDef::Plane { face }, None) | (PoseDef::Flag { face, .. }, Some(PoseRole::Plane)) => {
            entity(*face)
        }
        // A flag's plane is the plane it cuts, or its line the axis taken
        // with a direction; a cut is itself through each other role it has.
        (PoseDef::Cut { pose, .. }, role) => {
            let held = match crate::mate::side_kind(doc, *pose) {
                Some(crate::VarKind::Plane) => Some(PoseRole::Plane),
                Some(crate::VarKind::Axis) => Some(PoseRole::Line),
                _ => None,
            };
            let (pose, turned) = crate::mate::unwound(doc, *pose);
            let cut = pose_at(doc, pose, tol)?;
            if role.is_none() || role != held {
                return Some(own(cut.body));
            }
            Some(PoseAt {
                turned: cut.turned ^ turned,
                ..cut
            })
        }
        (PoseDef::Point { of }, None)
        | (PoseDef::Pivot { of }, Some(PoseRole::Point))
        | (PoseDef::PivotAt { vertex: of, .. }, Some(PoseRole::Point)) => entity(*of),
        (PoseDef::Axis { of }, None) | (PoseDef::Pivot { of }, Some(PoseRole::Axis)) => axis(*of),
        (
            PoseDef::Flag { face: of, .. }
            | PoseDef::Pivot { of }
            | PoseDef::PivotAt { face: of, .. },
            _,
        ) => Some(own(body(*of))),
        (
            PoseDef::Plane { .. }
            | PoseDef::Point { .. }
            | PoseDef::Axis { .. }
            | PoseDef::Slide { .. }
            | PoseDef::Spin { .. }
            | PoseDef::Through { .. }
            | PoseDef::Flip { .. }
            | PoseDef::FaceChart { .. }
            | PoseDef::Carried { .. },
            _,
        ) => Some(own(None)),
    }
}

/// **What the mates of an edited document state** ([`Mates`]), where the
/// document is a cut: its own ([`Stated::of`]), completed by what mates
/// outside it state of the same poses, asked of the whole document.
///
/// Such a mate can make two poses of the cut one: its `to` side is read
/// in every copy of its body that the identity bundle stands
/// ([`crate::mate::reads_in`]), and the cut may hold two. The edit writes
/// none of those mates, so each states what it stated, but of a copy that
/// the edit moved off the identity.
pub(super) struct Completed<'e> {
    pub(super) doc: &'e crate::ProfileDoc,
    pub(super) stated: &'e Stated,
    pub(super) whole: &'e super::whole::Asking<'e>,
}

impl Completed<'_> {
    /// Its own statements, with every other that says something of
    /// `keys`.
    fn of(&self, keys: &[&Key]) -> Stated {
        let mut all = self.stated.clone();
        let framed = keys.iter().filter_map(|key| Some(key.framed()?.1));
        let mut next: Vec<Key> = framed.collect();
        next.extend(keys.iter().copied().cloned());
        let (mut met, mut said) = (Vec::new(), Vec::new());
        while let Some(key) = next.pop() {
            if met.contains(&key) {
                continue;
            }
            if !said.contains(&key) {
                for statement in self.whole.stating(&key) {
                    said.extend(statement.keys());
                    if self.stands(&statement) {
                        all.state(statement);
                    }
                }
            }
            let class = all.class(&key).into_iter();
            next.extend(class.map(|(at, _)| Key { kind: key.kind, at }));
            met.push(key);
        }
        all
    }

    /// Whether `statement`, the whole document's, is one that the edited
    /// document makes and [`Self::stated`] lacks: its mate is outside the
    /// cut, and each copy it is read in for standing by the identity does
    /// so still.
    ///
    /// The bundle that holds the mate is admitted still
    /// ([`crate::mate::solve::admits`]). That is read off the bundle and
    /// the definitions its sides read, and an edit tried writes a mate on
    /// another placement or the variable of one slot, which is neither.
    fn stands(&self, statement: &Statement) -> bool {
        let moved = |copy: RecipeNodeId| {
            let bundle = self.doc.node(copy).and_then(crate::mate::solve::bundle_of);
            bundle.is_some_and(|bundle| !crate::mate::solve::identity_bundle(self.doc, bundle))
        };
        self.doc.node(statement.maker).is_none()
            && !statement.stood.iter().copied().flatten().any(moved)
    }
}

impl Mates for Completed<'_> {
    fn sense(&self, a: &Key, b: &Key) -> Option<bool> {
        // What is stated already no statement more takes back.
        (self.stated.sense(a, b)).or_else(|| self.of(&[a, b]).sense(a, b))
    }

    fn class(&self, key: &Key) -> Vec<(Construction, bool)> {
        self.of(&[key]).class(key)
    }

    fn reached(&self, key: &Key) -> Option<crate::VarId> {
        self.of(&[key]).reached(key)
    }
}

/// **A mate side's pose in one copy that holds it** ([`side`]).
struct Held {
    /// Its construction there.
    at: Construction,
    /// Whether it is turned over against that construction.
    turned: bool,
    /// The copy that holds it for standing by the identity bundle
    /// ([`Statement::stood`]).
    stood: Option<RecipeNodeId>,
}

/// **What a mate of `placement` holds of each of its sides**, `on`'s read
/// first ([`side`]).
fn sides<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    placement: RecipeNodeId,
    [on, to]: [crate::pose::RoleRead<crate::VarId>; 2],
    tol: geom_core::Tol,
) -> [Vec<Held>; 2] {
    use crate::mate::MateSide;
    [(MateSide::On, on), (MateSide::To, to)].map(|(at, read)| side(doc, placement, at, read, tol))
}

/// **The constructions of the copies a mate side is read in**: the
/// side's pose where it stands ([`pose_at`]), in each copy of its body
/// that holds it where a mate of `placement` reads it
/// ([`crate::mate::reads_in`], the rule the door reads the mate by):
/// the body itself where it is that copy's output, else under the
/// `Place` that copies it. A body no placement outputs stands where it
/// was built, which is where its `to` side reads it too; a pose read
/// off no body is read in `placement`'s copy on its `on` side and where
/// it stands on its `to` side. Empty where the walk stops. A pose of no
/// cell's construction is under the copy it is read off, so its first map
/// is the copy that holds it, as a cell's is.
fn side<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    placement: RecipeNodeId,
    side: crate::mate::MateSide,
    read: crate::pose::RoleRead<crate::VarId>,
    tol: geom_core::Tol,
) -> Vec<Held> {
    use crate::mate::MateSide;
    let Some(PoseAt { at, turned, body }) = pose_at(doc, read, tol) else {
        return Vec::new();
    };
    let held = |at, stood| Held { at, turned, stood };
    let copied = |p: RecipeNodeId| Construction {
        origin: at.origin.clone(),
        maps: core::iter::once(Map::World(p))
            .chain(at.maps.iter().cloned())
            .collect(),
    };
    let Some(body) = body else {
        // A datum's own side is its frame where the frame stands: a datum
        // copies nothing, so no copy carries it.
        let own = crate::mate::solve::datum_frame(doc, placement).is_some();
        let at = match side {
            MateSide::On if !own => copied(placement),
            MateSide::On | MateSide::To => at,
        };
        return vec![held(at, None)];
    };
    let copies = crate::mate::copies_of(doc, body);
    let built = !copies
        .iter()
        .any(|&(_, how)| how == crate::mate::Copying::Own);
    let mut read: Vec<Held> = copies
        .into_iter()
        .filter(|&copy| crate::mate::reads_in(doc, placement, side, body, copy))
        .map(|(p, how)| match how {
            crate::mate::Copying::Own if at.maps.first() != Some(&Map::World(p)) => {
                held(copied(p), None)
            }
            crate::mate::Copying::Own => held(at.clone(), None),
            // Its own copy it moves; any other holds the pose standing.
            crate::mate::Copying::Whole | crate::mate::Copying::Member => {
                held(copied(p), (p != placement).then_some(p))
            }
        })
        .collect();
    if side == MateSide::To && built {
        read.push(held(at, None));
    }
    read
}

/// **The poses the mates of the copy `copy` read in it**, each with its
/// kind and its construction there. None where the bundle states nothing
/// ([`Stated::of`]).
pub(super) fn held_on<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    copy: RecipeNodeId,
    tol: geom_core::Tol,
) -> Vec<(crate::VarKind, Construction)> {
    let bundle = doc.node(copy).and_then(crate::mate::solve::bundle_of);
    let Some(bundle) = bundle.filter(|b| crate::mate::solve::admits(doc, copy, b)) else {
        return Vec::new();
    };
    (bundle.iter().filter_map(crate::mate::Constraint::mate))
        .filter_map(|mate| Some((crate::mate::side_kind(doc, mate.on)?, mate)))
        .flat_map(|(kind, mate)| {
            let (on, _, _) = crate::mate::poses_equated(doc, mate);
            let held = side(doc, copy, crate::mate::MateSide::On, on, tol);
            held.into_iter().map(move |held| (kind, held.at))
        })
        .collect()
}

/// **The axis a frame's `z` is along, by construction**: the axis a
/// [`crate::pose::PoseDef::Through`] frame is read through, kept by a
/// slide (which moves no direction), a flip (which reverses it), and a
/// spin about an axis one class with it (`stated`). Its direction alone:
/// a slide across it moves the line, never the heading. `None` where
/// the frame is read any other way, or a spin turns its `z`.
pub(crate) fn frame_z<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    stated: &dyn Mates,
    frame: crate::VarId,
    tol: geom_core::Tol,
) -> Option<Key> {
    use crate::pose::{PoseDef, PoseRole, RoleRead};
    // An axis read: a frame's `z`, or an axis read where it stands.
    let axis = |read: &RoleRead<crate::VarId>| match read.role {
        Some(PoseRole::Z) => frame_z(doc, stated, read.read, tol),
        Some(_) => None,
        None => (doc.var(read.read).map(crate::Var::kind) == Some(crate::VarKind::Axis))
            .then(|| pose_at(doc, *read, tol))
            .flatten()
            .map(|pose| Key::of(crate::VarKind::Axis, pose.at)),
    };
    let crate::var::VarDef::Pose(def) = doc.var(frame).map(crate::Var::def)? else {
        return None;
    };
    match def {
        PoseDef::Through { axis: z, .. } => axis(z),
        PoseDef::Slide { pose, .. } | PoseDef::Flip { pose } if pose.role.is_none() => {
            frame_z(doc, stated, pose.read, tol)
        }
        PoseDef::Spin { pose, about, .. } if pose.role.is_none() => {
            let z = frame_z(doc, stated, pose.read, tol)?;
            let about = axis(about)?;
            stated.sense(&z, &about).is_some().then_some(z)
        }
        // A slide, a flip or a spin of a pose read through a role, and any
        // frame read another way.
        PoseDef::Slide { .. }
        | PoseDef::Flip { .. }
        | PoseDef::Spin { .. }
        | PoseDef::Plane { .. }
        | PoseDef::Axis { .. }
        | PoseDef::Point { .. }
        | PoseDef::Flag { .. }
        | PoseDef::Cut { .. }
        | PoseDef::Pivot { .. }
        | PoseDef::PivotAt { .. }
        | PoseDef::FaceChart { .. }
        | PoseDef::Carried { .. } => None,
    }
}

/// **The line two planes meet in, by construction** (fork 288's claim
/// rule): where one side is a spin of the other's plane about a line
/// that is itself the line of a cut of that plane or by it, the spun
/// plane holds the line (a spin keeps its axis), and so does the plane (a
/// cut's line lies in each of its planes), so the two meet in it whatever
/// the angle. The read of that line, or `None` where the sides are not of
/// this shape. One plane is one construction ([`pose_at`],
/// [`Key::plane`]), not one variable, so two reads of one face are one
/// plane.
pub(crate) fn meet_by_construction<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    a: crate::pose::RoleRead<crate::VarId>,
    b: crate::pose::RoleRead<crate::VarId>,
    tol: geom_core::Tol,
) -> Option<crate::pose::RoleRead<crate::VarId>> {
    use crate::pose::{PoseDef, PoseRole, RoleRead};
    let def = |read: RoleRead<crate::VarId>| match doc.var(read.read).map(crate::Var::def) {
        Some(crate::var::VarDef::Pose(def)) if read.role.is_none() => Some(def),
        _ => None,
    };
    let plane = |read| pose_at(doc, read, tol).map(|pose| Key::plane(&pose.at));
    [(a, b), (b, a)].into_iter().find_map(|(held, spun)| {
        let PoseDef::Spin { pose, about, .. } = def(spun)? else {
            return None;
        };
        let held = plane(held)?;
        (plane(*pose)? == held).then_some(())?;
        let line = (about.role == Some(PoseRole::Line)).then(|| def(RoleRead::plain(about.read)));
        let PoseDef::Cut { pose: x, by: y } = line?? else {
            return None;
        };
        (plane(*x).as_ref() == Some(&held) || plane(*y).as_ref() == Some(&held)).then_some(*about)
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#[path = "stated_rows.rs"]
mod stated_rows;
