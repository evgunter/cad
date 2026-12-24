//! Review rows for the spline side reader.
use super::*;
use core::f64::consts::TAU;

/// One edge whose carrier is the polyline through `p`, on the plane chart.
fn polyline(p: &[P], pieces: &mut Vec<Piece<f64>>) -> Row<f64> {
    let n = p.len() - 1;
    let first = pieces.len();
    pieces.extend(p.windows(2).map(|w| seg(w[0], w[1])));
    let breaks: Vec<f64> = (0..=n).map(|i| i as f64 / n as f64).collect();
    let over = |p: P| Point3::new(p[0], p[1], 0.0);
    let net: Vec<_> = p.iter().map(|&p| over(p)).collect();
    let carrier = NurbsCurve3::new(knots(&breaks, 1), net, vec![1.0; n + 1]).unwrap();
    Row {
        pieces: first..pieces.len(),
        edge: Edge {
            carrier: Curve3::Nurbs(std::sync::Arc::new(carrier)),
            span: (0.0, 1.0),
            ends: [over(p[0]), over(p[n])],
        },
        forward: true,
    }
}

/// A figure of eight of `n` straight pieces.
fn eight(n: usize) -> Vec<Piece<f64>> {
    let p: Vec<P> = (0..n)
        .map(|i| {
            let t = TAU * (i as f64 + 0.25) / n as f64;
            [t.sin(), t.sin() * t.cos()]
        })
        .collect();
    polygon(&p)
}

fn eight_read(n: usize) -> Result<Sign, SideUnread> {
    let sheet = plane(-6.0, 6.0);
    On::open(&sheet).read([0.0; 2], &[(eight(n), vec![])], witness(), |x| x)
}

/// Under the cap a figure of eight is said to cross.
#[test]
fn p_eight_under_the_cap() {
    assert_eq!(eight_read(20_000), Err(SideUnread::Crosses));
}

/// **A cap decides whether there is an answer, never which** (DESIGN
/// `[failure]`): the same figure, with more pieces than half the cap.
#[test]
fn p_eight_past_the_cap() {
    let read = eight_read(40_000);
    assert!(read.is_err(), "a figure of eight reads a side: {read:?}");
}

/// A strip `1.9ε` wide with a square centimetre room at `at`, its long
/// sides one edge each.
fn tadpole(at: f64) -> Stated<f64> {
    let (e, room) = (eps(), 0.01);
    let w = 1.9 * e;
    let n = 100;
    let mut top = Vec::new();
    for i in (0..=n).rev() {
        let x = i as f64 / n as f64;
        if (x - at).abs() < 1e-9 {
            top.extend([
                [at + room / 2.0, w],
                [at + room / 2.0, room],
                [at - room / 2.0, room],
                [at - room / 2.0, w],
            ]);
        } else {
            top.push([x, w]);
        }
    }
    let mut pieces = Vec::new();
    let rows = vec![
        polyline(&[[0.0, 0.0], [1.0, 0.0]], &mut pieces),
        polyline(&[[1.0, 0.0], [1.0, w]], &mut pieces),
        polyline(&top, &mut pieces),
        polyline(&[[0.0, w], [0.0, 0.0]], &mut pieces),
    ];
    (pieces, rows)
}

/// A room of a square centimetre off a long thin strip is found wherever
/// it stands along it.
#[test]
fn p_a_room_off_a_strip_is_found() {
    let sheet = plane(-6.0, 6.0);
    let missed: Vec<_> = (3..98)
        .filter(|&k| {
            let read =
                On::open(&sheet).read([0.0; 2], &[tadpole(f64::from(k) / 100.0)], witness(), |x| x);
            assert_ne!(read, Ok(Sign::Negative));
            read.is_err()
        })
        .collect();
    assert_eq!(missed, [] as [i32; 0], "of 95");
}

