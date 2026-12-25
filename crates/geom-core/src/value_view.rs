//! **A geometry without its tangent** (DL5.2's place row, the crate
//! README, "Numbers in and out of a scalar").
//!
//! A place is an `f64` the code chose to evaluate at. It is handed to an
//! evaluator as an `f64`, and the evaluator answers at a scalar that
//! carries no tangent ([`Real::Value`]): `geom`'s place-taking
//! evaluators exist only there. A geometry held at a dual is first read
//! without its tangent, through the family it belongs to
//! ([`OverScalar`]), into a [`ValueView`]: the geometry itself where its
//! scalar carries no tangent, its projection at a dual.

use core::ops::Deref;

use crate::real::Real;

/// **A geometry type over a scalar**, as a family: `At<S>` is the type
/// at scalar `S`, and [`OverScalar::projected`] is its projection
/// ([`crate::scalar_map::MapScalar::projected`]). It is how
/// [`Real::view`] names the type it reads without its tangent while
/// `geom_core` does not know it, and borrows where the scalar is its own
/// value scalar.
pub trait OverScalar {
    /// The type at scalar `S`.
    type At<S: Real>;

    /// `x` at `S::Value`: its projection.
    fn projected<S: Real>(x: &Self::At<S>) -> Self::At<S::Value>;
}

/// **A value without its tangent** ([`Real::view`]): the value itself
/// where its scalar carries none, a copy otherwise. Either way it reads
/// as the type at [`Real::Value`].
#[derive(Debug)]
pub enum ValueView<'a, X> {
    /// The value itself: its scalar carries no tangent.
    Same(&'a X),
    /// A copy with every tangent removed.
    Stripped(X),
}

impl<X: Clone> ValueView<'_, X> {
    /// The value to keep: a clone of the one borrowed, or the copy itself.
    #[must_use]
    pub fn into_owned(self) -> X {
        match self {
            Self::Same(x) => x.clone(),
            Self::Stripped(x) => x,
        }
    }
}

