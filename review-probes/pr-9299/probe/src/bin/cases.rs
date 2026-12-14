use probe::*;
use mesh::{read_bounds, Mesh, FacePatch};
use geom_core::Point3;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn show(name: &str, m: &Mesh) {
    let r = catch_unwind(AssertUnwindSafe(|| read_bounds(m).map(|_| ())));
    match r { Ok(Ok(())) => println!("{name}: PASS"), Ok(Err(e)) => println!("{name}: REFUSE {e}"), Err(_) => println!("{name}: PANIC") }
}
fn tr(t: &[T], d: P) -> Vec<T> { t.iter().map(|x| x.map(|p| [p[0] + d[0], p[1] + d[1], p[2] + d[2]])).collect() }
fn sc(t: &[T], s: f64) -> Vec<T> { t.iter().map(|x| x.map(|p| [p[0] * s, p[1] * s, p[2] * s])).collect() }
fn main() {
    let unit = cube([0.0; 3], [1.0; 3]);
    show("empty mesh", &Mesh { positions: vec![], patches: vec![], boundaries: vec![], chordal: 0.25 });
    show("patch with no triangles", &mesh_of(&[(1, vec![])]));
    show("one triangle", &mesh_of(&[(1, vec![[[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]])]));
    show("only no-area triangles (a,b,a)", &mesh_of(&[(1, vec![[[0.0; 3], [1.0, 0.0, 0.0], [0.0; 3]]])]));
    show("collinear pair on one line", &mesh_of(&[(1, vec![[[0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]], [[0.0; 3], [2.0, 0.0, 0.0], [1.0, 0.0, 0.0]]])]));
    // cavity
    let mut inner = cube([0.25; 3], [0.75; 3]); flip(&mut inner);
    let mut both = unit.clone(); both.extend(inner.clone());
    show("box with inward cavity", &mesh_of(&[(1, both.clone())]));
    show("cavity alone (inward box)", &mesh_of(&[(1, inner.clone())]));
    // cavity touching outer wall: at a corner, along an edge, on a face area
    let mut c = cube([0.0; 3], [0.5; 3]); flip(&mut c); let mut m = unit.clone(); m.extend(c);
    show("cavity sharing a corner region (coplanar faces overlap) with outer", &mesh_of(&[(1, m)]));
    let mut c = cube([0.25, 0.25, 0.5], [0.75, 0.75, 1.0]); flip(&mut c); let mut m = unit.clone(); m.extend(c);
    show("cavity whose top lies in the outer top (open pocket by double sheet)", &mesh_of(&[(1, m)]));
    // cavity inside cavity (outward island in cavity)
    let mut m = both.clone(); m.extend(cube([0.4; 3], [0.6; 3]));
    show("island inside cavity", &mesh_of(&[(1, m)]));
    let mut m = both.clone(); let mut isl = cube([0.4; 3], [0.6; 3]); flip(&mut isl); m.extend(isl);
    show("inward island inside cavity (winds -1)", &mesh_of(&[(1, m)]));
    // two components sharing an area of a plane (face to face boxes)
    let mut m = unit.clone(); m.extend(cube([1.0, 0.0, 0.0], [2.0, 1.0, 1.0]));
    show("two boxes face to face (same diagonals)", &mesh_of(&[(1, m)]));
    let mut m = unit.clone(); m.extend(cube([1.0, 0.25, 0.25], [2.0, 0.75, 0.75]));
    show("two boxes sharing part of a face", &mesh_of(&[(1, m)]));
    // -0 vs +0
    let neg: Vec<T> = unit.iter().enumerate().map(|(i, t)| if i % 2 == 0 { t.map(|p| p.map(|c| if c == 0.0 { -0.0 } else { c })) } else { *t }).collect();
    show("box with -0 on alternate triangles", &mesh_of(&[(1, neg)]));
    // f64 finite, f32 infinite; f64 tiny -> 0 collapses box
    show("coords 1e39", &mesh_of(&[(1, sc(&unit, 1e39))]));
    show("coords 3.4028235e38 (f32 max)", &mesh_of(&[(1, sc(&unit, 3.4028235e38))]));
    show("coords 3.40282357e38 (rounds to max or inf?)", &mesh_of(&[(1, sc(&unit, 3.40282357e38))]));
    show("box of size 1e-46 (collapses to a point in f32)", &mesh_of(&[(1, sc(&unit, 1e-46))]));
    show("box of size 1.4e-45 (min subnormal)", &mesh_of(&[(1, sc(&unit, 1.4e-45))]));
    // overlapping coplanar at tiny/huge scale: report values
    let mut dbl = unit.clone(); dbl.extend(unit.clone());
    for s in [1.0, 1e-38, 1.4e-45, 1e30, 3e38] { show(&format!("box twice at scale {s:e}"), &mesh_of(&[(1, sc(&dbl, s))])); }
    let mut x = unit.clone(); x.extend(cube([0.5, 0.25, 0.25], [1.5, 0.75, 1.25]));
    for s in [1.0, 1e-38, 1.4e-45 * 8.0, 1e30, 1e38] { show(&format!("crossing boxes at scale {s:e}"), &mesh_of(&[(1, sc(&x, s))])); }
    // squares twice each way (c alone) at scales
    let sq: Vec<T> = vec![[[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], [[0.0; 3], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]]];
    for s in [1.0, 1.4e-45, 1e-30, 3e38] { show(&format!("triangle both ways at scale {s:e}"), &mesh_of(&[(1, sc(&sq, s))])); }
    // partial coplanar overlap, sliver overlap
    let a: Vec<T> = vec![[[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], [[0.0; 3], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]]];
    let mut m = a.clone(); m.extend(tr(&a, [0.5, 0.0, 0.0])); show("two double-triangles overlapping in part (coplanar)", &mesh_of(&[(1, m)]));
    // known-answer report: box in box named faces; two solids order
    let mut m2 = vec![(1u64, unit.clone()), (1u64, cube([0.25; 3], [0.75; 3]))];
    show("box in box, patches 1,2 (expect winds 2, face of inner)", &mesh_of(&m2));
    m2.reverse(); show("same, patch order reversed", &mesh_of(&m2));
    // bad index in a later solid vs winding failure in an earlier solid
    let mut bad = mesh_of(&[(1, { let mut u = unit.clone(); flip(&mut u); u }), (2, unit.clone())]);
    bad.patches[1].triangles[0][0] = 9999;
    show("solid 1 inside out, solid 2 corrupt index (which is named?)", &bad);
    // NaN position unreferenced / referenced
    let mut nanm = mesh_of(&[(1, unit.clone())]); nanm.positions.push(Point3::new(f64::NAN, 0.0, 0.0));
    show("unreferenced NaN position", &nanm);
    // many patches of same face etc: patch with zero triangles and solid different
    let mut e = mesh_of(&[(1, unit.clone())]); e.patches.push(FacePatch { face: e.patches[0].face, solid: solid(7), triangles: vec![] });
    show("extra empty patch of another solid", &e);
    // huge-coordinate thin crossing: two boxes crossing by one ulp at 1e30
    let big = 1e30f32 as f64; let ulp = (f32::from_bits((1e30f32).to_bits() + 1) as f64) - big;
    let mut m = cube([0.0; 3], [big; 3]); m.extend(cube([big - ulp, 0.0, 0.0], [2.0 * big, big, big]));
    show("boxes overlapping by one f32 ulp at 1e30", &mesh_of(&[(1, m)]));
    let mut m = cube([0.0; 3], [big; 3]); m.extend(cube([big, big, 0.0], [2.0 * big, 2.0 * big, big]));
    show("boxes touching along an edge at 1e30", &mesh_of(&[(1, m)]));
    // tiny-area crossing: needle tet through a box face
    let needle = tet([[0.5, 0.5, 0.5], [0.5 + 1e-6, 0.5, 0.5], [0.5, 0.5 + 1e-6, 0.5], [0.5, 0.5, 1.5]]).unwrap();
    let mut m = unit.clone(); m.extend(needle); show("needle tet piercing the top", &mesh_of(&[(1, m)]));
}
