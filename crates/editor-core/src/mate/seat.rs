//! **The seat** (D10 `[placement.values]`): where a copy stands once its
//! mates hold, moved the least way from where it stands now; the
//! orientation a gesture writes there; and the number each freedom
//! reads there. Every gesture that writes a mate reads it here:
//! [`crate::Recording::constrain`], [`crate::Recording::place_mated`],
//! [`crate::nearest_to_face`] (the seat of a profile's `z` at the
//! identity) and the viewer's placement editor.
//!
//! The mate fixing a direction `d` (a plane, an axis or a direction) is
//! the chart's. Its seat is the least motion that makes it hold: the
//! copy's mated direction, where the copy stands, turned by the least
//! turn onto `d`, and its mated point carried onto the target's plane or
//! line by the shortest move. A point mate beside it then carries the
//! copy's mated point onto the target's. The orientation written is
//! [`seated`]'s, the one a pole refusal names; the slides are the ones
//! the mate leaves along the target axes its least turn carries
//! ([`super::slides_left_along`]). With no mate fixing a direction, a
//! point mate moves the copy onto its point and nothing turns it, and
//! with no mate the copy stands where it stands. A frame fixes every
//! freedom and leaves no value.
//!
//! The numbers are read back where the seat stands the copy through the
//! chart that places it ([`super::read_back`]), never a second spelling
//! of it.

use geom_core::linalg::{Affine3, Mat3, Point3, Vec3};
use geom_core::{Band, Tol, UnitVec3};

use crate::node::{ConstraintId, RecipeNodeId};
use crate::pose::PoseValue;
use crate::{DocEdit, EditError, Evaluation, Formula, Node, OperandSlot, ProfileDoc, Recording};

use super::{
    ChainTurn, Charted, Coord, Mate, MateSide, MatedDirection, MatedHold, Orientation, Placed,
    SlideAxes, mated_direction, read_back, slides_left_along, spin_as_chain_turn, turn_onto,
};

/// **The orientation a gesture writes** for a copy standing at the
/// rotation `at` whose mated direction `copy_dir` (its own coordinates)
/// is mated onto `d`: the orientation nearest `at` turned toward `d`
/// ([`Orientation::toward`]). It is the one a refusal at the least
/// turn's pole names for the orientation nearest `at`
/// ([`crate::MateFault::Backwards`]), and it never stands the copy's
/// direction opposite `d`, so it clears that pole by construction.
#[must_use]
pub fn seated(at: &Mat3<f64>, copy_dir: Vec3<f64>, d: Vec3<f64>) -> Orientation {
    Orientation::nearest(at).toward(copy_dir, d)
}

/// **The copy's mated point**, in its own coordinates: on its plane
/// nearest its origin, its line's foot, or its origin for a direction.
fn copy_point(mated: &MatedDirection<f64>) -> Vec3<f64> {
    match mated.hold {
        MatedHold::Plane { copy_offset, .. } => mated.copy_dir.get() * copy_offset,
        MatedHold::Line { copy_foot, .. } => copy_foot - Point3::origin(),
        MatedHold::Free => Vec3::zero(),
    }
}

/// **The point of what the target holds nearest `p`**: the shortest
/// move onto its plane or its line, none for a direction.
fn held_nearest(mated: &MatedDirection<f64>, p: Vec3<f64>) -> Vec3<f64> {
    let dir = mated.dir.get();
    match mated.hold {
        MatedHold::Plane { offset, .. } => p - dir * (dir.dot(p) - offset),
        MatedHold::Line { foot, .. } => {
            let foot = foot - Point3::origin();
            foot + dir * dir.dot(p - foot)
        }
        MatedHold::Free => p,
    }
}

