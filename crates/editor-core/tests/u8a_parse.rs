//! LIB-U8a: the expression text door — grammar pins, child-order
//! (descend) pins, every-DimensionError-through-the-parser pins, and
//! the parse/format round-trip property against quantity's formatter.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

// Gated to the code it tests (TCOST-1). The claim is the expression TEXT
// door: the grammar, child order under `descend`, every `DimensionError`
// reachable through the parser, and a parse/format round trip against
// `quantity`'s formatter. It rests on the parser, on the expression algebra
// that owns `unparse`, `Dimension` and `literal_bits`, on the evaluator the
// dimension rows read their answers from, and on `quantity`, whose
// formatter is the other half of the round trip.
test_utils::gated_to![
    "crates/editor-core/src/parse.rs",
    "crates/editor-core/src/expr.rs",
    "crates/editor-core/src/eval/",
    "crates/quantity/src/",
];

use std::collections::BTreeMap;

use editor_core::{
    Dimension, DimensionError, Formula, ParseError, VarEnv, VarName, eval, eval_count,
    parse_formula, unparse,
};
use proptest::prelude::*;
use test_utils::fuzz;

fn no_params() -> BTreeMap<VarName, Dimension> {
    BTreeMap::new()
}

fn p(src: &str) -> Formula {
    parse_formula(src, &no_params()).expect(src)
}

fn perr(src: &str) -> ParseError {
    parse_formula(src, &no_params()).expect_err(src)
}

/// The `f64` bits of every number `e` holds, in pre-order: a written
/// quantity's value, and a rational constant's value.
fn bits(e: &Formula) -> Vec<u64> {
    let mut out = Vec::new();
    if let Some(v) = e.literal_value() {
        out.push(v.to_bits());
    } else if let Some(r) = e.as_ratio() {
        out.push(r.eval::<f64>().to_bits());
    }
    for i in 0..2 {
        if let Some(child) = e.child(i) {
            out.extend(bits(child));
        }
    }
    out
}

fn ev(e: &Formula) -> f64 {
    eval::<f64>(&Clone::clone(e), &VarEnv::default()).expect("finite eval")
}

#[test]
fn unit_suffixed_literals_land_in_canonical_units() {
    let e = p("25 mm");
    assert_eq!(e.dim(), Dimension::Length);
    assert_eq!(bits(&e), vec![(25.0 * quantity::MM).meters().to_bits()]);
    assert_eq!(p("2 deg").dim(), Dimension::Angle);
    assert_eq!(
        bits(&p("2 deg")),
        vec![(2.0 * quantity::DEG).radians().to_bits()]
    );
    // Every table symbol, juxtaposed form included.
    for (src, dim) in [
        ("1 mm", Dimension::Length),
        ("1 cm", Dimension::Length),
        ("1 m", Dimension::Length),
        ("1 in", Dimension::Length),
        ("1 deg", Dimension::Angle),
        ("1 rad", Dimension::Angle),
        ("1 pi rad", Dimension::Angle),
        ("25mm", Dimension::Length),
        ("2.5e1 mm", Dimension::Length),
    ] {
        assert_eq!(p(src).dim(), dim, "{src}");
    }
    // The two-word symbol is a LONGEST MATCH over adjacent
    // identifiers, so it reaches the half-turn row and not the
    // canonical one it ends in.
    assert_eq!(
        p("1 pi rad").display_unit().expect("the suffix is stored"),
        quantity::PI.def()
    );
    assert_eq!(
        bits(&p("1 pi rad")),
        vec![(1.0 * quantity::PI).radians().to_bits()]
    );
    // The heatsink migration's basis: the mm spellings are bit-equal
    // to the canonical-meter dyadics the tour hand-wrote.
    assert_eq!(bits(&p("250 mm")), vec![0.25f64.to_bits()]);
    assert_eq!(bits(&p("812.5 mm")), vec![0.8125f64.to_bits()]);
    assert_eq!(bits(&p("312.5 mm")), vec![0.3125f64.to_bits()]);
}

#[test]
fn bare_integers_are_counts_and_bare_reals_are_scalars() {
    let five = p("5");
    assert_eq!(five.dim(), Dimension::Count);
    assert_eq!(
        eval_count(&Clone::clone(&five), &VarEnv::<f64>::default()),
        Ok(5)
    );
    for src in ["5.0", "5.", "1e3", "2.5e-3", "0.5"] {
        assert_eq!(p(src).dim(), Dimension::Scalar, "{src}");
    }
    assert_eq!(ev(&p("1e3")).to_bits(), 1000.0f64.to_bits());
    // Count arithmetic stays Count; explicit promotion is `scalar`.
    assert_eq!(p("5 + 2").dim(), Dimension::Count);
    assert_eq!(p("5 * 2").dim(), Dimension::Count);
    assert_eq!(p("scalar(5)").dim(), Dimension::Scalar);
    assert_eq!(p("-5").dim(), Dimension::Count);
    assert!(matches!(
        perr("99999999999999999999"),
        ParseError::IntegerOverflow { pos: 0, .. }
    ));
}

