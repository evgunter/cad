//! **What the run of a part's feet clears, and what it must not**
//! ([`super::by_feet`], asked alone through the engine's own region door):
//! pairs of a part that clears and a near miss that stands within the
//! band, each beside its distance to the face in closed form.

use geom::Curve3;
use geom_brep::{NearRun, RunEdge, RunFrom};
use geom_core::{Band, Interval, Point3, RigidMotion, Tol, Vec3};

use super::rows::on_body;
use super::{
    PartAt, RUN_CUTS, Read, Regions, by_feet, distance_to_face, distance_to_trim, lo, past_the_band,
};
use crate::cell_region::ClearedBy;
use crate::clearance::RegionAnswer;
use crate::test_support_fixtures as fixtures;
use crate::{Body, FaceKey};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// What a part must read.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Want {
    /// Cleared.
    Clear,
    /// Refused inside the band.
    InBand,
    /// Handed on to the cells, by the premise or the station that fails.
    HandedOn,
}

/// A part, placed by a pose of the body.
enum Part {
    Point(Point3<f64>),
    Line(Point3<f64>, Point3<f64>),
    /// A circle's arc: its centre, its axis, its start's direction, its
    /// radius and its span.
    Arc(Point3<f64>, Vec3<f64>, Vec3<f64>, f64, (f64, f64)),
    /// A clamped cubic by its control points.
    Cubic([Point3<f64>; 4]),
}

impl Part {
    /// The part at `Interval`, moved by `pose`.
    fn at(&self, pose: &RigidMotion<f64>) -> PosedPart {
        let iv = |x: f64| Interval::from_bounds(x, x);
        let p = |q: &Point3<f64>| pose.transform_point(*q);
        let over = |curve: Curve3<f64>, (a, b): (f64, f64)| {
            PosedPart::Edge(RunEdge::new(
                geom_core::scalar_map::Reads::read_brackets(&curve),
                (iv(a), iv(b)),
            ))
        };
        match self {
            Self::Point(q) => PosedPart::Point(p(q).map(iv)),
            Self::Line(a, b) => {
                let (dir, length) = geom_core::UnitVec3::chord(p(b) - p(a));
                over(Curve3::line(p(a), dir), (0.0, length))
            }
            Self::Arc(centre, axis, start, r, span) => over(
                Curve3::circle(
                    p(centre),
                    pose.transform_vec(*axis),
                    geom_core::Size::fixture(*r),
                    pose.transform_vec(*start),
                ),
                *span,
            ),
            Self::Cubic(control) => {
                let knots =
                    geom_core::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
                        .unwrap();
                let net =
                    geom::NurbsCurve3::new(knots, control.iter().map(p).collect(), vec![1.0; 4])
                        .unwrap();
                over(Curve3::Nurbs(std::sync::Arc::new(net)), (0.0, 1.0))
            }
        }
    }
}

enum PosedPart {
    Point(Point3<Interval>),
    Edge(RunEdge<Interval>),
}

/// What `part` reads against `face` of `body`, both moved by `pose`: by its
/// feet alone, at the trim distance the ask takes, with the asks that made
/// of the face's door, and how many sets the trim's stops were read to clear;
/// and by the ask whole, where the feet decide.
struct Got {
    feet: Option<Read>,
    asks: u32,
    by_stops: u32,
    whole: Option<Read>,
}

fn read(body: &Body<f64>, face: FaceKey, part: &Part, pose: &RigidMotion<f64>) -> Got {
    let moved = crate::transform_rigid(body, pose).unwrap();
    let placed = part.at(pose);
    let (at, from) = match &placed {
        PosedPart::Point(p) => (PartAt::Point(*p), RunFrom::Point(*p)),
        PosedPart::Edge(edge) => (PartAt::Edge(edge), RunFrom::Edge(edge)),
    };
    on_body(&moved, face, None, band(), |w, keyed, regions| {
        let targets = keyed.all_parts();
        let mut all = NearRun::of(from, &targets).unwrap();
        while all.cuts() < RUN_CUTS / 4 && !past_the_band(lo(all.low()), band()) && all.step() {}
        let trim_low = distance_to_trim(from, keyed, all, band()).unwrap();
        let (mut asks, mut by_stops) = (0u32, 0u32);
        let mut counted = |of: &super::FaceRead<'_>, ask| {
            asks += 1;
            let answer = (regions.read)(of, ask);
            by_stops += u32::from(matches!(answer, RegionAnswer::Free(Some(ClearedBy::Stops))));
            answer
        };
        let feet = by_feet(
            &at,
            w,
            trim_low,
            &mut Regions { read: &mut counted },
            band(),
        );
        let whole = feet
            .is_some()
            .then(|| distance_to_face(&at, w, keyed, regions, band()));
        Got {
            feet,
            asks,
            by_stops,
            whole,
        }
    })
}

