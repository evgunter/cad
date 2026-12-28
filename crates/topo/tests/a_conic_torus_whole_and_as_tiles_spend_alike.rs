//! **A measurement spends what its geometry asks, never what its cut
//! into faces does** (`docs/DESIGN.md` `[tolerance.measure]`): the 9×9
//! conic quarter torus, read as its two half-band patches whole and as
//! their 162 one-span tiles, stops at the same enclosure for the same
//! work, at a resolution it meets and at a budget it outruns.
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
//! **The walk** is `topo`'s own (`test_support::walk_cell_faces`): every
//! cell's round 0 is the reading, then the resolution walk's steps, each
//! a widest-first batch admitted against the question's budget, each
//! cell keeping its narrowest read, until the resolution, read over the
//! surface as a whole, is met or no batch fits. A finished body never
//! holds a multi-span C⁰ face (the import splits it), so the faces are
//! handed to the walk as their lanes' cell readers rather than through a
//! door.
//!
//! **The boundary defect** a face states pads its flux once, outside its
//! cells (its rest). The second pair of rows states one: each band's
//! defect `D`, each tile the share of `D` its sides on the band's
//! boundary carry, so a tile's own rest is compared with its band's.
//!
//! **The oracle** is the closed form: the caps lie in planes through the
//! torus axis, so the tube's flux about the origin is three times the
//! quarter torus's volume, `3·π²r²R/2`, and its area is `π²rR`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_brep::props::PropsError;
use geom_brep::props::quad::{
    CellRounds, CellsRun, KERNEL_QUESTION_WORK, PatchNet, nurbs_patch_face_cells,
};
use geom_core::interval::certification::Certification;
use geom_core::spline::KnotVector;
use geom_core::{Band as TolBand, Interval, Tol};
use topo::test_support::{CellReader, CellWalk, walk_cell_faces};

const R: f64 = 24.0;
const MINOR: f64 = 6.0;
const SPANS: usize = 9;
/// The boundary defect a band states in the defect rows (m²).
const DEFECT: f64 = 1e-5;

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
/// on its own knots, read through the lane's cell door, stating
/// `defect` of boundary.
struct Face<'b> {
    band: &'b Band,
    tile: Option<(usize, usize)>,
    defect: f64,
}

impl Face<'_> {
    fn read(&self, rounds: CellRounds<'_>) -> Result<CellsRun, PropsError> {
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
                cp.push(c.map(Interval::point));
                w.push(self.band.w[a * nv + b]);
            }
        }
        let rect = (eu[0], *eu.last().unwrap(), ev[0], *ev.last().unwrap());
        nurbs_patch_face_cells::<f64>(
            &PatchNet::new(&ku, &kv, &cp, &w).unwrap(),
            rect,
            1.0,
            self.defect,
            TolBand::linear(Tol::witness()).unwrap(),
            rounds,
        )
    }
}

