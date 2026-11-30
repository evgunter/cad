//! **A measurement spends what its geometry asks, never what its cut
//! into faces does** (`docs/DESIGN.md` `[tolerance.measure]`): the 9×9
//! conic quarter torus, read as its two half-band patches whole and as
//! their 162 one-span tiles, stops at the same enclosure for the same
//! work, at a resolution it meets and at one it cannot.
//!
//! **The surface** is PR 5589's first reviewer's witness, the quarter
//! torus at 12× (`R = 24 m`, `r = 6 m`), each half band a rational
//! biquadratic of 9 conic spans each way joined at double knots (u the
//! minor half arc, 20° a span; v the major quarter turn, 10° a span):
//! `step-import`'s conic quarter torus, before its import splits it.
//! A tile is the 3 × 3 net of one span cell on its own clamped knots,
//! the exact partition the import's C⁰ split makes, so a tile reads the
//! parameters its cell reads in the whole band.
//!
//! **The walk** is the one `topo` runs over a question's faces, on the
//! lane's own pieces: every cell's round 0 is the reading, a step
//! refines the cells [`batch_end`] takes widest first by
//! [`yield_rank`], each cell keeps its narrowest read, and the walk
//! stops where the resolution, read over the surface as a whole, is met
//! or the budget does not admit the next rank. A finished body never
//! holds a multi-span C⁰ face (the import splits it), so the comparison
//! is made here, at the lane, rather than through a door.
//!
//! **The oracle** is the closed form: the caps lie in planes through the
//! torus axis, so the tube's flux about the origin is three times the
//! quarter torus's volume, `3·π²r²R/2`, and its area is `π²rR`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use crate::shared::patch::patch_net;
use crate::shared::ring::p3 as p;
use geom_brep::props::quad::{
    CellRead, CellRounds, KERNEL_QUESTION_WORK, batch_end, mean_boundary_displacement, narrower,
    nurbs_patch_face_cells, yield_rank,
};
use geom_core::Interval;
use geom_core::interval::certification::Certification;
use geom_core::spline::KnotVector;

const R: f64 = 24.0;
const MINOR: f64 = 6.0;
const SPANS: usize = 9;

/// One half band as its span ends per axis and its `(2·9 + 1)²` net.
struct Band {
    eu: Vec<f64>,
    ev: Vec<f64>,
    cp: Vec<[f64; 3]>,
    w: Vec<f64>,
}

/// The unit arc `[a0, a1]` as `SPANS` rational quadratic spans: the
/// control points `(cos, sin)` and their weights.
fn unit_arc(a0: f64, a1: f64) -> Vec<((f64, f64), f64)> {
    #[allow(clippy::cast_precision_loss)]
    let a = (a1 - a0) / SPANS as f64;
    let mut arc = vec![((a0.cos(), a0.sin()), 1.0)];
    for k in 0..SPANS {
        #[allow(clippy::cast_precision_loss)]
        let (b0, b1) = (a0 + a * k as f64, a0 + a * (k + 1) as f64);
        let c = (0.5 * a).cos();
        let m = 0.5 * (b0 + b1);
        arc.push(((m.cos() / c, m.sin() / c), c));
        arc.push(((b1.cos(), b1.sin()), 1.0));
    }
    arc
}

/// The half band `φ ∈ [φ0, φ0 + π]` of the minor circle, swept a quarter
/// turn about `z`.
fn band(phi0: f64) -> Band {
    let (minor, major) = (unit_arc(phi0, phi0 + PI), unit_arc(0.0, FRAC_PI_2));
    let (mut cp, mut w) = (Vec::new(), Vec::new());
    for &((cx, sx), wu) in &minor {
        let (d, z) = (R + MINOR * cx, MINOR * sx);
        for &((ca, sa), wv) in &major {
            cp.push([d * ca, d * sa, z]);
            w.push(wu * wv);
        }
    }
    #[allow(clippy::cast_precision_loss)]
    let ends: Vec<f64> = (0..=SPANS).map(|k| k as f64 / SPANS as f64).collect();
    Band {
        eu: ends.clone(),
        ev: ends,
        cp,
        w,
    }
}

