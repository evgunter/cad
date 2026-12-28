//! PROBE: what is done next to a lid's underside that a round plug touches a side in.
use geom_core::{Point2, Tol};
use topo::test_support as fx;
use topo::{AtRestBody, BooleanResult};
type B = AtRestBody<f64>;
fn main() {
    let tol = Tol::witness();
    let fin = |b| topo::finish(topo::Built::of(b), tol).unwrap();
    let poly =
        |p: &[(f64, f64)], z: (f64, f64)| -> B { fin(fx::prism_z::<f64>(p, z.0, z.1, tol).body) };
    let sq = |h: f64| vec![(-h, -h), (h, -h), (h, h), (-h, h)];
    let bx = |a: f64, b: f64, c: f64, d: f64| vec![(a, c), (b, c), (b, d), (a, d)];
    let ok = |r: Result<BooleanResult<f64>, topo::BooleanError>| match r {
        Ok(BooleanResult::Body(b)) => Ok(b),
        Ok(_) => Err("empty".into()),
        Err(e) => Err(format!("{:.230}", format!("{e:?}"))),
    };
    let vol = |b: &B| {
        topo::mass_properties(b, tol, fx::pinned_resolution(tol))
            .map(|m| m.enclosure.volume)
            .unwrap_or(f64::NAN)
    };
    let frame = ok(topo::subtract(
        &poly(&sq(2.0), (1.0, 2.0)),
        &poly(&sq(1.0), (0.5, 2.5)),
        tol,
    ))
    .unwrap()
    .body;
    let hat = ok(topo::union(&frame, &poly(&sq(2.0), (2.0, 3.0)), tol))
        .unwrap()
        .body;
    let a = std::f64::consts::PI * 0.25;
    for (name, x, y, n) in [
        ("clear", 0.1, 0.1, 3),
        ("side", 0.1, 0.5, 3),
        ("side, seam", 0.1, 0.5, 4),
        ("corner", 0.5, 0.5, 3),
    ] {
        let rod = fin(sweep::test_support::cylinder_of_arcs_at(
            n,
            0.5,
            Point2::new(x, y),
            1.0,
            1.0,
            tol,
        ));
        let one = match ok(topo::union(&hat, &rod, tol)) {
            Ok(b) => b.body,
            Err(e) => {
                println!("{name}: lump {e}");
                continue;
            }
        };
        println!(
            "{name}: faces {} edges {}",
            one.faces().count(),
            one.edges().count()
        );
        let u: fn(&B, &B, Tol) -> _ = |a, b, t| topo::union(a, b, t);
        let s: fn(&B, &B, Tol) -> _ = |a, b, t| topo::subtract(a, b, t);
        let i: fn(&B, &B, Tol) -> _ = |a, b, t| topo::intersect(a, b, t);
        let inside = 4.0 - a;
        for (what, op, t, want) in [
            ("fill", u, poly(&sq(1.0), (1.0, 2.0)), 32.0),
            ("fill past", u, poly(&sq(1.5), (1.0, 2.0)), 32.0),
            (
                "plate flush under lid",
                u,
                poly(&sq(3.0), (0.5, 2.0)),
                54.0 + 16.0,
            ),
            (
                "plate over the lid's foot",
                u,
                poly(&sq(3.0), (0.5, 2.5)),
                72.0 + 8.0,
            ),
            (
                "common, mid",
                i,
                poly(&sq(3.0), (1.5, 2.5)),
                8.0 + 8.0 - 0.5 * inside,
            ),
            (
                "common, below",
                i,
                poly(&sq(3.0), (0.5, 2.0)),
                16.0 - inside,
            ),
            ("common, above", i, poly(&sq(3.0), (2.0, 3.5)), 16.0),
            (
                "less slab",
                s,
                poly(&sq(3.0), (1.8, 2.2)),
                16.0 * 1.6 - 0.8 * inside,
            ),
            ("less below", s, poly(&sq(3.0), (0.5, 2.0)), 16.0),
            ("less above", s, poly(&sq(3.0), (2.0, 3.5)), 16.0 - inside),
            (
                "less half at touch",
                s,
                poly(&bx(x, 5.0, -5.0, 5.0), (0.0, 4.0)),
                f64::NAN,
            ),
            (
                "less past the side",
                s,
                poly(&bx(-5.0, 5.0, 1.0, 5.0), (0.0, 4.0)),
                f64::NAN,
            ),
            (
                "block by the touch",
                u,
                poly(&bx(x, 1.0, 0.2, 1.0), (1.0, 2.0)),
                f64::NAN,
            ),
            (
                "small block at the touch's top",
                u,
                poly(&bx(x - 0.1, x + 0.1, 0.9, 1.1), (1.9, 2.1)),
                f64::NAN,
            ),
            (
                "hole through lid at the touch",
                s,
                poly(&bx(x - 0.1, x + 0.1, 0.9, 1.1), (1.9, 3.1)),
                f64::NAN,
            ),
        ] {
            println!(
                "  {name} {what}: {}",
                match ok(op(&one, &t, tol)) {
                    Ok(b) => {
                        let v = vol(&b.body);
                        format!(
                            "{} vol {v:.9}{}",
                            b.body.faces().count(),
                            if want.is_nan() || (v - want).abs() < 1e-7 {
                                ""
                            } else {
                                " WRONG"
                            }
                        )
                    }
                    Err(e) => e,
                }
            );
        }
        for (what, z, want) in [
            ("cut from", (0.5, 2.0), 54.0 - 16.0 + inside),
            ("cut through", (1.0, 2.0), 36.0 - 16.0 + inside),
        ] {
            println!(
                "  {name} {what}: {}",
                match ok(topo::subtract(&poly(&sq(3.0), z), &one, tol)) {
                    Ok(b) => {
                        let v = vol(&b.body);
                        format!("vol {v:.9} {}", (v - want).abs() < 1e-7)
                    }
                    Err(e) => e,
                }
            );
        }
    }
}
