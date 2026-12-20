//! **The planar lane on `cross`** (GERM U4c): a line's and a conic's
//! crossings of a plane face are `cross`'s answer read through the face's
//! trim, as the curved lane's are (`reduce::span_verdict`).
//!
//! `A`'s direction of the sweep runs directly
//! (`planar_lane_carrier_rows::sweep_a`), so each row reads where the
//! sweep put a vertex of `A` on the face (`on_face`), or which refusal
//! it raised. The oracles are computed from the stored data in their own
//! arithmetic (a double-double [`Dd`]), never by the kernel's pose.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::planar_lane_carrier_rows::{on_face, sweep_a};
use crate::Body;
use crate::test_support_fixtures::prism_z;
use geom_core::{Point3, Tol, Vec3};

/// `a + b` and its rounding error, exactly (Knuth's two-sum).
fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let bb = s - a;
    (s, (a - (s - bb)) + (b - bb))
}

/// A double-double: `hi + lo`, about 106 bits.
#[derive(Clone, Copy)]
struct Dd(f64, f64);

impl Dd {
    fn of(x: f64) -> Self {
        Self(x, 0.0)
    }

    fn add(self, o: Self) -> Self {
        let (s, e) = two_sum(self.0, o.0);
        let (hi, lo) = two_sum(s, e + self.1 + o.1);
        Self(hi, lo)
    }

    fn sub(self, o: Self) -> Self {
        self.add(Self(-o.0, -o.1))
    }

    fn mul(self, o: Self) -> Self {
        let p = self.0 * o.0;
        let e = self.0.mul_add(o.0, -p) + self.0 * o.1 + self.1 * o.0;
        let (hi, lo) = two_sum(p, e);
        Self(hi, lo)
    }

    fn div(self, o: Self) -> Self {
        let q = self.0 / o.0;
        let r = self.sub(o.mul(Self::of(q)));
        let (hi, lo) = two_sum(q, r.0 / o.0);
        Self(hi, lo)
    }

    /// `a · b` over three components.
    fn dot(a: [Self; 3], b: [Self; 3]) -> Self {
        a[0].mul(b[0]).add(a[1].mul(b[1])).add(a[2].mul(b[2]))
    }
}

/// A point's or a vector's components, as double-doubles.
fn dd3(x: f64, y: f64, z: f64) -> [Dd; 3] {
    [Dd::of(x), Dd::of(y), Dd::of(z)]
}

/// The run's band: the sweep's own (`sweep_a`).
fn band() -> geom_core::Band {
    geom_core::Band::linear(Tol::witness()).unwrap()
}

