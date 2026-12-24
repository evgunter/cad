//! **Where a corner is divided** ([`Star::place`]).
//!
//! A divider is a direction the walk chose, not one the body holds: any
//! direction inside a corner that leaves less than a half turn on either
//! side cuts it into convex pieces. A reader still asks which side of a
//! partner's face a divider leaves to, and which side of a divider a
//! partner's edge does, so a divider that leaves along either, but for a
//! few ε, refuses a pose that nothing in the operands is in band of.
//!
//! So where a walk's divider is in doubt of something read beside it
//! ([`Around::doubted`]), the corners at that point are cut anew, each
//! divider in the middle of the widest gap that what is around leaves
//! where it may stand. Where none is, every corner stays as the walk cut
//! it: along a face, or clear of it.
//!
//! A gap is an angle and a side is read as a length, no further out than
//! the shorter of the two that are read. Beside an edge only a little
//! longer than the band even the middle of a gap reads in band, so a
//! corner is cut anew only where every new divider reads clear, and is
//! left as the walk cut it elsewhere.
//!
//! It is a choice and decides nothing: every place it can pick is a valid
//! one, so it is made on the value channel, and two gaps as wide as each
//! other to rounding may be picked either way.

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom_core::{Band, Decide, Real, Vec3};

use crate::bound_side::FaceShape;

/// **What the corners at one point are read against**: the edges leaving
/// it, the plane faces and tangent planes through it, and the dividers
/// the walks put in its corners. It is the point's and not a pair's: two
/// readings of one vertex must cut its corners at one place, their cuts
/// being ordered by the pieces they lie in, and two corners in one plane
/// are read against each other's dividers, which one set puts at one
/// place or well apart. Each is held by its value, so a dual or a
/// symbolic build divides a corner where its base does.
#[derive(Clone, Debug, Default)]
pub(crate) struct Around {
    /// The edges, by the unit directions they leave along.
    edges: Vec<Beside>,
    /// The planes, by their unit normals.
    planes: Vec<Beside>,
    /// The walks' dividers.
    dividers: Vec<Beside>,
}

/// One edge, plane or divider at the point.
#[derive(Clone, Copy, Debug)]
struct Beside {
    dir: Vec3<f64>,
    /// How far out a side is read against it.
    reach: f64,
    /// Whether it bends: a tie with it is then read one order down, by a
    /// length that may lie in band.
    bends: bool,
}

impl Beside {
    /// How far the tip of a divider along the unit `dir`, out at the
    /// shorter reach of the two, stands off this plane.
    fn off_plane(&self, dir: Vec3<f64>, reach: f64) -> f64 {
        self.dir.dot(dir).abs() * self.reach.min(reach)
    }

    /// How far apart this edge's tip and that divider's line stand, at the
    /// shorter reach of the two.
    fn off_line(&self, dir: Vec3<f64>, reach: f64) -> f64 {
        let apart = if self.dir.dot(dir) > 0.0 {
            self.dir.cross(dir).norm()
        } else {
            1.0
        };
        apart * self.reach.min(reach)
    }
}

/// `x`'s value; `None` where it reads none.
fn value<T: Decide>(x: Vec3<T>) -> Option<Vec3<f64>> {
    Some(Vec3::new(x.x.middle()?, x.y.middle()?, x.z.middle()?))
}

impl Around {
    /// One plane through the point, by its normal, read as far out as
    /// what is read against it: a splitting plane, or a pierced face's
    /// tangent plane, whose face `bends` or not.
    pub(crate) fn plane<T: Decide>(normal: Vec3<T>, bends: bool) -> Self {
        let plane = value(normal).map(|dir| Beside {
            dir,
            reach: f64::INFINITY,
            bends,
        });
        Self {
            planes: plane.into_iter().collect(),
            ..Self::default()
        }
    }

