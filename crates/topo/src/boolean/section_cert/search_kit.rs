//! The section certificate's test kit shared by its rows and its
//! counterexample searches: the run's band, the searches' draws, and the
//! surfaces the region-clearance rows place on a [`Placed`] frame
//! (`section_cert_tangency_clear_rows.rs`,
//! `section_cert_tangent_circle_clear_rows.rs`), with the guard's
//! classifier read both of them take.

#![allow(clippy::unwrap_used)]

use geom::Surface;
use geom_brep::ExtentBall;
use geom_core::test_support::Placed;
use geom_core::{Band, Point3, Tol, Vec3};
use test_utils::fuzz::Rng;

/// The run's linear band.
pub(in crate::boolean) fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A uniformly random unit vector.
pub(super) fn unit_vec(rng: &mut Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        );
        let n = v.norm();
        if n > 0.2 && n < 1.0 {
            return v / n;
        }
    }
}

/// An offset from a margin's zero, relative, either sign: half the
/// draws log-uniform in `[0.03, 0.5]`, which a trace resolves, half in
/// `[1e-12, 0.5]`, into the band and through it.
pub(super) fn offset(rng: &mut Rng) -> f64 {
    let floor = if rng.unit() < 0.5 { 0.03f64 } else { 1e-12 };
    let m = (rng.range(floor.ln(), 0.5f64.ln())).exp();
    if rng.unit() < 0.5 { m } else { -m }
}

/// Whether every witness can take a component of its own from its
/// `candidates`, no two the same (augmenting paths).
pub(super) fn matched(candidates: &[Vec<usize>]) -> bool {
    fn augment(
        w: usize,
        candidates: &[Vec<usize>],
        owner: &mut std::collections::BTreeMap<usize, usize>,
        tried: &mut Vec<usize>,
    ) -> bool {
        for &c in &candidates[w] {
            if tried.contains(&c) {
                continue;
            }
            tried.push(c);
            let free = match owner.get(&c) {
                None => true,
                Some(&other) => augment(other, candidates, owner, tried),
            };
            if free {
                owner.insert(c, w);
                return true;
            }
        }
        false
    }
    let mut owner = std::collections::BTreeMap::new();
    (0..candidates.len()).all(|w| augment(w, candidates, &mut owner, &mut Vec::new()))
}

/// The root of `x`'s set in a union-find forest over a trace's cells,
/// halving the path on the way.
pub(super) fn find(parent: &mut [usize], mut x: usize) -> usize {
    while parent[x] != x {
        parent[x] = parent[parent[x]];
        x = parent[x];
    }
    x
}

/// Joins the sets of cells `x` and `y`.
pub(super) fn join(parent: &mut [usize], x: usize, y: usize) {
    let (x, y) = (find(parent, x), find(parent, y));
    parent[x] = y;
}

/// Each active cell's component, numbered in cell order, and how many
/// there are.
pub(super) fn label(parent: &mut [usize], active: &[bool]) -> (Vec<Option<usize>>, usize) {
    let mut index = std::collections::BTreeMap::new();
    let comp = (0..active.len())
        .map(|k| {
            active[k].then(|| {
                let root = find(parent, k);
                let next = index.len();
                *index.entry(root).or_insert(next)
            })
        })
        .collect();
    (comp, index.len())
}

/// The components crossing the cells within `reach` of cell `(i, j)` on
/// a chart of `nu` columns, periodic, and `nv` rows (cell `j·nu + i`),
/// the rows periodic too where `wrap` is set.
pub(super) fn near_cells(
    comp: &[Option<usize>],
    (nu, nv): (usize, usize),
    (i, j): (isize, isize),
    reach: isize,
    wrap: bool,
) -> Vec<usize> {
    let mut out = Vec::new();
    for dj in -reach..=reach {
        let jj = j + dj;
        let jj = if wrap {
            jj.rem_euclid(nv as isize)
        } else if (0..nv as isize).contains(&jj) {
            jj
        } else {
            continue;
        };
        for di in -reach..=reach {
            let ii = (i + di).rem_euclid(nu as isize);
            if let Some(c) = comp[jj as usize * nu + ii as usize]
                && !out.contains(&c)
            {
                out.push(c);
            }
        }
    }
    out
}

