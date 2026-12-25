//! Review probe: a pair's verdict in a crowd against its verdict alone.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::common;
use common::meeting::{Pose, posed_box, posed_pyramid, poses};
use geom_core::{Point3, Tol};
use std::collections::BTreeMap;
use topo::{Body, ContactRecords, SolidKey, ValidationError, validate_pseudomanifold};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn of<T: Copy>(&mut self, v: &[T]) -> T {
        v[(self.next() >> 11) as usize % v.len()]
    }
}

fn graft(bodies: &[&Body<f64>]) -> (Body<f64>, Vec<SolidKey>) {
    let mut b = bodies[0].clone();
    for x in &bodies[1..] {
        topo::graft_disjoint(&mut b, x).unwrap();
    }
    let s = b.solids().map(|(s, _)| s).collect();
    (b, s)
}

fn errs(b: &Body<f64>, r: &ContactRecords) -> Vec<ValidationError> {
    validate_pseudomanifold(b, r, Tol::witness())
        .err()
        .unwrap_or_default()
}

fn records(body: &Body<f64>, es: &[ValidationError]) -> ContactRecords {
    ContactRecords::from_iter(es.iter().filter_map(|e| {
        let [x, y] = topo::census_contact_row(e)?.cells;
        Some(topo::Cited::new(
            topo::Contact::new(body, x, y).ok()?,
            topo::Cites::decided(0),
        ))
    }))
}

/// (interference, uncleared, escalated, unsupported, touches) of each pair.
type Row = [usize; 5];
fn table(b: &Body<f64>, s: &[SolidKey], es: &[ValidationError]) -> BTreeMap<(usize, usize), Row> {
    let ix = |k: SolidKey| s.iter().position(|x| *x == k).unwrap();
    let mut t = BTreeMap::new();
    for e in es {
        let mut add = |p: Option<(SolidKey, SolidKey)>, i: usize| {
            if let Some((x, y)) = p {
                let (x, y) = (ix(x), ix(y));
                t.entry((x.min(y), x.max(y))).or_insert([0; 5])[i] += 1;
            }
        };
        let i = topo::census_interference_solids(b, e);
        add(i, 0);
        if i.is_none() {
            add(topo::census_uncleared_solids(b, e), 1);
        }
        let p = topo::census_finding_solids(b, e);
        match e {
            ValidationError::CensusEscalated { .. } => {
                assert!(p.is_some(), "unplaced {e:?}");
                add(p, 2);
            }
            ValidationError::CensusUnsupported { .. } => add(p, 3),
            ValidationError::UnrecordedContact { .. } if i.is_none() => add(p, 4),
            _ => {}
        }
    }
    t
}

fn pts(b: &Body<f64>) -> Vec<Point3<f64>> {
    b.vertex_points().map(|(_, p)| p).collect()
}

/// A lower bound on nothing, an upper bound on the overlap depth of two
/// convex bodies: least over the normals and edge crosses.
fn depth(a: &[Point3<f64>], b: &[Point3<f64>]) -> f64 {
    let dirs = |v: &[Point3<f64>]| {
        let mut d = vec![];
        for i in 0..v.len() {
            for j in 0..i {
                d.push(v[i] - v[j]);
            }
        }
        d
    };
    let (da, db) = (dirs(a), dirs(b));
    let mut best = f64::INFINITY;
    for ds in [(&da, &da), (&db, &db), (&da, &db)] {
        for x in ds.0 {
            for y in ds.1 {
                let n = x.cross(*y);
                let l = n.dot(n).sqrt();
                if l < 1e-6 {
                    continue;
                }
                let r = |v: &[Point3<f64>]| {
                    v.iter()
                        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                            let s = (n.x * p.x + n.y * p.y + n.z * p.z) / l;
                            (lo.min(s), hi.max(s))
                        })
                };
                let ((al, ah), (bl, bh)) = (r(a), r(b));
                best = best.min((ah - bl).min(bh - al));
            }
        }
    }
    best
}