    /// `star`'s edges, faces and dividers too.
    pub(crate) fn with<T: Decide>(mut self, star: &super::Star<T>) -> Self {
        for (bound, sector) in star.bounds.iter().zip(&star.sectors) {
            let bends = sector.bend.shape() != FaceShape::Plane;
            let beside = |dir: Vec3<T>, reach: geom_core::Lever<T>, bends| {
                Some(Beside {
                    dir: value(dir)?,
                    reach: reach.length().middle()?,
                    bends,
                })
            };
            let support = bound.support();
            if bound.real() {
                let line = matches!(support, crate::bound_side::BoundSupport::Chord { .. });
                self.edges
                    .extend(beside(bound.dir.get(), support.lever(), !line));
            } else {
                self.dividers
                    .extend(beside(bound.dir.get(), support.lever(), bends));
            }
            if let super::StarFace::Tangent(normal) = sector.at {
                self.planes.extend(beside(normal.vec(), sector.seam, bends));
            }
        }
        self
    }

    /// **Whether the side of some walk's divider could read in band**:
    /// where one leaves off an edge, a face or another divider by neither a
    /// tie nor a definite length, at any reach the two are read at; or ties
    /// with one where either bends.
    pub(super) fn doubted(&self, band: Band) -> bool {
        let gap = |off: &dyn Fn(f64) -> f64, near: f64, far: f64| {
            off(far) > band.zero() && off(near) < band.escalate()
        };
        self.dividers.iter().enumerate().any(|(i, d)| {
            let against = |x: &Beside, off: fn(&Beside, Vec3<f64>, f64) -> f64| {
                let at = |reach| off(&Beside { reach, ..*x }, d.dir, reach);
                gap(&at, x.reach.min(d.reach), d.reach)
                    || ((x.bends || d.bends) && at(d.reach) <= band.zero())
            };
            self.edges.iter().any(|x| against(x, Beside::off_line))
                || self.planes.iter().any(|x| against(x, Beside::off_plane))
                || self.dividers[..i].iter().any(|x| {
                    let at = |reach| Beside { reach, ..*x }.off_line(d.dir, reach);
                    gap(&at, x.reach.min(d.reach), x.reach.max(d.reach))
                })
        })
    }

    /// The least length that a divider along the unit `dir`, read out to
    /// `reach`, reads of anything around. `along` are the planes that lie
    /// along the corner's face, which read no side of it.
    fn least(&self, dir: Vec3<f64>, reach: f64, along: impl Fn(&Beside) -> bool) -> f64 {
        let edges = self.edges.iter().map(|e| e.off_line(dir, reach));
        let planes = self.planes.iter().filter(|n| !along(n));
        edges
            .chain(planes.map(|n| n.off_plane(dir, reach)))
            .fold(reach, f64::min)
    }

    /// The directions that `ray` sweeps through beside what is around,
    /// as angles from its start in `[0, 2π)`. `ray(ψ)` turns about an
    /// axis, in a plane or on a cone, so its component along any `x` is
    /// `c + a·cos ψ + b·sin ψ`: it passes an edge where that peaks, and a
    /// plane where the component along its normal is zero. An `x` whose
    /// component turns by no more than the band's zero, read no further out
    /// than `reach`, is passed nowhere: the ray's own plane, one that lies
    /// along it, an edge square to it.
    fn beside<T: Decide>(
        &self,
        ray: impl Fn(f64) -> Vec3<T>,
        (reach, band): (f64, Band),
    ) -> Option<Vec<f64>> {
        let wave = wave(ray)?;
        let mut angles = Vec::new();
        for x in &self.edges {
            let (a, b, _) = wave(&x.dir);
            if (a * a + b * b).sqrt() * x.reach.min(reach) > band.zero() {
                // atan2: turn — the phase of a wave in the turning ray's angle
                angles.push(Real::atan2(b, a));
            }
        }
        for n in &self.planes {
            let (a, b, c) = wave(&n.dir);
            // atan2: turn — the phase of a wave in the turning ray's angle
            let (r, peak) = ((a * a + b * b).sqrt(), Real::atan2(b, a));
            if r * n.reach.min(reach) > band.zero() && c.abs() < r {
                let off = Real::acos(-c / r);
                angles.extend([peak - off, peak + off]);
            }
        }
        // period: angle — an angle by construction at f64, where Period::angle() would read the
        // same τ
        Some(angles.into_iter().map(|t| t.rem_euclid(TAU)).collect())
    }
}

