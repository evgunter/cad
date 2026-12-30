//! **Two sheets a corner ties are one, however long the probe**
//! ([`Cone::end_on_sheets`]): corners that lie within the band of each other,
//! read by directions far longer than either.

#![allow(clippy::expect_used, clippy::panic)]

use super::{Cone, Dir, Fan, Material, Sector, Sign};
use geom_brep::LeverBounds;
use geom_core::k_stats::Bracket;
use geom_core::test_support::{RawEnds as _, fixture};
use geom_core::{Band, Decide, Interval, ParamSymbol, Point3, Sym, SymBudget, Tol, Vec3};

type Rays<T = f64> = [Vec3<T>; 3];

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness band")
}

/// The cone of the corners, each its rays in turn, its sectors taken from
/// the `first` on: each is a parity reference's in turn.
fn cone<T: Decide>(corners: &[&[Vec3<T>]], first: usize) -> Cone<T, Dir<T>> {
    let o = Point3::origin();
    let ray = |r: Vec3<T>| super::point_ray(o, o + r);
    let mut fans: Vec<_> = corners
        .iter()
        .flat_map(|rays| rays.iter().zip(rays.iter().cycle().skip(1)))
        .map(|(&a, &b)| Fan {
            outward: b.cross(a).normalize(),
            apex: o,
            rays: vec![ray(b), ray(a)],
        })
        .collect();
    fans.rotate_left(first);
    Cone::gathered(o, fans, Vec::new()).expect("a cone of faces")
}

/// `[x, y, z]` at the scalar a row reads at.
fn at<T: Decide>(v: Vec3<f64>) -> Vec3<T> {
    let c = fixture::<T>;
    Vec3::new(c(v.x), c(v.y), c(v.z))
}

/// `read` at the parameter over `mid ± half`.
fn over<R>(symbol: &str, (mid, half): (f64, f64), read: impl FnOnce(Sym<Interval>) -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let symbol = ParamSymbol::new(test_utils::symbol_id(symbol));
    let (read, _) = geom_core::sym::with_session(budget, || {
        let boxed = Interval::from_bounds(-half, half);
        read(fixture::<Sym<Interval>>(mid) + Sym::param_over(symbol, boxed, -half, half))
    });
    read
}

/// Whether the unit `q` is inside the corner, and how far off its planes.
fn inside([a, b, c]: Rays, q: Vec3<f64>) -> (bool, f64) {
    let off = [(a, b), (b, c), (c, a)].map(|(a, b)| a.cross(b).normalize().dot(q));
    let within = off.iter().all(|&s| s > 0.0);
    (within, off.iter().fold(1.0, |m, s| s.abs().min(m)))
}

/// The answer of `corners`' cone, its sectors taken from the `first` on, to
/// the direction `q`, and how many escalations it left.
fn read<T: Decide>(
    corners: &[&[Vec3<T>]],
    first: usize,
    q: Vec3<f64>,
) -> (Option<Material>, usize) {
    let o = Point3::origin();
    let bracket = Bracket::open();
    let got = cone(corners, first).reads_tied(super::point_ray(o, o + at(q)), &[], band());
    (got.ok(), bracket.finish().escalations.len())
}

/// Two corners either side of a triangle they touch over, whose angle at the
/// point is `open` degrees and whose two sides there are 1 and `sizes` of
/// that long, the second past the first by `depth` ε along the triangle's
/// far side: within ε over all of it.
fn either_side(open: f64, sizes: [f64; 2], depth: f64) -> [Rays; 2] {
    let past = depth * band().zero();
    let (s, c) = (open.to_radians() / 2.0).sin_cos();
    let v = Vec3::new;
    let [one, two] = sizes;
    [
        [v(one, 0.0, 0.0), v(0.0, c, -s) * one, v(0.0, c, s) * one],
        [
            v(past, c * two, -s * two),
            v(-two, 0.0, 0.0),
            v(past, c * two, s * two),
        ],
    ]
}

