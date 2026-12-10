//! Review lane r1's probes of `sym/valuation` at 1179ef43f4. Not for merge.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::scalar::Posed;
use super::*;
use crate::dual::Dual;
use crate::interval::Interval;
use crate::predicate::Margin;
use crate::real::{plain_difference_dot, plain_harmonic_belly, plain_quartic_sign_algebra};
use crate::tolerance::Tol;

fn budget() -> SymBudget {
    SymBudget {
        max_terms: 4096,
        max_degree: 128,
    }
}
fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
fn p(id: u64, v: f64) -> Sym<f64> {
    Sym::param(ParamSymbol::new(id), v)
}
fn proven(m: Sym<f64>) -> bool {
    let before = session_counts().unwrap();
    let _ = crate::k_stats::decide("r1_probe", Margin::of(m), band());
    session_counts().unwrap().symbolic > before.symbolic
}
std::thread_local! {
    static LOG: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}
macro_rules! note {
    ($($t:tt)*) => {{
        let line = format!($($t)*);
        eprintln!("{line}");
        LOG.with(|l| l.borrow_mut().push(line));
    }};
}
fn dbg<T: core::fmt::Debug>(x: T) -> String {
    format!("{x:?}")
}

/// Claim 5: the constants and `chosen_point` at every scalar, bit for bit.
fn constants<T: Real + core::fmt::Debug>(what: &str) {
    type S<T> = Sym<T>;
    assert_eq!(dbg(S::<T>::tau().value()), dbg(T::tau()), "{what} tau");
    assert_eq!(dbg(S::<T>::zero().value()), dbg(T::zero()), "{what} zero");
    assert_eq!(dbg(S::<T>::one().value()), dbg(T::one()), "{what} one");
    assert_eq!(dbg(S::<T>::pi().value()), dbg(T::pi()), "{what} pi");
    assert_eq!(
        dbg(S::<T>::sin_of_a_twelfth().value()),
        dbg(T::sin_of_a_twelfth()),
        "{what} twelfth"
    );
    for x in [0.0, -0.0, 0.1, 1e300, 5e-324, -3.5] {
        assert_eq!(
            dbg(S::<T>::from_f64(x).value()),
            dbg(T::from_f64(x)),
            "{what} lit {x:e}"
        );
    }
    // Division and every unary at a handful of samples.
    for (a, b) in [(1.0, 3.0), (0.1, 0.7), (-2.5, 1e-9), (1.0, 0.0), (0.0, 0.0)] {
        let (sa, sb) = (S::<T>::from_f64(a), S::<T>::from_f64(b));
        let (ta, tb) = (T::from_f64(a), T::from_f64(b));
        assert_eq!(dbg((sa / sb).value()), dbg(ta / tb), "{what} {a}/{b}");
        assert_eq!(dbg(sa.sin().value()), dbg(ta.sin()), "{what} sin {a}");
        assert_eq!(dbg(sa.cos().value()), dbg(ta.cos()), "{what} cos {a}");
        assert_eq!(
            dbg(sa.sin_cos().0.value()),
            dbg(ta.sin_cos().0),
            "{what} sc0"
        );
        assert_eq!(
            dbg(sa.sin_cos().1.value()),
            dbg(ta.sin_cos().1),
            "{what} sc1"
        );
        assert_eq!(dbg(sa.powi(-3).value()), dbg(ta.powi(-3)), "{what} powi");
        assert_eq!(dbg(sa.atan2(sb).value()), dbg(ta.atan2(tb)), "{what} atan2");
        assert_eq!(
            dbg(sa.select_le_zero(sb, sa).value()),
            dbg(ta.select_le_zero(tb, ta)),
            "{what} select"
        );
        let (q, o, n) = ([sa, sb, sa], [sb, sb, sa], [sa, sa, sb]);
        let v = |x: [S<T>; 3]| x.map(S::value);
        assert_eq!(
            dbg(S::<T>::difference_dot(q, o, n).value()),
            dbg(T::difference_dot(v(q), v(o), v(n))),
            "{what} ddot"
        );
        let qs = S::<T>::quartic_sign_algebra(sa, sb, sa).map(S::value);
        assert_eq!(
            dbg(qs),
            dbg(T::quartic_sign_algebra(ta, tb, ta)),
            "{what} quartic"
        );
    }
}

#[test]
fn r1_constants_are_the_scalars_bits() {
    constants::<f64>("f64");
    constants::<Interval>("Interval");
    constants::<Dual<f64>>("Dual<f64>");
    constants::<Dual<Interval>>("Dual<Interval>");
    constants::<Sym<Interval>>("Sym<Interval>");
}