fn shape(r: &mut Rng, pose: &Pose, eps: f64) -> Body<f64> {
    let jit = [
        0.0, 0.0, 0.0, 0.5, -0.5, 3.0, -3.0, 5.0, -5.0, 30.0, -30.0, 1e4, -1e4,
    ];
    let mut j = |x: f64, r: &mut Rng| x + eps * r.of(&jit);
    let grid = [0.0, 0.5, 1.0];
    let o = [r.of(&grid), r.of(&grid), r.of(&grid)];
    let l = [0.5, 1.0];
    match r.next() >> 13 & 3 {
        0 => {
            let mut side = |i: usize, r: &mut Rng| {
                let lo = j(o[i], r);
                let hi = o[i] + r.of(&l);
                (lo, j(hi, r))
            };
            let b = [side(0, r), side(1, r), side(2, r)];
            posed_box("box", b, pose, Tol::witness()).into_body()
        }
        1 => {
            // stood on an edge or a corner
            let h = r.of(&l);
            let c = o.map(|x| x + 0.25);
            let c = [j(c[0], r), j(c[1], r), j(c[2], r)];
            let tilt = if r.next() >> 9 & 1 == 0 {
                Pose::turn("e", [0.0, 1.0, 0.0], std::f64::consts::FRAC_PI_4, c)
            } else {
                Pose::turn("c", [1.0, 0.3, -0.2], 0.7, c)
            };
            let p = Pose::rest().after(pose).after(&tilt);
            posed_box("tilted", [(0.0, h), (0.0, h), (0.0, h)], &p, Tol::witness()).into_body()
        }
        _ => {
            let h = r.of(&[0.5, 1.0]);
            let s = 1.0;
            let b = [
                [j(o[0], r), j(o[1], r), j(o[2], r)],
                [j(o[0] + s, r), j(o[1], r), j(o[2], r)],
                [j(o[0], r), j(o[1] + s, r), j(o[2], r)],
            ];
            let up = r.next() >> 9 & 1 == 0;
            let x = [r.of(&[0.0, 0.5]), r.of(&[0.0, 0.5])];
            let apex = [
                j(o[0] + x[0], r),
                j(o[1] + x[1], r),
                j(o[2] + if up { h } else { -h }, r),
            ];
            // the base must stay a plane: a triangle is.
            let base = if up {
                b.to_vec()
            } else {
                vec![b[0], b[2], b[1]]
            };
            posed_pyramid(&base, apex, pose, Tol::witness()).into_body()
        }
    }
}

#[test]
fn a_pairs_verdict_in_a_crowd_is_its_verdict_alone() {
    let eps = Tol::witness().eps();
    let n: u64 = std::env::var("PROBE_N")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(400);
    let seed: u64 = std::env::var("PROBE_SEED")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(1);
    let poses = poses();
    let mut stat = [0usize; 8];
    let mut bad = vec![];
    for k in 0..n {
        let mut r = Rng((seed * 1_000_003 + k + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let pose = &poses[(r.next() >> 11) as usize % poses.len()];
        let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            [
                shape(&mut r, pose, eps),
                shape(&mut r, pose, eps),
                shape(&mut r, pose, eps),
            ]
        }));
        let Ok(b) = made else {
            stat[0] += 1;
            continue;
        };
        stat[1] += 1;
        let (all, s) = graft(&[&b[0], &b[1], &b[2]]);
        let e0 = errs(&all, &ContactRecords::default());
        let rec = records(&all, &e0);
        let e1 = errs(&all, &rec);
        let crowd = [table(&all, &s, &e0), table(&all, &s, &e1)];
        for (x, y) in [(0, 1), (0, 2), (1, 2)] {
            let (two, t) = graft(&[&b[x], &b[y]]);
            let f0 = errs(&two, &ContactRecords::default());
            let f1 = errs(&two, &records(&two, &f0));
            for (pass, f) in [f0, f1].iter().enumerate() {
                let alone = table(&two, &t, f).get(&(0, 1)).copied().unwrap_or([0; 5]);
                let here = crowd[pass].get(&(x, y)).copied().unwrap_or([0; 5]);
                if alone[2] > 0 {
                    stat[2] += 1;
                }
                if alone[0] > 0 {
                    stat[3] += 1;
                }
                if alone[1] > 0 {
                    stat[4] += 1;
                }
                let others = crowd[pass]
                    .iter()
                    .any(|(p, c)| *p != (x, y) && c[2] + c[3] > 0);
                if others {
                    stat[5] += 1;
                }
                if alone != here {
                    stat[6] += 1;
                    if bad.len() < 12 {
                        bad.push(format!(
                            "k {k} pair {x}{y} pass {pass}: alone {alone:?} crowd {here:?}"
                        ));
                    }
                }
                let d = depth(&pts(&b[x]), &pts(&b[y]));
                if d > 100.0 * eps && here[0] + here[1] + here[2] + here[3] == 0 {
                    stat[7] += 1;
                    bad.push(format!(
                        "k {k} pair {x}{y} pass {pass}: SILENT at depth {d:e}: {here:?}"
                    ));
                }
            }
        }
    }
    println!(
        "unbuilt {} built {} | escalated {} interfering {} uncleared {} | beside another's escalation {} | differs {} silent {}",
        stat[0], stat[1], stat[2], stat[3], stat[4], stat[5], stat[6], stat[7]
    );
    for b in &bad {
        println!("{b}");
    }
    assert!(bad.is_empty(), "{} rows", bad.len());
}

