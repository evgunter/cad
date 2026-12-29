//! The pierce lane's pinned rows: a grazing edge across a thin notch,
//! strip, slot or hole of a cap face, near or across a half-disc cap's
//! arc, or through a boundary vertex; and an edge in a far-origined
//! plane.
use super::*;
use crate::test_support_fixtures::{Left, left};
use geom_core::Interval;

/// The edge grazes the cap plane `z = 1` and crosses it at `x = 0.5`,
/// `y = 0.45`, inside a V notch of half-width `0.1·w` there (outside
/// the face), its ends at `x = 0.2` and `0.8`.
pub(super) fn notch_read<T: Decide + crate::props::AtRestPolicy>(
    w: f64,
    far: (f64, f64),
    off: f64,
    band: Band,
) -> Result<(Found, Vec<String>), String> {
    let profile = [
        (0.0, 0.0),
        (0.5 - w, 0.0),
        (0.5, 0.5),
        (0.5 + w, 0.0),
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
    ];
    cap_read::<T>(&profile, far, off, band)
}

/// The same edge over a cap strip `|x − 0.5| < h`: the crossing at its
/// middle, `h` inside it.
pub(super) fn strip_read<T: Decide + crate::props::AtRestPolicy>(
    h: f64,
    far: (f64, f64),
    off: f64,
    band: Band,
) -> Result<(Found, Vec<String>), String> {
    let profile = [
        (0.5 - h, 0.0),
        (0.5 + h, 0.0),
        (0.5 + h, 1.0),
        (0.5 - h, 1.0),
    ];
    cap_read::<T>(&profile, far, off, band)
}

fn cap_read<T: Decide + crate::props::AtRestPolicy>(
    profile: &[(f64, f64)],
    far: (f64, f64),
    off: f64,
    band: Band,
) -> Result<(Found, Vec<String>), String> {
    std::panic::catch_unwind(|| {
        let mut prism =
            crate::test_support_fixtures::prism_z::<T>(profile, 0.0, 1.0, Tol::witness());
        let face = prism.top_face;
        move_origin(
            &mut prism.body,
            face,
            Point3::new(far.0, far.1, 1.0).map(T::from_f64),
        );
        let ends = [
            Point3::new(0.2, 0.45, 1.0 + off),
            Point3::new(0.8, 0.45, 1.0 - off),
        ];
        let errors = Pair::new(&prism.body, face, ends.map(|p| p.map(T::from_f64))).read(band);
        (
            found(&errors),
            errors
                .iter()
                .map(|e| format!("{e:?}").chars().take(200).collect())
                .collect(),
        )
    })
    .map_err(|_| "panicked (its message is on stderr)".to_string())
}

/// **A grazing edge crossing a face's plane inside a thin notch is no
/// pierce**: the crossing stands `1e-5` (`2e-4` with the origin 42 m
/// off) inside the notch, far past `2Kε` from its sides; both ends of
/// the placement's span read `In` beyond the notch, so they answer
/// only once the notch's sides are read clear of the span.
#[test]
fn a_crossing_inside_a_thin_notch_is_no_pierce() {
    let band = Band::new(1e-12, 1e-11).unwrap();
    for (w, far) in [(1e-4, (0.0, 0.0)), (2e-3, (30.0, 30.0))] {
        for (scalar, got) in [
            ("f64", notch_read::<f64>(w, far, 1.5e-11, band).map(|x| x.0)),
            (
                "Interval",
                notch_read::<Interval>(w, far, 1.5e-11, band).map(|x| x.0),
            ),
        ] {
            assert!(
                matches!(got, Ok(Found::Nothing | Found::Refused)),
                "notch half-width {:e}, origin {far:?}, {scalar}: {got:?}",
                0.1 * w
            );
        }
    }
}