/// A clamped degree-2 knot vector with a double knot at every interior
/// span end.
fn c0_knots(ends: &[f64]) -> KnotVector {
    let mut k = vec![ends[0]; 3];
    for e in &ends[1..ends.len() - 1] {
        k.extend([*e, *e]);
    }
    k.extend([*ends.last().unwrap(); 3]);
    KnotVector::clamped(k, 2).unwrap()
}

/// **One face of the walk**: a band whole, or one span cell of a band
/// on its own knots, read through the lane's cell door.
struct Face<'b> {
    band: &'b Band,
    tile: Option<(usize, usize)>,
}

impl Face<'_> {
    fn read(&self, rounds: CellRounds<'_>) -> geom_brep::props::quad::CellsRun {
        let nv = 2 * SPANS + 1;
        let (eu, ev, rows, cols): (Vec<f64>, Vec<f64>, Vec<usize>, Vec<usize>) = match self.tile {
            None => (
                self.band.eu.clone(),
                self.band.ev.clone(),
                (0..nv).collect(),
                (0..nv).collect(),
            ),
            Some((i, j)) => (
                vec![self.band.eu[i], self.band.eu[i + 1]],
                vec![self.band.ev[j], self.band.ev[j + 1]],
                (2 * i..=2 * i + 2).collect(),
                (2 * j..=2 * j + 2).collect(),
            ),
        };
        let (ku, kv) = (c0_knots(&eu), c0_knots(&ev));
        let (mut cp, mut w) = (Vec::new(), Vec::new());
        for &a in &rows {
            for &b in &cols {
                let c = self.band.cp[a * nv + b];
                cp.push(p(c[0], c[1], c[2]));
                w.push(self.band.w[a * nv + b]);
            }
        }
        let rect = (eu[0], *eu.last().unwrap(), ev[0], *ev.last().unwrap());
        nurbs_patch_face_cells::<f64>(
            &patch_net(&ku, &kv, &cp, &w),
            rect,
            1.0,
            0.0,
            crate::shared::tol::band(),
            rounds,
        )
        .expect("the patch has an enclosure")
    }
}

/// Where a walk stopped, what it spent, and the surface's enclosures.
#[derive(Debug)]
struct Walked {
    met: bool,
    spent: usize,
    flux: Interval,
    area: Interval,
}

