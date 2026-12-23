//! **The edit a finding names, checked** (`[intent.checked]`: "a finding
//! names a particular edit only where the document with that edit made
//! would establish what the finding says is missing"). Each candidate is
//! made through the edit door on a copy of the document, whose own rules
//! refuse a mate the placement cannot carry
//! ([`crate::mate::solve::admits`]'s reading, asked by every door that
//! writes a bundle), and what the finding says is missing is read off
//! the document it answers. No candidate is judged from the row's
//! residual: a solve is an ordinary expression, which does not say that
//! it came from two poses.

use super::stated::{self, Stated};
use super::{
    Component, Construction, Map, MateEdit, MatePose, NamedCell, NamedCoincidence, Origin,
    Recourse, Walked, constructions, one_axis, stated_by_the_mates,
};
use crate::doc::ReadSite;
use crate::node::RecipeNodeId;
use crate::program::ProfileProgram;
use crate::{DocEdit, Formula, MateSense, ProfileDoc, VarId, VarKind};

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

/// **The mate that would establish what `row` is missing**: one axis
/// where `left` is the axis, else one plane, for two faces the replay
/// read as poses of that kind (`reads`). The cells of a copy are tried as the
/// one to mate, first the one no axis mate reaches yet (`reached`), then
/// the one placed later, onto the other where it stands. `None` where no
/// copy can carry one, which the edit door decides, or the mate would
/// not establish it ([`establishes`]).
pub(super) fn mate(
    doc: &ProfileDoc,
    row: &NamedCoincidence,
    walked: &[Result<Construction, super::Unwalked>],
    (left, reads): (Option<Component>, [Option<VarKind>; 2]),
    (reached, copies): ([Option<VarId>; 2], [Option<VarId>; 2]),
    tol: geom_core::Tol,
) -> Option<MateEdit> {
    let kind = match left {
        Some(Component::Axis) => VarKind::Axis,
        None if matches!(
            row.relation,
            topo::Relation::SameOriented | topo::Relation::SameOpposite
        ) =>
        {
            VarKind::Plane
        }
        _ => return None,
    };
    // A sphere's centre on an axis states no direction: a mate of the
    // axis its revolve happens to be about would turn it.
    if reads != [Some(kind); 2] {
        return None;
    }
    let ([Ok(a), Ok(b)], [ca, cb]) = (walked, row.cells.as_slice()) else {
        return None;
    };
    let cells = [(ca, a), (cb, b)];
    let [Some(sa), Some(sb)] = cells.map(|(cell, at)| seat(doc, cell, at, tol)) else {
        return None;
    };
    let seats = [sa, sb];
    let order = {
        let place = |i: usize| (reached[i].is_none(), seats[i].placement);
        if place(1) > place(0) { [1, 0] } else { [0, 1] }
    };
    order.into_iter().find_map(|i| {
        let j = 1 - i;
        let placement = seats[i].placement?;
        let source = match doc.node(placement)? {
            crate::Node::Place { source, .. } => doc.through_sources(source.read).read,
            _ => seats[i].body,
        };
        let face = |body: VarId, at: usize| {
            (!family(doc, body)).then(|| MatePose::Face {
                body,
                face: Box::new(seats[at].name.clone()),
            })
        };
        // The axis a revolve outputs, which its bands are about.
        let output = |at: usize| match stated::axis_of(doc, cells[at].1).origin {
            Origin::Pose(read, None) if kind == VarKind::Axis => Some(MatePose::Read(read)),
            _ => None,
        };
        let on = [output(i), face(source, i)];
        let to = [
            reached[j]
                .filter(|_| kind == VarKind::Axis)
                .map(MatePose::Read),
            output(j),
            face(seats[j].body, j),
        ];
        on.iter().flatten().find_map(|on| {
            to.iter().flatten().find_map(|to| {
                let edit = MateEdit {
                    placement,
                    copy: seats[i].body,
                    kind,
                    on: on.clone(),
                    to: to.clone(),
                    // Two axes are one axis in either sense.
                    sense: (kind == VarKind::Plane).then_some(match row.relation {
                        topo::Relation::SameOpposite => MateSense::Opposed,
                        _ => MateSense::Same,
                    }),
                    reader: matches!(to, MatePose::Read(_))
                        .then_some(copies[j])
                        .flatten(),
                };
                establishes(doc, row, &edit, tol).then_some(edit)
            })
        })
    })
}