/// The component of an `x` along `ray(ψ)` as `(a, b, c)`, for
/// `c + a·cos ψ + b·sin ψ`.
fn wave<T: Decide>(ray: impl Fn(f64) -> Vec3<T>) -> Option<impl Fn(&Vec3<f64>) -> (f64, f64, f64)> {
    let [start, side, back] = [ray(0.0), ray(FRAC_PI_2), ray(PI)].map(value);
    let (start, side, back) = (start?, side?, back?);
    Some(move |x: &Vec3<f64>| {
        let c = 0.5 * (x.dot(start) + x.dot(back));
        (x.dot(start) - c, x.dot(side) - c, c)
    })
}

/// **Where a corner that `ray` sweeps from its start (`ψ = 0`) to `end`,
/// its other edge's direction, is divided**: the dividers' angles from
/// the end back to the start, the orbit's order. One divider, or three
/// where a corner near a whole turn leaves one no room: whichever stand
/// clearer. The corner is read out to `reach`. `None` where a divider would
/// not read clear of the band, or a component reads no value.
pub(super) fn dividers<T: Decide>(
    around: &Around,
    ray: impl Fn(f64) -> Vec3<T>,
    end: Vec3<T>,
    (reach, band): (f64, Band),
) -> Option<Vec<f64>> {
    let wave = wave(&ray)?;
    let (a, b, _) = wave(&value(end)?);
    // atan2: turn — the angle the ray turns through to the corner's end
    // period: angle — an angle by construction at f64, where Period::angle() would read the
    // same τ
    let turn = Real::atan2(b, a).rem_euclid(TAU);
    // A divided corner is no less than a half turn but by the band, so an
    // end read just past the start stands a whole turn round.
    // period: angle — an angle by construction at f64, where Period::angle() would read the
    // same τ
    let turn = if turn < FRAC_PI_2 { TAU } else { turn };
    let beside = around.beside(&ray, (reach, band))?;
    let one = widest(&beside, (turn - PI).max(0.0), turn.min(PI));
    // Each a quarter of the turn from the next, give or take an eighth:
    // no piece is wider than half the turn.
    let quarters =
        [0.75, 0.5, 0.25].map(|k| widest(&beside, turn * (k - 0.125), turn * (k + 0.125)));
    let gap = quarters.iter().fold(f64::INFINITY, |m, q| m.min(q.1));
    let placed = if one.1 >= gap {
        vec![one.0]
    } else {
        quarters.map(|q| q.0).to_vec()
    };
    let along = |n: &Beside| {
        let (a, b, _) = wave(&n.dir);
        (a * a + b * b).sqrt() * n.reach.min(reach) <= band.zero()
    };
    for angle in &placed {
        if around.least(value(ray(*angle))?, reach, along) < band.escalate() {
            return None;
        }
    }
    Some(placed)
}

