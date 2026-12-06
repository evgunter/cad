//! **PROBE: does the coplanar merge flatten an interior drift past ε?**
//! (`work/topo/a-merge-flattens-interior-vertices-it-never-re-reads.md`.)
//!
//! A terraced top: an `m`-gon prism whose top cap is inset level by
//! level (each level a concentric `m`-gon at its own height), so the top
//! is the seed cap at the centre, rings of `m` planar trapezoid bands,
//! and an outer flat ring. Each band's plane differs from its radial
//! neighbour's by a slope step `δ` and from its sectorial neighbour's by
//! the turn `2π/m`, so every adjacent pair sits close to the zero band
//! while the levels' heights add up past ε. The seed cap is the arena's
//! first face, so it is the merged group's kept description.
//!
//! Run: `cargo nextest run -p topo --run-ignored only -E
//! 'test(/merge_flatten_probe_/)' --no-capture` (prefix
//! `CAD_TOLERANCE_EPS=1e-6` / `1e-12` for the other rows). Each scene
//! prints one `PROBE` line per measurement; the rows are `#[ignore]`d
//! because they report rather than assert.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_precision_loss,
    clippy::too_many_lines,
    clippy::print_stderr
)]

use std::collections::BTreeMap;

use geom_core::{Point3, Tol};
use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
use topo::test_support::{
    FaceGeometry, describe_as_intersections, identity_map, line, plane, prism_ops,
};
use topo::{Body, FaceKey, VertexKey};

/// The terraced body and what the probe reads against it.
struct Terrace {
    body: Body<f64>,
    /// Every top face (seed cap and bands) with its corners.
    top: BTreeMap<FaceKey, Vec<Point3<f64>>>,
    /// The levels' outer rim (the merged face's boundary, if all merge).
    rim: Vec<Point3<f64>>,
}

fn polygon(m: usize, r: f64, z: f64) -> Vec<Point3<f64>> {
    (0..m)
        .map(|i| {
            let t = core::f64::consts::TAU * i as f64 / m as f64;
            Point3::new(r * t.cos(), r * t.sin(), z)
        })
        .collect()
}

/// An `m`-gon prism from `z = -1` up to `levels[0]`'s height, its top
/// inset through every further level (radius, height), outermost first.
fn terrace(m: usize, levels: &[(f64, f64)], tol: Tol) -> Terrace {
    let (r0, z0) = levels[0];
    let outer = polygon(m, r0, z0);
    let profile: Vec<(f64, f64)> = outer.iter().map(|p| (p.x, p.y)).collect();
    let mut body = Body::<f64>::new();
    let ops = prism_ops(
        &mut body,
        &profile,
        (-1.0, z0),
        identity_map,
        FaceGeometry::Certified,
        tol,
    );
    let seed = ops.seed.face;
    let mut cur_v: Vec<VertexKey> = ops.struts.iter().map(|s| s.vertex).collect();
    let mut cur_p = outer.clone();
    let mut top = BTreeMap::new();
    for &(r, z) in &levels[1..] {
        let q = polygon(m, r, z);
        let mut struts = Vec::new();
        for i in 0..m {
            let at = body
                .find_half_edge(seed, cur_v[i], cur_v[(i + 1) % m])
                .expect("the cap's rim half-edge");
            struts.push(
                body.mev(
                    MevSite::Fan { he1: at, he2: at },
                    q[i],
                    line(cur_p[i], q[i]),
                    tol,
                )
                .unwrap(),
            );
        }
        let mut first_he_plus = None;
        for i in 0..m {
            let j = (i + 1) % m;
            let he2 = if i < m - 1 {
                struts[j].he_minus
            } else {
                first_he_plus.unwrap()
            };
            let corners = vec![cur_p[i], cur_p[j], q[j], q[i]];
            let f = body
                .mef(
                    MefSite::Chords {
                        he1: struts[i].he_minus,
                        he2,
                    },
                    line(q[i], q[j]),
                    FaceSurface::New {
                        surface: plane(&corners, tol),
                        sense: true,
                    },
                    tol,
                )
                .unwrap();
            if i == 0 {
                first_he_plus = Some(f.he_plus);
            }
            top.insert(f.face, corners);
        }
        cur_v = struts.iter().map(|s| s.vertex).collect();
        cur_p = q;
    }
    // The seed cap rests on the innermost level, at its height.
    body.set_face_surface(
        seed,
        FaceSurface::New {
            surface: plane(&cur_p, tol),
            sense: true,
        },
    )
    .unwrap();
    top.insert(seed, cur_p);
    describe_as_intersections(&mut body, tol);
    Terrace {
        body,
        top,
        rim: outer,
    }
}