/// **A direction clear of every sheet reads the material it is in, whichever
/// sheet the parity is taken from and however long it is.** Two corners
/// stand either side of one plane, the second apart from the first or past
/// it by a share of ε as far as the two touch, as two solids within the band
/// may. At the reach of a longer probe that share is past the band. Red where
/// a reference's side of the other sheet is read at the probe's distance; in
/// the open corner, whose touching face passes a fifteenth of its sides'
/// length off the point, where it is read at the reach of the sides; and with
/// one corner a twentieth of the other, where either sheet's run is left out.
#[test]
fn a_long_probe_reads_two_tied_sheets_as_one() {
    let mut state = 0x1234_5678_9abc_u64;
    let mut draw = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        f64::from(u32::try_from(state >> 33).expect("31 bits")) / f64::from(1_u32 << 30) - 1.0
    };
    for (open, sizes) in [
        (60.0, [1.0, 1.0]),
        (172.0, [1.0, 1.0]),
        (90.0, [1.0, 0.05]),
        (90.0, [0.05, 1.0]),
    ] {
        for depth in [-0.95, 0.1, 0.95] {
            let corners = either_side(open, sizes, depth);
            for reach in [0.1, 1.0, 30.0, 1000.0] {
                let mut n = 0;
                while n < 12 {
                    let q = Vec3::new(draw(), draw(), draw()).normalize();
                    let lies = corners.map(|corner| inside(corner, q));
                    if lies.iter().any(|&(_, off)| off < 0.01) {
                        continue;
                    }
                    let want = if lies.iter().any(|&(within, _)| within) {
                        Material::In
                    } else {
                        Material::Out
                    };
                    assert_eq!(
                        read(&[&corners[0], &corners[1]], n % 6, q * reach).0,
                        Some(want),
                        "{open}°, {sizes:?}, {depth} ε, a probe of {reach}: {q:?}"
                    );
                    n += 1;
                }
            }
        }
    }
}

/// **A tie of two sheets neither of whose runs is known is not read**: the
/// corners of [`a_long_probe_reads_two_tied_sheets_as_one`], how far a face runs
/// along any of their rays not known, by both and by either. By both, no
/// direction is read as in the wedge that the two planes make past the corners,
/// each that is refused names why, and some are; the reference gone past is
/// named on the record. By one, every direction reads as before. Red where a
/// side is read at the probe's own distance.
#[test]
fn a_tie_whose_runs_are_both_unknown_is_refused_and_one_known_run_reads_it() {
    let mut state = 0x1234_5678_9abc_u64;
    let mut draw = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        f64::from(u32::try_from(state >> 33).expect("31 bits")) / f64::from(1_u32 << 30) - 1.0
    };
    let o = Point3::origin();
    let mut refused = 0;
    for depth in [-0.95, 0.95] {
        let corners = either_side(90.0, [1.0, 1.0], depth);
        let mut n = 0;
        while n < 60 {
            let q = Vec3::new(draw(), draw(), draw()).normalize();
            let lies = corners.map(|corner| inside(corner, q));
            if lies.iter().any(|&(_, off)| off < 0.01) {
                continue;
            }
            let want = if lies.iter().any(|&(within, _)| within) {
                Material::In
            } else {
                Material::Out
            };
            for unknown in [[true, true], [true, false], [false, true]] {
                let mut cone = cone(&[&corners[0], &corners[1]], n % 6);
                for sector in &mut cone.sectors {
                    let first = corners[0].iter().filter(|&&r| {
                        sector.wedges.iter().any(|(a, b)| {
                            [a, b]
                                .iter()
                                .any(|d| (d.unit().get() - r.normalize()).norm() < 1e-12)
                        })
                    });
                    if unknown[usize::from(first.count() < 2)] {
                        for (a, b) in &mut sector.wedges {
                            (*a, *b) = (a.of_unknown_run(), b.of_unknown_run());
                        }
                    }
                }
                let bracket = Bracket::open();
                let got = cone.reads_tied(super::point_ray(o, o + q * 30.0), &[], band());
                let log = bracket.finish();
                match got {
                    Ok(got) => assert_eq!(got, want, "{depth} ε, {unknown:?}: {q:?}"),
                    Err(why) => {
                        assert!(unknown == [true, true] && why.run_unknown(), "{why:?}");
                        assert!(
                            log.marks
                                .iter()
                                .any(|m| m.site == super::REFERENCES_PASSED.site())
                        );
                        refused += 1;
                    }
                }
            }
            n += 1;
        }
    }
    assert!(refused > 0, "a tie that is not read");
}

