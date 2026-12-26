//! **Where the walls beside an opening end**: each square to itself, along
//! the edge it had with the opened face.
//!
//! The bodies are prisms and wedges of a revolve, and each row that opens is
//! held to a volume read off the drawing by a road of its own, and meshed:
//! an edge through empty space can pass tier 3 and the volume, and cannot
//! be meshed. The rows that refuse stand beside a pose that opens.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Point2, Tol};
use sweep::Revolution;
use sweep::test_support::{finished, prism, revolved_about_y};
use topo::test_support::meeting::{Pose, posed_box};
use topo::{AtRestBody, Body, FaceKey, ShellError};

type Flat = [(f64, f64)];

/// The prism of the outline `mm`, in millimetres, `h` metres along `z`.
fn bar(mm: &Flat, h: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let outline = mm
        .iter()
        .map(|&(x, y)| (Point2::new(x * 1e-3, y * 1e-3), 0.0))
        .collect();
    finished("the bar", prism(outline, h, tol), tol)
}

/// The faces of `body` on the plane through `at` (millimetres) with the
/// normal `(nx, ny)`, either way round.
fn on_plane(body: &AtRestBody<f64>, at: (f64, f64), n: (f64, f64)) -> Vec<FaceKey> {
    let len = n.0.hypot(n.1);
    let n = (n.0 / len, n.1 / len);
    body.faces()
        .map(|(face, _)| face)
        .filter(|&face| match body.face_surface(face) {
            Ok(geom::Surface::Plane { frame }) => {
                let (a, o) = (frame.axis(), frame.origin());
                let off = (o.x - at.0 * 1e-3) * n.0 + (o.y - at.1 * 1e-3) * n.1;
                (a.x * n.0 + a.y * n.1).abs() > 1.0 - 1e-12 && off.abs() < 1e-12
            }
            _ => false,
        })
        .collect()
}