type Plane = ([f64; 3], [f64; 3]);

fn arr(p: Point3<f64>) -> [f64; 3] {
    [p.x, p.y, p.z]
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn len(a: [f64; 3]) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

/// The plane (origin, unit normal) a face's surface record holds.
fn face_plane(body: &Body<f64>, f: FaceKey) -> Plane {
    let face = body.get_face(f).unwrap();
    match body.get_surface(face.surface).unwrap() {
        geom::Surface::Plane { frame } => {
            let n = frame.axis();
            (arr(frame.origin()), [n.x, n.y, n.z])
        }
        other => panic!("{f:?} is not a plane: {other:?}"),
    }
}

fn dist(p: Point3<f64>, (o, n): Plane) -> f64 {
    let d = sub(arr(p), o);
    (d[0] * n[0] + d[1] * n[1] + d[2] * n[2]).abs()
}

/// The plane of a corner list: through the first corner, normal from
/// its first and last edges (planar trapezoids and the regular cap).
fn corner_plane(c: &[Point3<f64>]) -> Plane {
    let a = sub(arr(c[1]), arr(c[0]));
    let b = sub(arr(c[c.len() - 1]), arr(c[0]));
    let n = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    let l = len(n);
    (arr(c[0]), [n[0] / l, n[1] / l, n[2] / l])
}

/// The worst adjacent-pair reading the probe can make without the
/// door: over each pair of top faces sharing two corners, the furthest
/// corner of either face from the other's plane, and the planes' gap
/// levered to the far side of the ball enclosing both faces (an upper
/// proxy for the door's levered margin), as multiples of ε.
fn pair_proxies(t: &Terrace, eps: f64) -> (f64, f64) {
    let faces: Vec<_> = t.top.values().collect();
    let same = |a: Point3<f64>, b: Point3<f64>| len(sub(arr(a), arr(b))) < 1e-9;
    let (mut corner, mut lever) = (0.0f64, 0.0f64);
    for (i, a) in faces.iter().enumerate() {
        for b in &faces[i + 1..] {
            let shared = a.iter().filter(|p| b.iter().any(|q| same(**p, *q))).count();
            if shared < 2 {
                continue;
            }
            let (pa, pb) = (corner_plane(a), corner_plane(b));
            for p in b.iter() {
                corner = corner.max(dist(*p, pa));
            }
            for p in a.iter() {
                corner = corner.max(dist(*p, pb));
            }
            let pts: Vec<[f64; 3]> = a.iter().chain(b.iter()).map(|p| arr(*p)).collect();
            let k = pts.len() as f64;
            let c = pts.iter().fold([0.0; 3], |s, p| {
                [s[0] + p[0] / k, s[1] + p[1] / k, s[2] + p[2] / k]
            });
            let r = pts.iter().map(|p| len(sub(*p, c))).fold(0.0, f64::max);
            let cp = Point3::new(c[0], c[1], c[2]);
            let off = dist(cp, pa).max(dist(cp, pb));
            lever = lever.max(off + r * len(sub(pa.1, pb.1)));
        }
    }
    (corner / eps, lever / eps)
}

fn scene(name: &str, m: usize, levels: &[(f64, f64)], tol: Tol) {
    let eps = tol.eps();
    let built = std::panic::catch_unwind(|| terrace(m, levels, tol));
    let Ok(t) = built else {
        eprintln!("PROBE [{name}] FIXTURE UNBUILT (a pair's wedge read in band; panic above)");
        return;
    };
    let zs: Vec<f64> = levels.iter().map(|l| l.1 / eps).collect();
    let peak = zs.iter().copied().fold(0.0, f64::max);
    let (corner, lever) = pair_proxies(&t, eps);
    eprintln!(
        "PROBE [{name}] eps={eps:e} K={} m={m} levels={} faces={} top faces={} \
         heights/eps={zs:.2?} peak={peak:.2}eps pair proxy: corner {corner:.2}eps, \
         levered {lever:.2}eps",
        tol.k(),
        levels.len(),
        t.body.faces().count(),
        t.top.len(),
    );
    let input = topo::validate_geometric(&t.body, tol);
    eprintln!(
        "PROBE [{name}] input tier3: {}",
        match &input {
            Ok(()) => "ok".to_string(),
            Err(e) => {
                let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
                for err in e {
                    let k = format!("{err:?}");
                    let k = k.split([' ', '(', '{']).next().unwrap_or("").to_string();
                    *kinds.entry(k).or_default() += 1;
                }
                format!("ERR kinds {kinds:?}")
            }
        }
    );
    let before: BTreeMap<VertexKey, Point3<f64>> = t.body.vertex_points().collect();
    let mut body = t.body.clone();
    match body.merge_coplanar_faces(tol) {
        Err(e) => eprintln!("PROBE [{name}] merge REFUSED: {e}"),
        Ok(out) => {
            eprintln!(
                "PROBE [{name}] merge Ok: {} groups, sizes {:?}, skipped {}",
                out.groups.len(),
                out.groups
                    .iter()
                    .map(|g| 1 + g.absorbed.len())
                    .collect::<Vec<_>>(),
                out.skipped.len()
            );
            for g in &out.groups {
                let kept = face_plane(&body, g.kept);
                let killed = g
                    .killed_vertices
                    .iter()
                    .map(|v| dist(before[v], kept))
                    .fold(0.0, f64::max);
                let absorbed_top = g.absorbed.iter().filter(|f| t.top.contains_key(f)).count();
                let constituents = g
                    .absorbed
                    .iter()
                    .chain(core::iter::once(&g.kept))
                    .filter_map(|f| t.top.get(f))
                    .flatten()
                    .map(|p| dist(*p, kept))
                    .fold(0.0, f64::max);
                let rim = t.rim.iter().map(|p| dist(*p, kept)).fold(0.0, f64::max);
                let survivors = body
                    .get_face(g.kept)
                    .map(|_| {
                        body.vertex_points()
                            .filter(|(_, p)| p.z > -0.5)
                            .map(|(_, p)| dist(p, kept))
                            .fold(0.0, f64::max)
                    })
                    .unwrap_or(f64::NAN);
                eprintln!(
                    "PROBE [{name}]   group kept {:?} (top face: {}), kept plane n={:?} o.z={:e}; \
                     absorbed {} ({} top), killed vertices {}, max killed-vertex dist \
                     {:.3}eps, max constituent-corner dist {:.3}eps, rim dist {:.3}eps, \
                     surviving top-vertex dist {:.3}eps",
                    g.kept,
                    t.top.contains_key(&g.kept),
                    kept.1,
                    kept.0[2],
                    g.absorbed.len(),
                    absorbed_top,
                    g.killed_vertices.len(),
                    killed / eps,
                    constituents / eps,
                    rim / eps,
                    survivors / eps,
                );
            }
            let t3 = topo::validate_geometric(&body, tol);
            eprintln!(
                "PROBE [{name}] result faces {} vertices {} tier3 {}",
                body.faces().count(),
                body.vertex_points().count(),
                match &t3 {
                    Ok(()) => "ok".to_string(),
                    Err(e) => format!("ERR {:?}", e.iter().take(2).collect::<Vec<_>>()),
                }
            );
        }
    }
}

/// Levels for a bump: an outer flat ring (`flat` levels at z = 0), then
/// bands whose slope (rise per unit of radius, inward) steps by `δ` per
/// band — `δ, 2δ, …, tδ, …, δ, 0, −δ, …, −tδ, …, −δ` — so it is level at
/// the ring, at the crest and at the cap, and the crest stands `δ·t²`
/// above the ring. Cap and ring lie on z = 0. Radii fall by one per
/// level from `r_cap + levels`.
fn bump(t: usize, delta: f64, flat: usize, r_cap: f64) -> Vec<(f64, f64)> {
    let up: Vec<f64> = (1..=t).chain((1..t).rev()).map(|k| k as f64).collect();
    let slopes: Vec<f64> = up
        .iter()
        .copied()
        .chain(core::iter::once(0.0))
        .chain(up.iter().map(|k| -k))
        .collect();
    let n = flat + slopes.len();
    let mut z = 0.0;
    let mut out = Vec::new();
    for j in 0..n {
        let r = r_cap + (n - 1 - j) as f64;
        if j >= flat {
            z += delta * slopes[j - flat];
        }
        out.push((r, z));
    }
    // The last band lands on the cap's rim: z back to 0 up to rounding.
    if let Some(last) = out.last_mut() {
        last.1 = 0.0;
    }
    out
}

/// Levels for a dome: the rim at z = 0 (after `flat` flat levels), the
/// slope falling by `δ` per band inward, the cap flat at the top.
fn dome(t: usize, delta: f64, flat: usize, r_cap: f64) -> Vec<(f64, f64)> {
    let n = flat + t + 1;
    let mut out = Vec::new();
    for j in 0..n {
        let r = r_cap + (n - 1 - j) as f64;
        let s = j.saturating_sub(flat);
        // slopes t, t-1, …, 1 (times δ) from the rim inward.
        let z = if j < flat {
            0.0
        } else {
            delta * (s * (2 * t + 1 - s)) as f64 / 2.0
        };
        out.push((r, z));
    }
    out
}

const M: usize = 96;

/// (a) A terraced dome: the kept constituent (the seed cap) stands at
/// the top end of the drift, so the rim stands the crest off its plane.
#[test]
#[ignore = "probe: reports measurements, run by hand (module docs)"]
fn merge_flatten_probe_a_dome() {
    let tol = Tol::witness();
    let eps = tol.eps();
    for &(t, d) in &[(5usize, 0.05f64), (5, 0.1), (12, 0.05)] {
        scene(
            &format!("a dome t={t} d={d}"),
            M,
            &dome(t, d * eps, 1, 4.0),
            tol,
        );
    }
}

/// (b) A bump: cap and outer ring on z = 0, so every boundary vertex
/// lies on the kept plane and the drift is interior.
#[test]
#[ignore = "probe: reports measurements, run by hand (module docs)"]
fn merge_flatten_probe_b_bump() {
    let tol = Tol::witness();
    let eps = tol.eps();
    for &(t, d) in &[(4usize, 0.1f64), (7, 0.1)] {
        scene(
            &format!("b bump t={t} d={d}"),
            M,
            &bump(t, d * eps, 2, 2.0),
            tol,
        );
    }
}

/// (b) past K·ε: the crest `12.1ε` above the kept plane.
#[test]
#[ignore = "probe: reports measurements, run by hand (module docs)"]
fn merge_flatten_probe_b_bump_past_k() {
    let tol = Tol::witness();
    let eps = tol.eps();
    scene("b bump t=11 d=0.1", M, &bump(11, 0.1 * eps, 2, 2.0), tol);
}

/// (c) A bump whose crest stays under ε: it should merge.
#[test]
#[ignore = "probe: reports measurements, run by hand (module docs)"]
fn merge_flatten_probe_c_bump() {
    let tol = Tol::witness();
    let eps = tol.eps();
    scene("c bump t=3 d=0.1", M, &bump(3, 0.1 * eps, 2, 2.0), tol);
}

// ---- Follow-up: the class's spread over its own records. ----
//
// For a glued class (a run of faces), each record r the class wears and
// D(r) = the farthest any stored cell of any class face (every vertex
// on its loops, scaffold-chord ends included; the edges are straight,
// so the vertices bound them) lies from r's plane. min_r D(r) is "some
// record holds every cell", max_r D(r) "every record holds every cell".

/// The stored points of every vertex on `f`'s loops.
fn face_cells(body: &Body<f64>, f: FaceKey) -> Vec<Point3<f64>> {
    let face = body.get_face(f).unwrap();
    let mut out = Vec::new();
    for lp in core::iter::once(face.outer).chain(face.rings.iter().copied()) {
        let topo::LoopBoundary::Cycle { first } = body.get_loop(lp).unwrap().boundary else {
            continue;
        };
        for he in body.loop_cycle(first).unwrap() {
            let v = body.get_half_edge(he).unwrap().start;
            out.push(*body.get_point(body.get_vertex(v).unwrap().point).unwrap());
        }
    }
    out
}

/// D(r) for every record the faces `class` of `body` wear, and D of the
/// arena-first face's record: (min, its face, max, its face, D(first)).
fn class_spread(body: &Body<f64>, class: &[FaceKey], eps: f64) -> String {
    let mut cells: Vec<Point3<f64>> = class.iter().flat_map(|&f| face_cells(body, f)).collect();
    cells.sort_by(|a, b| (a.x, a.y, a.z).partial_cmp(&(b.x, b.y, b.z)).unwrap());
    cells.dedup_by(|a, b| (a.x, a.y, a.z) == (b.x, b.y, b.z));
    let mut records: BTreeMap<topo::SurfaceKey, FaceKey> = BTreeMap::new();
    for &f in class {
        records
            .entry(body.get_face(f).unwrap().surface)
            .or_insert(f);
    }
    let d = |f: FaceKey| {
        let pl = face_plane(body, f);
        cells.iter().map(|p| dist(*p, pl)).fold(0.0, f64::max) / eps
    };
    let all: Vec<(f64, FaceKey)> = records.values().map(|&f| (d(f), f)).collect();
    let min = all.iter().copied().fold(
        (f64::INFINITY, class[0]),
        |a, b| if b.0 < a.0 { b } else { a },
    );
    let max = all
        .iter()
        .copied()
        .fold((0.0, class[0]), |a, b| if b.0 > a.0 { b } else { a });
    let first = *class.iter().min().unwrap();
    format!(
        "records {} cells {}: min D {:.3}eps at {:?} (corner0 {:?}); max D {:.3}eps at {:?} \
         (corner0 {:?}); D(arena-first {:?}) {:.3}eps",
        all.len(),
        cells.len(),
        min.0,
        min.1,
        face_cells(body, min.1)
            .first()
            .map(|p| (p.x, p.y, p.z / eps)),
        max.0,
        max.1,
        face_cells(body, max.1)
            .first()
            .map(|p| (p.x, p.y, p.z / eps)),
        first,
        d(first),
    )
}

/// Every scene of the probe, the class taken as every top face (the
/// merge's run was every top face wherever it merged: group size ==
/// top faces in every row of `probes/merge-flatten`).
#[test]
#[ignore = "probe: reports measurements, run by hand (module docs)"]
fn merge_flatten_class_spread() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let mut scenes: Vec<(String, Vec<(f64, f64)>)> = Vec::new();
    for &(t, d) in &[(5usize, 0.05f64), (5, 0.1), (12, 0.05)] {
        scenes.push((format!("a dome t={t} d={d}"), dome(t, d * eps, 1, 4.0)));
    }
    for &(t, d) in &[(3usize, 0.1f64), (4, 0.1), (7, 0.1), (10, 0.05), (11, 0.1)] {
        scenes.push((format!("b/c bump t={t} d={d}"), bump(t, d * eps, 2, 2.0)));
    }
    for (name, levels) in &scenes {
        let t = terrace(M, levels, tol);
        let class: Vec<FaceKey> = t.top.keys().copied().collect();
        let crest = levels.iter().map(|l| l.1).fold(0.0, f64::max) / eps;
        eprintln!(
            "SPREAD [{name}] crest {crest:.2}eps {}",
            class_spread(&t.body, &class, eps)
        );
    }
}

