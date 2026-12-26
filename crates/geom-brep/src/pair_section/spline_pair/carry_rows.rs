//! **The carry rows of two spline walls**: the bulged wall of the spline ×
//! implicit rows against a sheet that is the graph `y = h(x, z)` of a
//! quadratic, so that a point of the section is read off the wall and `h`
//! alone, and no net or march of the pair's is asked. Each row names the
//! mutant that turns it red, and runs at the run's ε.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{NurbsSurface, Surface};
use geom_core::Vec3;
use geom_core::spline::KnotVector;

use super::super::spline_implicit::carry_rows::{band, from_carrier, on_wall, pt, root, wall};
use super::KnownPair;
use crate::pair_section::cells::{Enclosure, Listed, apart};
use crate::pair_section::{
    CarriedSection, CarryRefusal, ChartReach, ComponentShape, SiteReading, SiteRefusal, SsiLane,
    spline_pair_section,
};
use crate::ssi::pose::Anchor;
use crate::ssi::{Section, SsiTube};

/// `y = c + by·x + k·x²`: a sheet's height over the wall's `(x, z)`.
#[derive(Clone, Copy)]
pub(in crate::pair_section) struct Sheet {
    pub(in crate::pair_section) c: f64,
    pub(in crate::pair_section) by: f64,
    pub(in crate::pair_section) k: f64,
}

impl Sheet {
    fn y(self, x: f64) -> f64 {
        self.c + self.by * x + self.k * x * x
    }

    /// The sheet over `x ∈ [−1.4, 1.4]`, `z ∈ [−0.3, 2.3]`, quadratic
    /// along `x` and linear along `z`: past the wall's every side.
    pub(in crate::pair_section) fn surface(self) -> Surface<f64> {
        let (x0, x1) = (-1.4, 1.4);
        // The middle control of a quadratic is its blossom at the ends.
        let mid = self.c + self.by * 0.5 * (x0 + x1) + self.k * x0 * x1;
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = [(x0, self.y(x0)), (0.5 * (x0 + x1), mid), (x1, self.y(x1))]
            .into_iter()
            .flat_map(|(x, y)| [pt(x, y, -0.3), pt(x, y, 2.3)])
            .collect();
        Surface::Nurbs(std::sync::Arc::new(
            NurbsSurface::new(ku, kv, control, vec![1.0; 6]).unwrap(),
        ))
    }
}

/// `s` moved by `by`.
fn moved(s: &Surface<f64>, by: Vec3<f64>) -> Surface<f64> {
    let Surface::Nurbs(net) = s else {
        unreachable!("the fixtures are splines")
    };
    let control = net.control().iter().map(|&p| p + by).collect();
    let [ku, kv] = [net.knot_values_u(), net.knot_values_v()].map(|k| {
        let degree = k.structure().degree();
        KnotVector::clamped(k.values().to_vec(), degree).unwrap()
    });
    Surface::Nurbs(std::sync::Arc::new(
        NurbsSurface::new(ku, kv, control, vec![1.0; net.control().len()]).unwrap(),
    ))
}

/// The section of `a` and `b`, read whole and carried.
fn carried(a: &Surface<f64>, b: &Surface<f64>, what: &str) -> CarriedSection<f64> {
    let lane = Some(SsiLane::marched());
    spline_pair_section(a, b, KnownPair::default(), lane, band())
        .unwrap_or_else(|e| panic!("{what}: the pair reads whole: {e:?}"))
        .carry(lane, band())
        .unwrap_or_else(|e| panic!("{what}: the section carries: {e:?}"))
}

