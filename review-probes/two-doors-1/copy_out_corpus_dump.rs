//! Differential dump (review of PR 9104): every stored record of the
//! three bodies of `a_dual_body_copies_out_to_its_plain_build`, built at
//! four scalars, copied out, and finished, printed by `Debug` to the file
//! `REVIEW_DUMP` names. Run on two trees and compare the files.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fmt::Write as _;

use geom_core::{Dual64, DualInterval, Interval, Tol};
use topo::copy_out::copied_out;

use crate::a_dual_body_copies_out_to_its_plain_build::{boxed, filleted, unioned};

fn section<T>(out: &mut String, name: &str, body: &topo::Body<T>, tol: Tol)
where
    T: topo::AtRestPolicy + std::fmt::Debug,
    T::Value: topo::AtRestPolicy + std::fmt::Debug,
{
    writeln!(out, "=== {name}: build\n{body:#?}").unwrap();
    match copied_out(body, tol) {
        Ok(copy) => {
            writeln!(out, "=== {name}: copy\n{copy:#?}").unwrap();
            let finished = topo::finish(topo::Built::of(copy), tol).map(|_| ());
            writeln!(out, "=== {name}: finish {finished:?}").unwrap();
        }
        Err(e) => writeln!(out, "=== {name}: copy refused {e:?}").unwrap(),
    }
}

#[test]
fn dump_the_copy_out_corpus() {
    let Ok(path) = std::env::var("REVIEW_DUMP") else {
        return;
    };
    let tol = Tol::witness();
    let mut out = String::new();
    section(&mut out, "box f64", &boxed::<f64>(), tol);
    section(&mut out, "union f64", &unioned::<f64>(), tol);
    section(&mut out, "fillet f64", &filleted::<f64>(), tol);
    section(&mut out, "box Interval", &boxed::<Interval>(), tol);
    section(&mut out, "union Interval", &unioned::<Interval>(), tol);
    section(&mut out, "fillet Interval", &filleted::<Interval>(), tol);
    section(&mut out, "box Dual64", &boxed::<Dual64>(), tol);
    section(&mut out, "union Dual64", &unioned::<Dual64>(), tol);
    section(&mut out, "fillet Dual64", &filleted::<Dual64>(), tol);
    section(&mut out, "box DualInterval", &boxed::<DualInterval>(), tol);
    section(
        &mut out,
        "union DualInterval",
        &unioned::<DualInterval>(),
        tol,
    );
    section(
        &mut out,
        "fillet DualInterval",
        &filleted::<DualInterval>(),
        tol,
    );
    std::fs::write(path, out).unwrap();
}
