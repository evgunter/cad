//! **A spline that runs round a cylinder is cut where it stands in any turn
//! of the wall's chart** (geom-brep's C4): a pin whose one seam winds about
//! it takes every op that cuts, joins or mirrors that seam, and the parts'
//! volumes are the closed form's and sum to the pin's.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};
use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, PeriodicNurbs3};
use geom_brep::{EdgeCurveSpec, EdgeDescription, EdgeDescriptionSpec, Pcurve, StatedCurve};
use geom_core::spline::KnotVector;
use geom_core::{Arc2, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::test_support::{brick, finished};
use sweep::{Extrusion, extrude};
use topo::construction::{Construct, FaceSurface, MefSite};
use topo::{AtRestBody, Body, BooleanResult, EdgeKey, Reflection, mirror_body};

const R: f64 = 0.5;
const H: f64 = 1.2;

/// One turn of the cylinder of radius [`R`] about `z` from the angle `from`,
/// left- or right-handed, rising over its height as it goes or falling: one
/// exact rational span of degree 6 over `[0, 1]`.
fn round(from: f64, right: bool, rises: bool) -> Curve3<f64> {
    let hand = if right { 1.0 } else { -1.0 };
    let (s, c) = from.sin_cos();
    let ring = [
        (1.0, 0.0, 1.0),
        (1.0, 2.0, 2.0 / 3.0),
        (-1.0, 1.5, 16.0 / 15.0),
        (-21.0 / 11.0, 0.0, 1.1),
        (-1.0, -1.5, 16.0 / 15.0),
        (1.0, -2.0, 2.0 / 3.0),
        (1.0, 0.0, 1.0),
    ];
    let at = |(i, (x, y, _)): (usize, (f64, f64, f64))| {
        let (x, y, h) = (R * x, R * hand * y, H * i as f64 / 6.0);
        Point3::new(c * x - s * y, s * x + c * y, if rises { h } else { H - h })
    };
    let net = NurbsCurve3::new(
        KnotVector::clamped([[0.0; 7], [1.0; 7]].concat(), 6).unwrap(),
        ring.into_iter().enumerate().map(at).collect(),
        ring.map(|(_, _, w)| w).to_vec(),
    );
    Curve3::Nurbs(Arc::new(net.unwrap()))
}

/// The pin of radius [`R`] and height [`H`] whose one seam is the ruling at
/// the angle `from`, and that seam.
fn straight(from: f64) -> (Body<f64>, EdgeKey) {
    let tol = Tol::witness();
    let centre = Point2::new(0.0, 0.0);
    let disc = RawLoop::new([(
        centre + Vec2::new(from.cos(), from.sin()) * R,
        Segment::Arc(Arc2 {
            centre,
            radius: R,
            sweep: TAU,
        }),
    )]);
    let disc = Profile::new(SketchPlane::xy(), vec![disc]);
    let disc = disc.validate(tol).unwrap();
    let built = extrude(&disc, Extrusion::Vector(Vec3::new(0.0, 0.0, H)), tol).unwrap();
    let seam = built.walls[0][0].strut;
    (built.body.into_body(), seam)
}

/// The wall that an edge states itself on.
fn wall_of(body: &Body<f64>, edge: EdgeKey) -> geom_brep::SurfaceKey {
    let held = body.edge(edge).unwrap().certified().unwrap();
    let EdgeDescription::Chart(chart) = held.description() else {
        panic!("the seam is a curve of the wall")
    };
    chart.surface
}

/// The pin of [`straight`] with its seam laid along [`round`].
fn pin(from: f64, right: bool) -> (Body<f64>, EdgeKey) {
    let tol = Tol::witness();
    let (mut body, seam) = straight(from);
    let surface = wall_of(&body, seam);
    let strut = body.edge(seam).unwrap().certified().unwrap();
    let up = strut.carrier().eval(strut.params().0).z.abs() < 0.5 * H;
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::wrap(surface),
        carrier: StatedCurve::new(round(from, right, up)),
        param_start: 0.0,
        param_end: 1.0,
    };
    body.set_edge_curve(seam, spec, tol).unwrap();
    (body, seam)
}

