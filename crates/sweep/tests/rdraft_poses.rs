fn graft(a: &Body<f64>, b: &Body<f64>) -> Body<f64> {
    let mut out = a.clone();
    topo::graft_disjoint(&mut out, b).unwrap();
    out
}
#[test]
fn poses() {
    let g = &mut Rng(7);
    let blk = || bx((0., 4.), (0., 3.), (0., 2.));
    // A. sheared prism cut in two by a slot; its upper half slides into a third solid.
    let shear = side(&[(0., 0.), (1., 0.), (11., 10.), (10., 10.)], (0., 1.));
    let two = less(shear.clone(), bx((-5., 20.), (-1., 2.), (2., 8.)));
    println!(
        "A solids {} surfs {:?}",
        two.solids().count(),
        model(&two)
            .faces
            .iter()
            .map(|f| (f.surf.clone(), f.n))
            .collect::<Vec<_>>()
    );
    let big = bx((-3., 4.), (-2., 3.), (7., 12.));
    let op = rest(graft(&two, &big));
    let w = [at(&op, [-1., 0., 1.], [0., 0., 0.])];
    let ws: Vec<FaceKey> = model(&op)
        .faces
        .iter()
        .filter(|f| f.n.x.abs() > 0.1 && f.n.x.abs() < 0.9)
        .map(|f| f.key)
        .collect();
    println!("A walls {}", ws.len());
    for z in [0.0, 1.0] {
        probe(
            "A shear stands up inside a third solid",
            &op,
            &ws,
            lvl(z, 0.0),
            g,
            true,
        );
    }
    // C. a wall in two faces side by side
    let c = rest(slab(
        &[&[(0., 0.), (2., 0.), (4., 0.), (4., 3.), (0., 3.)]],
        (0., 2.),
    ));
    println!("C faces {}", model(&c).faces.len());
    probe(
        "C collinear profile vertex, all walls",
        &c,
        &sides(&c),
        lvl(0., 2. * DEG),
        g,
        true,
    );
    // E. a square hole through a drafted wall
    let e = rest(less(blk(), bx((-1., 5.), (1., 2.), (0.5, 1.5))));
    probe(
        "E hole through both x walls",
        &e,
        &[
            at(&e, [1., 0., 0.], [4., 0., 0.]),
            at(&e, [-1., 0., 0.], [0., 0., 0.]),
        ],
        lvl(1., 5. * DEG),
        g,
        true,
    );
    probe(
        "E 85",
        &e,
        &[
            at(&e, [1., 0., 0.], [4., 0., 0.]),
            at(&e, [-1., 0., 0.], [0., 0., 0.]),
        ],
        lvl(1., 85. * DEG),
        g,
        true,
    );
    // a blind pocket in a drafted wall, 0.2 deep
    let e2 = rest(less(blk(), bx((3.8, 5.), (1., 2.), (0.5, 1.5))));
    for a in [5., 15., 25., -40.] {
        probe(
            &format!("E2 blind pocket {a}"),
            &e2,
            &[at(&e2, [1., 0., 0.], [4., 0., 0.])],
            lvl(0., a * DEG),
            g,
            true,
        );
    }
    // G. boss over pocket
    let h = rest(less(
        plus(blk(), bx((0.5, 1.5), (1., 2.), (2., 3.))),
        bx((1.7, 2.7), (1.2, 1.8), (1., 3.5)),
    ));
    let b = at(&h, [1., 0., 0.], [1.5, 0., 0.]);
    probe(
        "G boss overhangs pocket (neutral at foot)",
        &h,
        &[b],
        lvl(2., -30. * DEG),
        g,
        true,
    );
    probe(
        "G boss foot reaches pocket (neutral at top)",
        &h,
        &[b],
        lvl(3., 30. * DEG),
        g,
        true,
    );
    probe(
        "G boss foot swallows pocket",
        &h,
        &[b],
        lvl(3., 60. * DEG),
        g,
        true,
    );
    // two pockets growing
    let t = rest(less(
        less(blk(), bx((1., 1.5), (1., 2.), (0.5, 3.))),
        bx((1.7, 1.8), (1.2, 1.8), (1.5, 3.)),
    ));
    let b = at(&t, [-1., 0., 0.], [1.5, 0., 0.]);
    for a in [2., 9., 15., 30.] {
        probe(
            &format!("T pocket grows over a shallower one {a}"),
            &t,
            &[b],
            lvl(0.5, a * DEG),
            g,
            true,
        );
    }
    // exact touches
    let mut two = graft(&blk(), &bx((4.5, 6.), (1., 2.), (1., 2.)));
    let x = rest(two);
    probe(
        "F wall touches an edge of another solid",
        &x,
        &[at(&x, [1., 0., 0.], [4., 0., 0.])],
        lvl(0., -(0.25f64.atan())),
        g,
        true,
    );
    probe(
        "F' just short",
        &x,
        &[at(&x, [1., 0., 0.], [4., 0., 0.])],
        lvl(0., -(0.2499f64.atan())),
        g,
        true,
    );
}
#[test]
fn curved() {
    let g = &mut Rng(7);
    let hole = |z: (f64, f64)| {
        extruded(
            sketch_at(z.0),
            vec![profile::test_support::bulge_loop(vec![
                (Point2::new(1.5, 1.5), 1.0),
                (Point2::new(2.5, 1.5), 1.0),
            ])],
            z.1 - z.0,
            tol(),
        )
    };
    let blk = || bx((0., 4.), (0., 3.), (0., 2.));
    let say = |n: &str, op: &D, w: &[FaceKey], a: f64| {
        let t = std::time::Instant::now();
        match draft_faces(op, w, lvl(0., a * DEG), tol()) {
            Ok(o) => println!(
                "{n} {a}: Ok {:?} {:?}",
                topo::mass_properties(&o.body, tol(), topo::test_support::pinned_resolution(tol()))
                    .map(|v| v.enclosure.volume),
                t.elapsed()
            ),
            Err(e) => println!(
                "{n} {a}: {}\n    {} {:?}",
                tag(&e),
                e.render(geom_brep::recourse::Reading::Build),
                t.elapsed()
            ),
        }
    };
    let bored = less(blk(), hole((-1., 3.)));
    let op = rest(bored.clone());
    let outer = |b: &Body<f64>| -> Vec<FaceKey> {
        [
            ([1., 0., 0.], [4., 0., 0.]),
            ([-1., 0., 0.], [0., 0., 0.]),
            ([0., 1., 0.], [0., 3., 0.]),
            ([0., -1., 0.], [0., 0., 0.]),
        ]
        .iter()
        .map(|&(n, p)| at(b, n, p))
        .collect()
    };
    say("bored", &op, &outer(&op), 2.);
    let rims: Vec<EdgeKey> = op
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let fs = topo::edge_faces(&op, e);
            let m = model(&op);
            fs.iter().any(|f| !m.faces.iter().any(|x| x.key == *f))
                && fs
                    .iter()
                    .any(|f| m.faces.iter().any(|x| x.key == *f && x.n.z > 0.5))
        })
        .collect();
    println!("rims {}", rims.len());
    match fillet_edges(&op, &rims, 0.1, tol()) {
        Ok(b) => {
            say("bore with filleted rim", &b.body, &outer(&b.body), 2.);
            say(
                "bore with filleted rim, one wall",
                &b.body,
                &outer(&b.body)[..1],
                2.,
            )
        }
        Err(e) => println!("fillet {:?}", e.error),
    }
    match sweep::blend::build::chamfer_edges(&op, &rims, 0.1, tol()) {
        Ok(b) => say("bore with chamfered rim", &b.body, &outer(&b.body), 2.),
        Err(e) => println!("chamfer {:?}", e.error),
    }
    // cylinder boss
    let boss = rest(plus(blk(), hole((2., 3.))));
    say("round boss", &boss, &outer(&boss), 2.);
    let brims: Vec<EdgeKey> = boss
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let fs = topo::edge_faces(&boss, e);
            let m = model(&boss);
            fs.iter().any(|f| !m.faces.iter().any(|x| x.key == *f))
                && fs.iter().any(|f| {
                    m.faces
                        .iter()
                        .any(|x| x.key == *f && x.n.z > 0.5 && x.o.z < 2.5)
                })
        })
        .collect();
    match fillet_edges(&boss, &brims, 0.1, tol()) {
        Ok(b) => say("round boss, filleted foot", &b.body, &outer(&b.body), 2.),
        Err(e) => println!("fillet {:?}", e.error),
    }
    // rect pocket with rounded uprights
    let pk = rest(less(blk(), bx((1., 3.), (1., 2.), (0.5, 3.))));
    let up: Vec<EdgeKey> = model(&pk)
        .edges
        .iter()
        .filter(|(_, a, b)| {
            let m = model(&pk);
            let (p, q) = (m.at[a], m.at[b]);
            (p.z - q.z).abs() > 0.1 && p.x > 0.5 && p.x < 3.5
        })
        .map(|x| x.0)
        .collect();
    match fillet_edges(&pk, &up, 0.2, tol()) {
        Ok(b) => {
            println!("ups {}", up.len());
            say("pocket with rounded uprights", &b.body, &outer(&b.body), 2.);
        }
        Err(e) => println!("fillet {:?}", e.error),
    }
    // spherical dimple
    let dim = rest(less(
        blk(),
        sweep::test_support::ball_poled_z(0.5, Vec3::new(2., 1.5, 2.), tol()),
    ));
    say("ball dimple", &dim, &outer(&dim), 2.);
    let dim = rest(less(
        blk(),
        sweep::test_support::ball_poled_z(0.5, Vec3::new(2., 1.5, 2.2), tol()),
    ));
    say("shallow dimple", &dim, &outer(&dim), 2.);
    // horizontal bore through y walls, x walls drafted
    let hz = {
        let p = vec![profile::test_support::bulge_loop(vec![
            (Point2::new(1.5, 1.0), 1.0),
            (Point2::new(2.5, 1.0), 1.0),
        ])];
        less(
            blk(),
            extruded(
                sketch_from_axes(
                    Point3::new(0., 4., 0.),
                    Vec3::unit_x(),
                    Vec3::unit_z(),
                    tol(),
                ),
                p,
                5.0,
                tol(),
            ),
        )
    };
    let hz = rest(hz);
    say("bore along y, x walls drafted", &hz, &outer(&hz)[..2], 2.);
    say(
        "bore along y, x walls drafted hard",
        &hz,
        &outer(&hz)[..1],
        40.,
    );
}
#[test]
fn poses2() {
    let g = &mut Rng(9);
    // A2. a sheared void in two halves; the upper leaves its solid.
    let two = less(
        side(&[(0., 0.), (1., 0.), (11., 10.), (10., 10.)], (0., 1.)),
        bx((-5., 20.), (-1., 2.), (2., 8.)),
    );
    let host = side(
        &[
            (-1., -1.),
            (12., -1.),
            (12., 11.),
            (7., 11.),
            (7., 4.),
            (-1., 4.),
        ],
        (-1., 2.),
    );
    let op = rest(less(host, two));
    println!("A2 shells {}", op.shells().count());
    let ws: Vec<FaceKey> = model(&op)
        .faces
        .iter()
        .filter(|f| f.n.x.abs() > 0.1 && f.n.x.abs() < 0.9)
        .map(|f| f.key)
        .collect();
    probe("A2 void leaves its solid", &op, &ws, lvl(1.0, 0.0), g, true);
    // H. the lever is the reach from a point of the pivot line, not from the line.
    for len in [0.02, 1.0, 100.0] {
        let bar = rest(bx((0., len), (0., 0.01), (0., 2.)));
        let top = at(&bar, [0., 0., 1.], [0., 0., 2.]);
        for lean in [1e-8, 1e-7, 1e-6] {
            probe(
                &format!("H bar length {len} lean {lean}"),
                &bar,
                &[top],
                dr(
                    Vec3::new(0., lean, 1.),
                    Point3::new(0., 0.005, 0.),
                    Vec3::unit_y(),
                    89. * DEG,
                ),
                g,
                true,
            );
        }
    }
    // J. a neutral plane a hair off level: level edges climb inside the band.
    let b = rest(bx((0., 4.), (0., 3.), (0., 2.)));
    for t in [1e-11, 5e-10, 1e-9, 2e-9, 1e-8] {
        probe(
            &format!("J neutral tilted {t}"),
            &b,
            &sides(&b),
            dr(
                Vec3::unit_z(),
                Point3::new(0., 0., 1.),
                Vec3::new(t, 0., 1.),
                2. * DEG,
            ),
            g,
            true,
        );
    }
    // K. which wall a Pass names.
    let l = slab(
        &[&[(0., 0.), (4., 0.), (4., 1.), (1., 1.), (1., 3.), (0., 3.)]],
        (0., 2.),
    );
    let op = rest(graft(&l, &bx((-0.2, -0.1), (1.1, 1.2), (1.4, 1.8))));
    let (w1, w2) = (
        at(&op, [0., 1., 0.], [2., 1., 0.]),
        at(&op, [-1., 0., 0.], [0., 0.5, 0.]),
    );
    println!("K inner step wall {w1}, the wall that passes {w2}");
    for (n, w) in [
        ("both", vec![w1, w2]),
        ("other order", vec![w2, w1]),
        ("w1 alone", vec![w1]),
        ("w2 alone", vec![w2]),
    ] {
        probe(
            &format!("K {n}"),
            &op,
            &w,
            lvl(0., -(0.5f64.atan())),
            g,
            true,
        );
    }
    // I. one surface, both outward sides.
    let s = plus(
        bx((0., 2.), (0., 1.), (0., 2.)),
        bx((2., 4.), (0., 1.), (1., 3.)),
    );
    let op = rest(s);
    let m = model(&op);
    let xs: Vec<&F> = m
        .faces
        .iter()
        .filter(|f| f.n.x.abs() > 0.9 && (f.o.x - 2.).abs() < 1e-9)
        .collect();
    println!(
        "I {:?}",
        xs.iter()
            .map(|f| (f.surf.clone(), f.n.x))
            .collect::<Vec<_>>()
    );
    for f in &xs {
        probe(
            "I one",
            &op,
            &[f.key],
            lvl(if f.n.x > 0. { 0.5 } else { 2.5 }, 5. * DEG),
            g,
            true,
        );
    }
    // coplanar pieces: T split of a wall by an edge up it
    let s = plus(
        bx((0., 2.), (0., 1.), (0., 2.)),
        bx((2., 4.), (0., 1.), (0., 2.)),
    );
    let op = rest(s);
    println!(
        "union of two flush blocks: faces {}",
        model(&op).faces.len()
    );
    let q = rest(b.clone().into_inner_probe());
}
trait Inn {
    fn into_inner_probe(self) -> Body<f64>;
}
impl Inn for D {
    fn into_inner_probe(self) -> Body<f64> {
        let b: &Body<f64> = &self;
        b.clone()
    }
}
/// Angles and the pivot line on random leaning walls, an oblique plane, twice.
#[test]
fn angle_and_pivot() {
    let mut g = Rng(3);
    let (mut ok, mut worst_a, mut worst_p, mut worst_t) = (0, 0.0f64, 0.0f64, 0.0f64);
    for _ in 0..4000 {
        let s = star(&mut g, (0., 1.), (1., 2.));
        let op = rest(side(&s, (-1., 1.)));
        let m = model(&op);
        let f = m.faces[g.n(m.faces.len())].clone();
        let pull = unit(Vec3::new(g.r(-1., 1.), g.r(-1., 1.), g.r(-1., 1.)));
        let nn = unit(Vec3::new(g.r(-1., 1.), g.r(-1., 1.), g.r(-1., 1.)));
        let o = m.at[&f.loops[0][0]]
            .mid(m.at[&f.loops[0][1]])
            .mid(m.at[&f.loops[0][2]]);
        let have = f.n.dot(pull.get()).asin();
        let a = have + g.r(-10., 10.) * DEG;
        if a.abs() > 1.5 {
            continue;
        }
        let d = Draft {
            pull,
            neutral: NeutralPlane {
                origin: o,
                normal: nn,
            },
            angle: Angle::radians(a),
        };
        let Ok(out) = draft_faces(&op, &[f.key], d, tol()) else {
            continue;
        };
        ok += 1;
        let r = model(&out.body);
        let q = r.faces.iter().find(|x| x.key == f.key).unwrap();
        worst_a = worst_a.max((q.n.dot(pull.get()) - a.sin()).abs());
        let t = f.n.cross(nn.get());
        let t = t * (1. / t.norm());
        for k in [-1., 1.] {
            worst_p = worst_p.max(((o + t * k) - q.o).dot(q.n).abs());
        }
        if let Ok(o2) = draft_faces(&out.body, &[f.key], d, tol()) {
            for (x, y) in out.body.vertex_points().zip(o2.body.vertex_points()) {
                worst_t = worst_t.max((x.1 - y.1).norm());
            }
        } else {
            println!("twice refused {a}")
        }
    }
    println!("ANGLE ok {ok} worst angle {worst_a:e} pivot {worst_p:e} twice {worst_t:e}");
}
/// One face's loop crossing itself, which no verdict of the door reads.
#[test]
fn self_crossing_loop() {
    let g = &mut Rng(11);
    let blk = || bx((0., 4.), (0., 3.), (0., 2.));
    // a V groove 0.05 deep in the x = 4 wall, open at the top, from z = 1 up.
    let groove = rest(less(
        blk(),
        slab(&[&[(3.95, 1.5), (4.1, 0.9), (4.1, 2.1)]], (1., 3.)),
    ));
    for a in [1., 1.4, 1.5, 2., 2.8, 3.] {
        let w = [at(&groove, [1., 0., 0.], [4., 0., 0.])];
        probe(
            &format!("V groove {a}"),
            &groove,
            &w,
            lvl(0., a * DEG),
            g,
            true,
        );
        if let Ok(o) = draft_faces(&groove, &w, lvl(0., a * DEG), tol()) {
            println!(
                "    vol {:?} validate {:?}",
                topo::mass_properties(&o.body, tol(), topo::test_support::pinned_resolution(tol()))
                    .map(|v| v.enclosure.volume),
                topo::validate_geometric(&o.body, tol()).is_ok()
            );
            println!(
                "    all four walls: {}",
                probe("", &groove, &sides(&groove)[..], lvl(0., a * DEG), g, false).0
            );
        }
    }
    // the mirror: a triangular rib flush with the top, the wall leaning out past its tip.
    let rib = rest(plus(
        blk(),
        slab(
            &[&[(3.9, 1.), (4., 1.), (4.05, 1.5), (4., 2.), (3.9, 2.)]],
            (1., 2.),
        ),
    ));
    for a in [-1., -2., -3.] {
        probe(
            &format!("rib {a}"),
            &rib,
            &[at(&rib, [1., 0., 0.], [4., 0., 0.])],
            lvl(0., a * DEG),
            g,
            true,
        );
    }
    // the same groove with every wall at positive angle from the top
    let g3 = rest(less(
        blk(),
        slab(&[&[(3.95, 1.5), (4.1, 0.9), (4.1, 2.1)]], (-1., 1.)),
    ));
    probe(
        "groove at the foot, wall leaning in below",
        &g3,
        &[at(&g3, [1., 0., 0.], [4., 0., 0.])],
        lvl(2., -2. * DEG),
        g,
        true,
    );
}
#[test]
fn self_crossing_loop_two() {
    let g = &mut Rng(11);
    let blk = || bx((0., 4.), (0., 3.), (0., 2.));
    let dia = |x: f64| {
        [
            (x, 1.5),
            (3.5, 1.5 + x - 3.5),
            (7. - x, 1.5),
            (3.5, 1.5 - (x - 3.5)),
        ]
    };
    let post = rest(plus(blk(), slab(&[&dia(4.05)], (1., 3.))));
    let bay = rest(less(blk(), slab(&[&dia(4.05)], (1., 3.))));
    for (n, op) in [
        ("post whose corner stands out of the wall", &post),
        ("bay with a narrow mouth in the wall", &bay),
    ] {
        let w = [at(op, [1., 0., 0.], [4., 0., 0.])];
        for a in [-1., -2., -2.5, -3.5] {
            probe(&format!("{n} {a}"), op, &w, lvl(0., a * DEG), g, true);
            if let Ok(o) = draft_faces(op, &w, lvl(0., a * DEG), tol()) {
                println!(
                    "    vol {:?} valid {:?}",
                    topo::mass_properties(
                        &o.body,
                        tol(),
                        topo::test_support::pinned_resolution(tol())
                    )
                    .map(|v| v.enclosure.volume),
                    topo::validate_geometric(&o.body, tol()).is_ok()
                );
            }
        }
        // the true volume at -2 deg, by layers
        let k = (2. * DEG).tan();
        let n = 200000;
        let mut v = 0.0;
        let post = n == 200000 && op.faces().count() == post.faces().count();
        for i in 0..n {
            let z = (i as f64 + 0.5) / n as f64 * 3.0;
            let x = 4. + k * z;
            let tip = if z > 1. { (4.05 - x).max(0.) } else { 0. };
            let mut a = if z < 2. { x * 3. } else { 0. };
            if post_is(op) {
                if z < 2. {
                    a += tip * tip
                } else {
                    a += 2. * 0.55 * 0.55
                }
            } else if z > 1. && z < 2. {
                a -= 2. * 0.55 * 0.55 - tip * tip
            }
            v += a * 3.0 / n as f64;
        }
        println!("    layered volume at -2: {v}");
    }
}
fn post_is(op: &D) -> bool {
    op.vertex_points().any(|(_, p)| p.z > 2.5)
}
#[test]
fn neutral_normal_either_way() {
    let mut g = Rng(5);
    let (mut n, mut bad) = (0, 0);
    for _ in 0..1500 {
        let s = star(&mut g, (0., 1.), (1., 2.));
        let op = rest(side(&s, (-1., 1.)));
        let m = model(&op);
        let f = m.faces[g.n(m.faces.len())].clone();
        let o = m.at[&f.loops[0][0]]
            .mid(m.at[&f.loops[0][1]])
            .mid(m.at[&f.loops[0][2]]);
        let (p, q) = (
            Vec3::new(g.r(-1., 1.), g.r(-1., 1.), g.r(-1., 1.)),
            Vec3::new(g.r(-1., 1.), g.r(-1., 1.), g.r(-1., 1.)),
        );
        let a = f.n.dot(unit(p).get()).asin() + g.r(-0.3, 0.3);
        if a.abs() > 1.5 {
            continue;
        }
        let r = |q: V, p: V, a: f64| {
            draft_faces(&op, &[f.key], dr(p, o, q, a), tol())
                .map(|o| o.body.vertex_points().map(|x| x.1).collect::<Vec<_>>())
                .map_err(|e| tag(&e))
        };
        let x = r(q, p, a);
        n += 1;
        for y in [r(-q, p, a), r(q, -p, -a)] {
            let same = match (&x, &y) {
                (Ok(a), Ok(b)) => a.iter().zip(b).all(|(a, b)| (*a - *b).norm() < 1e-9),
                (Err(a), Err(b)) => a == b,
                _ => false,
            };
            if !same {
                bad += 1;
            }
        }
    }
    println!("EITHER {n} differ {bad}");
}