/// **A thin corner with one short edge is read by a direction well clear of
/// it**, from either of its long faces and from its back. The two long faces
/// lie a thousand ε apart at their far ends, and within the band as far out
/// as the short edge runs. Red where a sheet runs no farther than its
/// shortest bound.
#[test]
fn a_thin_corner_with_a_short_edge_is_read() {
    let half = 500.0 * band().zero();
    let v = Vec3::new;
    let corner = [v(0.0, 0.0, 0.01), v(1.0, -half, 0.0), v(1.0, half, 0.0)];
    for first in 0..3 {
        let (got, _) = read(&[&corner], first, v(-1.0, 0.5, 0.5));
        assert_eq!(got, Some(Material::Out), "from {first}");
    }
}

/// **A sheet a few ε across reads by the ray that cuts it**, though every
/// direction inside its wedges stands in band of the wall it leaves. A cap
/// 12 ε deep, half as wide as its wall is long, and a direction in the wall's
/// plane above it. Red where a reference is drawn inside a wedge alone: the
/// farthest of those stands 8 ε off the wall.
#[test]
fn a_cap_a_few_eps_across_reads_by_the_ray_that_cuts_it() {
    let zero = band().zero();
    let ray = |v: Vec3<f64>| super::point_ray(Point3::origin(), Point3::origin() + v * zero);
    let v = Vec3::new;
    let face = |outward, rays: [Vec3<f64>; 3]| Fan {
        outward,
        apex: Point3::origin(),
        rays: rays.map(ray).to_vec(),
    };
    let (on, back) = (v(0.0, 2400.0, 0.0), v(0.0, -2400.0, 0.0));
    let wall = [back, v(0.0, 0.0, -1200.0), on];
    let cap = [on, v(-12.0, -1200.0, 0.0), back];
    let faces = vec![face(v(1.0, 0.0, 0.0), wall), face(v(0.0, 0.0, 1.0), cap)];
    let cone = Cone::gathered(Point3::origin(), faces, Vec::new()).expect("a cone of faces");
    for y in [-0.7, 0.0, 0.7] {
        let above = super::point_ray(Point3::origin(), Point3::origin() + v(0.0, y, 0.7));
        let got = cone.reads_tied(above, &[(0, Sign::Zero)], band());
        assert_eq!(got.ok(), Some(Material::Out), "{y}");
    }
}

/// **The ray that cuts a sheet is read no farther than the sheet runs**, as
/// any reference is. Two corners either side of one plane, within the band of
/// each other as far as they touch, the two faces that touch each cut in half,
/// and the parity taken from those alone. Over its run each cut lies on the
/// other corner's sheet, as every direction beside it does, so no arc is placed
/// and nothing answers. Red where a cut is read out at the probe: it stands off
/// that sheet there, and half its answers are wrong.
#[test]
fn the_ray_that_cuts_a_sheet_is_read_no_farther_than_it_runs() {
    let o = Point3::origin();
    let ray = |r: Vec3<f64>| super::point_ray(o, o + r);
    let mut state = 0x1234_5678_9abc_u64;
    let mut draw = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        f64::from(u32::try_from(state >> 33).expect("31 bits")) / f64::from(1_u32 << 30) - 1.0
    };
    let mut read = 0;
    for (open, depth) in [(60.0, -0.95), (60.0, 0.95), (90.0, -0.95), (90.0, 0.95)] {
        let corners = either_side(open, [1.0, 1.0], depth);
        let faces = corners.iter().zip([1, 2]).flat_map(|(rays, touching)| {
            (0..3).map(move |k| {
                let (a, b) = (rays[k], rays[(k + 1) % 3]);
                let mut rays = vec![ray(b), ray(a)];
                if k == touching {
                    rays.insert(1, ray((a + b) * 0.5));
                }
                Fan {
                    outward: b.cross(a).normalize(),
                    apex: o,
                    rays,
                }
            })
        });
        let cone =
            Cone::gathered(o, faces.collect::<Vec<_>>(), Vec::new()).expect("a cone of faces");
        let whole: Vec<_> = (0..6)
            .filter(|&k| cone.sectors[k].wedges.len() == 1)
            .collect();
        assert_eq!(whole.len(), 4, "two faces are cut");
        for _ in 0..200 {
            let q = Vec3::new(draw(), draw(), draw()).normalize();
            let lies = corners.map(|corner| inside(corner, q));
            if lies.iter().any(|&(_, off)| off < 0.01) {
                continue;
            }
            let got = cone.reads_tied_departed(ray(q * 30.0), &[], (&[], &whole), band());
            assert_eq!(got.ok(), None, "{open}°, {depth} ε: {q:?}");
            read += 1;
        }
    }
    assert!(read > 400, "{read}");
}