/// **A far line crossing a plane at a small tilt is split where the plane
/// crosses its carrier**, not where its vertex points' offsets
/// interpolate (U4c: the line formula goes).
///
/// A brick's face lies in the vertical plane through `C = (X, ½X, 0)`,
/// `X = 900` m, inside the session box at every ε (every coordinate
/// within 1 km, `[tolerance.units]`: at `X = 10⁶` m the bodies' first
/// edges are refused at certification by the box), along
/// `û = (cos 0.6, sin 0.6, 0)`; a triangular prism's long edges run
/// through `C` along `û` turned `10⁻⁶` rad, from `C − 100ê` to `C + 100ê`,
/// at `z = ±½`. Its ends stand `∓10⁻⁴` m off the plane, past the band at
/// every ε, so they straddle it. The `C − 100ê` vertex points are moved
/// half the zero band off their carrier, towards the face's normal: an
/// edge whose vertex points stand within the band of its carrier, as a
/// built edge's may. The oracle is the stored carrier's crossing of the
/// stored plane, `s = ((o − O)·n̂)/(d̂·n̂)` along the carrier from its
/// origin `O`, in double-double. The sweep's split lies on the plane
/// within the zero band, and along the edge within the crossing's own
/// conditioning of the oracle: at a tilt `θ` an offset read with rounding
/// `δ` moves the crossing `δ/θ` along the edge, and the rounding of an
/// offset at the edge's length `L` is a few ulps of `L`, so the bound is
/// `64·ε_f64·L/θ`, about `3·10⁻⁶` m. No reading of the crossing in `f64`
/// holds it to the zero band along the edge at this tilt, the old
/// interpolation's included: its offsets round at the same scale.
///
/// Red at every ε where the crossing is interpolated between the vertex
/// points' offsets from the face's plane (`t₀ + (t₁ − t₀)·d₁/(d₁ − d₂)`,
/// the planar lane's old line formula): the half band at the moved end
/// moves the interpolated crossing about `½ζ/10⁻⁶` along the edge,
/// `2.5·10⁻⁴` m at the default ε, past the bound.
#[test]
fn a_far_line_crossing_a_plane_at_a_small_tilt_is_split_where_its_carrier_crosses() {
    let zero = band().zero();
    let a = 0.6f64;
    let u = Vec3::new(a.cos(), a.sin(), 0.0);
    // The face's outward normal: `û` turned a quarter clockwise.
    let n_out = Vec3::new(a.sin(), -a.cos(), 0.0);
    // 900 m out at every ε: the prism's far corner stands near 983 m, in
    // the session box. The crossing's bound below is the edge's length's,
    // not the placement's, and the half band moved at one end is what the
    // old line formula misreads, wherever the pair stands.
    let far = 900.0;
    let c = Point3::new(far, 0.5 * far, 0.0);
    let e = Vec3::new((a + 1e-6).cos(), (a + 1e-6).sin(), 0.0);
    let xy = |p: Point3<f64>| (p.x, p.y);
    // The brick: the face `Q₀ → Q₁` first, counter-clockwise.
    let (q0, q1) = (c - u * 0.5, c + u * 0.5);
    let b = prism_z::<f64>(
        &[xy(q0), xy(q1), xy(q1 - n_out), xy(q0 - n_out)],
        -1.0,
        1.0,
        Tol::witness(),
    );
    let face = b.side_faces[0];
    // The prism: its long edge `P₁ → P₀` first, counter-clockwise.
    let (p0, p1, p2) = (c - e * 100.0, c + e * 100.0, c + n_out * 3.0);
    let mut prism = prism_z::<f64>(&[xy(p1), xy(p0), xy(p2)], -0.5, 0.5, Tol::witness());
    for v in [prism.bottom[1], prism.top[1]] {
        let at = prism.body.get_vertex(v).expect("the vertex").point;
        let p = prism.body.points[at];
        prism.body.points[at] = p + n_out * (0.5 * zero);
    }
    let a_body = prism.body;
    // The oracle, from the stored carrier and the stored plane.
    let geom::Surface::Plane { frame } = *b.body.proven_face(face).expect_described() else {
        panic!("the brick's side face is a plane");
    };
    let (o, n) = (frame.origin(), frame.axis());
    let crossing = |line: geom::Line<f64>| {
        let dir = line.dir.get();
        let (oo, d) = (line.origin, dd3(dir.x, dir.y, dir.z));
        let rel = [
            Dd::of(o.x).sub(Dd::of(oo.x)),
            Dd::of(o.y).sub(Dd::of(oo.y)),
            Dd::of(o.z).sub(Dd::of(oo.z)),
        ];
        let nn = dd3(n.x, n.y, n.z);
        let s = Dd::dot(rel, nn).div(Dd::dot(d, nn));
        let at = |k: usize, x: f64| Dd::of(x).add(d[k].mul(s)).0;
        Point3::new(at(0, oo.x), at(1, oo.y), at(2, oo.z))
    };
    let want: Vec<Point3<f64>> = a_body
        .edges()
        .filter_map(|(k, _)| {
            let curve = a_body.proven_edge(k).certified()?;
            let line = curve.carrier().as_line()?;
            // The two long edges: along `ê`.
            (line.dir.get().dot(e).abs() > 1.0 - 1e-9).then(|| crossing(line))
        })
        .collect();
    assert_eq!(want.len(), 2, "the prism's two long edges");
    let got = on_face(sweep_a(&a_body, &b.body), face);
    assert_eq!(got.len(), 2, "one split on each long edge: {got:?}");
    let off_plane = |p: Point3<f64>| {
        let rel = [
            Dd::of(p.x).sub(Dd::of(o.x)),
            Dd::of(p.y).sub(Dd::of(o.y)),
            Dd::of(p.z).sub(Dd::of(o.z)),
        ];
        Dd::dot(rel, dd3(n.x, n.y, n.z)).0.abs()
    };
    let along = 64.0 * f64::EPSILON * 200.0 / 1e-6;
    for w in &want {
        let near = got
            .iter()
            .map(|g| (*g - *w).norm())
            .fold(f64::INFINITY, f64::min);
        assert!(
            near <= along,
            "the split stands within the crossing's conditioning ({along:e}) of the carrier's \
             crossing {w:?}: {near:e} off, {got:?}"
        );
    }
    for g in &got {
        assert!(
            off_plane(*g) <= zero,
            "the split lies on the face's plane within the zero band ({zero:e}): {:e} off",
            off_plane(*g)
        );
    }
}