/// The input tops of `blocks` (faces whose plane normal is within ~25°
/// of `up`) as records with their cells, the result's tops with their
/// planes, and the distances that follow.
fn fold_report(
    name: &str,
    blocks: &[&Body<f64>],
    result: Option<&Body<f64>>,
    up: [f64; 3],
    eps: f64,
) {
    let is_top = |body: &Body<f64>, f: FaceKey| {
        let (_, n) = face_plane(body, f);
        n[0] * up[0] + n[1] * up[1] + n[2] * up[2] > 0.9
    };
    // Each member's top records and cells, member by member.
    let mut records: Vec<(usize, Plane)> = Vec::new();
    let mut cells: Vec<(usize, Point3<f64>)> = Vec::new();
    for (i, b) in blocks.iter().enumerate() {
        for (f, _) in b.faces() {
            if is_top(b, f) {
                records.push((i, face_plane(b, f)));
                cells.extend(face_cells(b, f).into_iter().map(|p| (i, p)));
            }
        }
    }
    for &(i, r) in &records {
        let d = cells.iter().map(|(_, p)| dist(*p, r)).fold(0.0, f64::max);
        eprintln!(
            "FOLD [{name}] input record of member {i}: D over every member's top cells {:.3}eps",
            d / eps
        );
    }
    let Some(result) = result else {
        eprintln!("FOLD [{name}] no result body");
        return;
    };
    let tops: Vec<FaceKey> = result
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| is_top(result, f))
        .collect();
    eprintln!("FOLD [{name}] result top faces {}", tops.len());
    let along = |p: Point3<f64>| [p.x, p.y, p.z];
    for &f in &tops {
        let pl = face_plane(result, f);
        let fc = face_cells(result, f);
        // The face's extent across the up axis, to say which input cells it covers.
        let (lo, hi) = fc
            .iter()
            .fold(([f64::MAX; 3], [f64::MIN; 3]), |(lo, hi), p| {
                let a = along(*p);
                (
                    [lo[0].min(a[0]), lo[1].min(a[1]), lo[2].min(a[2])],
                    [hi[0].max(a[0]), hi[1].max(a[1]), hi[2].max(a[2])],
                )
            });
        let covered = |p: Point3<f64>| {
            let a = along(p);
            (0..3).all(|k| up[k] != 0.0 || (a[k] >= lo[k] - 1e-9 && a[k] <= hi[k] + 1e-9))
        };
        let mut per: BTreeMap<usize, f64> = BTreeMap::new();
        for &(i, p) in &cells {
            if covered(p) {
                let e = per.entry(i).or_default();
                *e = e.max(dist(p, pl) / eps);
            }
        }
        let own = fc.iter().map(|p| dist(*p, pl)).fold(0.0, f64::max) / eps;
        // Did any surviving vertex move from where a member stored it?
        let moved = fc
            .iter()
            .map(|p| {
                cells
                    .iter()
                    .map(|(_, q)| len(sub(arr(*p), arr(*q))))
                    .fold(f64::MAX, f64::min)
            })
            .fold(0.0, f64::max)
            / eps;
        eprintln!(
            "FOLD [{name}] result top {f:?} n={:?}: max dist of each member's covered top cells \
             from its plane {per:.3?} (eps); its own vertices {own:.3}eps; surviving vertices \
             moved from the nearest stored cell by {moved:.3}eps",
            pl.1
        );
    }
}