/// **A grazing edge crossing a thin strip face's plane at the strip's
/// middle pierces it**: `2e-4` (`1e-5` near the origin) inside each
/// side; both ends of the placement's span read `Out` past the strip,
/// so they answer only once its sides are read clear of the span.
#[test]
fn a_crossing_inside_a_thin_strip_is_a_pierce() {
    let band = Band::new(1e-12, 1e-11).unwrap();
    for (h, far, off) in [(2e-4, (30.0, 30.0), 1.5e-11), (1e-5, (0.0, 0.0), 1.5e-11)] {
        for (scalar, got) in [
            ("f64", strip_read::<f64>(h, far, off, band).map(|x| x.0)),
            (
                "Interval",
                strip_read::<Interval>(h, far, off, band).map(|x| x.0),
            ),
        ] {
            assert!(
                matches!(got, Ok(Found::Pierce | Found::Refused)),
                "strip half-width {h:e}, origin {far:?}, {scalar}: {got:?}"
            );
        }
    }
}

/// **An edge lying in a face's plane, the plane's origin 950 m off,
/// does not panic at `Interval`**: both residuals' enclosures straddle
/// zero past the band's zero, so the `[P, N]` branch is read, and a
/// lever that reads at most ε there rules that branch out.
#[test]
fn an_edge_in_a_far_origined_plane_does_not_panic_at_interval() {
    let band = Band::new(1e-12, 1e-11).unwrap();
    let pose = Pose {
        far: (-947.176_348_895_219_8, 88.292_226_138_031_99),
        depth: 0.174_060_838_769_796_22,
        off: -3.667_677_545_687_027e-13,
        across: 0.234_866_643_068_815_6,
    };
    let (o, n) = plane(&pose);
    let ends = tilted_ends(&pose, n, -0.063_050_604_584_334_09);
    let got = read_ends::<Interval>(o, ends, band);
    assert!(got.is_ok(), "{got:?}");
}

/// The ends `x₀`, `x₁` of a grazing edge along `x` at height `y` over
/// the cap `z = 1`, `2⁻³⁶` either side of it (both exact), so the
/// crossing is at `(x₀ + x₁)/2` exactly.
fn level_ends(x: (f64, f64), y: f64) -> [Point3<f64>; 2] {
    let off = 2f64.powi(-36);
    [
        Point3::new(x.0, y, 1.0 + off),
        Point3::new(x.1, y, 1.0 - off),
    ]
}

/// The pair read on `face` of `body`, its plane's stored origin first
/// moved to `(30, 30, 1)`, at ε = 1e-12.
fn far_read(mut body: Body<f64>, face: FaceKey, ends: [Point3<f64>; 2]) -> Found {
    let band = Band::new(1e-12, 1e-11).unwrap();
    move_origin(&mut body, face, Point3::new(30.0, 30.0, 1.0));
    found(&Pair::new(&body, face, ends).read(band))
}

/// **A crossing on a boundary vertex the span passes through is no
/// pierce**: a V notch hangs from the cap's far edge to its apex at
/// `(0.5, 0.45)`, and the edge crosses the plane exactly there. Both
/// ends of the millimetre span read `In` and no boundary edge's
/// interior meets the span's, so only the apex's own reading on the
/// span keeps the ends from answering for the crossing.
#[test]
fn a_crossing_on_a_boundary_vertex_inside_the_span_is_no_pierce() {
    let profile = [
        (0.0, 0.0),
        (1.0, 0.0),
        (1.0, 1.0),
        (0.6, 1.0),
        (0.5, 0.45),
        (0.4, 1.0),
        (0.0, 1.0),
    ];
    let prism = crate::test_support_fixtures::prism_z::<f64>(&profile, 0.0, 1.0, Tol::witness());
    let got = far_read(prism.body, prism.top_face, level_ends((0.25, 0.75), 0.45));
    assert!(
        matches!(got, Found::Nothing | Found::Refused),
        "a pierce read at the notch's apex: {got:?}"
    );
}

