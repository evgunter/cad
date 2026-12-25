//! **How an edge leaves a vertex**: the one record of it
//! ([`Departure`]), read off the body by one door ([`Departure::of`]),
//! which the star's walk, the cut's corners and tier 3's pinch corners
//! all read.

use geom_brep::{ConicBend, EdgeReach};
use geom_core::{Decide, Lever, Point3, Real, UnitVec3, Vec3};

use crate::body::Body;
use crate::bound_side::{BoundSupport, ConicArc};
use crate::entity::{EntityId, HalfEdgeKey, VertexKey};
use crate::live::{Proven, proven};

use super::StarFault;

/// **How an edge leaves a vertex**: the unit direction it leaves along,
/// how far it reaches from the vertex ([`EdgeReach`], read once off the
/// edge's cover from the vertex: a line's chord and a circle arc's
/// exact, an ellipse's, a spiric's or a spline's from below and from
/// above), and what stands behind the direction ([`Behind`]). No vector
/// scaled by a lever is made from it: a corner's lever is the lesser of
/// two reaches ([`geom_brep::sector_shape::CornerArm::of`]), and a point
/// it places is a vertex or a point of the edge.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Departure<T: Real> {
    dir: UnitVec3<T>,
    reach: EdgeReach<T>,
    behind: Behind<T>,
}

/// What stands behind a departure's direction.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Behind<T: Real> {
    /// A line edge: its two vertices.
    LineEdge {
        /// The vertex the edge leaves.
        base: Point3<T>,
        /// The edge's other end.
        far: Point3<T>,
    },
    /// A curved edge: how it bends off its tangent, and, for a circle or
    /// an ellipse, its arc out of the vertex.
    CurvedEdge {
        /// The edge's bend at the vertex.
        bend: ConicBend<T>,
        /// The edge's arc out of the vertex; `None` for a spiric or a
        /// spline.
        arc: Option<ConicArc<T>>,
        /// The edge's extent from below ([`geom_brep::edge_extent_inf`]),
        /// which the bound-side reading and its witness read until they
        /// take the reach ([`Departure::support`]).
        extent: Lever<T>,
    },
}

impl<T: Decide> Departure<T> {
    /// **The one door**: how orbit half-edge `he` leaves `vertex`, its
    /// start. A line by its course ([`crate::straight_edge`]); a curved edge by its
    /// walk tangent there, its bend and its arc; either's reach read off
    /// its cover from the vertex ([`crate::cover::departure_reach`]).
    ///
    /// # Errors
    ///
    /// [`StarFault::NoCarrier`]: the edge has no certified curve.
    pub(crate) fn of(
        body: &Body<T>,
        vertex: VertexKey,
        he: HalfEdgeKey,
    ) -> Result<Self, StarFault> {
        let far = body.proven_half_edge_end(he);
        let base = body.resolve_vertex_point(vertex, Proven);
        let p_far = body.resolve_vertex_point(far, Proven);
        let he_data = proven(&body.half_edges, he, EntityId::HalfEdge);
        let edge = body.linked_edge(he_data.edge, EntityId::HalfEdge(he), "edge");
        let curve = edge.certified().ok_or(StarFault::NoCarrier(he_data.edge))?;
        // cover-reader: two-sided — the one door of a departure: its reach from the vertex, which every corner predicate takes through the corner's arm and decides at both bounds where it is known only from both sides (a bigger cover then only turns agreement into a straddle, which refuses); on a line or a circle arc it is the cover's far distance itself, exact, where a looser cover lengthens the arm and reads a definite sign sooner
        let reach = crate::cover::departure_reach(body, edge, base)
            .unwrap_or_else(|| unreachable!("{he:?}'s edge is certified, so its reach is read"));
        let (dir, behind) = if curve.carrier().as_line().is_some() {
            (
                crate::straight_edge::heading(body, he)
                    .unwrap_or_else(|| unreachable!("{he:?}'s edge is certified and straight")),
                Behind::LineEdge { base, far: p_far },
            )
        } else {
            let he_plus = he == edge.record().he_plus;
            let departure = geom_brep::ConicDeparture::of(curve, he_plus);
            (
                departure.tangent,
                Behind::CurvedEdge {
                    bend: departure.bend,
                    arc: ConicArc::of(curve, he_plus),
                    extent: departure.extent,
                },
            )
        };
        Ok(Self { dir, reach, behind })
    }
}

