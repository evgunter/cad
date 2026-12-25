use super::arc_seats::{SEATS, bars};
use super::*;
use topo::{BooleanOp::*, SweepStrategy::Realized};
fn r(x0: f64, x1: f64, y0: f64, y1: f64) -> Loop {
    vec![(x0, y0, 0.0), (x1, y0, 0.0), (x1, y1, 0.0), (x0, y1, 0.0)]
}
fn lp(o: arc_seats::Outline) -> Vec<Loop> {
    vec![o.to_vec()]
}
/// A tool of three solids, two contacts recorded and the third unread.
#[test]
fn three_part_tool() {
    // Rests on bar a's far end (x = 10) and bar b's (y = 9).
    let ell: Loop = vec![
        (10.0, -1.0, 0.0),
        (11.0, -1.0, 0.0),
        (11.0, 10.0, 0.0),
        (-1.0, 10.0, 0.0),
        (-1.0, 9.0, 0.0),
        (10.0, 9.0, 0.0),
    ];
    let (_, a, b) = SEATS[1];
    let parts = || {
        [
            prism(&lp(a), 0.0, 1.0),
            prism(&lp(b), 1.0, 1.0),
            prism(&[ell.clone()], 0.0, 2.0),
        ]
    };
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
        [1, 0, 2],
    ] {
        let p = parts();
        let tool = many(order.iter().map(|&i| p[i].clone()).collect()).unwrap();
        println!(
            "HAND tool {order:?} records={}",
            tool.records().rows().len()
        );
        for (what, z0, h) in [
            ("cavity", -0.5, 3.0),
            ("through", 0.5, 1.0),
            ("outside", -0.5, 1.0),
        ] {
            let t = fin(prism(&[r(-3.0, 13.0, -3.0, 12.0)], z0, h));
            println!(
                "HAND three {order:?} {what} :: {}",
                say(&boolean_op_with(Subtract, &t, &tool, Realized, tol()))
            );
        }
        // the same members as an n-ary union
        let m: Vec<AtRestBody<f64>> = order.iter().map(|&i| fin(p[i].clone())).collect();
        let v: Vec<NaryMember<'_, f64>> =
            m.iter().map(|b| NaryMember { body: b, rank: 0 }).collect();
        nary(&format!("nary-union {order:?}"), NaryOp::Union, &v);
    }
}
fn nary(what: &str, op: NaryOp, v: &[NaryMember<'_, f64>]) {
    let run = nary_boolean(op, v, Realized, tol());
    match run.result() {
        Some(b) => println!("HAND {what} :: {}", judge(&b.body)),
        None => {
            let s = format!("{:?}", run.end);
            println!("HAND {what} :: ERR {}", &s[..s.len().min(300)]);
        }
    }
}
/// The n-ary doors over a member that holds the two bars.
#[test]
fn nary_doors() {
    for (n, a, b) in SEATS {
        let two = bars::<f64>(a, b).body;
        let u = fin(prism(&[super::hand::u()], 0.5, 1.0));
        let far = fin(prism(&[r(20.0, 21.0, 0.0, 1.0)], 0.0, 1.0));
        let blk = fin(prism(&[r(-3.0, 13.0, -3.0, 12.0)], -0.5, 3.0));
        for (w, m) in [
            ("two,far,u", [&two, &far, &u]),
            ("u,far,two", [&u, &far, &two]),
            ("far,two,u", [&far, &two, &u]),
        ] {
            let v: Vec<_> = m.iter().map(|b| NaryMember { body: *b, rank: 0 }).collect();
            nary(&format!("nary {n} {w}"), NaryOp::Union, &v);
        }
        let v: Vec<_> = [&blk, &far, &two]
            .iter()
            .map(|b| NaryMember { body: *b, rank: 0 })
            .collect();
        nary(&format!("nary-sub {n}"), NaryOp::Subtract, &v);
        // the bars as two tools of one subtract, and as two members of a union
        let (pa, pb) = (fin(prism(&lp(a), 0.0, 1.0)), fin(prism(&lp(b), 1.0, 1.0)));
        let v: Vec<_> = [&blk, &pa, &pb]
            .iter()
            .map(|b| NaryMember { body: *b, rank: 0 })
            .collect();
        nary(&format!("nary-sub-apart {n}"), NaryOp::Subtract, &v);
        let v: Vec<_> = [&pa, &u, &pb]
            .iter()
            .map(|b| NaryMember { body: *b, rank: 0 })
            .collect();
        nary(&format!("nary-union-apart {n}"), NaryOp::Union, &v);
        // the recourse: unite the two first, then the op
        for (w, x, y) in [("a∪b", &pa, &pb), ("b∪a", &pb, &pa)] {
            let one = union(x, y, tol());
            println!("HAND recourse {n} {w} :: {}", say(&one));
            if let Ok(BooleanResult::Body(one)) = one {
                println!(
                    "HAND recourse {n} {w} then u :: {}",
                    say(&union(&one.body, &u, tol()))
                );
                println!(
                    "HAND recourse {n} {w} then cut :: {}",
                    say(&boolean_op_with(Subtract, &blk, &one.body, Realized, tol()))
                );
            }
        }
        println!("HAND recourse-seq {n} blk-a-b :: {}", {
            match boolean_op_with(Subtract, &blk, &pa, Realized, tol()) {
                Ok(BooleanResult::Body(x)) => {
                    say(&boolean_op_with(Subtract, &x.body, &pb, Realized, tol()))
                }
                e => say(&e),
            }
        });
    }
}
pub fn u() -> Loop {
    vec![
        (4.5, -0.5, 0.0),
        (5.5, -0.5, 0.0),
        (5.5, 5.5, 0.0),
        (-0.5, 5.5, 0.0),
        (-0.5, 4.5, 0.0),
        (4.5, 4.5, 0.0),
    ]
}
/// The operand is a result, moved, or stands turned; its seat is partly
/// covered, or taken away.
#[test]
fn routes() {
    let u = fin(prism(&[u()], 0.5, 1.0));
    for (n, a, b) in SEATS {
        let two = bars::<f64>(a, b).body;
        let knob = fin(prism(&[r(9.0, 9.5, -1.0, 2.0)], 0.25, 0.5));
        if let Ok(BooleanResult::Body(k)) = union(&two, &knob, tol()) {
            println!("HAND result {n} :: {}", say(&union(&k.body, &u, tol())));
            println!("HAND result-rev {n} :: {}", say(&union(&u, &k.body, tol())));
        }
        // a post through part of the seat, that joins the two itself
        for (w, l, z0, h) in [
            ("post part", r(0.3, 0.6, 0.3, 0.6), 0.5, 1.0),
            ("post covering", r(-1.0, 2.0, -1.0, 2.0), 0.5, 1.0),
            ("post half", r(-1.0, 0.5, -1.0, 2.0), 0.5, 1.0),
            ("slab flush under", r(-1.0, 2.0, -1.0, 2.0), 0.5, 0.5),
            ("slab flush over", r(-1.0, 2.0, -1.0, 2.0), 1.0, 0.5),
            ("flush beside", r(0.2, 0.9, 1.0, 2.0), 0.5, 0.5),
            ("flush collar", r(-0.5, 1.5, 0.5, 2.0), 0.25, 0.75),
        ] {
            let p = fin(prism(&[l], z0, h));
            println!("HAND {w} {n} A :: {}", say(&union(&two, &p, tol())));
            println!("HAND {w} {n} B :: {}", say(&union(&p, &two, tol())));
            println!(
                "HAND {w} {n} minus :: {}",
                say(&boolean_op_with(Subtract, &two, &p, Realized, tol()))
            );
            println!(
                "HAND {w} {n} cut by :: {}",
                say(&boolean_op_with(Subtract, &p, &two, Realized, tol()))
            );
            println!(
                "HAND {w} {n} meet :: {}",
                say(&boolean_op_with(Intersect, &two, &p, Realized, tol()))
            );
        }
        // turned: the seat on a tilted plane, at three angles
        for (k, ang) in [0.3, 1.1, 2.0].into_iter().enumerate() {
            let iso = geom_core::test_support::rigid(
                &geom_core::Affine3::rotation_about_axis(
                    geom_core::Point3::new(0.3, -0.7, 0.2),
                    geom_core::Vec3::new(1.0, 2.0, 0.5),
                    ang,
                ),
                tol(),
            );
            let mv = |b: &Body<f64>| fin(transform_rigid(b, &iso).unwrap());
            let mut both = arc_seats::prism::<f64>(a, 0.0, 1.0);
            graft_disjoint_all_keyed(&mut both, &arc_seats::prism(b, 1.0, 1.0)).unwrap();
            let both = transform_rigid(&both, &iso).unwrap();
            let both = finish_assembled(Assembled::of_solids(both), tol())
                .unwrap()
                .body;
            let blk = mv(&prism(&[r(-3.0, 13.0, -3.0, 12.0)], -0.5, 3.0));
            println!(
                "HAND turned{k} {n} u :: {}",
                say(&union(&both, &mv(&u), tol()))
            );
            println!(
                "HAND turned{k} {n} cavity :: {}",
                say(&boolean_op_with(Subtract, &blk, &both, Realized, tol()))
            );
        }
        // a gap or a sink at the seat, about the band
        let e = geom_core::Band::linear(tol()).unwrap();
        let _ = e;
        for d in [
            -1e-6, -3e-9, -1e-10, -1e-12, 1e-12, 1e-10, 9e-10, 1.1e-9, 3e-9, 1e-8, 1e-6, 3e-6,
        ] {
            match many(vec![prism(&lp(a), 0.0, 1.0), prism(&lp(b), 1.0 + d, 1.0)]) {
                Err(x) => println!("HAND gap {d:e} {n} :: {x}"),
                Ok(t) => {
                    let blk = fin(prism(&[r(-3.0, 13.0, -3.0, 12.0)], -0.5, 3.0));
                    println!("HAND gap {d:e} {n} u :: {}", say(&union(&t, &u, tol())));
                    println!(
                        "HAND gap {d:e} {n} cavity :: {}",
                        say(&boolean_op_with(Subtract, &blk, &t, Realized, tol()))
                    );
                }
            }
        }
    }
}
/// An island lying on its cavity's floor, bridged; and what many pieces cost.
#[test]
fn cost() {
    let plate = prism(&[r(0.0, 41.0, 0.0, 41.0)], 0.0, 1.0);
    for n in [0usize, 10, 20, 40] {
        let mut v = vec![plate.clone()];
        for k in 0..n {
            let (i, j) = (k % 8, k / 8);
            v.push(prism(
                &[r(
                    1.0 + 5.0 * i as f64,
                    3.0 + 5.0 * i as f64,
                    1.0 + 5.0 * j as f64,
                    3.0 + 5.0 * j as f64,
                )],
                2.0,
                1.0,
            ));
        }
        let body = many(v).unwrap();
        let lid = fin(prism(&[r(-1.0, 42.0, -1.0, 42.0)], 2.5, 1.0));
        let t = std::time::Instant::now();
        let x = union(&body, &lid, tol());
        println!(
            "TIME pins {n}: {:?} {}",
            t.elapsed(),
            &say(&x)[..20.min(say(&x).len())]
        );
    }
}
/// Three solids, the two planar rests recorded and the arc one not.
#[test]
fn partly_recorded_tool() {
    let ell: Loop = vec![
        (10.0, -1.0, 0.0),
        (11.0, -1.0, 0.0),
        (11.0, 10.0, 0.0),
        (-1.0, 10.0, 0.0),
        (-1.0, 9.0, 0.0),
        (10.0, 9.0, 0.0),
    ];
    // clear of the bars' lines: wider and taller than the bars, so the seats are strictly inside its walls
    let (_, a, b) = SEATS[1];
    let parts = [
        prism(&lp(a), 0.0, 1.0),
        prism(&lp(b), 1.0, 1.0),
        prism(&[ell], -0.25, 2.5),
    ];
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
        [1, 0, 2],
    ] {
        let bare = many(order.iter().map(|&i| parts[i].clone()).collect()).unwrap();
        let groups: std::collections::BTreeMap<SolidKey, u32> =
            bare.solids().map(|(s, _)| s).zip(0..).collect();
        let rec = record_at_rest(
            &bare,
            &ContactRecords::default(),
            |r| {
                validate_pseudomanifold(&bare, r, tol())
                    .err()
                    .unwrap_or_default()
            },
            &|s| groups.get(&s).copied(),
        );
        println!(
            "HAND partly {order:?}: bare {} recorded {} findings {}",
            bare.records().rows().len(),
            rec.records.rows().len(),
            rec.findings.len()
        );
        let tool = match finish(
            Built::of(bare.clone().into_body()).recording(rec.records),
            tol(),
        ) {
            Ok(t) => t,
            Err(e) => {
                println!("HAND partly {order:?}: tool refused {e}");
                continue;
            }
        };
        for (what, z0, h) in [
            ("cavity", -0.5, 3.0),
            ("through", 0.5, 1.0),
            ("outside", -0.5, 1.0),
        ] {
            let t = fin(prism(&[r(-3.0, 13.0, -3.0, 12.0)], z0, h));
            println!(
                "HAND partly {order:?} {what} :: {}",
                say(&boolean_op_with(Subtract, &t, &tool, Realized, tol()))
            );
        }
        let post = fin(prism(&[r(12.0, 13.0, 0.0, 1.0)], 0.0, 1.0));
        println!(
            "HAND partly {order:?} union-far :: {}",
            say(&union(&tool, &post, tol()))
        );
        let bridge = fin(prism(&[r(9.0, 10.5, 0.25, 0.75)], 0.5, 0.25));
        println!(
            "HAND partly {order:?} bridge a-L :: {}",
            say(&union(&tool, &bridge, tol()))
        );
    }
}
/// The unread pair of the change's own row: does its recourse work?
#[test]
fn unread_recourse() {
    let plate = fin(prism(&[r(0.0, 4.0, 0.0, 4.0)], 0.0, 1.0));
    for d in [5e-9, 2e-9, 5e-8, 1e-3] {
        let boss = fin(prism(
            &[vec![(4.5 - d, 1.5, 1.0), (4.5 - d, 2.5, 1.0)]],
            1.0,
            1.0,
        ));
        println!(
            "HAND unread {d:e} unite :: {}",
            say(&union(&plate, &boss, tol()))
        );
        println!(
            "HAND unread {d:e} unite rev :: {}",
            say(&union(&boss, &plate, tol()))
        );
    }
}

