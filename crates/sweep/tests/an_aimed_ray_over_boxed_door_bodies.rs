//! **An aimed ray over a boxed door body reads no side a member
//! lacks** (`topo`'s side reader, `side_reader::aimed_ray`).
//!
//! Every body here is built through a sweep door at the symbolic box
//! scalar, so every member is a solid whose side at infinity is `Out`,
//! and an aimed ray starts beyond every face whatever it aims at: a
//! reading of `Side(In)` over any box, from any aim and any normal, is a
//! wrong side. These rows look for one.
//!
//! The plain prisms are the slab's kind; the others are curved bodies
//! over a box: a filleted prism and a disc of boxed depth (cylinder
//! walls under moving arc-edged caps), and a cylinder and a cone frustum
//! of boxed radius (the curved carrier itself moves). One curved body
//! is admitted over a box: the disc of boxed radius drawn by the circle
//! verb, whose arcs store the radius the verb gated and whose walls and
//! two-arc caps turn their frames onto the recorded radial
//! ([`the_circle_verbs_disc_of_boxed_radius_is_admitted_and_read`]).
//! The doors refuse the other curved bodies over every box drawn here
//! (their arcs come through the fixture table, which records no
//! radial), and the rows say so in what they print; each is read the
//! day its door admits it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;

use geom_core::{
    Band, Interval, ParamSymbol, Point2, Point3, Real, Sym, SymBudget, SymRules, Tol, Vec3,
};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use sweep::test_support::{finished, prism, prism_on, revolved_about_y_at, sketch_from_axes};
use sweep::{ExtrudeSide, Extrusion, Revolution, RevolveAxis, extrude, revolve};
use topo::Body;

type Boxed = Sym<Interval>;

fn c(x: f64) -> Boxed {
    Boxed::from_f64(x)
}

/// A boxed prism through the extrude door, or the door's refusal as
/// text: a wide box is refused by the door before any reader runs.
fn boxed_prism(
    verts: Vec<(Point2<Boxed>, Boxed)>,
    h: Boxed,
    tol: Tol,
) -> Result<Body<Boxed>, String> {
    let profile = Profile::new(SketchPlane::<Boxed>::xy(), vec![bulge_loop(verts)])
        .validate(tol)
        .map_err(|e| format!("{e:?}"))?;
    let extrusion = Extrusion::straight(h, ExtrudeSide::Along);
    extrude(&profile, extrusion, tol)
        .map(|built| built.body.into_body())
        .map_err(|e| format!("{e:?}"))
}

/// A boxed full revolve about the sketch's `y` axis through the revolve
/// door, or the refusal as text.
fn boxed_revolve(verts: Vec<(Point2<Boxed>, Boxed)>, tol: Tol) -> Result<Body<Boxed>, String> {
    let profile = Profile::new(SketchPlane::<Boxed>::xy(), vec![bulge_loop(verts)])
        .validate(tol)
        .map_err(|e| format!("{e:?}"))?;
    let axis = RevolveAxis {
        origin: Point2::new(c(0.0), c(0.0)),
        dir: geom_core::Vec2::new(c(0.0), c(1.0)),
    };
    revolve(&profile, axis, Revolution::Full, tol)
        .map(|built| built.body.into_body())
        .map_err(|e| format!("{e:?}"))
}

fn straight(pts: &[(f64, f64)]) -> Vec<(Point2<Boxed>, Boxed)> {
    pts.iter()
        .map(|&(x, y)| (Point2::new(c(x), c(y)), c(0.0)))
        .collect()
}

/// One boxed body: its name, the middle of its boxed parameter, and its
/// build from that parameter.
struct Shape {
    name: &'static str,
    middle: f64,
    build: fn(Boxed, Tol) -> Result<Body<Boxed>, String>,
    /// A point of the body's boundary that moves with the parameter,
    /// at parameter `p` and a turn `u` in `[0, 1)`.
    moving: fn(f64, f64) -> [f64; 3],
}