#[test]
fn precedence_and_child_order_match_the_ast_descend_indices() {
    // 1.0 + 2.0 * 3.0 — Mul binds tighter and sits as child 1 of Add.
    let e = p("1.0 + 2.0 * 3.0");
    assert_eq!(ev(&e), 7.0);
    assert_eq!(
        bits(&e),
        vec![1.0f64.to_bits(), 2.0f64.to_bits(), 3.0f64.to_bits()]
    );
    assert_eq!(
        bits(e.descend(&[1]).expect("mul at child 1")),
        vec![2.0f64.to_bits(), 3.0f64.to_bits()]
    );
    assert_eq!(ev(&p("(1.0 + 2.0) * 3.0")), 9.0);
    // Left association: 1.0 - 2.0 - 3.0 = (1.0 - 2.0) - 3.0.
    let e = p("1.0 - 2.0 - 3.0");
    assert_eq!(ev(&e), -4.0);
    assert_eq!(
        bits(e.descend(&[0, 1]).expect("inner rhs")),
        vec![2.0f64.to_bits()]
    );
    // Argument order IS child order: atan2(y, x) puts y at index 0 —
    // persisted ExprPaths depend on this.
    let e = p("atan2(7.0, 9.0)");
    assert_eq!(bits(e.descend(&[0]).expect("y")), vec![7.0f64.to_bits()]);
    assert_eq!(bits(e.descend(&[1]).expect("x")), vec![9.0f64.to_bits()]);
    assert!(e.descend(&[2]).is_none());
    let e = p("1.0 / 2.0");
    assert_eq!(
        bits(e.descend(&[0]).expect("dividend")),
        vec![1.0f64.to_bits()]
    );
    // Division is not commutative and not right-associative here.
    assert_eq!(ev(&p("8.0 / 2.0 / 2.0")), 2.0);
    // Unary minus binds tighter than the binary operators.
    assert_eq!(ev(&p("-2.5")), -2.5);
    assert_eq!(ev(&p("--2.5")), 2.5);
    assert_eq!(ev(&p("3.0 - -2.0")), 5.0);
    assert_eq!(ev(&p("-2.0 * 3.0")), -6.0);
    let neg_len = p("-2.5 mm");
    assert_eq!(neg_len.dim(), Dimension::Length);
    assert_eq!(
        ev(&neg_len).to_bits(),
        (-(2.5 * quantity::MM).meters()).to_bits()
    );
}

#[test]
fn params_resolve_against_the_callers_table() {
    let mut params = no_params();
    params.insert(VarName::from_static("width"), Dimension::Length);
    params.insert(VarName::from_static("n"), Dimension::Count);
    params.insert(VarName::from_static("mm"), Dimension::Scalar);
    let e = parse_formula("width + 25 mm", &params).unwrap();
    assert_eq!(e.dim(), Dimension::Length);
    let mut refs = Vec::new();
    e.named_reads(&mut refs);
    assert_eq!(
        refs,
        vec![(
            VarName::from_static("width"),
            editor_core::VarKind::Length
        )]
    );
    assert_eq!(parse_formula("n", &params).unwrap().dim(), Dimension::Count);
    // A param may share a unit's name: position disambiguates (an
    // ident is a unit only DIRECTLY after a number).
    assert_eq!(
        parse_formula("mm + 1.0", &params).unwrap().dim(),
        Dimension::Scalar
    );
    assert!(matches!(
        parse_formula("q", &params),
        Err(ParseError::UnknownParam { pos: 0, name }) if name == "q"
    ));
    // `sin` not followed by `(` is an ident like any other.
    assert!(matches!(perr("sin"), ParseError::UnknownParam { .. }));
}

#[test]
fn calls_cover_the_whole_ast_vocabulary_and_nothing_more() {
    assert_eq!(p("sin(30 deg)").dim(), Dimension::Scalar);
    assert_eq!(p("cos(0.5 rad)").dim(), Dimension::Scalar);
    assert_eq!(p("tan(1 deg)").dim(), Dimension::Scalar);
    assert_eq!(p("atan2(1 mm, 2 mm)").dim(), Dimension::Angle);
    assert_eq!(p("atan2(1.0, 2.0)").dim(), Dimension::Angle);
    assert_eq!(p("min(1 mm, 2 cm)").dim(), Dimension::Length);
    assert_eq!(p("max(1.0, 2.0)").dim(), Dimension::Scalar);
    assert_eq!(p("min(1, 2)").dim(), Dimension::Count);
    assert_eq!(ev(&p("scalar(5) * 2.0")), 10.0);
    assert!(matches!(
        perr("pow(1.0, 2.0)"),
        ParseError::UnknownFunction { pos: 0, name } if name == "pow"
    ));
    assert!(matches!(
        perr("sin(1 rad, 2 rad)"),
        ParseError::WrongArity {
            name: "sin",
            expected: 1,
            found: 2,
            ..
        }
    ));
    assert!(matches!(
        perr("min(1.0)"),
        ParseError::WrongArity {
            name: "min",
            expected: 2,
            found: 1,
            ..
        }
    ));
}