/// **A refusal at the region's boundary**: the section value's sweep
/// reading a meeting's side of the ball it reads over within the band of
/// that ball's sphere, on a cut row (`geom_brep::RulingRead::Cut`), the monotone test a
/// cut leaf takes against the ball (`geom_brep::RulingRead::Monotone`) or a branch
/// cell's side of it (`geom_brep::RulingRead::Branch`), each with its `Straddle`.
/// The region is a fixture of the search or row that reads it, not of
/// the pose, so no distance measured from the carriers' degeneracies
/// bounds such a refusal.
pub(super) fn region_cut(row: geom_core::Predicate) -> bool {
    use geom_brep::RulingRead as R;
    matches!(
        <R as geom_core::Decision>::of(row),
        Some(
            R::Cut
                | R::CutStraddle
                | R::Monotone
                | R::MonotoneStraddle
                | R::Branch
                | R::BranchStraddle
        )
    )
}

/// A point from three literals.
pub(super) fn p(x: f64, y: f64, z: f64) -> Point3<f64> {
    Point3::new(x, y, z)
}

/// The frame at `origin` about `axis`, both placed by `at`, its `u_ref`
/// the axis's own orthonormal basis vector.
pub(super) fn frame(at: Placed, origin: Point3<f64>, axis: Vec3<f64>) -> geom::Frame<f64> {
    let axis = at.vec(axis.normalize());
    geom::Frame::new(at.point(origin), axis, axis.orthonormal_basis().0)
}

/// The plane through `origin` normal to `normal`.
pub(super) fn plane(at: Placed, origin: Point3<f64>, normal: Vec3<f64>) -> Surface<f64> {
    Surface::Plane {
        frame: frame(at, origin, normal),
    }
}

/// The cylinder of radius `r` about the line through `origin` along
/// `axis`.
pub(super) fn wall(at: Placed, origin: Point3<f64>, axis: Vec3<f64>, r: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: frame(at, origin, axis),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

/// The double cone of half-angle `alpha`, its apex at `apex`, about
/// `axis`.
pub(super) fn cone(at: Placed, apex: Point3<f64>, axis: Vec3<f64>, alpha: f64) -> Surface<f64> {
    Surface::Cone(geom::Cone::at_apex(
        frame(at, apex, axis),
        geom::ConeSlope::fixture_half_angle(alpha),
    ))
}

/// The sphere of radius `r` about `centre`.
pub(super) fn sphere(at: Placed, centre: Point3<f64>, r: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: frame(at, centre, Vec3::unit_z()),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

/// The ring torus about `centre` and `axis`, core radius `big_r`, tube
/// radius `r`.
pub(super) fn torus(
    at: Placed,
    centre: Point3<f64>,
    axis: Vec3<f64>,
    big_r: f64,
    r: f64,
) -> Surface<f64> {
    Surface::Torus {
        frame: frame(at, centre, axis),
        ring: geom::RingTorus::fixture(big_r, r, geom_core::Tol::witness()),
    }
}

/// **The guard's reading of `f` against `g` over `region` through the
/// section certificate's classifier** ([`super::classify`]), as the
/// boolean asks a pair the section table does not hold.
pub(super) fn classified(
    f: &Surface<f64>,
    g: &Surface<f64>,
    region: ExtentBall<f64>,
) -> super::Section<f64> {
    super::classify(
        f,
        g,
        &geom_brep::Reach::Ball(region),
        Some(region),
        Some(geom_brep::SsiLane::marched()),
        band(),
    )
}