/// **A reference on a face cut across at a straight corner is drawn toward
/// where the face runs.** The middle of a thin edge a fiftieth long: each
/// long face leaves it both ways a hundredth, and runs 1 across it, where the
/// two lie a thousand ε apart. Each face's divider is read over the hundredth
/// its edges reach. Red where a reference is drawn over that length: it then
/// leans to the thin edge, and the two faces are one there within the band.
#[test]
fn a_reference_beside_a_straight_corner_is_drawn_across_its_face() {
    let half = 500.0 * band().zero();
    let length = |l| LeverBounds::Exact(geom_core::test_support::fixture_lever(l));
    let v = Vec3::new;
    let edge = |z: f64| super::point_ray(Point3::origin(), Point3::origin() + v(0.0, 0.0, z));
    let face = |side: f64, turned: f64| {
        let across = v(1.0, side * half, 0.0);
        let divider = crate::bound_side::BoundSupport::Bisector {
            arm: geom_core::test_support::fixture_lever(0.01),
            bend: Some(v(0.0, 0.0, 0.0)),
            reach: crate::bound_side::DividerReach::Over(length(0.01)),
            run: Some(length(1.0)),
        };
        Fan {
            outward: v(-side * half, 1.0, 0.0).normalize() * side,
            apex: Point3::origin(),
            rays: vec![
                edge(turned),
                Dir::of_bound(across, divider).expect("a divider with a reach"),
                edge(-turned),
            ],
        }
    };
    for swapped in [false, true] {
        let mut faces = vec![face(1.0, 0.01), face(-1.0, -0.01)];
        if swapped {
            faces.reverse();
        }
        let cone = Cone::gathered(Point3::origin(), faces, Vec::new()).expect("a cone of faces");
        for (q, want) in [
            (v(-1.0, 0.5, 0.5), Material::Out),
            (v(1.0, 0.0, 0.0), Material::In),
        ] {
            let at = super::point_ray(Point3::origin(), Point3::origin() + q);
            assert_eq!(cone.reads_tied(at, &[], band()).ok(), Some(want), "{q:?}");
        }
    }
}

/// **A corner cut again runs as far as its face does along its new cut.**
/// The middle of a thin edge a fiftieth long, as above, its two long faces
/// cut in from their far side to a fiftieth of the point. The walk divides
/// each square to the edge, into that notch; a plane 5 ε off that cut puts it
/// in doubt, and the new one leaves beside the notch, where the face runs
/// `√2`. Red where the new cut keeps the walk's run: a reference then leans
/// to the thin edge, and the two faces are one there within the band.
#[test]
fn a_corner_cut_again_runs_along_its_new_cut() {
    use crate::star::{Around, Star, place};
    let (v, tol) = (Vec3::new, Tol::witness());
    let outline = [
        (0.0, 0.0),
        (0.0, -0.01),
        (0.01, -1.2),
        (1.0, -1.2),
        (1.0, -0.1),
        (0.02, -0.005),
        (0.02, 0.005),
        (1.0, 0.1),
        (1.0, 1.2),
        (0.01, 1.2),
        (0.0, 0.01),
    ];
    let p = crate::test_support_fixtures::prism_z::<f64>(&outline, 0.0, 1.0, tol);
    let tips = crate::sector_shape::SlitTips::of(&p.body);
    let mut star = Star::walk(&p.body, p.top[0], &tips, band()).expect("a star");
    // The cap's cut, and how far the cap runs along it.
    let cut = |star: &Star<f64>| {
        let cap = star.dividers().map(|(_, bound)| *bound);
        let mut cap = cap.filter(|bound| bound.dir.get().z.abs() < 1e-9);
        let bound = cap.next().expect("a straight corner is cut");
        let crate::bound_side::BoundSupport::Bisector { run, .. } = bound.support() else {
            panic!("a divider: {bound:?}");
        };
        (bound, run.expect("a planar face of lines").below().length())
    };
    assert!((cut(&star).1 - 0.02).abs() < 1e-9, "into the notch");
    let beside = v(5.0 * band().zero() / 0.01, 1.0, 0.0).normalize();
    place(&mut [(&p.body, &mut star)], Around::plane(beside), band());
    let (placed, run) = cut(&star);
    assert!(
        placed.clear() && run > 1.0,
        "beside the notch: {run}, {placed:?}"
    );
    let half = 500.0 * band().zero();
    let face = |side: f64| {
        // The cap stood up on the edge and leant by `half` to `side`.
        let stood = |d: Vec3<f64>| v(d.x, side * half * d.x, d.y);
        let ray = |y: f64| super::point_ray(Point3::origin(), Point3::origin() + v(0.0, 0.0, y));
        let across = Dir::of_bound(stood(placed.dir.get()), placed.support());
        Fan {
            outward: v(-side * half, 1.0, 0.0).normalize() * side,
            apex: Point3::origin(),
            rays: vec![
                ray(side * 0.01),
                across.expect("a divider with a reach"),
                ray(-side * 0.01),
            ],
        }
    };
    for sides in [[1.0, -1.0], [-1.0, 1.0]] {
        let cone = Cone::gathered(Point3::origin(), Vec::from(sides.map(face)), Vec::new())
            .expect("a cone of faces");
        for (q, want) in [
            (v(-1.0, 0.5, 0.5), Material::Out),
            (v(1.0, 0.0, 0.0), Material::In),
        ] {
            let at = super::point_ray(Point3::origin(), Point3::origin() + q);
            assert_eq!(cone.reads_tied(at, &[], band()).ok(), Some(want), "{q:?}");
        }
    }
}