fn open(
    body: &AtRestBody<f64>,
    faces: &[FaceKey],
    t: f64,
) -> Result<topo::Shelled<f64>, ShellError<f64>> {
    topo::shell_open(
        body,
        t,
        faces,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
}

/// `body` opens at `faces`: one valid shell of volume `want`, which meshes.
fn opens(what: &str, body: &AtRestBody<f64>, faces: &[FaceKey], t: f64, want: f64) {
    let tol = Tol::witness();
    let cup = open(body, faces, t)
        .unwrap_or_else(|e| panic!("{what}: {e:?}"))
        .body;
    assert_eq!(
        topo::validate_geometric(&cup, tol),
        Ok(()),
        "{what}: tier 3"
    );
    assert_eq!(cup.shells().count(), 1, "{what}: one shell");
    let got = topo::mass_properties(&cup, tol, topo::test_support::pinned_resolution(tol))
        .unwrap_or_else(|e| panic!("{what}: {e:?}"))
        .enclosure;
    assert!(
        (got.volume - want).abs() <= 1e-9 * want + got.volume_pad,
        "{what}: got {} (pad {}), want {want}",
        got.volume,
        got.volume_pad,
    );
    let mesh = mesh::tessellate(&cup, 1e-4, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    assert_eq!(
        mesh::validate::check_mesh(&mesh),
        Ok(()),
        "{what}: the mesh"
    );
}

/// `body` refuses to open at `faces`, saying `said`.
fn refuses(what: &str, body: &AtRestBody<f64>, faces: &[FaceKey], t: f64, said: &str) {
    match open(body, faces, t) {
        Ok(_) => panic!("{what}: it opens"),
        Err(e) => assert!(e.to_string().contains(said), "{what}: {e}"),
    }
}

/// The area inside `ring`, counter-clockwise.
fn area(ring: &Flat) -> f64 {
    let next = ring.iter().cycle().skip(1);
    ring.iter()
        .zip(next)
        .map(|(a, b)| a.0 * b.1 - b.0 * a.1)
        .sum::<f64>()
        / 2.0
}

/// The section of a run of flat walls `t` thick, `path` their outer side
/// with the body on its left, each end square to its own wall.
fn walls(path: &Flat, t: f64) -> f64 {
    let normals: Vec<(f64, f64)> = path
        .windows(2)
        .map(|w| {
            let (dx, dy) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            let len = dx.hypot(dy);
            (-dy / len, dx / len)
        })
        .collect();
    let last = path.len() - 1;
    let inner = (0..=last).map(|i| {
        let (m, n) = (normals[i.saturating_sub(1)], normals[i.min(last - 1)]);
        let s = t / (1.0 + m.0 * n.0 + m.1 * n.1);
        (path[i].0 + (m.0 + n.0) * s, path[i].1 + (m.1 + n.1) * s)
    });
    let ring: Vec<_> = path.iter().copied().chain(inner.rev()).collect();
    area(&ring)
}

/// The volume of a bar `h` long of section `whole` opened along its length:
/// its two flat ends, whole, and between them the walls of `path`. Where a
/// wall leans by `lean` (its run over its rise, positive leaning out over
/// the opening's side) it stands past the flat ends at the rim, and the
/// mitre between gives each flat end's corner that much: `lean·t³/6`.
fn opened_bar(whole: f64, path: &Flat, leans: &[f64], h: f64, t: f64) -> f64 {
    let corners: f64 = leans.iter().map(|lean| 2.0 * lean * t.powi(3) / 6.0).sum();
    (2.0 * t * whole + (h - 2.0 * t) * walls(path, t) + corners) * 1e-9
}

/// **Walls that lean, either way**, and one that leans among upright ones.
#[test]
fn leaning_walls_end_square() {
    for (what, outline, leans) in [
        (
            "leaning in",
            [(0., 0.), (30., 0.), (20., 40.), (10., 40.)],
            [-0.25; 2],
        ),
        (
            "leaning out",
            [(10., 0.), (20., 0.), (30., 40.), (0., 40.)],
            [0.25; 2],
        ),
        (
            "one of four",
            [(0., 0.), (30., 0.), (35., 40.), (0., 40.)],
            [0.125, 0.],
        ),
    ] {
        let body = bar(&outline, 0.04);
        let top = on_plane(&body, (0., 40.), (0., 1.));
        let path = [outline[3], outline[0], outline[1], outline[2]];
        for t in [0.5, 2.0] {
            let want = opened_bar(area(&outline), &path, &leans, 40.0, t);
            opens(what, &body, &top, t * 1e-3, want);
        }
    }
}

/// **Two openings that meet along an edge**, square and not.
#[test]
fn two_openings_that_share_an_edge_open_as_one() {
    for (what, foot, lean) in [("square", 30., 0.), ("leaning", 25., 0.25)] {
        let outline = [(0., 0.), (foot, 0.), (30., 20.), (0., 20.)];
        let body = bar(&outline, 0.04);
        let mut faces = on_plane(&body, (0., 20.), (0., 1.));
        faces.extend(on_plane(&body, (30., 20.), (20., foot - 30.)));
        assert_eq!(faces.len(), 2, "{what}: two openings");
        let path = [outline[3], outline[0], outline[1]];
        for t in [1.0, 4.0] {
            // The flat ends end along the leaning face, which stands past
            // the floor's own end.
            let want = opened_bar(area(&outline), &path, &[-lean], 40.0, t);
            opens(what, &body, &faces, t * 1e-3, want);
        }
    }
}

/// **A wall that stands up from the opened face's edge**: the flat ends
/// beside it would run on inside it, so it refuses, and it opens with that
/// wall opened too, as the refusal says.
#[test]
fn a_wall_that_stands_up_from_the_opening_is_opened_with_it() {
    let outline = [
        (0., 0.),
        (30., 0.),
        (30., 20.),
        (4., 20.),
        (4., 10.),
        (-2., 10.),
    ];
    let body = bar(&outline, 0.04);
    let ledge = on_plane(&body, (0., 10.), (0., 1.));
    let riser = on_plane(&body, (4., 10.), (1., 0.));
    assert_eq!((ledge.len(), riser.len()), (1, 1));
    let both = [ledge[0], riser[0]];
    let path = [outline[5], outline[0], outline[1], outline[2], outline[3]];
    for t in [1.0, 4.0] {
        refuses(
            "the ledge",
            &body,
            &ledge,
            t * 1e-3,
            "open the wall that stands up as well",
        );
        let want = opened_bar(area(&outline), &path, &[0.2], 40.0, t);
        opens("the ledge and the riser", &body, &both, t * 1e-3, want);
    }
}

/// **A wall's end that runs into another part of the body refuses**: the
/// wall leans out from under an arm of the same body, and its end stands
/// up to `0.287 t` above the opened face. The same arm a little higher
/// clears it. The arm's underside is tilted, since the wall gate reads a
/// level one first.
#[test]
fn an_end_that_runs_into_the_body_refuses() {
    let bracket = |gap: f64| {
        let under = 10.0 + gap;
        [
            (-3., 10.),
            (0., 0.),
            (40., 0.),
            (40., 20.),
            (-2.5, 20.),
            (-2.5, under),
            (25., 14.),
            (25., 5.),
            (20., 5.),
            (20., 10.),
        ]
    };
    let mouth = |body: &AtRestBody<f64>| on_plane(body, (0., 10.), (0., 1.));

    let body = bar(&bracket(0.2), 0.04);
    match open(&body, &mouth(&body), 1e-3) {
        Err(ShellError::RimCrosses { face, .. }) => assert_eq!(vec![face], mouth(&body)),
        Err(e) => panic!("refused, and not for the crossing: {e}"),
        Ok(_) => panic!("the end runs into the arm above it"),
    }

    let outline = bracket(0.5);
    let body = bar(&outline, 0.04);
    let want = opened_bar(area(&outline), &outline, &[0.3], 40.0, 1.0);
    opens("the arm clear of it", &body, &mouth(&body), 1e-3, want);
}

/// **Two ends of one opening that meet across it refuse.** The walls lean in
/// over a mouth 6 mm wide, which their ends close at `t = 2.94`.
#[test]
fn two_ends_that_meet_across_a_narrow_mouth_refuse() {
    let outline = [(0., 0.), (30., 0.), (18., 60.), (12., 60.)];
    let body = bar(&outline, 0.04);
    let top = on_plane(&body, (0., 60.), (0., 1.));
    let path = [outline[3], outline[0], outline[1], outline[2]];
    let want = opened_bar(area(&outline), &path, &[-0.2; 2], 40.0, 2.9);
    opens("nearly shut", &body, &top, 2.9e-3, want);
    refuses("shut", &body, &top, 2.95e-3, "meet across the opening");
}

/// The part of a wedge of a turn of `angle` that lies `t` in from its two
/// flat sides, at a height where it reaches out to `r`.
fn wedge_section(angle: f64, r: f64, t: f64) -> f64 {
    let half = angle / 2.0;
    let from_flat = (t / r).asin();
    r * r * (half - from_flat) - t * (r * from_flat.cos() - t / half.tan())
}

/// The integral of `f` over `[a, b]`, by Simpson's rule.
fn integral(f: impl Fn(f64) -> f64, a: f64, b: f64) -> f64 {
    const N: u32 = 2_000;
    let h = (b - a) / f64::from(N);
    (0..=N)
        .map(|i| {
            let weight = match i {
                0 | N => 1.0,
                i if i % 2 == 1 => 4.0,
                _ => 2.0,
            };
            weight * f(a + h * f64::from(i))
        })
        .sum::<f64>()
        * h
        / 3.0
}

/// **A wedge whose round wall leans refuses at its flat top, and opens with
/// a stretch of that wall made upright.** The flat walls end level and the
/// round one does not, and the edge they share inside is a curve, so no flat
/// step closes the difference. Cones both ways, and a ball's zone.
#[test]
fn a_wedge_with_a_leaning_round_wall_opens_with_an_upright_stretch() {
    let tol = Tol::witness();
    let (rho, up) = (0.03, 0.001);
    let (s, c) = (0.5_f64.sin(), 0.5_f64.cos());
    let slope = 8.0 / 30.0_f64;
    let bow = 0.125_f64.tan();
    // Each: its foot's radius, its wall's top, the wall's bulge, and how far
    // out the wall's offset reaches at a height.
    type Offset<'a> = Box<dyn Fn(f64, f64) -> f64 + 'a>;
    type Wedge<'a> = (&'a str, f64, (f64, f64), f64, Offset<'a>);
    let cone = |foot: f64, lean: f64| -> Offset<'_> {
        Box::new(move |y, t| foot + lean * y - t * slope.hypot(1.0))
    };
    let cases: [Wedge<'_>; 3] = [
        ("widening", 0.012, (0.02, 0.03), 0.0, cone(0.012, slope)),
        ("narrowing", 0.02, (0.012, 0.03), 0.0, cone(0.02, -slope)),
        (
            "a ball's zone",
            rho,
            (rho * c, rho * s),
            bow,
            Box::new(move |y, t| ((rho - t).powi(2) - y * y).max(0.0).sqrt()),
        ),
    ];
    for (what, foot, (r, h), bulge, offset) in &cases {
        let (foot, r, h, bulge) = (*foot, *r, *h, *bulge);
        for (angle, t) in [(1.2, 0.002), (PI, 0.0005)] {
            let wedge = |collar: f64| {
                let mut outline = vec![((0.0, 0.0), 0.0), ((foot, 0.0), bulge), ((r, h), 0.0)];
                if collar > 0.0 {
                    outline.push(((r, h + collar), 0.0));
                }
                outline.push(((0.0, h + collar), 0.0));
                let outline = outline
                    .into_iter()
                    .map(|((x, y), b)| (Point2::new(x, y), b))
                    .collect();
                let built = revolved_about_y(outline, Revolution::Partial(angle), tol);
                finished("the wedge", built, tol)
            };
            let top = |body: &AtRestBody<f64>, y: f64| on_plane(body, (0., y * 1e3), (0., 1.));
            let what = format!("{what}, {angle} rad, t = {t}");
            let body = wedge(0.0);
            let said = "give the wall that leans there a stretch square to the opened face";
            refuses(&what, &body, &top(&body, h), t, said);

            let body = wedge(up);
            // The two walls' offsets, joined where they cross.
            let upright = r - t;
            let out = |y: f64| {
                if r > foot {
                    offset(y, t).min(upright)
                } else {
                    offset(y, t).max(upright)
                }
            };
            let joint = if bulge > 0.0 {
                ((rho - t).powi(2) - upright * upright).sqrt()
            } else {
                let run = t * (slope.hypot(1.0) - 1.0) / slope;
                if r > foot { h + run } else { h - run }
            };
            let at = |y: f64| wedge_section(angle, out(y), t);
            let hollow = integral(at, t, joint) + integral(at, joint, h + up);
            let whole =
                topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol))
                    .unwrap()
                    .enclosure
                    .volume;
            opens(&what, &body, &top(&body, h + up), t, whole - hollow);
        }
    }
}