/// **A conic grazing a plane face inside its trim is split at the touch
/// point**, as the graze net did (U4 §2.3: the planar lane's touch
/// treatment). The unit cylinder wall's sheet over `u ∈ [−1, 1]`,
/// `v ∈ [0, 2]` has its bottom rim on the unit circle at `z = 0`, which
/// touches the brick's face `x = 1` at `(1, 0, 0)` and nowhere else: the
/// plane is the circle's tangent there. The brick's face holds that
/// point (`y ∈ [−½, ½]`, `z ∈ [−½, ½]`), and the top rim at `z = 2`
/// touches the plane outside it. `cross` answers the bottom rim's touch,
/// the face reading finds its arc on the face, and the planar lane places
/// the touch point and splits there: one vertex of the sheet on the face,
/// at `(1, 0, 0)`, the circle's own tangent point.
///
/// Red where the planar touch takes the curved face's typed frontier
/// (`FaceMeeting::TouchOnFace` read as `SpanVerdict::Unsettled` on a
/// plane too): the sweep refuses the pair.
#[test]
fn a_conic_grazing_a_plane_face_inside_its_trim_is_split_at_the_touch_point() {
    let mut sheet = Body::<f64>::new();
    crate::test_support_fixtures::cyl_wall_sheet(
        &mut sheet,
        crate::test_support_fixtures::CylFrame::canonical(1.0),
        (-1.0, 1.0),
        (0.0, 2.0),
        Tol::witness(),
    );
    let b: Body<f64> =
        crate::test_support_fixtures::brick((1.0, 2.0), (-0.5, 0.5), (-0.5, 0.5), Tol::witness());
    let face = b
        .faces()
        .map(|(k, _)| k)
        .find(|&f| {
            crate::face_normal::face_plane(&b, f)
                .is_some_and(|p| p.normal.dot(Vec3::unit_x()) < -0.5)
        })
        .expect("the brick's face x = 1");
    let got = on_face(sweep_a(&sheet, &b), face);
    let touch = Point3::new(1.0, 0.0, 0.0);
    assert!(
        got.len() == 1 && (got[0] - touch).norm() <= band().zero(),
        "one vertex of the sheet on the face, at the touch point {touch:?}: {got:?}"
    );
}