#[test]
fn syntax_refusals_are_typed_and_positioned() {
    assert!(matches!(perr(""), ParseError::UnexpectedEnd { pos: 0, .. }));
    assert!(matches!(
        perr("(1.0"),
        ParseError::UnexpectedEnd { pos: 4, .. }
    ));
    assert!(matches!(
        perr("1.0)"),
        ParseError::TrailingInput { pos: 3, found } if found == ")"
    ));
    assert!(matches!(
        perr("1 2"),
        ParseError::TrailingInput { pos: 2, .. }
    ));
    assert!(matches!(
        perr(")"),
        ParseError::UnexpectedToken { pos: 0, .. }
    ));
    assert!(matches!(
        perr("1.0 + "),
        ParseError::UnexpectedEnd { pos: 6, .. }
    ));
    assert!(matches!(
        perr("1.0 @"),
        ParseError::UnexpectedChar { pos: 4, ch: '@' }
    ));
    assert!(matches!(
        perr("25 furlong"),
        ParseError::UnknownUnit { pos: 3, symbol } if symbol == "furlong"
    ));
    // Longest match refuses at the FIRST identifier and its offset —
    // the token the reader has to change — not at the two-word phrase
    // the table was also asked about.
    assert!(matches!(
        perr("25 furlong rad"),
        ParseError::UnknownUnit { pos: 3, symbol } if symbol == "furlong"
    ));
    // The fallback is real: `rad` matches alone, and the identifier
    // that follows is then simply out of the grammar.
    let trailing = perr("25 rad furlong");
    assert!(
        matches!(&trailing, ParseError::TrailingInput { pos: 7, found } if found == "furlong"),
        "actual: {trailing:?}"
    );
}

/// Every [`DimensionError`] variant the constructors can produce is
/// reachable through the text door and surfaces inside
/// [`ParseError::Dimension`] — the parser refuses exactly what the
/// constructors refuse, nothing less.
#[test]
fn every_dimension_error_reaches_through_the_parser() {
    let dim_err = |src: &str| match perr(src) {
        ParseError::Dimension { error, .. } => error,
        other => panic!("{src}: expected Dimension, got {other:?}"),
    };
    assert_eq!(
        dim_err("5 mm + 3 deg"),
        DimensionError::Mismatch {
            op: "add",
            left: Dimension::Length,
            right: Dimension::Angle,
        }
    );
    assert_eq!(
        dim_err("atan2(1 mm, 1 rad)"),
        DimensionError::Mismatch {
            op: "atan2",
            left: Dimension::Length,
            right: Dimension::Angle,
        }
    );
    assert_eq!(
        dim_err("25 mm * 4 mm"),
        DimensionError::MulNeedsScalar {
            left: Dimension::Length,
            right: Dimension::Length,
        }
    );
    assert_eq!(
        dim_err("25 mm / 4 mm"),
        DimensionError::DivNeedsScalarDivisor {
            left: Dimension::Length,
            right: Dimension::Length,
        }
    );
    assert_eq!(
        dim_err("sin(5 mm)"),
        DimensionError::TrigNeedsAngle {
            op: "sin",
            found: Dimension::Length,
        }
    );
    // A count of integer constants beside a continuous operand reads as
    // the scalar it equals (`2 * 5 mm`, `turn/4`, `(2 + 1) * 5 mm`); a
    // count reading a variable there is still refused.
    assert_eq!(p("2 * 5 mm").dim(), Dimension::Length);
    assert_eq!(p("turn/4").dim(), Dimension::Angle);
    assert_eq!(ev(&p("(2 + 1) * 5 mm")), 0.015);
    let count_param: BTreeMap<_, _> = [(VarName::from_static("n"), Dimension::Count)].into();
    assert_eq!(
        parse_formula("n * 5 mm", &count_param),
        Err(ParseError::Dimension {
            pos: 2,
            error: DimensionError::CountNeedsExplicitPromotion { op: "mul" },
        })
    );
    assert_eq!(
        dim_err("5 / 2"),
        DimensionError::CountNeedsExplicitPromotion { op: "div" }
    );
    assert_eq!(
        dim_err("atan2(1, 2)"),
        DimensionError::CountNeedsExplicitPromotion { op: "atan2" }
    );
    assert_eq!(
        dim_err("scalar(2.5)"),
        DimensionError::NotCount {
            found: Dimension::Scalar,
        }
    );
    assert_eq!(dim_err("1e999"), DimensionError::NonFiniteLiteral);
    assert_eq!(dim_err("1e400 mm"), DimensionError::NonFiniteLiteral);
    // DEVIATION (reported): `LiteralCountIsInteger` is STRUCTURALLY
    // unreachable through text — bare integers route to `Formula::count`
    // and a unit suffix always makes a continuous dimension, so no
    // source string can ask for a Count-dimension `Formula::literal`.
    // Pinned at the constructor door instead, so the variant's refusal
    // stays exercised from this suite.
    assert_eq!(
        Formula::literal(2.0, Dimension::Count).unwrap_err(),
        DimensionError::LiteralCountIsInteger
    );
}