/// The body's level planar face whose stored origin stands at `z`.
fn top_at(body: &Body<f64>, z: f64) -> FaceKey {
    body.faces()
        .find(|(_, f)| {
            matches!(body.get_surface(f.surface),
                Ok(geom::Surface::Plane { frame, .. })
                    if frame.axis().z.abs() > 0.5 && frame.origin().z == z)
        })
        .map(|(k, _)| k)
        .expect("a level face at z")
}

/// The half-disc cap of `radius` about `(cx, cy, 1)` in the plane
/// `z = 1`, on the `+y` side of its chord: the circle's arc there, an
/// intersection of a cylinder with the plane, closed by its chord
/// ([`crate::test_support_fixtures::arc_cap`] at `T`). Its plane's
/// stored origin is then moved to `(ox, oy, 1)`.
fn half_disc<T: Decide + crate::props::AtRestPolicy>(
    (cx, cy): (f64, f64),
    radius: f64,
    (ox, oy): (f64, f64),
) -> (Body<T>, FaceKey) {
    let carrier = geom::Curve3::circle(
        Point3::new(cx, cy, 1.0).map(T::from_f64),
        Vec3::new(T::zero(), T::zero(), T::one()),
        geom_core::Size::fixture(T::from_f64(radius)),
        Vec3::new(T::one(), T::zero(), T::zero()),
    );
    let (mut body, cap) = crate::test_support_fixtures::arc_cap(
        carrier,
        (T::zero(), T::pi()),
        Vec3::new(T::zero(), T::zero(), T::zero()),
        Tol::witness(),
    );
    move_origin(&mut body, cap, Point3::new(ox, oy, 1.0).map(T::from_f64));
    (body, cap)
}

/// What the [`half_disc`] cap at `T` and the grazing edge [`level_ends`]
/// `(x, y)` find at ε = 1e-12, and the predicates its escalations name.
/// The cap is planar and bounded by an arc, so it is no polygon.
fn half_disc_read<T: Decide + crate::props::AtRestPolicy>(
    centre: (f64, f64),
    radius: f64,
    origin: (f64, f64),
    (x, y): ((f64, f64), f64),
) -> (Found, Vec<geom_core::Predicate>) {
    let band = Band::new(1e-12, 1e-11).unwrap();
    let (body, cap) = half_disc::<T>(centre, radius, origin);
    let pair = Pair::new(&body, cap, level_ends(x, y).map(|p| p.map(T::from_f64)));
    assert!(!pair.f().polygon, "the cap is no polygon");
    let errors = pair.read(band);
    (found(&errors), escalated(&errors))
}

/// **A crossing far from a face's curved edge is read a pierce at both
/// scalars**: the unit [`half_disc`] cap crossed half a metre from its
/// arc and from its chord, by a millimetre span whose ends both read
/// `In`, so the arc's clearance from the span's middle passes its
/// half-length and its reach. The cap stands about its centre `(0, 0)`
/// and at `(990, 0)`, its far side 9 m inside the session box, its
/// plane's stored origin 42 m from it each time.
#[test]
fn a_crossing_far_from_a_curved_edge_is_a_pierce() {
    for (cx, ox) in [(0.0, 30.0), (990.0, 1020.0)] {
        let x = (cx - 0.25, cx + 0.25);
        for (scalar, (got, rows)) in [
            (
                "f64",
                half_disc_read::<f64>((cx, 0.0), 1.0, (ox, 30.0), (x, 0.5)),
            ),
            (
                "Interval",
                half_disc_read::<Interval>((cx, 0.0), 1.0, (ox, 30.0), (x, 0.5)),
            ),
        ] {
            assert_eq!(
                got,
                Found::Pierce,
                "at {cx} m, {scalar}: refused by {rows:?}"
            );
        }
    }
}