/// `pose`, read in the target space where the copy stands at `at`,
/// carried back into the copy's own coordinates.
fn unplaced(pose: PoseValue<f64>, at: &Affine3<f64>, tol: Tol) -> Option<PoseValue<f64>> {
    let (back, t) = (at.linear.transpose(), at.translation);
    let band = Band::linear(tol).ok()?;
    let unit = |v: Vec3<f64>| UnitVec3::new(back * v, "mate_seat_unplaced", band).ok();
    Some(match pose {
        PoseValue::Plane { normal, offset } => PoseValue::Plane {
            normal: unit(normal.get())?,
            offset: offset - normal.get().dot(t),
        },
        PoseValue::Axis(line) => PoseValue::axis_through(
            Point3::origin() + back * (line.foot() - Point3::origin() - t),
            unit(line.dir().get())?,
        ),
        PoseValue::Direction { dir } => PoseValue::Direction {
            dir: unit(dir.get())?,
        },
        PoseValue::Point { position } => PoseValue::Point {
            position: Point3::origin() + back * (position - Point3::origin() - t),
        },
        PoseValue::Frame(_) => return None,
    })
}

/// One mate's two poses read where the copy stands, `on` in the copy's
/// own coordinates, and whether its `to` reads the opposite sense.
type BoundMate = (PoseValue<f64>, PoseValue<f64>, bool);

/// **Where a copy stands seated on its mates** ([`seat`]): its relative
/// pose, the orientation the gesture writes for the mate fixing a
/// direction, the slides that mate leaves, and the chart's two poses its
/// numbers are read through.
#[derive(Debug, Clone)]
pub struct Seat {
    /// The copy's relative pose, seated.
    at: Affine3<f64>,
    /// The orientation the gesture writes for the chart's mate
    /// ([`seated`]).
    pub orient: Option<Orientation>,
    /// The slides the chart's mate leaves, read off the copy's geometry.
    pub along: Option<SlideAxes>,
    /// The chart's mate: its two poses and its `to`'s sense.
    chart: Option<BoundMate>,
}

impl Seat {
    /// **The number each of `coords` reads where the seat stands the
    /// copy**, under the chart's orientation `orient` (the one the
    /// bundle writes; `None` the seat's own); `None` where the chart does
    /// not read it.
    #[must_use]
    pub fn read<R>(
        &self,
        orient: Option<Orientation>,
        coords: &[Coord<R>],
        tol: Tol,
    ) -> Vec<Option<f64>> {
        let Ok(band) = Band::linear(tol) else {
            return vec![None; coords.len()];
        };
        let chart = self.chart.as_ref().map(|(on, to, to_flipped)| Charted {
            on,
            to,
            to_flipped: *to_flipped,
            orient: orient.or(self.orient).unwrap_or(Orientation::IDENTITY),
        });
        read_back(chart, &self.at, coords, band, tol)
    }

    /// **The new chart's spin as a link of the loaded chain `chain`**,
    /// where the kernel states it one ([`spin_as_chain_turn`]), under
    /// the chart's orientation `orient`.
    #[must_use]
    pub fn chain_turn<R>(
        &self,
        orient: Option<Orientation>,
        chain: &[Coord<R>],
    ) -> Option<ChainTurn> {
        let (on, to, to_flipped) = self.chart.as_ref()?;
        spin_as_chain_turn(
            Charted {
                on,
                to,
                to_flipped: *to_flipped,
                orient: orient.or(self.orient)?,
            },
            chain,
        )
    }
}

/// **A mate's two poses, bound against `ev`** where the placement's
/// bundle in `doc` holds it as `id`: `on` in the copy's own coordinates
/// (an instance's or a datum's reads its own output, which stands where
/// the copy stood at `at`, so it is carried back), and whether `to` reads
/// the opposite sense.
fn bound(
    doc: &ProfileDoc,
    ev: &Evaluation<f64>,
    (id, mate): (ConstraintId, &Mate),
    instance: bool,
    at: &Affine3<f64>,
    tol: Tol,
) -> Option<BoundMate> {
    let bind = |side, var| {
        crate::eval::bound_pose(
            doc,
            ev,
            OperandSlot::Side {
                constraint: id,
                side,
            },
            var,
            tol,
        )
        .ok()
    };
    let on = bind(MateSide::On, mate.on)?;
    let on = if instance { unplaced(on, at, tol)? } else { on };
    let to = bind(MateSide::To, mate.to)?;
    Some((on, to, super::flipped(doc, mate.to)))
}

