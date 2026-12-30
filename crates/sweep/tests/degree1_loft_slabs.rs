//! **A degree-1 loft is one wall per segment per slab**
//! (`work/tesslane/loft-of-three-or-more-sections-at-degree-one-is-unmeshable.md`):
//! through `k ≥ 3` sections at v-degree 1, `sweep::loft_body` builds
//! `k − 1` two-section lofts glued at the shared sections (each slab's
//! wall is its two sections' rows, `sweep::skin`'s `body_walls`; no wall
//! through every section is skinned and cut), so every wall
//! is a single-span ruled patch, each interior section is a ring of
//! edges on the placed sketch segments and each strut a straight edge
//! per slab. A wall that is flat is a plane
//! (`a_lofts_flat_wall_is_a_plane.rs`), and flat slabs of one plane are one
//! face, so the rows that read a net's structure loft turned or round
//! sections. Red on `main` before the split: the creased wall refused at
//! the C¹ gate (`UnsupportedNurbsFace`, "degree 1 with a sharp crease"),
//! and behind it the kinked strut at the chord pass ("a C⁰ polyline").

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom::{Curve3, Surface};
use geom_core::{Arc2, Point2, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop, Segment};
use sweep::test_support::{brick, finished, stacked_at};
use sweep::{LoftError, Lofted, Section, SketchLine, SketchSegment, loft_body};
use topo::{Body, ContactRecords};

fn tol() -> Tol {
    Tol::witness()
}

/// The profiles the row measured, at scale `r`.
#[derive(Clone, Copy, Debug)]
enum Shape {
    /// A square of half-side `r`.
    Square,
    /// A circle of radius `r` as two half-turn arcs, each two
    /// rational-quadratic sub-arcs in the skin.
    Circle,
    /// A circle of radius `r` as one full-turn segment (D1).
    FullTurn,
}

impl Shape {
    fn section(self, r: f64) -> Section {
        let p = Point2::new;
        let lp: ProfileLoop<f64> = match self {
            Self::Square => RawLoop::polygon([p(-r, -r), p(r, -r), p(r, r), p(-r, r)]),
            Self::Circle => bulge_loop(vec![(p(r, 0.0), 1.0), (p(-r, 0.0), 1.0)]),
            Self::FullTurn => RawLoop::new([(
                p(r, 0.0),
                Segment::Arc(Arc2 {
                    centre: p(0.0, 0.0),
                    radius: r,
                    sweep: TAU,
                }),
            )]),
        };
        vec![lp]
    }

    /// The section's area at scale `r`.
    fn area(self, r: f64) -> f64 {
        match self {
            Self::Square => 4.0 * r * r,
            Self::Circle | Self::FullTurn => PI * r * r,
        }
    }

    /// Segments per section.
    fn segments(self) -> usize {
        match self {
            Self::Square => 4,
            Self::Circle => 2,
            Self::FullTurn => 1,
        }
    }

    /// Walls per slab: one per segment, cut at every sub-arc joint, so
    /// one per span of each segment's skinned curve
    /// ([`sweep::segment_curve`]), read off its knots.
    fn walls(self) -> usize {
        let p = Point2::new;
        let arc = |a, b, sweep| SketchSegment::Arc {
            a,
            b,
            arc: Arc2 {
                centre: p(0.0, 0.0),
                radius: 1.0,
                sweep,
            },
        };
        let corners = [p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0)];
        let segments: Vec<SketchSegment<f64>> = match self {
            Self::Square => (0..4)
                .map(|i| {
                    SketchSegment::Line(
                        SketchLine::through(corners[i], corners[(i + 1) % 4])
                            .expect("two distinct points"),
                    )
                })
                .collect(),
            Self::Circle => vec![
                arc(p(1.0, 0.0), p(-1.0, 0.0), PI),
                arc(p(-1.0, 0.0), p(1.0, 0.0), PI),
            ],
            Self::FullTurn => vec![arc(p(1.0, 0.0), p(1.0, 0.0), TAU)],
        };
        assert_eq!(segments.len(), self.segments(), "{self:?}'s segments");
        segments
            .into_iter()
            .map(|s| {
                let curve = sweep::segment_curve(s).expect("the segment converts");
                curve.knot_values().runs().count() - 1
            })
            .sum()
    }
}

