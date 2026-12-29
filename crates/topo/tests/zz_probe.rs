#![allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    dead_code
)]
use geom_core::Tol;
use topo::test_support::prism_z;
use topo::{
    Assembled, AtRestBody, Body, BooleanOp, BooleanResult, Built, ContactRecords, SweepStrategy,
    ValidationError,
};
fn tol() -> Tol {
    Tol::witness()
}
type R = Vec<(f64, f64)>;
fn prism(ring: &[(f64, f64)], (z0, z1): (f64, f64)) -> Result<AtRestBody<f64>, String> {
    topo::finish(Built::of(prism_z::<f64>(ring, z0, z1, tol()).body), tol())
        .map_err(|e| format!("{e:?}").chars().take(300).collect())
}
fn op(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Result<AtRestBody<f64>, String> {
    match topo::boolean_op_with(op, a, b, SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(out)) => Ok(out.body),
        Ok(BooleanResult::Empty) => Err("empty".into()),
        Err(why) => Err(format!("{op:?}: {why}").chars().take(300).collect()),
    }
}
fn found(body: &Body<f64>, rec: &ContactRecords) -> Vec<ValidationError> {
    topo::validate_pseudomanifold(body, rec, tol())
        .err()
        .unwrap_or_default()
}
fn recorded(body: &Body<f64>, base: &ContactRecords, own_only: bool) -> ContactRecords {
    let mut r = base.clone();
    r.extend(
        ContactRecords::from_iter(found(body, base).iter().filter_map(|e| {
            let [x, y] = topo::census_contact_row(e)?.cells;
            if own_only && topo::census_finding_solids(body, e).is_some_and(|(a, b)| a != b) {
                return None;
            }
            Some(topo::Cited::new(
                topo::Contact::new(body, x, y).unwrap(),
                topo::Cites::decided(0),
            ))
        }))
        .rows()
        .iter()
        .cloned(),
    );
    r
}
fn say(what: &str, f: &[ValidationError]) {
    let mut m = std::collections::BTreeMap::new();
    for e in f {
        let s = format!("{e:?}");
        let k: String = match e {
            ValidationError::UnrecordedContact { .. } => "UnrecordedContact".into(),
            _ => s.chars().take(260).collect(),
        };
        *m.entry(k).or_insert(0) += 1;
    }
    println!("{what}: {m:#?}");
}
fn pair(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>) {
    let mut asm = Assembled::<f64>::new();
    asm.graft_finished(a, None, tol()).unwrap();
    asm.graft_finished(b, None, tol()).unwrap();
    match topo::finish_assembled(asm, tol()) {
        Ok(s) => {
            say(&format!("{what} finish_assembled"), &s.findings);
        }
        Err(e) => println!(
            "{what} assemble refused {:?}",
            format!("{e:?}").chars().take(400).collect::<String>()
        ),
    }
}
fn bodies(what: &str, a: &R, za: (f64, f64), b: &R, zb: (f64, f64)) {
    let mut both = prism_z::<f64>(a, za.0, za.1, tol()).body;
    topo::graft_disjoint_all_keyed(&mut both, &prism_z::<f64>(b, zb.0, zb.1, tol()).body).unwrap();
    let none = ContactRecords::default();
    say(&format!("{what} bare"), &found(&both, &none));
    let own = recorded(&both, &none, true);
    println!("own rows {}", own.rows().len());
    say(&format!("{what} own recorded"), &found(&both, &own));
    let all = recorded(&both, &none, false);
    println!("all rows {}", all.rows().len());
    say(&format!("{what} all recorded"), &found(&both, &all));
    match topo::finish(Built::of(both).recording(all), tol()) {
        Ok(_) => println!("{what} gate ok"),
        Err(e) => println!(
            "{what} gate: {}",
            format!("{e:?}").chars().take(500).collect::<String>()
        ),
    }
}
#[test]
fn trace_old() {
    let o = (0.0, 0.0);
    let bow: R = vec![(-3.0, 0.0), (3.0, 0.0), (3.0, 1.0), o, (-3.0, 1.0)];
    let turned: R = bow.iter().map(|&(x, y)| (y, -x)).collect();
    bodies("slivers", &bow, (0.0, 1.0), &turned, (0.0, 1.0));
    bodies("slivers off z", &bow, (0.0, 1.0), &turned, (0.2, 0.8));
    let slab: R = vec![
        (-3.0, 0.0),
        (3.0, 0.0),
        (3.0, 3.0),
        (0.5, 3.0),
        o,
        (-0.5, 3.0),
        (-3.0, 3.0),
    ];
    let wedge: R = vec![o, (-0.3, -1.0), (0.3, -1.0)];
    bodies("slab and wedge", &slab, (0.0, 1.0), &wedge, (0.2, 0.8));
    // by operations (probe)
    let rect = |x0: f64, x1: f64, y0: f64, y1: f64| vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    let full = prism(&rect(-3.0, 3.0, 0.0, 3.0), (0.0, 1.0)).unwrap();
    let v = prism(&vec![o, (0.6, 3.6), (-0.6, 3.6)], (-1.0, 2.0)).unwrap();
    let cut = op(BooleanOp::Subtract, &full, &v);
    match &cut {
        Ok(c) => println!(
            "cut: {} rows, {} solids",
            c.records().rows().len(),
            c.solids().count()
        ),
        Err(e) => println!("cut {e}"),
    }
    if let Ok(c) = &cut {
        let w = prism(&wedge, (0.2, 0.8)).unwrap();
        pair("cut slab and wedge", c, &w);
        let c2 = topo::finish(
            Built::of(prism_z::<f64>(&slab, 0.0, 1.0, tol()).body),
            tol(),
        );
        println!("bare slab finishes: {:?}", c2.is_ok());
    }
}