#[test]
fn r1_interval_tau_and_chosen_point_repr_bits() {
    let t = <Sym<Interval> as Real>::tau().value();
    assert_eq!(t.repr_bits(), <Interval as Real>::tau().repr_bits());
    let boxes = [
        (-1.0, 1.0),
        (0.1, 0.3),
        (-0.0, 0.0),
        (-5e-324, 5e-324),
        (1.0, f64::INFINITY),
        (2.0, 2.0),
        (-1e300, 1e300),
        (-3.0, -0.0),
    ];
    for (lo, hi) in boxes {
        let x = Interval::from_bounds(lo, hi);
        let s = Sym::opaque(x).chosen_point();
        assert_eq!(
            s.value().repr_bits(),
            x.chosen_point().repr_bits(),
            "chosen_point of [{lo:e}, {hi:e}]"
        );
        // Degraded decorations.
        let y = x.sqrt() * x.sqrt();
        let s = Sym::opaque(y).chosen_point();
        assert_eq!(s.value().repr_bits(), y.chosen_point().repr_bits());
    }
}

/// Claim 3: a reading's form is its plain child's.
#[test]
fn r1_a_reading_is_its_plain_formula_to_the_algebra() {
    let ((dd, belly, qd, qp, tw), counts) = with_session(budget(), || {
        let v = |b: u64| [p(b, 0.3), p(b + 1, 0.7), p(b + 2, 1.1)];
        let (q, o, n) = (v(1), v(4), v(7));
        let dd = proven(Sym::difference_dot(q, o, n) - plain_difference_dot(q, o, n));
        let curve = crate::StoredHarmonic {
            at: v(10),
            axis: v(13),
            u_ref: v(16),
            semi: (p(19, 0.5), p(20, 0.25)),
            phase: (p(21, 0.1), p(22, 0.2)),
        };
        let belly = proven(Sym::harmonic_belly(curve, o, n) - plain_harmonic_belly(curve, o, n));
        let [a, b] = Sym::quartic_sign_algebra(q[0], q[1], q[2]);
        let [pa, pb] = plain_quartic_sign_algebra(q[0], q[1], q[2]);
        let tw = proven(Sym::<f64>::sin_of_a_twelfth() - Sym::from_f64(0.5));
        (dd, belly, proven(a - pa), proven(b - pb), tw)
    });
    note!("R1 reading-forms: dd {dd} belly {belly} disc {qd} depth {qp} twelfth {tw} {counts:?}");
    assert!(dd && belly && qd && qp && tw);
}

/// Claim 3: registrations and readings.
#[test]
fn r1_registrations_and_readings() {
    // (a) a registration on the plain node reaches the reading over it.
    let (a, _) = with_session(budget(), || {
        let v = |b: u64| [p(b, 0.3), p(b + 1, 0.7), p(b + 2, 1.1)];
        let (q, o, n) = (v(1), v(4), v(7));
        let r = p(30, plain_difference_dot(q, o, n).value());
        let reg = plain_difference_dot(q, o, n).register_equal(r, Tol::witness());
        (reg, proven(Sym::difference_dot(q, o, n) - r))
    });
    // (b) a registration on the READING: does the plain formula see it?
    let (b, _) = with_session(budget(), || {
        let v = |b: u64| [p(b, 0.3), p(b + 1, 0.7), p(b + 2, 1.1)];
        let (q, o, n) = (v(1), v(4), v(7));
        let r = p(30, Sym::difference_dot(q, o, n).value());
        let reg = Sym::difference_dot(q, o, n).register_equal(r, Tol::witness());
        (
            reg,
            proven(Sym::difference_dot(q, o, n) - r),
            proven(plain_difference_dot(q, o, n) - r),
        )
    });
    note!("R1 registrations: on plain {a:?}; on reading {b:?}");
    assert!(a.1, "a registration on the plain node reaches the reading");
}

/// Claim 4: the quotient's form.
#[test]
fn r1_quotient_forms() {
    let (rows, _) = with_session(budget(), || {
        let (a, b) = (p(1, 0.3), p(2, 0.7));
        let lit = Sym::<f64>::from_f64;
        let tw = Sym::<f64>::sin_of_a_twelfth();
        [
            ("(a/b)*b - a", proven((a / b) * b - a)),
            (
                "1/10*10 - 1",
                proven(lit(1.0) / lit(10.0) * lit(10.0) - lit(1.0)),
            ),
            ("a/b - a*(1/b)", proven(a / b - a * (lit(1.0) / b))),
            ("a/b - a*b^-1", proven(a / b - a * b.powi(-1))),
            // rule H: the denominator settles (sin(tau/12) = 1/2).
            ("a/sin12 - 2a", proven(a / tw - lit(2.0) * a)),
            // the denominator settles to zero: no value, so nothing is proven.
            (
                "NOT (a/(tw-1/2))*(tw-1/2) - a",
                !proven((a / (tw - lit(0.5))) * (tw - lit(0.5)) - a),
            ),
            ("a/(b-b) - a/(b-b)", proven(a / (b - b) - a / (b - b))),
            ("0/(b-b)", proven(lit(0.0) / (b - b))),
            (
                "(a/(b-b))*b - (b/(b-b))*a",
                proven((a / (b - b)) * b - (b / (b - b)) * a),
            ),
        ]
    });
    note!("R1 quotient: {rows:?}");
    for (what, ok) in &rows[..6] {
        assert!(ok, "{what}");
    }
}

