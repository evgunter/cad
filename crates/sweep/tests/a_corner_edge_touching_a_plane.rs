//! probe
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use sweep::test_support::{brick, finished, stacked_at};
use topo::{AtRestBody, BooleanError, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

fn square(radii: [f64; 3]) -> AtRestBody<f64> {
    let ring = |r: f64| {
        vec![profile::test_support::bulge_loop(vec![
            (Point2::new(r, 0.0), 0.0),
            (Point2::new(0.0, r), 0.0),
            (Point2::new(-r, 0.0), 0.0),
            (Point2::new(0.0, -r), 0.0),
        ])]
    };
    let sections: Vec<sweep::Section> = radii.into_iter().map(ring).collect();
    let loft = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    );
    finished("the loft", loft.expect("the loft").body.into_body(), tol())
}

fn say(r: Result<BooleanResult<f64>, BooleanError>) -> String {
    match r {
        Ok(BooleanResult::Body(b)) => {
            let m =
                topo::mass_properties(&b.body, tol(), topo::test_support::pinned_resolution(tol()));
            let v = m.map(|m| m.enclosure.volume);
            let census = b.body.validate_pseudomanifold(b.contacts(), tol());
            format!(
                "{:?} solids {} rows {:?} vol {v:?} census {census:?}",
                b.kind,
                b.body.solids().count(),
                b.contacts()
                    .rows()
                    .iter()
                    .map(|c| c.record.cells())
                    .collect::<Vec<_>>()
            )
        }
        Ok(_) => "empty".into(),
        Err(e) => format!("ERR {e:?}").chars().take(420).collect(),
    }
}

fn all(what: &str, x: &AtRestBody<f64>, y: &AtRestBody<f64>) {
    for (o, a, b) in [("xy", x, y), ("yx", y, x)] {
        println!("{what} {o} union: {}", say(topo::union(a, b, tol())));
        println!("{what} {o} less: {}", say(topo::subtract(a, b, tol())));
        println!("{what} {o} meet: {}", say(topo::intersect(a, b, tol())));
    }
}

#[test]
fn probe() {
    let block = |lo: [f64; 3], hi: [f64; 3]| -> AtRestBody<f64> {
        finished(
            "a brick",
            brick::<f64>((lo[0], hi[0]), (lo[1], hi[1]), (lo[2], hi[2]), tol()),
            tol(),
        )
    };
    let barrel = square([1.0, 1.4, 1.0]);
    all("convex", &barrel, &block([1.4, -1.0, 0.5], [2.4, 1.0, 1.5]));
    let host = match topo::subtract(&block([-3.0, -3.0, 0.25], [3.0, 3.0, 1.75]), &barrel, tol()) {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("no host {:?}", other.map(|_| ())),
    };
    all("reflex", &host, &block([1.4, -0.5, 0.5], [2.4, 0.5, 1.5]));
    all(
        "waist",
        &square([1.4, 1.0, 1.4]),
        &block([1.0, -1.0, 0.5], [2.4, 1.0, 1.5]),
    );
}