/// **Two spline walls' section is carried, and each point of it reads on
/// its own component alone.** Three sheets cut the bulged wall, whose `y`
/// is `1.15 − 0.15·(z − 1)²`:
///
/// - one flat, in two straight arcs 0.18 apart;
/// - one curved and leaning along `x`, in two bent arcs;
/// - one curved the other way, in one loop inside both walls.
///
/// Each is read with either wall first, and also about 60 m
/// away, where the pair is read about a point of its own. Every point of the
/// section, bisected on the wall's own iso-lines, reads on its component
/// and no other, lies within its pad of the carrier (`from_carrier`), and
/// still reads there moved by half the band. The wall's point between the
/// arcs, or inside the loop, reads on none. The pad is held under two
/// rungs, a measurement kept as a tripwire.
///
/// Red against: the second wall read at its middle; the walls' sides of a
/// box taken for each other; a half that lies off what its cell kept not
/// cleared (the carry refuses); a loop claimed to wind about a wall; a
/// section's cells left at its reading's anchor. That a cell is cleared at
/// all, and how far apart, is held by the row on
/// [`TwoWalls`](crate::pair_section::cells::TwoWalls)'s own cells.
#[test]
fn two_walls_section_is_carried_and_each_point_reads_on_its_own_component() {
    let w = wall(1.0);
    // `z` on the wall's iso-line at `x`, below the bulge's top or above.
    let point = |s: Sheet, x: f64, upper: bool| {
        let u = 0.5 * (x + 1.0);
        let f = |v: f64| on_wall(&w, u, v).y - s.y(x);
        on_wall(
            &w,
            u,
            root(f, if upper { (0.5, 1.0) } else { (0.0, 0.5) }, "the sheet"),
        )
    };
    let across: Vec<f64> = (0..=16).map(|i| -1.0 + f64::from(i) / 8.0).collect();
    let flat = Sheet {
        c: 1.15 - 0.15 * 0.0081,
        by: 0.0,
        k: 0.0,
    };
    let bent = Sheet {
        c: 1.12,
        by: 0.01,
        k: 0.01,
    };
    // `0.15·(z − 1)² + 0.3·x² = 0.01`: `|x| < 0.1826`.
    let bulge = Sheet {
        c: 1.14,
        by: 0.0,
        k: 0.3,
    };
    let inside: Vec<f64> = (-7..=7).map(|i| 0.0255 * f64::from(i)).collect();
    let far = Vec3::new(40.0, -30.0, 35.0);
    for (name, s, xs) in [
        ("flat", flat, &across),
        ("bent", bent, &across),
        ("loop", bulge, &inside),
    ] {
        let is_loop = name == "loop";
        let arcs = [false, true].map(|up| xs.iter().map(|&x| point(s, x, up)).collect::<Vec<_>>());
        for (by, first) in [(Vec3::zero(), true), (Vec3::zero(), false), (far, true)] {
            let what = format!("{name}, moved {by:?}, the wall first {first}");
            let (wall, sheet) = (moved(&w, by), moved(&s.surface(), by));
            let section = if first {
                carried(&wall, &sheet, &what)
            } else {
                carried(&sheet, &wall, &what)
            };
            let comps = section.components();
            assert_eq!(comps.len(), if is_loop { 1 } else { 2 }, "{what}");
            for c in comps {
                assert_eq!(c.winds, [false; 2], "{what}");
                match c.shape {
                    ComponentShape::Loop => assert!(is_loop, "{what}"),
                    ComponentShape::Open { ends } => {
                        assert!(!is_loop, "{what}");
                        let [on_wall, on_sheet] = if first {
                            ends.rims
                        } else {
                            [ends.rims[1], ends.rims[0]]
                        };
                        assert_ne!(on_wall, ChartReach::default(), "{what}");
                        assert_eq!(on_sheet, ChartReach::default(), "{what}");
                    }
                    ref other => panic!("{what}: {other:?}"),
                }
                let tube = c.certificate.as_ref().map(|c| c.limbs().unwrap().tube);
                let Some(SsiTube::TwoChart { rung, .. }) = tube else {
                    panic!("{what}: a pair's branch holds a two-chart tube");
                };
                assert!(c.pad < 2.0 * rung, "{what}: pad {:e}, rung {rung:e}", c.pad);
            }
            let nudge = Vec3::unit_z() * (0.5 * band().zero());
            let mut owns = Vec::new();
            for points in &arcs {
                let own: Vec<usize> = points
                    .iter()
                    .flat_map(|&p| [p + by, p + by + nudge])
                    .map(|p| match section.site(p, band()) {
                        Ok(SiteReading::OnArc(foot)) => {
                            let off = from_carrier(&comps[foot.component], p);
                            assert!(off <= comps[foot.component].pad, "{what}: {p:?} {off:e}");
                            foot.component
                        }
                        other => panic!("{what}: {p:?} reads on one component: {other:?}"),
                    })
                    .collect();
                assert!(own.iter().all(|&k| k == own[0]), "{what}: {own:?}");
                owns.push(own[0]);
            }
            assert_eq!(owns[0] == owns[1], is_loop, "{what}: {owns:?}");
            let between = section.site(on_wall(&w, 0.5, 0.5) + by, band());
            assert!(
                matches!(
                    between,
                    Err(SiteRefusal::Desync(
                        "a site lies on no component of its section"
                    ))
                ),
                "{what}: {between:?}"
            );
        }
    }
}

