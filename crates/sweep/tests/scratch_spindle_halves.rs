//! Scratch: a square groove in a flat, part of a turn, on main.

#[test]
fn square_groove() {
    use geom_core::{Point2, Tol};
    let tol = Tol::witness();
    let mut said = Vec::new();
    for turn in [0.5, 1.0, 2.0, 4.0] {
        let c = [
            (0.5, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (1.4, 1.0),
            (1.4, 0.8),
            (1.0, 0.8),
            (1.0, 1.0),
            (0.5, 1.0),
        ];
        let c = c.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect();
        let rev = sweep::Revolution::Partial(turn);
        let b = sweep::test_support::keyed::revolved_about_y_at::<f64>(c, rev, tol);
        let body = sweep::test_support::at_rest(&b.body, tol);
        for corner in [3, 6] {
            let e = [b.rim_seed(0, corner)];
            let got = [
                sweep::fillet::fillet_edges(&body, &e, 0.05, tol).map(|_| ()),
                sweep::chamfer::chamfer_edges(&body, &e, 0.05, tol).map(|_| ()),
            ];
            let got = got.map(|g| {
                g.map_err(|e| {
                    format!("{:?}", e.error)
                        .chars()
                        .take(60)
                        .collect::<String>()
                })
            });
            said.push(format!("SQ {turn} at {corner}: {got:?}"));
        }
    }
    panic!("\n{}", said.join("\n"));
}