fn volume(what: &str, body: &AtRestBody<f64>, want: f64) {
    let tol = Tol::witness();
    let read = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap_or_else(|e| panic!("{what}: {e:?}"))
        .enclosure;
    assert!(
        (read.volume - want).abs() <= read.volume_pad + 1e-9,
        "{what}: {} ± {:e} against {want}",
        read.volume,
        read.volume_pad
    );
}

fn built(what: &str, out: Result<BooleanResult<f64>, topo::BooleanError>) -> AtRestBody<f64> {
    match out {
        Ok(BooleanResult::Body(b)) => b.body,
        Ok(other) => panic!("{what}: {other:?}"),
        Err(e) => panic!("{what}: {e:?}"),
    }
}

/// `tool` met with the pin and taken from it: `want` and the rest.
fn cut(
    what: &str,
    body: &AtRestBody<f64>,
    tool: &AtRestBody<f64>,
    want: f64,
) -> [AtRestBody<f64>; 2] {
    let tol = Tol::witness();
    let met = built(what, topo::intersect(body, tool, tol));
    volume(&format!("{what}, met"), &met, want);
    let less = built(what, topo::subtract(body, tool, tol));
    volume(&format!("{what}, taken"), &less, PI * R * R * H - want);
    [met, less]
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    let tol = Tol::witness();
    finished("a block", brick::<f64>(x, y, z, tol), tol)
}

/// **A slab across the pin**, near either end of its seam and about the
/// middle, so that a piece of the seam stands a turn from the whole at its
/// start, at its end and at neither: both parts hold their closed form, and
/// united they are the pin again.
#[test]
fn a_slab_cuts_a_turning_seam_wherever_it_stands() {
    let tol = Tol::witness();
    for (right, z) in [
        (true, (0.15, 0.3)),
        (false, (0.9, 1.05)),
        (true, (0.5, 0.8)),
    ] {
        let what = format!("right {right}, {z:?}");
        let whole = finished(&what, pin(0.3, right).0, tol);
        let slab = block((-1.0, 1.0), (-1.0, 1.0), z);
        let [met, less] = cut(&what, &whole, &slab, PI * R * R * (z.1 - z.0));
        let back = built(&what, topo::union(&met, &less, tol));
        volume(&format!("{what}, united"), &back, PI * R * R * H);
    }
}

/// **A block that takes half the pin, along it**: the seam ends each piece on
/// a ruling, and the wall's loop turns where the seam does.
#[test]
fn a_block_along_the_pin_cuts_its_turning_seam() {
    let half = block((0.0, 1.0), (-1.0, 1.0), (-1.0, 2.0));
    for (from, right) in [(5.69, true), (2.47, false)] {
        let whole = finished("a pin", pin(from, right).0, Tol::witness());
        cut(
            &format!("right {right}"),
            &whole,
            &half,
            PI * R * R * H / 2.0,
        );
    }
}

/// **A piece of a cut seam is cut again**: each part of the first cut, by a
/// second slab, from a piece whose image was placed for it.
#[test]
fn a_cut_seams_pieces_are_cut_again() {
    let tol = Tol::witness();
    let whole = finished("a pin", pin(2.0, true).0, tol);
    let wide = |z| block((-1.0, 1.0), (-1.0, 1.0), z);
    let lower = built("lower", topo::intersect(&whole, &wide((-1.0, 0.7)), tol));
    let slab = wide((0.2, 0.4));
    let met = built("again", topo::intersect(&lower, &slab, tol));
    volume("again, met", &met, PI * R * R * 0.2);
    let less = built("again", topo::subtract(&lower, &slab, tol));
    volume("again, taken", &less, PI * R * R * 0.5);
}