fn nary3(blocks: &[topo::AtRestBody<f64>], tol: Tol) -> topo::NaryRun<f64> {
    let inputs: Vec<topo::MemberInputs> = (0..blocks.len())
        .map(|r| topo::MemberInputs {
            rank: r as u32,
            ..topo::MemberInputs::default()
        })
        .collect();
    let members: Vec<topo::NaryMember<'_, f64>> = blocks
        .iter()
        .zip(&inputs)
        .map(|(body, inputs)| topo::NaryMember { body, inputs })
        .collect();
    topo::nary_boolean(
        topo::NaryOp::Union,
        &members,
        topo::SweepStrategy::Realized,
        tol,
    )
}

fn fold_scene(name: &str, blocks: &[topo::AtRestBody<f64>], up: [f64; 3], tol: Tol) {
    let eps = tol.eps();
    let refs: Vec<&Body<f64>> = blocks.iter().map(|b| &**b).collect();
    let run = nary3(blocks, tol);
    eprintln!(
        "FOLD [{name}] n-ary end: {}",
        match &run.end {
            topo::NaryEnd::Built => "Built".to_string(),
            other => format!("{other:?}"),
        }
    );
    fold_report(
        &format!("{name} n-ary"),
        &refs,
        run.result().map(|b| &*b.body),
        up,
        eps,
    );
    let mut acc = blocks[0].clone();
    for (k, b) in blocks.iter().enumerate().skip(1) {
        match topo::union(&acc, b, tol) {
            Ok(topo::BooleanResult::Body(bb)) => acc = bb.body,
            Ok(_) => {
                eprintln!("FOLD [{name}] binary: empty at {k}");
                return;
            }
            Err(e) => {
                eprintln!("FOLD [{name}] binary: refused at member {k}: {e}");
                return;
            }
        }
    }
    fold_report(&format!("{name} binary"), &refs, Some(&acc), up, eps);
}