/// The prism of `outline` (metres, with bulges) from the floor up to the
/// plane `z = up + k·x` where `along_x`, else `z = up + k·y`.
fn slanted(outline: Vec<(Point2<f64>, f64)>, up: f64, k: f64, along_x: bool) -> AtRestBody<f64> {
    let (axis, turn) = if along_x {
        ([0.0, 1.0, 0.0], -k.atan())
    } else {
        ([1.0, 0.0, 0.0], k.atan())
    };
    let bar = prism(outline, 4.0 * up, Tol::witness());
    cut_below(bar, &Pose::turn("slanted", axis, turn, [0.0, 0.0, up]))
}

/// `outline` (metres, with bulges) turned about `y` and cut by
/// `y = up + k·(−z)`.
fn turned(outline: &[(f64, f64, f64)], up: f64, k: f64) -> AtRestBody<f64> {
    let outline = outline
        .iter()
        .map(|&(x, y, bulge)| (Point2::new(x, y), bulge))
        .collect();
    let bar = revolved_about_y(outline, Revolution::Full, Tol::witness());
    let slant = Pose::turn(
        "slanted",
        [1.0, 0.0, 0.0],
        k.atan() - PI / 2.0,
        [0.0, up, 0.0],
    );
    cut_below(bar, &slant)
}

/// What is left of `bar` below the plane `z = 0` posed by `pose`.
fn cut_below(bar: Body<f64>, pose: &Pose) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let below = [(-0.2, 0.2), (-0.2, 0.2), (-0.2, 0.0)];
    let below = posed_box("below the cut", below, pose, tol);
    let cut = topo::intersect(&finished("the bar", bar, tol), &below, tol).expect("the cut");
    let cut = cut.body().expect("one body").body.clone();
    finished("the slanted bar", Body::clone(&cut), tol)
}