/// **The walk over `faces`** to a resolution of `len` (m, mean boundary
/// displacement over the whole surface) within `budget`.
fn walk(faces: &[Face<'_>], len: f64, budget: usize) -> Walked {
    // Each cell: (kept, last).
    let mut cells: Vec<Vec<(CellRead, CellRead)>> = Vec::new();
    let mut area = Interval::zero();
    let mut rest = Interval::zero();
    let mut spent = 0usize;
    for face in faces {
        let read = face.read(CellRounds::Every(0));
        area = area + read.area.expect("a read of every cell reads the area");
        rest = rest + read.rest;
        let held: Vec<(CellRead, CellRead)> = read
            .cells
            .into_iter()
            .map(|c| {
                let c = c.expect("round 0 reads every cell");
                spent += c.spent;
                (c, c)
            })
            .collect();
        cells.push(held);
    }
    let flux_of = |cells: &[Vec<(CellRead, CellRead)>]| {
        cells
            .iter()
            .flatten()
            .fold(rest, |flux, (kept, _)| flux + kept.flux)
    };
    loop {
        let flux = flux_of(&cells);
        if mean_boundary_displacement(flux, area).unwrap() <= len {
            return Walked {
                met: true,
                spent,
                flux,
                area,
            };
        }
        let mut open: Vec<(f64, usize, usize, usize)> = cells
            .iter()
            .enumerate()
            .flat_map(|(f, face)| {
                face.iter()
                    .enumerate()
                    .filter(|(_, (_, last))| !last.at_floor())
                    .map(move |(c, (_, last))| {
                        (
                            yield_rank(last.removable, last.next_cost),
                            last.next_cost,
                            f,
                            c,
                        )
                    })
            })
            .collect();
        open.sort_by(|a, b| b.0.total_cmp(&a.0));
        let ranked: Vec<(f64, usize)> = open.iter().map(|&(y, cost, _, _)| (y, cost)).collect();
        let (end, _) = batch_end(&ranked, spent, budget.saturating_sub(spent));
        if end == 0 {
            return Walked {
                met: false,
                spent,
                flux,
                area,
            };
        }
        let mut asked: Vec<Vec<Option<usize>>> =
            cells.iter().map(|face| vec![None; face.len()]).collect();
        for &(_, _, f, c) in &open[..end] {
            asked[f][c] = Some(cells[f][c].1.round + 1);
        }
        for (f, rounds) in asked.iter().enumerate() {
            if rounds.iter().all(Option::is_none) {
                continue;
            }
            let read = faces[f].read(CellRounds::Each(rounds));
            for (held, new) in cells[f].iter_mut().zip(read.cells) {
                if let Some(new) = new {
                    spent += new.spent;
                    held.1 = new;
                    if narrower(new.flux, held.0.flux) {
                        held.0 = new;
                    }
                }
            }
        }
    }
}

/// The two bands whole, and as their 162 tiles, walked alike.
fn whole_and_tiles(bands: &[Band], len: f64, budget: usize) -> (Walked, Walked) {
    let whole: Vec<Face<'_>> = bands.iter().map(|band| Face { band, tile: None }).collect();
    let tiles: Vec<Face<'_>> = bands
        .iter()
        .flat_map(|band| {
            (0..SPANS).flat_map(move |i| {
                (0..SPANS).map(move |j| Face {
                    band,
                    tile: Some((i, j)),
                })
            })
        })
        .collect();
    assert_eq!(tiles.len(), 162, "two bands of 9 × 9 spans");
    (walk(&whole, len, budget), walk(&tiles, len, budget))
}

/// Both walks hold the closed form, spend the same and reach the same
/// width; `what` names the target.
fn assert_alike(whole: &Walked, tiles: &Walked, what: &str) {
    let flux = 1.5 * PI * PI * MINOR * MINOR * R;
    let area = PI * PI * MINOR * R;
    for (name, walked) in [("whole", whole), ("tiles", tiles)] {
        assert!(
            walked.flux.is_certified()
                && (walked.flux.contains(flux) || walked.flux.contains(-flux)),
            "{what}, {name}: the flux {:?} misses ±{flux}",
            walked.flux
        );
        assert!(
            walked.area.contains(area),
            "{what}, {name}: the area {:?} misses {area}",
            walked.area
        );
    }
    assert_eq!(
        (whole.met, whole.spent),
        (tiles.met, tiles.spent),
        "{what}: the whole bands and their tiles stop alike for the same work: \
         whole {whole:?}, tiles {tiles:?}"
    );
    let (a, b) = (whole.flux.width(), tiles.flux.width());
    assert!(
        (a - b).abs() <= 1e-6 * b,
        "{what}: the whole bands' flux width {a:e} is not their tiles' {b:e}"
    );
}

/// **At the default target, 1.024 µm, both meet it alike.**
#[test]
fn the_conic_torus_whole_and_as_tiles_meets_its_target_for_the_same_work() {
    let bands = [band(-FRAC_PI_2), band(FRAC_PI_2)];
    let (whole, tiles) = whole_and_tiles(&bands, 1.024e-6, KERNEL_QUESTION_WORK);
    assert!(whole.met, "the target is met: {whole:?}");
    assert_alike(&whole, &tiles, "at 1.024 µm");
}

/// **At a target it cannot meet, both stop at the budget alike**, with
/// the same bracket.
#[test]
fn the_conic_torus_whole_and_as_tiles_stops_at_its_budget_for_the_same_work() {
    let bands = [band(-FRAC_PI_2), band(FRAC_PI_2)];
    let (whole, tiles) = whole_and_tiles(&bands, 1e-12, 4_000_000);
    assert!(
        !whole.met,
        "a picometre is not met within the budget: {whole:?}"
    );
    assert_alike(&whole, &tiles, "at 1 pm");
}