/// The shell row's pose, and what the census reads of the wrong body.
#[test]
fn shell_row() {
    let g = &mut Rng(2);
    let dia = [(4.05, 1.5), (3.5, 2.05), (2.95, 1.5), (3.5, 0.95)];
    let post = rest(plus(
        bx((0., 4.), (0., 3.), (0., 2.)),
        slab(&[&dia], (1., 3.)),
    ));
    for a in [0., -0.8, -1.0, -1.1] {
        let op = if a == 0. {
            rest({
                let b: &Body<f64> = &post;
                b.clone()
            })
        } else {
            draft_faces(
                &post,
                &[at(&post, [1., 0., 0.], [4., 0., 0.])],
                lvl(0., a * DEG),
                tol(),
            )
            .unwrap()
            .body
        };
        for t in [0.02, 0.03, 0.04, 0.05, 0.06, 0.075, 0.08, 0.1] {
            match topo::shell(&op, t, tol()) {
                Ok(s) => {
                    let m = model(&s.body);
                    println!(
                        "SHELL a={a} t={t}: Ok pierced={:?} winding={:?} tier3={} census={:.160}",
                        m.pierced(),
                        m.bad(g, 6000),
                        topo::validate_geometric(&s.body, tol()).is_ok(),
                        format!(
                            "{:?}",
                            topo::validate_pseudomanifold(&s.body, &Default::default(), tol())
                        )
                    )
                }
                Err(e) => println!("SHELL a={a} t={t}: {:.100}", format!("{e:?}")),
            }
        }
    }
}
/// A convex edge that turns concave about a parting line, on neutral planes ever less level.
#[test]
fn parting_line() {
    let g = &mut Rng(4);
    // the upper half of the x wall leans in by 2 degrees already.
    let k = (2. * DEG).tan();
    let op = rest(side(
        &[(0., 0.), (4., 0.), (4., 1.), (4. - k, 2.), (0., 2.)],
        (0., 3.),
    ));
    let low = at(&op, [1., 0., 0.], [4., 0., 0.]);
    for tilt in [0., 1e-9, 1e-7, 1e-6, 1e-5, 1e-3, 0.02, 0.1] {
        for a in [1., 3., -3.] {
            probe(
                &format!("PART about y tilt {tilt} a {a}"),
                &op,
                &[low],
                dr(
                    Vec3::unit_z(),
                    Point3::new(4., 1.5, 1.),
                    Vec3::new(0., tilt, 1.),
                    a * DEG,
                ),
                g,
                true,
            );
            probe(
                &format!("PART end pivot tilt {tilt} a {a}"),
                &op,
                &[low],
                dr(
                    Vec3::unit_z(),
                    Point3::new(4., 0., 1.),
                    Vec3::new(0., tilt, 1.),
                    a * DEG,
                ),
                g,
                true,
            );
        }
    }
    // thin tips and tiny edges
    for w in [1e-3, 1e-5, 1e-6, 1e-7, 3e-8] {
        let c = rest(slab(
            &[&[(0., 0.), (4., 0.), (4., 3.), (w, 3.), (0., 3. - w)]],
            (0., 2.),
        ));
        probe(
            &format!("TINY corner cut {w}"),
            &c,
            &[at(&c, [1., 0., 0.], [4., 0., 0.])],
            lvl(1., 2. * DEG),
            g,
            true,
        );
        probe(
            &format!("TINY corner cut {w} all"),
            &c,
            &sides(&c),
            lvl(1., 1e-3 * DEG),
            g,
            true,
        );
    }
    // a wall drafted to within an angle of its neighbour's plane
    for d in [1e-2, 1e-4, 1e-6, 1e-7, 1e-8, 1e-10, 0.] {
        probe(
            &format!("FLUSH by {d}"),
            &op,
            &[low],
            dr(
                Vec3::unit_z(),
                Point3::new(4., 0., 1.),
                Vec3::unit_z(),
                2. * DEG + d,
            ),
            g,
            true,
        );
        // parallel to another solid's wall, a gap of 0.1
        let two = rest(graft(
            &{
                let b: &Body<f64> = &op;
                b.clone()
            },
            &side(
                &[(4.1, 0.), (6., 0.), (6., 2.), (4.1 - 2. * k, 2.)],
                (0.5, 2.5),
            ),
        ));
        probe(
            &format!("PARALLEL solid by {d}"),
            &two,
            &[at(&two, [1., 0., 0.], [4., 0., 0.])],
            dr(
                Vec3::unit_z(),
                Point3::new(4., 0., 1.),
                Vec3::unit_z(),
                2. * DEG + d,
            ),
            g,
            true,
        );
    }
}
/// A slot whose floor is drafted out through the far side of a round part.
#[test]
fn slotted_disc() {
    let g = &mut Rng(7);
    for (w, d, a) in [
        (0.3, 0.6, -20.),
        (0.3, 0.6, -45.),
        (0.3, 0.6, -60.),
        (0.05, 0.9, -10.),
        (0.05, 0.9, -45.),
        (0.3, 0.6, 20.),
    ] {
        for z0 in [0., 0.05, 1.] {
            let y = (1f64 - w * w).sqrt();
            // from (w, y) down to the floor at y = -d, up to (-w, y), and the long way round.
            let th = 2.0 * (std::f64::consts::PI - w.asin());
            let _ = th;
            let half = 4;
            let mut l = vec![
                (Point2::new(w, y), 0.),
                (Point2::new(w, -d), 0.),
                (Point2::new(-w, -d), 0.),
            ];
            let mut l: Vec<_> = l.drain(..).collect();
            let _ = half;
            let tot = 2.0 * std::f64::consts::PI - 2.0 * w.asin(); // ccw from (-w,y) round the bottom to (w,y)
            let b2 = (tot / 8.0).tan();
            let mid = Point2::new(0., -1.);
            l.push((Point2::new(-w, y), b2));
            l.push((mid, b2));
            // the loop above runs cw at the slot and ccw at the arc: (w,y)->(w,-d)->(-w,-d)->(-w,y)->arc
            let op = rest(prism(l, (0., 1.)));
            let f = at(&op, [0., 1., 0.], [0., -d, 0.5]);
            let r = draft_faces(&op, &[f], lvl(z0, a * DEG), tol());
            let t = match r {
                Err(e) => tag(&e),
                Ok(o) => format!(
                    "Ok wind {:?} census {:?}",
                    meshed(&o.body).map(|m| m.bad(g, 3000)),
                    topo::validate_pseudomanifold(&o.body, &Default::default(), tol())
                ),
            };
            println!("DISC w {w} d {d} a {a} z0 {z0}: {t}");
        }
    }
}
