//! **Lofts whose walls come to corners, against oracles that read no wall
//! of theirs.** At v-degree 1 the section of a loft between parallel
//! polygons at height `t` is the polygon of its struts' points there, so a
//! loft that crosses itself has a height whose polygon is not simple. And
//! a point of a cone's mesh, carried from the apex onto the arc's plane,
//! has to lie on the arc's circle within the mesh's chordal tolerance.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/sweep/src/loft.rs",
    "crates/sweep/src/loft/",
    "crates/sweep/src/skin.rs",
    "crates/sweep/src/strut.rs",
    "crates/mesh/src/nurbs_cert.rs",
    "crates/mesh/src/trimmed.rs",
];

use geom_core::{Point2, Tol};
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::{stacked_at, vertex_struts};
use sweep::{Lofted, loft_body};
use test_utils::fuzz;

type P = (f64, f64);
/// The vertex each strut ends at, below and above.
type Ends = (Vec<usize>, Vec<usize>);

/// A star-shaped polygon about `at`, reflex corners and all.
fn star(rng: &mut fuzz::Rng, n: usize, at: P, r: (f64, f64)) -> Vec<P> {
    #[allow(clippy::cast_precision_loss)]
    (0..n)
        .map(|k| {
            let turn = (k as f64 + rng.range(0.1, 0.9)) / n as f64;
            let (s, c) = (core::f64::consts::TAU * turn).sin_cos();
            let r = rng.range(r.0, r.1);
            (at.0 + r * c, at.1 + r * s)
        })
        .collect()
}

fn polygon(points: &[P]) -> ProfileLoop<f64> {
    ProfileLoop::polygon(points.iter().map(|&(x, y)| Point2::new(x, y)))
}

/// Struts round both loops: each step goes on by a vertex on one or both.
fn struts(rng: &mut fuzz::Rng, n: usize, m: usize) -> (Vec<usize>, Vec<usize>) {
    let (mut a, mut b) = (vec![0], vec![0]);
    let (mut i, mut j) = (0, 0);
    loop {
        match (i < n, j < m) {
            (true, true) => match rng.below(3) {
                0 => i += 1,
                1 => j += 1,
                _ => (i, j) = (i + 1, j + 1),
            },
            (true, false) => i += 1,
            _ => j += 1,
        }
        if (i, j) == (n, m) {
            return (a, b);
        }
        a.push(i);
        b.push(j);
    }
}

/// The least distance between sides of `polys` that share no corner, signed: negative where two cross.
fn clear(polys: &[Vec<P>]) -> f64 {
    let sides: Vec<(usize, usize, usize, P, P)> = polys
        .iter()
        .enumerate()
        .flat_map(|(l, p)| {
            let n = p.len();
            (0..n).map(move |k| (l, k, n, p[k], p[(k + 1) % n]))
        })
        .collect();
    let cross = |a: P, b: P, c: P| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    let to_side = |p: P, a: P, b: P| {
        let d = (b.0 - a.0, b.1 - a.1);
        let l = d.0 * d.0 + d.1 * d.1;
        let s = (((p.0 - a.0) * d.0 + (p.1 - a.1) * d.1) / l).clamp(0.0, 1.0);
        (p.0 - a.0 - s * d.0).hypot(p.1 - a.1 - s * d.1)
    };
    let mut least = f64::INFINITY;
    for (x, &(l, k, n, a, b)) in sides.iter().enumerate() {
        for &(l2, k2, _, c, d) in &sides[x + 1..] {
            if l == l2 && ((k + 1) % n == k2 || (k2 + 1) % n == k) {
                // Neighbours: a side turned back over the one before it.
                continue;
            }
            let crosses =
                cross(a, b, c) * cross(a, b, d) < 0.0 && cross(c, d, a) * cross(c, d, b) < 0.0;
            let gap = to_side(a, c, d)
                .min(to_side(b, c, d))
                .min(to_side(c, a, b))
                .min(to_side(d, a, b));
            least = least.min(if crosses { -gap } else { gap });
        }
    }
    least
}