/// What an escalation's sentence says beside a decided meeting of the
/// same two cells.
#[test]
fn zz_an_escalation_beside_a_decided_meeting_of_its_cells() {
    use topo::{CensusContact, EntityId};
    let eps = Tol::witness().eps();
    let mut said = BTreeMap::new();
    let mut see = |body: &Body<f64>, es: &[ValidationError]| {
        let id = |c: topo::Cell| match c {
            topo::Cell::Face(f) => EntityId::Face(f),
            topo::Cell::Edge(e) => EntityId::Edge(e),
            topo::Cell::Vertex(v) => EntityId::Vertex(v),
        };
        let met: Vec<(String, EntityId, EntityId)> = es
            .iter()
            .filter_map(|e| match e {
                ValidationError::UnrecordedContact {
                    contact: CensusContact::EdgeFacePierce { edge, face },
                    ..
                } => Some((e.to_string(), EntityId::Edge(*edge), EntityId::Face(*face))),
                _ => {
                    let [x, y] = topo::census_contact_row(e)?.cells;
                    Some((e.to_string(), id(x), id(y)))
                }
            })
            .collect();
        for e in es {
            if let ValidationError::CensusEscalated { a, b, .. } = e {
                for (m, x, y) in &met {
                    if (a, b) == (x, y) || (a, b) == (y, x) {
                        *said.entry(format!("{e}\n   BESIDE {m}")).or_insert(0) += 1;
                    }
                }
            }
        }
        let _ = body;
    };
    for k in [10.0, 300.0, 1000.0] {
        for pose in poses() {
            let b = common::meeting::sunk_on_an_edge(&pose, k * eps, Tol::witness());
            see(&b, &errs(&b, &ContactRecords::default()));
        }
    }
    let poses = poses();
    for k in 0..300u64 {
        let mut r = Rng((7_000_003 + k).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let pose = &poses[(r.next() >> 11) as usize % poses.len()];
        let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            [shape(&mut r, pose, eps), shape(&mut r, pose, eps)]
        }));
        let Ok(b) = made else { continue };
        let (two, _) = graft(&[&b[0], &b[1]]);
        see(&two, &errs(&two, &ContactRecords::default()));
    }
    for (s, n) in &said {
        println!("{n} x {s}");
    }
    println!("KINDS {}", said.len());
}

/// Runs this binary's rows under a mutant and prints what goes red.
fn zz_under(m: &str) {
    let exe = std::env::current_exe().unwrap();
    let out = std::process::Command::new(exe)
        .args([
            "census",
            "at_rest",
            "escalat",
            "interfer",
            "apart",
            "overlap",
            "wedge",
            "touch",
            "seam",
            "undecided",
            "crossing",
            "finding",
        ])
        .args(["--skip", "zz_"])
        .env("MUT", m)
        .env_remove("NEXTEST")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    for l in text.lines() {
        if l.ends_with("... FAILED") || l.starts_with("test result") {
            println!("MUT {m}: {l}");
        }
    }
    panic!("shown");
}
#[test]
fn zz_mut_none() {
    zz_under("none");
}
#[test]
fn zz_mut_main_reach() {
    zz_under("main_reach");
}
#[test]
fn zz_mut_same_solid_none() {
    zz_under("same_solid_none");
}
#[test]
fn zz_mut_cell_one() {
    zz_under("cell_one");
}
#[test]
fn zz_mut_unread_meets() {
    zz_under("unread_meets");
}
#[test]
fn zz_mut_between_none() {
    zz_under("between_none");
}
#[test]
fn zz_mut_place_cell() {
    zz_under("place_cell");
}
#[test]
fn zz_mut_place_none() {
    zz_under("place_none");
}
#[test]
fn zz_mut_esc_none() {
    zz_under("esc_none");
}
#[test]
fn zz_mut_no_retain() {
    zz_under("no_retain");
}
