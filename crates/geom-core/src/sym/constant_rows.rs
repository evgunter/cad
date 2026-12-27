//! **A function atom is enclosed where it is a constant**, and nowhere
//! else ([`enclose_indet`](super::enclose_indet)): each function against its value
//! to 300 bits, the arguments that hold an edge of its domain, and what a
//! decision takes from one.

use std::sync::Arc;

use super::super::{ParamSymbol, Path, Rung, Sym, discharge_in, note_witness, with_session};
use super::*;
use crate::real::Real as _;
use crate::test_support::RawEnds as _;
use Side::{Above, Below};

/// Which side of the nearest `f64` a value lies on.
enum Side {
    Below,
    Above,
}

/// A function, its rational arguments, the `f64` nearest its value there, and
/// the side of it that the value is on. No value here is an `f64` itself.
type At = (SymOp, &'static [(i128, i128)], f64, Side);

const VALUES: &[At] = &[
    (SymOp::Sin, &[(1, 1)], 0.8414709848078965, Above),
    (SymOp::Sin, &[(-1, 1)], -0.8414709848078965, Below),
    (SymOp::Sin, &[(1, 3)], 0.32719469679615226, Below),
    (SymOp::Sin, &[(-7, 10)], -0.644217687237691, Below),
    (SymOp::Sin, &[(1, 1000)], 0.0009999998333333417, Below),
    (SymOp::Sin, &[(5, 1)], -0.9589242746631385, Below),
    (SymOp::Sin, &[(22, 7)], -0.0012644889303773533, Below),
    (SymOp::Sin, &[(-1000, 1)], -0.8268795405320025, Below),
    (SymOp::Cos, &[(1, 1)], 0.5403023058681398, Below),
    (SymOp::Cos, &[(-1, 1)], 0.5403023058681398, Below),
    (SymOp::Cos, &[(1, 3)], 0.9449569463147377, Below),
    (SymOp::Cos, &[(-7, 10)], 0.7648421872844884, Above),
    (SymOp::Cos, &[(1, 1000)], 0.9999995000000417, Below),
    (SymOp::Cos, &[(5, 1)], 0.28366218546322625, Above),
    (SymOp::Cos, &[(22, 7)], -0.999999200533553, Above),
    (SymOp::Cos, &[(-1000, 1)], 0.5623790762907029, Above),
    (SymOp::Tan, &[(1, 1)], 1.5574077246549023, Below),
    (SymOp::Tan, &[(-1, 1)], -1.5574077246549023, Above),
    (SymOp::Tan, &[(1, 3)], 0.34625354951057546, Above),
    (SymOp::Tan, &[(-7, 10)], -0.8422883804630794, Below),
    (SymOp::Tan, &[(1, 1000)], 0.0010000003333334668, Below),
    (SymOp::Tan, &[(5, 1)], -3.380515006246586, Above),
    (SymOp::Tan, &[(22, 7)], 0.0012644899412946342, Below),
    (SymOp::Tan, &[(-1000, 1)], -1.4703241557027185, Above),
    (SymOp::Atan, &[(1, 1)], 0.7853981633974483, Above),
    (SymOp::Atan, &[(-1, 1)], -0.7853981633974483, Below),
    (SymOp::Atan, &[(1, 3)], 0.3217505543966422, Above),
    (SymOp::Atan, &[(-7, 10)], -0.6107259643892086, Below),
    (SymOp::Atan, &[(1, 1000)], 0.0009999996666668666, Above),
    (SymOp::Atan, &[(5, 1)], 1.373400766945016, Below),
    (SymOp::Atan, &[(22, 7)], 1.2627435457711202, Below),
    (SymOp::Atan, &[(-1000, 1)], -1.5697963271282298, Above),
    (SymOp::Asin, &[(1, 3)], 0.3398369094541219, Above),
    (SymOp::Asin, &[(-7, 10)], -0.7753974966107531, Above),
    (SymOp::Asin, &[(1, 1000)], 0.0010000001666667416, Above),
    (SymOp::Asin, &[(999, 1000)], 1.526071239626163, Above),
    (SymOp::Acos, &[(1, 3)], 1.2309594173407747, Below),
    (SymOp::Acos, &[(-7, 10)], 2.34619382340565, Below),
    (SymOp::Acos, &[(1, 1000)], 1.56979632662823, Below),
    (SymOp::Acos, &[(999, 1000)], 0.044725087168733434, Below),
    (SymOp::Atan2, &[(1, 1), (1, 1)], 0.7853981633974483, Above),
    (SymOp::Atan2, &[(1, 1), (-1, 1)], 2.356194490192345, Above),
    (SymOp::Atan2, &[(-1, 1), (-1, 1)], -2.356194490192345, Below),
    (SymOp::Atan2, &[(-1, 1), (1, 1)], -0.7853981633974483, Below),
    (
        SymOp::Atan2,
        &[(1, 1000), (-3, 1)],
        3.1412593202688055,
        Above,
    ),
    (
        SymOp::Atan2,
        &[(-1, 1000), (-3, 1)],
        -3.1412593202688055,
        Below,
    ),
    (SymOp::Atan2, &[(2, 1), (1, 3)], 1.4056476493802699, Below),
];

const PARAM: u128 = 1;
const OPAQUE: u128 = 2;
/// `√2`, whose square is enclosed on both sides of two.
const ROOT_TWO: u128 = 3;
const TOP: u128 = 4;

fn rational(n: i128, d: i128) -> Poly {
    Poly::constant(Rat::new(n, d, 0).unwrap())
}

/// `scale·√2² + shift`, a real that its enclosure holds inside.
fn around(scale: (i128, i128), shift: i128) -> Poly {
    let square = Poly::term(vec![(ROOT_TWO, 2)], Rat::new(scale.0, scale.1, 0).unwrap());
    square.add(&rational(shift, 1)).unwrap()
}

/// The enclosure of `op` over `args`, beside a parameter in `[0.2, 0.3]`.
fn enclosed(op: SymOp, args: &[Poly]) -> Option<Interval> {
    let form = |p: &Poly| Arc::new(Form::poly(p.clone()));
    let atom = |op, args| AtomInfo {
        op,
        payload: 0,
        args,
    };
    let mut params = IndetMap::default();
    params.insert(PARAM, (0.2, 0.3));
    let mut atoms = IndetMap::default();
    let two = Some(form(&rational(2, 1)));
    atoms.insert(ROOT_TWO, atom(SymOp::Sqrt, [two, None, None]));
    let args = [args.first().map(form), args.get(1).map(form), None];
    atoms.insert(TOP, atom(op, args));
    let atoms = Atoms {
        records: &atoms,
        constants: &Constants::default(),
    };
    let read = || enclose_deep(&Poly::indet(TOP), &params, atoms, Places::Unknown, 0);
    let (fresh, kept) = (read(), read());
    let bits = |e: Option<Interval>| e.map(|e| (e.lo().to_bits(), e.hi().to_bits()));
    assert_eq!(
        bits(fresh),
        bits(kept),
        "{op:?}: the kept answer is the read one"
    );
    fresh
}

/// Red where an arm answers another function, or takes `atan2`'s arguments in
/// the other order.
#[test]
fn a_function_of_a_constant_is_enclosed_about_its_value() {
    for (op, args, nearest, side) in VALUES {
        let args: Vec<Poly> = args.iter().map(|&(n, d)| rational(n, d)).collect();
        let e = enclosed(*op, &args).unwrap_or_else(|| panic!("{op:?} at {nearest}: declined"));
        let holds = match side {
            Above => e.lo() <= *nearest && *nearest < e.hi(),
            Below => e.lo() < *nearest && *nearest <= e.hi(),
        };
        assert!(holds, "{op:?}: {nearest:e} in {e:?}");
        assert!(e.hi() - e.lo() < 1e-11, "{op:?} at {nearest:e}: {e:?}");
    }
}

/// **An argument whose enclosure holds an edge of the domain declines**, though
/// the function has a value at the real enclosed: `acos` and `asin` of the
/// constants `√2²/2` and `−√2²/2`, `tan` at `π/2`, `atan2` of a zero by a zero.
/// Red where no check of the certification stands on the way out.
#[test]
fn a_constant_at_an_edge_of_the_domain_declines() {
    let quarter_turn = Poly::term(vec![(INDET_PI, 1)], Rat::new(1, 2, 0).unwrap());
    let zero = around((1, 1), -2);
    for (op, args) in [
        (SymOp::Asin, vec![around((1, 2), 0)]),
        (SymOp::Asin, vec![around((-1, 2), 0)]),
        (SymOp::Acos, vec![around((1, 2), 0)]),
        (SymOp::Acos, vec![around((-1, 2), 0)]),
        (SymOp::Asin, vec![rational(2, 1)]),
        (SymOp::Acos, vec![rational(-2, 1)]),
        (SymOp::Tan, vec![quarter_turn]),
        (SymOp::Atan2, vec![zero.clone(), zero.clone()]),
        (SymOp::Atan2, vec![Poly::zero(), zero.clone()]),
    ] {
        let e = enclosed(op, &args);
        assert!(e.is_none(), "{op:?} of {args:?}: {e:?}");
    }
    // Across the cut the function has a value on either side, and the whole
    // turn holds both.
    let turn = enclosed(SymOp::Atan2, &[zero, rational(-1, 1)]).unwrap();
    assert!(turn.lo() < -PI && PI < turn.hi(), "{turn:?}");
}

/// **No function's sign comes off the box**: over the parameter each of them
/// has a value and a sign at every member, and none is enclosed, alone or under
/// a constant's own arithmetic. Red where the argument is enclosed over the box.
#[test]
fn a_function_of_a_parameter_is_not_enclosed() {
    use SymOp::{Acos, Asin, Atan, Atan2, Cos, Sin, Tan};
    let under_a_root = Poly::indet(PARAM).add(&Poly::indet(ROOT_TWO)).unwrap();
    for op in [Sin, Cos, Tan, Asin, Acos, Atan] {
        for arg in [
            Poly::indet(PARAM),
            under_a_root.clone(),
            Poly::indet(OPAQUE),
        ] {
            assert!(enclosed(op, &[arg.clone()]).is_none(), "{op:?} of {arg:?}");
        }
    }
    let one = rational(1, 1);
    for args in [[Poly::indet(PARAM), one.clone()], [one, Poly::indet(PARAM)]] {
        assert!(enclosed(Atan2, &args).is_none(), "{args:?}");
    }
    // The parameter itself is.
    assert!(enclosed(SymOp::Abs, &[Poly::indet(PARAM)]).is_some());
}

/// Whether the tier proves each margin zero, over a parameter in `[1, 1.1]`.
fn proved_zero(margins: impl Fn(Sym<Interval>) -> Vec<Sym<Interval>>) -> Vec<bool> {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session(budget, || {
        let symbol = ParamSymbol::new(test_utils::symbol_id("p"));
        let p = Sym::param_over(symbol, Interval::from_bounds(1.0, 1.1), 1.0, 1.1);
        let margins = margins(p);
        note_witness(crate::Witness::Exact);
        let zero = |m: &Sym<Interval>| discharge_in(m.node(), Path::Decision);
        margins
            .iter()
            .map(|m| matches!(zero(m), Some((Rung::Early, _))))
            .collect()
    })
    .0
}

/// **A decision on a constant takes its arm, and one on a parameter keeps its
/// question**, though `π − 2·atan p` is positive over the whole box as
/// `π − 2·atan 1` is.
#[test]
fn a_decision_on_a_functions_constant_takes_its_arm() {
    let read = proved_zero(|p| {
        let zero = Sym::zero();
        let past = |x: Sym<Interval>| Sym::pi() - Sym::from_f64(2.0) * x.atan();
        vec![past(Sym::one()).min(zero), past(p).min(zero)]
    });
    assert_eq!(read, [true, false]);
}

/// **A constant that is zero and is not seen to be stays undecided**:
/// `atan 2 + atan 3 = 3π/4`, whose enclosure holds zero inside. Neither arm of a
/// decision on it is taken.
#[test]
fn a_constant_zero_that_no_form_shows_takes_no_arm() {
    let read = proved_zero(|p| {
        let atan = |x: f64| Sym::<Interval>::from_f64(x).atan();
        let zero = atan(2.0) + atan(3.0) - Sym::from_f64(0.75) * Sym::pi();
        let other = p * p;
        let taken = zero.select_le_zero(p, other);
        vec![taken - p, taken - other, zero]
    });
    assert_eq!(read, [false; 3]);
}