impl<T: Real> Departure<T> {
    /// The unit direction the edge leaves along.
    pub(crate) fn dir(&self) -> UnitVec3<T> {
        self.dir
    }

    /// How far the edge reaches from the vertex.
    pub(crate) fn reach(&self) -> EdgeReach<T> {
        self.reach
    }

    /// What stands behind the direction.
    pub(crate) fn behind(&self) -> Behind<T> {
        self.behind
    }

    /// The edge's curvature vector where its departure is its tangent:
    /// a line's zero, a circle's or an ellipse's; `None` for a spiric or a
    /// spline, whose bend carries no bound
    /// ([`geom_brep::BendBounds::Unbounded`]).
    pub(crate) fn bend(&self) -> Option<Vec3<T>> {
        match self.behind {
            Behind::LineEdge { .. } => Some(Vec3::zero()),
            Behind::CurvedEdge { bend, .. } => match bend.bounds {
                geom_brep::BendBounds::Planar { .. } => Some(bend.curvature),
                geom_brep::BendBounds::Unbounded => None,
            },
        }
    }

    /// **The seam to the bound-side reading and the boolean's sector
    /// passes**, which read a bound as a [`BoundSupport`] until their own
    /// unit gives them this record
    /// (`work/lever/the-bound-side-reading-takes-the-departure-record.md`):
    /// a line's chord, a curved edge's extent from below with its bend
    /// and its arc, as they read it before the record, and its reach at
    /// both bounds, which the Boolean's gathered cone reads.
    pub(crate) fn support(&self) -> BoundSupport<T> {
        match self.behind {
            Behind::LineEdge { base, far } => BoundSupport::Chord { base, far },
            Behind::CurvedEdge { bend, arc, extent } => BoundSupport::Conic {
                extent,
                reach: self.reach.outside_the_arm(),
                bend,
                arc,
            },
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::sector_shape::WithinSectorRead;
    use geom_brep::sector_shape::CornerArm;
    use geom_core::{Band, Margin, Sign};

    /// **A straight edge leaves its corner as narrow as it runs.** What a cut
    /// at `x = 2 ± 1e-4` leaves of a still block: its four edges along x end
    /// where the cut moves them, and run one way for every member. Each leaves
    /// both its corners along x to rounding, where the chord of its vertices is
    /// as wide as the box over its length. The Boolean's bound of the departure
    /// takes that direction and draws none of its own. At `f64` the direction
    /// is the chord's, bit for bit, from either corner.
    #[test]
    fn a_straight_edge_leaves_its_corner_as_narrow_as_it_runs() {
        use crate::test_support_fixtures as fx;
        use geom_core::test_support::RawEnds as _;
        use geom_core::{CertifiedEnclosure as _, Interval, ParamSymbol, Point3, Sym, Tol};
        /// What a cut square to x at `far` leaves of a block that stands still.
        fn cut<T: Decide + crate::props::AtRestPolicy>(far: T, tol: Tol) -> Body<T> {
            let block = fx::brick::<T>((0.0, 3.0), (0.0, 1.0), (0.0, 1.0), tol);
            let block = crate::finish::finish(crate::Built::of(block), tol).unwrap();
            let at = Point3::new(far, T::zero(), T::zero());
            let plane = fx::split_plane(at, Vec3::unit_x(), tol);
            let halves = crate::split(&block, &plane, tol).unwrap();
            (**halves.below.body().unwrap()).clone()
        }
        let tol = Tol::witness();
        let budget = geom_core::SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        geom_core::sym::with_session_rules(budget, geom_core::SymRules::shipped(), || {
            let half = 1e-4;
            let over = Interval::from_bounds(-half, half);
            let slid = Sym::param_over(ParamSymbol::new(1), over, -half, half);
            let boxed = cut(
                <Sym<Interval> as geom_core::Real>::from_f64(2.0) + slid,
                tol,
            );
            let mut along = 0;
            for (he, half_edge) in boxed.half_edges() {
                let departure = Departure::of(&boxed, half_edge.start, he).unwrap();
                let bound = crate::link::Dir::of_bound(departure.dir().get(), departure.support());
                for unit in [departure.dir(), bound.unwrap().unit()] {
                    let [x, y, z] = unit.get().to_array().map(|c| c.bracket_read());
                    if x.lo() <= 0.5 && x.hi() >= -0.5 {
                        continue;
                    }
                    along += 1;
                    for c in [x, y, z] {
                        assert!(c.hi() - c.lo() < 1e-12, "{he:?}: {unit:?}");
                    }
                }
            }
            assert_eq!(along, 16, "four edges, from either end, each read twice");
        });
        let plain = cut(1.9371, tol);
        for (he, half_edge) in plain.half_edges() {
            let departure = Departure::of(&plain, half_edge.start, he).unwrap();
            let Behind::LineEdge { base, far } = departure.behind() else {
                panic!("a brick's edge is straight")
            };
            let chord = UnitVec3::chord(far - base).0.get();
            assert!(departure.dir().get().equals_exactly(chord), "{he:?}");
        }
    }

    /// **A curved edge's reach is its far distance from the vertex, not its
    /// diameter.** The rim of [`crate::test_support_fixtures::oblique_rim_wall_from`]
    /// at `cos φ = 0.1` is an ellipse of semi-axes 10 and 1; from the end of
    /// its minor axis it runs the whole way round. Its diameter is 20 (the
    /// lever the corner read before the record, `edge_extent_inf`), its far
    /// distance from the vertex `√101 ≈ 10.05`, which the samples read from
    /// below and its cover from above (11). A tilt `t` between the band's
    /// escalation over 20 and its zero over 11 is definite at the diameter
    /// and within the band at the reach: the corner between the rim's two
    /// departures reads it Zero, agreed at both bounds. A tilt whose
    /// reading at the reach's bound from below lies within the band and at
    /// its bound from above past the escalation is no verdict: the
    /// straddle.
    #[test]
    fn a_curved_bound_is_levered_at_its_reach_from_the_vertex() {
        let phi = 0.1_f64.acos();
        let (body, _, vertex) = crate::test_support_fixtures::oblique_rim_wall_from::<f64>(
            phi,
            core::f64::consts::FRAC_PI_2,
        );
        let reaches: Vec<_> = body
            .vertex_orbit_linked(vertex)
            .into_iter()
            .map(|he| Departure::of(&body, vertex, he).unwrap())
            .collect();
        let [own, next] = reaches[..] else {
            panic!("the closed rim leaves its vertex both ways: {reaches:?}")
        };
        for d in [own, next] {
            let b = d.reach().outside_the_arm();
            let far = 101_f64.sqrt();
            assert!(
                b.below().length() <= far
                    && far - b.below().length() < 1e-9
                    && (far..11.5).contains(&b.above().length()),
                "the reach from the minor axis's end is √101: {b:?}"
            );
            assert!(
                (d.support().lever().length() - 20.0).abs() < 1e-9,
                "the seam still reads the diameter, 20"
            );
            let BoundSupport::Conic { reach, .. } = d.support() else {
                panic!("a curved edge stands on its conic: {:?}", d.support())
            };
            assert!(
                reach.below().length() <= far
                    && far - reach.below().length() < 1e-9
                    && (far..11.5).contains(&reach.above().length()),
                "the gathered cone reads the reach from the vertex at both bounds, \
                 not the seam's diameter: {reach:?}"
            );
        }
        let arm = CornerArm::of(own.reach(), next.reach());
        let band = Band::new(1e-9, 1.5e-9).unwrap();
        let t = 7.6e-11;
        let at = |l: f64| {
            geom_core::k_stats::decide(
                WithinSectorRead::Within,
                Margin::levered(t, geom_core::test_support::fixture_lever(l)),
                band,
            )
        };
        assert_eq!(at(20.0), Ok(Sign::Positive), "definite at the diameter");
        assert_eq!(
            arm.decide_levered(
                (WithinSectorRead::Within, WithinSectorRead::WithinStraddle),
                t,
                band
            ),
            Ok(Sign::Zero),
            "within the band over the part the rim runs"
        );
        let tight = Band::new(1e-9, 1.02e-9).unwrap();
        let straddle = arm
            .decide_levered(
                (WithinSectorRead::Within, WithinSectorRead::WithinStraddle),
                9.5e-11,
                tight,
            )
            .expect_err("Zero at √101, Positive at 11");
        assert_eq!(
            straddle.decision(),
            WithinSectorRead::WithinStraddle,
            "{straddle:?}"
        );
    }
}
