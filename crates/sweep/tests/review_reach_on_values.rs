//! **The blend's reach at a dual ends as its base's does, in every way it
//! can end, and what is then built keeps its tangent.** The reach reads
//! its cells on the value channel (`sweep::blend::reach::read_cells`), so
//! at `Dual64`, with every size seeded, its answer is `f64`'s to the
//! margin: clear, a crossing, a bound, work run out, in band, wholly inside,
//! and a feature consumed with the band's material. The volume of a blend
//! that consumed a feature carries the derivative that central differences of
//! the `f64` build read at two steps.
//!
//! These rows pin that guarantee and pass on a reach that reads its cells at
//! the dual itself. What holds the reading to the value channel is the bound
//! on `Cell::new` and the `from-computed-sites` gate.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Bounds, Decide, Dual64, Point2, Point3, Tol};
use profile::{ProfileLoop, SketchPlane, test_support::bulge_loop};
use sweep::blend::{BlendError, BlendRequest, Meet, chamfer_edges, fillet_edges};
use sweep::test_support::{at_rest, band_reach, extruded, prism_at};
use topo::{AtRestPolicy, Body, EdgeKey, FinishedBody as _};

fn tol() -> Tol {
    Tol::witness()
}

/// How a size enters: its value, and which size it is.
type Enter<'a, T> = &'a dyn Fn(f64, usize) -> T;

/// A rectangle `[x0, x1] × [y0, y1]`.
fn rectangle<T: Decide>(x: [T; 2], y: [T; 2]) -> Vec<(Point2<T>, T)> {
    [(x[0], y[0]), (x[1], y[0]), (x[1], y[1]), (x[0], y[1])]
        .map(|(x, y)| (Point2::new(x, y), T::zero()))
        .to_vec()
}

/// The unit square extruded by `h`, less the through-slot `[lo, hi]²`.
fn slotted<T: Decide + AtRestPolicy>(
    h: f64,
    slot: Option<(f64, f64)>,
    enter: Enter<'_, T>,
) -> Body<T> {
    let side = [T::zero(), enter(1.0, 0)];
    let mut loops: Vec<ProfileLoop<T>> = vec![bulge_loop(rectangle(side, side))];
    if let Some((lo, hi)) = slot {
        let at = |i| [enter(lo, i), enter(hi, i + 1)];
        loops.push(bulge_loop(rectangle(at(1), at(3))));
    }
    extruded(SketchPlane::xy(), loops, enter(h, 5), tol())
}

/// The block `[0, 4]³` less the sealed box `[1.9, 2.1] × [lo, hi]²`.
fn voided<T: Decide + Bounds + AtRestPolicy>((lo, hi): (f64, f64), enter: Enter<'_, T>) -> Body<T> {
    let zero = T::zero();
    let side = [zero, enter(4.0, 0)];
    let block = prism_at(rectangle(side, side), zero, side[1], tol());
    let (x, y) = ([enter(1.9, 1), enter(2.1, 2)], [enter(lo, 3), enter(hi, 4)]);
    let void = prism_at(rectangle(x, y), y[0], y[1] - y[0], tol());
    topo::subtract(&at_rest(&block, tol()), &at_rest(&void, tol()), tol())
        .expect("the cut")
        .body()
        .expect("material")
        .body
        .clone()
        .into_body()
}

/// The edges both of whose ends satisfy `on`, read off their values.
fn edges_on<T: Bounds>(body: &Body<T>, on: &dyn Fn(Point3<f64>) -> bool) -> Vec<EdgeKey> {
    let mid = |x: T| {
        let e = x.ends().expect("a finite coordinate");
        0.5 * (e.lo() + e.hi())
    };
    let at = |v| {
        let p = body
            .get_point(body.get_vertex(v).expect("a vertex").point)
            .expect("its point");
        on(Point3::new(mid(p.x), mid(p.y), mid(p.z)))
    };
    let mut found: Vec<EdgeKey> = body
        .edges()
        .map(|(k, _)| k)
        .filter(|&k| {
            let (a, b) = body.edge_vertices(k).expect("an edge's ends");
            at(a) && at(b)
        })
        .collect();
    found.sort_unstable();
    assert!(!found.is_empty(), "the request names an edge");
    found
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-2
}