/// **Whether `doc` with `edit` made establishes what `row` is
/// missing**: the edit door takes the mate, and the mates of the
/// document it answers state the row's two planes, or its two axes, one
/// construction. The door asks the bundle rule, so a copy with a freedom
/// for the mate gives up the values that set it, and a copy whose other
/// mates fix any of it refuses.
fn establishes(
    doc: &ProfileDoc,
    row: &NamedCoincidence,
    edit: &MateEdit,
    tol: geom_core::Tol,
) -> bool {
    let sense = edit.sense.unwrap_or(MateSense::Same);
    let add = DocEdit::AddConstraint {
        placement: edit.placement,
        mate: Box::new(edit.mating(sense).oriented(crate::Orientation::IDENTITY)),
        fresh: Vec::new(),
    };
    let Ok(edited) = crate::apply(doc, &add, tol) else {
        return false;
    };
    let edited = &edited.doc;
    let walked: Walked = constructions(edited, row, tol);
    let stated = Stated::of(edited, tol);
    match (edit.kind, walked.as_slice()) {
        (VarKind::Axis, [Ok(a), Ok(b)]) => one_axis(edited, &stated, a, b),
        _ => stated_by_the_mates(edited, &stated, row, &walked, tol),
    }
}

/// **The variable edit that would establish a row whose gap is a
/// constant times the difference of `pair`** ([`super::replay`]): the
/// slot reading one reads the other, the named one where one of the two
/// is named, else the one declared first; the other way round where only
/// that passes. An edit passes where one slot alone reads the variable
/// it leaves, so that with the edit made nothing of it is left in the
/// gap, which is then zero as a polynomial, and the edit doors take it.
pub(super) fn one_variable(
    doc: &ProfileDoc,
    [a, b]: [VarId; 2],
    tol: geom_core::Tol,
) -> Option<Recourse> {
    let named = |v| doc.var_name(v).is_some();
    // `VarId`s order by their mint ordinal: declaration order.
    let (from, to) = match (named(a), named(b)) {
        (false, true) => (a, b),
        (true, false) => (b, a),
        _ if a < b => (b, a),
        _ => (a, b),
    };
    [(from, to), (to, from)]
        .into_iter()
        .find(|&(from, to)| reads_in_place(doc, from, to, tol))
        .map(|(from, to)| Recourse::OneVariable {
            from,
            to,
            to_named: named(to),
        })
}

/// Whether one slot alone reads `from`, and the edit doors take that
/// slot reading `to` in its place, named first where it has no name
/// (VR2: a second slot reads a variable only once it is named).
fn reads_in_place(doc: &ProfileDoc, from: VarId, to: VarId, tol: geom_core::Tol) -> bool {
    let mut sites = doc.read_sites().filter(|site| site.read() == from);
    let (
        Some(ReadSite::Node {
            node, seat: None, ..
        }),
        None,
    ) = (sites.next(), sites.next())
    else {
        return false;
    };
    let slot = doc.node(node).and_then(|held| {
        held.slots()
            .into_iter()
            .find(|&slot| doc.slot(node, slot) == Some(from))
    });
    let dimension = doc.var(to).and_then(|held| held.kind().dimension());
    let (Some(slot), Some(dimension)) = (slot, dimension) else {
        return false;
    };
    let named = match doc.var_name(to) {
        Some(_) => None,
        None => match named_afresh(doc, to, tol) {
            Some(named) => Some(named),
            None => return false,
        },
    };
    let read = DocEdit::<ProfileProgram>::SetParam {
        node,
        slot,
        value: Formula::var(to, dimension).into(),
        fresh: Vec::new(),
    };
    crate::apply(named.as_ref().unwrap_or(doc), &read, tol).is_ok()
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