/// **Two branches the walls' boxes cannot part carry neither**: one
/// branch listed twice, whose cells hold the same points however they are
/// halved. Both refuse `PadsMeet`.
///
/// Red against: a pair's cells held apart by nothing, both carried.
#[test]
fn two_branches_that_do_not_part_carry_neither() {
    let sheet = Sheet {
        c: 1.12,
        by: 0.01,
        k: 0.01,
    };
    let (Surface::Nurbs(a), Surface::Nurbs(b)) = (wall(1.0), sheet.surface()) else {
        unreachable!("the fixtures are splines")
    };
    let domain = crate::pair_section::domain_about(pt(0.0, 1.0, 1.0), 8.0, 16.0);
    let branches = Section::of(&a, &b, domain, band())
        .expect("the pair poses")
        .all()
        .expect("the pair reads whole")
        .branches;
    let cells = || Enclosure::first_two(&branches[0], (&a, &b), Anchor::WORLD, band());
    let mut arcs = [Listed::arc(cells()), Listed::arc(cells())];
    let meets = apart(&mut arcs, band());
    assert!(
        meets
            .iter()
            .all(|m| matches!(m, Some(CarryRefusal::PadsMeet { .. }))),
        "{meets:?}"
    );
}

/// **Two arcs that near one another and part again are each read to a few
/// rungs of the carrier**, however many times finer than the arcs' length
/// the rung is: within two at 2 cm apart, and within five at 6 mm, where the
/// walls run so nearly tangent that a cell between the arcs does not clear
/// (1.6 mm a rung). The bulged wall against a sheet that dips toward its top line:
/// the arcs run at `z − 1 = ±√(δ² + 0.09·x²)`, `2δ` apart at the middle.
///
/// Red against: the second wall's sides not trimmed; the cuts of the first
/// reading shared between the two walls' charts, whose cells are read many
/// rungs long.
#[test]
fn two_arcs_that_near_one_another_are_read_to_the_rung() {
    let w = wall(1.0);
    for (near, rungs) in [(1e-2, 2.0), (3e-3, 5.0)] {
        let dip = Sheet {
            c: 1.15 - 0.15 * near * near,
            by: 0.0,
            k: -0.15 * 0.09,
        };
        for (what, a, b) in [
            ("the wall first", &w, &dip.surface()),
            ("the sheet first", &dip.surface(), &w),
        ] {
            let section = carried(a, b, what);
            assert_eq!(section.components().len(), 2, "{what}");
            for c in section.components() {
                let tube = c.certificate.as_ref().map(|c| c.limbs().unwrap().tube);
                let Some(SsiTube::TwoChart { rung, .. }) = tube else {
                    panic!("{what}: a pair's branch holds a two-chart tube");
                };
                assert!(
                    c.pad < rungs * rung,
                    "{what}, {near:e}: pad {:e}, rung {rung:e}",
                    c.pad
                );
            }
        }
    }
}