fn shapes() -> Vec<Shape> {
    vec![
        Shape {
            name: "slab",
            middle: 1.0,
            build: |h, tol| {
                boxed_prism(
                    straight(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
                    h,
                    tol,
                )
            },
            moving: |p, u| {
                let s = 4.0 * u;
                match s as u32 {
                    0 => [s, 0.0, p],
                    1 => [1.0, s - 1.0, p],
                    2 => [3.0 - s, 1.0, p],
                    _ => [0.0, 4.0 - s, p],
                }
            },
        },
        Shape {
            name: "L prism",
            middle: 1.0,
            build: |h, tol| {
                boxed_prism(
                    straight(&[
                        (0.0, 0.0),
                        (1.0, 0.0),
                        (1.0, 0.4),
                        (0.4, 0.4),
                        (0.4, 1.0),
                        (0.0, 1.0),
                    ]),
                    h,
                    tol,
                )
            },
            moving: |p, u| [0.4 + 0.6 * u, 0.4, p],
        },
        Shape {
            name: "filleted prism",
            middle: 1.0,
            build: |h, tol| {
                let quarter = (TAU / 16.0).tan();
                let mut verts =
                    straight(&[(0.0, 0.0), (1.0, 0.0), (1.0, 0.8), (0.8, 1.0), (0.0, 1.0)]);
                verts[2].1 = c(quarter);
                boxed_prism(verts, h, tol)
            },
            moving: |p, u| {
                let a = u * TAU / 4.0;
                [0.8 + 0.2 * a.cos(), 0.8 + 0.2 * a.sin(), p]
            },
        },
        Shape {
            name: "disc",
            middle: 1.0,
            build: |h, tol| {
                boxed_prism(
                    vec![
                        (Point2::new(c(-0.5), c(0.0)), c(1.0)),
                        (Point2::new(c(0.5), c(0.0)), c(1.0)),
                    ],
                    h,
                    tol,
                )
            },
            moving: |p, u| {
                let a = u * TAU;
                [0.5 * a.cos(), 0.5 * a.sin(), p]
            },
        },
        Shape {
            name: "disc of boxed radius, the circle verb's",
            middle: 0.7,
            build: |r, tol| {
                let circle = profile::circle(Point2::new(c(0.0), c(0.0)), r, tol)
                    .map_err(|e| format!("{e:?}"))?;
                let profile = profile::ConstructedProfile::new(
                    SketchPlane::<Boxed>::xy(),
                    vec![circle.into()],
                )
                .validate(tol)
                .map_err(|e| format!("{e:?}"))?;
                let extrusion = Extrusion::straight(c(1.0), ExtrudeSide::Along);
                extrude(&profile, extrusion, tol)
                    .map(|built| built.body.into_body())
                    .map_err(|e| format!("{e:?}"))
            },
            moving: |p, u| {
                let a = u * TAU;
                [p * a.cos(), p * a.sin(), (7.0 * u).fract()]
            },
        },
        Shape {
            name: "cylinder of boxed radius",
            middle: 0.7,
            build: |r, tol| {
                let z = c(0.0);
                boxed_revolve(
                    vec![
                        (Point2::new(c(0.0), c(0.0)), z),
                        (Point2::new(r, c(0.0)), z),
                        (Point2::new(r, c(1.0)), z),
                        (Point2::new(c(0.0), c(1.0)), z),
                    ],
                    tol,
                )
            },
            moving: |p, u| {
                let a = u * TAU;
                [p * a.cos(), (7.0 * u).fract(), p * a.sin()]
            },
        },
        Shape {
            name: "cylinder of boxed height",
            middle: 1.0,
            build: |h, tol| {
                let z = c(0.0);
                boxed_revolve(
                    vec![
                        (Point2::new(c(0.0), c(0.0)), z),
                        (Point2::new(c(0.7), c(0.0)), z),
                        (Point2::new(c(0.7), h), z),
                        (Point2::new(c(0.0), h), z),
                    ],
                    tol,
                )
            },
            moving: |p, u| {
                let a = u * TAU;
                [0.7 * a.cos(), p, 0.7 * a.sin()]
            },
        },
        Shape {
            name: "frustum of boxed top radius",
            middle: 0.6,
            build: |r, tol| {
                let z = c(0.0);
                boxed_revolve(
                    vec![
                        (Point2::new(c(0.0), c(0.0)), z),
                        (Point2::new(c(1.0), c(0.0)), z),
                        (Point2::new(r, c(1.0)), z),
                        (Point2::new(c(0.0), c(1.0)), z),
                    ],
                    tol,
                )
            },
            moving: |p, u| {
                let a = u * TAU;
                [p * a.cos(), 1.0, p * a.sin()]
            },
        },
    ]
}

/// Runs `read` on `shape` over its parameter in `[lo, hi]`, in a
/// symbolic session.
fn over<R>(
    shape: &Shape,
    lo: f64,
    hi: f64,
    read: impl FnOnce(&Body<Boxed>, Band) -> R,
) -> Result<R, String> {
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    over_within(budget, shape, lo, hi, read)
}

/// [`over`] in a session of `budget`.
fn over_within<R>(
    budget: SymBudget,
    shape: &Shape,
    lo: f64,
    hi: f64,
    read: impl FnOnce(&Body<Boxed>, Band) -> R,
) -> Result<R, String> {
    over_in(budget, SymRules::shipped(), shape, lo, hi, read)
}

/// [`over`] in a session of `rules`.
fn over_rules<R>(
    rules: SymRules,
    shape: &Shape,
    lo: f64,
    hi: f64,
    read: impl FnOnce(&Body<Boxed>, Band) -> R,
) -> Result<R, String> {
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    over_in(budget, rules, shape, lo, hi, read)
}

fn over_in<R>(
    budget: SymBudget,
    rules: SymRules,
    shape: &Shape,
    lo: f64,
    hi: f64,
    read: impl FnOnce(&Body<Boxed>, Band) -> R,
) -> Result<R, String> {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    geom_core::sym::with_session_rules(budget, rules, || {
        let p = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("boxed_door_parameter")),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        );
        (shape.build)(p, tol).map(|body| read(&body, band))
    })
    .0
}

/// What a reading is, for the tallies.
fn kind(reading: &str) -> &'static str {
    if reading.contains("Side(In)") {
        "IN"
    } else if reading.contains("Side(Out)") {
        "out"
    } else if reading.contains("SetAside(Crossing") {
        "aside:crossing"
    } else if reading.contains("SetAside(Graze") {
        "aside:graze"
    } else if reading.contains("SetAside(Corner") || reading.contains("SetAside(Wedge") {
        "aside:corner"
    } else if reading.contains("SetAside(Limit") {
        "aside:limit"
    } else if reading.contains("Pair(") {
        "pair"
    } else if reading.contains("no aim") {
        "no aim"
    } else {
        "other"
    }
}