/// **The stretch an arc's end in band may meet a sheet on ends where that end
/// was read.** A half-space's corner whose faces lie on one plane but for a
/// dent, `10·zero` deep a tenth out, beside a short edge; read by directions
/// just off the plane, where it is not dented. At the dented face's own reach
/// a reference there is within the band of its neighbour, and at the probe's
/// it is ten times as far off. Red where the stretch is carried on to the
/// probe's distance: the dented face is then missed, and the answer turns.
#[test]
fn a_dent_is_met_at_its_own_reach() {
    let zero = band().zero();
    let ray = |bearing: f64, z: f64| Vec3::new(bearing.cos(), bearing.sin(), z);
    let ring = [
        ray(0.0, 10.0 * zero) * 0.1,
        ray(0.05, 0.0) * 0.1,
        ray(0.5, 0.0),
        ray(2.0, 0.0),
        ray(3.5, 0.0),
        ray(5.0, 0.0),
    ];
    for bearing in [0.3, 0.6] {
        for (off, want) in [(30.0, Material::In), (-30.0, Material::Out)] {
            for reach in [1.0, 2.0] {
                let q = ray(bearing, off * zero) * reach;
                let (got, _) = read::<f64>(&[&ring], 0, q);
                assert_eq!(got, Some(want), "{bearing} rad, {off} ε, {reach} long");
            }
        }
    }
}

/// **A side decided near the point is the reference's all along, and the arc
/// is drawn to the reference where it stands.** Two corners `0.9·zero` apart,
/// an edge of the first swinging with the box, read by a direction twice
/// their length. Red where the arc is drawn to the nearer point its side was
/// read at: its crossings then lie nearer the corner, where the box places
/// none, and no reference reads.
#[test]
fn an_arc_is_drawn_to_its_reference_and_not_to_where_its_side_is_read() {
    let past = -0.9 * band().zero();
    let v = Vec3::new;
    let answer = over("tied_sheets_swing", (0.0, 0.5), |t| {
        let c = fixture::<Sym<Interval>>;
        let first = [
            Vec3::new(c(1.0), c(0.3) * t, c(0.0)),
            at(v(0.0, 1.0, 0.0)),
            at(v(0.0, 0.0, 1.0)),
        ];
        let second = [v(past, 1.0, 0.0), v(-1.0, -0.5, 0.0), v(past, 0.25, 1.0)].map(at);
        read(&[&first, &second], 2, v(2.0, 0.25, -0.5)).0
    });
    assert_eq!(answer, Some(Material::Out));
}

