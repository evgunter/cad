//! Review of PR 10976: one extruded body with an edge between a round wall and an elliptic one.
//! At a lean between two radii's choices of form, one wall is stored round and the next elliptic.
#![allow(clippy::all, clippy::unwrap_used, missing_docs)]
use geom_core::{Point2, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use topo::BooleanResult;
fn main() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let vol = |b: &topo::AtRestBody<f64>| topo::test_support::pinned_volume("v", b, tol).volume;
    // Four quarter turns of radii 2 and 0.5, each tangent to the next
    // (`a_leaning_arcs_wall_across_the_choice_of_form`'s oval).
    let q = std::f64::consts::SQRT_2 - 1.0;
    let h = 0.5f64.sqrt();
    let (x, y) = (1.5 * h + 0.5 * h, 0.5 * h);
    // The wall is round where its circle rises by no more than half of eps.
    let oval = vec![(x, -y, q), (x, y, q), (-x, y, q), (-x, -y, q)];
    let lens = vec![(0.05, 0.0, 1.0), (-0.05, 0.0, 0.02502)];
    for (name, k, l) in [0.1, 0.4, 0.5, 0.7, 0.9, 1.5, 100.0].into_iter().map(|k| ("oval", k, oval.clone())).chain([0.2, 2.0, 5.0, 30.0].into_iter().map(|k| ("lens", k, lens.clone()))) {
        let t = k * eps;
        let l = bulge_loop(l.into_iter().map(|(x, y, b)| (Point2::new(x, y), b)).collect());
        let p = Profile::new(SketchPlane::xy(), vec![l]).validate(tol).unwrap();
        let post = match sweep::extrude(&p, sweep::Extrusion::Vector(Vec3::new(0.0, t, 1.0)), tol) { Ok(b) => topo::test_support::finished("post", b.body, tol), Err(e) => { println!("{k}: the extrusion refuses {e}"); continue } };
        let kinds: Vec<_> = post.faces().map(|(f, _)| post.face_surface(f).unwrap().kind()).filter(|k| *k != geom::SurfaceKind::Plane).collect();
        print!("{name}, lean {k} eps, walls {}:", kinds.iter().map(|k| if *k == geom::SurfaceKind::Cylinder { "R" } else { "E" }).collect::<String>());
        for (n, x, y, z) in [("level", (-3.0, 3.0), (-3.0, 3.0), (0.3, 0.6)), ("half", (0.1, 3.0), (-3.0, 3.0), (0.3, 0.6)), ("over a joint", (1.2, 3.0), (0.1, 3.0), (0.3, 0.6)), ("strip", (-3.0, 3.0), (0.2, 0.5), (0.3, 2.0)), ("down", (1.3, 1.6), (0.2, 0.6), (-1.0, 2.0)), ("through a joint", (x, 3.0), (-3.0, 3.0), (0.3, 0.6)), ("cap", (0.5, 3.0), (-3.0, 0.3), (0.0, 0.5))] {
            let b = topo::test_support::finished("b", sweep::test_support::brick::<f64>(x, y, z, tol), tol);
            let r = [topo::union(&post, &b, tol), topo::intersect(&post, &b, tol), topo::subtract(&post, &b, tol), topo::subtract(&b, &post, tol)].map(|r| r.map(|r| match r { BooleanResult::Body(b) => vol(&b.body), BooleanResult::Empty => 0.0 }).map_err(|e| format!("{e:?}").chars().take(110).collect::<String>()));
            match &r { [Ok(u), Ok(i), Ok(d), Ok(e)] => { let (a, c) = (vol(&post), vol(&b)); print!(" {n} builds (laws off by {:.0e})", (u + i - a - c).abs().max((d + i - a).abs()).max((e + i - c).abs())) } _ => print!(" {n} {:?}", r.iter().filter_map(|r| r.as_ref().err()).collect::<Vec<_>>()) }
        }
        println!();
    }
}