fn kind_at<T: geom_core::Decide + geom_core::Bounds + AtRestPolicy>(i: usize) -> String {
    let (_, a, b) = SEATS[i];
    let two = bars::<T>(a, b).body;
    let f = |b: Body<T>| finish(Built::of(b), tol()).unwrap();
    const BLOCK: arc_seats::Outline = &[
        (-3.0, -3.0, 0.0),
        (13.0, -3.0, 0.0),
        (13.0, 12.0, 0.0),
        (-3.0, 12.0, 0.0),
    ];
    const U: arc_seats::Outline = &[
        (4.5, -0.5, 0.0),
        (5.5, -0.5, 0.0),
        (5.5, 5.5, 0.0),
        (-0.5, 5.5, 0.0),
        (-0.5, 4.5, 0.0),
        (4.5, 4.5, 0.0),
    ];
    const KNOB: arc_seats::Outline = &[
        (9.0, -1.0, 0.0),
        (9.5, -1.0, 0.0),
        (9.5, 2.0, 0.0),
        (9.0, 2.0, 0.0),
    ];
    let k = |r: Result<BooleanResult<T>, BooleanError>| match r {
        Err(e) => format!("{:?}", e.kind()),
        Ok(BooleanResult::Body(b)) => format!("ok {}", (*b.body).solids().count()),
        Ok(BooleanResult::Empty) => "empty".into(),
    };
    [
        k(boolean_op_with(
            Subtract,
            &f(arc_seats::prism(BLOCK, -0.5, 3.0)),
            &two,
            Realized,
            tol(),
        )),
        k(boolean_op_with(
            Subtract,
            &f(arc_seats::prism(BLOCK, 0.5, 1.0)),
            &two,
            Realized,
            tol(),
        )),
        k(boolean_op_with(
            Subtract,
            &f(arc_seats::prism(BLOCK, -0.5, 1.0)),
            &two,
            Realized,
            tol(),
        )),
        k(boolean_op_with(
            Union,
            &two,
            &f(arc_seats::prism(U, 0.5, 1.0)),
            Realized,
            tol(),
        )),
        k(boolean_op_with(
            Union,
            &f(arc_seats::prism(U, 0.5, 1.0)),
            &two,
            Realized,
            tol(),
        )),
        k(boolean_op_with(
            Union,
            &two,
            &f(arc_seats::prism(KNOB, 0.25, 0.5)),
            Realized,
            tol(),
        )),
    ]
    .join(", ")
}
#[test]
fn scalars() {
    use geom_core::{Dual, Dual64, Sym, interval::Interval};
    for i in 0..3 {
        println!("HAND scalar f64 {i} :: {}", kind_at::<f64>(i));
        println!("HAND scalar Interval {i} :: {}", kind_at::<Interval>(i));
        println!("HAND scalar Dual64 {i} :: {}", kind_at::<Dual64>(i));
        println!(
            "HAND scalar DualInterval {i} :: {}",
            kind_at::<Dual<Interval>>(i)
        );
        println!("HAND scalar Sym {i} :: {}", kind_at::<Sym<f64>>(i));
    }
}