/// The section heights of `n` sections over `[0, 2]`, by spacing.
fn heights(n: usize, spacing: &str) -> Vec<f64> {
    #[allow(clippy::cast_precision_loss)]
    let t = |i: usize| i as f64 / (n - 1) as f64;
    (0..n)
        .map(|i| {
            let t = t(i);
            match spacing {
                "uniform" => 2.0 * t,
                "0.6t+0.4t²" => 2.0 * (0.6 * t + 0.4 * t * t),
                // A fixed jitter of the interior sections, inside a
                // third of a step so the order holds.
                #[allow(clippy::cast_precision_loss)]
                "jittered" if i > 0 && i + 1 < n => {
                    2.0 * (t + (i as f64 * 2.399).sin() / (3.0 * (n - 1) as f64))
                }
                _ => 2.0 * t,
            }
        })
        .collect()
}

/// A degree-1 loft of `shape` through sections at `zs`, section `i` at
/// scale `scale(i)`.
fn loft(shape: Shape, zs: &[f64], scale: impl Fn(usize) -> f64) -> Lofted<f64> {
    let sections: Vec<Section> = (0..zs.len()).map(|i| shape.section(scale(i))).collect();
    loft_body::<f64>(
        &sections,
        &stacked_at(zs),
        &sweep::LoftMatch::InOrder,
        1,
        tol(),
    )
    .unwrap_or_else(|e| {
        panic!(
            "{shape:?} at {zs:?}: the degree-1 loft builds: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    })
}

/// A degree-1 loft through squares at `zs`, section `i` at scale
/// `scale(i)` and turned by `0.2·i` about the axis: every wall is twisted.
fn turned_squares(zs: &[f64], scale: impl Fn(usize) -> f64) -> Lofted<f64> {
    let sections: Vec<Section> = (0..zs.len())
        .map(|i| {
            #[allow(clippy::cast_precision_loss)]
            let (s, c) = (0.2 * i as f64).sin_cos();
            let r = scale(i);
            let corner = |x: f64, y: f64| Point2::new(r * (x * c - y * s), r * (x * s + y * c));
            vec![RawLoop::polygon([
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ])]
        })
        .collect();
    loft_body::<f64>(
        &sections,
        &stacked_at(zs),
        &sweep::LoftMatch::InOrder,
        1,
        tol(),
    )
    .unwrap_or_else(|e| {
        panic!(
            "the turned squares loft: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    })
}

/// The closed form: each slab of a degree-1 loft between homothetic
/// sections about one axis is a frustum, `h (A₀ + √(A₀A₁) + A₁) / 3`.
fn frusta(shape: Shape, zs: &[f64], scale: impl Fn(usize) -> f64) -> f64 {
    zs.windows(2)
        .enumerate()
        .map(|(s, w)| {
            let (a0, a1) = (shape.area(scale(s)), shape.area(scale(s + 1)));
            (w[1] - w[0]) * (a0 + (a0 * a1).sqrt() + a1) / 3.0
        })
        .sum()
}

/// Tier 3 and tier 3′, by name.
fn at_rest(body: &Body<f64>, what: &str) {
    assert_eq!(topo::validate_closed(body), Ok(()), "{what}: tier 2");
    assert_eq!(
        topo::validate_geometric(body, tol()),
        Ok(()),
        "{what}: tier 3"
    );
    assert_eq!(
        topo::validate_pseudomanifold(body, &ContactRecords::default(), tol()),
        Ok(()),
        "{what}: tier 3′"
    );
}

/// Meshes `body` at `delta`, checks the mesh and returns its volume.
fn meshed_volume(body: &topo::AtRestBody<f64>, delta: f64, what: &str) -> f64 {
    let mesh = mesh::tessellate(body, delta, tol())
        .unwrap_or_else(|e| panic!("{what}, δ = {delta:e}: the loft tessellates: {e:?}"));
    mesh::validate::check_mesh(&mesh)
        .unwrap_or_else(|e| panic!("{what}, δ = {delta:e}: the mesh is closed: {e:?}"));
    mesh::validate::signed_volume(&mesh)
}

/// The integrated volume of `body` and its certified half-width.
fn volume(body: &Body<f64>) -> (f64, f64) {
    let m = topo::mass_properties(
        &finished("the measured loft", Body::clone(body), tol()),
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .unwrap();
    (m.enclosure.volume, m.enclosure.volume_pad)
}

/// The row's grid for one profile: `n = 3..9` sections, three spacings,
/// pure translation, each body meshed at both δ, every mesh closed and
/// its volume the closed form's. The tiers, which cost seconds a body
/// on the circle's rational walls, run where `at_rest(n)` asks.
fn the_row_grid(shape: Shape, at_rest_at: impl Fn(usize) -> bool) {
    for spacing in ["uniform", "0.6t+0.4t²", "jittered"] {
        for n in 3..=9 {
            let zs = heights(n, spacing);
            let what = format!("{shape:?}, {n} sections, {spacing}");
            let lofted = loft(shape, &zs, |_| 1.0);
            if at_rest_at(n) {
                at_rest(&lofted.body, &what);
            }
            let want = frusta(shape, &zs, |_| 1.0);
            for delta in [1e-2, 2e-3] {
                let v = meshed_volume(&lofted.body, delta, &what);
                // A square's mesh is exact; a circle's chords cut inside
                // it by at most δ.
                let slack = match shape {
                    Shape::Square => 1e-9,
                    Shape::Circle | Shape::FullTurn => 3.0 * delta,
                };
                assert!(
                    ((v - want) / want).abs() < slack,
                    "{what}, δ = {delta:e}: mesh volume {v} vs closed form {want}"
                );
            }
        }
    }
}

/// The square's grid, at rest at the fewest and the most sections.
#[test]
fn every_square_loft_the_row_measured_meshes() {
    the_row_grid(Shape::Square, |n| n == 3 || n == 9);
}

/// The two-arc circle's grid (each wall two rational quarter arcs in
/// `u`), at rest at three sections.
#[test]
fn every_circle_loft_the_row_measured_meshes() {
    the_row_grid(Shape::Circle, |n| n == 3);
}

/// Slabs that change scale: each is a frustum, so a wall on the wrong
/// slab's rows, or a ring at the wrong section, moves the volume. The
/// one-segment circle rides here too, its turn swept top slab first
/// through every slab below, and so does a square with a one-segment
/// hole and a square hole, swept slab by slab inside the outer loop.
#[test]
fn a_degree_one_loft_that_changes_scale_is_its_frusta() {
    let scale = |i: usize| [1.0, 0.6, 1.3, 0.8][i];
    let zs = heights(4, "0.6t+0.4t²");
    for shape in [Shape::Square, Shape::FullTurn] {
        let what = format!("{shape:?}, scaled");
        let lofted = loft(shape, &zs, scale);
        at_rest(&lofted.body, &what);
        let want = frusta(shape, &zs, scale);
        let (got, pad) = volume(&lofted.body);
        assert!(
            (got - want).abs() <= pad + 1e-9 * want,
            "{what}: volume {got} ± {pad}, closed form {want}"
        );
        let v = meshed_volume(&lofted.body, 2e-3, &what);
        assert!(
            ((v - want) / want).abs() < 6e-3,
            "{what}: mesh volume {v} vs closed form {want}"
        );
    }
    // Three sections of a 4 × 4 square holed by a circle of radius 0.5
    // about (−1, 0) and a 0.8 square about (1, 0), each scaled about its
    // own centre, so every slab of every loop is a frustum.
    let p = Point2::new;
    let holed = |s: f64| -> Section {
        let square = |cx: f64, h: f64| -> ProfileLoop<f64> {
            RawLoop::polygon([p(cx - h, -h), p(cx - h, h), p(cx + h, h), p(cx + h, -h)])
        };
        let outer: ProfileLoop<f64> =
            RawLoop::polygon([p(-2.0, -2.0), p(2.0, -2.0), p(2.0, 2.0), p(-2.0, 2.0)]);
        let round: ProfileLoop<f64> = RawLoop::new([(
            p(-1.0 + 0.5 * s, 0.0),
            Segment::Arc(Arc2 {
                centre: p(-1.0, 0.0),
                radius: 0.5 * s,
                sweep: -TAU,
            }),
        )]);
        vec![outer, round, square(1.0, 0.4 * s)]
    };
    let hs = [1.0, 0.7, 1.2];
    let zs = [0.0, 0.8, 2.0];
    let sections: Vec<Section> = hs.iter().map(|&s| holed(s)).collect();
    let lofted = loft_body::<f64>(
        &sections,
        &stacked_at(&zs),
        &sweep::LoftMatch::InOrder,
        1,
        tol(),
    )
    .unwrap_or_else(|e| {
        panic!(
            "the holed square lofts: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    });
    assert!(
        lofted
            .side_faces
            .iter()
            .flatten()
            .flatten()
            .all(|w| w.len() == 2),
        "every loop's walls are two slabs"
    );
    at_rest(&lofted.body, "holed, scaled");
    let area = |s: f64| (16.0, PI * 0.25 * s * s, 0.64 * s * s);
    let want: f64 = zs
        .windows(2)
        .zip(hs.windows(2))
        .map(|(z, s)| {
            let ((o0, r0, q0), (o1, r1, q1)) = (area(s[0]), area(s[1]));
            let frustum = |a0: f64, a1: f64| (z[1] - z[0]) * (a0 + (a0 * a1).sqrt() + a1) / 3.0;
            frustum(o0, o1) - frustum(r0, r1) - frustum(q0, q1)
        })
        .sum();
    let (got, pad) = volume(&lofted.body);
    assert!(
        (got - want).abs() <= pad + 1e-9 * want,
        "holed: volume {got} ± {pad}, closed form {want}"
    );
    let v = meshed_volume(&lofted.body, 2e-3, "holed");
    assert!(
        ((v - want) / want).abs() < 1e-3,
        "holed: mesh volume {v} vs closed form {want}"
    );
}

/// The structure: `[loop][segment][sub-arc][slab]` walls, each a single span in
/// `v` on its own surface; one straight strut per slab; each interior
/// section a ring on the placed sketch segments, between the walls of
/// the slabs it divides; `V − E + F = 2`.
#[test]
fn the_walls_struts_and_rings_are_one_per_slab() {
    let zs = heights(4, "jittered");
    for shape in [Shape::Square, Shape::Circle, Shape::FullTurn] {
        let what = format!("{shape:?}");
        // The square is turned from section to section, so no wall of it
        // is flat.
        let lofted = match shape {
            Shape::Square => turned_squares(&zs, |i| [1.0, 1.3, 0.9, 1.2][i]),
            Shape::Circle | Shape::FullTurn => loft(shape, &zs, |_| 1.0),
        };
        let body = &lofted.body;
        let (segs, slabs) = (shape.segments(), zs.len() - 1);
        assert_eq!(lofted.side_faces.len(), 1, "{what}: one loop");
        assert_eq!(lofted.side_faces[0].len(), segs, "{what}: segments");
        let mut keys = Vec::new();
        let subs: Vec<&Vec<_>> = lofted.side_faces[0].iter().flatten().collect();
        assert_eq!(subs.len(), shape.walls(), "{what}: the sub-arc walls");
        for (j, walls) in subs.iter().enumerate() {
            assert_eq!(walls.len(), slabs, "{what}: wall {j}'s slabs");
            for &w in *walls {
                let w = w.unwrap();
                let face = body.get_face(w).unwrap();
                let Ok(Surface::Nurbs(net)) = body.face_surface(w) else {
                    panic!("{what}: wall {w:?} is a spline")
                };
                assert_eq!(
                    (net.knot_values_v().degree(), net.control_counts().1),
                    (1, 2),
                    "{what}: wall {w:?} is one ruled span in v"
                );
                keys.push(face.surface);
            }
        }
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(
            keys.len(),
            shape.walls() * slabs,
            "{what}: one surface per wall"
        );
        let joints = lofted.joint_edges[0].iter().flatten();
        for (j, struts) in lofted.seam_edges[0].iter().chain(joints).enumerate() {
            assert_eq!(struts.len(), slabs, "{what}: vertex {j}'s struts");
            for e in struts {
                let e = e.own().unwrap().first();
                let c = body.stored_curve(e).unwrap();
                let Curve3::Nurbs(net) = c.carrier() else {
                    panic!("{what}: strut {e:?} is a wall's boundary column")
                };
                assert_eq!(
                    (net.degree(), net.control().len()),
                    (1, 2),
                    "{what}: strut {e:?} is one straight span"
                );
            }
        }
        // The ring at each interior section: the edges between slab
        // `s − 1`'s and slab `s`'s wall of each segment.
        for s in 1..slabs {
            for (j, walls) in subs.iter().enumerate() {
                let (below, above) = (walls[s - 1].unwrap(), walls[s].unwrap());
                let shared =
                    topo::query::edges_between(body, below, above).expect("the wall below is live");
                let [rim] = shared[..] else {
                    panic!("{what}: section {s}, segment {j}: walls share {shared:?}")
                };
                let c = body.stored_curve(rim).unwrap();
                assert!(
                    matches!(c.carrier(), Curve3::Line(_) | Curve3::Circle(..)),
                    "{what}: section {s}'s rim {rim:?} is its placed sketch segment"
                );
                // The row `v = 1` of the wall BELOW it and `v = 0` of the
                // wall above: stated as that row of both where the loft
                // states it so, else in the wall below.
                let (below_key, above_key) = (
                    body.get_face(below).unwrap().surface,
                    body.get_face(above).unwrap().surface,
                );
                let mid = {
                    let (t0, t1) = c.params();
                    0.5 * (t0 + t1)
                };
                let held = lofted
                    .one_wall_junctions
                    .iter()
                    .find(|(e, _)| *e == rim)
                    .map(|&(_, why)| why);
                match c.description() {
                    geom_brep::EdgeDescription::Intersection {
                        pair,
                        selector:
                            geom_brep::CurveSelector::Structural(geom_brep::Structural::SharedRow(row)),
                    } => {
                        assert_eq!(
                            held, None,
                            "{what}: section {s}'s rim {rim:?} is a shared row, not held on one wall"
                        );
                        for (key, v, side) in [(below_key, 1.0, "below"), (above_key, 0.0, "above")]
                        {
                            let image = row.image_on(*pair, key).unwrap_or_else(|| {
                                panic!("{what}: section {s}'s rim {rim:?} names the wall {side}")
                            });
                            assert_eq!(
                                image.eval(mid).y,
                                v,
                                "{what}: section {s}'s rim {rim:?} lies on the row v = {v} of \
                                 the wall {side}"
                            );
                        }
                    }
                    description => {
                        let why = held.unwrap_or_else(|| {
                            panic!(
                                "{what}: section {s}'s rim {rim:?} is held on one wall, and the \
                                 loft records why"
                            )
                        });
                        if matches!(c.carrier(), Curve3::Circle(..)) {
                            assert_eq!(
                                why,
                                sweep::OneWall::ArcRim,
                                "{what}: section {s}'s arc rim {rim:?}"
                            );
                        }
                        let chart = description.chart().unwrap_or_else(|| {
                            panic!(
                                "{what}: section {s}'s rim {rim:?} is a shared row or a chart \
                                 image"
                            )
                        });
                        assert_eq!(
                            chart.surface, below_key,
                            "{what}: section {s}'s rim {rim:?} is described in the wall below it"
                        );
                        assert_eq!(
                            chart.pcurve.eval(mid).y,
                            1.0,
                            "{what}: section {s}'s rim {rim:?} lies on the row v = 1"
                        );
                    }
                }
            }
        }
        let (v, e, f) = (
            body.vertices().count(),
            body.edges().count(),
            body.faces().count(),
        );
        #[allow(clippy::cast_possible_wrap)]
        let chi = v as i64 - e as i64 + f as i64;
        assert_eq!(chi, 2, "{what}: V − E + F, ({v}, {e}, {f})");
        assert_eq!(
            f,
            2 + shape.walls() * slabs,
            "{what}: two caps and the walls"
        );
    }
}

/// v-degree ≥ 2 keeps one wall per segment across every section.
#[test]
fn a_higher_degree_loft_keeps_one_wall_per_segment() {
    let zs = heights(4, "uniform");
    let sections: Vec<Section> = (0..4).map(|_| Shape::Square.section(1.0)).collect();
    for degree in [2, 3] {
        let lofted = loft_body::<f64>(
            &sections,
            &stacked_at(&zs),
            &sweep::LoftMatch::InOrder,
            degree,
            tol(),
        )
        .unwrap();
        for walls in lofted.side_faces[0].iter().flatten() {
            assert_eq!(walls.len(), 1, "degree {degree}: one wall per segment");
        }
        assert_eq!(lofted.body.faces().count(), 6, "degree {degree}");
    }
}

/// **The loft ends with the slabs of one plane glued.** The construction
/// cuts a wall at each section, and the ordinary maximal-faces merge joins
/// the slab walls whose carriers coincide (Ev on PR 5913): a translated
/// square's slab walls of one segment are planes, and lie on one. So the
/// body is the box, and the merge the boolean's output stage runs
/// (`Body::merge_coplanar_faces`) finds nothing more to glue.
///
/// Every operation with a cube across two of the slabs' sections builds.
/// Each is tier-3 valid
/// and measures its closed form: the loft is the box `[−1, 1]² × [0, 2]`,
/// 8; the cube `[0.5, 1.5] × [−0.5, 0.5] × [0.3, 1.7]`, 1.4; their common
/// part `[0.5, 1] × [−0.5, 0.5] × [0.3, 1.7]`, 0.7.
#[test]
fn slab_walls_of_one_plane_are_one_face() {
    let zs = heights(4, "uniform");
    let lofted = loft(Shape::Square, &zs, |_| 1.0);
    let mut merged = lofted.body.clone().into_body();
    let closing = lofted.closing_merge.as_ref().expect("the slabs were glued");
    assert_eq!(closing.groups.len(), 4, "one face a side");
    let outcome = merged.merge_coplanar_faces(tol()).unwrap();
    assert!(outcome.groups.is_empty() && outcome.joins.is_empty());
    let cells = (
        merged.vertices().count(),
        merged.edges().count(),
        merged.faces().count(),
    );
    assert_eq!(cells, (8, 12, 6), "the box's cells");
    let t = tol();
    let loft = finished("the loft", lofted.body, t);
    let cube = finished(
        "a cube",
        brick::<f64>((0.5, 1.5), (-0.5, 0.5), (0.3, 1.7), t),
        t,
    );
    let volume = |body: &topo::AtRestBody<f64>| {
        topo::mass_properties(body, t, topo::test_support::pinned_resolution(t))
            .expect("the body measures")
            .met()
            .expect("the measure settles")
            .volume
    };
    let built = |run: Result<topo::BooleanResult<f64>, topo::BooleanError>, op: &str| {
        let run = run.unwrap_or_else(|e| panic!("{op} builds: {e:?}"));
        let body = run
            .body()
            .unwrap_or_else(|| panic!("{op} is not empty"))
            .body
            .clone();
        assert_eq!(topo::validate_geometric(&body, t), Ok(()), "{op}: tier 3");
        volume(&body)
    };
    let near = |x: f64, y: f64| (x - y).abs() < 1e-9;
    let (common, joined) = (0.5 * 1.0 * 1.4, 8.0 + 1.4 - 0.5 * 1.0 * 1.4);
    for (got, want, op) in [
        (volume(&loft), 8.0, "the loft"),
        (volume(&cube), 1.4, "the cube"),
        (
            built(topo::union(&loft, &cube, t), "loft ∪ cube"),
            joined,
            "loft ∪ cube",
        ),
        (
            built(topo::union(&cube, &loft, t), "cube ∪ loft"),
            joined,
            "cube ∪ loft",
        ),
        (
            built(topo::intersect(&loft, &cube, t), "loft ∩ cube"),
            common,
            "loft ∩ cube",
        ),
        (
            built(topo::intersect(&cube, &loft, t), "cube ∩ loft"),
            common,
            "cube ∩ loft",
        ),
        (
            built(topo::subtract(&loft, &cube, t), "loft ∖ cube"),
            8.0 - common,
            "loft ∖ cube",
        ),
        (
            built(topo::subtract(&cube, &loft, t), "cube ∖ loft"),
            1.4 - common,
            "cube ∖ loft",
        ),
    ] {
        assert!(
            near(got, want),
            "{op}: {got} against the closed form {want}"
        );
    }
}

/// A path sweep shares the assembly: at v-degree 1 through five
/// stations along a quarter arc it is one wall per segment per slab,
/// at rest, and it meshes to the volume it integrates to.
#[test]
fn a_degree_one_path_sweep_is_one_wall_per_slab() {
    let path = geom::NurbsCurve3::new(
        geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        vec![
            geom_core::Point3::new(0.0, 0.0, 0.0),
            geom_core::Point3::new(0.0, 0.0, 5.0),
            geom_core::Point3::new(5.0, 0.0, 5.0),
        ],
        vec![1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0],
    )
    .unwrap();
    let section = Shape::Square.section(0.4);
    let swept = sweep::sweep_body::<f64>(&section, profile::SketchPlane::xy(), &path, 5, 1, tol())
        .unwrap_or_else(|e| {
            panic!(
                "the degree-1 sweep builds: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        });
    assert!(
        swept.side_faces[0].iter().flatten().all(|w| w.len() == 4),
        "four slabs a segment"
    );
    at_rest(&swept.body, "path sweep");
    let (got, pad) = volume(&swept.body);
    let v = meshed_volume(&swept.body, 2e-3, "path sweep");
    assert!(
        (v - got).abs() <= pad + 1e-9 * got,
        "path sweep: mesh volume {v} vs integrated {got} ± {pad}"
    );
}

/// **An arc whose sub-arc count differs across the sections lofts at
/// degree 1.** The arc wall carries every section's sub-arc structure,
/// so the loft cuts it at every section's joints, and the narrow
/// interior arc reaches each of its walls refined there: a sub-arc whose
/// end weights are not one value, the same arc through its change of
/// parameter, which its arc rim's image states (`Pcurve::IsoArc`'s
/// `ends`). A bulge-0 section's line is cut at the same joints, so no
/// rim crosses a crease. Every case builds, is at rest, and meshes to
/// its integrated volume at each δ.
#[test]
fn an_interior_arc_refined_by_its_neighbours_lofts() {
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    // A square whose +x side is an arc of bulge `b` (a line at 0).
    let section = |b: f64| -> Section {
        let chain = (0..4)
            .map(|i| {
                let (x, y) = corners[i];
                (Point2::new(x, y), if i == 1 { b } else { 0.0 })
            })
            .collect();
        vec![bulge_loop(chain)]
    };
    let cases: [&[f64]; 3] = [
        &[1.0, 0.2, 1.0],
        &[1.0, 0.2, 0.0, 0.7, 1.0],
        &[0.0, 1.0, 0.3, 0.0],
    ];
    for bulges in cases {
        let what = format!("{bulges:?}");
        let sections: Vec<Section> = bulges.iter().map(|&b| section(b)).collect();
        #[allow(clippy::cast_precision_loss)]
        let zs: Vec<f64> = (0..bulges.len()).map(|i| i as f64).collect();
        let lofted = loft_body::<f64>(
            &sections,
            &stacked_at(&zs),
            &sweep::LoftMatch::InOrder,
            1,
            tol(),
        )
        .unwrap_or_else(|e| {
            panic!(
                "{what}: degree 1 lofts the refined arc rim: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        });
        at_rest(&lofted.body, &what);
        let (got, pad) = volume(&lofted.body);
        for delta in [1e-3, 2e-3, 5e-3] {
            let v = meshed_volume(&lofted.body, delta, &what);
            // Measured from 2.2e-6 relative at δ 1e-3 to 8.4e-6 at 5e-3.
            assert!(
                ((v - got) / got).abs() < 1e-5 + pad / got,
                "{what}, δ = {delta:e}: mesh volume {v} vs integrated {got} ± {pad}"
            );
        }
    }
}

/// **An arc refined at non-uniform breaks lofts at v-degree 2, its seams
/// creased.** Bulges `tan(π/8)`, `tan 50°` and `tan 30°` put the +x side's
/// arc at one, three and two sub-arcs, so its wall carries joints at `⅓`,
/// `½` and `⅔`, and the loft cuts it into four walls. Each wall's rows are
/// one rational-quadratic span, the narrow arcs' refined at end weights
/// that are not one value, which the arc rim's image states. Every joint
/// lies inside one smooth arc in every section, and the walls meet G1 at
/// the section rows, but not between them: the v-interpolation does not
/// keep the across-seam derivative ratio, so the seams crease up to about
/// 4.7° between rows. Where a seam's crease turns there it is parted, so
/// the body is a legal one, and not the smooth wall its sections ask for,
/// a defect of the loft's construction
/// (`work/lathe/a-lofts-refined-arc-sub-walls-crease-between-their-sections.md`).
/// Red the day the seams are smooth: pin that then.
///
/// The outer two seams come within some 3e-6 m of flat beside the middle
/// section and return to their own side, which is no turn. At ε `1e-6` that
/// is in the band, and tier 3 refuses each whole as a crossing beside a
/// touch
/// (`work/embedsmooth/a-margin-that-dips-into-the-band-between-an-edges-ends-is-refused-though-it-is-a-crease.md`).
#[test]
fn an_arc_refined_at_non_uniform_breaks_lofts_at_degree_two_with_creased_seams() {
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let section = |b: f64| -> Section {
        let chain = (0..4)
            .map(|i| {
                let (x, y) = corners[i];
                (Point2::new(x, y), if i == 1 { b } else { 0.0 })
            })
            .collect();
        vec![bulge_loop(chain)]
    };
    let bulges = [
        (PI / 8.0).tan(),
        50f64.to_radians().tan(),
        30f64.to_radians().tan(),
    ];
    let sections: Vec<Section> = bulges.iter().map(|&b| section(b)).collect();
    let built = sweep::test_support::loft_body_construction::<f64>(
        &sections,
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .expect("the varying arc lofts");
    assert_eq!(
        built.side_faces[0][1].len(),
        4,
        "the arc wall is cut at ⅓, ½ and ⅔"
    );
    let built = loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    );
    if tol().eps() > 1e-7 {
        let Err(LoftError::NotFinished { findings }) = built else {
            panic!("the dip is in the band: {:?}", built.map(|b| b.joint_edges))
        };
        assert!(
            findings.as_slice().iter().all(|f| matches!(
                f,
                topo::ValidationError::MixedDihedral {
                    stations: geom_brep::MixedStations::Turn { sign: false, .. },
                    ..
                }
            )),
            "{findings:?}"
        );
        return;
    }
    let built = built.expect("each seam ends where its crease turns");
    let joints: Vec<_> = built.joint_edges[0][1]
        .iter()
        .flatten()
        .filter_map(sweep::Seam::own)
        .collect();
    assert_eq!(joints.len(), 3, "the arc's three seams");
    let band = geom_core::Band::linear(tol()).unwrap();
    let creased = |edge| {
        matches!(
            topo::edge_wedge(&built.body, edge, band),
            Some(geom_brep::WedgeVerdict::Crease { .. })
        )
    };
    assert!(
        joints.iter().flat_map(|run| run.pieces()).any(creased),
        "creased, though the arc is smooth there: {joints:?}"
    );
}

/// **An interior section's line rim is one row of both slab walls**: a
/// square through four sections at v-degree 1, turned and rescaled at
/// each, so every wall is a net and the walls crease there. Each ring's rim is
/// the row `v = 1` of the wall below and `v = 0` of the wall above,
/// stated as that row of both
/// (D2's structural selector), and no junction is held on one wall. Red
/// where a line rim falls back to its one wall's image.
#[test]
fn an_interior_line_rim_is_one_row_of_both_slab_walls() {
    let zs = heights(4, "jittered");
    let lofted = turned_squares(&zs, |i| [1.0, 1.3, 0.9, 1.2][i]);
    let body = &lofted.body;
    assert_eq!(
        lofted.one_wall_junctions,
        [],
        "every strut and rim is a shared row"
    );
    let walls: Vec<&Vec<_>> = lofted.side_faces[0].iter().flatten().collect();
    let mut rims = 0;
    for s in 1..zs.len() - 1 {
        for walls in &walls {
            let (below, above) = (walls[s - 1].unwrap(), walls[s].unwrap());
            let [rim] = topo::query::edges_between(body, below, above).unwrap()[..] else {
                panic!("section {s}: the walls share one rim")
            };
            assert!(
                matches!(
                    body.stored_curve(rim).unwrap().description(),
                    geom_brep::EdgeDescription::Intersection {
                        selector: geom_brep::CurveSelector::Structural(
                            geom_brep::Structural::SharedRow(_)
                        ),
                        ..
                    }
                ),
                "section {s}'s rim {rim:?} is one row of both walls"
            );
            rims += 1;
        }
    }
    assert_eq!(rims, 8, "two interior rings of four rims");
}

/// **An arc rim between two slabs reads one class with its stored images
/// and without them**: a disc lofted straight up through three sections and
/// one lofted out and in again, its interior section's arcs a smooth join
/// and a crease. With every image taken away an edge's is derived, and its
/// derivation certifies an arc's. Red (undecided) where that certificate is
/// dropped before the contact reader, which alone reads a smooth join.
#[test]
fn an_arc_rim_between_slabs_reads_alike_without_its_stored_images() {
    use topo::construction::Construct as _;
    let band = geom_core::Band::linear(tol()).unwrap();
    for (shape, middle, smooth) in [
        (Shape::Circle, 1.0, true),
        (Shape::Circle, 1.4, false),
        (Shape::FullTurn, 1.0, true),
        (Shape::FullTurn, 1.4, false),
    ] {
        let lofted = loft(
            shape,
            &[0.0, 1.0, 2.0],
            |i| if i == 1 { middle } else { 1.0 },
        );
        let stored = lofted.body.into_body();
        let mut bare = stored.clone();
        let rows: Vec<_> = bare.pcurves().map(|(he, _)| he).collect();
        for he in rows {
            bare.detach_pcurve(he);
        }
        let rims: Vec<_> = stored
            .edges()
            .filter(|&(e, _)| {
                let curve = stored.edge(e).unwrap().certified().unwrap();
                matches!(curve.carrier(), Curve3::Circle(..)) && curve.carrier().eval(0.0).z == 1.0
            })
            .map(|(e, _)| e)
            .collect();
        assert!(!rims.is_empty(), "the middle section's arcs");
        for e in rims {
            for (what, body) in [("stored", &stored), ("derived", &bare)] {
                let got = topo::edge_wedge(body, e, band).expect("a certified edge");
                let reads = match got {
                    geom_brep::WedgeVerdict::Seam { .. } => smooth,
                    geom_brep::WedgeVerdict::Crease { .. } => !smooth,
                    _ => false,
                };
                assert!(reads, "{shape:?} {what}, middle {middle}: {got:?}");
            }
        }
    }
}