/// The mouth of [`slanted`]: its one plane square to no axis.
fn slanted_mouth(body: &AtRestBody<f64>) -> Vec<FaceKey> {
    body.faces()
        .map(|(face, _)| face)
        .filter(|&face| match body.face_surface(face) {
            Ok(geom::Surface::Plane { frame }) => {
                let axis = frame.axis();
                let level = [axis.x, axis.y, axis.z].map(f64::abs);
                level.into_iter().all(|c| c < 0.999)
            }
            _ => false,
        })
        .collect()
}

/// `outline` in millimetres.
fn drawn(outline: &[(f64, f64, f64)]) -> Vec<(Point2<f64>, f64)> {
    outline
        .iter()
        .map(|&(x, y, bulge)| (Point2::new(x * 1e-3, y * 1e-3), bulge))
        .collect()
}

/// The bulge of an arc that turns by `angle`.
fn turning(angle: f64) -> f64 {
    (angle / 4.0).tan()
}

/// The area of the polygon `ring` and its centroid.
fn moments(ring: &Flat) -> (f64, (f64, f64)) {
    let (mut area, mut x, mut y) = (0.0, 0.0, 0.0);
    for (i, a) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()];
        let cross = a.0 * b.1 - b.0 * a.1;
        area += cross / 2.0;
        x += (a.0 + b.0) * cross / 6.0;
        y += (a.1 + b.1) * cross / 6.0;
    }
    (area, (x / area, y / area))
}

/// **A round bar with a slanted mouth**: the wall's lean passes through
/// square twice on the way round. Each point of the end stands as high as
/// the mouth's edge outside it, so round the bar the slant cancels.
#[test]
fn a_round_bar_with_a_slanted_mouth_opens() {
    let (r, up, t, k) = (0.01_f64, 0.03, 0.002, 10_f64.to_radians().tan());
    let body = turned(
        &[
            (0.0, 0.0, 0.0),
            (r, 0.0, 0.0),
            (r, 4.0 * up, 0.0),
            (0.0, 4.0 * up, 0.0),
        ],
        up,
        k,
    );
    let inner = r - t;
    let want = PI * ((r * r - inner * inner) * up + inner * inner * t);
    opens("round bar", &body, &slanted_mouth(&body), t, want);
}

/// **A half-round bar with a slanted mouth.** The flat wall's end is level
/// across the wall and the round one's rises along its own normals, so they
/// part inside the crease, and an upright step stands between them.
#[test]
fn a_half_round_bar_with_a_slanted_mouth_opens() {
    let (r, up, t, k) = (0.02_f64, 0.03, 0.002, 20_f64.to_radians().tan());
    let outline = drawn(&[(0., -20., turning(PI)), (0., 20., 0.)]);
    let inner = r - t;
    // The inner walls meet at `(t, reach)`, at `at` from the `x` axis.
    let reach = (inner * inner - t * t).sqrt();
    let at = reach.atan2(t);
    // The step, from the crease `(0, r)` to there, at `angle`.
    let step = |angle: f64| {
        let m = (r - reach, t);
        m.1 * r / (m.0 * angle.cos() + m.1 * angle.sin())
    };
    let floor = (inner * inner * at - t * reach) * t;
    // The round wall's end over the ground, `rise` its height's part that
    // turns with the angle.
    let round = |rise: &dyn Fn(f64) -> f64| {
        let over = |inside: &dyn Fn(f64) -> f64, a: f64, b: f64| {
            integral(|q| (up + rise(q)) * (r * r - inside(q).powi(2)) / 2.0, a, b)
        };
        2.0 * (over(&|_| inner, 0.0, at) + over(&step, at, PI / 2.0))
    };
    let flat = t * (r + reach) * up;
    for (along_x, rise) in [(true, k), (false, 0.0)] {
        let body = slanted(outline.clone(), up, k, along_x);
        // Along `y` the slant cancels between the halves.
        let want = flat + floor + round(&|q| rise * r * q.cos());
        let what = format!("half-round bar, slanted along x: {along_x}");
        opens(&what, &body, &slanted_mouth(&body), t, want);
    }
}

/// **A bar with a round rib and a slanted mouth.** Where the rib leaves the
/// flat side the wall turns into the opening, so the rib's inner side runs
/// on past its outer one, and its end with it.
#[test]
fn a_ribbed_bar_with_a_slanted_mouth_opens() {
    let (r, c, t, up, k) = (8.0_f64, 3.0, 2.0, 30.0, 20_f64.to_radians().tan());
    let (inner, foot) = (r - t, (r * r - c * c).sqrt());
    let root = (inner * inner - (c - t).powi(2)).sqrt();
    let body = slanted(
        drawn(&[
            (-20., 0., 0.),
            (-foot, 0., turning(2.0 * (c / r).acos())),
            (foot, 0., 0.),
            (20., 0., 0.),
            (20., 20., 0.),
            (-20., 20., 0.),
        ]),
        up * 1e-3,
        k,
        false,
    );
    // Each flat side's end stands as high as the mouth's edge outside it.
    let side = |ring: &Flat, y: Option<f64>| {
        let (area, centre) = moments(ring);
        area * (up + k * y.unwrap_or(centre.1))
    };
    let flats = 2.0 * side(&[(-20., 0.), (-foot, 0.), (-root, t), (-18., t)], Some(0.0))
        + 2.0 * side(&[(18., t), (20., 0.), (20., 20.), (18., 18.)], None)
        + side(
            &[(-18., 18.), (18., 18.), (20., 20.), (-20., 20.)],
            Some(20.0),
        );
    // The rib, by the angle from straight down.
    let (leaves, ends) = ((c / r).acos(), ((c - t) / inner).acos());
    let high = |q: f64| up + k * (c - r * q.cos());
    // The step from the rib's foot to its root, at the angle `q`.
    let step = |q: f64| {
        let (dx, dy) = (root - foot, t);
        (foot * dy + c * dx) / (q.sin() * dy + q.cos() * dx)
    };
    let rib = 2.0
        * (integral(|q| high(q) * (r * r - inner * inner) / 2.0, 0.0, leaves)
            + integral(
                |q| high(q) * (step(q).powi(2) - inner * inner) / 2.0,
                leaves,
                ends,
            ));
    let floor = t * (36.0 * 16.0 + inner * inner * ends - (c - t) * root);
    let want = (flats + rib + floor) * 1e-9;
    opens("ribbed bar", &body, &slanted_mouth(&body), t * 1e-3, want);
}