/// The bridge's top lies in the seat's plane, so it merges with the lower
/// bar's top beside the seat, and holds the upper bar from below.
#[test]
fn flush_bridge() {
    for (n, a, b) in SEATS {
        let two = bars::<f64>(a, b).body;
        for (w, z0, h) in [("low", 0.5, 0.5), ("high", 1.0, 0.5)] {
            let p = fin(prism(&[u()], z0, h));
            println!("HAND flush {w} {n} A :: {}", say(&union(&two, &p, tol())));
            println!("HAND flush {w} {n} B :: {}", say(&union(&p, &two, tol())));
            let t = fin(prism(&[r(-3.0, 13.0, -3.0, 12.0)], -0.5, 3.0));
            if let Ok(BooleanResult::Body(x)) = boolean_op_with(Subtract, &t, &p, Realized, tol()) {
                println!(
                    "HAND flush {w} {n} pocket :: {}",
                    say(&boolean_op_with(Subtract, &x.body, &two, Realized, tol()))
                );
            }
            let slab = fin(prism(&[r(-3.0, 13.0, -3.0, 12.0)], z0, h));
            println!(
                "HAND flush {w} {n} slab-minus :: {}",
                say(&boolean_op_with(Subtract, &slab, &two, Realized, tol()))
            );
        }
    }
}
/// A tunnel of the target, its apex line in the plane of the bars' seat and
/// under the upper bar, beside the seat: the cut parts the upper bar's
/// bottom along the line, and the two pieces are still told apart.
#[test]
fn parted_seat() {
    let turn = geom_core::test_support::rigid(
        &geom_core::Affine3::rotation_about_axis(
            geom_core::Point3::new(0.0, 0.0, 0.0),
            geom_core::Vec3::new(1.0, 1.0, 1.0),
            std::f64::consts::TAU / 3.0,
        ),
        tol(),
    );
    for (n, a, b) in SEATS {
        let two = bars::<f64>(a, b).body;
        for ys in [vec![3.0], vec![3.0, 6.0]] {
            for (x0, x1) in [(-4.0, 14.0), (-2.0, 2.0)] {
                for (z0, h) in [(-0.5, 3.0), (0.2, 1.4)] {
                    let mut t = fin(prism(&[r(-3.0, 13.0, -3.0, 12.0)], z0, h));
                    for &y in &ys {
                        let tri = prism(
                            &[vec![
                                (y - 0.4, 0.3, 0.0),
                                (y + 0.4, 0.3, 0.0),
                                (y, 1.0, 0.0),
                            ]],
                            x0,
                            x1 - x0,
                        );
                        let tunnel = fin(transform_rigid(&tri, &turn).unwrap());
                        t = match boolean_op_with(Subtract, &t, &tunnel, Realized, tol()).unwrap() {
                            BooleanResult::Body(b) => b.body,
                            BooleanResult::Empty => panic!(),
                        };
                    }
                    println!(
                        "HAND parted {n} {ys:?} {x0} {z0} :: {}",
                        say(&boolean_op_with(Subtract, &t, &two, Realized, tol()))
                    );
                }
            }
        }
    }
}

