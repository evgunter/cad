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
fn trace() {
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
    if std::env::var("CI").is_ok() {
        panic!("printed");
    }
}