/// **The loaded chart's spin as a link of the new chain `chain`**: the
/// chart of `placement`'s mate `id` as `doc` and its evaluation `ev`
/// read it, where the kernel states its spin one link of `chain`
/// ([`spin_as_chain_turn`]).
#[must_use]
pub fn loaded_chain_turn<R>(
    doc: &ProfileDoc,
    ev: &Evaluation<f64>,
    placement: RecipeNodeId,
    id: ConstraintId,
    chain: &[Coord<R>],
    tol: Tol,
) -> Option<ChainTurn> {
    let node = doc.node(placement)?;
    let instance = reads_its_own_output(node);
    let m = node.bundle()?.iter().find(|c| c.id == id)?.mate()?;
    let at = crate::SolvedPoses::of(doc, ev).relative_map(placement)?;
    let (on, to, to_flipped) = bound(doc, ev, (id, m), instance, &at, tol)?;
    spin_as_chain_turn(
        Charted {
            on: &on,
            to: &to,
            to_flipped,
            orient: m.orient,
        },
        chain,
    )
}

/// **`placement`'s copy seated on `mates`**, read off `ev`, the
/// evaluation of `doc`: the copy where `placement` stands it now, moved
/// the least way that makes the mates hold (module docs). `None` where
/// the copy stands nowhere; where the mates do not write as a bundle, or
/// a pose of theirs does not evaluate, the copy is read where it stands,
/// unseated, and the bundle's own door or evaluation says why.
#[must_use]
pub fn seat(
    doc: &ProfileDoc,
    ev: &Evaluation<f64>,
    placement: RecipeNodeId,
    mates: &[Mate<Formula>],
    tol: Tol,
) -> Option<Seat> {
    seat_after(doc, ev, placement, mates, tol, |_| Ok(()))
}