/// The fold row's two scenes and the chain probe's lever.
#[test]
#[ignore = "probe: reports measurements, run by hand (module docs)"]
fn fold_class_spread() {
    use topo::test_support::finished;
    let tol = Tol::witness();
    let eps = tol.eps();
    // (1) The tilt across y (`glued_pair_rows.rs`,
    // `a_fold_step_glues_a_pair_its_door_reads_in_band_today`).
    let s = 0.4 * eps;
    let block = |x0: f64, x1: f64, fall: f64| {
        let profile = [(x0, 0.0), (x1, 0.0), (x1, 1.0), (x0, 1.0)];
        let mut body = Body::<f64>::new();
        prism_ops(
            &mut body,
            &profile,
            (-1.0, 0.0),
            |u, v, w| Point3::new(u, -w, if v > 0.5 { v + fall * w } else { v }),
            FaceGeometry::Certified,
            tol,
        );
        describe_as_intersections(&mut body, tol);
        finished("a block", body, tol)
    };
    let blocks = [
        block(-10.0, 1.0, 0.0),
        block(1.0, 2.0, 0.0),
        block(2.0, 3.0, s),
    ];
    fold_scene("tilt across y s=0.4eps", &blocks, [0.0, 0.0, 1.0], tol);
    // (2) The fall along x (`review/contacthold-6079-R1-fold-probe` @ 1217ceeb).
    let s = -0.48 * eps;
    let block = |x0: f64, top: &dyn Fn(f64) -> f64| {
        let profile = [
            (x0, 0.0),
            (x0 + 1.0, 0.0),
            (x0 + 1.0, top(x0 + 1.0)),
            (x0, top(x0)),
        ];
        let mut body = Body::<f64>::new();
        prism_ops(
            &mut body,
            &profile,
            (-1.0, 0.0),
            |u, v, w| Point3::new(u, -w, v),
            FaceGeometry::Certified,
            tol,
        );
        describe_as_intersections(&mut body, tol);
        finished("a block", body, tol)
    };
    let falling = |x: f64| 1.0 + s * (x - 1.0);
    let blocks = [
        block(0.0, &|_| 1.0),
        block(1.0, &falling),
        block(2.0, &falling),
    ];
    fold_scene("fall along x s=-0.48eps", &blocks, [0.0, 0.0, 1.0], tol);
    // (3) The chain probe's lever (`reads/chain-drift-probe`): A flat,
    // B falling s per unit from A's edge, C continuing B's plane.
    for &(len, s_eps) in &[(1.0f64, -0.4f64), (3.0, -0.4), (100.0, -0.4)] {
        let s = s_eps * eps;
        let z = |x: f64| if x <= 1.0 { 1.0 } else { 1.0 - s * (x - 1.0) };
        let slab = |x0: f64, x1: f64| {
            let prof = [(x0, 0.0), (x1, 0.0), (x1, z(x1)), (x0, z(x0))];
            finished(
                "slab",
                topo::test_support::prism_z::<f64>(&prof, 0.0, 1.0, tol).body,
                tol,
            )
        };
        let blocks = [slab(0.0, 1.0), slab(1.0, 2.0), slab(2.0, 2.0 + len)];
        fold_scene(
            &format!("lever len={len} s={s_eps}eps"),
            &blocks,
            [0.0, 1.0, 0.0],
            tol,
        );
    }
}

