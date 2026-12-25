//! Claims 2, 3 and 5 on a spline: a rim quarter on a rational net, split at a parameter over a
//! box and joined back. Its two children hold one statement and name the vertex by one value.
use geom::Curve3;
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, CurveSelector};
use geom_core::{Band, Decide, Interval, ParamSymbol, Point2, Real, Sym, SymBudget, Tol};
use std::sync::Arc;
use topo::{AtRestPolicy, Body, EdgeKey, construction::Construct as _};

fn certified<T: Decide>(b: &Body<T>, e: EdgeKey) -> &geom_brep::EdgeCurve<T> {
    b.get_curve_geom(b.get_edge(e).unwrap().curve).and_then(topo::CurveGeom::certified).unwrap()
}
fn quarters<T: Decide + AtRestPolicy>() -> Body<T> {
    let c = |x: f64, y: f64| (Point2::new(T::from_f64(x), T::from_f64(y)), T::from_f64((std::f64::consts::PI / 8.0).tan()));
    sweep::test_support::prism(vec![c(1.0, 0.0), c(0.0, 1.0), c(-1.0, 0.0), c(0.0, -1.0)], T::one(), Tol::witness())
}
fn trial<T: AtRestPolicy + geom_brep::ScalarLanes>(t: T, spline: bool) -> String {
    let tol = Tol::witness();
    let mut b: Body<T> = quarters();
    let e = b.edges().map(|(e, _)| e).find(|&e| certified(&b, e).carrier().kind() == geom::CurveKind::Circle).unwrap();
    if spline {
        let k = certified(&b, e).clone();
        // The same construction at `f64` lists the same first circle.
        let twin = quarters::<f64>();
        let (o, p, q) = {
            let k = certified(&twin, e);
            let (t0, t1) = k.params();
            let Curve3::Circle(c) = k.carrier() else { unreachable!() };
            (c.frame().origin(), k.carrier().eval(t0), k.carrier().eval(t1))
        };
        let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let net = geom::NurbsCurve3::new(kv, vec![p, p + (q - o), q], vec![1.0, std::f64::consts::FRAC_1_SQRT_2, 1.0]).unwrap();
        let net = net.fixture_at(T::from_f64);
        let geom_brep::EdgeDescription::Intersection { pair, .. } = *k.description() else { panic!() };
        let witness = net.eval(T::from_f64(0.5));
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection { pair, selector: CurveSelector::Witness(witness) },
            carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(net))), param_start: T::zero(), param_end: T::one(),
        };
        if let Err(e) = b.set_edge_curve(e, spec, tol) { return format!("net refused {e:?}").chars().take(300).collect(); }
    }
    let split = match b.split_edge(e, t, tol) { Ok(s) => s, Err(e) => return format!("split refused {e:?}").chars().take(300).collect() };
    let one = certified(&b, e).stored_carrier().states_as(certified(&b, split.new_edge).stored_carrier());
    let j = b.join_edges(Band::linear(tol).unwrap(), tol);
    format!("one statement {one}; join {}", match j { Ok(j) => format!("ok, {} joined", j.len()), Err(e) => format!("REFUSED {e:?}").chars().take(200).collect() })
}
#[test]
fn a_spline_split_over_a_box_joins_back() {
    for spline in [false, true] {
        println!("spline {spline}: f64            {}", trial(0.37, spline));
        println!("spline {spline}: Interval point {}", trial(Interval::from_f64(0.37), spline));
        println!("spline {spline}: Interval 1e-13 {}", trial(Interval::from_bounds(0.37 - 1e-13, 0.37 + 1e-13), spline));
        for h in [0.0, 1e-13] {
            let r = geom_core::sym::with_session(SymBudget { max_terms: 4096, max_degree: 128 }, || {
                let mut t = <Sym<Interval>>::from_f64(0.37);
                if h > 0.0 { t = t + <Sym<Interval>>::param_over(ParamSymbol::new(1), Interval::from_bounds(-h, h), -h, h); }
                trial(t, spline)
            }).0;
            println!("spline {spline}: Sym {h:e} {r}");
        }
    }
}