/// What a request is over, and the edges it names.
#[derive(Clone, Copy, Debug)]
enum Request {
    /// [`slotted`]'s edge at `(1, 1)`, along `z`.
    Slot(f64, f64),
    /// [`voided`]'s edge `y = z = 0`.
    Void(f64, f64),
    /// The slab's two opposite top edges.
    Facing,
    /// The slab's two top edges at one corner.
    Meeting,
    /// The outer top rim of a disc bored off its axis.
    Bored,
}

/// Every reading of a request of radius `r`: the reach's own, and what
/// the fillet and the chamfer refuse as.
fn readings<T: Decide + Bounds + AtRestPolicy>(
    request: Request,
    r: f64,
    enter: Enter<'_, T>,
) -> [Result<(), BlendError>; 3] {
    let (body, edges) = match request {
        Request::Slot(lo, hi) => {
            let body = slotted(1.0, Some((lo, hi)), enter);
            let edges = edges_on(&body, &|p| near(p.x, 1.0) && near(p.y, 1.0));
            (body, edges)
        }
        Request::Void(lo, hi) => {
            let body = voided((lo, hi), enter);
            let edges = edges_on(&body, &|p| p.y.abs() < 1e-9 && p.z.abs() < 1e-9);
            (body, edges)
        }
        Request::Bored => {
            let round = |x: T, r: T| {
                bulge_loop(vec![
                    (Point2::new(x + r, T::zero()), T::one()),
                    (Point2::new(x - r, T::zero()), T::one()),
                ])
            };
            let loops = vec![
                round(T::zero(), enter(1.0, 0)),
                round(enter(0.4, 1), enter(0.3, 2)),
            ];
            let body = extruded(SketchPlane::xy(), loops, enter(0.4, 5), tol());
            let edges = edges_on(&body, &|p| near(p.z, 0.4) && near(p.x.hypot(p.y), 1.0));
            (body, edges)
        }
        Request::Facing | Request::Meeting => {
            let body = slotted(1.0, None, enter);
            let on = |p: Point3<f64>| match request {
                Request::Facing => near(p.y, 0.0) || near(p.y, 1.0),
                _ => near(p.y, 0.0) || near(p.x, 0.0),
            };
            let line = |k: &EdgeKey| {
                let (a, b) = body.edge_vertices(*k).expect("ends");
                let p = |v| {
                    *body
                        .get_point(body.get_vertex(v).expect("a vertex").point)
                        .expect("its point")
                };
                let d = p(a) - p(b);
                let along = |x: T| x.ends().expect("finite").hi().abs() > 0.5;
                match request {
                    Request::Facing => along(d.x),
                    _ => true,
                }
            };
            let mut edges = edges_on(&body, &|p| near(p.z, 1.0) && on(p));
            edges.retain(line);
            (body, edges)
        }
    };
    let size = enter(r, 6);
    let reach = band_reach(
        &BlendRequest {
            body: &body,
            records: &topo::ContactRecords::default(),
            meets: Meet::edges(edges.clone()),
            size: geom_core::Size::fixture(size),
        },
        (Band::linear(tol()).expect("the witness band"), tol()),
    );
    let rest = at_rest(&body, tol());
    [
        reach,
        fillet_edges(&rest, &edges, size, tol())
            .map(|_| ())
            .map_err(|e| e.error),
        chamfer_edges(&rest, &edges, size, tol())
            .map(|_| ())
            .map_err(|e| e.error),
    ]
}

/// How a reading ended.
fn ending(reading: &Result<(), BlendError>) -> &'static str {
    match reading {
        Ok(()) => "clear",
        Err(BlendError::WhollyInside { .. }) => "inside",
        Err(
            BlendError::FaceClearance { bounded: false, .. }
            | BlendError::RingClearance { bounded: false, .. },
        ) => "crossing",
        Err(BlendError::FaceClearance { bounded: true, .. }) => "bound",
        Err(BlendError::Escalated { .. }) => "in band",
        Err(BlendError::ReachSpent { .. }) => "spent",
        Err(other) => panic!("a reading of the reach, got {other:?}"),
    }
}