/// One closed edge that crosses itself: what it reads.
#[test]
fn p_one_edge_that_crosses_itself() {
    let sheet = plane(-6.0, 6.0);
    let mut out = Vec::new();
    for from in 0..20 {
        let p: Vec<P> = (0..=60)
            .map(|i| {
                let t = TAU * (f64::from(i % 60) / 60.0 + (f64::from(from) + 0.3) / 20.0);
                [t.sin(), t.sin() * t.cos()]
            })
            .collect();
        let mut pieces = Vec::new();
        let rows = vec![polyline(&p, &mut pieces)];
        out.push(On::open(&sheet).read([0.0; 2], &[(pieces, rows)], witness(), |x| x));
    }
    println!("ONE EDGE: {out:?}");
    assert!(
        out.iter().all(Result::is_err),
        "a side is read off a figure of eight"
    );
}

/// A rectilinear histogram on whole coordinates, or a star, run
/// counterclockwise, in `[0, 1]²`.
fn fat(rng: &mut test_utils::fuzz::Rng) -> (Vec<P>, P, f64) {
    if rng.unit() < 0.5 {
        let n = 1 + rng.below(6);
        let h = |k: usize| k as f64 / 16.0;
        let (mut low, mut high) = (Vec::new(), Vec::new());
        for i in 0..n {
            let (a, b) = (h(1 + rng.below(6)), h(9 + rng.below(6)));
            let (x0, x1) = ((i as f64) / 8.0 + 0.125, (i as f64 + 1.0) / 8.0 + 0.125);
            low.extend([[x0, a], [x1, a]]);
            high.extend([[x0, b], [x1, b]]);
        }
        high.reverse();
        low.extend(high);
        low.dedup();
        (low, [0.1875, 0.5], 0.05)
    } else {
        let n = 3 + rng.below(20);
        let turn: Vec<f64> = (0..n)
            .map(|i| TAU * (i as f64 + 0.8 * rng.unit()) / n as f64)
            .collect();
        let p = turn.iter().map(|t| {
            let r = rng.range(0.2, 0.45);
            [0.5 + r * t.cos(), 0.5 + r * t.sin()]
        });
        // The centre stands inside where no two turns are half a round apart.
        (p.collect(), [0.5, 0.5], 0.02)
    }
}

fn shoelace(p: &[P]) -> f64 {
    (0..p.len())
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            0.5 * (a[0] * b[1] - a[1] * b[0])
        })
        .sum()
}

/// Every fat face reads the way its loops run: on affine charts of either
/// hand, sheared, with straight edges, and on wild bicubic ones with
/// folds, with and without a hole, at both scalars.
#[test]
fn p_no_fat_face_is_read_the_other_way() {
    let mut rng = test_utils::fuzz::start("spline-side-review-fat");
    let (mut read, mut unread) = (0, Vec::new());
    for case in 0..240 {
        let (p, c, r) = fat(&mut rng);
        assert!(shoelace(&p) > 0.0);
        let mut loops = vec![p];
        if case % 3 == 0 && loops[0].len() > 8 {
            loops.push(vec![
                [c[0] - r, c[1]],
                [c[0], c[1] + r],
                [c[0] + r, c[1]],
                [c[0], c[1] - r],
            ]);
        }
        let flip = rng.unit() < 0.5;
        if flip {
            loops.iter_mut().for_each(|l| l.reverse());
        }
        let affine = case % 2 == 0;
        let sheet = if affine {
            let mut v = || {
                [
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                ]
            };
            let (o, a, b) = (v(), v(), v());
            let at = |u: f64, w: f64| core::array::from_fn(|k| o[k] + a[k] * u + b[k] * w);
            surface(
                (&[0.0, 1.0], 1),
                (&[0.0, 1.0], 1),
                &[
                    vec![at(0.0, 0.0), at(0.0, 1.0)],
                    vec![at(1.0, 0.0), at(1.0, 1.0)],
                ],
            )
        } else {
            let wild = [0.1, 0.3, 1.0][rng.below(3)];
            let grid: Vec<Vec<[f64; 3]>> = (0..4)
                .map(|i| {
                    (0..4)
                        .map(|j| {
                            [
                                f64::from(i) / 3.0 + rng.range(-wild, wild),
                                f64::from(j) / 3.0 + rng.range(-wild, wild),
                                rng.range(-wild, wild),
                            ]
                        })
                        .collect()
                })
                .collect();
            surface((&[0.0, 1.0], 3), (&[0.0, 1.0], 3), &grid)
        };
        let stated: Vec<Stated<f64>> = loops
            .iter()
            .map(|l| {
                let pieces = polygon(l);
                if !affine {
                    return (pieces, vec![]);
                }
                let rows = (0..l.len())
                    .map(|i| {
                        let at = |q: P| sheet.ders(q[0], q[1]).point;
                        let (a, b) = (at(l[i]), at(l[(i + 1) % l.len()]));
                        let (line, length) = geom::Line::chord(a, b);
                        Row {
                            pieces: i..i + 1,
                            edge: Edge {
                                carrier: Curve3::Line(line),
                                span: (0.0, length),
                                ends: [a, b],
                            },
                            forward: true,
                        }
                    })
                    .collect();
                (pieces, rows)
            })
            .collect();
        let want = if flip { Sign::Negative } else { Sign::Positive };
        let on = On::open(&sheet);
        let got = on.read([0.0; 2], &stated, witness(), |x| x);
        if got.is_ok() {
            assert_eq!(got, Ok(want), "case {case} {}", test_utils::fuzz::replay());
            read += 1;
        } else {
            unread.push((case, got));
        }
        if case % 4 == 0 {
            let held = on.read([0.0; 2], &stated, witness(), Interval::from_f64);
            assert!(held.is_err() || held == Ok(want), "case {case} held");
        }
    }
    println!("FAT: {read} read, unread {unread:?}");
    assert!(unread.is_empty(), "{unread:?}");
}