/// **An end read on the face owns the line's meeting there: a root of the
/// carrier just inside the span is that end's, never a split beside it**
/// (U4 §2.3, "The ends"). A brick's face lies in `x = 1`. A triangular
/// prism's edge runs from `V`, half the zero band short of the plane
/// (`x = 1 − ½ζ`, so its side reads `Zero`), into the brick at a tilt of
/// `10⁻³` rad over a metre. The carrier itself crosses `x = 1` at `½ζ/10⁻³`
/// along the edge from `V`, past the band at every ε, where `cross` would
/// place an inside root. The sweep records `V` (and its twin on the top
/// rim) on the face, and cuts no vertex beside it.
///
/// Red where a line with an end read `Zero` is still read through `cross`
/// and split at its inside root: a sliver `½ζ/10⁻³` long, and two more
/// vertices on the face.
#[test]
fn an_end_read_on_the_face_owns_a_root_of_its_carrier_just_inside_the_span() {
    let zero = band().zero();
    let v = (1.0 - 0.5 * zero, 0.0);
    let theta = 1e-3f64;
    let p = (v.0 + theta.sin(), v.1 + theta.cos());
    let r = (v.0 - 1.0, v.1 + 0.5);
    // Counter-clockwise: `V → P → R` turns left.
    let prism = prism_z::<f64>(&[v, p, r], -0.25, 0.25, Tol::witness());
    let ends: Vec<Point3<f64>> = [prism.bottom[0], prism.top[0]]
        .into_iter()
        .map(|w| {
            prism
                .body
                .vertex_points()
                .find_map(|(k, q)| (k == w).then_some(q))
                .expect("the vertex")
        })
        .collect();
    let b: Body<f64> =
        crate::test_support_fixtures::brick((1.0, 2.0), (-0.5, 0.5), (-0.5, 0.5), Tol::witness());
    let face = b
        .faces()
        .map(|(k, _)| k)
        .find(|&f| {
            crate::face_normal::face_plane(&b, f)
                .is_some_and(|q| q.normal.dot(Vec3::unit_x()) < -0.5)
        })
        .expect("the brick's face x = 1");
    let mut got = on_face(sweep_a(&prism.body, &b), face);
    got.sort_by(|a, b| a.z.total_cmp(&b.z));
    got.dedup_by(|a, b| a.equals_exactly(*b));
    assert!(
        got.len() == 2 && got.iter().zip(&ends).all(|(g, e)| g.equals_exactly(*e)),
        "the face holds V and its twin, and no vertex cut beside them: {got:?}, V at {ends:?}"
    );
}

/// **Two roots of a conic within the band of each other, where the face
/// holds them, refuse** (C5: a window the face may hold refuses the face
/// reading), where the conic root lane inserted them once. An ellipse of
/// semi-axes `10` (along `x`) and `ζ/10` crosses the plane
/// `x = 10·cos ½` at `θ = ±½`: decided roots of a definite belly, whose
/// chord, `2·(ζ/10)·sin ½`, is inside the zero band, so the placement
/// cannot part them (`place`'s `Together`). A brick's face in that plane
/// holds both points. The planar lane's reading refuses, at its typed
/// frontier (`plane_refused`).
///
/// Red where the two roots are inserted as one meeting: the lane splits at
/// it.
#[test]
fn two_roots_within_the_band_of_each_other_on_the_face_refuse() {
    use super::super::BooleanError;
    let zero = band().zero();
    let x0 = 10.0 * 0.5f64.cos();
    let ellipse = geom::Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        geom_core::Size::fixture(10.0),
        geom_core::Size::fixture(0.1 * zero),
    ));
    let b: Body<f64> = crate::test_support_fixtures::brick(
        (x0, x0 + 1.0),
        (-0.5, 0.5),
        (-0.5, 0.5),
        Tol::witness(),
    );
    let face = b
        .faces()
        .map(|(k, _)| k)
        .find(|&f| {
            crate::face_normal::face_plane(&b, f)
                .is_some_and(|q| q.normal.dot(Vec3::unit_x()) < -0.5)
        })
        .expect("the brick's face x = x0");
    let surface = b.proven_face(face).expect_described().clone();
    let span = geom_brep::curve_pair::Span::new(&ellipse, (-1.0, 1.0));
    let answer = geom_brep::curve_face::cross(&span, &surface, band());
    let got = super::span_verdict(
        (&b, super::super::Operand::B, face),
        &surface,
        &span,
        answer,
        band(),
        (
            &super::door_escalates,
            &|why| {
                super::plane_refused(
                    why,
                    |diag| BooleanError::Escalated {
                        decision: super::super::BooleanDecision::of_plane_coincidence(
                            super::super::DeclarationRead::Moot,
                        ),
                        diag,
                    },
                    || BooleanError::TangencyUnsupported,
                )
            },
            &|why| {
                super::crossing_unstored(
                    why,
                    (super::super::Operand::B, face),
                    &super::door_escalates,
                )
            },
        ),
    );
    assert!(
        matches!(got, Err(BooleanError::TangencyUnsupported)),
        "two roots the band cannot part, on the face, refuse at the frontier: {got:?}"
    );
}