/// [`seat`], the bundle read after `before` edits the document (the
/// viewer's draft re-targeting its placement): the copy is read where
/// it stood in `doc`, those numbers charted on the edited document's
/// axes.
#[must_use]
pub fn seat_after(
    doc: &ProfileDoc,
    ev: &Evaluation<f64>,
    placement: RecipeNodeId,
    mates: &[Mate<Formula>],
    tol: Tol,
    before: impl FnOnce(&mut Recording<'_, crate::ProfileProgram>) -> Result<(), EditError>,
) -> Option<Seat> {
    let at = crate::SolvedPoses::of(doc, ev).relative_map(placement)?;
    let mut run = Recording::start(doc, tol);
    let written = before(&mut run).is_ok()
        && run
            .apply(DocEdit::SetConstraints {
                placement,
                constraints: Placed::of(doc, mates.to_vec(), Vec::new()).bundle(),
                fresh: Vec::new(),
            })
            .is_ok();
    let unseated = Seat {
        at,
        orient: None,
        along: None,
        chart: None,
    };
    if !written {
        return Some(unseated);
    }
    let doc = run.doc();
    let node = doc.node(placement)?;
    let (raw, instance) = (node.bundle()?.to_vec(), reads_its_own_output(node));
    let read: Option<Vec<BoundMate>> = raw
        .iter()
        .filter_map(|c| c.mate().map(|m| (c.id, m)))
        .map(|mate| bound(doc, ev, mate, instance, &at, tol))
        .collect();
    let Some(read) = read else {
        return Some(unseated);
    };
    let point = read.iter().find_map(|(on, to, _)| match (on, to) {
        (PoseValue::Point { position: o }, PoseValue::Point { position: t }) => {
            Some((*o - Point3::origin(), *t - Point3::origin()))
        }
        _ => None,
    });
    let (r0, t0) = (at.linear, at.translation);
    let Some((on, to, to_flipped, mated)) = read
        .iter()
        .find_map(|(on, to, flipped)| Some((on, to, *flipped, mated_direction(on, to)?)))
    else {
        // No mate fixes a direction: a point mate carries the copy's
        // point onto the target's, and nothing turns it.
        let t = match point {
            Some((o, p)) => p - r0 * o,
            None => t0,
        };
        return Some(Seat {
            at: Affine3::from_parts(r0, t),
            orient: None,
            along: None,
            chart: None,
        });
    };
    let (copy_dir, d) = (mated.copy_dir.get(), mated.dir.get());
    let band = Band::linear(tol).ok()?;
    // No turn seats the copy's direction (it or the target's is no
    // direction the band mints): nothing is seated.
    let Some(turn) = turn_onto(r0 * copy_dir, d, band, tol) else {
        return Some(unseated);
    };
    let turned = turn * r0;
    let t = match point {
        Some((o, p)) => p - turned * o,
        None => {
            let point = copy_point(&mated);
            held_nearest(&mated, r0 * point + t0) - turned * point
        }
    };
    let orient = seated(&r0, copy_dir, d);
    let slides = Placed::freedoms(doc, mates, None)
        .iter()
        .filter(|c| c.is_slide())
        .count();
    Some(Seat {
        at: Affine3::from_parts(turned, t),
        orient: Some(orient),
        along: Some(slides_left_along(slides, orient.apply(copy_dir))),
        chart: Some((on.clone(), to.clone(), to_flipped)),
    })
}

/// **Whether a placement's near sides read its own output**, so a seat
/// reads them back where the copy stood: an instance's (off its copy)
/// and a datum's (its frame); a `Place` reads its source.
fn reads_its_own_output(node: &Node<crate::ProfileProgram>) -> bool {
    matches!(node, Node::InstantiatePart { .. } | Node::Datum { .. })
}

/// **Whether the value `id` of `placement`'s bundle in `doc` is a
/// number**: the anonymous variable a typed field mints
/// ([`crate::Doc::is_typed_value`]), or a constant as written (the `0` a
/// bundle door fills in). A value reading a named variable or an
/// expression is its author's, and no gesture writes over it.
#[must_use]
pub fn written_constant(doc: &ProfileDoc, placement: RecipeNodeId, id: ConstraintId) -> bool {
    let Some(constraints) = doc.node(placement).and_then(Node::bundle) else {
        return false;
    };
    constraints
        .iter()
        .find(|c| c.id == id)
        .and_then(|c| c.value())
        .is_some_and(|v| {
            let written = doc.written(&crate::Expr::var(v.by, v.coord.dimension()));
            doc.is_typed_value(v.by) || written.is_zero() || written.literal_value().is_some()
        })
}

/// **Whether a gesture keeps the held value `id` as written** (D10
/// `[placement.values]`): a value reading a named variable or an
/// expression always; a number ([`written_constant`]) only while the
/// chart it is read through is kept, and otherwise it is read again
/// where the copy stands ([`Seat::read`]), as a freedom new to the
/// bundle is.
#[must_use]
pub fn keeps_as_written(
    doc: &ProfileDoc,
    placement: RecipeNodeId,
    id: ConstraintId,
    chart_kept: bool,
) -> bool {
    chart_kept || !written_constant(doc, placement, id)
}

/// **A length or an angle as the value that writes it**: the constant
/// `0` where it is zero; `None` for a number no literal holds.
#[must_use]
pub fn number(by: f64, dim: crate::Dimension) -> Option<Formula> {
    if by == 0.0 {
        Some(Formula::zero(dim))
    } else {
        Formula::literal(by, dim).ok()
    }
}
