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
use topo::{AtRestBody, FaceKey, ShellError};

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
        .unwrap_or_else(|e| panic!("{what}: {e}"))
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
    let cone = |foot: f64, lean: f64| -> Offset<'_> {
        Box::new(move |y, t| foot + lean * y - t * slope.hypot(1.0))
    };
    let cases: [(&str, f64, (f64, f64), f64, Offset<'_>); 3] = [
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