/// THE round-trip pin (spec deliverable 3): for every finite value and
/// display unit, quantity's formatter renders text the parser reads
/// back to the exact bits — through the REAL text door, unary minus
/// and canonical-unit fallback included.
#[test]
fn fmt_parse_round_trip_is_bit_exact() {
    fn round_trip(value: f64, text: &str, want_dim: Dimension) {
        let e = p(text);
        assert_eq!(e.dim(), want_dim, "{text}");
        assert_eq!(ev(&e).to_bits(), value.to_bits(), "{text}");
    }
    // Deterministic spot rows, then the property below.
    for (value, unit) in [(0.25, quantity::MM), (0.0254, quantity::IN)] {
        round_trip(
            value,
            &quantity::fmt_length(value, unit).unwrap(),
            Dimension::Length,
        );
    }
    round_trip(
        1.5,
        &quantity::fmt_angle(1.5, quantity::DEG).unwrap(),
        Dimension::Angle,
    );
}

proptest! {
    #[test]
    fn fmt_parse_round_trip_property(
        value in proptest::num::f64::ANY.prop_filter("finite", |v| v.is_finite()),
        unit_idx in 0usize..6,
    ) {
        let (text, dim) = match unit_idx {
            0 => (quantity::fmt_length(value, quantity::MM), Dimension::Length),
            1 => (quantity::fmt_length(value, quantity::CM), Dimension::Length),
            2 => (quantity::fmt_length(value, quantity::M), Dimension::Length),
            3 => (quantity::fmt_length(value, quantity::IN), Dimension::Length),
            4 => (quantity::fmt_angle(value, quantity::DEG), Dimension::Angle),
            _ => (quantity::fmt_angle(value, quantity::RAD), Dimension::Angle),
        };
        let text = text.unwrap();
        let e = parse_formula(&text, &no_params()).expect(&text);
        prop_assert_eq!(e.dim(), dim, "{}", &text);
        let back = eval::<f64>(&Clone::clone(&e), &VarEnv::default()).expect(&text);
        prop_assert_eq!(back.to_bits(), value.to_bits(), "{}", &text);
    }
}

// --- proptest over the grammar: random well-formed source text ------

/// A finite numeric literal's text (via `{:?}`, which always carries a
/// `.` or an exponent — so it lexes as a REAL, never as a Count).
fn arb_real_text() -> impl Strategy<Value = String> {
    (-1.0e6f64..1.0e6).prop_map(|v| format!("{v:?}"))
}

/// A bare decimal's text a constant spells exactly: six places keep
/// its reduced numerator and denominator under 2^53, as a bare number
/// inside a formula must be (`ConstantOutOfRange` otherwise).
fn arb_constant_text() -> impl Strategy<Value = String> {
    (-1.0e6f64..1.0e6).prop_map(|v| format!("{v:.6}"))
}