/// **`topo`'s walk over `faces`** to a resolution of `len` (m, mean
/// boundary displacement over the whole surface) within `budget` past
/// the reading.
fn walk(faces: &[Face<'_>], len: f64, budget: usize) -> CellWalk {
    let readers: Vec<_> = faces
        .iter()
        .map(|face| move |rounds: CellRounds<'_>| face.read(rounds))
        .collect();
    let readers: Vec<&CellReader<'_>> = readers.iter().map(|r| r as &CellReader<'_>).collect();
    walk_cell_faces(&readers, len, budget).expect("every face reads")
}

/// The faces' rests summed: each face's boundary-defect pad.
fn rest(faces: &[Face<'_>]) -> Interval {
    faces.iter().fold(Interval::zero(), |sum, face| {
        sum + face.read(CellRounds::Every(0)).unwrap().rest
    })
}

/// The share of its band's boundary a tile's sides carry.
#[allow(clippy::cast_precision_loss)]
fn boundary_share((i, j): (usize, usize)) -> f64 {
    let sides = [i == 0, i + 1 == SPANS, j == 0, j + 1 == SPANS]
        .into_iter()
        .filter(|&s| s)
        .count();
    sides as f64 / (4 * SPANS) as f64
}

/// The two bands whole, and as their 162 tiles, each stating its share
/// of `defect` per band.
fn faces(bands: &[Band], defect: f64) -> (Vec<Face<'_>>, Vec<Face<'_>>) {
    let whole: Vec<Face<'_>> = bands
        .iter()
        .map(|band| Face {
            band,
            tile: None,
            defect,
        })
        .collect();
    let tiles: Vec<Face<'_>> = bands
        .iter()
        .flat_map(|band| {
            (0..SPANS).flat_map(move |i| {
                (0..SPANS).map(move |j| Face {
                    band,
                    tile: Some((i, j)),
                    defect: defect * boundary_share((i, j)),
                })
            })
        })
        .collect();
    assert_eq!(tiles.len(), 162, "two bands of 9 × 9 spans");
    (whole, tiles)
}

/// The two bands whole, and as their 162 tiles, walked alike.
fn whole_and_tiles(bands: &[Band], defect: f64, len: f64, budget: usize) -> (CellWalk, CellWalk) {
    let (whole, tiles) = faces(bands, defect);
    (walk(&whole, len, budget), walk(&tiles, len, budget))
}

/// Both walks hold the closed form, spend the same and reach the same
/// width; `what` names the target.
fn assert_alike(whole: &CellWalk, tiles: &CellWalk, what: &str) {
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
    // A width that is itself near the flux's rounding agrees to that.
    assert!(
        (a - b).abs() <= 1e-6 * b + 1e-13 * flux,
        "{what}: the whole bands' flux width {a:e} is not their tiles' {b:e}"
    );
}

/// **At the default target, 1.024 µm, both meet it alike.**
#[test]
fn the_conic_torus_whole_and_as_tiles_meets_its_target_for_the_same_work() {
    let bands = [band(-FRAC_PI_2), band(FRAC_PI_2)];
    let (whole, tiles) = whole_and_tiles(&bands, 0.0, 1.024e-6, KERNEL_QUESTION_WORK);
    assert!(whole.met, "the target is met: {whole:?}");
    assert_alike(&whole, &tiles, "at 1.024 µm");
}

/// **At a budget that a target outruns, both stop alike**, with the same
/// bracket: a picometre takes 5.7e5 of work, the reading included.
#[test]
fn the_conic_torus_whole_and_as_tiles_stops_at_its_budget_for_the_same_work() {
    let bands = [band(-FRAC_PI_2), band(FRAC_PI_2)];
    let (whole, tiles) = whole_and_tiles(&bands, 0.0, 1e-12, 200_000);
    assert!(
        !whole.met,
        "a picometre is not met within the budget: {whole:?}"
    );
    assert_alike(&whole, &tiles, "at 1 pm");
}

/// **A stated boundary defect pads each face once**: the tiles' rests,
/// each its own share of its band's defect over its own position bound,
/// sum to no more than the bands' own (measured: ±7.46e-4 against
/// ±1.21e-3), and the walks meet the target alike, holding the closed
/// form, the tiles no wider.
#[test]
fn the_conic_torus_whole_and_as_tiles_meets_its_target_alike_under_a_boundary_defect() {
    let bands = [band(-FRAC_PI_2), band(FRAC_PI_2)];
    let (whole_faces, tile_faces) = faces(&bands, DEFECT);
    let (whole_rest, tile_rest) = (rest(&whole_faces), rest(&tile_faces));
    assert!(
        whole_rest.width() > 0.0 && tile_rest.width() > 0.0,
        "a stated defect pads: whole {whole_rest:?}, tiles {tile_rest:?}"
    );
    assert!(
        tile_rest.width() <= whole_rest.width(),
        "a tile's position bound is at most its band's, so its share pads no more: \
         whole {whole_rest:?}, tiles {tile_rest:?}"
    );
    let (whole, tiles) = whole_and_tiles(&bands, DEFECT, 1.024e-6, KERNEL_QUESTION_WORK);
    assert!(
        whole.met && tiles.met,
        "the target is met: {whole:?}, {tiles:?}"
    );
    for (name, walked) in [("whole", &whole), ("tiles", &tiles)] {
        let flux = 1.5 * PI * PI * MINOR * MINOR * R;
        assert!(
            walked.flux.contains(-flux) && walked.area.contains(PI * PI * MINOR * R),
            "{name}: {walked:?} holds the closed form"
        );
    }
    assert!(
        tiles.flux.width() <= whole.flux.width(),
        "the tiles' narrower rests leave them no wider: {whole:?}, {tiles:?}"
    );
}
