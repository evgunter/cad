// The cheap cut tried in `on_built::closed_form`'s Nurbs/Nurbs arm: two
// splines on one basis (degree, knots and weights bit for bit) stand off
// each other at one parameter by no more than their farthest controls.
fn same_basis_gap(a: &NurbsCurve3<f64>, b: &NurbsCurve3<f64>) -> Option<f64> {
    let (ka, kb) = (a.knots_f64_interim(), b.knots_f64_interim());
    let same = |x: &[f64], y: &[f64]| {
        x.len() == y.len() && x.iter().zip(y).all(|(x, y)| x.to_bits() == y.to_bits())
    };
    if ka.degree() != kb.degree()
        || !same(ka.knots(), kb.knots())
        || !same(a.weights(), b.weights())
    {
        return None;
    }
    let gap = |(&p, &q)| norm_sup(&sub(pt(p), pt(q)));
    Some(a.control().iter().zip(b.control()).map(gap).fold(0.0, max_bound))
}