/// **An edge splits anywhere along it, and its pieces again**, each piece's
/// image in its own turn: a whole number of turns from the seam's.
#[test]
fn a_turning_seam_splits_at_every_place_in_turn() {
    for right in [true, false] {
        let (mut body, seam) = pin(5.5, right);
        let parent = image(&body, seam);
        let mut edges = vec![seam];
        for t in [0.5, 0.2, 0.8, 0.1, 0.35, 0.65, 0.95] {
            let holds = |&&e: &&EdgeKey| {
                let (a, b) = body.edge(e).unwrap().certified().unwrap().params();
                a < t && t < b
            };
            let edge = *edges.iter().find(holds).unwrap();
            let split = body
                .split_edge(edge, t, Tol::witness())
                .unwrap_or_else(|e| panic!("right {right} at {t}: {e:?}"));
            edges.push(split.new_edge);
        }
        let mut turned = 0;
        for &edge in &edges {
            let (a, b) = body.edge(edge).unwrap().certified().unwrap().params();
            let t = f64::midpoint(a, b);
            let off = image(&body, edge).eval(t) - parent.eval(t);
            let turns = off.x / TAU;
            assert!(
                (turns - turns.round()).abs() < 1e-12 && off.y.abs() < 1e-12,
                "right {right} over [{a}, {b}]: {off:?}"
            );
            turned += usize::from(turns.round() != 0.0);
        }
        assert!(turned > 0 && turned < edges.len(), "{turned}");
    }
}

/// A pin whose wall is parted by one loop round it: a periodic cubic with no
/// start, but for the vertex it is an edge at. A body in construction, since
/// the gate at rest asks for the two parts as one face; a mirror takes it.
fn looped(from: f64) -> Body<f64> {
    let tol = Tol::witness();
    let (mut body, strut) = straight(from);
    let (a, b) = body.edge(strut).unwrap().certified().unwrap().params();
    let cut = body.split_edge(strut, f64::midpoint(a, b), tol).unwrap();
    // An interpolant's miss is `h⁴/384` of the radius, a tenth of the band.
    let n = (TAU / (38.4 * tol.eps()).powf(0.25)).ceil();
    let points: Vec<_> = (0..n as u32)
        .map(|i| {
            let round = TAU * f64::from(i) / n;
            let (s, c) = (from + round).sin_cos();
            Point3::new(R * c, R * s, 0.5 * H + 0.1 * round.sin())
        })
        .collect();
    let ring = Arc::new(PeriodicNurbs3::interpolate(&points).unwrap());
    let ends: Vec<_> = body
        .half_edges()
        .filter(|(_, h)| h.start == cut.vertex)
        .map(|(k, _)| k)
        .collect();
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::wrap(wall_of(&body, strut)),
        carrier: StatedCurve::new(Curve3::Periodic(ring)),
        param_start: 0.0,
        param_end: 1.0,
    };
    let site = MefSite::Chords {
        he1: ends[1],
        he2: ends[0],
    };
    body.mef(site, spec, FaceSurface::Inherit, tol).unwrap();
    body
}