/// As [`parted_seat`], the tunnel turned half about, or over the lower bar.
#[test]
fn parted_seat_turned() {
    let v = |x, y, z| geom_core::Vec3::new(x, y, z);
    let o = geom_core::Point3::new(0.0, 0.0, 0.0);
    let turn = |axis: geom_core::Vec3<f64>, t: f64| {
        geom_core::test_support::rigid(&geom_core::Affine3::rotation_about_axis(o, axis, t), tol())
    };
    let cyc = turn(v(1.0, 1.0, 1.0), std::f64::consts::TAU / 3.0);
    let half = turn(v(0.0, 0.0, 1.0), std::f64::consts::PI);
    let quarter = turn(v(0.0, 0.0, 1.0), std::f64::consts::FRAC_PI_2);
    let back = turn(v(0.0, 0.0, 1.0), -std::f64::consts::FRAC_PI_2);
    let tri = |at: f64, up: bool, x0: f64, x1: f64| {
        let c = if up {
            vec![(at - 0.4, 0.3, 0.0), (at + 0.4, 0.3, 0.0), (at, 1.0, 0.0)]
        } else {
            vec![(at - 0.4, 1.7, 0.0), (at, 1.0, 0.0), (at + 0.4, 1.7, 0.0)]
        };
        transform_rigid(&prism(&[c], x0, x1 - x0), &cyc).unwrap()
    };
    let (_, a, b) = SEATS[1];
    let two = bars::<f64>(a, b).body;
    let id = |b: Body<f64>| b;
    let _ = id;
    let cases: Vec<(&str, Body<f64>)> = vec![
        (
            "half",
            transform_rigid(&tri(-3.0, true, -14.0, 4.0), &half).unwrap(),
        ),
        (
            "half short",
            transform_rigid(&tri(-3.0, true, -2.0, 2.0), &half).unwrap(),
        ),
        (
            "over a, quarter",
            transform_rigid(&tri(-5.0, false, -4.0, 14.0), &quarter).unwrap(),
        ),
        (
            "over a, back",
            transform_rigid(&tri(5.0, false, -14.0, 4.0), &back).unwrap(),
        ),
        (
            "over a, back short",
            transform_rigid(&tri(5.0, false, -2.0, 2.0), &back).unwrap(),
        ),
        (
            "over a, quarter short",
            transform_rigid(&tri(-5.0, false, -2.0, 2.0), &quarter).unwrap(),
        ),
    ];
    for (w, tun) in cases {
        let tun = fin(tun);
        for (z0, h) in [(-0.5, 3.0), (0.2, 1.4)] {
            let t = fin(prism(&[r(-3.0, 13.0, -3.0, 12.0)], z0, h));
            let BooleanResult::Body(t) =
                boolean_op_with(Subtract, &t, &tun, Realized, tol()).unwrap()
            else {
                panic!()
            };
            println!(
                "HAND parted2 {w} {z0} :: {}",
                say(&boolean_op_with(Subtract, &t.body, &two, Realized, tol()))
            );
            // and with a shelf flush with the seat's plane beside the tunnel
            for (y, shelf) in [
                r(-1.0, 4.0, 1.0, 12.5),
                r(1.0, 6.0, -2.0, 2.0),
                r(3.0, 12.0, -1.0, 2.0),
            ]
            .into_iter()
            .enumerate()
            {
                for (sz, sh) in [(1.0, 0.3), (0.7, 0.3)] {
                    let s = fin(prism(&[shelf.clone()], sz, sh));
                    let r2 = match boolean_op_with(Subtract, &t.body, &s, Realized, tol()) {
                        Ok(BooleanResult::Body(q)) => {
                            say(&boolean_op_with(Subtract, &q.body, &two, Realized, tol()))
                        }
                        _ => "ERR TargetRefused".into(),
                    };
                    println!("HAND parted2 {w} {z0} shelf{y} {sz} :: {r2}");
                }
            }
        }
    }
}