/// Bands of a closed channel between random floors and roofs, each started
/// anywhere, with a hole: the band between them, either way round.
#[test]
fn p_no_band_of_a_closed_channel_is_read_the_other_way() {
    let mut rng = test_utils::fuzz::start("spline-side-review-bands");
    let mut unread = Vec::new();
    for case in 0..150 {
        let (u0, per) = [(0.0, 1.0), (3.0, 2.5), (-7.1, 0.37)][case % 3];
        let sheet = round_the_axis(u0, per, case % 2 == 0);
        let mut graph = |lo: f64, hi: f64| -> Vec<P> {
            let (n, s) = (1 + rng.below(6), rng.range(-1.0, 1.0));
            let s = if rng.unit() < 0.4 {
                (s * 10.0).round() / 10.0
            } else {
                s
            };
            let mut p: Vec<P> = (0..n)
                .map(|i| [u0 + per * (s + i as f64 / n as f64), rng.range(lo, hi)])
                .collect();
            p.push([p[0][0] + per, p[0][1]]);
            p
        };
        let (floor, mut roof) = (graph(0.02, 0.35), graph(0.65, 0.98));
        roof.reverse();
        let open = |p: &[P]| p.windows(2).map(|w| seg(w[0], w[1])).collect::<Vec<_>>();
        let mut loops = vec![open(&floor), open(&roof)];
        if case % 4 == 0 {
            let c = u0 + per * rng.range(-0.3, 1.3);
            let r = per * 0.1;
            loops.push(polygon(&[[c - r, 0.5], [c, 0.6], [c + r, 0.5], [c, 0.4]]));
        }
        let flip = case % 5 < 2;
        if flip {
            loops = loops.iter().map(|l| back(l)).collect();
        }
        let stated: Vec<_> = loops.into_iter().map(|l| (l, vec![])).collect();
        let on = On {
            chart: &sheet,
            periods: [Some(per), None],
            wound: Some(Channel::U),
        };
        let want = if flip { Sign::Negative } else { Sign::Positive };
        let got = on.read([0.0; 2], &stated, witness(), |x| x);
        if got.is_ok() {
            assert_eq!(got, Ok(want), "case {case}, {}", test_utils::fuzz::replay());
        } else {
            unread.push((case, got));
        }
    }
    println!("BANDS unread {unread:?}");
    assert!(unread.is_empty(), "{unread:?}");
}