/// Claim 1: what the `pub(super)` doors let a sibling module write.
#[test]
fn r1_doors_a_sibling_can_misuse() {
    let (out, _) = with_session(budget(), || {
        let x = p(1, 0.3);
        // A reading of the twelfth over ANY node: number 1/2, form `x`.
        let a = Sym::of(SymOp::Reading, Posed::SinOfATwelfth as u64, [x]);
        let b = Sym::reading(Posed::SinOfATwelfth, x, &[]);
        // The lift at one scalar: any number on any node.
        let c = x.lifted(|_| 42.0);
        (
            a.value(),
            b.value(),
            a.node() == b.node(),
            c.value(),
            c.node() == x.node(),
            proven(a - x),
            revalue::revalue(a.node(), &|_| Some(0.3)),
        )
    });
    note!("R1 doors: {out:?}");
}

/// Claim 3: counts over a DAG that holds a reading.
#[test]
fn r1_walk_counts() {
    with_session(budget(), || {
        let v = |b: u64| [p(b, 0.3), p(b + 1, 0.7), p(b + 2, 1.1)];
        let (q, o, n) = (v(1), v(4), v(7));
        let plain = plain_difference_dot(q, o, n);
        let posed = Sym::difference_dot(q, o, n);
        SESSION.with(|s| {
            let s = s.borrow();
            let sess = s.as_ref().unwrap();
            let cp = sess.closure([plain.node()].into_iter()).len();
            let cr = sess.closure([posed.node()].into_iter()).len();
            let groups = sess
                .closure([posed.node()].into_iter())
                .keys()
                .filter(|id| sess.node_of(**id).is_some_and(|n| n.op == SymOp::Group))
                .count();
            note!("R1 closure: plain {cp}, reading {cr}, groups in it {groups}");
            assert_eq!(cr, cp + 1);
            assert_eq!(groups, 0);
        });
    });
}

/// Claim 6: which planted regressions the two guard rows see.
#[test]
fn r1_mutants_against_the_guard_rows() {
    let mutants = [
        (0, "none (head)"),
        (1, "a reading is its plain node, numbered plain"),
        (7, "the original defect: posed number on the plain node"),
        (2, "re-valuation reads a reading through its plain child"),
        (3, "a quotient numbered a*(1/b)"),
        (4, "harmonic_belly's o and n operands swapped in the group"),
        (5, "the quartic's two payloads swapped"),
        (8, "difference_dot's q and o operands swapped in the group"),
        (6, "a reading is opaque to the algebra"),
        (11, "a quotient's denominator is not settled under rule H"),
        (
            12,
            "a reading other than the twelfth is opaque to the algebra",
        ),
    ];
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut lines = Vec::new();
    for (m, what) in mutants {
        let run = |f: fn()| {
            super::scalar::r1_set_mutant(m);
            let red = std::panic::catch_unwind(f).is_err();
            super::scalar::r1_set_mutant(0);
            if red { "RED" } else { "green" }
        };
        let revalue = run(super::revalue::tests::a_posed_reading_re_values_to_its_own_bits);
        let point = run(super::point::tests::every_arm_of_the_op_table_reads_its_op_at_the_point);
        let forms = run(r1_a_reading_is_its_plain_formula_to_the_algebra);
        let quot = run(r1_quotient_forms);
        lines.push(format!(
            "R1 MUTANT {m:>2} ({what}): revalue-row {revalue}, point-row {point}, r1-forms {forms}, r1-quotient {quot}"
        ));
    }
    LOG.with(|l| l.borrow_mut().clear());
    for (what, f) in [
        ("constants", r1_constants_are_the_scalars_bits as fn()),
        ("interval bits", r1_interval_tau_and_chosen_point_repr_bits),
        (
            "reading forms",
            r1_a_reading_is_its_plain_formula_to_the_algebra,
        ),
        ("registrations", r1_registrations_and_readings),
        ("quotient", r1_quotient_forms),
        ("doors", r1_doors_a_sibling_can_misuse),
        ("walk counts", r1_walk_counts),
    ] {
        let out = match std::panic::catch_unwind(f) {
            Ok(()) => "green".to_owned(),
            Err(e) => format!(
                "RED: {}",
                e.downcast_ref::<String>()
                    .cloned()
                    .or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_owned()))
                    .unwrap_or_default()
            ),
        };
        lines.push(format!("R1 PROBE {what}: {out}"));
    }
    std::panic::set_hook(prev);
    lines.extend(LOG.with(|l| l.borrow().clone()));
    // Printed on a failing test only under nextest: fail on purpose, with the table.
    panic!("R1 MUTANT TABLE\n{}", lines.join("\n"));
}