/// **A mirrored seam states the image its span places**: the reflection turns
/// a chart's angle about, out of its window, and every edge of the mirrored
/// pin certifies again on what it states, over a clamped seam and over a loop
/// with no start.
#[test]
fn a_mirrored_seam_states_its_image_in_its_own_turn() {
    let tol = Tol::witness();
    let across = Reflection::across(Point3::new(0.1, -0.2, 0.3), Vec3::new(1.0, 2.0, 3.0), tol);
    let across = across.unwrap();
    for (what, body, at_rest) in [
        ("a turning seam", pin(0.3, true).0, true),
        ("a turning seam, left-handed", pin(2.0, false).0, true),
        ("a loop", looped(0.3), false),
        ("a loop further round", looped(2.0), false),
    ] {
        let mut image =
            mirror_body(&body, &across, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let edges: Vec<_> = image.edges().map(|(k, _)| k).collect();
        for edge in edges {
            let spec = image
                .edge(edge)
                .unwrap()
                .certified()
                .unwrap()
                .restated_spec();
            image
                .set_edge_curve(edge, spec, tol)
                .unwrap_or_else(|e| panic!("{what}, {edge:?}: {e:?}"));
        }
        if at_rest {
            volume(what, &finished(what, image, tol), PI * R * R * H);
        }
    }
}

/// The image an edge states on the wall.
fn image(body: &Body<f64>, edge: EdgeKey) -> Pcurve<f64> {
    let curve = body.edge(edge).unwrap().certified().unwrap();
    let EdgeDescription::Chart(chart) = curve.description() else {
        panic!("the seam is a curve of the wall")
    };
    (*chart.pcurve).clone()
}

/// `body` is refused at rest for `n` vertices that join, and for nothing else.
fn joins_at_rest(what: &str, body: Body<f64>, n: usize) {
    let Err(refused) = topo::finish(topo::Built::of(body), Tol::witness()) else {
        panic!("{what}: it finishes")
    };
    let named = |e: &_| matches!(e, topo::ValidationError::JoinableVertexAtRest { .. });
    assert!(refused.iter().all(named), "{what}: {refused:?}");
    assert_eq!(refused.iter().count(), n, "{what}");
}

/// **A turning seam split at a vertex that nothing else meets joins back**,
/// split once and split again: its pieces are one statement of one carrier, so
/// the check at rest names the vertex as one that joins, and the join gives
/// back the seam's own carrier and interval.
#[test]
fn a_split_turning_seam_joins_back() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    for (from, right) in [(0.3, true), (5.5, false)] {
        for cuts in [&[0.5][..], &[0.35, 0.8]] {
            let what = format!("from {from}, right {right}, at {cuts:?}");
            let (mut body, seam) = pin(from, right);
            let (cells, mut at, mut split) = (body.edges().count(), 0.0, vec![]);
            let mut edge = seam;
            for &t in cuts {
                let holds = body.edge(edge).unwrap().certified().unwrap().params();
                assert!(at < t && holds.0 < t && t < holds.1, "{what}");
                let cut = body.split_edge(edge, t, tol).unwrap();
                split.push(cut.vertex);
                edge = cut.new_edge;
                at = t;
            }
            let named = topo::joinable_vertices(&body, band).unwrap();
            assert_eq!(named, split, "{what}");
            joins_at_rest(&what, body.clone(), split.len());
            assert_eq!(
                body.join_edges(band, tol).unwrap().len(),
                cuts.len(),
                "{what}"
            );
            assert_eq!(body.edges().count(), cells, "{what}");
            let held = body.edges().find_map(|(e, _)| {
                let held = body.edge(e)?.certified()?;
                matches!(held.carrier(), Curve3::Nurbs(_)).then(|| held.params())
            });
            assert_eq!(held, Some((0.0, 1.0)), "{what}");
            volume(&what, &finished(&what, body, tol), PI * R * R * H);
        }
    }
}

/// **A ruling seam that a spline carries on refuses**: the upper half of the
/// seam is restated as a spline along the same ruling, so the two halves are
/// one line and are stated apart. The join cannot run one on over the other,
/// and says so. The check at rest names the vertex.
#[test]
fn a_ruling_that_a_spline_carries_on_refuses_to_join() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let (mut body, seam) = straight(0.3);
    let surface = wall_of(&body, seam);
    let (a, b) = body.edge(seam).unwrap().certified().unwrap().params();
    let cut = body.split_edge(seam, f64::midpoint(a, b), tol).unwrap();
    let held = body.edge(cut.new_edge).unwrap().certified().unwrap();
    let ends = [held.params().0, held.params().1].map(|t| held.carrier().eval(t));
    let knots = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let line = NurbsCurve3::new(knots, ends.to_vec(), vec![1.0; 2]).unwrap();
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::wrap(surface),
        carrier: StatedCurve::new(Curve3::Nurbs(Arc::new(line))),
        param_start: 0.0,
        param_end: 1.0,
    };
    body.set_edge_curve(cut.new_edge, spec, tol).unwrap();
    assert_eq!(topo::joinable_vertices(&body, band).unwrap(), [cut.vertex]);
    let refused = body.join_edges(band, tol).unwrap_err();
    assert!(
        matches!(
            refused,
            topo::BooleanError::JoinCarrierUnsupported { closed: false, .. }
        ),
        "{refused:?}"
    );
    joins_at_rest("a ruling and a spline", body, 1);
}