/// **A crossing grazing a face's curved edge, or inside it, is never
/// read clear at `Interval`, nor at `f64` where the edge stands off the
/// plane past the admission floor at its placed crossing**: the unit
/// [`half_disc`] cap crossed under its arc's top `(0, 1)`, `5e-12` inside
/// it (in the band), and `4e-7` inside. The edge's slope off the plane
/// is `2⁻³⁶` of its length ([`level_ends`]), so at `f64` the crossing is
/// placed a part of a millimetre along it, where the edge stands within
/// rounding of the plane: a verdict read there is the edge's contact
/// within rounding ([`pierce_span`]). Red where a placed crossing
/// standing past the floor is read `Nothing`.
#[test]
fn a_crossing_grazing_or_inside_a_curved_edge_is_not_read_clear() {
    let band = Band::new(1e-12, 1e-11).unwrap();
    for (what, y) in [("grazing", 1.0 - 5e-12), ("inside", 1.0 - 4e-7)] {
        let at = ((-0.25, 0.25), y);
        let (got, rows) = half_disc_read::<Interval>((0.0, 0.0), 1.0, (30.0, 30.0), at);
        assert!(
            matches!(got, Found::Pierce | Found::Refused),
            "{what}, Interval: read {got:?}, refused by {rows:?}"
        );
        let (got, rows) = half_disc_read::<f64>((0.0, 0.0), 1.0, (30.0, 30.0), at);
        let (body, cap) = half_disc::<f64>((0.0, 0.0), 1.0, (30.0, 30.0));
        let height = Pair::new(&body, cap, level_ends(at.0, at.1)).placed_height(band);
        assert!(
            matches!(got, Found::Pierce | Found::Refused)
                || height.is_some_and(|h| h <= geom_core::tolerance::ADMISSION_FLOOR),
            "{what}, f64: read {got:?} at a place {height:?} off, refused by {rows:?}"
        );
    }
}

/// **A span standing off the plane past the band is not read clear**: a
/// slot `|x − 0.5| < 0.03` cut into the cap from its far edge, the edge
/// crossing the plane exactly at the slot's middle, the plane's stored
/// origin moved to `(1000, −1000, 1)`, at ε = 2.5e-13 and K = 4. The
/// residuals' charge, about `2.5e-12`, lifts the span's ends that far
/// off the plane, so the slot's sides stand past `Kε` from the span in
/// 3D, though their projections cross it. Both ends read `In`; only the
/// span's height keeps them from answering for the crossing.
#[test]
fn a_span_standing_off_the_plane_past_the_band_is_not_read_clear() {
    fn read<T: Decide + crate::props::AtRestPolicy>() -> Found {
        let band = Band::new(2.5e-13, 1e-12).unwrap();
        let slot = [
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (0.53, 1.0),
            (0.53, 0.3),
            (0.47, 0.3),
            (0.47, 1.0),
            (0.0, 1.0),
        ];
        let mut prism = crate::test_support_fixtures::prism_z::<T>(&slot, 0.0, 1.0, Tol::witness());
        let face = prism.top_face;
        move_origin(
            &mut prism.body,
            face,
            Point3::new(1000.0, -1000.0, 1.0).map(T::from_f64),
        );
        let ends = level_ends((0.25, 0.75), 0.45).map(|p| p.map(T::from_f64));
        found(&Pair::new(&prism.body, face, ends).read(band))
    }
    for (scalar, got) in [("f64", read::<f64>()), ("Interval", read::<Interval>())] {
        assert!(
            matches!(got, Found::Nothing | Found::Refused),
            "{scalar}: a pierce read at the slot's middle: {got:?}"
        );
    }
}

/// The edge's ends, tilted along the plane by `tilt` of its length.
pub(super) fn tilted_ends(pose: &Pose, normal: Vec3<f64>, tilt: f64) -> [Point3<f64>; 2] {
    let [(x0, y0), (x1, y1)] = [PROFILE[0], PROFILE[1]];
    let along = normal.cross(Vec3::new(0.0, 0.0, 1.0)).normalize();
    let aim = Point3::new(
        x0 + (x1 - x0) * pose.across,
        y0 + (y1 - y0) * pose.across,
        1.0 - pose.depth,
    );
    let half = Vec3::new(0.0, 0.0, 0.5) + along * (0.5 * tilt);
    [
        aim - half + normal * pose.off,
        aim + half - normal * pose.off,
    ]
}