fn area(p: &[P]) -> f64 {
    let n = p.len();
    (0..n)
        .map(|k| (p[k].0 * p[(k + 1) % n].1 - p[(k + 1) % n].0 * p[k].1) / 2.0)
        .sum()
}

/// The measured volume and its half-width.
fn volume(l: &Lofted<f64>) -> (f64, f64) {
    let tol = Tol::witness();
    let m = topo::mass_properties(&l.body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure;
    (m.volume, m.volume_pad)
}

/// **A random loft that builds holds its slices' volume and counts**, with
/// and without a hole, in order and through corner walls. One whose walls
/// cross can build today, which
/// [`a_loft_whose_walls_cross_builds_and_says_nothing`] pins, so it is
/// counted here and not refused.
#[test]
fn a_random_loft_that_builds_holds_its_slices_volume() {
    // Pinned red at 1e-6, as it has been since PR 10577 landed it: there no
    // loft through corner walls finishes, so none is counted as built
    // (`work/loftmatch/no-random-loft-through-corner-walls-builds-at-1e-6.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-6],
        "a random loft that builds holds its slices volume",
        &["corners true: NotFinished"],
        a_random_loft_that_builds_holds_its_slices_volume_row,
    );
}

/// The row [`a_random_loft_that_builds_holds_its_slices_volume`] runs, under its pin.
fn a_random_loft_that_builds_holds_its_slices_volume_row() {
    let tol = Tol::witness();
    let mut rng = fuzz::start("sweep::corner_walls_slices");
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for trial in 0..fuzz::scaled(30) {
        let hole = trial % 3 == 0;
        // Without corners, the in-order loft that main builds too.
        let corners = trial % 2 == 0;
        let mut loops: Vec<([Vec<P>; 2], Ends)> = Vec::new();
        for l in 0..1 + usize::from(hole) {
            let n = 3 + rng.below(4);
            let m = if corners { 3 + rng.below(4) } else { n };
            let r = if l == 0 { (2.0, 6.0) } else { (0.3, 1.2) };
            let at = (rng.range(-0.8, 0.8), rng.range(-0.8, 0.8));
            let mut pair = [star(&mut rng, n, (0.0, 0.0), r), star(&mut rng, m, at, r)];
            if l == 1 {
                pair.iter_mut().for_each(|p| p.reverse());
            }
            let s = if corners {
                struts(&mut rng, n, m)
            } else {
                ((0..n).collect(), (0..n).collect())
            };
            loops.push((pair, s));
        }
        let section = |i: usize| -> Vec<ProfileLoop<f64>> {
            loops.iter().map(|(p, _)| polygon(&p[i])).collect()
        };
        let tables: Vec<[(usize, &[usize]); 2]> = loops
            .iter()
            .map(|(p, s)| [(p[0].len(), &s.0[..]), (p[1].len(), &s.1[..])])
            .collect();
        let tables: Vec<&[(usize, &[usize])]> = tables.iter().map(|t| &t[..]).collect();
        let slice = |t: f64| -> Vec<Vec<P>> {
            loops
                .iter()
                .map(|(p, s)| {
                    (0..s.0.len())
                        .map(|k| {
                            let (a, b) = (p[0][s.0[k] % p[0].len()], p[1][s.1[k] % p[1].len()]);
                            (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
                        })
                        .collect()
                })
                .collect()
        };
        let least = (1..400)
            .map(|i| clear(&slice(f64::from(i) / 400.0)))
            .fold(f64::INFINITY, f64::min);
        let got = loft_body::<f64>(
            &[section(0), section(1)],
            &stacked_at(&[0.0, 3.0]),
            &vertex_struts(&tables),
            1,
            tol,
        );
        let what = format!(
            "trial {trial}, hole {hole}, least {least:e}: {loops:?} — {}",
            fuzz::replay()
        );
        match got {
            Ok(l) => {
                if least < -1e-3 {
                    *tally
                        .entry(format!("CROSSING BUILT, corners {corners}"))
                        .or_default() += 1;
                    continue;
                }
                // Simpson is exact: a slice's area is quadratic in t.
                let at = |t: f64| {
                    let s = slice(t);
                    s.iter()
                        .enumerate()
                        .map(|(l, p)| if l == 0 { area(p) } else { -area(p).abs() })
                        .sum::<f64>()
                };
                let want = 3.0 / 6.0 * (at(0.0) + 4.0 * at(0.5) + at(1.0));
                let (v, pad) = volume(&l);
                assert!(
                    (v - want).abs() <= pad + 1e-9 * want,
                    "{v} ± {pad}, {want}: {what}"
                );
                let points: usize = loops.iter().map(|(p, _)| p[0].len() + p[1].len()).sum();
                let walls: usize = loops.iter().map(|(_, s)| s.0.len()).sum();
                assert_eq!(l.body.vertices().count(), points, "{what}");
                assert_eq!(l.body.edges().count(), points + walls, "{what}");
                assert_eq!(l.body.faces().count(), walls + 2, "{what}");
                *tally
                    .entry(format!("built, corners {corners}"))
                    .or_default() += 1;
            }
            Err(e) => {
                let e = format!("{e:?}");
                let kind: String = e.chars().take_while(|c| c.is_alphanumeric()).collect();
                let side = if least > 1e-3 { "simple" } else { "crossing" };
                *tally
                    .entry(format!("{side}, corners {corners}: {kind}"))
                    .or_default() += 1;
            }
        }
    }
    println!("{tally:?}");
    assert!(
        tally.get("built, corners true").is_some_and(|&n| n > 0),
        "{tally:?}"
    );
}

/// **A cone's mesh stays within its chordal tolerance of the cone**: four
/// uneven arcs of a circle to the corners of a quadrilateral, either way
/// up, the apexes far to one side as well as near.
#[test]
fn a_cones_mesh_stays_within_its_chordal_tolerance() {
    let tol = Tol::witness();
    let mut rng = fuzz::start("sweep::corner_cones_mesh");
    let (mut built, mut tightest) = (0, 0.0f64);
    for trial in 0..fuzz::scaled(2) {
        let (r, h) = (rng.range(0.5, 5.0), rng.range(0.5, 12.0));
        let off = (rng.range(-3.0, 3.0), rng.range(-3.0, 3.0));
        let turns: Vec<f64> = (0..4)
            .map(|k| core::f64::consts::TAU * (f64::from(k) + rng.range(-0.3, 0.3)) / 4.0)
            .collect();
        let sweep = |k: usize| (turns[(k + 1) % 4] - turns[k]).rem_euclid(core::f64::consts::TAU);
        let circle = profile::test_support::bulge_loop(
            (0..4)
                .map(|k| {
                    let (s, c) = turns[k].sin_cos();
                    (Point2::new(r * c, r * s), (sweep(k) / 4.0).tan())
                })
                .collect(),
        );
        // Corner k looks at the middle of arc k.
        let corners: Vec<P> = (0..4)
            .map(|k| {
                let (s, c) = (turns[k] + sweep(k) / 2.0).sin_cos();
                let far = rng.range(6.0, 20.0);
                (off.0 + far * c, off.1 + far * s)
            })
            .collect();
        for turned in [false, true] {
            let corners_at: &[usize] = &[0, 0, 1, 1, 2, 2, 3, 3];
            let arcs_at: &[usize] = &[0, 1, 1, 2, 2, 3, 3, 4];
            let mut sections = vec![vec![polygon(&corners)], vec![circle.clone()]];
            let mut table = [(4, corners_at), (4, arcs_at)];
            if turned {
                sections.reverse();
                table.reverse();
            }
            let what = format!("trial {trial}, turned {turned} — {}", fuzz::replay());
            let l = match loft_body::<f64>(
                &sections,
                &stacked_at(&[0.0, h]),
                &vertex_struts(&[&table]),
                1,
                tol,
            ) {
                Ok(l) => l,
                Err(e) => {
                    println!("refused: {what}: {e}");
                    continue;
                }
            };
            built += 1;
            for delta in [0.3, 0.03] {
                let mesh = mesh::tessellate(&l.body, delta, tol)
                    .unwrap_or_else(|e| panic!("{what} at {delta}: {e}"));
                mesh::validate::check_mesh(&mesh).unwrap();
                for (wall, pieces) in l.side_faces[0].iter().enumerate() {
                    // The struts are numbered from the first section's
                    // vertex 0, which two of them share.
                    let strut = l.struts.listed(0, wall).unwrap();
                    if strut % 2 == 1 {
                        continue;
                    }
                    let apex = corners[strut / 2];
                    let patch = pieces[0][0].unwrap();
                    let patch = mesh.patches.iter().find(|p| p.face == patch).unwrap();
                    for t in &patch.triangles {
                        let p = t.map(|i| mesh.positions[i as usize]);
                        for a in 0..=6 {
                            for b in 0..=(6 - a) {
                                let l = [a, b, 6 - a - b].map(|x| f64::from(x) / 6.0);
                                let at = |f: fn(&geom_core::Point3<f64>) -> f64| {
                                    (0..3).map(|i| l[i] * f(&p[i])).sum::<f64>()
                                };
                                let (x, y, z) = (at(|p| p.x), at(|p| p.y), at(|p| p.z));
                                let out = if turned { 1.0 - z / h } else { z / h };
                                if out < 1e-9 {
                                    continue;
                                }
                                let on = (apex.0 + (x - apex.0) / out, apex.1 + (y - apex.1) / out);
                                let d = out * (on.0.hypot(on.1) - r).abs();
                                tightest = tightest.max(d / delta);
                                assert!(
                                    d <= delta * (1.0 + 1e-9),
                                    "{what}, wall {wall} at δ = {delta}: {d:e} off the cone"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    println!("{built} cones' bodies, the farthest {tightest:.4} of δ");
    assert!(built > 0, "no body built — {}", fuzz::replay());
}

type P3 = geom_core::Vec3<f64>;

/// The volume inside closed strips and fans: each wall the mean of its
/// two triangulations, which is a ruled quad's own volume, over straight
/// sides; each cap a fan.
fn spanned(lo: &[P3], hi: &[P3]) -> f64 {
    let tri = |a: P3, b: P3, c: P3| a.dot(b.cross(c)) / 6.0;
    let n = lo.len();
    (0..n)
        .map(|k| {
            let (a, b, c, d) = (lo[k], lo[(k + 1) % n], hi[(k + 1) % n], hi[k]);
            0.5 * (tri(a, b, c) + tri(a, c, d) + tri(a, b, d) + tri(b, c, d)) - tri(lo[0], a, b)
                + tri(hi[0], d, c)
        })
        .sum()
}

/// **A corner the two sections share stands beside walls that come to
/// corners elsewhere**: a square and a triangle hinged on one vertex, the
/// strut there of no length, from every strut and either way up.
#[test]
fn a_pinned_corner_stands_beside_corner_walls_elsewhere() {
    use geom_core::{Affine3, Vec3};
    use sweep::test_support::{rigid_places, turn_about};
    let tol = Tol::witness();
    let square = [(3.0, 0.0), (0.0, 3.0), (-3.0, 0.0), (0.0, -3.0)];
    let triangle = [(2.0, -1.0), (2.0, 1.0), (-3.0, 0.0)];
    let turn = |a: f64| turn_about([-3.0, 0.0, 0.0], [0.0, -1.0, 0.0], a);
    let at: [(usize, usize); 5] = [(0, 0), (0, 1), (1, 1), (2, 2), (3, 0)];
    for turned in [false, true] {
        for first in 0..5 {
            let what = format!("turned {turned}, from strut {first}");
            let at: Vec<_> = (0..5).map(|k| at[(first + k) % 5]).collect();
            let (on_square, on_triangle): (Vec<_>, Vec<_>) = at.iter().copied().unzip();
            let mut sections = vec![vec![polygon(&square)], vec![polygon(&triangle)]];
            let mut table = [(4, &on_square[..]), (3, &on_triangle[..])];
            let mut maps = [Affine3::identity(), turn(0.5)];
            if turned {
                sections.reverse();
                table.reverse();
                maps = [turn(-0.5), Affine3::identity()];
            }
            let l = loft_body::<f64>(
                &sections,
                &rigid_places(&maps, tol),
                &vertex_struts(&[&table]),
                1,
                tol,
            )
            .unwrap_or_else(|e| panic!("{what}: {e}"));
            assert_eq!(
                (
                    l.body.vertices().count(),
                    l.body.edges().count(),
                    l.body.faces().count()
                ),
                (6, 11, 7),
                "{what}"
            );
            let points = |i: usize| -> Vec<Vec3<f64>> {
                let outline: &[P] = if (i == 0) == turned {
                    &triangle
                } else {
                    &square
                };
                at.iter()
                    .map(|&(s, t)| {
                        let p = outline[if outline.len() == 4 { s } else { t }];
                        let p = maps[i].transform_point(geom_core::Point3::new(p.0, p.1, 0.0));
                        Vec3::new(p.x, p.y, p.z)
                    })
                    .collect()
            };
            let want = spanned(&points(0), &points(1));
            let (v, pad) = volume(&l);
            assert!(
                (v - want).abs() <= pad + 1e-9,
                "{what}: {v} ± {pad}, {want}"
            );
            let mesh =
                mesh::tessellate(&l.body, 5e-2, tol).unwrap_or_else(|e| panic!("{what}: {e}"));
            mesh::validate::check_mesh(&mesh).unwrap();
            mesh::validate::check_winding(&mesh).unwrap();
        }
    }
}

/// **An arc of any width runs to one corner**: a circle's arc of 20 to
/// 340 degrees closed by its chord, to one corner of a triangle, whose
/// volume is its slices'.
#[test]
fn an_arc_of_any_width_runs_to_one_corner() {
    let tol = Tol::witness();
    let height = 4.0;
    for degrees in [20.0_f64, 89.0, 91.0, 200.0, 340.0] {
        let half = degrees.to_radians() / 2.0;
        let r = 1.5 / half.sin().max(0.35);
        // The arc runs counterclockwise about +y from its right end.
        let point = |t: f64| {
            let (s, c) = (core::f64::consts::FRAC_PI_2 - half + 2.0 * half * t).sin_cos();
            (r * c, r * s)
        };
        let (a, b) = (point(0.0), point(1.0));
        let dee = profile::test_support::bulge_loop(vec![
            (Point2::new(a.0, a.1), (half / 2.0).tan()),
            (Point2::new(b.0, b.1), 0.0),
        ]);
        let y = r * half.cos();
        let roof = [
            (0.0, y + 0.8 * (r - y)),
            (-0.3, y + 0.2 * (r - y)),
            (0.3, y + 0.2 * (r - y)),
        ];
        // Struts: both of the arc's ends to the roof's top, then the chord.
        let built = loft_body::<f64>(
            &[vec![dee], vec![polygon(&roof)]],
            &stacked_at(&[0.0, height]),
            &vertex_struts(&[&[(2, &[0, 1, 1, 2]), (3, &[0, 0, 1, 2])]]),
            1,
            tol,
        );
        let l = built.unwrap_or_else(|e| panic!("{degrees}: {e}"));
        let slice = |t: f64| {
            let n = 40_000;
            let to = |p: P, q: P| (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
            #[allow(clippy::cast_precision_loss)]
            let mut p: Vec<P> = (0..=n)
                .map(|k| to(point(f64::from(k) / f64::from(n)), roof[0]))
                .collect();
            p.push(to(b, roof[1]));
            p.push(to(a, roof[2]));
            area(&p)
        };
        let want = height / 6.0 * (slice(0.0) + 4.0 * slice(0.5) + slice(1.0));
        let (v, pad) = volume(&l);
        println!(
            "{degrees}: {} pieces, {v} ± {pad}, {want}",
            l.side_faces[0][0].len()
        );
        assert!(
            (v - want).abs() <= pad + 1e-7 * want,
            "{degrees}: {v} ± {pad}, {want}"
        );
        let mesh =
            mesh::tessellate(&l.body, 5e-2, tol).unwrap_or_else(|e| panic!("{degrees}: {e}"));
        mesh::validate::check_mesh(&mesh).unwrap();
    }
}

/// **Two ends of one side near each other share a point or stand apart,
/// or refuse**: over fractions apart by a hundredth of the band to a
/// thousand of it, what builds holds the volume its struts span, and what
/// does not is refused typed.
#[test]
fn two_ends_at_the_band_share_a_point_stand_apart_or_refuse() {
    use sweep::{LoftMatch, Strut, StrutEnd};
    let tol = Tol::witness();
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    for exponent in -11..=-4 {
        for scale in [1.0, 3.0] {
            let gap = scale * 10f64.powi(exponent);
            let within = |fraction| StrutEnd::Within { side: 0, fraction };
            // The top's first side comes to one point of the bottom's, or
            // to two points `gap` apart, between the corners' own struts.
            let v = StrutEnd::Vertex;
            let ends = [
                [v(0), v(0)],
                [within(0.5), v(0)],
                [within(0.5 + gap), v(1)],
                [v(1), v(1)],
                [v(2), v(2)],
                [v(3), v(3)],
            ];
            let struts = ends.map(|e| Strut {
                loop_index: 0,
                ends: e.to_vec(),
            });
            let got = loft_body::<f64>(
                &[vec![polygon(&square)], vec![polygon(&square)]],
                &stacked_at(&[0.0, 1.0]),
                &LoftMatch::Struts(struts.to_vec()),
                1,
                tol,
            );
            match got {
                Ok(l) => {
                    let (v, pad) = volume(&l);
                    let census = (l.body.vertices().count(), l.body.faces().count());
                    println!("{gap:e}: built {census:?} {v} ± {pad}");
                    assert!((v - 1.0).abs() <= pad + 1e-9, "{gap:e}: {v}");
                    let mesh = mesh::tessellate(&l.body, 5e-2, tol);
                    match mesh {
                        Ok(m) => mesh::validate::check_mesh(&m).unwrap(),
                        Err(e) => println!("{gap:e}: does not mesh: {e}"),
                    }
                }
                Err(e) => println!(
                    "{gap:e}: refused {}",
                    e.to_string().chars().take(200).collect::<String>()
                ),
            }
        }
    }
}

/// **A loft whose walls cross builds today, and says nothing.** The loft
/// does not certify that its walls meet at their edges alone
/// (`work/lathe/self-overlapping-spines-build-and-validate.md`). Pinned so
/// that this goes red when it does, and should then ask for the refusal:
/// - a triangle to a triangle, both convex, where the struts run ahead on
///   one before the other, so that the walls cross at every height;
/// - with no corner wall at all, two square holes that change places.
#[test]
fn a_loft_whose_walls_cross_builds_and_says_nothing() {
    let tol = Tol::witness();
    let (lo, hi) = (
        [(-4.0, -3.0), (4.0, -3.0), (0.0, 4.0)],
        [(-3.0, -2.0), (3.0, -2.0), (1.0, 3.0)],
    );
    let up = stacked_at(&[0.0, 3.0]);
    for (below, above) in [
        ([0, 1, 2, 2, 3, 3], [0, 0, 0, 1, 1, 2]),
        ([0, 1, 2, 2, 2, 3], [0, 0, 0, 1, 2, 2]),
        ([0, 0, 0, 1, 1, 2], [0, 1, 2, 2, 3, 3]),
    ] {
        let middle: Vec<P> = below
            .iter()
            .zip(&above)
            .map(|(&i, &j): (&usize, &usize)| {
                let (p, q): (P, P) = (lo[i % 3], hi[j % 3]);
                ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0)
            })
            .collect();
        assert!(
            clear(std::slice::from_ref(&middle)) < 0.0,
            "half way up: {middle:?}"
        );
        let l = loft_body::<f64>(
            &[vec![polygon(&lo)], vec![polygon(&hi)]],
            &up,
            &vertex_struts(&[&[(3, &below), (3, &above)]]),
            1,
            tol,
        );
        assert!(l.is_ok(), "{below:?} {above:?}: {:?}", l.map(|_| ()));
    }
    let four: &[usize] = &[0, 1, 2, 3];
    let bar = [(-6.0, -3.0), (6.0, -3.0), (6.0, 3.0), (-6.0, 3.0)];
    let hole = |x: f64| {
        [
            (x - 1.0, 1.0),
            (x + 1.0, 1.0),
            (x + 1.0, -1.0),
            (x - 1.0, -1.0),
        ]
    };
    let row: &[(usize, &[usize])] = &[(4, four), (4, four)];
    let holes = |a: f64, b: f64| vec![polygon(&bar), polygon(&hole(a)), polygon(&hole(b))];
    let swapped = loft_body::<f64>(
        &[holes(-3.0, 3.0), holes(3.0, -3.0)],
        &up,
        &vertex_struts(&[row, row, row]),
        1,
        tol,
    );
    assert!(swapped.is_ok());
}

/// **What settles two orders of four struts between two circles of two
/// points each**: a strut part way along a side of one circle, to a point
/// of the other. Every wall there has a side on one circle alone, so a
/// strut part way along a side of both crosses the four whichever sides it
/// joins.
#[test]
fn two_orders_between_two_points_each_are_settled_at_a_point_of_one() {
    use sweep::{LoftError, LoftMatch, MatchError, SkinError, Strut, StrutEnd};
    let tol = Tol::witness();
    let circle = |r: f64| {
        profile::test_support::bulge_loop(vec![
            (Point2::new(r, 0.0), 1.0),
            (Point2::new(-r, 0.0), 1.0),
        ])
    };
    let v = StrutEnd::Vertex;
    let half = |side| StrutEnd::Within {
        side,
        fraction: 0.5,
    };
    let answer = |more: Option<[StrutEnd<f64>; 2]>| {
        let ends = [[v(0), v(0)], [v(0), v(1)], [v(1), v(1)], [v(1), v(0)]];
        let struts = ends.into_iter().chain(more).map(|e| Strut {
            loop_index: 0,
            ends: e.to_vec(),
        });
        match loft_body::<f64>(
            &[vec![circle(4.0)], vec![circle(3.0)]],
            &stacked_at(&[0.0, 5.0]),
            &LoftMatch::Struts(struts.collect()),
            1,
            tol,
        ) {
            Err(LoftError::Skin(SkinError::Match(e))) => Some(e),
            _ => None,
        }
    };
    assert!(matches!(
        answer(None),
        Some(MatchError::WallsUndecided { .. })
    ));
    for (a, b) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        let got = answer(Some([half(a), half(b)]));
        assert!(
            matches!(got, Some(MatchError::StrutsCross { .. })),
            "sides {a} and {b}: {got:?}"
        );
    }
    assert_eq!(answer(Some([half(0), v(1)])), None, "one order is left");
}