/// **A tapered cup with a slanted mouth**, which its cone's cut ends along:
/// the wall widens toward the mouth, or narrows.
///
/// The wall is measured by its own normals: at the distance `s` from the
/// apex along a ruling and `d` in from the face it is `s·sin β − d·cos β`
/// from the axis, which is also what a small box there measures.
fn tapered(widens: bool) {
    let (foot, up, t, k) = (0.016_f64, 0.03, 0.002, 10_f64.to_radians().tan());
    let slope = 0.2_f64;
    let (sin, cos) = slope.atan().sin_cos();
    let way = if widens { 1.0 } else { -1.0 };
    let high = 2.0 * up;
    let body = turned(
        &[
            (0.0, 0.0, 0.0),
            (foot, 0.0, 0.0),
            (foot + way * slope * high, high, 0.0),
            (0.0, high, 0.0),
        ],
        up,
        k,
    );
    // The apex is this far from the floor, below it or above.
    let apex = foot / slope;
    let end = |turn: f64| (apex + way * up) / (cos - way * k * sin * turn.cos());
    let wall = |turn: f64| {
        let along = |d: f64| {
            let floor = (apex + way * t - d * sin) / cos;
            let (e, f) = (end(turn), floor);
            way * (sin * (e * e - f * f) / 2.0 - d * cos * (e - f))
        };
        integral(along, 0.0, t)
    };
    let mean = foot + way * slope * t / 2.0;
    let floor = PI * t * (mean * mean + (slope * t).powi(2) / 12.0);
    let want = floor + integral(wall, 0.0, 2.0 * PI);
    let what = format!("tapered cup, widens: {widens}");
    opens(&what, &body, &slanted_mouth(&body), t, want);
}

#[test]
fn a_cup_that_widens_to_a_slanted_mouth_opens() {
    tapered(true);
}

#[test]
fn a_cup_that_narrows_to_a_slanted_mouth_opens() {
    tapered(false);
}

/// **A round bowl with a slanted mouth.** The mouth is a circle and the end
/// the cone through it from the ball's centre.
#[test]
fn a_bowl_with_a_slanted_mouth_opens() {
    let (r, foot, up, t, k) = (0.03_f64, 0.02, 0.01, 0.002, 20_f64.to_radians().tan());
    let around = (r * r - foot * foot).sqrt();
    let body = turned(
        &[
            (0.0, -foot, 0.0),
            (around, -foot, turning(PI / 2.0 + (foot / r).asin())),
            (0.0, r, 0.0),
        ],
        up,
        k,
    );
    // A ball's part over the level `-a`.
    let over = |r: f64, a: f64| PI * (2.0 * r.powi(3) / 3.0 + r * r * a - a.powi(3) / 3.0);
    let mouth = 2.0 * PI * (1.0 - up / (r * k.hypot(1.0)));
    let want = over(r, foot) - over(r - t, foot - t) - mouth * (r.powi(3) - (r - t).powi(3)) / 3.0;
    opens("bowl", &body, &slanted_mouth(&body), t, want);
}

