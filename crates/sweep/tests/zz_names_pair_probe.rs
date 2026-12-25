//! Review probe: a pair's verdict in a crowd against its verdict alone.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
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

fn turn(b: &Body<f64>, axis: usize, n: i64, d: u64) -> Body<f64> {
    let a = [
        geom_core::UnitVec3::exact_x(),
        geom_core::UnitVec3::exact_y(),
        geom_core::UnitVec3::exact_z(),
    ][axis];
    let m = geom_core::RigidMotion::turned(
        Point3::new(0.0, 0.0, 0.0),
        a,
        geom_core::Turns::new(n, d).unwrap(),
    );
    topo::transform_rigid(b, &m).unwrap()
}

/// A rod, a tube, a frustum or a brick, turned and set on the grid with a
/// jitter.
fn shape(r: &mut Rng, _pose: &Pose, eps: f64) -> Body<f64> {
    let t = Tol::witness();
    let jit = [
        0.0, 0.0, 0.0, 0.5, -0.5, 3.0, -3.0, 5.0, -5.0, 30.0, -30.0, 1e4, -1e4,
    ];
    let at = |x: f64, y: f64| (geom_core::Point2::new(x, y), 0.0);
    let ring = |pts| sweep::test_support::revolved_about_y(pts, sweep::Revolution::Full, t);
    let b = match (r.next() >> 13) % 5 {
        0 => ring(vec![at(0.0, 0.0), at(0.5, 0.0), at(0.5, 1.0), at(0.0, 1.0)]),
        1 => ring(vec![
            at(0.25, 0.0),
            at(0.5, 0.0),
            at(0.5, 1.0),
            at(0.25, 1.0),
        ]),
        2 => ring(vec![
            at(0.0, 0.0),
            at(0.5, 0.0),
            at(0.25, 1.0),
            at(0.0, 1.0),
        ]),
        3 => sweep::test_support::brick::<f64>((-0.25, 0.25), (-0.25, 0.25), (-0.25, 0.25), t),
        _ => sweep::test_support::brick::<f64>((-0.5, 0.5), (0.0, 0.5), (-0.5, 0.5), t),
    };
    let b = match (r.next() >> 17) % 4 {
        0 | 1 => b,
        2 => turn(&b, (r.next() >> 9) as usize % 3, 1, 4),
        _ => turn(&turn(&b, 0, 1, 10), 1, 1, 16),
    };
    let grid = [-0.5, 0.0, 0.25, 0.5, 1.0];
    let mut c = || r.of(&grid) + eps * r.of(&jit);
    let by = geom_core::Vec3::new(c(), c(), c());
    topo::transform_rigid(&b, &geom_core::RigidMotion::translation(by).unwrap()).unwrap()
}

struct Pose;
fn poses() -> Vec<Pose> {
    vec![Pose]
}

#[test]
fn a_curved_pairs_verdict_in_a_crowd_is_its_verdict_alone() {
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