fn tally(readings: &[String]) -> String {
    let mut counts = std::collections::BTreeMap::<&str, usize>::new();
    for r in readings {
        *counts.entry(kind(r)).or_default() += 1;
    }
    format!("{counts:?}")
}

/// **Every face's own aim, over boxes from a millionth to three tenths
/// of the parameter**: no aim reads `In`. The table of what each width
/// reads is printed (how wide a box each body's rays still read at),
/// asserted only for the wrong side.
///
/// **What this can go red on:** a reading of the side no member has, and
/// nothing else. A reading lost is not a wrong one, so a change that
/// only sets more rays aside leaves it green; and it stayed green with
/// an undecided edge gap read as an edge met in `edge_meets`, alone and
/// with the edge read off its two vertices, where
/// `topo`'s `a_ray_beside_a_moving_silhouette_edge_is_set_aside_at_it`
/// is red and eighteen of its rays read the wrong side. Its draws do not put a
/// ray beside a moving silhouette edge closely enough, so it is evidence
/// that these draws find no wrong side, not that the edge reading is
/// sound.
#[test]
fn no_aim_of_a_boxed_door_body_reads_in() {
    let eps = Tol::witness().eps();
    for shape in shapes() {
        for half in [1e-6, 1e-4, 1e-3, 1e-2, 0.025, 0.05, 0.1, 0.2, 0.3] {
            let (lo, hi) = (shape.middle - half, shape.middle + half);
            let readings = match over(&shape, lo, hi, |body, band| {
                topo::test_support::each_aim(body, band)
            }) {
                Ok(readings) => readings,
                Err(refusal) => {
                    let short: String = refusal.chars().take(160).collect();
                    println!(
                        "ε {eps:e} {} ±{half:e}: the door refuses: {short}",
                        shape.name
                    );
                    continue;
                }
            };
            println!("ε {eps:e} {} ±{half:e}: {}", shape.name, tally(&readings));
            for r in &readings {
                assert!(
                    kind(r) != "IN",
                    "{} over [{lo}, {hi}] at ε {eps:e}: a wrong side: {r}",
                    shape.name
                );
            }
        }
    }
}

/// How many of the slab's six aims read `Out` over depth `1 ± half`,
/// and what the reader's own rays read ([`topo::test_support::aimed_rays`]).
fn slab_reads(half: f64) -> (usize, Vec<String>) {
    let slab = &shapes()[0];
    assert_eq!(slab.name, "slab");
    over(slab, 1.0 - half, 1.0 + half, |body, band| {
        let each = topo::test_support::each_aim(body, band);
        for r in &each {
            assert!(kind(r) != "IN", "depth 1 ± {half}: a wrong side: {r}");
        }
        (
            each.iter().filter(|r| kind(r) == "out").count(),
            topo::test_support::aimed_rays(body, band),
        )
    })
    .expect("the door builds a slab")
}

/// **The door's slab reads its side by every face's own ray over a box
/// half its depth wide.** The extrude door's leaf at the symbolic box
/// scalar, its plane normals and edge lines the door's own: at depth
/// `1 ± 0.25` all six aims read `Out`, the walls' included, whose aims
/// hang a fixed step under their moving top edges; at `1 ± 0.3` both
/// caps' rays read `Out`. At both the reader's rays answer `Out` (no
/// volume). Every member is a solid whose side at infinity is `Out`
/// (three are read at `f64`).
///
/// **Red where** (in `geom-core`, `sym::read`'s `make`) the read door's
/// first-order form's remainder is not bounded by its range: at `± 0.25`
/// the walls' rays stop at the top cap's turn.
///
/// At `± 0.3` a wall's ray stops at the top cap's turn about the
/// crossing, whose margin is invalid
/// (`work/readreach/a-walls-ray-stops-at-the-top-caps-turn-past-three-tenths.md`).
#[test]
fn a_door_slab_reads_its_side_by_every_faces_own_ray_over_a_wide_box() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    for depth in [0.75, 1.0, 1.25] {
        let member = prism::<f64>(
            [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
                .iter()
                .map(|&(x, y)| (Point2::new(x, y), 0.0))
                .collect(),
            depth,
            tol,
        );
        assert_eq!(
            topo::test_support::aimed_rays(&member, band),
            ["Ok(Side(Out))"],
            "the member of depth {depth}"
        );
    }
    for (half, aims) in [(0.25, 6), (0.3, 2)] {
        let (out, rays) = slab_reads(half);
        assert_eq!(
            out, aims,
            "depth 1 ± {half}: the aims that read (six: every face's; two: the caps')"
        );
        assert_eq!(
            rays,
            ["Ok(Side(Out))"],
            "depth 1 ± {half}: the reader's rays"
        );
    }
}