/// Random well-formed source of the given dimension, exercising every
/// production the AST has (and only those): suffixed and bare
/// literals, params, all operators, all calls, parens, unary minus.
fn arb_text_of(dim: Dimension, depth: u32) -> BoxedStrategy<String> {
    let leaf: BoxedStrategy<String> = match dim {
        Dimension::Length => (arb_real_text(), prop_oneof!["mm", "cm", "m", "in"])
            .prop_map(|(n, u)| format!("{n} {u}"))
            .boxed(),
        Dimension::Angle => (arb_real_text(), prop_oneof!["deg", "rad", "pi rad"])
            .prop_map(|(n, u)| format!("{n} {u}"))
            .boxed(),
        Dimension::Scalar => prop_oneof![arb_constant_text(), Just("S".to_string())].boxed(),
        Dimension::Count => prop_oneof![
            (-1000i64..1000).prop_map(|n| n.to_string()),
            Just("N".to_string()),
        ]
        .boxed(),
    };
    if depth == 0 {
        return leaf;
    }
    let a = arb_text_of(dim, depth - 1);
    let b = arb_text_of(dim, depth - 1);
    let mut choices = vec![
        leaf,
        (a.clone(), b.clone())
            .prop_map(|(a, b)| format!("({a} + {b})"))
            .boxed(),
        (a.clone(), b.clone())
            .prop_map(|(a, b)| format!("({a} - {b})"))
            .boxed(),
        (a.clone(), b.clone())
            .prop_map(|(a, b)| format!("min({a}, {b})"))
            .boxed(),
        (a.clone(), b)
            .prop_map(|(a, b)| format!("max({a}, {b})"))
            .boxed(),
        a.clone().prop_map(|a| format!("-{a}")).boxed(),
    ];
    if dim == Dimension::Count {
        // Count is closed under Mul only with itself.
        let (x, y) = (arb_text_of(dim, depth - 1), arb_text_of(dim, depth - 1));
        choices.push((x, y).prop_map(|(a, b)| format!("({a} * {b})")).boxed());
    } else {
        let s = arb_text_of(Dimension::Scalar, depth - 1);
        choices.push(
            (a.clone(), s.clone())
                .prop_map(|(a, s)| format!("({a} * {s})"))
                .boxed(),
        );
        choices.push((a, s).prop_map(|(a, s)| format!("({a} / {s})")).boxed());
    }
    if dim == Dimension::Scalar {
        let ang = arb_text_of(Dimension::Angle, depth - 1);
        let cnt = arb_text_of(Dimension::Count, depth - 1);
        choices.push(
            (prop_oneof!["sin", "cos", "tan"], ang)
                .prop_map(|(f, a)| format!("{f}({a})"))
                .boxed(),
        );
        choices.push(cnt.prop_map(|c| format!("scalar({c})")).boxed());
    }
    if dim == Dimension::Angle {
        let len = arb_text_of(Dimension::Length, depth - 1);
        let len2 = arb_text_of(Dimension::Length, depth - 1);
        choices.push(
            (len, len2)
                .prop_map(|(y, x)| format!("atan2({y}, {x})"))
                .boxed(),
        );
    }
    proptest::strategy::Union::new(choices).boxed()
}

proptest! {
    /// Any text the grammar can produce parses, lands on the expected
    /// dimension, and its parse is total under the params table —
    /// constructor refusals cannot fire on dimension-correct source.
    /// The dimensions generated are [`Dimension::ALL`], so the span
    /// the property covers is the lattice's.
    #[test]
    fn grammar_generated_text_parses_to_the_expected_dimension(
        (dim, src) in proptest::sample::select(&Dimension::ALL[..])
            .prop_flat_map(|dim| arb_text_of(dim, 3).prop_map(move |src| (dim, src))),
    ) {
        let mut params = BTreeMap::new();
        params.insert(VarName::from_static("S"), Dimension::Scalar);
        params.insert(VarName::from_static("N"), Dimension::Count);
        let e = parse_formula(&src, &params).expect(&src);
        prop_assert_eq!(e.dim(), dim, "{}", &src);
    }
}

// --- The door OUTWARD (issue #1103): `unparse` -----------------
//
// The pin is the ROUND TRIP, structurally: `parse_formula(unparse(e, names))`
// is `bit_eq` to `e`. `bit_eq` is display-unit-blind by design, so the
// units get their own assertions rather than riding along.

/// The declared parameters the unparse suites resolve names against.
fn rt_params() -> BTreeMap<VarName, Dimension> {
    [
        ("w", Dimension::Length),
        ("a", Dimension::Angle),
        ("s", Dimension::Scalar),
        ("n", Dimension::Count),
    ]
    .into_iter()
    .map(|(name, dim)| (VarName::from_static(name), dim))
    .collect()
}

fn rp(src: &str) -> Formula {
    parse_formula(src, &rt_params()).expect(src)
}

/// `e`'s source text, checked to read back as `e` itself.
fn round_trip(e: &Formula) -> String {
    let text = unparse(e, &|_| None);
    let back = parse_formula(&text, &rt_params()).expect(&text);
    assert!(
        back.bit_eq(e),
        "{text:?} reparsed to a different expression:\n  {back:?}\n  {e:?}"
    );
    text
}

#[test]
fn unparse_round_trips_the_whole_vocabulary() {
    // Every precedence pairing (each operator family on each side of
    // each other), the unary arms, the calls, every unit in the table,
    // params of all four dimensions, and counts.
    for src in [
        // Leaves.
        "25 mm",
        "1 cm",
        "0.25 m",
        "1 in",
        "90 deg",
        "1.5 rad",
        "0.5 pi rad",
        "2.0",
        "1e-9",
        "7",
        "w",
        "a",
        "s",
        "n",
        // Sums, left-nested (the parser's own associativity) and
        // right-nested (which only parentheses can express).
        "w + 3 mm",
        "w - 3 mm - 1 mm",
        "w - (3 mm - 1 mm)",
        "w + (3 mm + 1 mm)",
        "w + 3 mm - 1 mm",
        // Products against sums, both sides.
        "(w + 3 mm) * 2.0",
        "2.0 * (w + 3 mm)",
        "(w + 3 mm) / 2.0",
        "w * 2.0 + 3 mm",
        "3 mm + w * 2.0",
        // Products against products.
        "2.0 * 3.0 * 4.0",
        "2.0 * (3.0 * 4.0)",
        "24.0 / 2.0 / 3.0",
        "24.0 / (2.0 * 3.0)",
        "24.0 / (2.0 / 3.0)",
        "w / 2.0 * 3.0",
        // Negation against everything.
        "-w",
        "--w",
        "-(w + 3 mm)",
        "-(w * 2.0)",
        "-w * 2.0",
        "w * -2.0",
        "w / -2.0",
        "w - -3 mm",
        "-7",
        "-n + 2",
        // Calls, and calls as operands.
        "sin(a)",
        "cos(a) * w",
        "tan(a + 30 deg)",
        "atan2(w, 3 mm)",
        "min(w, 3 mm) + max(1 mm, w)",
        "scalar(n) * w",
        "scalar(n + 2) * 2.0",
        "min(w - 1 mm, -(w + 1 mm))",
        "sin(atan2(w, 3 mm)) * 2.0",
        // Counts are their own closed arithmetic.
        "n * n + 3",
        "max(n, 4) - 1",
    ] {
        let e = rp(src);
        round_trip(&e);
    }
}