/// Every member order of the lever and tilt scenes, n-ary only.
#[test]
#[ignore = "probe"]
fn fold_order_perms() {
    use topo::test_support::finished;
    let tol = Tol::witness();
    let eps = tol.eps();
    let perms = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    let report = |name: &str, blocks: &[topo::AtRestBody<f64>]| {
        for p in perms {
            let b: Vec<_> = p.iter().map(|&i| blocks[i].clone()).collect();
            let run = nary3(&b, tol);
            let end = match &run.end {
                topo::NaryEnd::Built => {
                    let body = run.result().unwrap();
                    format!("Built, {} faces", body.body.faces().count())
                }
                topo::NaryEnd::Refused(r) => {
                    let s = format!("{r:?}");
                    format!("Refused {}", &s[..s.len().min(160)])
                }
                other => format!("{other:?}"),
            };
            eprintln!("PERM [{name}] {p:?}: {end}");
        }
    };
    for &(len, s_eps) in &[(3.0f64, -0.4f64), (100.0, -0.4)] {
        let s = s_eps * eps;
        let z = |x: f64| if x <= 1.0 { 1.0 } else { 1.0 - s * (x - 1.0) };
        let slab = |x0: f64, x1: f64| {
            let prof = [(x0, 0.0), (x1, 0.0), (x1, z(x1)), (x0, z(x0))];
            finished(
                "slab",
                topo::test_support::prism_z::<f64>(&prof, 0.0, 1.0, tol).body,
                tol,
            )
        };
        let blocks = [slab(0.0, 1.0), slab(1.0, 2.0), slab(2.0, 2.0 + len)];
        report(&format!("lever len={len}"), &blocks);
    }
}