/// **A ray whose own crossing is as wide as the box reads no pair.**
/// With the read door shut, at depth `1 ± 0.45` the top cap's ray
/// reaches its count with its own crossing enclosed half a depth either
/// side of its aim, across its exit through the bottom cap: how far apart
/// the two lie along the ray is an enclosure from below zero to past the
/// slab, which is no reading that the caps lie in band of each other.
/// The ray is set aside; the bottom cap's reads `Out`. At `1 ± 0.5` no
/// ray reads, and the reader's rays are unread, so the volume is asked:
/// they do not refuse on a pair.
///
/// With the door open (the shipped session) the top cap's advance to its
/// own plane is read on its expression, where the box's height cancels,
/// so its crossing is no wider than the members': its ray reads `Out` at
/// both widths, as every member of depth `0.5` to `1.5` does.
///
/// **Red where `side_reader::aimed_ray` takes a pair on any undecided
/// gap** (the `in_band` test on the gap `RayHit::pair_as` hands back
/// removed): with the door shut the top cap's ray reads `Pair` at
/// `± 0.45`, and at `± 0.5` the reader refuses `InBand` on caps half a
/// depth apart. Red with the door shut in the shipped session
/// (`read_door` off in `SymRules::shipped`): the reader's rays read
/// unread at `± 0.5`.
#[test]
fn a_ray_whose_own_crossing_is_as_wide_as_the_box_reads_no_pair() {
    // The slab as the door builds it, before its finish: with the read
    // door shut at `1 ± 0.5` no ray reads and the volume straddles zero,
    // so the finish refuses the body this row reads.
    let slab = &Shape {
        build: |h, tol| {
            let square = straight(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
            let profile = Profile::new(SketchPlane::<Boxed>::xy(), vec![bulge_loop(square)])
                .validate(tol)
                .map_err(|e| format!("{e:?}"))?;
            let extrusion = Extrusion::straight(h, ExtrudeSide::Along);
            sweep::test_support::extrude_construction(&profile, extrusion, tol)
                .map(|built| built.body)
                .map_err(|e| format!("{e:?}"))
        },
        ..shapes().swap_remove(0)
    };
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    for depth in [0.5, 1.0, 1.5] {
        let member = prism::<f64>(
            [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
                .iter()
                .map(|&(x, y)| (Point2::new(x, y), 0.0))
                .collect(),
            depth,
            tol,
        );
        assert_eq!(
            topo::test_support::aimed_rays(&member, band),
            ["Ok(Side(Out))"],
            "the member of depth {depth}"
        );
    }
    let mut shut = SymRules::shipped();
    shut.read_door = false;
    // (door, rules, half, the top cap's ray, the reader's rays)
    for (door, rules, half, top, read) in [
        ("open", SymRules::shipped(), 0.45, "out", "Ok(Side(Out))"),
        ("open", SymRules::shipped(), 0.5, "out", "Ok(Side(Out))"),
        ("shut", shut, 0.45, "aside:crossing", "Ok(Side(Out))"),
        ("shut", shut, 0.5, "aside:crossing", "Ok(Unread {"),
    ] {
        let (each, rays) = over_rules(rules, slab, 1.0 - half, 1.0 + half, |body, band| {
            (
                topo::test_support::each_aim(body, band),
                topo::test_support::aimed_rays(body, band),
            )
        })
        .expect("the door builds a slab");
        for r in &each {
            assert!(
                kind(r) != "pair" && kind(r) != "IN",
                "door {door}, depth 1 ± {half}: a pair, or a wrong side: {r}"
            );
        }
        assert_eq!(
            kind(&each[0]),
            top,
            "door {door}, depth 1 ± {half}: the top cap's ray reads {}",
            each[0]
        );
        assert!(
            rays.len() == 1 && rays[0].starts_with(read),
            "door {door}, depth 1 ± {half}: the reader's rays read {rays:?}"
        );
    }
}

/// **A prism whose walls' normals sit on a frame's seam reads its side
/// by its rays at `Interval`.** The unit square on the sketch plane
/// spanned by `(2/3, 2/3, 1/3)` and `(1/3, −2/3, 2/3)`, each third an
/// enclosure a rounding wide, extruded by `1`: two of its walls are
/// square to `(2/3, 2/3, 1/3)`, where `Vec3::orthonormal_basis` chooses
/// between its two frames on `|n_z| − max(|n_x|, |n_y|)/2`, which is
/// zero there. An enclosure of that normal selects both frames, and a
/// reading taken on that frame is as wide as the two are apart.
///
/// **Red where the loops' turn is read on the normal's frame** (the
/// components of `u` and `w` along `normal.orthonormal_basis()` in
/// `solid_contain::planar_cross_dot`): every ray is set aside on the turn of a
/// seam wall, and the reader falls to the volume.
#[test]
fn a_prism_with_walls_on_the_frame_seam_reads_by_its_rays_at_interval() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let iv = Interval::from_f64;
    let (third, two_thirds) = (iv(1.0) / iv(3.0), iv(2.0) / iv(3.0));
    let u = Vec3::new(two_thirds, two_thirds, third);
    let v = Vec3::new(third, iv(0.0) - two_thirds, two_thirds);
    let plane =
        sweep::test_support::sketch_from_axes(Point3::new(iv(0.25), iv(-0.5), iv(1.0)), u, v, tol);
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
        .iter()
        .map(|&(x, y)| (Point2::new(iv(x), iv(y)), iv(0.0)))
        .collect();
    let profile = Profile::new(plane, vec![bulge_loop(square)])
        .validate(tol)
        .unwrap();
    let extrusion = Extrusion::straight(iv(1.0), ExtrudeSide::Along);
    let body = extrude(&profile, extrusion, tol).unwrap().body.into_body();
    assert_eq!(
        topo::test_support::aimed_rays(&body, band),
        ["Ok(Side(Out))"],
        "the reader's rays"
    );
}

/// `rays` aims about `shape` over `[lo, hi]`, each with a normal: half
/// in its bounding box grown by a fifth, half on the boundary that moves
/// with the parameter at a member of the box; the normals are the axes
/// and random unit vectors.
fn draws_about(
    rng: &mut test_utils::fuzz::Rng,
    shape: &Shape,
    lo: f64,
    hi: f64,
    rays: usize,
) -> Vec<([f64; 3], [f64; 3])> {
    (0..rays)
        .map(|k| {
            let aim = if k % 2 == 0 {
                [
                    rng.range(-1.3, 1.3),
                    rng.range(-0.3, 1.4),
                    rng.range(-1.3, 1.4),
                ]
            } else {
                let member = match rng.below(4) {
                    0 => lo,
                    1 => hi,
                    2 => shape.middle,
                    _ => rng.range(lo, hi),
                };
                (shape.moving)(member, rng.unit())
            };
            let normal = match rng.below(8) {
                0 => [1.0, 0.0, 0.0],
                1 => [0.0, 1.0, 0.0],
                2 => [0.0, 0.0, 1.0],
                3 => [0.0, 0.0, -1.0],
                _ => {
                    let v = [
                        rng.range(-1.0, 1.0),
                        rng.range(-1.0, 1.0),
                        rng.range(-1.0, 1.0),
                    ];
                    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-3);
                    [v[0] / n, v[1] / n, v[2] / n]
                }
            };
            (aim, normal)
        })
        .collect()
}

