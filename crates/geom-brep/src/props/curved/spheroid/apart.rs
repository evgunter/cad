//! **No loop of a spheroid's face meets another**, which its measure asks
//! before it sums over them: the sum over a hole that crosses its face's
//! outline is a number, and the measure of nothing.
//!
//! **What it shows and what it leaves.** Two loops that meet nowhere are
//! nested or beside each other, whole. Which of the two they are is the
//! validator's to read, at a vertex of each (`topo`'s `one_region`), and
//! with this one vertex tells it. That a loop does not meet itself is not
//! asked here.
//!
//! **How.** Each edge is a circle's arc on the sphere ([`super::carried`]).
//! Two arcs are apart where a plane has them on its two sides, or one of
//! them in it and the other on a side. The planes asked are the two arcs'
//! own circles' and the two that cut an arc off by its chord. Where none
//! does it, the longer arc is halved. Arcs apart come to such planes by
//! halves, and arcs that meet never do, so those run out of the pairs that
//! are given them and refuse.
//!
//! **In whose metres.** The least height of an arc over a plane is read on
//! the sphere, exactly, so its sign is the arc's side. Over the rate at
//! which that height grows along the spheroid itself, square to the plane's
//! section, it is a distance on the spheroid, to first order. That is the
//! one the band is asked of. On a flat spheroid the height alone may be a
//! ten-thousandth of it.

use geom_core::{Band, Decide, Margin, Real, Sign, Vec3};

use super::super::{SphereFaceRead, classify_as};
use super::{OnSphere, Stretch};
use crate::props::{LoopEdge, PropsCheck, PropsError};

/// The pairs of pieces that two edges are read by at most. Two that do not
/// come within the band of each other take some dozens.
// work-bound: cap — two edges that these do not show apart refuse the face's measure
const PAIRS: usize = 256;

/// The pieces that every edge is read in at least: none is over a quarter
/// turn, so its middle's side of its chord is its own.
// work-bound: construction — how finely an edge is first cut
const PIECES: u32 = 4;

/// A circle's arc on the unit sphere.
#[derive(Clone, Copy)]
struct Arc<T: Real> {
    n: Vec3<T>,
    u: Vec3<T>,
    v: Vec3<T>,
    height: T,
    radius: T,
    mid: T,
    half: T,
    /// Out from the circle's axis to its middle, and its direction there.
    out: Vec3<T>,
    on: Vec3<T>,
}

/// The plane `x·n = at`.
#[derive(Clone, Copy)]
struct Plane<T: Real> {
    n: Vec3<T>,
    at: T,
}

impl<T: Real> Arc<T> {
    /// It over the turn of `2·half` about `mid`.
    fn over(self, mid: T, half: T) -> Self {
        let (cos, sin) = (mid.cos(), mid.sin());
        Self {
            mid,
            half,
            out: self.u * cos + self.v * sin,
            on: self.v * cos - self.u * sin,
            ..self
        }
    }

    /// Its two halves.
    fn halves(self) -> [Self; 2] {
        let half = self.half * T::from_f64(0.5);
        [self.mid - half, self.mid + half].map(|mid| self.over(mid, half))
    }

    /// Its middle.
    fn middle(&self) -> Vec3<T> {
        self.n * self.height + self.out * self.radius
    }

    /// Its circle's plane.
    fn plane(&self) -> Plane<T> {
        Plane {
            n: self.n,
            at: self.height,
        }
    }

    /// The plane along its circle's axis through its two ends, which has it
    /// above.
    fn chord(&self) -> Plane<T> {
        Plane {
            n: self.out,
            at: self.radius * self.half.cos(),
        }
    }

    /// Its least height over `plane`, and its least depth under it. Over
    /// `|δ| ≤ half` the height is `C·cos δ + D·sin δ` and a constant, whose
    /// least is at an end, or `−√(C² + D²)` where the turn holds that.
    fn clear_of(&self, plane: Plane<T>) -> [T; 2] {
        let level = self.height * self.n.dot(plane.n) - plane.at;
        let (cos, sin) = (self.half.cos(), self.half.sin());
        let (by_cos, by_sin) = (
            self.radius * self.out.dot(plane.n),
            self.radius * self.on.dot(plane.n),
        );
        let least = |level: T, by_cos: T| {
            let end = by_cos * cos - by_sin.abs() * sin;
            let foot = -(by_cos.powi(2) + by_sin.powi(2)).sqrt();
            let holds = by_sin.abs() * cos - by_cos.abs() * sin;
            level + by_cos.select_le_zero(holds.select_le_zero(foot, end), end)
        };
        [least(level, by_cos), least(-level, -by_cos)]
    }
}