/// The middle of the widest gap `beside` leaves between `lo` and `hi`,
/// and how far it stands from what bounds the gap.
fn widest(beside: &[f64], lo: f64, hi: f64) -> (f64, f64) {
    let mut stops: Vec<f64> = beside
        .iter()
        .copied()
        .filter(|t| lo < *t && *t < hi)
        .collect();
    stops.extend([lo, hi]);
    stops.sort_by(f64::total_cmp);
    stops
        .windows(2)
        .map(|gap| {
            (
                geom_core::mid_param(gap[0], gap[1]),
                0.5 * (gap[1] - gap[0]),
            )
        })
        .reduce(|a, b| if b.1 > a.1 { b } else { a })
        .unwrap_or((lo, 0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn band() -> Band {
        Band::linear(geom_core::Tol::witness()).expect("the witness band")
    }

    /// A corner read a unit out.
    fn unit() -> (f64, Band) {
        (1.0, band())
    }

    fn ray(t: f64) -> Vec3<f64> {
        Vec3::new(t.cos(), t.sin(), 0.0)
    }

    fn around(edges: &[f64], planes: &[Vec3<f64>]) -> Around {
        let beside = |dir| Beside {
            dir,
            reach: 1.0,
            bends: false,
        };
        Around {
            edges: edges.iter().map(|&t| beside(ray(t))).collect(),
            planes: planes.iter().map(|&n| beside(n)).collect(),
            dividers: Vec::new(),
        }
    }

    /// With nothing beside it a straight corner is cut square to its
    /// edges, a reflex one at its bisector and a whole turn in quarters.
    #[test]
    fn a_corner_beside_nothing_is_cut_evenly() {
        for (end, want) in [
            (PI, vec![0.5 * PI]),
            (1.3 * PI, vec![0.65 * PI]),
            (0.0, vec![1.5 * PI, PI, 0.5 * PI]),
        ] {
            let got = dividers(&Around::default(), ray, ray(end), unit()).unwrap_or_default();
            assert_eq!(got.len(), want.len(), "{end}: {got:?}");
            for (g, w) in got.iter().zip(&want) {
                assert!((g - w).abs() < 1e-12, "{end}: {got:?}");
            }
        }
    }

    /// **Every divider stands clear of what is beside it, and every piece
    /// is under a half turn**, over corners from a half turn to a whole
    /// one, an edge and a plane beside them at every place: clear by a
    /// share of the turn that falls only with how much is beside it.
    #[test]
    fn a_divider_stands_clear_and_leaves_convex_pieces() {
        for i in 0..=40 {
            let end = PI * (1.0 + f64::from(i) / 40.0);
            for j in 0..72 {
                let edge = f64::from(j) * TAU / 72.0;
                for k in 0..36 {
                    let trace = f64::from(k) * PI / 36.0;
                    let normal = Vec3::new(-trace.sin(), trace.cos(), 0.4);
                    let got = dividers(&around(&[edge], &[normal]), ray, ray(end), unit())
                        .unwrap_or_default();
                    assert!(got.len() == 1 || got.len() == 3, "{got:?}");
                    for d in &got {
                        for t in [edge, trace, trace + PI] {
                            let off = (d - t).cos().acos();
                            assert!(off > PI / 33.0, "{end}, {edge}, {trace}: {got:?}");
                        }
                    }
                    let mut stops = vec![end];
                    stops.extend(&got);
                    stops.push(0.0);
                    for w in stops.windows(2) {
                        assert!(w[0] > w[1] && w[0] - w[1] < PI, "{end}: {stops:?}");
                    }
                }
            }
        }
    }

    /// Two gaps as wide as each other are picked between by rounding, and
    /// either pick stands as clear.
    #[test]
    fn two_equal_gaps_leave_either_pick_as_clear() {
        for nudge in [-1e-15, 0.0, 1e-15] {
            let trace = Vec3::new(-1.0, nudge, 0.0);
            let got = dividers(&around(&[], &[trace]), ray, ray(PI), unit()).unwrap_or_default();
            assert_eq!(got.len(), 1);
            assert!((got[0] - FRAC_PI_2).abs() > 0.25 * PI - 1e-12, "{got:?}");
        }
    }

    /// **Two corners in one plane, one of each solid, are cut at one place
    /// or well apart**: each is read against the other's dividers, so the
    /// two are placed against one set, both corners' edges in it. The
    /// corners turn opposite ways, as two solids' faces that meet do, at
    /// every angle to each other, either first, with an edge beside them
    /// that makes two gaps equal or none.
    #[test]
    fn two_coplanar_corners_are_cut_at_one_place_or_apart() {
        let back = |t: f64| ray(-t);
        for i in 0..720 {
            let turn = f64::from(i) * TAU / 720.0 + 3e-9;
            for beside in [None, Some(0.5 * PI), Some(turn + 0.5 * PI)] {
                for flip in [false, true] {
                    let mut edges = vec![0.0, PI, turn, turn + PI];
                    edges.extend(beside);
                    if flip {
                        edges.reverse();
                    }
                    let around = around(&edges, &[]);
                    let a = dividers(&around, ray, ray(PI), unit()).unwrap_or_default();
                    // The other's ray starts at `turn` and turns back.
                    let from = |t: f64| back(t - turn);
                    let b = dividers(&around, from, from(PI), unit()).unwrap_or_default();
                    for (x, y) in a
                        .iter()
                        .flat_map(|&x| b.iter().map(move |&y| (x, turn - y)))
                    {
                        let apart = (x - y).cos().clamp(-1.0, 1.0).acos();
                        assert!(
                            !(1e-7..=PI / 24.0).contains(&apart),
                            "turned {turn}, {beside:?}: {apart} apart"
                        );
                    }
                }
            }
        }
    }

    /// **A corner whose reach is little longer than the band is left as it
    /// was**: a plane square to it at its middle leaves no divider that
    /// reads more than the sine of an eighth of a turn.
    #[test]
    fn a_corner_too_short_to_read_clear_is_left_alone() {
        let trace = around(&[], &[Vec3::unit_x()]);
        let at = |reach| dividers(&trace, ray, ray(PI), (reach * band().escalate(), band()));
        assert!(at(1.5).is_some());
        assert_eq!(at(1.4), None);
    }

    /// **A divider is in doubt of a face, an edge or another divider only
    /// where its side could read in band**: along it or clear of it, it is
    /// left; between the two at any reach the pair is read at, or along
    /// one that bends, it is not.
    #[test]
    fn a_divider_is_in_doubt_only_where_a_side_could_read_in_band() {
        let (zero, escalate) = (band().zero(), band().escalate());
        let doubted = |tilt: f64, reach: f64, bends: bool| {
            let divider = Beside {
                dir: ray(0.0),
                reach: 1.0,
                bends: false,
            };
            let at = |dir| Beside { dir, reach, bends };
            let with = |around: Around| {
                Around {
                    dividers: [vec![divider], around.dividers].concat(),
                    ..around
                }
                .doubted(band())
            };
            let edge = with(Around {
                edges: vec![at(ray(tilt))],
                ..Around::default()
            });
            let plane = with(Around {
                planes: vec![at(ray(tilt + FRAC_PI_2))],
                ..Around::default()
            });
            assert_eq!(edge, plane, "{tilt}, {reach}, {bends}");
            if !bends {
                let divider = with(Around {
                    dividers: vec![at(ray(tilt))],
                    ..Around::default()
                });
                assert_eq!(edge, divider, "{tilt}, {reach}");
            }
            edge
        };
        for (tilt, reach, bends, want) in [
            (0.0, 1.0, false, false),
            (0.5 * zero, 1.0, false, false),
            (3.0 * zero, 1.0, false, true),
            (2.0 * escalate, 1.0, false, false),
            // Definite over the divider's length, in band over the other's.
            (2.0 * escalate, 0.4, false, true),
            (0.0, 1.0, true, true),
        ] {
            assert_eq!(
                doubted(tilt, reach, bends),
                want,
                "{tilt}, {reach}, {bends}"
            );
        }
    }

    /// Two directions beside each other within the band count as one: the
    /// gap between them is never the one a divider stands in, nor does
    /// the second move it by more than their distance.
    #[test]
    fn two_directions_within_the_band_count_as_one() {
        for t in [0.3, 0.5 * PI, 2.0] {
            let place = |edges: &[f64]| {
                dividers(&around(edges, &[]), ray, ray(PI), unit()).unwrap_or_default()[0]
            };
            let (one, two) = (place(&[t]), place(&[t, t + 1e-8]));
            assert!((one - t).abs() > 0.25 * PI - 1e-7 && (two - t).abs() > 0.25 * PI - 1e-7);
            assert!(
                (one - two).abs() < 2e-8 || (t - 0.5 * PI).abs() < 1e-7,
                "{one}, {two}"
            );
        }
    }

    /// A plane along the corner's own has no trace in it: rounding turns
    /// no divider.
    #[test]
    fn a_plane_along_the_corners_own_turns_no_divider() {
        let along = Vec3::new(3e-17, -2e-17, 1.0);
        let got = dividers(&around(&[], &[along]), ray, ray(PI), unit()).unwrap_or_default();
        assert!(
            got.len() == 1 && (got[0] - FRAC_PI_2).abs() < 1e-12,
            "{got:?}"
        );
    }
}