/// **Rays aimed anywhere about a boxed body, from any normal, read no
/// `In`** (counterexample search, shape 1). Half the aims are drawn in
/// the body's bounding box grown by a fifth; the other half are points
/// of the boundary that moves with the parameter, taken at a member of
/// the box, so the ray passes through a moving edge, rim or wall for
/// that member and beside it for the others. Normals are the axes and
/// random unit vectors.
///
/// **What this can go red on:** a reading of the side no member has, and
/// nothing else. A reading lost is not a wrong one, so a change that
/// only sets more rays aside leaves it green; and it stayed green with
/// an undecided edge gap read as an edge met in `edge_meets`, alone and
/// with the edge read off its two vertices, where
/// `topo`'s `a_ray_beside_a_moving_silhouette_edge_is_set_aside_at_it`
/// is red and eighteen of its rays read the wrong side. Its draws do not put a
/// ray beside a moving silhouette edge closely enough, so it is evidence
/// that these draws find no wrong side, not that the edge reading is
/// sound.
#[test]
fn no_ray_about_a_boxed_door_body_reads_in() {
    let mut rng = test_utils::fuzz::start("boxed_door_boxed_rays");
    let replay = test_utils::fuzz::replay();
    let eps = Tol::witness().eps();
    let boxes = test_utils::fuzz::scaled(2);
    let rays = test_utils::fuzz::scaled(40);
    for shape in shapes() {
        let (mut all, mut refused) = (Vec::new(), 0);
        for _ in 0..boxes {
            let half = rng.log_uniform(1e-5, 0.08) * shape.middle;
            let (lo, hi) = (shape.middle - half, shape.middle + half);
            let draws = draws_about(&mut rng, &shape, lo, hi, rays);
            let read = over(&shape, lo, hi, |body, band| {
                let face = body.faces().next().expect("a body has faces").0;
                draws
                    .iter()
                    .map(|&(a, n)| {
                        topo::test_support::ray_at(
                            body,
                            face,
                            Point3::new(c(a[0]), c(a[1]), c(a[2])),
                            Vec3::new(c(n[0]), c(n[1]), c(n[2])),
                            band,
                        )
                    })
                    .collect::<Vec<_>>()
            });
            let Ok(readings) = read else {
                refused += 1;
                continue;
            };
            for (r, (aim, normal)) in readings.iter().zip(&draws) {
                assert!(
                    kind(r) != "IN",
                    "{} over [{lo}, {hi}] at ε {eps:e}, aim {aim:?} normal {normal:?}: a wrong \
                     side: {r} ({replay})",
                    shape.name
                );
            }
            all.extend(readings);
        }
        println!(
            "ε {eps:e} {} rays: {} ({refused} of {boxes} boxes refused by the door)",
            shape.name,
            tally(&all)
        );
        if all.is_empty() {
            println!(
                "ε {eps:e} {}: NOT EXERCISED, the door refuses every box",
                shape.name
            );
        }
    }
}