/// **Over a box a sheet's run along a direction encloses each value's own**,
/// where some values lie on the sheet and some past its bound: from below as
/// the sheet bounds it, and from above as nothing does. A quarter-turn sheet
/// whose rays run 1 and a tenth, and a direction in its plane that swings
/// past each. Red where a wedge that not every value lies in bounds nothing,
/// or bounds the run from above.
#[test]
fn a_box_encloses_the_run_of_each_of_its_values() {
    fn run<T: Decide>(turn: T) -> LeverBounds<T> {
        let ray = |v: Vec3<f64>| super::point_ray(Point3::origin(), Point3::origin() + at::<T>(v));
        let sheet = Sector {
            outward: at(Vec3::new(0.0, 0.0, 1.0)),
            apex: Point3::origin(),
            wedges: vec![(ray(Vec3::new(1.0, 0.0, 0.0)), ray(Vec3::new(0.0, 0.1, 0.0)))],
            closed: false,
        };
        let w = Vec3::new(turn.cos(), turn.sin(), T::zero()) * fixture::<T>(3.0);
        let w = super::point_ray(Point3::origin(), Point3::origin() + w);
        sheet.runs_along(w, w.arm())
    }
    let quarter = core::f64::consts::FRAC_PI_2;
    for (mid, half) in [
        (0.0, 0.2),
        (quarter, 0.2),
        (0.8, 0.2),
        (0.8, 1.2),
        (-0.5, 0.2),
    ] {
        let (least, most) = over("tied_sheets_run", (mid, half), |t| {
            let run = run(t);
            (run.below().length().lo(), run.above().length().hi())
        });
        for k in -20_i32..=20 {
            let t = mid + half * f64::from(k) / 20.0;
            let own = run(t).below().length();
            assert!(
                least <= own && own <= most,
                "{mid} ± {half}, at {t}: {own} in [{least}, {most}]"
            );
        }
    }
}

