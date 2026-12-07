PR 8617 reviewer — the two constructions, as my probe called them (a standalone crate with path deps on mesh, geom, geom-core, geom-brep[read-pins-testing], topo[test-support], sweep[test-support], profile[test-support]; release, workspace profile's debug-assertions on). Both share this preamble; the revolve axis is the sketch's y axis, so the tube's core circle lies in the x–z plane and y is axial.

```rust
use geom_core::{Point2, Tol, Vec2};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::Body;

fn tol() -> Tol { Tol::witness() }

/// The two-arc circle of radius `small` at `big` from the axis, revolved a full turn about y.
fn torus(big: f64, small: f64) -> Body<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(big, -small), 1.0),
        (Point2::new(big, small), 1.0),
    ]);
    let p = Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()).unwrap();
    let axis = RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
    revolve(&p, axis, Revolution::Full, tol()).unwrap().body.into_body()
}

/// `torus(big, small)` less the brick, as a plain body.
fn less(big: f64, small: f64, x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Body<f64> {
    let fin = |b: Body<f64>| sweep::test_support::finished("b", b, tol());
    let a = fin(torus(big, small));
    let b = fin(sweep::test_support::brick::<f64>(x, y, z, tol()));
    topo::boolean::subtract(&a, &b, tol())
        .expect("the boolean builds")
        .body()
        .expect("a body")
        .body
        .clone()
        .into_body()
}
```

(a) The public-door row. The brick's x floor was computed as `3.7 * 0.05 + 0.011` (0.196 to the digits I quoted; write it that way to get my bits).
```rust
let body = less(10.0, 0.05, (3.7 * 0.05 + 0.011, 50.0), (-50.0, 50.0), (-50.0, 50.0));
let m = mesh::tessellate(&body, 3.0, tol());   // head: Ok, 92 triangles (80 torus, 12 plane), check_mesh Ok
let m = mesh::tessellate(&body, 0.3, tol());   // head: Ok, 172 triangles (160 torus, 12 plane), check_mesh Ok
```
Measured on head c8d0b607be, per δ = k·0.05 for k in 60, 6, 2, 0.6, 0.2, 0.06, 0.02, 0.006; I quote only the two I diffed: δ 3 → 92, δ 0.3 (the f64 `6.0 * 0.05`, printed 3.0000000000000004e-1) → 172. On main tip 4371c8b748 (flat read; not the merge base): δ 3 → `FoldedTriangle` on a Torus face, δ 0.3 → 384 triangles. Three siblings behave the same way and are spare witnesses: `intersect` with the same brick (head 76 / 172; main tip FoldedTriangle / 356); brick z ∈ (0.37·0.05, 50) with x, y ∈ (−50, 50): `intersect` head 76 / 172, main tip FoldedTriangle / 364; `subtract` head 108 / 188, main tip 432 / 400 (meshes on both).

(b) The body that refuses on both reads. Extents were computed as `(0.4 * s, 50.0), (-0.23 * s, 50.0), (0.13 * s, 50.0)` with `s = 0.5`:
```rust
let body = less(10.0, 0.5, (0.4 * 0.5, 50.0), (-0.23 * 0.5, 50.0), (0.13 * 0.5, 50.0));
// x ∈ (0.2, 50), y ∈ (−0.115, 50), z ∈ (0.065, 50)
mesh::tessellate(&body, 30.0, tol());  // Err(FoldedTriangle { face }) on a Torus face — head and main tip alike
mesh::tessellate(&body, 3.0, tol());   // the same
mesh::tessellate(&body, 1.0, tol());   // Ok, 198 triangles (182 torus, 16 plane), closed, on both
// and Ok at 0.3, 0.1, 0.03, 0.01, 0.003: 334, 562, 1896, 5252, 16558 on both
```
What I did NOT capture: the `FaceKey`. My probe printed only the kind of `face` in the error (`Torus`); read the key off the error's `face` field. I also did not diagnose it: whether the triangles there are folded in fact, a tie, or a sound triangle the corner read misreads at δ ≥ 6× the tube radius is unmeasured, so file it as a refusal with its cause open, not as a misread. The `intersect` of the same pair meshes at every δ on both (head 32 triangles at δ 30 and 3).

Ask 2: kept. The probe source and the mutant script (a Python edit of validate.rs, trimmed.rs and join.rs keyed on `FOLD_MUTANT`, with `FOLD_TRACE`) are in this container's scratch directory, unpushed, with the release target directory beside them. Two cautions for the delta read: the script matches the current text of `folded` and `wound_against` by string, so it will need re-fitting to the fixed read (expected, since the allowance changes exactly those lines); and this container is reclaimed when idle, so if the fix takes long the builds (about 14 minutes for mesh's tests, 13 for sweep's) are paid again. Send the frozen SHA when it is ready.