#[test]
fn unparse_parenthesises_exactly_where_the_grammar_needs_it() {
    // The text is pinned for the shapes where a naive rendering would
    // reparse to a DIFFERENT tree, and the naive rendering is checked
    // to actually be wrong — a parenthesis nobody needs is noise, and
    // one that is missing is a silent edit to the user's document.
    for (src, expected, naive) in [
        (
            "24.0 / (2.0 * 3.0)",
            "24.0 / (2.0 * 3.0)",
            "24.0 / 2.0 * 3.0",
        ),
        ("-(w + 3 mm)", "-(w + 3 mm)", "-w + 3 mm"),
        ("w - (3 mm - 1 mm)", "w - (3 mm - 1 mm)", "w - 3 mm - 1 mm"),
        ("w + (3 mm + 1 mm)", "w + (3 mm + 1 mm)", "w + 3 mm + 1 mm"),
        ("2.0 * (3.0 * 4.0)", "2.0 * (3.0 * 4.0)", "2.0 * 3.0 * 4.0"),
        ("(w + 3 mm) * 2.0", "(w + 3 mm) * 2.0", "w + 3 mm * 2.0"),
        ("-(w * 2.0)", "-(w * 2.0)", "-w * 2.0"),
    ] {
        let e = rp(src);
        assert_eq!(unparse(&e, &|_| None), expected);
        assert!(
            !rp(naive).bit_eq(&e),
            "{naive:?} is not actually a wrong reading of {src:?}"
        );
    }
    // And the ones that need NO parentheses do not grow any: the
    // parser's own associativity already says them.
    for src in [
        "w - 3 mm - 1 mm",
        "w * 2.0 + 3 mm",
        "3 mm + w * 2.0",
        "24.0 / 2.0 / 3.0",
        "-w * 2.0",
        "w * -2.0",
        "sin(a) * 2.0",
    ] {
        assert_eq!(unparse(&rp(src), &|_| None), src);
    }
}

#[test]
fn unparse_writes_a_literal_in_the_unit_it_remembers() {
    // `bit_eq` is display-unit-blind (D7: the unit is presentation
    // metadata), so the notation is asserted on its own.
    for (src, symbol) in [
        ("25 mm", "mm"),
        ("2.5 cm", "cm"),
        ("1 in", "in"),
        ("0.25 m", "m"),
        ("90 deg", "deg"),
        ("1.5 rad", "rad"),
        ("0.5 pi rad", "pi rad"),
    ] {
        let e = rp(src);
        let text = round_trip(&e);
        assert_eq!(text, src);
        assert_eq!(
            parse_formula(&text, &rt_params())
                .expect(src)
                .display_unit()
                .map(|u| u.symbol()),
            Some(symbol)
        );
    }
    // A literal authored through `Formula::literal` NAMES the canonical
    // row rather than remembering nothing — there is no unmarked state
    // — so it writes its suffix like any other and the round trip is a
    // fixed point rather than a normalisation.
    let bare = Formula::literal(0.025, Dimension::Length).expect("finite length");
    assert_eq!(bare.display_unit().map(|u| u.symbol()), Some("m"));
    let text = round_trip(&bare);
    assert_eq!(text, "0.025 m");
    assert_eq!(
        rp(&text).display_unit().map(|u| u.symbol()),
        Some("m"),
        "the canonical suffix is what the reparse remembers"
    );

    // The dimensionless row is the one whose notation is the ABSENCE of
    // a suffix, so a written dimensionless value is written as its bare
    // digits — `2.0` rather than `2`, because a bare integer is a
    // `Count` in this grammar. Those digits read back as the constant
    // they spell exactly where one in range does (alone, either mints
    // a free `Scalar`), and alone as the written value where none does.
    let scalar = Formula::literal(2.0, Dimension::Scalar).expect("finite scalar");
    assert!(scalar.as_quantity().is_some());
    assert_eq!(unparse(&scalar, &|_| None), "2.0");
    assert_eq!(rp("2.0"), Formula::ratio(2, 1).unwrap());
    let inexact = Formula::literal(0.1 + 0.2, Dimension::Scalar).expect("finite scalar");
    assert_eq!(inexact.display_unit().map(|u| u.symbol()), Some(""));
    assert_eq!(round_trip(&inexact), "0.30000000000000004");
}