/// The pair read at `T` on side face 0, its stored origin at `o`, a
/// panic caught.
pub(super) fn read_ends<T: Decide + crate::props::AtRestPolicy>(
    o: Point3<f64>,
    ends: [Point3<f64>; 2],
    band: Band,
) -> Result<Found, String> {
    std::panic::catch_unwind(|| {
        let mut prism =
            crate::test_support_fixtures::prism_z::<T>(&PROFILE, 0.0, 1.0, Tol::witness());
        let face = prism.side_faces[0];
        let lift = |p: Point3<f64>| p.map(T::from_f64);
        move_origin(&mut prism.body, face, lift(o));
        found(&Pair::new(&prism.body, face, ends.map(lift)).read(band))
    })
    .map_err(|_| "panicked (its message is on stderr)".to_string())
}

/// **A crossing in a hole is no pierce at `Interval`, nor at `f64`
/// where the edge stands off the plane past the admission floor at its
/// placed crossing**: the block `[0, 3] × [0, 2] × [0, 2]` holed at
/// `x ∈ [1, 2]`, `y ∈ [0.5, 1.5]`, its top's stored origin 140 m off, an
/// 80 m edge grazing the top along `y = 1` and crossing it at the hole's
/// centre. The edge's slope off the plane is about `3·10⁻¹³`, so at
/// `f64` the crossing is placed up to about a metre along it, where it
/// stands within rounding of the plane ([`pierce_span`]).
#[test]
fn a_crossing_in_a_hole_is_no_pierce() {
    let band = Band::new(1e-12, 1e-11).unwrap();
    let top = top_at(
        &crate::test_support_fixtures::holed_block::<f64>(3.0, &[1.5], Tol::witness()),
        2.0,
    );
    fn body<T: Decide + crate::props::AtRestPolicy>(top: FaceKey) -> Body<T> {
        let mut body = crate::test_support_fixtures::holed_block::<T>(3.0, &[1.5], Tol::witness());
        move_origin(
            &mut body,
            top,
            Point3::new(100.0, -100.0, 2.0).map(T::from_f64),
        );
        body
    }
    let ends = |off: f64| {
        [
            Point3::new(-38.5, 1.0, 2.0 + off),
            Point3::new(41.5, 1.0, 2.0 - off),
        ]
    };
    for off in [1.2e-11, 1.5e-11] {
        let b = body::<Interval>(top);
        let pair = Pair::new(&b, top, ends(off).map(|p| p.map(Interval::from_f64)));
        let f = pair.f();
        assert!(f.polygon && f.loops.len() == 2, "a polygon with one ring");
        let got = found(&pair.read(band));
        assert_ne!(
            got,
            Found::Pierce,
            "off {off:e}, Interval: a pierce in the hole"
        );
        let b = body::<f64>(top);
        let pair = Pair::new(&b, top, ends(off));
        let got = found(&pair.read(band));
        let height = pair.placed_height(band);
        assert!(
            got != Found::Pierce
                || height.is_some_and(|h| h <= geom_core::tolerance::ADMISSION_FLOOR),
            "off {off:e}, f64: a pierce in the hole, at a place {height:?} off"
        );
    }
}