/// **An L-shaped tray with drafted walls, both ways**: at the inner corner
/// the walls' ends stand on the other side of the edge from the material.
#[test]
fn an_l_shaped_tray_with_drafted_walls_opens() {
    let tol = Tol::witness();
    let (w, d, h, t) = (0.03, 0.02, 0.02, 0.002);
    for k in [5_f64.to_radians().tan(), -5_f64.to_radians().tan()] {
        // The box on one side of the wall that faces `(x, y)`, `off` from the
        // middle at the mouth.
        let beside = |(x, y): (f64, f64), off: f64, out: bool| {
            let deep = if out { (0.0, 0.2) } else { (-0.2, 0.0) };
            let at = [x * off, y * off, h];
            let pose = Pose::turn("a wall", [-y, x, 0.0], PI / 2.0 + k.atan(), at);
            posed_box(
                "beside the wall",
                [(-0.2, 0.2), (-0.2, 0.2), deep],
                &pose,
                tol,
            )
        };
        let kept = |body: topo::BooleanResult<f64>| {
            finished("the tray", Body::clone(&body.body().unwrap().body), tol)
        };
        let slab = posed_box(
            "the slab",
            [(-0.1, 0.1), (-0.1, 0.1), (0.0, h)],
            &Pose::rest(),
            tol,
        );
        let sides = [((1., 0.), w), ((-1., 0.), w), ((0., 1.), d), ((0., -1.), d)];
        let block = sides.into_iter().fold(slab, |body, (way, off)| {
            kept(topo::intersect(&body, &beside(way, off, false), tol).unwrap())
        });
        let notch = topo::intersect(
            &beside((1., 0.), 0.0, true),
            &beside((0., 1.), 0.0, true),
            tol,
        );
        let body = kept(topo::subtract(&block, &kept(notch.unwrap()), tol).unwrap());
        let top: Vec<FaceKey> = body
            .faces()
            .map(|(face, _)| face)
            .filter(|&face| match body.face_surface(face) {
                Ok(geom::Surface::Plane { frame }) => {
                    (frame.origin().z - h).abs() < 1e-9 && frame.axis().z.abs() > 0.999
                }
                _ => false,
            })
            .collect();
        // The outline at the mouth, and moved in by `x`: five corners take
        // `x²` each off what its sides lose and the inner corner adds one.
        let (round, area) = (4.0 * (w + d), 3.0 * w * d);
        let within = |x: f64| area - round * x + 4.0 * x * x;
        let leaned = |from: f64, inset: f64| {
            integral(|z| within(k * (h - z) + inset * k.hypot(1.0)), from, h)
        };
        // Each wall's triangle past its end, as long as the outline is at
        // its centroid.
        let long = k.hypot(1.0);
        let centroid = 2.0 * t / 3.0 * long - k * k * t / (3.0 * long);
        let past = -k * t * t / 2.0 * (round - 8.0 * centroid);
        let want = leaned(0.0, 0.0) - leaned(t, t) - past;
        opens(&format!("L, lean {k}"), &body, &top, t, want);
    }
}