/// The curved bodies of the translation probe, at `f64`.
fn curved_bodies(tol: Tol) -> Vec<(&'static str, Body<f64>)> {
    let p = |x: f64, y: f64, bulge: f64| (Point2::new(x, y), bulge);
    let quarter = (TAU / 16.0).tan();
    vec![
        (
            "filleted prism",
            prism(
                vec![
                    p(0.0, 0.0, 0.0),
                    p(1.0, 0.0, 0.0),
                    p(1.0, 0.8, quarter),
                    p(0.8, 1.0, 0.0),
                    p(0.0, 1.0, 0.0),
                ],
                1.0,
                tol,
            ),
        ),
        (
            "disc",
            prism(vec![p(-0.5, 0.0, 1.0), p(0.5, 0.0, 1.0)], 1.0, tol),
        ),
        (
            "cone frustum",
            revolved_about_y_at(
                vec![
                    p(0.0, 0.0, 0.0),
                    p(1.0, 0.0, 0.0),
                    p(0.6, 1.0, 0.0),
                    p(0.0, 1.0, 0.0),
                ],
                Revolution::Full,
                tol,
            ),
        ),
        (
            "half torus",
            revolved_about_y_at(
                vec![p(2.5, 0.0, 1.0), p(1.5, 0.0, 1.0)],
                Revolution::Partial(TAU / 2.0),
                tol,
            ),
        ),
        (
            "bead",
            revolved_about_y_at(
                vec![p(2.5, 0.0, 1.0), p(1.5, 0.0, 1.0)],
                Revolution::Full,
                tol,
            ),
        ),
    ]
}

/// **A ray given through a point further along its line reads the same
/// crossings of a curved body**, each advance that much less: `topo`'s
/// own row says so of a brick, and this says it of walls, cones, tori
/// and the edges between them, where the forward tests and the arm are
/// the curved arms' own. The origin is put before the body, inside it
/// and past it. A line whose reading faults is compared by whether it
/// faults (the arm differs, so a decision on the band's edge may not
/// agree; such a disagreement is counted, and bounded, not refused).
#[test]
fn a_ray_given_further_along_its_line_reads_a_curved_body_the_same() {
    let mut rng = test_utils::fuzz::start("boxed_door_translated_rays");
    let replay = test_utils::fuzz::replay();
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let lines = test_utils::fuzz::scaled(300);
    for (name, body) in curved_bodies(tol) {
        let face = body.faces().next().expect("a body has faces").0;
        let counts = |ray: &geom::Ray<f64>| {
            topo::test_support::ray_counts(&body, face, ray, band, (0, false)).map(|mut hits| {
                hits.sort_by(|a, b| a.0.total_cmp(&b.0));
                hits
            })
        };
        let (mut read, mut faulted, mut split) = (0, 0, 0);
        for _ in 0..lines {
            let through = Point3::new(
                rng.range(-2.6, 2.6),
                rng.range(-0.6, 1.1),
                rng.range(-2.6, 2.6),
            );
            let v = Vec3::new(
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
            );
            let d = v.normalize();
            let start = through - d * 8.0;
            let from_start = counts(&geom::Ray::new(start, geom::stated_direction(d)));
            for k in [3.0, 8.0, 8.0 + rng.range(-1.0, 1.0), 16.0] {
                let given = counts(&geom::Ray::starting(
                    start + d * k,
                    geom::stated_direction(d),
                    -k,
                ));
                match (&from_start, &given) {
                    (Ok(a), Ok(b)) => {
                        read += 1;
                        assert_eq!(
                            a.len(),
                            b.len(),
                            "{name}, through {through:?} along {d:?}, origin {k} along: {b:?} \
                             against {a:?} ({replay})"
                        );
                        for (x, y) in a.iter().zip(b) {
                            assert!(
                                (x.0 - k - y.0).abs() < 1e-7
                                    && (x.1 - k - y.1).abs() < 1e-7
                                    && (x.2, x.3) == (y.2, y.3),
                                "{name}, through {through:?} along {d:?}, origin {k} along: \
                                 {y:?} is not {x:?} less {k} ({replay})"
                            );
                        }
                    }
                    (Err(_), Err(_)) => faulted += 1,
                    (a, b) => {
                        split += 1;
                        println!(
                            "{name}, through {through:?} along {d:?}, origin {k} \
                             along: {a:?} against {b:?}"
                        );
                    }
                }
            }
        }
        println!(
            "ε {:e} {name}: {read} read alike, {faulted} faulted alike, {split} \
             read one way and faulted the other",
            tol.eps()
        );
        assert!(
            50 * split <= read + faulted,
            "{name}: {split} lines read one way and faulted the other ({replay})"
        );
    }
}

/// How far a ray aimed along `+z` drifts along `+x` per unit it drops:
/// the aimed incidence and turn's, read off `topo`'s own probe of the
/// same ray (`side_reader::boxed_brick_rows`, where it is computed).
const DRIFT_X: f64 = 0.130_018_027_939_938;