/// **A minus sign directly before a number is that literal's own**, so
/// every literal the constructors admit has a spelling: a negative one
/// reads back as itself rather than as the negation of its magnitude
/// one node deeper, and the negation of a non-negative literal writes a
/// bracket to stay a negation. `i64::MIN` reads too, since its digits
/// are read with their sign.
#[test]
fn a_sign_before_a_number_is_the_literals_own() {
    let length = |metres: f64| Formula::literal(metres, Dimension::Length).expect("finite length");
    for (label, e, text) in [
        ("a negative length", length(-0.025), "-0.025 m"),
        (
            "a negated length",
            Formula::neg(length(0.025)).expect("shallow"),
            "-(0.025 m)",
        ),
        (
            "a negated negative length",
            Formula::neg(length(-0.025)).expect("shallow"),
            "--0.025 m",
        ),
        ("a negative count", Formula::count(-7), "-7"),
        (
            "a negated count",
            Formula::neg(Formula::count(7)).expect("shallow"),
            "-(7)",
        ),
        (
            "the least count",
            Formula::count(i64::MIN),
            "-9223372036854775808",
        ),
        (
            "a negative constant",
            Formula::ratio(-3, 2).expect("in range"),
            "-1.5",
        ),
        (
            "a negated constant",
            Formula::neg(Formula::ratio(1, 3).expect("in range")).expect("shallow"),
            "-(1/3)",
        ),
        (
            "a sign after an operator",
            Formula::sub(length(0.5), length(-0.25)).expect("same dimension"),
            "0.5 m - -0.25 m",
        ),
    ] {
        assert_eq!(round_trip(&e), text, "{label}");
    }
    assert!(rp("-25 mm").child(0).is_none(), "`-25 mm` is one literal");
    assert!(
        rp("-(25 mm)").child(0).is_some(),
        "`-(25 mm)` negates the literal inside it"
    );
    assert_eq!(ev(&rp("-25 mm")), ev(&rp("-(25 mm)")), "and they agree");
    assert!(
        matches!(
            perr("-9223372036854775809"),
            ParseError::IntegerOverflow { pos: 1, .. }
        ),
        "one past the least count still refuses, at its digits"
    );
}

/// A literal of `dim` drawn from `rng`: either sign, zero of either sign
/// included, in a unit the dimension's table rows offer, or one of the
/// declared parameters.
fn random_leaf(rng: &mut fuzz::Rng, dim: Dimension) -> Formula {
    let magnitude = match rng.below(4) {
        0 => 0.0,
        1 => rng.range(0.0, 2.0),
        2 => rng.range(0.0, 1e-3),
        _ => (rng.range(0.0, 1e4)).round(),
    };
    let value = if rng.below(2) == 0 {
        -magnitude
    } else {
        magnitude
    };
    let unit = |symbols: &[&str], rng: &mut fuzz::Rng| {
        quantity::unit_by_symbol(symbols[rng.below(symbols.len())]).expect("a table symbol")
    };
    match (dim, rng.below(6)) {
        (Dimension::Length, 0) => Formula::named(VarName::from_static("w"), dim),
        (Dimension::Angle, 0) => Formula::named(VarName::from_static("a"), dim),
        (Dimension::Scalar, 0) => Formula::named(VarName::from_static("s"), dim),
        (Dimension::Count, 0) => Formula::named(VarName::from_static("n"), dim),
        (Dimension::Length, _) => {
            Formula::literal_with_unit(value, dim, unit(&["m", "mm", "cm", "in"], rng))
                .expect("a finite length")
        }
        (Dimension::Angle, _) => {
            Formula::literal_with_unit(value, dim, unit(&["rad", "deg", "pi rad"], rng))
                .expect("a finite angle")
        }
        // A bare decimal inside a formula is the constant it spells,
        // so it is drawn with few enough places to be one in range.
        (Dimension::Scalar, _) => p(&format!("{value:.6}")),
        (Dimension::Count, 1) => Formula::count(if rng.below(2) == 0 {
            i64::MIN
        } else {
            i64::MAX
        }),
        (Dimension::Count, _) => {
            #[allow(clippy::cast_possible_truncation)]
            let count = value as i64;
            Formula::count(count)
        }
    }
}