/// The promise on sheets that curve within a few ε to some tens, the edges
/// ε off them and the vertices ε further.
#[test]
fn p_the_promise_near_its_premise() {
    let e = eps();
    let mut rng = test_utils::fuzz::start("spline-side-review-promise");
    for radius in [3.0, 5.0, 8.0, 12.0, 20.0, 50.0] {
        let size = (0.5 * radius * e).max(8.0 * e).min(0.8 * radius * e);
        let sheet = Bent::new(1.0, 0.5 / (radius * e), size);
        let (mut read, mut over) = (0, 0);
        for _ in 0..120 {
            let w = rng.range(2.05, 4.0) * e;
            let l = 0.7 * size;
            if w > 0.75 * size {
                continue;
            }
            let off = [-1.0, 1.0, 0.0][rng.below(3)] * e;
            let p = placed(
                &if rng.unit() < 0.5 {
                    strip(l, w)
                } else {
                    strip(w, l)
                },
                [0.1 * size, 0.1 * size],
                0.0,
            );
            let face = sheet.face(&p, off);
            let got = On::open(&sheet.sheet).read_at(
                [0.0; 2],
                core::slice::from_ref(&face),
                witness(),
                |x| x,
            );
            let Ok((side, at)) = got else { continue };
            assert_eq!(side, Sign::Positive);
            read += 1;
            let q = sheet.sheet.ders(at[0], at[1]);
            let normal = q.du.cross(q.dv).normalize();
            let moved: Vec<P> = face
                .1
                .iter()
                .flat_map(|row| (0..64).map(move |k| (row, f64::from(k) / 64.0)))
                .map(|(row, t)| {
                    let c = row.edge.carrier.eval(t);
                    let from = c - q.point;
                    let by = normal * from.dot(normal) - from;
                    sheet.foot(c + by * (0.999 * e / by.norm()))
                })
                .collect();
            if (winds(&moved, [q.point.x, q.point.y]) - 1.0).abs() > 0.5 {
                over += 1;
            }
        }
        println!("PROMISE radius {radius} eps: {read} read, {over} carried over");
    }
}

/// How the cost grows with the edges, for a face that reads and for one
/// that does not.
#[test]
fn p_cost() {
    let sheet = plane(-6.0, 6.0);
    let on = On::open(&sheet);
    for n in [4, 16, 64, 256, 1024, 4096] {
        let p: Vec<P> = (0..n)
            .map(|i| {
                let t = TAU * f64::from(i) / f64::from(n);
                [t.cos(), t.sin()]
            })
            .collect();
        for (what, squash) in [("round", 1.0), ("thin", 0.9 * eps())] {
            let p: Vec<P> = p.iter().map(|q| [q[0], q[1] * squash]).collect();
            let mut pieces = Vec::new();
            let rows: Vec<_> = (0..p.len())
                .map(|i| polyline(&[p[i], p[(i + 1) % p.len()]], &mut pieces))
                .collect();
            let start = std::time::Instant::now();
            let read = on.read([0.0; 2], &[(pieces, rows)], witness(), |x| x);
            println!("COST {what} {n}: {:?} {}", start.elapsed(), read.is_ok());
            if start.elapsed().as_secs() > 20 {
                break;
            }
        }
    }
}