impl<X> Deref for ValueView<'_, X> {
    type Target = X;

    fn deref(&self) -> &X {
        match self {
            Self::Same(x) => x,
            Self::Stripped(x) => x,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{OverScalar, ValueView};
    use crate::real::Real;
    use crate::test_support::RawEnds as _;
    use crate::{Dual64, DualInterval, Interval};

    /// One `Vec` of scalars, mapped elementwise.
    struct Row;

    impl OverScalar for Row {
        type At<S: Real> = Vec<S>;

        fn projected<S: Real>(x: &Vec<S>) -> Vec<S::Value> {
            x.iter().map(|&s| s.without_tangent()).collect()
        }
    }

    /// Edge floats: signed zeros, a subnormal, the largest, a
    /// non-dyadic fraction, the infinities and NaN.
    const EDGES: [f64; 9] = [
        0.0,
        -0.0,
        f64::MIN_POSITIVE / 4.0,
        f64::MAX,
        0.1,
        -2.5,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ];

    #[test]
    fn a_view_borrows_where_the_scalar_carries_no_tangent_and_strips_one() {
        let plain: Vec<f64> = EDGES.to_vec();
        assert!(
            matches!(f64::view::<Row>(&plain), ValueView::Same(v) if core::ptr::eq(v, &plain)),
            "f64 borrows"
        );
        let enclosed: Vec<Interval> = EDGES.iter().map(|&x| Interval::from_f64(x)).collect();
        assert!(
            matches!(Interval::view::<Row>(&enclosed), ValueView::Same(v) if core::ptr::eq(v, &enclosed)),
            "Interval borrows"
        );
        #[cfg(feature = "probe")]
        {
            let probes: Vec<crate::Probe> = EDGES.iter().map(|&x| crate::Probe(x)).collect();
            assert!(
                matches!(crate::Probe::view::<Row>(&probes), ValueView::Same(v) if core::ptr::eq(v, &probes)),
                "the probe borrows"
            );
        }
        let dual: Vec<Dual64> = EDGES.iter().map(|&x| Dual64::new(x, 3.0)).collect();
        let view = Dual64::view::<Row>(&dual);
        assert!(
            matches!(view, ValueView::Stripped(_)),
            "a dual's view is a copy"
        );
        for (d, v) in dual.iter().zip(view.iter()) {
            assert_eq!(
                d.value.to_bits(),
                v.to_bits(),
                "the value part, bit for bit"
            );
            assert_eq!(
                d.without_tangent().to_bits(),
                v.to_bits(),
                "the scalar read is the same"
            );
        }
        let wide = DualInterval::new(Interval::from_bounds(1.0, 2.0), Interval::from_f64(1.0));
        let row = vec![wide];
        let stripped = DualInterval::view::<Row>(&row);
        assert_eq!(
            (stripped[0].lo(), stripped[0].hi()),
            (1.0, 2.0),
            "Dual<Interval>'s value channel is its enclosure"
        );
    }

    #[test]
    fn a_sym_strips_node_for_node_and_borrows_where_its_numeric_channel_does() {
        use crate::sym::with_session;
        use crate::{Sym, SymBudget};
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        let ((), _) = with_session(budget, || {
            let a = Sym::<Dual64>::opaque(Dual64::new(1.5, 3.0));
            let c = a * Sym::<Dual64>::from_f64(2.0) + a;
            let v = c.without_tangent();
            assert!(v.node() == c.node(), "the node is kept");
            assert_eq!(
                v.value().to_bits(),
                c.value().value.to_bits(),
                "the numeric value, bit for bit"
            );
            assert!(
                Sym::<f64>::from_f64(2.0).node() == Sym::<Dual64>::from_f64(2.0).node(),
                "a node does not depend on the numeric scalar under it"
            );
            let row = vec![a, c];
            let view = <Sym<Dual64> as Real>::view::<Row>(&row);
            assert!(
                matches!(view, ValueView::Stripped(_)),
                "over a dual a Sym's view is a copy"
            );
            assert!(
                row.iter()
                    .zip(view.iter())
                    .all(|(s, v)| s.node() == v.node()),
                "node for node"
            );
            let plain = vec![Sym::<f64>::from_f64(1.0)];
            assert!(
                matches!(
                    <Sym<f64> as Real>::view::<Row>(&plain),
                    ValueView::Same(v) if core::ptr::eq(v, &plain)
                ),
                "over f64 a Sym's view borrows"
            );
        });
    }

    /// `code` with every `#[cfg(test)]` item cut out: the attribute
    /// through the item's closing brace, or its `;`.
    fn without_test_items(code: &str) -> String {
        let mut kept = String::new();
        let mut rest = code;
        while let Some(at) = rest.find("#[cfg(test)]") {
            kept.push_str(&rest[..at]);
            let item = &rest[at..];
            let mut depth = 0usize;
            let mut end = item.len();
            for (i, c) in item.char_indices() {
                match c {
                    '{' => depth += 1,
                    '}' => {
                        depth = depth.saturating_sub(1);
                        if depth == 0 {
                            end = i + 1;
                            break;
                        }
                    }
                    ';' if depth == 0 => {
                        end = i + 1;
                        break;
                    }
                    _ => {}
                }
            }
            rest = &item[end..];
        }
        kept.push_str(rest);
        kept
    }

    /// The names of the `fn`s of `code` that are a way from a value
    /// scalar back to its scalar: the signature names the value scalar
    /// (`Self::Value`, `<Self as _>::Value`) anywhere but in its return
    /// type, among its parameters, its generics or its `where` clause,
    /// and its return type names `Self` otherwise than as that value
    /// scalar.
    fn ways_back(code: &str) -> Vec<String> {
        let names_value = |s: &str| {
            s.contains("Self::Value") || (s.contains("<Selfas") && s.contains(">::Value"))
        };
        let mut found = Vec::new();
        let mut rest = code;
        while let Some(at) = rest.find("fn ") {
            let after = &rest[at + 3..];
            // The signature: to the body's brace or the `;`, outside
            // every bracket; and its return arrow, outside every bracket
            // and every angle.
            let (mut round, mut angle) = (0usize, 0usize);
            let (mut end, mut arrow) = (after.len(), None);
            let mut prev = ' ';
            for (i, c) in after.char_indices() {
                match c {
                    '(' | '[' => round += 1,
                    ')' | ']' => round = round.saturating_sub(1),
                    '<' => angle += 1,
                    '>' if prev == '-' => {
                        if round == 0 && angle == 0 && arrow.is_none() {
                            arrow = Some(i - 1);
                        }
                    }
                    '>' => angle = angle.saturating_sub(1),
                    '{' | ';' if round == 0 => {
                        end = i;
                        break;
                    }
                    _ => {}
                }
                prev = c;
            }
            let squeeze = |s: &str| s.split_whitespace().collect::<String>();
            let (head, tail) = match arrow {
                Some(a) => (squeeze(&after[..a]), squeeze(&after[a + 2..end])),
                None => (squeeze(&after[..end]), String::new()),
            };
            let (returned, bounds) = match tail.find("where") {
                Some(w) => (&tail[..w], &tail[w..]),
                None => (tail.as_str(), ""),
            };
            // The return type with the value scalar's own spellings out.
            let mut other = returned.replace("Self::Value", "");
            while let Some(open) = other.find("<Selfas") {
                let Some(close) = other[open..].find(">::Value") else {
                    break;
                };
                other.replace_range(open..open + close + ">::Value".len(), "");
            }
            if (names_value(&head) || names_value(bounds)) && other.contains("Self") {
                let name = head.split(['<', '(']).next().unwrap_or_default();
                found.push(name.to_owned());
            }
            rest = &after[end.min(after.len())..];
        }
        found
    }

    /// **No `fn` of `real.rs`, `predicate.rs` or `spline/locate.rs` is a
    /// way from a value scalar back to its scalar** (DL5.3: what is read
    /// on a value view does not come back as the scalar). In code
    /// generic over `T`, `T::Value` is not `T`, so a number read on a
    /// view stays off the build's own values unless some function turns
    /// one into the other. This row reads the three files of this crate
    /// that declare the scalar traits a generic bound names (`Real`,
    /// `SpanLocate`, `Decide`, `Bounds`, `Certifies`), every item of
    /// them outside a `#[cfg(test)]` one, and reds on a `fn` that takes
    /// the value scalar and returns `Self` ([`ways_back`]).
    ///
    /// Taking the value scalar is not the fault: a method that takes it
    /// and returns a selection is the rule kept, as
    /// `geom_brep::ScalarLanes::within_band` is (`Self::Value` curves in,
    /// a band reading out), so the row guards the pair, a value scalar
    /// in and `Self` out.
    ///
    /// It reads these three files and no other: a scalar trait declared
    /// elsewhere, an extension trait of another crate, or a function at
    /// a concrete scalar (`Dual::new`, the stored crossing's dual side)
    /// is not seen here, nor is an `f64` read off the view and entered
    /// again, which `from-computed-sites.sh` and `from-f64-allowlist.sh`
    /// list.
    #[test]
    fn no_fn_of_the_three_scalar_trait_files_returns_self_from_its_value_scalar() {
        let read =
            |text: &str| ways_back(&without_test_items(&test_utils::source::code_only(text)));
        for (planted, found) in [
            (
                "trait X { fn back(v: Self::Value) -> Self; fn down(self) -> Self::Value; }",
                vec!["back"],
            ),
            (
                "trait X { fn back(v: <Self as Real>::Value) -> Self; }",
                vec!["back"],
            ),
            (
                "trait X { fn back<U: Real<Value = Self::Value>>(u: U) -> Option<Self>; }",
                vec!["back"],
            ),
            (
                "trait X { fn back<U>(u: U) -> [Self; 2] where U: Real<Value = Self::Value>; }",
                vec!["back"],
            ),
            (
                "#[cfg(test)]\nfn helper() {}\n#[cfg(test)]\nmod rows;\n\
                 trait X { fn back(v: Self::Value) -> Self; }",
                vec!["back"],
            ),
            (
                "trait X { fn within(c: &C<Self::Value>) -> Result<Reading, Refusal>; \
                 fn down(self) -> <Self as Real>::Value; \
                 fn view<F: Fn(Self) -> Self>(x: &F) -> V<Self::Value>; }",
                vec![],
            ),
            (
                "trait X {}\n#[cfg(test)]\n#[allow(a, b)]\n\
                 mod t { fn back(v: Self::Value) -> Self { v } }",
                vec![],
            ),
        ] {
            assert_eq!(
                read(planted),
                found,
                "the reader on a planted item: {planted}"
            );
        }
        for (file, text) in [
            ("real.rs", include_str!("real.rs")),
            ("predicate.rs", include_str!("predicate.rs")),
            ("spline/locate.rs", include_str!("spline/locate.rs")),
        ] {
            assert_eq!(
                read(text),
                Vec::<String>::new(),
                "{file}: a fn takes the value scalar and returns `Self`, a way from a value view \
                 back to the scalar"
            );
        }
    }
}