/// **A span in a bisector plane lies on the partner wall only because it
/// lies on its own** (the factored read's premise, `factored_crossing`): a
/// unit circle about the origin in the bisector plane `z = x` of the unit
/// cylinders about `z` and about `x` reads `Lies` against the plane, and
/// not against the cylinder about `x`. The partner's residual is the
/// product of the two planes' distances only at a point of the edge's own
/// wall; a span in the plane off its wall (a circle there, where the
/// wall's section is an ellipse) is no edge of that wall in a valid body.
#[test]
fn a_circle_in_a_bisector_plane_does_not_lie_on_the_partner_wall() {
    use geom_brep::curve_face::{Pose, pose};
    let n = Vec3::new(-1.0, 0.0, 1.0).normalize();
    let u = Vec3::new(1.0, 0.0, 1.0).normalize();
    let circle = geom::Curve3::circle(Point3::origin(), n, geom_core::Size::fixture(1.0), u);
    let span = geom_brep::curve_pair::Span::new(&circle, (0.0, core::f64::consts::TAU));
    let plane = geom::Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), n, u),
    };
    assert!(
        matches!(pose(&span, &plane, band()), Ok(Pose::Lies(_))),
        "the circle lies in the bisector plane"
    );
    let partner = geom::Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_x(), Vec3::unit_y()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let read = pose(&span, &partner, band());
    assert!(
        !matches!(read, Ok(Pose::Lies(_))),
        "the circle does not lie on the partner wall: {read:?}"
    );
}

/// The crescent's tip on a plane (`end_owned_tangencies`' rows): a circle of
/// radius `0.3` about the origin in `z = 0`, against the plane square to
/// `x` that it dips `0.03ζ` past at azimuth `0`, and the long arc from `s`
/// round to `−s`, `s` half the azimuth the circle crosses the plane at,
/// so both ends read within the band of the plane, beside a crest the arc
/// does not hold. The plane is stated at a point with the given `offset`
/// past the crest's depth, so a row can push the arc further past it.
fn crescent(offset: f64) -> (geom::Curve3<f64>, (f64, f64), Point3<f64>, Vec3<f64>) {
    let zero = band().zero();
    let depth = 0.03 * zero;
    let s = 0.5 * (depth / 0.15).sqrt();
    let circle = geom::Curve3::circle(
        Point3::origin(),
        Vec3::unit_z(),
        geom_core::Size::fixture(0.3),
        Vec3::unit_x(),
    );
    let origin = Point3::new(0.3 - depth - offset, 0.0, 0.0);
    (
        circle,
        (s, core::f64::consts::TAU - s),
        origin,
        -Vec3::unit_x(),
    )
}

/// A tangency window of the plane's method over `window`.
fn tangency(
    window: (f64, f64),
) -> geom_brep::curve_face::Undecided<f64, geom_brep::curve_face::CrossWhy> {
    geom_brep::curve_face::Undecided {
        window,
        why: geom_brep::curve_face::CrossWhy::Method {
            door: geom_brep::curve_face::Door::PlaneCrossing,
            fault: geom_brep::curve_pair::MeetFault::Unsettled(
                geom_brep::roots::Unsettled::Tangency,
            ),
        },
    }
}

/// Whether `w` is a tangency window of the plane's method.
fn is_tangency(w: &geom_brep::curve_face::Undecided<f64, geom_brep::curve_face::CrossWhy>) -> bool {
    matches!(
        w.why,
        geom_brep::curve_face::CrossWhy::Method {
            fault: geom_brep::curve_pair::MeetFault::Unsettled(
                geom_brep::roots::Unsettled::Tangency
            ),
            ..
        }
    )
}

/// The windows `end_owned_tangencies` leaves of `answer` on the plane
/// through `origin` square to `normal`, each end read on the face where
/// `on_face`.
fn left(
    span: &geom_brep::curve_pair::Span<'_, f64>,
    (origin, normal): (Point3<f64>, Vec3<f64>),
    answer: Result<geom_brep::curve_face::Crossings<f64>, geom_brep::curve_face::CrossRefusal<f64>>,
    on_face: bool,
) -> Vec<geom_brep::curve_face::Undecided<f64, geom_brep::curve_face::CrossWhy>> {
    match super::end_owned_tangencies(span, (origin, normal), answer, |_| on_face, band()) {
        Ok(_) => Vec::new(),
        Err(refusal) => refusal.windows,
    }
}