/// **A box that answers owes its answer to every member, one that refuses
/// included.** Corners tied over one plane, one edge swinging: each box ends
/// at or about a place where the `f64` reading turns, its answer or how many
/// escalations it leaves. Where the box
/// answers and leaves nothing, so does each member, with the same answer. The
/// members stop a billionth short of the box's ends, where the `f64` margin
/// may round to the other side of the band.
#[test]
fn a_box_ending_where_the_reading_turns_answers_as_its_members() {
    let v = Vec3::new;
    let mut answered = [0, 0];
    let [first, second] = either_side(90.0, [1.0, 0.5], 0.9);
    for (k, q, swing) in [
        (0, v(-0.3, 0.7, 0.2) * 30.0, v(0.0, 0.5, 1.0)),
        (1, v(0.4, 0.5, -0.6), v(0.0, 1.0, -0.5)),
    ] {
        let member = |t: f64| {
            let moved = [first[0] + swing * t, first[1], first[2]];
            read::<f64>(&[&moved, &second], k, q)
        };
        let steps: Vec<f64> = (-12..=12).map(|i| f64::from(i) / 20.0 + 0.007).collect();
        let turns = steps
            .windows(2)
            .filter(|pair| member(pair[0]) != member(pair[1]));
        for pair in turns.take(1) {
            let from = member(pair[0]);
            let (mut lo, mut hi) = (pair[0], pair[1]);
            for _ in 0..50 {
                let mid = 0.5 * (lo + hi);
                if member(mid) == from {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            // Each a fiftieth wide, its end short of the turn or past it.
            for off in [-1e-6, 1e-9] {
                for mid in [lo - 0.01 + off, hi + 0.01 - off] {
                    let boxed = over("tied_sheets_turn", (mid, 0.01), |t| {
                        let moved = [at(first[0]) + at(swing) * t, at(first[1]), at(first[2])];
                        read(&[&moved, &second.map(at)], k, q)
                    });
                    answered[1] += 1;
                    if boxed.0.is_none() || boxed.1 > 0 {
                        continue;
                    }
                    answered[0] += 1;
                    for i in -8..=8 {
                        let t = mid + 0.01 * (1.0 - 1e-9) * f64::from(i) / 8.0;
                        assert_eq!(member(t), boxed, "{q:?}, at {t}");
                    }
                }
            }
        }
    }
    let [answered, of] = answered;
    assert!(
        answered > 0 && answered < of,
        "{answered} of {of} boxes answer"
    );
}

/// **Corners of one plane are read whatever their runs**: a side of the one's
/// plane is nothing, at any length, for a direction of the other's. One plane in
/// three corners, how far none of them runs known, read by directions long and
/// short. Red where a reference is refused for a run not known alone, and not for
/// a side that is other than zero there.
#[test]
fn corners_of_one_plane_are_read_with_no_run_known() {
    let o = Point3::origin();
    let v = Vec3::new;
    let rays = [0.0_f64, 120.0, 240.0].map(|turn| {
        let (sin, cos) = turn.to_radians().sin_cos();
        super::point_ray(o, o + v(cos, sin, 0.0)).of_unknown_run()
    });
    for first in 0..3 {
        let fans = (0..3).map(|k| Fan {
            outward: v(0.0, 0.0, 1.0),
            apex: o,
            rays: vec![rays[(k + first) % 3], rays[(k + first + 1) % 3]],
        });
        let fans = fans.collect::<Vec<_>>();
        let cone = Cone::gathered(o, fans, Vec::new()).expect("a cone of faces");
        for (x, y) in [(0.3, 0.1), (-0.4, 0.2), (0.1, -0.5)] {
            for (z, want) in [(0.6, Material::Out), (-0.6, Material::In)] {
                for reach in [0.1, 30.0] {
                    let q = super::point_ray(o, o + v(x, y, z) * reach);
                    let got = cone.reads_tied(q, &[], band());
                    assert_eq!(got.ok(), Some(want), "({x}, {y}, {z}) by {reach}");
                }
            }
        }
    }
}

/// One solid's edge along x between two sheets: `s` on `z = 0`, `y > 0`, and `on`
/// at `open` from it, each cut square to the edge. `unknown` says of the edge both
/// ways and of the cut, on each sheet, whether how far the face runs along it is
/// not known. The answer to `q`, whether it is refused for a run, and whether the
/// reading leaves anything open.
fn dihedral<T: Decide>(
    open: T,
    unknown: [[bool; 3]; 2],
    q: Vec3<f64>,
) -> (Option<Material>, bool, bool) {
    let c = fixture::<T>;
    let o = Point3::origin();
    let sheet = |outward, across: Vec3<T>, turned: f64, unknown: [bool; 3]| {
        let edge = |x: f64| at(Vec3::new(x * turned, 0.0, 0.0));
        let rays = [edge(1.0), across, edge(-1.0)].map(|r| super::point_ray(o, o + r));
        let ray = |k: usize| {
            if unknown[k] {
                rays[k].of_unknown_run()
            } else {
                rays[k]
            }
        };
        Fan {
            outward,
            apex: o,
            rays: (0..3).map(ray).collect(),
        }
    };
    let (sin, cos) = open.sin_cos();
    let up = at(Vec3::new(0.0, 0.0, 1.0));
    let s = sheet(up, at(Vec3::new(0.0, 1.0, 0.0)), 1.0, unknown[0]);
    let down = Vec3::new(c(0.0), -sin, -cos);
    let on = sheet(down, Vec3::new(c(0.0), cos, -sin), -1.0, unknown[1]);
    let cone = Cone::gathered(o, vec![s, on], Vec::new()).expect("a cone of faces");
    let bracket = Bracket::open();
    let got = cone.reads_tied(super::point_ray(o, o + at(q)), &[], band());
    let log = bracket.finish();
    let passed = |m: &geom_core::k_stats::Mark| m.site == super::REFERENCES_PASSED.site();
    let open = !log.escalations.is_empty() || log.marks.iter().any(passed);
    let run = got.as_ref().is_err_and(super::Unread::run_unknown);
    (got.ok(), run, open)
}

/// Whether the box `mid ± half` of an edge's opening answers and leaves nothing
/// open, and how many of its members are refused for a run.
///
/// # Panics
///
/// Where it answers so and a member does not answer alike.
fn held_to_members(
    (mid, half): (f64, f64),
    unknown: [[bool; 3]; 2],
    q: Vec3<f64>,
) -> (bool, usize) {
    let (answer, _, open) = over("tied_sheets_open", (mid, half), |t| dihedral(t, unknown, q));
    let clean = answer.is_some() && !open;
    let mut refused = 0;
    for k in -8_i32..=8 {
        let t = mid + half * (1.0 - 1e-9) * f64::from(k) / 8.0;
        let (own, run, _) = dihedral(t, unknown, q);
        refused += usize::from(run);
        assert!(
            !clean || own == answer,
            "{mid} ± {half}, {unknown:?}, {q:?}: {answer:?}, and {own:?} at {t}"
        );
    }
    (clean, refused)
}

/// **A run is known over a box where it is at every member.** An edge that opens
/// from under a right angle to over it, its lower face's run square to it not
/// known, read by directions in the upper face's plane: past a right angle the
/// upper face does not hold the reference, and the member is refused. Red where a
/// sheet that some members' reference lies in gives the box its run: it then
/// answers and leaves nothing.
#[test]
fn a_box_whose_reference_only_some_members_sheets_hold_leaves_it_open() {
    let right = core::f64::consts::FRAC_PI_2;
    let unknown = [[false; 3], [false, true, false]];
    for x in [0.0, 0.3, -2.0] {
        for half in [0.2, 0.01, 1e-6] {
            let (clean, refused) = held_to_members((right, half), unknown, Vec3::new(x, -1.0, 0.0));
            assert!(!clean && refused > 0, "{x}, ± {half}: {refused} refused");
        }
    }
}

/// **A box that answers with nothing open over faces of unknown run owes its answer
/// to every member**, one that is refused for a run included: edges of any opening,
/// any of their runs not known, read by directions of any length; and half of them
/// about a right angle, where the upper face comes to hold the reference. Red as the
/// row before.
#[test]
fn a_box_over_unknown_runs_answers_as_its_members() {
    let mut state = 0x1234_5678_9abc_u64;
    let mut draw = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        f64::from(u32::try_from(state >> 33).expect("31 bits")) / f64::from(1_u32 << 31)
    };
    let (mut clean, mut refused) = (0, 0);
    for n in 0..240 {
        let half = [0.2, 0.01, 1e-6][n % 3];
        let aimed = draw() < 0.5;
        let mid = if aimed {
            core::f64::consts::FRAC_PI_2 + 0.9 * half * (2.0 * draw() - 1.0)
        } else {
            0.3 + 2.5 * draw()
        };
        let unknown = [(); 2].map(|()| [(); 3].map(|()| draw() < 0.4));
        let flat = if aimed || draw() < 0.5 { 0.0 } else { 1.0 };
        let q = Vec3::new(draw() - 0.5, 2.0 * draw() - 1.0, flat * (draw() - 0.5));
        let q = q.normalize() * [0.3, 1.0, 30.0][(3.0 * draw()) as usize];
        let (own, gone) = held_to_members((mid, half), unknown, q);
        clean += usize::from(own && unknown.iter().flatten().any(|&u| u));
        refused += usize::from(gone > 0);
    }
    assert!(
        clean > 20 && refused > 20,
        "{clean} answer, {refused} hold a refused member"
    );
}

/// **A reference that slides over a ray two wedges share has a run at every
/// value**, and over two rays that are merely near each other it has none: a sheet
/// from 0° to 180° in two wedges, one ray at 90°, or two a thousandth of a radian
/// apart, in one sector and in two. Red where a run is known over a box as soon as
/// two wedges hold what lies on either side.
#[test]
fn a_reference_over_a_shared_ray_has_a_run_and_none_between_two_near_ones() {
    fn sheets<T: Decide>(gap: f64, apart: bool) -> Vec<Sector<T, Dir<T>>> {
        let ray = |turn: f64| {
            let v = at::<T>(Vec3::new(turn.cos(), turn.sin(), 0.0));
            super::point_ray(Point3::origin(), Point3::origin() + v)
        };
        let (quarter, half) = (core::f64::consts::FRAC_PI_2, core::f64::consts::PI);
        let first = (ray(0.0), ray(quarter - gap));
        let second = (ray(quarter + gap), ray(half));
        let sector = |wedges| Sector {
            outward: at(Vec3::new(0.0, 0.0, 1.0)),
            apex: Point3::origin(),
            wedges,
            closed: false,
        };
        if apart {
            vec![sector(vec![first]), sector(vec![second])]
        } else {
            vec![sector(vec![first, second])]
        }
    }
    fn runs<T: Decide>(turn: T, gap: f64, apart: bool) -> bool {
        let w = Vec3::new(turn.cos(), turn.sin(), T::zero());
        let w = super::point_ray(Point3::origin(), Point3::origin() + w);
        sheets::<T>(gap, apart).iter().any(|s| s.runs_throughout(w))
    }
    let mid = core::f64::consts::FRAC_PI_2;
    for (gap, apart, want) in [
        (0.0, false, true),
        (5e-4, false, false),
        (5e-4, true, false),
    ] {
        for half in [0.3, 1e-2, 1e-3] {
            let boxed = over("tied_sheets_slide", (mid, half), |t| runs(t, gap, apart));
            let of = |k: i32| runs(mid + half * f64::from(k) / 20.0, gap, apart);
            let without = (-20..=20).filter(|&k| !of(k)).count();
            assert_eq!(boxed, want, "{gap}, {apart}, ± {half}");
            assert_eq!(without == 0, want, "{gap}, {apart}, ± {half}: {without}");
        }
    }
}