/// An operand of `dim` nesting at most two levels: a leaf, its negation,
/// or a call over one (`sin` of an angle, `scalar` of a count).
fn random_atom(rng: &mut fuzz::Rng, dim: Dimension, leaf_only: bool) -> Formula {
    let pick = if leaf_only { 0 } else { rng.below(4) };
    match (dim, pick) {
        (_, 1) => Formula::neg(random_leaf(rng, dim)).expect("shallow"),
        (Dimension::Scalar, 2) => {
            Formula::sin(random_leaf(rng, Dimension::Angle)).expect("an angle")
        }
        (Dimension::Scalar, 3) => {
            Formula::count_to_scalar(random_leaf(rng, Dimension::Count)).expect("a count")
        }
        _ => random_leaf(rng, dim),
    }
}

/// A tree of `dim` nesting exactly `levels`: each step puts one operator
/// over the tree so far and, for a binary one, an operand at most as
/// deep beside it on either side.
fn random_tree(rng: &mut fuzz::Rng, dim: Dimension, levels: usize) -> Formula {
    let mut tree = random_leaf(rng, dim);
    for step in 1..levels {
        // An operand nesting two levels only once the tree does.
        let other = |rng: &mut fuzz::Rng, dim| random_atom(rng, dim, step == 1);
        let left = rng.below(2) == 0;
        let pair = |tree: Formula, other: Formula| if left { (tree, other) } else { (other, tree) };
        tree = match (dim, rng.below(7)) {
            (_, 0) => Formula::neg(tree),
            (_, 1) => {
                let (a, b) = pair(tree, other(rng, dim));
                Formula::add(a, b)
            }
            (_, 2) => {
                let (a, b) = pair(tree, other(rng, dim));
                Formula::sub(a, b)
            }
            (_, 3) => {
                let (a, b) = pair(tree, other(rng, dim));
                Formula::min(a, b)
            }
            (_, 4) => {
                let (a, b) = pair(tree, other(rng, dim));
                Formula::max(a, b)
            }
            (Dimension::Count, _) => {
                let (a, b) = pair(tree, other(rng, dim));
                Formula::mul(a, b)
            }
            (_, 5) => {
                let (a, b) = pair(tree, other(rng, Dimension::Scalar));
                Formula::mul(a, b)
            }
            // The divisor is a scalar, so a tree of another dimension
            // stays on the left.
            (Dimension::Scalar, _) => {
                let (a, b) = pair(tree, other(rng, dim));
                Formula::div(a, b)
            }
            (_, _) => Formula::div(tree, other(rng, Dimension::Scalar)),
        }
        .unwrap_or_else(|err| panic!("step {step} builds: {err} — {}", fuzz::replay()));
    }
    tree
}

/// **Every tree the constructors admit reads back through its own
/// text**, up to the nesting bound and on the smallest stack a door runs
/// on: `parse_formula(unparse(e, names))` is `e` node for node (so it nests as
/// deep) and bit for bit, and writes the same text again (so each
/// literal remembers its unit). The trees draw literals of either sign
/// and both zeros, at the bottom of the deepest chain and beside it.
#[test]
fn every_tree_to_the_bound_reads_back_through_its_text() {
    const BOUND: usize = 128;
    test_utils::own_thread::on_the_smallest_stack(|| {
        let mut rng = fuzz::start("unparse then parse, random trees to the nesting bound");
        for trial in 0..fuzz::scaled(300) {
            let dim = [Dimension::Length, Dimension::Scalar, Dimension::Count][rng.below(3)];
            let levels = if trial % 2 == 0 {
                BOUND
            } else {
                1 + rng.below(BOUND)
            };
            let e = random_tree(&mut rng, dim, levels);
            let text = unparse(&e, &|_| None);
            let back = parse_formula(&text, &rt_params())
                .unwrap_or_else(|err| panic!("trial {trial}: {err}\n{text}\n{}", fuzz::replay()));
            assert!(
                back.bit_eq(&e),
                "trial {trial}: {text:?} reads back as another tree — {}",
                fuzz::replay()
            );
            assert_eq!(
                unparse(&back, &|_| None),
                text,
                "trial {trial}: the reading writes other text — {}",
                fuzz::replay()
            );
        }
    });
}

proptest! {
    /// The round trip over the grammar's whole generated span: any
    /// source the generator emits parses, unparses, and reparses to
    /// the identical tree and the identical literal bits. The span is
    /// every dimension ([`Dimension::ALL`]), read rather than listed.
    #[test]
    fn any_grammar_text_survives_a_parse_unparse_parse(
        src in proptest::sample::select(&Dimension::ALL[..])
            .prop_flat_map(|dim| arb_text_of(dim, 3)),
    ) {
        let mut params = BTreeMap::new();
        params.insert(VarName::from_static("S"), Dimension::Scalar);
        params.insert(VarName::from_static("N"), Dimension::Count);
        let e = parse_formula(&src, &params).expect(&src);
        let text = unparse(&e, &|_| None);
        let back = parse_formula(&text, &params).expect(&text);
        prop_assert!(back.bit_eq(&e), "{} -> {}", &src, &text);
    }
}