fn finish_alone(what: &str, ring: &R) {
    let b = prism_z::<f64>(ring, 0.0, 1.0, tol()).body;
    let none = ContactRecords::default();
    say(&format!("ALONE {what} bare"), &found(&b, &none));
    let own = recorded(&b, &none, true);
    match topo::finish(Built::of(b).recording(own), tol()) {
        Ok(_) => println!("ALONE {what} recorded: finishes"),
        Err(e) => println!(
            "ALONE {what} recorded: {}",
            format!("{e:?}").chars().take(300).collect::<String>()
        ),
    }
}
fn along(
    profile: &R,
    span: (f64, f64),
    map: &dyn Fn(f64, f64, f64) -> [f64; 3],
) -> Result<AtRestBody<f64>, String> {
    use topo::test_support::{FaceGeometry, describe_as_intersections, prism_ops};
    let mut b = Body::<f64>::new();
    prism_ops(
        &mut b,
        profile,
        span,
        |a, c, h| {
            let [x, y, z] = map(a, c, h);
            geom_core::Point3::new(x, y, z)
        },
        FaceGeometry::Certified,
        tol(),
    );
    describe_as_intersections(&mut b, tol());
    topo::finish(Built::of(b), tol()).map_err(|e| format!("{e:?}").chars().take(300).collect())
}
fn verdict(a: &AtRestBody<f64>, b: &AtRestBody<f64>, flip: bool) -> (String, usize) {
    let mut asm = Assembled::<f64>::new();
    let (x, y) = if flip { (b, a) } else { (a, b) };
    asm.graft_finished(x, None, tol()).unwrap();
    asm.graft_finished(y, None, tol()).unwrap();
    match topo::finish_assembled(asm, tol()) {
        Err(e) => (format!("refused {e:?}").chars().take(200).collect(), 0),
        Ok(s) if s.findings.is_empty() => ("clean".into(), s.body.records().rows().len()),
        Ok(s) => {
            let mut k: Vec<String> = s
                .findings
                .iter()
                .map(|f| {
                    format!("{f:?}")
                        .split([' ', '{', '('])
                        .next()
                        .unwrap()
                        .to_string()
                })
                .collect();
            k.sort();
            k.dedup();
            (k.join("+"), 0)
        }
    }
}
#[test]
fn confirm() {
    let o = (0.0, 0.0);
    let bow: R = vec![(-3.0, 0.0), (3.0, 0.0), (3.0, 1.0), o, (-3.0, 1.0)];
    let slab: R = vec![
        (-3.0, 0.0),
        (3.0, 0.0),
        (3.0, 3.0),
        (0.5, 3.0),
        o,
        (-0.5, 3.0),
        (-3.0, 3.0),
    ];
    finish_alone("bow", &bow);
    finish_alone("slab", &slab);
    // Sectors about the z axis by operations: a box less wedges whose tips
    // are on the axis, cut over part of the height so that it stays one solid,
    // and a wedge on the axis beside it, against the angles' own overlap.
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = |n: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % n
    };
    let ray = |d: f64, r: f64| {
        let t = d.to_radians();
        (r * t.cos(), r * t.sin())
    };
    let boxed: R = vec![(-3.0, -3.0), (3.0, -3.0), (3.0, 3.0), (-3.0, 3.0)];
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for i in 0..160 {
        let turn = if i % 2 == 0 {
            0.0
        } else {
            next(3600) as f64 / 10.0
        };
        // Two or three empty sectors on a 15 degree grid, one pair of bounds
        // often a half turn apart, so that a wall runs on through the axis.
        let n = 2 + next(2);
        let mut cuts: Vec<(f64, f64)> = Vec::new();
        let mut at = 0.0;
        for _ in 0..n {
            let solid = 15.0 * (1 + next(4)) as f64;
            let hole = 15.0 * (1 + next(11)) as f64;
            let solid = if i % 4 == 0 && cuts.len() == 1 {
                180.0
            } else {
                solid
            };
            if at + solid + hole > 345.0 {
                break;
            }
            cuts.push((at + solid, at + solid + hole));
            at += solid + hole;
        }
        if cuts.len() < 2 {
            *tally.entry("too few".into()).or_default() += 1;
            continue;
        }
        // The solid sectors stand under one cap, united with it one by one.
        let mut a = prism(&boxed, (0.6, 1.0)).unwrap();
        let mut why = None;
        let mut solids: Vec<(f64, f64)> = (1..cuts.len())
            .map(|k| (cuts[k - 1].1, cuts[k].0))
            .collect();
        solids.push((cuts[cuts.len() - 1].1, 360.0 + cuts[0].0));
        'build: for &(lo, hi) in &solids {
            // Under a half turn a piece, or the sector is its complement cut away.
            let steps = ((hi - lo) / 90.0).ceil() as usize;
            let mut ring: R = if hi - lo == 180.0 { vec![] } else { vec![o] };
            for k in 0..=steps {
                ring.push(ray(lo + turn + (hi - lo) * k as f64 / steps as f64, 2.0));
            }
            match prism(&ring, (0.0, 0.6)).and_then(|w| op(BooleanOp::Union, &a, &w)) {
                Ok(c) => a = c,
                Err(e) => {
                    why = Some(e);
                    break 'build;
                }
            }
        }
        if let Some(e) = why {
            println!("REFUSED {cuts:?}: {e}");
            *tally.entry("op refused".into()).or_default() += 1;
            continue;
        }
        let half = solids.iter().filter(|(lo, hi)| hi - lo == 180.0).count();
        *tally
            .entry(format!("with {half} half turns of solid"))
            .or_default() += 1;
        *tally
            .entry(format!(
                "built, solids {}, own rows {}",
                a.solids().count(),
                a.records().rows().len()
            ))
            .or_default() += 1;
        let empty = |d: f64| cuts.iter().any(|&(lo, hi)| d > lo && d < hi);
        for (inside, half) in [(true, 0.4), (true, 0.9), (false, 0.0)] {
            let c = cuts[next(cuts.len() as u64) as usize];
            let (lo, hi) = if inside {
                let (m, h) = ((c.0 + c.1) / 2.0, (c.1 - c.0) / 2.0 * half);
                (m - h, m + h)
            } else {
                let d = 7.0 + 15.0 * next(24) as f64;
                (d, d + 20.0)
            };
            let shares = (0..400)
                .any(|k| !empty((lo + (hi - lo) * (k as f64 + 0.5) / 400.0).rem_euclid(360.0)));
            let b = prism(
                &vec![o, ray(lo + turn, 2.0), ray(hi + turn, 2.0)],
                (0.1, 0.4),
            )
            .unwrap();
            for flip in [false, true] {
                let (v, rows) = verdict(&a, &b, flip);
                if v == "clean" && shares {
                    println!("PASSED AN OVERLAP {cuts:?} turn {turn} wedge {lo} {hi} rows {rows}");
                }
                if v != "clean" && !shares {
                    println!("LOST {cuts:?} turn {turn} wedge {lo} {hi}: {v}");
                }
                *tally.entry(format!("shares {shares}: {v}")).or_default() += 1;
            }
        }
    }
    println!("SECTORS {tally:#?}");
    // Across an edge: a block with a groove along z, whose floor line a
    // tunnel along x touches from below at one point, and a wedge in the groove.
    let block = prism(
        &vec![(-2.0, -3.0), (2.0, -3.0), (2.0, 1.0), (-2.0, 1.0)],
        (-2.0, 2.0),
    )
    .unwrap();
    let groove = prism(&vec![o, (1.5, 3.0), (-1.5, 3.0)], (-4.0, 4.0)).unwrap();
    for (what, tip) in [("tip at the line", 0.0), ("tip 0.1 short", -0.1)] {
        let tunnel = along(
            &vec![(tip, 0.0), (-1.0, 0.5), (-1.0, -0.5)],
            (-4.0, 4.0),
            &|y, z, x| [x, y, z],
        );
        let a = tunnel.and_then(|t| {
            op(BooleanOp::Subtract, &block, &groove).and_then(|b| op(BooleanOp::Subtract, &b, &t))
        });
        let b = prism(&vec![o, (0.2, 0.8), (-0.2, 0.8)], (-1.0, 1.0)).unwrap();
        match a {
            Err(e) => println!("ACROSS {what}: {e}"),
            Ok(a) => {
                println!(
                    "ACROSS {what}: {} solids {} rows",
                    a.solids().count(),
                    a.records().rows().len()
                );
                for flip in [false, true] {
                    let mut asm = Assembled::<f64>::new();
                    let (x, y) = if flip { (&b, &a) } else { (&a, &b) };
                    asm.graft_finished(x, None, tol()).unwrap();
                    asm.graft_finished(y, None, tol()).unwrap();
                    match topo::finish_assembled(asm, tol()) {
                        Ok(s) => say(
                            &format!(
                                "ACROSS {what} flip {flip} rows {}",
                                s.body.records().rows().len()
                            ),
                            &s.findings,
                        ),
                        Err(e) => println!(
                            "ACROSS {what} refused {}",
                            format!("{e:?}").chars().take(400).collect::<String>()
                        ),
                    }
                    println!(
                        "ACROSS {what} union {:?}",
                        op(BooleanOp::Union, x, y).map(|u| u.solids().count())
                    );
                }
            }
        }
    }
    if std::env::var("CI").is_ok() {
        panic!("printed");
    }
}