impl<T: Decide> Stretch<T> {
    /// An edge that the sphere reads, over the sphere's radius, in its first
    /// pieces.
    #[expect(
        clippy::disallowed_methods,
        reason = "a carried circle's centre and axes, about the sphere's own centre: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    fn arcs(self, e: &LoopEdge<T>) -> Result<impl Iterator<Item = Arc<T>>, PropsError> {
        let conic = e.carrier.conic().ok_or(PropsError::Defect {
            what: "a spheroid's edge carried back as no circle",
        })?;
        let (frame, a) = (conic.frame(), self.radius.get());
        let whole = Arc {
            n: frame.axis(),
            u: frame.u_ref(),
            v: frame.v_ref(),
            height: (frame.origin() - self.center).dot(frame.axis()) / a,
            radius: conic.semi_diameters().0.norm() / a,
            mid: e.t0,
            half: T::zero(),
            out: frame.u_ref(),
            on: frame.v_ref(),
        };
        let half = (e.t1 - e.t0) / T::from_f64(2.0 * f64::from(PIECES));
        let from = e.t0;
        Ok((0..PIECES)
            .map(move |i| whole.over(from + half * T::from_f64(f64::from(2 * i + 1)), half)))
    }

    /// Whether `arc` is shown on one side of `plane` (the lower one, where
    /// `above` is not asked), its distance on the spheroid read
    /// at its middle's rate.
    fn beside(
        self,
        arc: &Arc<T>,
        plane: Plane<T>,
        above: bool,
        band: Band,
    ) -> Result<bool, PropsError> {
        let [over, under] = arc.clear_of(plane);
        let clear = if above { over.max(under) } else { under };
        let (normal, at) = (self.back(plane.n), self.back(arc.middle()));
        let rate = normal.cross(at).norm() / at.norm();
        let sign = classify_as(
            SphereFaceRead::LoopsApart,
            Margin::of(clear * self.radius.get() / rate),
            band,
            PropsCheck::Inventory,
        )?;
        Ok(sign == Sign::Positive)
    }

    /// Whether a plane shows the two apart. An escalation is kept in
    /// `banded`, since another plane, or a half, may decide.
    fn parted(self, p: &Arc<T>, q: &Arc<T>, band: Band, banded: &mut Option<PropsError>) -> bool {
        let asks = [
            (p, q.plane(), true),
            (q, p.plane(), true),
            (p, q.chord(), false),
            (q, p.chord(), false),
        ];
        asks.into_iter().any(|(arc, plane, above)| {
            self.beside(arc, plane, above, band).unwrap_or_else(|e| {
                *banded = Some(e);
                false
            })
        })
    }

    /// The two edges shown apart, or the refusal.
    fn edges_apart(self, p: &LoopEdge<T>, q: &LoopEdge<T>, band: Band) -> Result<(), PropsError> {
        let others: Vec<_> = self.arcs(q)?.collect();
        let mut left: Vec<_> = self
            .arcs(p)?
            .flat_map(|p| others.iter().map(move |&q| (p, q)))
            .collect();
        let mut banded = None;
        for _ in 0..PAIRS {
            let Some((p, q)) = left.pop() else {
                return Ok(());
            };
            if self.parted(&p, &q, band, &mut banded) {
                continue;
            }
            // Their spans are halved in turn, the first the longer.
            left.extend(q.halves().map(|q| (q, p)));
        }
        Err(banded.unwrap_or(PropsError::SphereLoop {
            what: SphereFaceRead::LoopsApart.key(),
        }))
    }
}

impl<T: Decide> OnSphere<T> {
    /// **Every loop shown apart from every other** (the module docs).
    ///
    /// # Errors
    ///
    /// [`PropsError::SphereLoop`] for two that are not, and
    /// [`PropsError::Escalated`] for two within the band of each other.
    pub(super) fn loops_apart(&self, band: Band) -> Result<(), PropsError> {
        for (i, lp) in self.loops.iter().enumerate() {
            for other in &self.loops[..i] {
                for p in lp {
                    for q in other {
                        self.by.edges_apart(p, q, band)?;
                    }
                }
            }
        }
        Ok(())
    }
}