/// `cup` is valid, and the volume its mesh bounds is its own.
fn holds_together(what: &str, cup: &AtRestBody<f64>) -> f64 {
    let tol = Tol::witness();
    assert_eq!(topo::validate_geometric(cup, tol), Ok(()), "{what}: tier 3");
    let volume = topo::mass_properties(cup, tol, topo::test_support::pinned_resolution(tol))
        .unwrap_or_else(|e| panic!("{what}: {e:?}"))
        .enclosure
        .volume;
    let mesh = mesh::tessellate(cup, 1e-4, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    assert_eq!(
        mesh::validate::check_mesh(&mesh),
        Ok(()),
        "{what}: the mesh"
    );
    let meshed = mesh::validate::signed_volume(&mesh);
    assert!(
        (meshed - volume).abs() < 0.03 * volume,
        "{what}: the mesh holds {meshed}, the body {volume}"
    );
    volume
}

/// `a` with `b` beside it, on it or in it, as one body.
fn with(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    let both = topo::union(a, b, Tol::witness()).expect("the union");
    both.body().expect("a body").body.clone()
}

/// The box between two corners, in millimetres.
fn block(low: [f64; 3], high: [f64; 3]) -> AtRestBody<f64> {
    let sides = [0, 1, 2].map(|i| (low[i] * 1e-3, high[i] * 1e-3));
    posed_box("the block", sides, &Pose::rest(), Tol::witness())
}

/// **Every set of a body's faces opens, but one that parts it in two**, of
/// which `body` has `parted`. Opened faces that share edges leave spurs, slits
/// and whole loops of edges between them, and a corner that only opened faces
/// meet at is a loop of no edges. `volume` is held to each opened body's own.
fn every_set_opens(
    body: &AtRestBody<f64>,
    parted: usize,
    volume: impl Fn(&[FaceKey]) -> Option<f64>,
) {
    let faces: Vec<_> = body.faces().map(|(face, _)| face).collect();
    let mut refused = 0;
    for set in 1_u32..(1 << faces.len()) - 1 {
        let opened: Vec<_> = (0..faces.len())
            .filter(|i| (set >> i) & 1 == 1)
            .map(|i| faces[i])
            .collect();
        let what = format!("set {set:b}");
        let cup = match open(body, &opened, 2e-3) {
            Ok(cup) => cup.body,
            Err(ShellError::OpenFacesDisconnect { .. }) => {
                refused += 1;
                continue;
            }
            Err(e) => panic!("{what}: {e:?}"),
        };
        let got = holds_together(&what, &cup) * 1e9;
        if let Some(want) = volume(&opened) {
            assert!(
                (got - want).abs() < 1e-6 * want,
                "{what}: {got}, want {want}"
            );
        }
    }
    assert_eq!(refused, parted, "the sets that part it");
}

#[test]
fn every_set_of_a_boxs_faces_opens() {
    let sides = [40.0, 30.0, 20.0];
    let body = block([0.0; 3], sides);
    every_set_opens(&body, 3, |opened| {
        let mut hollow = sides;
        for (face, _) in body.faces().filter(|(face, _)| !opened.contains(face)) {
            let Ok(geom::Surface::Plane { frame }) = body.face_surface(face) else {
                panic!("a box has flat sides")
            };
            let n = frame.axis();
            for (side, along) in hollow.iter_mut().zip([n.x, n.y, n.z]) {
                *side -= 2.0 * along.abs();
            }
        }
        Some(sides.iter().product::<f64>() - hollow.iter().product::<f64>())
    });
}

#[test]
fn every_set_of_a_triangular_prisms_faces_opens() {
    let body = bar(&[(0., 0.), (40., 0.), (20., 30.)], 0.02);
    every_set_opens(&body, 1, |_| None);
}

/// A rectangle from `inner` to 20 mm off the axis and 25 mm high, turned
/// through `angle`.
fn part_turned(inner: f64, angle: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let outline = [
        (inner, 0., 0.),
        (20., 0., 0.),
        (20., 25., 0.),
        (inner, 25., 0.),
    ];
    let built = revolved_about_y(drawn(&outline), Revolution::Partial(angle), tol);
    finished("the part", built, tol)
}

#[test]
fn every_set_of_a_quarter_cylinders_faces_opens() {
    every_set_opens(&part_turned(0.0, PI / 2.0), 1, |_| None);
}

#[test]
fn every_set_of_a_half_cylinders_faces_opens() {
    every_set_opens(&part_turned(0.0, PI), 1, |_| None);
}

#[test]
fn every_set_of_a_half_rings_faces_opens() {
    every_set_opens(&part_turned(8.0, PI), 3, |_| None);
}

/// **A round bar drawn with several arcs opens at a slanted cut**, as one drawn
/// with a circle does, and to the same volume: its one wall is parted by
/// seams, and has one end.
#[test]
fn a_round_bar_of_several_arcs_with_a_slanted_mouth_opens() {
    let (r, up) = (15.0_f64, 35.0);
    for arcs in [2, 3] {
        let turn = 2.0 * PI / f64::from(arcs);
        let outline: Vec<_> = (0..arcs)
            .map(|k| {
                let at = turn * f64::from(k) + 0.3;
                (r * at.cos(), r * at.sin(), turning(turn))
            })
            .collect();
        for (degrees, t) in [(5_f64, 2.0), (20.0, 0.5), (45.0, 2.0)] {
            let k = degrees.to_radians().tan();
            let body = slanted(drawn(&outline), up * 1e-3, k, true);
            let inner = r - t;
            let want = PI * ((r * r - inner * inner) * up + inner * inner * t);
            opens(
                &format!("{arcs} arcs, {degrees} degrees, t = {t}"),
                &body,
                &slanted_mouth(&body),
                t * 1e-3,
                want * 1e-9,
            );
        }
    }
}

/// **What a leaning wall's end puts outside the body is asked of the other
/// solids too.** The trough's walls lean out at 45 degrees, so at 2 mm their
/// ends rise 1.41 mm over its mouth, into a lid 0.2 mm above it.
#[test]
fn an_end_that_runs_into_another_solid_refuses() {
    let trough = bar(&[(0., 0.), (30., 0.), (40., 10.), (-10., 10.)], 0.04);
    let lid = |gap: f64| block([-20., 10. + gap, -10.], [50., 20. + gap, 50.]);
    let mouth = |body: &AtRestBody<f64>| on_plane(body, (0., 10.), (0., 1.));

    let body = with(&trough, &lid(0.2));
    match open(&body, &mouth(&body), 2e-3) {
        Err(ShellError::RimCrosses { face, .. }) => assert_eq!(vec![face], mouth(&body)),
        other => panic!("the ends run into the lid: {:?}", other.map(|_| ())),
    }
    let body = with(&trough, &lid(5.0));
    let cup = open(&body, &mouth(&body), 2e-3).unwrap_or_else(|e| panic!("{e:?}"));
    let alone = open(&trough, &mouth(&trough), 2e-3).unwrap().body;
    let sealed = open(&lid(5.0), &[], 2e-3).unwrap().body;
    let [both, one, other] =
        [&cup.body, &alone, &sealed].map(|body| holds_together("the lid clear of it", body));
    assert!((one + other - both).abs() < 1e-6 * both);
}

/// **A solid wholly inside a wall's end refuses the opening**, though no face
/// of the two meets. The trough's walls lean out by 75 degrees, so past the
/// mouth the wall is a wedge 7.5 mm long and 1.9 mm high. A square frame
/// 0.1 mm high, opened at both of its sides, stands in it.
#[test]
fn a_solid_wholly_inside_an_end_refuses() {
    let trough = bar(&[(0., 0.), (30., 0.), (67.3, 10.), (-37.3, 10.)], 0.04);
    for (gap, held) in [(0.05, true), (5.0, false)] {
        let low = 10.0 + gap;
        let body = with(&trough, &block([-35.5, low, 10.], [-30.5, low + 0.1, 15.]));
        let opened: Vec<_> = [10.0, low, low + 0.1]
            .into_iter()
            .flat_map(|y| on_plane(&body, (0., y), (0., 1.)))
            .collect();
        assert_eq!(opened.len(), 3);
        match (open(&body, &opened, 2e-3), held) {
            (Err(ShellError::RimHolds { face, .. }), true) => assert_eq!(face, opened[0]),
            (Ok(cup), false) => {
                holds_together("the frame clear of it", &cup.body);
            }
            (other, _) => panic!("{gap}: {:?}", other.map(|_| ())),
        }
    }
}

/// **An inner side that grows past the opening is asked as the end is.** The
/// wall leans at 45 degrees under an arm's tip: at 3 mm its end stops short of
/// the tip, and its inner side, carried on to meet the end, runs through it.
#[test]
fn an_inner_side_that_runs_into_the_body_refuses() {
    let bracket = |tip: f64| {
        let outline = [
            (-10., 10.),
            (8., -8.),
            (40., -8.),
            (40., 40.),
            (tip, 40.),
            (tip, 10.2),
            (25., 14.),
            (25., 5.),
            (14., 5.),
            (14., 10.),
        ];
        let mut body = bar(&outline, 0.06);
        for z in [-10., 40.] {
            let cut = block([-20., 10., z], [24., 50., z + 30.]);
            let left = topo::subtract(&body, &cut, Tol::witness()).expect("the cut");
            body = left.body().expect("a body").body.clone();
        }
        body
    };
    let ledge = |body: &AtRestBody<f64>| on_plane(body, (0., 10.), (0., 1.));
    for tip in [-7.7, -7.0] {
        let body = bracket(tip);
        match open(&body, &ledge(&body)[..1], 3e-3) {
            Err(ShellError::RimCrosses { .. }) => {}
            other => panic!("tip at {tip}: {:?}", other.map(|_| ())),
        }
    }
    let body = bracket(-3.0);
    let cup = open(&body, &ledge(&body)[..1], 3e-3).unwrap_or_else(|e| panic!("{e}"));
    holds_together("the tip clear of it", &cup.body);
}

/// **Where the band cannot tell an end from what is over it, the opening
/// refuses**, and says that rather than a crossing.
#[test]
fn an_end_within_the_band_of_the_body_refuses_undecided() {
    let gap = 5e-6;
    let outline = [
        (-3., 10.),
        (0., 0.),
        (40., 0.),
        (40., 30.),
        (-2.5, 30.),
        (-2.5, 10.15 + gap),
        (25., 18.4 + gap),
        (25., 5.),
        (20., 5.),
        (20., 10.),
    ];
    let body = bar(&outline, 0.04);
    match open(&body, &on_plane(&body, (0., 10.), (0., 1.)), 1e-3) {
        Err(ShellError::RimUncertified { .. }) => {}
        other => panic!("{:?}", other.map(|_| ())),
    }
}

/// **A pair left undecided at a vertex it shares does not stop an opening.**
/// Beside a step of a few micrometres an end and the next wall's inner side
/// meet at a corner where the inner side has a straight angle, and the
/// embedding question finds no plane between them there.
#[test]
fn a_step_of_a_few_micrometres_opens() {
    let outline = [
        (19.3952, 1.6026),
        (4.3295, 20.3618),
        (-16.7106, 0.3833),
        (1.6766, -12.5325),
    ];
    let body = bar(&outline, 0.01375);
    let side = on_plane(&body, outline[0], (20.3618 - 1.6026, 19.3952 - 4.3295));
    assert_eq!(side.len(), 1);
    let cup = open(&body, &side, 1e-3).unwrap_or_else(|e| panic!("{e}"));
    holds_together("the bar", &cup.body);
}

/// The bulge of a quarter turn.
fn quarter() -> f64 {
    (PI / 8.0).tan()
}

/// A bar 60 × 40 mm across and 30 mm long, its four edges along `z` rounded
/// at 4 mm.
fn rounded_bar() -> AtRestBody<f64> {
    let tol = Tol::witness();
    let (w, d, r, q) = (60., 40., 4., quarter());
    let outline = [
        (r, 0., 0.),
        (w - r, 0., q),
        (w, r, 0.),
        (w, d - r, q),
        (w - r, d, 0.),
        (r, d, q),
        (0., d - r, 0.),
        (0., r, q),
    ]
    .map(|(x, y, bulge)| (Point2::new(x * 1e-3, y * 1e-3), bulge));
    finished("the bar", prism(outline.into(), 0.03, tol), tol)
}

/// **A side that runs smoothly into the rounds beside it, and stands square
/// to the ends**, opened: one side, two that face each other, two with a
/// round between them, and all four. The ends stay whole, and between
/// them each opened side takes its wall from one round to the next.
#[test]
fn a_side_between_upright_rounds_opens() {
    let body = rounded_bar();
    let (front, back) = (((0., 0.), (0., 1.)), ((0., 40.), (0., 1.)));
    let (left, right) = (((0., 0.), (1., 0.)), ((60., 0.), (1., 0.)));
    let round = |r: f64| (4.0 - PI) * r * r;
    for t in [0.5, 1.0, 2.0, 3.0] {
        let whole = 60.0 * 40.0 - round(4.0);
        let hollow = (60.0 - 2.0 * t) * (40.0 - 2.0 * t) - round(4.0 - t);
        for (what, sides, run) in [
            ("one side", vec![front], 52.0),
            ("two sides that face", vec![front, back], 104.0),
            ("two sides beside one round", vec![front, right], 84.0),
            ("all four", vec![front, right, back, left], 168.0),
        ] {
            let faces: Vec<_> = sides
                .iter()
                .flat_map(|&(at, n)| on_plane(&body, at, n))
                .collect();
            assert_eq!(faces.len(), sides.len());
            let want = 2.0 * t * whole + (30.0 - 2.0 * t) * (whole - hollow - run * t);
            opens(
                &format!("{what}, t = {t} mm"),
                &body,
                &faces,
                t * 1e-3,
                want * 1e-9,
            );
        }
    }
}

/// **A side with a round at one end and a sharp corner at the other.**
#[test]
fn a_side_between_a_round_and_a_sharp_corner_opens() {
    let tol = Tol::witness();
    let outline = [
        (0., 0., 0.),
        (15., 0., quarter()),
        (20., 5., 0.),
        (20., 20., 0.),
        (0., 20., 0.),
    ]
    .map(|(x, y, bulge)| (Point2::new(x * 1e-3, y * 1e-3), bulge));
    let body = finished("the bar", prism(outline.into(), 0.01, tol), tol);
    let side = on_plane(&body, (20., 10.), (1., 0.));
    for t in [0.1_f64, 1.0, 2.0] {
        let off = |r: f64| (1.0 - PI / 4.0) * r * r;
        let whole = 400.0 - off(5.0);
        let hollow = (20.0 - 2.0 * t).powi(2) - off(5.0 - t);
        let mouth = (15.0 - t) * t;
        let want = 2.0 * t * whole + (10.0 - 2.0 * t) * (whole - hollow - mouth);
        opens(&format!("t = {t} mm"), &body, &side, t * 1e-3, want * 1e-9);
    }
}