/// **A dip within the band in a closed span's gap is each end's touch,
/// by the span's end rule** (`short_arcs_at_a_crescents_tip`'s tip, read
/// here on `cross`'s own answer): the long arc of [`crescent`] dips
/// `0.03ζ` past the plane between azimuths `±2s`, which `cross` cannot
/// tell from a touch. The touch lies in the gap the arc leaves, and its
/// in-band arc holds both the arc's ends, so its runs to each end through
/// the gap are on the plane and it is the meeting of each
/// (`geom_brep::curve_pair::Span::place_root`; C5): `cross` answers a
/// touch at the start and one at the stop, with no window left.
/// [`super::end_owned_tangencies`] sets those meetings aside beside an end
/// on the face, as it set the window aside, and leaves them beside an end
/// off the face.
///
/// Red where the touch's place is read by its chord alone (the tip is a
/// tangency window); where its runs are read from its copy about the
/// arc's middle (one end's meeting, the one rounding picks); and where
/// the planar lane hands a joined touch on to the face reading beside an
/// end on the face: the tip's vertex is on the face's boundary, the run
/// is not read through the trim, and the crescent's union refuses
/// (`sweep`'s `short_arcs_at_a_crescents_tip`).
#[test]
fn a_dip_within_the_band_in_the_gap_is_each_ends_touch() {
    use geom_brep::curve_face::{MeetingKind, OnSpan};
    let (circle, params, origin, normal) = crescent(0.0);
    let span = geom_brep::curve_pair::Span::new(&circle, params);
    let surface = geom::Surface::Plane {
        frame: geom::Frame::new(origin, normal, Vec3::unit_y()),
    };
    let answer = geom_brep::curve_face::cross(&span, &surface, band());
    assert!(
        matches!(
            &answer,
            Ok(found) if matches!(
                found.meetings[..],
                [
                    geom_brep::curve_face::Meeting {
                        on_span: OnSpan::Joined {
                            end: geom_brep::curve_pair::SpanEnd::Start,
                            ..
                        },
                        kind: MeetingKind::Touch { .. },
                        ..
                    },
                    geom_brep::curve_face::Meeting {
                        on_span: OnSpan::Joined {
                            end: geom_brep::curve_pair::SpanEnd::Stop,
                            ..
                        },
                        kind: MeetingKind::Touch { .. },
                        ..
                    }
                ]
            )
        ),
        "the crescent's tip is each end's touch, by its runs: {answer:?}"
    );
    // The planar lane sets the dip aside beside an end on the face, as it
    // did the window: the conic's belly is within the band, so nothing
    // pierces. Beside an end off the face the meeting stands, for the
    // face reading.
    for (on_face, kept) in [(false, 2), (true, 0)] {
        let read = super::end_owned_tangencies(
            &span,
            (origin, normal),
            answer.clone(),
            |_| on_face,
            band(),
        );
        assert!(
            matches!(&read, Ok(found) if found.meetings.len() == kept),
            "the end on the face: {on_face}: {read:?}"
        );
    }
}

/// **A tangency window wholly inside the span keeps the frontier**: the
/// arc of [`crescent`]'s circle from `−0.1` to `0.1` holds the crest, and
/// the window over the crest, within the band of the plane throughout,
/// reaches neither end. The planar lane's frontier stands, as for any
/// window inside the span that the face may hold.
///
/// Red where a window is set aside without reaching an end.
#[test]
fn a_tangency_window_wholly_inside_the_span_keeps_the_frontier() {
    let (circle, (s, _), origin, normal) = crescent(0.0);
    let span = geom_brep::curve_pair::Span::new(&circle, (-0.1, 0.1));
    let answer = Err(geom_brep::curve_face::CrossRefusal {
        beside_ends: Vec::new(),
        found: Vec::new(),
        windows: vec![tangency((-s, s))],
    });
    let got = left(&span, (origin, normal), answer, true);
    assert!(
        got.iter().any(is_tangency),
        "a window inside the span keeps its frontier: {got:?}"
    );
}