/// **The certificate alone holds a point off an edge that stands off the
/// sheet**: a line ε up whose foot is `0.1ε` beside the point is `1.005ε`
/// from it, and a movement by `0.1ε` carries it over. The search asks the
/// same before the certificate does, so no row that goes through it says
/// which of the two answered.
///
/// *Breaks if* `stands_clear` takes a plain distance less than 2ε short.
#[test]
fn p_the_certificate_holds_an_edge_off_the_sheet() {
    let e = eps();
    let chart = plane(-6.0, 6.0);
    for (by, up, clear) in [
        (0.1, 1.0, false),
        (0.1, 2.0, false),
        (0.9, 1.0, false),
        (1.1, 1.0, true),
        (0.1, 3.2, true),
    ] {
        let at = |x: f64| Point3::new(x, by * e, up * e);
        let (line, length) = geom::Line::chord(at(-1.0), at(1.0));
        let pieces = [seg([-1.0, by * e], [1.0, by * e])];
        let rows = [Row {
            pieces: 0..1,
            edge: Edge {
                carrier: Curve3::Line(line),
                span: (0.0, length),
                ends: [at(-1.0), at(1.0)],
            },
            forward: true,
        }];
        let loops = [Loop {
            pieces: &pieces,
            rows: &rows,
        }];
        let domain = Rect {
            u: (-6.0, 6.0),
            v: (-6.0, 6.0),
        };
        let sheet = Sheet::of(
            &chart,
            (domain, [0.0; 2]),
            [None; 2],
            &loops,
            None,
            witness(),
        )
        .unwrap();
        let mut spent =
            super::super::Counter::new(super::super::Allowed::fixed(super::super::PIECES));
        let read = sheet.stands_clear(&sheet.spot([0.0, 0.0]), witness(), &mut spent);
        assert_eq!(read, Ok(clear), "{by} beside, {up} up");
    }
}

/// A cube topped by a random bicubic net straight along its sides reads
/// its side, and tier 3 names its flip and nothing before.
#[test]
fn p_a_random_topped_cubes_flip_is_named() {
    let mut rng = test_utils::fuzz::start("spline-side-review-bodies");
    let mut bad = Vec::new();
    for case in 0..40 {
        let wild = [0.05, 0.3, 1.0][case % 3];
        let grid: Vec<Vec<[f64; 3]>> = (0..4)
            .map(|i| {
                (0..4)
                    .map(|j| {
                        let (x, y) = (f64::from(i) / 3.0, f64::from(j) / 3.0);
                        if (1..3).contains(&i) && (1..3).contains(&j) {
                            let mut by = || rng.range(-wild, wild);
                            [x + by(), y + by(), 1.0 + 0.5 * by().abs()]
                        } else {
                            [x, y, 1.0]
                        }
                    })
                    .collect()
            })
            .collect();
        let top = surface((&[0.0, 1.0], 3), (&[0.0, 1.0], 3), &grid);
        let (body, top) = crate::test_support_fixtures::cube_topped_by(top);
        let read = chart_side(&body, top, witness());
        let sound = crate::validate_geometric(&body, Tol::witness()).is_ok();
        let flip = its_flip_is_named(&body, top);
        if read != Ok(Sign::Positive) || !flip {
            bad.push((case, wild, read, sound, flip));
        }
    }
    println!("BODIES bad: {bad:?}");
    assert!(bad.is_empty(), "{bad:?}, {}", test_utils::fuzz::replay());
}

/// A band that winds a closed channel is read from just over 2ε wide, and
/// a narrower one is not (the tiled reader's
/// `a_wound_band_thinner_than_the_band_reads_no_side`); and a chart that is
/// one point, or one line, reads no side and panics nowhere.
#[test]
fn p_a_thin_wound_band_and_a_chart_of_no_area_read_no_side() {
    let sheet = round_the_axis(0.0, 1.0, false);
    let on = On {
        chart: &sheet,
        periods: [Some(1.0), None],
        wound: Some(Channel::U),
    };
    let around = |w: f64| {
        vec![
            vec![seg([0.3, 0.5], [1.3, 0.5])],
            vec![seg([1.0, 0.5 + w], [0.0, 0.5 + w])],
        ]
    };
    assert_eq!(on.side(&around(2.5 * eps()), witness()), Ok(Sign::Positive));
    thin(on.side(&around(1.5 * eps()), witness()));
    for x in [0.0, 1.0] {
        let grid = [vec![[0.0; 3]; 2], vec![[x, 0.0, 0.0]; 2]];
        let flat = surface((&[0.0, 1.0], 1), (&[0.0, 1.0], 1), &grid);
        assert!(
            On::open(&flat)
                .side(&[polygon(&SQUARE)], witness())
                .is_err()
        );
    }
}