/// **A grazing edge far inside a far-origined face is read a pierce at
/// both scalars**: side face 0's edge crossed 0.3 m below its top, its
/// stored origin 1, 30 and 300 m off along its plane, the edge's slope
/// off it from `0.2` down to `2e-5`, at ε = 1e-12. The placement's span
/// is read on the edge's own line, so at [`Interval`] its rounded ends
/// do not turn it.
#[test]
fn a_grazing_edge_far_inside_a_far_origined_face_is_read_pierced_at_both_scalars() {
    let band = Band::new(1e-12, 1e-11).unwrap();
    for far in [1.0, 30.0, 300.0] {
        for off in [1e-1, 3e-2, 1e-2, 3e-3, 1e-3, 1e-4, 1e-5] {
            let pose = Pose {
                far: (far, far),
                depth: 0.3,
                off,
                across: 0.5,
            };
            for (scalar, got) in [
                ("f64", read::<f64>(&pose, band)),
                ("Interval", read::<Interval>(&pose, band)),
            ] {
                assert_eq!(got, Found::Pierce, "{scalar}, {pose:?}");
            }
        }
    }
}

/// `read` in a symbolic session of the drive's budget.
fn over_a_box<R>(read: impl FnOnce() -> R) -> R {
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    geom_core::sym::with_session(budget, read).0
}

/// The scalar a drive's leaf replays at.
type Boxed = geom_core::Sym<Interval>;

/// The parameter `name` over `at ± half`.
fn boxed(name: &str, at: f64, half: f64) -> Boxed {
    let (lo, hi) = (at - half, at + half);
    Boxed::param_over(
        geom_core::ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(lo, hi),
        lo,
        hi,
    )
}

/// An edge from `(x, 0.3, 0)`, two long, leaning along `x` by the angle
/// `lean`: at 0.3 it meets the plane `z = 1` near `x + 0.31`.
fn leaning<T: Decide>(x: T, lean: T) -> [Point3<T>; 2] {
    let f = T::from_f64;
    let (sin, cos) = lean.sin_cos();
    let (long, y) = (f(2.0), f(0.3));
    [
        Point3::new(x, y, f(0.0)),
        Point3::new(x + sin * long, y, cos * long),
    ]
}

/// What is found of a [`leaning`] edge against the unit square cap `z = 1`,
/// and what it leaves on the record.
fn leaning_read<T: Decide + crate::props::AtRestPolicy>(x: T, lean: T) -> Left<Found> {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let prism = crate::test_support_fixtures::prism_z::<T>(&square, 0.0, 1.0, tol);
    let ends = leaning(x, lean);
    left(|| found(&Pair::new(&prism.body, prism.top_face, ends).read(band)))
}

/// **A crossing over a box on its edge's lean is decided as every member
/// decides it**, and leaves the record that they do: a leaning edge through the
/// plane of the unit square cap `z = 1`. The crossing's span is a rounding long
/// at every lean, and is read so: its length is held, not taken back out of its
/// two ends, whose fractions of the chord move with the lean. Inside the cap it
/// is a pierce, a third of a metre outside it nothing, and nothing is left
/// undecided either way.
///
/// **An edge whose crossing meets the cap's side inside the box is still
/// refused**: its foot boxed so that the crossing passes `x = 1`.
#[test]
fn a_crossing_over_a_box_on_the_edges_lean_is_decided() {
    for half in [1e-4, 1e-3] {
        let over = |x: f64, by: f64| {
            over_a_box(|| {
                let foot = if by > 0.0 {
                    boxed("pierce_foot", x, by)
                } else {
                    Boxed::from_f64(x)
                };
                leaning_read(foot, boxed("pierce_lean", 0.3, half))
            })
        };
        for (x, want) in [(0.3, Found::Pierce), (1.0, Found::Nothing)] {
            let over = over(x, 0.0);
            let pose = format!("± {half:e}, the foot at {x}");
            assert!(over.read == want && !over.open, "{pose}: {over:?}");
            for m in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                let member = leaning_read(x, 0.3 + m * half);
                assert_eq!(member, over, "{pose}, the member at {m}");
            }
        }
        let over = over(0.69, 1e-2);
        assert!(
            over.read == Found::Refused && over.open,
            "± {half:e}, across the side: {over:?}"
        );
    }
}