/// **Every way the reach ends is the base's at a dual**, margin and all,
/// with every size of the body and the radius seeded.
#[test]
fn every_way_the_reach_ends_at_a_dual_is_its_bases() {
    // Pinned red at 1e-6 and the least ε, as it has been since PR 10894
    // landed it: the slot's depth is a fixed length that sits in the band
    // at 1e-9 alone, and at the other two rows the slot at 0.3 is decided
    // (`FaceClearance` 1.7e-5 off at 1e-6, 1.4e-9 at the least ε) where the
    // row wants it in band
    // (`work/scalar/the-reach-at-a-duals-slot-reads-a-fixed-depth-red-at-1e-6-and-the-least-eps.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-6, test_utils::least_eps()],
        "every way the reach ends at a dual",
        &[
            "Slot(0.8721320343559642, 0.9121320353559642) at 0.3: want in band, got Err(FaceClearance",
        ],
        every_way_the_reach_ends_at_a_dual_is_its_bases_row,
    );
}

/// The row [`every_way_the_reach_ends_at_a_dual_is_its_bases`] runs, under
/// its pin.
fn every_way_the_reach_ends_at_a_dual_is_its_bases_row() {
    // The ball's arc crosses the diagonal at `0.7 + 0.3/√2`.
    let arc = 0.7 + 0.3 * core::f64::consts::FRAC_1_SQRT_2;
    // The reach's own reading, then the fillet's and the chamfer's, as
    // far as a row pins them: past the reach another meter may refuse.
    let rows: [(Request, f64, &[&str]); 10] = [
        (Request::Slot(0.95, 0.97), 0.3, &["bound", "clear", "clear"]),
        (Request::Slot(0.3, 0.5), 0.3, &["clear"; 3]),
        (Request::Slot(arc - 0.04, arc + 1e-9), 0.3, &["in band"; 2]),
        (Request::Void(0.03, 0.08), 0.5, &["inside"; 3]),
        (Request::Void(0.1, 0.3), 0.5, &["crossing"; 3]),
        (Request::Void(0.4, 0.45), 0.5, &["clear"; 3]),
        (Request::Facing, 0.499, &["clear"; 3]),
        (Request::Facing, 0.501, &["bound"]),
        (Request::Meeting, 0.3, &["clear"; 3]),
        (Request::Bored, 0.3, &["spent"]),
    ];
    let mut misses = Vec::new();
    for (request, r, want) in rows {
        let base = readings::<f64>(request, r, &|x, _| x);
        for (got, want) in base.iter().zip(want) {
            if ending(got) != *want {
                misses.push(format!("{request:?} at {r}: want {want}, got {got:?}"));
            }
        }
        let seeds = [7e2, -3e3, 5.0, 1e4, -7e2, 0.3, 3e3];
        let dual = readings::<Dual64>(request, r, &|x, i| Dual64::new(x, seeds[i]));
        if format!("{base:?}") != format!("{dual:?}") {
            misses.push(format!(
                "{request:?} at {r}: {base:?} at f64, {dual:?} at a dual"
            ));
        }
    }
    assert!(misses.is_empty(), "{}", misses.join("\n"));
}

/// **A fillet that takes a slot with its material keeps its tangent**:
/// `dV` along a direction that moves every size, against central
/// differences at two steps, whose own gap falls with the step.
#[test]
fn a_fillet_that_consumes_a_slot_keeps_its_tangent() {
    let rate = [0.3, 0.05, 0.02, 0.05, 0.02, 0.4, 0.15];
    fn volume<T: Decide + Bounds + AtRestPolicy>(enter: Enter<'_, T>) -> T {
        let body = slotted(1.0, Some((0.95, 0.97)), enter);
        let edges = edges_on(&body, &|p| near(p.x, 1.0) && near(p.y, 1.0));
        let out = fillet_edges(&at_rest(&body, tol()), &edges, enter(0.3, 6), tol())
            .expect("the slot goes with the band's material");
        assert_eq!(out.body.faces().count(), 7, "the slot's faces are gone");
        topo::mass_properties_structural(&out.body, tol())
            .expect("a filleted block measures in closed form")
            .closed
            .volume
    }
    let dual = volume::<Dual64>(&|x, i| Dual64::new(x, rate[i]));
    let central = |h: f64| {
        let at = |t: f64| volume::<f64>(&|x, i| x + t * rate[i]);
        (at(h) - at(-h)) / (2.0 * h)
    };
    assert_eq!(dual.value.to_bits(), volume::<f64>(&|x, _| x).to_bits());
    for (h, within) in [(1e-4, 1e-8), (1e-5, 1e-9)] {
        let read = central(h);
        assert!(
            (dual.deriv - read).abs() < within,
            "dV = {} at a dual, {read} by differences at {h}",
            dual.deriv
        );
    }
}