/// **Two long walls crossing at a slant to the axes are carried as they
/// are square to them.** The bulged wall drawn out to 32 m against a level
/// sheet, two straight arcs 0.18 m apart, both turned an eighth of a turn
/// about `y`, so no chart axis runs along an axis of the boxes. Either wall
/// first, each arc's middle reads on its own component, and the pads are the
/// first reading's, about a rung.
///
/// Red against: each wall's chart halved in its turn, which cuts the arc
/// into pairs of pieces that are not one piece and refuses `PadsMeet`.
#[test]
fn two_long_walls_crossing_at_a_slant_are_carried() {
    let slant = |p: geom_core::Point3<f64>| {
        let s = core::f64::consts::FRAC_1_SQRT_2;
        pt(s * (p.x + p.z), p.y, s * (p.z - p.x))
    };
    let bar = |xs: (f64, f64), along: &[(f64, f64)], degree: usize| {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let ends = |t: f64| vec![t; degree + 1];
        let kv = KnotVector::clamped([ends(0.0), ends(1.0)].concat(), degree).unwrap();
        let control: Vec<_> = [xs.0, xs.1]
            .into_iter()
            .flat_map(|x| along.iter().map(move |&(y, z)| slant(pt(x, y, z))))
            .collect();
        let weights = vec![1.0; control.len()];
        Surface::Nurbs(std::sync::Arc::new(
            NurbsSurface::new(ku, kv, control, weights).unwrap(),
        ))
    };
    let height = 1.15 - 0.15 * 0.0081;
    let bulged = bar((-16.0, 16.0), &[(1.0, 0.0), (1.3, 1.0), (1.0, 2.0)], 2);
    let level = bar((-22.4, 22.4), &[(height, -0.3), (height, 2.3)], 1);
    for (what, a, b) in [
        ("the bulged wall first", &bulged, &level),
        ("the level one first", &level, &bulged),
    ] {
        let section = carried(a, b, what);
        assert_eq!(section.components().len(), 2, "{what}");
        for c in section.components() {
            let tube = c.certificate.as_ref().map(|c| c.limbs().unwrap().tube);
            let Some(SsiTube::TwoChart { rung, .. }) = tube else {
                panic!("{what}: a pair's branch holds a two-chart tube");
            };
            assert!(c.pad < 2.0 * rung, "{what}: pad {:e}, rung {rung:e}", c.pad);
        }
        let mut owns =
            [0.91, 1.09].map(|z| match section.site(slant(pt(3.0, height, z)), band()) {
                Ok(SiteReading::OnArc(foot)) => foot.component,
                other => panic!("{what}: at z = {z}: {other:?}"),
            });
        owns.sort_unstable();
        assert_eq!(owns, [0, 1], "{what}");
    }
}

/// **Two arcs of one section that share their ends carry neither, and the
/// section says so.** A tube closed on its seam against a sheet domed over
/// the seam: they meet in one loop, which the seam cuts into two arcs with
/// two common ends. No halving parts them there, so both refuse `PadsMeet`,
/// read through the pair's own section.
///
/// Red against: the arcs' meeting left out of what they are listed with.
#[test]
fn a_loop_across_a_seam_carries_neither_of_its_arcs() {
    let ring = [
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 1.0),
        (-1.0, 1.0),
        (-1.0, -1.0),
        (0.0, -1.0),
    ];
    let ku = [0.0, 0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0, 1.0];
    let line = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let tube = NurbsSurface::new(
        KnotVector::clamped(ku.to_vec(), 2).unwrap(),
        line(),
        ring.iter()
            .flat_map(|&(x, y)| [pt(x, y, 0.0), pt(x, y, 1.0)])
            .collect(),
        vec![1.0; 12],
    )
    .unwrap();
    // `y = −0.98 − x²/2 − (z − ½)²/2` over `x, z − ½ ∈ [−0.4, 0.4]`.
    let square = [0.08, -0.08, 0.08];
    let k = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let at = [-0.4, 0.0, 0.4];
    let dome = NurbsSurface::new(
        k(),
        k(),
        (0..9)
            .map(|n| {
                let (i, j) = (n / 3, n % 3);
                pt(at[i], -0.98 - square[i] - square[j], 0.5 + at[j])
            })
            .collect(),
        vec![1.0; 9],
    )
    .unwrap();
    let [tube, dome] = [tube, dome].map(|n| Surface::Nurbs(std::sync::Arc::new(n)));
    for (what, a, b) in [
        ("the tube first", &tube, &dome),
        ("the dome first", &dome, &tube),
    ] {
        let lane = Some(SsiLane::marched());
        let section = spline_pair_section(a, b, KnownPair::default(), lane, band())
            .unwrap_or_else(|e| panic!("{what}: the pair reads whole: {e:?}"));
        let crate::pair_section::Components::Counted(parts) = section.components() else {
            panic!("{what}: read whole")
        };
        assert_eq!(parts.len(), 2, "{what}: {parts:?}");
        let got = section.carry(lane, band());
        assert!(
            matches!(
                got,
                Err(crate::pair_section::CarryError::Refused(
                    CarryRefusal::PadsMeet { .. }
                ))
            ),
            "{what}: {got:?}"
        );
    }
}
