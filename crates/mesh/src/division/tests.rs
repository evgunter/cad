//! Rows of the one division of the turn (`crate::division`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};

/// The torus of ring 1 and tube `r` about `y` (its two halves meeting on
/// the circles `y = ±r`, the rims), less the box `x ∈ (c, 2)`,
/// `y ∈ (ylo, 2)`, `z ∈ (−2, 2)`.
pub(crate) fn torus_less(r: f64, c: f64, ylo: f64) -> topo::AtRestBody<f64> {
    let tol = Tol::witness();
    let torus = sweep::test_support::revolved_about_y(
        vec![(Point2::new(1.0, -r), 1.0), (Point2::new(1.0, r), 1.0)],
        sweep::Revolution::Full,
        tol,
    );
    let torus = sweep::test_support::finished("the torus", torus, tol);
    let x = sweep::test_support::finished(
        "the box",
        sweep::test_support::brick::<f64>((c, 2.0), (ylo, 2.0), (-2.0, 2.0), tol),
        tol,
    );
    let out = topo::boolean::subtract(&torus, &x, tol).unwrap();
    out.body().expect("a body is left").body.clone()
}

/// What a mesh says of itself in one line.
pub(crate) fn outcome(body: &topo::AtRestBody<f64>, delta: f64) -> String {
    match crate::tessellate(body, delta, Tol::witness()) {
        Ok(m) => {
            let tris: usize = m.patches.iter().map(|p| p.triangles.len()).sum();
            format!(
                "meshes {tris} check_mesh {:?}",
                crate::validate::check_mesh(&m)
            )
        }
        Err(e) => format!("{e:?}"),
    }
}

/// Scratch: `CELLS="r,c,ylo;..." DELTAS="1e9,..."`.
#[test]
#[ignore = "scratch: run by hand"]
fn scratch_cells() {
    let cells: Vec<(f64, f64, f64)> = std::env::var("CELLS")
        .unwrap()
        .split(';')
        .map(|p| {
            let v: Vec<f64> = p.split(',').map(|x| x.parse().unwrap()).collect();
            (v[0], v[1], v[2])
        })
        .collect();
    let deltas: Vec<f64> = std::env::var("DELTAS")
        .map(|d| d.split(',').map(|x| x.parse().unwrap()).collect())
        .unwrap_or_else(|_| vec![1e9]);
    for (r, c, ylo) in cells {
        let body = torus_less(r, c, ylo);
        for &d in &deltas {
            println!("CELL r {r} c {c} ylo {ylo} δ {d:e}: {}", outcome(&body, d));
        }
    }
}