/// The poses each row is read in: at rest, and turned and `1e11 ε` out, as
/// far as a body may stand at the most (a kilometre, the session box).
fn poses() -> [(&'static str, RigidMotion<f64>); 2] {
    let out = (1e11 * band().zero()).min(geom_core::tolerance::SESSION_BOX_EXTENT);
    let turned = RigidMotion::rotation_about_normalized_axis(
        Point3::origin(),
        Vec3::new(2.0, 3.0, 6.0).normalize(),
        0.9,
    )
    .and_then(|m| m.translated(Vec3::new(out, -out, out)))
    .unwrap();
    [("at rest", RigidMotion::identity()), ("turned", turned)]
}

/// `rows` on `face`: each part, its distance to the face, and its reading,
/// by its feet and, where they decide, by the ask whole.
/// A row past the band never refuses inside it, and one within it never
/// clears, whatever it wants.
fn every_row(body: &Body<f64>, face: FaceKey, rows: &[(&str, Part, f64, Want)]) -> Vec<String> {
    let b = band().escalate();
    let mut wrong = Vec::new();
    for (pose, motion) in &poses() {
        for (what, part, truth, want) in rows {
            let Got { feet, whole, .. } = read(body, face, part, motion);
            let right = match (&feet, &whole, want) {
                (Some(Read::Clear), Some(Read::Clear), Want::Clear) => *truth > b,
                (Some(Read::InBand(_)), Some(Read::InBand(_)), Want::InBand) => *truth <= b,
                (None, _, Want::HandedOn) => true,
                _ => false,
            };
            if !right {
                wrong.push(format!(
                    "{what}, {pose}: {feet:?} by its feet, {whole:?} whole, wanted {want:?} at \
                     {:.4} bands",
                    truth / b
                ));
            }
        }
    }
    wrong
}

fn p(x: f64, y: f64, z: f64) -> Point3<f64> {
    Point3::new(x, y, z)
}

fn top_of(prism: &fixtures::Prism<f64>) -> FaceKey {
    prism.top_face
}

/// The drum of radius 1 and height 1, and its wall: whole but for its two
/// rims, with a seam.
fn drum_and_wall() -> (Body<f64>, FaceKey) {
    let drum = fixtures::seamed_drum::<f64>(1.0, 1.0, tol());
    let wall = drum
        .faces()
        .map(|(k, _)| k)
        .find(|&k| {
            matches!(
                drum.face(k).unwrap().surface().unwrap(),
                geom::Surface::Cylinder { .. }
            )
        })
        .unwrap();
    (drum, wall)
}

/// **A foot beside a straight trim, and a part that lifts over it and comes
/// down.** The top `z = 1` of the unit cube. A foot crosses the trim only
/// where the part stands past the band over it, or the trim is within the
/// band of the part and nothing is asked; so the danger is a part that is
/// low on the one side, high across, and low on the other.
///
/// Red where a run hands its side on past a piece that stands clear; where
/// the part's distance to the trim is read from
/// above (the late curve's is 0.2 before a cut, and clears the edge under
/// it); and, by the ones that go out and in, where the edges of the trim, or
/// its last one alone, are no stops. That a set is read at its whole reach is
/// `cell_region`'s to hold
/// (`a_set_about_a_piece_is_placed_past_the_trims_certified_error`).
#[test]
fn a_part_that_comes_down_over_the_face_is_not_cleared_by_where_it_began() {
    let b = band().escalate();
    let cube = fixtures::prism::<f64>(
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        1.0,
        tol(),
    );
    let over = |x: f64, y: f64, h: f64| p(x, y, 1.0 + h);
    let cubic = |end: (f64, f64)| {
        Part::Cubic([
            over(0.5, -0.3, 0.5 * b),
            over(0.5, -0.1, 0.5),
            over(0.5, 0.1, 0.5),
            over(0.5, end.0, end.1),
        ])
    };
    let x = Vec3::new(1.0, 0.0, 0.0);
    // The arc of radius a half in `x = 1/2`, lowest at `y`, `h` over the
    // face's plane, a sixth of a turn either side.
    let dip = |at: f64, h: f64| {
        Part::Arc(
            over(0.5, at, 0.5 + h),
            x,
            Vec3::new(0.0, 0.0, -1.0),
            0.5,
            (-1.0, 1.0),
        )
    };
    // A cubic whose middle's foot is 0.41 outside the edge, over which it
    // stands about 0.005, down to `h` over the face.
    let shallow = |h: f64| {
        Part::Cubic([
            over(0.5, -0.9, 0.02),
            over(0.5, -0.6, 0.02),
            over(0.5, -0.3, 0.02),
            over(0.5, 0.3, h),
        ])
    };
    // One that starts 0.02 up and stands 0.0125 over the edge, its middle's
    // foot 0.26 outside. It
    // crosses a fifth of a unit from the edge's middle and ends, the places
    // a near run first reads its high end at.
    let late = |h: f64| {
        Part::Cubic([
            over(0.3, -0.9, 0.02),
            over(0.3, -0.6, 0.02),
            over(0.3, 0.0, 0.02),
            over(0.3, 0.6, h),
        ])
    };
    let rows = [
        (
            "beside the edge, low",
            Part::Line(over(0.2, -0.95 * b, 0.5 * b), over(0.8, -0.95 * b, 0.5 * b)),
            0.95_f64.hypot(0.5) * b,
            Want::Clear,
        ),
        (
            "over the edge's other side, low",
            Part::Line(over(0.2, 2.0 * b, 0.5 * b), over(0.8, 2.0 * b, 0.5 * b)),
            0.5 * b,
            Want::InBand,
        ),
        (
            "low outside, up, across, down two bands over the face",
            cubic((0.3, 2.0 * b)),
            2.0 * b,
            Want::Clear,
        ),
        (
            "low outside, up, across, down half a band over the face",
            cubic((0.3, 0.5 * b)),
            0.5 * b,
            Want::InBand,
        ),
        (
            "a line from high outside down to two bands over the face",
            Part::Line(over(0.5, -0.9, 0.5), over(0.5, 0.3, 2.0 * b)),
            2.0 * b,
            Want::Clear,
        ),
        (
            "a line from high outside down to half a band over the face",
            Part::Line(over(0.5, -0.9, 0.5), over(0.5, 0.3, 0.5 * b)),
            0.5 * b,
            Want::InBand,
        ),
        (
            "a shallow curve in over the edge, two bands over the face",
            shallow(2.0 * b),
            2.0 * b,
            Want::Clear,
        ),
        (
            "a shallow curve in over the edge, half a band over the face",
            shallow(0.5 * b),
            0.5 * b,
            Want::InBand,
        ),
        (
            "a curve late in over the edge, two bands over the face",
            late(2.0 * b),
            2.0 * b,
            Want::Clear,
        ),
        (
            "a curve late in over the edge, half a band over the face",
            late(0.5 * b),
            0.5 * b,
            Want::InBand,
        ),
        (
            "low outside, up, across and out the far side, low",
            Part::Cubic([
                over(0.5, -0.3, 0.5 * b),
                over(0.5, 0.2, 0.5),
                over(0.5, 0.8, 0.5),
                over(0.5, 1.3, 0.5 * b),
            ]),
            // The far end's foot stands 0.3 off the face.
            0.3,
            Want::Clear,
        ),
        ("a dip outside", dip(-0.5, 0.5 * b), 0.0, Want::Clear),
        (
            "a dip over the face",
            dip(0.3, 0.5 * b),
            0.5 * b,
            Want::InBand,
        ),
        (
            "a point beside the edge",
            Part::Point(over(0.5, -0.95 * b, 0.5 * b)),
            0.95_f64.hypot(0.5) * b,
            Want::Clear,
        ),
        (
            "a point over the face",
            Part::Point(over(0.5, 2.0 * b, 0.5 * b)),
            0.5 * b,
            Want::InBand,
        ),
    ];
    // The dip outside: its nearest point of the face lies on the edge
    // `y = 0`, over which its arc stands; from the arc's circle in
    // `x = 1/2`, that is the edge's distance from the centre less a half.
    let mut rows = rows;
    let dip = rows
        .iter_mut()
        .find(|row| row.0 == "a dip outside")
        .unwrap();
    dip.2 = 0.5_f64.hypot(0.5 + 0.5 * b) - 0.5;
    let mut wrong = every_row(&cube.body, top_of(&cube), &rows);
    // The same once more where the part's own distance to the trim says
    // nothing, for it begins 0.95 of a band up and 0.4 out from an edge, 1.03
    // from it: out from there, up, and back in over the same edge, 0.0093
    // over it, its middle's foot outside. Its last quarter is up to 0.017
    // high. Once over each edge of the face.
    for (k, side) in ["y = 0", "x = 1", "y = 1", "x = 0"].iter().enumerate() {
        let out_and_in = |h: f64| {
            let (y, z) = ([-0.4 * b, -1.2, -0.6, 0.3], [0.95 * b, 0.03, 0.03, h]);
            Part::Cubic([0, 1, 2, 3].map(|i| match k {
                0 => over(0.3, y[i], z[i]),
                1 => over(1.0 - y[i], 0.3, z[i]),
                2 => over(0.7, 1.0 - y[i], z[i]),
                _ => over(y[i], 0.7, z[i]),
            }))
        };
        let start = 0.4_f64.hypot(0.95) * b;
        let ends = [
            (
                format!("out and in over {side}, clear"),
                2.0 * b,
                start,
                Want::Clear,
            ),
            (
                format!("out and in over {side}, near"),
                0.5 * b,
                0.5 * b,
                Want::InBand,
            ),
        ];
        for (what, h, truth, want) in ends {
            let row = (what.as_str(), out_and_in(h), truth, want);
            wrong.extend(every_row(&cube.body, top_of(&cube), &[row]));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A slot and a tongue four bands wide**: a part over the slot is not
/// placed by the face about it, nor one over the tongue by the space about
/// that. Each part is one straight piece, which its own station places, so
/// these hold the station and the refusal. They hold no stop of the trim:
/// that is `a_part_that_comes_down_over_the_face_is_not_cleared_by_where_it_began`'s,
/// whose curves no station of their own answers.
#[test]
fn a_part_over_a_slot_clears_and_one_over_a_tongue_refuses() {
    let b = band().escalate();
    let s = 2.0 * b;
    let slotted = fixtures::prism::<f64>(
        &[
            (-1.0, -1.0),
            (3.0, -1.0),
            (3.0, -s),
            (0.5, -s),
            (0.5, s),
            (3.0, s),
            (3.0, 1.0),
            (-1.0, 1.0),
        ],
        1.0,
        tol(),
    );
    let tongue = fixtures::prism::<f64>(
        &[
            (-1.0, -1.0),
            (0.5, -1.0),
            (0.5, -s),
            (3.0, -s),
            (3.0, s),
            (0.5, s),
            (0.5, 1.0),
            (-1.0, 1.0),
        ],
        1.0,
        tol(),
    );
    let along = |y: f64| Part::Line(p(0.6, y, 1.0 + 0.5 * b), p(2.9, y, 1.0 + 0.5 * b));
    let mut wrong = every_row(
        &slotted.body,
        top_of(&slotted),
        &[
            (
                "over the slot",
                along(0.0),
                2.0_f64.hypot(0.5) * b,
                Want::Clear,
            ),
            (
                "over the slot's side",
                along(4.0 * b),
                0.5 * b,
                Want::InBand,
            ),
        ],
    );
    wrong.extend(every_row(
        &tongue.body,
        top_of(&tongue),
        &[
            ("over the tongue", along(0.0), 0.5 * b, Want::InBand),
            (
                "beside the tongue",
                along(4.0 * b),
                2.0_f64.hypot(0.5) * b,
                Want::Clear,
            ),
        ],
    ));
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A lap of a closed carrier, across the chart's period and a seam.** On
/// the drum of radius 1 and height 1, whose wall is whole but for its two
/// rims and has a seam: an arc on the wall's own cylinder two bands over the
/// top rim, across the seam's line, clears, and a whole circle half a band
/// off the wall's middle refuses. On a sheet of the cylinder from `u = 0.25` to `1`: the arc the
/// long way round, from two bands past the one side to two bands short of
/// the other, clears; the short way half a band off refuses.
///
/// Red where a run is broken or placed anew at the period, or a seam is
/// read as the trim (the circle off the middle is then never placed).
#[test]
fn a_lap_of_the_carrier_is_placed_as_one_run() {
    use core::f64::consts::TAU;
    let b = band().escalate();
    let z = Vec3::new(0.0, 0.0, 1.0);
    let x = Vec3::new(1.0, 0.0, 0.0);
    // A piece beside a curved trim it runs along clears it where its own
    // bulge is under the distance between them, so its length goes as that
    // distance's root: a stretch of thirty such lengths.
    let short = 15.0 * b.sqrt();
    let ring = |h: f64, r: f64, span: (f64, f64)| Part::Arc(p(0.0, 0.0, h), z, x, r, span);
    let (drum, wall) = drum_and_wall();
    let mut wrong = every_row(
        &drum,
        wall,
        &[
            (
                "over the rim, across the seam",
                ring(1.0 + 2.0 * b, 1.0, (-short, short)),
                2.0 * b,
                Want::Clear,
            ),
            (
                "about the middle",
                ring(0.5, 1.0 + 0.5 * b, (0.3, 0.3 + TAU)),
                0.5 * b,
                Want::InBand,
            ),
        ],
    );
    let mut sheet = Body::<f64>::new();
    let (face, _) = fixtures::unit_cyl_sheet(
        &mut sheet,
        None,
        (0.25, 1.0),
        (-1.0, 1.0),
        geom_brep::FaceSense::AGAINST,
        tol(),
    );
    wrong.extend(every_row(
        &sheet,
        face,
        &[
            (
                "the long way round",
                ring(0.0, 1.0, (1.0 + 2.0 * b, 0.25 + TAU - 2.0 * b)),
                2.0 * b,
                Want::Clear,
            ),
            (
                "over the sheet",
                ring(0.0, 1.0 + 0.5 * b, (0.4, 0.8)),
                0.5 * b,
                Want::InBand,
            ),
        ],
    ));
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A cone and a sphere, whose charts have a singular point.**
/// - The cone of half angle 20° from the origin up to `z = 1`, its apex in
///   the face: an arc on its own carrier two bands past the rim clears, a
///   circle half a band off its middle refuses, and a point on the axis `1.2`
///   bands over the apex, `1.2 sin 20°` of a band from the cone all round,
///   is handed on: the carrier within the band of it holds the apex.
/// - The cone of half angle 80°: a line half a band off the other nappe of
///   the double cone, off the face, clears far from the apex and is handed
///   on where it begins nearer: the face's own nappe stands 0.79 of a band
///   from its start, and the carrier within the band of that is two pieces.
/// - The unit sphere's cap below `z = -1/2`: an arc over the north pole,
///   down to a band and a half short of the rim either side, clears; one
///   through the south pole half a band off refuses.
///
/// Red where the cone is read with no reach of its own (every row on it is
/// handed on), and where a set is placed that is not shown to be one piece
/// (the line in between the nappes then clears).
#[test]
fn parts_beside_a_cone_and_across_a_pole_are_placed() {
    use core::f64::consts::{FRAC_PI_2, FRAC_PI_6, PI, TAU};
    let b = band().escalate();
    let z = Vec3::new(0.0, 0.0, 1.0);
    let x = Vec3::new(1.0, 0.0, 0.0);
    let alpha = 20.0_f64.to_radians();
    let (cone, cap) = fixtures::cone_cap(alpha, 1.0, tol());
    // The cone's circle at slant `t` from the apex, moved `off` along the
    // outward normal.
    let circle = |t: f64, off: f64, span: (f64, f64)| {
        let (r, h) = (
            t * alpha.sin() + off * alpha.cos(),
            t * alpha.cos() - off * alpha.sin(),
        );
        Part::Arc(p(0.0, 0.0, h), z, x, r, span)
    };
    let short = (0.3, 0.3 + 30.0 * b.sqrt());
    let slant = 1.0 / alpha.cos();
    let end = (alpha.tan(), 1.0);
    let mut wrong = every_row(
        &cone,
        cap,
        &[
            (
                "past the cone's rim",
                circle(slant + 2.0 * b, 0.0, short),
                2.0 * b,
                Want::Clear,
            ),
            (
                "off the cone's middle",
                circle(0.5 * slant, 0.5 * b, (0.3, 0.3 + TAU)),
                0.5 * b,
                Want::InBand,
            ),
            (
                "from past the rim in through the wall",
                Part::Line(p(1.1 * end.0, 0.1, 1.05), p(0.95 * end.0, 0.0, 0.97)),
                0.0,
                Want::InBand,
            ),
            (
                "on the axis over the apex",
                Part::Point(p(0.0, 0.0, 1.2 * b)),
                1.2 * alpha.sin() * b,
                Want::HandedOn,
            ),
        ],
    );
    // The cone of half angle 80°: a line about half a band off the other
    // nappe of the double cone, on which the face is not, that begins a
    // tenth of a band under the apex's plane and four bands out. Its start
    // is its nearest point of the face's own nappe.
    let wide = 80.0_f64.to_radians();
    let (flat, flat_cap) = fixtures::cone_cap(wide, 1.0, tol());
    let own = |out: f64, under: f64| (out * wide.cos() + under * wide.sin()) * b;
    let under = |a: (f64, f64), c: (f64, f64)| {
        Part::Line(p(a.0 * b, 0.0, -a.1 * b), p(c.0 * b, 0.0, -c.1 * b))
    };
    wrong.extend(every_row(
        &flat,
        flat_cap,
        &[
            (
                "in between the two nappes",
                under((4.0, 0.1), (20.0, 3.0)),
                own(4.0, 0.1),
                Want::HandedOn,
            ),
            (
                "along the other nappe",
                under((20.0, 3.0), (40.0, 6.5)),
                own(20.0, 3.0),
                Want::Clear,
            ),
        ],
    ));
    let (ball, south) = fixtures::sphere_cap(-0.5, tol());
    // The meridian circle in `y = 0`, its angle from the north pole.
    let meridian = |r: f64, span: (f64, f64)| {
        Part::Arc(p(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), z, r, span)
    };
    let rim = FRAC_PI_2 + FRAC_PI_6 - 1.5 * b;
    wrong.extend(every_row(
        &ball,
        south,
        &[
            (
                "over the north pole",
                meridian(1.0, (-rim, rim)),
                1.5 * b,
                Want::Clear,
            ),
            (
                "through the south pole",
                meridian(1.0 + 0.5 * b, (PI - 0.5, PI + 0.5)),
                0.5 * b,
                Want::InBand,
            ),
        ],
    ));
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The unit cube's top face, its plane lifted `1.5ε` off its edges, and the
/// lifted plane's height: no edge is shown within `ε` of the face, so its
/// trim has no error of its own and every stop of it is read at the band.
fn top_off_its_edges() -> (Body<f64>, FaceKey, f64) {
    let height = 1.0 + 1.5 * band().zero();
    let mut cube = fixtures::geometric_cube::<f64>(tol()).body;
    let (top, frame) = cube
        .faces()
        .find_map(|(k, _)| match *cube.face(k).unwrap().surface().unwrap() {
            geom::Surface::Plane { frame }
                if frame.axis_unit().get().z.abs() > 0.5
                    && (frame.origin().z - 1.0).abs() < 1e-12 =>
            {
                Some((k, frame))
            }
            _ => None,
        })
        .unwrap();
    let o = frame.origin();
    let lifted = geom::Frame::new(p(o.x, o.y, height), frame.axis(), frame.u_ref());
    cube.set_face_surface_unvouched_for_tests(
        top,
        crate::construction::FaceSurface::New {
            surface: geom::Surface::Plane { frame: lifted },
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    (cube, top, height)
}

/// **A trim with no error of its own is cleared at the band**
/// ([`top_off_its_edges`]): a line
/// over the top's plane by half a band with its feet 0.95 of a band outside
/// the edge stands past the band and is handed on, its feet within the band
/// of a stop; so is one that starts half outside, whose station the door
/// places; with its feet two bands outside a line clears.
///
/// Red where such a stop is read at no error: the second is then cleared by
/// a trim whose own place is not known so finely; and where the part's own
/// distance to the trim is taken for its projection's.
#[test]
fn a_trim_with_no_error_of_its_own_is_cleared_at_the_band() {
    let b = band().escalate();
    let (cube, top, height) = top_off_its_edges();
    let over = |x: f64, y: f64| p(x, y, height + 0.5 * b);
    let beside = |f: f64| Part::Line(over(0.2, -f * b), over(0.8, -f * b));
    let wrong = every_row(
        &cube,
        top,
        &[
            (
                "0.95 of a band out",
                beside(0.95),
                0.95_f64.hypot(0.5) * b,
                Want::HandedOn,
            ),
            (
                "from half out to 0.95 of a band out",
                Part::Line(over(0.5, -0.5), over(0.5, -0.95 * b)),
                0.95_f64.hypot(0.5) * b,
                Want::HandedOn,
            ),
            (
                "two bands out",
                beside(2.0),
                2.0_f64.hypot(0.5) * b,
                Want::Clear,
            ),
        ],
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A circle on the face's own carrier, far from the face, costs next to
/// nothing.** Its distance to the carrier is nothing all along, so only the
/// face's trim parts it from the face. The rim of a wall beside it on the
/// same cylinder, half a unit past the drum's top; and a whole tube circle
/// of the ring torus `R = 2, r = 1/2`, a fifth of a radian and two fifths
/// past the side of a patch of it. Each beside one that runs half a band off
/// the face, which refuses.
///
/// At rest the face's window clears both, and the face's door is asked
/// nothing. Turned, the windows overlap and the feet clear them: the door's
/// asks are counted, one or two a piece and one a station.
///
/// Red where the window is not read before the boundary (asks at rest), and
/// where a circle is cut into pieces shorter than its distance to the trim
/// is wide.
#[test]
fn a_circle_on_the_faces_own_carrier_far_from_it_clears_in_a_few_pieces() {
    use core::f64::consts::TAU;
    let b = band().escalate();
    let z = Vec3::new(0.0, 0.0, 1.0);
    let x = Vec3::new(1.0, 0.0, 0.0);
    let (drum, wall) = drum_and_wall();
    let ring = |h: f64, r: f64| Part::Arc(p(0.0, 0.0, h), z, x, r, (0.3, 0.3 + TAU));
    let (major, minor, side) = (2.0, 0.5, ELBOW_SIDE);
    let (elbow, patch) = elbow();
    // The tube's circle of radius `r` at azimuth `u`. Past the patch's side
    // by `d` it stands at least `(R − r) sin d` from it, every azimuth of the
    // patch being within a half turn of `u`.
    let tube = |u: f64, r: f64| {
        let out = Vec3::new(u.cos(), u.sin(), 0.0);
        Part::Arc(
            Point3::origin() + out * major,
            out.cross(z),
            out,
            r,
            (0.3, 0.3 + TAU),
        )
    };
    let mut wrong = Vec::new();
    for (what, body, face, part, clear) in [
        ("past the drum's top", &drum, wall, ring(1.5, 1.0), true),
        (
            "about the drum",
            &drum,
            wall,
            ring(0.5, 1.0 + 0.5 * b),
            false,
        ),
        (
            "a fifth past the elbow's side",
            &elbow,
            patch,
            tube(side + 0.2, minor),
            true,
        ),
        (
            "two fifths past the elbow's side",
            &elbow,
            patch,
            tube(side + 0.4, minor),
            true,
        ),
        (
            "about the elbow",
            &elbow,
            patch,
            tube(1.0, minor + 0.5 * b),
            false,
        ),
    ] {
        for (pose, motion) in &poses() {
            let moved = crate::transform_rigid(body, motion).unwrap();
            let PosedPart::Edge(edge) = part.at(motion) else {
                unreachable!("each part is an arc")
            };
            let mut asks = 0u32;
            let got = on_body(&moved, face, None, band(), |w, keyed, regions| {
                let mut counted = |of: &super::FaceRead<'_>, ask| {
                    asks += 1;
                    (regions.read)(of, ask)
                };
                let mut regions = Regions { read: &mut counted };
                distance_to_face(&PartAt::Edge(&edge), w, keyed, &mut regions, band())
            });
            println!("{what}, {pose}: {asks} asks, {got:?}");
            let right = match got {
                Read::Clear => clear && asks <= if *pose == "at rest" { 0 } else { 100 },
                Read::InBand(_) => !clear,
                _ => false,
            };
            if !right {
                wrong.push(format!("{what}, {pose}: {got:?} in {asks} asks"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **Feet clear of the trim where the carrier points about the part are
/// not.** Beside a corner of a face whose trim is known to the band
/// ([`top_off_its_edges`]), an arc 0.9 of a band over its plane, whose feet
/// pass 1.1 bands outside the corner: 1.42 bands from the face. The carrier
/// points within 0.9 of a band of it come within the band of the corner, so
/// only the box of its feet clears there. Red where the box is not read.
#[test]
fn feet_a_band_off_a_corner_are_read_by_their_box() {
    let b = band().escalate();
    let (cube, top, height) = top_off_its_edges();
    let out = Vec3::new(-1.0, -1.0, 0.0).normalize();
    let arc = Part::Arc(
        p(0.0, 0.0, height + 0.9 * b) + out * (0.5 + 1.1 * b),
        Vec3::new(0.0, 0.0, 1.0),
        -out,
        0.5,
        (-0.3, 0.4),
    );
    let truth = 0.9_f64.hypot(1.1) * b;
    let wrong = every_row(&cube, top, &[("past the corner", arc, truth, Want::Clear)]);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The ring torus `R = 2e-2, r = 5e-3`'s patch, and an arc of its tube circle
/// `gap` past the patch's side and `off` out from the carrier, over `span`.
fn tube_arc(gap: f64, off: f64, span: (f64, f64)) -> (Body<f64>, FaceKey, Part) {
    let (long, thin) = (2e-2, 5e-3);
    let z = Vec3::new(0.0, 0.0, 1.0);
    let (wall, patch) = crate::boxes::tests::torus_wall(
        Point3::origin(),
        z,
        Vec3::new(1.0, 0.0, 0.0),
        long,
        thin,
        (0.3, ELBOW_SIDE),
        (-1.0, 1.0),
    );
    let u = ELBOW_SIDE + gap / (long + 0.5 * thin);
    let out = Vec3::new(u.cos(), u.sin(), 0.0);
    let arc = Part::Arc(
        Point3::origin() + out * long,
        out.cross(z),
        out,
        thin + off,
        span,
    );
    (wall, patch, arc)
}

/// **A part on the face's own carrier is read whole, however long.** A tube
/// circle's arc two hundred bands past a patch's side, on the carrier: one
/// piece holds it, where its reach read by its length is thousands of times
/// what it stands off the carrier. Red where the part is cut before it is
/// read against the carrier all along, and where that reading is not handed
/// to the set that is cleared.
#[test]
fn a_part_on_the_carrier_clears_in_one_piece() {
    let (wall, patch, beside) = tube_arc(200.0 * band().escalate(), 0.0, (-0.9, 0.9));
    let [_, (_, turned)] = poses();
    let got = read(&wall, patch, &beside, &turned);
    assert!(
        matches!(
            (&got.feet, &got.whole),
            (Some(Read::Clear), Some(Read::Clear))
        ) && got.asks <= 6,
        "{:?} in {} asks, {:?} whole",
        got.feet,
        got.asks,
        got.whole
    );
}

/// **So is one a hair past the band from a trim known only to the band.** The
/// patch's carrier is lifted `1.5ε` off its edges, so every stop is read at
/// the band, and a tube circle's arc on the lifted carrier passes 1.05 bands
/// from its side. Its set clears only at a fifteenth of a band or thinner. Red
/// where the part is read against its carrier no closer than ε: it is then
/// cut to pieces that short. (At an ε of 1e-6 the arc is short enough to
/// clear whole either way.)
#[test]
fn a_part_on_the_carrier_is_read_as_close_as_its_trim_stands() {
    let lift = 1.5 * band().zero();
    let (mut wall, patch, beside) = tube_arc(1.05 * band().escalate(), lift, (-0.01, 0.01));
    let sense = wall.get_face(patch).unwrap().sense;
    let geom::Surface::Torus { frame, ring } = *wall.face(patch).unwrap().surface().unwrap() else {
        unreachable!("the wall is a torus's")
    };
    let lifted = geom::RingTorus::fixture(ring.major_radius(), ring.minor_radius() + lift, tol());
    wall.set_face_surface_unvouched_for_tests(
        patch,
        crate::construction::FaceSurface::New {
            surface: geom::Surface::Torus {
                frame,
                ring: lifted,
            },
            sense,
        },
    )
    .unwrap();
    let [_, (_, turned)] = poses();
    let got = read(&wall, patch, &beside, &turned);
    assert!(
        matches!(got.feet, Some(Read::Clear)) && got.asks <= 6,
        "{:?} in {} asks",
        got.feet,
        got.asks
    );
}

/// **A trim just past the band asks no closer of a part than its set needs.**
/// A tube circle's arc half of ε off the patch's carrier, whose trim stands
/// about a third of ε past the band. The trim's stops carry certified errors,
/// so a set as thick as ε clears them. Red where the part is asked at once to
/// lie as close as a stop read at the band would need: it does not, and is
/// cut.
#[test]
fn a_part_near_its_carrier_is_read_whole_beside_a_trim_just_past_the_band() {
    let half = 0.5 * band().zero();
    let (wall, patch, beside) = tube_arc(1.02 * band().escalate(), half, (-0.01, 0.01));
    let [_, (_, turned)] = poses();
    let got = read(&wall, patch, &beside, &turned);
    assert!(
        matches!(got.feet, Some(Read::Clear)) && got.asks <= 6,
        "{:?} in {} asks",
        got.feet,
        got.asks
    );
}

/// **What is held of a part on its carrier is no less than it stands off
/// it** ([`super::on_the_carrier`]), and no more than the band asked, but for
/// the curvature: a line over a plane, and circles off a cylinder, a sphere
/// and a ring torus, each at nine tenths of ε, and a circle 1.01 ε inside a
/// cylinder of thirty, which the reading's residual puts within ε. Red where
/// the bound is taken as less, and for the last where it is taken as the band
/// asked.
#[test]
fn what_is_held_of_a_part_on_its_carrier_is_no_less_than_it_stands_off() {
    use geom::Surface;
    let eps = band().zero();
    let z = Vec3::new(0.0, 0.0, 1.0);
    let x = Vec3::new(1.0, 0.0, 0.0);
    let frame = geom::Frame::new(Point3::origin(), z, x);
    let near = 0.9 * eps;
    let cylinder = |r: f64| Surface::Cylinder {
        frame,
        radius: geom::Radius::fixture(r, tol()),
    };
    let ring = |r: f64| Part::Arc(p(0.0, 0.0, 0.0), z, x, r, (0.1, 2.0));
    let thin = 30.0 * eps;
    let rows = [
        (
            "a line over a plane",
            Surface::Plane { frame },
            Part::Line(p(0.0, 0.0, near), p(1.0, 0.0, near)),
            near,
        ),
        ("outside a cylinder", cylinder(1.0), ring(1.0 + near), near),
        ("inside a cylinder", cylinder(1.0), ring(1.0 - near), near),
        (
            "inside a sphere",
            Surface::Sphere {
                frame,
                radius: geom::Radius::fixture(1.0, tol()),
            },
            ring(1.0 - near),
            near,
        ),
        (
            "out from a torus's tube circle",
            Surface::Torus {
                frame,
                ring: geom::RingTorus::fixture(2.0, 0.5, tol()),
            },
            Part::Arc(
                p(2.0, 0.0, 0.0),
                -Vec3::new(0.0, 1.0, 0.0),
                x,
                0.5 + near,
                (0.1, 2.0),
            ),
            near,
        ),
        (
            "inside a thin cylinder",
            cylinder(thin),
            ring(thin - 1.01 * eps),
            1.01 * eps,
        ),
    ];
    for (what, surface, part, stands) in rows {
        let surface = geom_core::scalar_map::Reads::read_brackets(&surface);
        let PosedPart::Edge(edge) = part.at(&RigidMotion::identity()) else {
            unreachable!("each part is an edge")
        };
        let held = super::on_the_carrier(&PartAt::Edge(&edge), &surface, eps);
        assert!(
            held.is_some_and(|off| stands * (1.0 - 1e-3) <= off && off < 1.1 * eps),
            "{what}: {held:?} held, {stands:e} off"
        );
    }
}

/// **An edge that leaves a curved trim along the carrier is read in pieces
/// that grow as it goes.** A tube circle of a thin bent rod, the ring torus
/// `R = 1e-2, r = 1e-4`, on it, from 1.09 bands past a patch's side. The
/// part's own distance to the trim is 1.09 bands all along it, and clears
/// only a piece whose reach reads less than that, hundreds of them. Red where the part is read to its end by that distance before the
/// stops are asked: the face's door is then asked of each.
#[test]
fn an_edge_leaving_a_trim_along_the_carrier_is_read_in_growing_pieces() {
    let gap = 1.09 * band().escalate();
    let (long, thin) = (1e-2, 1e-4);
    let (rod, patch) = crate::boxes::tests::torus_wall(
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
        long,
        thin,
        (0.3, ELBOW_SIDE),
        (-1.0, 1.0),
    );
    // Half a band out, so it is not on the carrier.
    let off = 0.5 * band().escalate();
    let out = Vec3::new(1.0_f64.cos(), 1.0_f64.sin(), 0.0);
    let leaving = Part::Arc(
        Point3::origin() + out * long,
        out.cross(Vec3::new(0.0, 0.0, 1.0)),
        out,
        thin + off,
        (1.0 + gap / thin, 3.0),
    );
    for (pose, motion) in &poses() {
        let got = read(&rod, patch, &leaving, motion);
        assert!(
            matches!(got.feet, Some(Read::Clear)) && got.asks <= 150,
            "{pose}: {:?} in {} asks",
            got.feet,
            got.asks
        );
    }
}

/// **A straight part beside a plane is cleared by the part's own distance to
/// the trim**, less how far it stands off the plane: a segment three tenths
/// past the side of the unit cube's top and half a band over its plane, all of
/// whose sets clear with no stop read. Red where nothing is taken as known
/// of the segment's projection.
#[test]
fn a_straight_part_far_past_a_planes_trim_reads_no_stop() {
    let cube = fixtures::prism::<f64>(
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        1.0,
        tol(),
    );
    let up = 1.0 + 0.5 * band().escalate();
    let past = Part::Line(p(0.1, -0.3, up), p(0.9, -0.3, up));
    for (pose, motion) in &poses() {
        let got = read(&cube.body, top_of(&cube), &past, motion);
        assert!(
            matches!(got.feet, Some(Read::Clear)) && got.asks > 0 && got.by_stops == 0,
            "{pose}: {:?} in {} asks, {} sets by their stops",
            got.feet,
            got.asks,
            got.by_stops
        );
    }
}

/// **A part that takes a thousand pieces is read to its end.** An arc of a
/// tube circle of the ring torus `R = 2e-3, r = 5e-4`, 65 nanometres past the
/// side of a patch of it and beside it all along: a piece clears only where it
/// bulges by less than that. The cells do not decide it. Red where the part
/// is handed on after some hundreds of pieces.
#[test]
fn a_part_of_a_thousand_pieces_is_read_to_its_end() {
    let (long, thin, gap) = (2e-3, 5e-4, 6.5e-8);
    if gap < 2.0 * band().escalate() {
        return test_utils::vacuity::stood_down("eps above 3e-9", "the part of a thousand pieces");
    }
    let z = Vec3::new(0.0, 0.0, 1.0);
    let (wall, patch) = crate::boxes::tests::torus_wall(
        Point3::origin(),
        z,
        Vec3::new(1.0, 0.0, 0.0),
        long,
        thin,
        (0.3, ELBOW_SIDE),
        (-1.0, 1.0),
    );
    let u = ELBOW_SIDE + gap / (long + 0.5 * thin);
    let out = Vec3::new(u.cos(), u.sin(), 0.0);
    let beside = Part::Arc(
        Point3::origin() + out * long,
        out.cross(z),
        out,
        thin + 0.5 * band().escalate(),
        (-0.9, 0.9),
    );
    let [_, (_, turned)] = poses();
    let got = read(&wall, patch, &beside, &turned);
    assert!(
        matches!(
            (&got.feet, &got.whole),
            (Some(Read::Clear), Some(Read::Clear))
        ) && got.asks > 256,
        "{:?} in {} asks, {:?} whole",
        got.feet,
        got.asks,
        got.whole
    );
}

/// **A part over the face that takes two thousand pieces is read to its
/// end.** An arc over the patch of a ring torus two hundred thousand bands by
/// fifty thousand, two bands inside its side and 1.015 bands off it: its
/// pieces clear the side and are then read against the face, cut again until
/// each stands past the band. Red where a piece pays for that beside what
/// clearing it cost, and the part is handed on.
#[test]
fn a_part_over_the_face_is_read_to_its_end_at_one_price() {
    let b = band().escalate();
    // In bands, so the count of pieces is one at every ε.
    let (long, thin, gap) = (2e5 * b, 5e4 * b, 2.0 * b);
    let z = Vec3::new(0.0, 0.0, 1.0);
    let (wall, patch) = crate::boxes::tests::torus_wall(
        Point3::origin(),
        z,
        Vec3::new(1.0, 0.0, 0.0),
        long,
        thin,
        (0.3, ELBOW_SIDE),
        (-1.0, 1.0),
    );
    let u = ELBOW_SIDE - gap / (long + 0.5 * thin);
    let out = Vec3::new(u.cos(), u.sin(), 0.0);
    // Its centre is moved in, so its ends stand off more than its middle.
    let (off, inward) = (1.0154 * b, 2.08 * b);
    let over = Part::Arc(
        Point3::origin() + out * (long - inward),
        out.cross(z),
        out,
        thin + off + inward,
        (-0.2, 0.2),
    );
    let [_, (_, turned)] = poses();
    let got = read(&wall, patch, &over, &turned);
    assert!(
        matches!(
            (&got.feet, &got.whole),
            (Some(Read::Clear), Some(Read::Clear))
        ),
        "{:?} in {} asks, {:?} whole",
        got.feet,
        got.asks,
        got.whole
    );
}

/// **A part that would take more pieces than are read is handed on early.**
/// A whole circle half a band out from a tube circle of the ring torus
/// `R = 2, r = 1/2`, two microns past the side of a patch of it: a piece of it
/// clears only where it bulges by less than that, some thousands of them
/// along the third of it beside the patch. Red where the reading does not look ahead
/// ([`super::will_fit`]): the face's door is then asked of every piece it
/// may read.
#[test]
fn a_part_of_too_many_pieces_is_handed_on_by_its_first_few() {
    use core::f64::consts::TAU;
    let b = band().escalate();
    let z = Vec3::new(0.0, 0.0, 1.0);
    let (elbow, patch) = elbow();
    let gap = 2e-6;
    if gap < 2.0 * b {
        return test_utils::vacuity::stood_down("eps above 1e-7", "the part of too many pieces");
    }
    let past = gap / 1.5;
    let u = ELBOW_SIDE + past;
    let out = Vec3::new(u.cos(), u.sin(), 0.0);
    let tube = Part::Arc(
        Point3::origin() + out * 2.0,
        out.cross(z),
        out,
        0.5 + 0.5 * b,
        (0.3, 0.3 + TAU),
    );
    let [_, (_, turned)] = poses();
    let got = read(&elbow, patch, &tube, &turned);
    assert!(
        got.feet.is_none() && (20..=200).contains(&got.asks),
        "{:?} in {} asks",
        got.feet,
        got.asks
    );
}

/// The azimuth of the elbow's far side.
const ELBOW_SIDE: f64 = 1.8;

/// A patch of the ring torus `R = 2, r = 1/2` about `z`, its outer side.
fn elbow() -> (Body<f64>, FaceKey) {
    crate::boxes::tests::torus_wall(
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
        2.0,
        0.5,
        (0.3, ELBOW_SIDE),
        (-1.0, 1.0),
    )
}