/// **The fixture brick's wrong side, asked of the extrude door's slab**:
/// one fixed ray comes down beside the top edge it drifts toward, enters
/// every member's top cap clear of that edge and leaves through its
/// bottom cap short of the wall, so every member's ray reads `Out`. On
/// `topo`'s boxed brick with exact normals it reads `In` over depths in
/// `[0.05, 0.3]`. Here the body is the door's own, whose stored normals
/// carry the box and which the door refuses over a wide one: this
/// prints, for each box, the door's refusal or the reading, and fails on
/// a wrong side.
///
/// **What this can go red on:** a reading of the side no member has, and
/// nothing else. A reading lost is not a wrong one, so a change that
/// only sets more rays aside leaves it green; and it stayed green with
/// an undecided edge gap read as an edge met in `edge_meets`, alone and
/// with the edge read off its two vertices, where
/// `topo`'s `a_ray_beside_a_moving_silhouette_edge_is_set_aside_at_it`
/// is red and eighteen of its rays read the wrong side. Its draws do not put a
/// ray beside a moving silhouette edge closely enough, so it is evidence
/// that these draws find no wrong side, not that the edge reading is
/// sound.
#[test]
fn a_ray_beside_a_door_slabs_moving_silhouette_edge_reads_no_wrong_side() {
    let slab = shapes().remove(0);
    let eps = Tol::witness().eps();
    let mut wrong = Vec::new();
    for (lo, hi) in [
        (0.28, 0.3),
        (0.2, 0.3),
        (0.1, 0.3),
        (0.05, 0.3),
        (0.05, 0.2),
        (0.02, 0.1),
    ] {
        for margin in [0.002, 0.004, 0.01] {
            let aim = [1.0 - (DRIFT_X * hi + margin), 0.5, hi];
            let read = over(&slab, lo, hi, |body, band| {
                let face = body.faces().next().expect("a slab has faces").0;
                topo::test_support::ray_at(
                    body,
                    face,
                    Point3::new(c(aim[0]), c(aim[1]), c(aim[2])),
                    Vec3::new(c(0.0), c(0.0), c(1.0)),
                    band,
                )
            });
            let short: String = match &read {
                Ok(reading) => reading.chars().take(200).collect(),
                Err(refusal) => format!(
                    "the door refuses: {}",
                    refusal.chars().take(160).collect::<String>()
                ),
            };
            println!("ε {eps:e} door slab, depth in [{lo}, {hi}], margin {margin}: {short}");
            if read.is_ok_and(|r| r.contains("Side(In)")) {
                wrong.push(format!("depth in [{lo}, {hi}], margin {margin}"));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "a ray every member reads Out reads In over the box: {wrong:#?}"
    );
}

/// **The circle verb's disc of boxed radius is admitted, and read.** A
/// disc whose radius is a box up to a tenth wide either way, drawn by
/// `profile::circle` and extruded: the door builds it at every width
/// here (cylinder walls under two-arc caps, all moving with the
/// radius). Of each face's own aim none reads `In`. Up to a box of `1e-4`
/// all four read `Out`; at `1e-2` and `0.05` the two caps' still do, and the
/// two walls' are set aside as crossing the wall that moves with the radius;
/// at `0.1` all four are. Every disc of one radius in the box reads `Out` at
/// all four. Of the rays drawn about it as
/// [`no_ray_about_a_boxed_door_body_reads_in`] draws them, half through
/// the wall that moves with the radius, none reads `In`.
///
/// **What this can go red on:** the door refusing the disc (a circle
/// verb that stores `radius.abs()`, or an arc frame turned onto the
/// start vertex's normalized offset, refuses it from `1e-6` up), a
/// reading of the side no member has, and an own aim that reads more or less
/// than it did: a loss, or a gain to pin once it is shown to be every
/// member's side. It is evidence that these aims
/// find no wrong side on the one curved body a sweep door admits over a
/// box, not that the curved edge reading is sound: it stays green with
/// `topo`'s `reaches_root_in_band` answering reached without deciding,
/// and with `curved_edges::passes` reading an edge it could not place
/// as cleared (three of the rays drawn at `1e-4` then read a side or a
/// graze where they were set aside as crossing, none `In`).
#[test]
fn the_circle_verbs_disc_of_boxed_radius_is_admitted_and_read() {
    let shape = shapes()
        .into_iter()
        .find(|s| s.name.starts_with("disc of boxed radius"))
        .expect("the disc");
    let mut rng = test_utils::fuzz::start("boxed_disc_rays");
    let replay = test_utils::fuzz::replay();
    for half in [1e-6, 1e-4, 1e-2, 0.05, 0.1] {
        let (lo, hi) = (shape.middle - half, shape.middle + half);
        // The budget the sweeps' frame rows run in: the disc's
        // mapped-source forms outgrow the 64 terms the prisms need.
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let (readings, flat) = over_within(budget, &shape, lo, hi, |body, band| {
            let flat = |(f, _)| matches!(body.face_surface(f), Ok(geom::Surface::Plane { .. }));
            (
                topo::test_support::each_aim(body, band),
                body.faces().map(flat).collect::<Vec<_>>(),
            )
        })
        .unwrap_or_else(|refusal| panic!("±{half:e}: the door refuses the disc: {refusal}"));
        let kinds: Vec<&str> = readings.iter().map(|r| kind(r)).collect();
        assert!(
            !kinds.contains(&"IN"),
            "±{half:e}: a wrong side: {readings:?}"
        );
        println!("±{half:e}: {}", tally(&readings));
        assert_eq!(flat, [true, true, false, false], "two caps, then two walls");
        let read = match half {
            _ if half < 1e-3 => ["out"; 4],
            _ if half < 0.08 => ["out", "out", "aside:crossing", "aside:crossing"],
            _ => ["aside:crossing"; 4],
        };
        assert_eq!(kinds, read, "±{half:e}: {readings:?}");
        // The same aims at discs of the box, each of one radius.
        for k in 0..=4 {
            let p = lo + (hi - lo) * f64::from(k) / 4.0;
            let own = over_within(budget, &shape, p, p, |body, band| {
                topo::test_support::each_aim(body, band)
            })
            .unwrap_or_else(|refusal| panic!("radius {p}: the door refuses the disc: {refusal}"));
            assert!(own.iter().all(|r| kind(r) == "out"), "radius {p}: {own:?}");
        }
        let draws = draws_about(&mut rng, &shape, lo, hi, test_utils::fuzz::scaled(40));
        let drawn = over_within(budget, &shape, lo, hi, |body, band| {
            let face = body.faces().next().expect("a body has faces").0;
            draws
                .iter()
                .map(|&(a, n)| {
                    topo::test_support::ray_at(
                        body,
                        face,
                        Point3::new(c(a[0]), c(a[1]), c(a[2])),
                        Vec3::new(c(n[0]), c(n[1]), c(n[2])),
                        band,
                    )
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_else(|refusal| panic!("±{half:e}: the door refuses the disc: {refusal}"));
        println!("±{half:e} drawn: {}", tally(&drawn));
        for (r, (aim, normal)) in drawn.iter().zip(&draws) {
            assert!(
                kind(r) != "IN",
                "±{half:e}, aim {aim:?} normal {normal:?}: a wrong side: {r} ({replay})"
            );
        }
    }
}

/// **A boxed slab holding one opaque corner reads its caps by their own
/// rays**: the unit slab of depth `1 ± 0.3`, one corner's `x` a value of
/// no expression (as a crossing found by iteration is). The read door
/// declines on a margin that holds it, the body's ball among them, so
/// the margins' own intervals are the read, and both caps read `Out`.
///
/// **Red, each under one reading** in `topo`:
/// - the loops' turn read on all three components (`u.dot(w)` for the
///   second reading of `solid_contain::planar_cross_dot`): no ray reads,
///   and the slab's side at infinity is undecided;
/// - the aim's step reading `solid_contain::edge_clearance` with no
///   normal (`None` for `Some(normal)` in `loop_aim`): one cap's ray is
///   set aside.
#[test]
fn a_boxed_slab_with_an_opaque_corner_reads_its_caps_by_their_own_rays() {
    let opaque: &Shape = &Shape {
        name: "opaque-corner slab",
        middle: 1.0,
        build: |h, tol| {
            let mut verts = straight(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
            verts[1].0.x = Boxed::opaque(Interval::from_f64(1.0));
            boxed_prism(verts, h, tol)
        },
        moving: |p, u| [u, 0.0, p],
    };
    let (each, rays) = over(opaque, 0.7, 1.3, |body, band| {
        (
            topo::test_support::each_aim(body, band),
            topo::test_support::aimed_rays(body, band),
        )
    })
    .expect("the door builds a slab");
    let read: Vec<_> = each.iter().map(|r| kind(r)).collect();
    assert_eq!(
        (&read[..2], read.contains(&"IN")),
        (&["out"; 2][..], false),
        "depth 1 ± 0.3: the caps' own rays, and no wrong side: {}",
        tally(&each)
    );
    assert_eq!(rays, ["Ok(Side(Out))"], "depth 1 ± 0.3: the reader's rays");
}

/// **A boxed slab less a tilted round rod builds, and its side is read by
/// a ray**: the unit slab of depth `1 ± 0.45` with a rod of radius `0.12`
/// leaning half a radian taken out of its underside. The rod's rim on the
/// slab is found by a march, so margins levered by the body or posed
/// about its crossings hold an opaque value, where the read door declines
/// and their own intervals are the read. A side no ray reads is the
/// volume's to decide, and over this box the volume's enclosure holds
/// zero.
///
/// **Red where the loops' turn is read on all three components**
/// (`u.dot(w)` for the second reading of `solid_contain::planar_cross_dot`):
/// no ray reads, and the subtract refuses `VolumeSignUnresolved`.
#[test]
fn a_boxed_slab_less_a_tilted_rod_reads_its_side_by_a_ray() {
    let tilted: &Shape = &Shape {
        name: "slab less a tilted rod",
        middle: 1.0,
        build: |h, tol| {
            let slab = finished("the slab", (shapes()[0].build)(h, tol)?, tol);
            let (sin, cos) = (0.5_f64.sin(), 0.5_f64.cos());
            let rod = prism_on(
                sketch_from_axes(
                    Point3::new(c(0.4), c(0.5), c(-0.15)),
                    Vec3::new(c(cos), c(0.0), c(-sin)),
                    Vec3::new(c(0.0), c(1.0), c(0.0)),
                    tol,
                ),
                vec![
                    (Point2::new(c(-0.12), c(0.0)), c(1.0)),
                    (Point2::new(c(0.12), c(0.0)), c(1.0)),
                ],
                c(0.4),
                tol,
            );
            let cut = topo::subtract(&slab, &finished("the rod", rod, tol), tol)
                .map_err(|e| format!("{e:?}"))?;
            Ok(cut
                .body()
                .expect("a hole leaves a slab")
                .body
                .clone()
                .into_body())
        },
        moving: |p, u| [u, 0.0, p],
    };
    let (validated, each) = over(tilted, 0.55, 1.45, |body, band| {
        (
            topo::validate_geometric(body, Tol::witness()).map_err(|e| format!("{e:?}")),
            topo::test_support::each_aim(body, band),
        )
    })
    .unwrap_or_else(|why| panic!("depth 1 ± 0.45: the subtract refuses: {why}"));
    assert_eq!(validated, Ok(()), "depth 1 ± 0.45: the body at rest");
    assert!(
        each.iter().any(|r| kind(r) == "out") && each.iter().all(|r| kind(r) != "IN"),
        "depth 1 ± 0.45: a ray reads the members' side and none the other: {}",
        tally(&each)
    );
}
