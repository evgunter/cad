//! **The sizing theorems, attacked through the public door**
//! (`crates/mesh/README.md` `[mesh.sizing]`; adopted from PR 5717's
//! review probes). Adversarial faces for the strip lemma (uneven
//! cylinder rims, frusta), the sphere's cap lemma at every latitude,
//! the cone's `ρ_max`, and the rounding edge — a δ chosen so a lane's
//! worst triangle lands at δ to the last bit. Each row meshes through
//! `mesh::tessellate` and measures every curved triangle by dense
//! sampling against the true surface: no row may refuse, and none may
//! sample past δ. `--nocapture` prints one line per row.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::*;
use core::f64::consts::PI;
use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop};
use sweep::Revolution;

/// Worst sampled deviation over δ (order-`order` barycentric samples
/// per triangle), or the refusal.
fn probe(body: &topo::AtRestBody<f64>, delta: f64, order: u32) -> Result<(f64, usize), String> {
    let mesh = mesh::tessellate(body, delta, Tol::witness()).map_err(|e| format!("{e:?}"))?;
    mesh::validate::check_mesh(&mesh).map_err(|e| format!("check_mesh {e:?}"))?;
    let mut worst = 0.0_f64;
    let mut tris = 0;
    for patch in &mesh.patches {
        let surface = body.face_surface(patch.face).unwrap();
        if matches!(surface, geom::Surface::Plane { .. }) {
            continue;
        }
        for t in &patch.triangles {
            tris += 1;
            let tri = [
                mesh.positions[t[0] as usize],
                mesh.positions[t[1] as usize],
                mesh.positions[t[2] as usize],
            ];
            worst = worst.max(sampled_deviation(surface, tri, order));
        }
    }
    Ok((worst / delta, tris))
}

fn revolve(lp: ProfileLoop<f64>, rev: Revolution<f64>) -> Option<topo::AtRestBody<f64>> {
    sweep::revolve(&validated(vec![lp]), axis_y(), rev, Tol::witness())
        .ok()
        .map(|r| r.body)
}

/// A unit-sphere zone between latitudes `a < b` (radians).
fn zone(r: f64, a: f64, b: f64, rev: Revolution<f64>) -> Option<topo::AtRestBody<f64>> {
    let p = |t: f64| Point2::new(r * t.cos(), r * t.sin());
    let bulge = ((b - a) / 4.0).tan();
    let mut chain = Vec::new();
    if a > -PI / 2.0 + 1e-12 {
        chain.push((Point2::new(0.0, r * a.sin()), 0.0));
    }
    chain.push((p(a), bulge));
    chain.push((p(b), 0.0));
    if b < PI / 2.0 - 1e-12 {
        chain.push((Point2::new(0.0, r * b.sin()), 0.0));
    }
    revolve(bulge_loop(chain), rev)
}

/// A frustum between radii `r0` (y = 0) and `r1` (y = h).
fn frustum(r0: f64, r1: f64, h: f64, rev: Revolution<f64>) -> Option<topo::AtRestBody<f64>> {
    let mut pts = vec![Point2::new(0.0, 0.0)];
    if r0 > 0.0 {
        pts.push(Point2::new(r0, 0.0));
    }
    if r1 > 0.0 {
        pts.push(Point2::new(r1, h));
    }
    pts.push(Point2::new(0.0, h));
    revolve(ProfileLoop::polygon(pts), rev)
}

/// A cylinder r = 1, height 1, capped at the top by a dome of sphere
/// radius `big` (uneven rims: the dome's grid step tightens the top
/// rim, the planar bottom leaves the cylinder's own).
fn domed_cylinder(big: f64, rev: Revolution<f64>) -> Option<topo::AtRestBody<f64>> {
    let rise = big - (big * big - 1.0).sqrt();
    let half = (1.0 / big).asin(); // half the dome's arc angle
    let bulge = (half / 4.0).tan();
    let chain = vec![
        (Point2::new(0.0, 0.0), 0.0),
        (Point2::new(1.0, 0.0), 0.0),
        (Point2::new(1.0, 1.0), bulge),
        (Point2::new(0.0, 1.0 + rise), 0.0),
    ];
    revolve(bulge_loop(chain), rev)
}

struct Tally {
    /// The sampling order rows are measured at.
    order: u32,
    rows: usize,
    refused: Vec<String>,
    over: Vec<String>,
    worst: f64,
}

impl Tally {
    fn new(order: u32) -> Self {
        Self {
            order,
            rows: 0,
            refused: Vec::new(),
            over: Vec::new(),
            worst: 0.0,
        }
    }
    fn row(&mut self, name: &str, body: Option<topo::AtRestBody<f64>>, delta: f64) {
        let Some(body) = body else {
            println!("{name} δ {delta:e}: NO BODY");
            return;
        };
        self.rows += 1;
        match probe(&body, delta, self.order) {
            Ok((ratio, tris)) => {
                self.worst = self.worst.max(ratio);
                if ratio > 1.0 + 1e-6 {
                    self.over.push(format!("{name} δ {delta:e}: {ratio:.6}"));
                }
                println!("{name} δ {delta:e}: worst {ratio:.6} δ over {tris} curved tris");
            }
            Err(e) => {
                println!("{name} δ {delta:e}: REFUSED {e}");
                self.refused.push(format!("{name} δ {delta:e}: {e}"));
            }
        }
    }
    /// Prints the tally and asserts it: every row meshed, and no
    /// sample past δ (beyond the sampler's own rounding).
    fn report(&self, what: &str) {
        println!(
            "== {what}: {} rows, worst {:.6} δ, {} refused, {} over δ",
            self.rows,
            self.worst,
            self.refused.len(),
            self.over.len()
        );
        for r in &self.refused {
            println!("   refused: {r}");
        }
        for r in &self.over {
            println!("   OVER: {r}");
        }
        assert!(self.rows > 0, "{what}: no row built a body");
        assert!(
            self.refused.is_empty(),
            "{what}: {} rows refused:\n{}",
            self.refused.len(),
            self.refused.join("\n")
        );
        assert!(
            self.over.is_empty(),
            "{what}: {} rows sample past δ:\n{}",
            self.over.len(),
            self.over.join("\n")
        );
    }
}

const DELTAS: [f64; 7] = [0.1, 0.05, 0.02, 0.01, 0.005, 0.002, 0.001];

#[test]
fn sphere_zones_and_wedges_mesh_within_delta() {
    let mut t = Tally::new(24);
    let bands: [(f64, f64); 7] = [
        (-0.5, 0.5),
        (0.2, 1.3),
        (0.9, 1.5),
        (1.2, PI / 2.0),
        (-PI / 2.0, -1.0),
        (0.0, 0.05),
        (1.45, 1.55),
    ];
    for (a, b) in bands {
        for rev in [
            Revolution::Full,
            Revolution::Partial(0.3),
            Revolution::Partial(1.0),
            Revolution::Partial(PI / 2.0),
            Revolution::Partial(0.05),
        ] {
            for d in DELTAS {
                t.row(
                    &format!("zone [{a:.3},{b:.3}] {rev:?}"),
                    zone(1.0, a, b, rev),
                    d,
                );
            }
        }
    }
    for theta in [0.02, 0.1, 0.4, 1.0, 2.0, 3.0] {
        for d in DELTAS {
            t.row(
                &format!("sphere_wedge {theta}"),
                Some(sphere_wedge(theta)),
                d,
            );
        }
    }
    t.report("sphere");
}

#[test]
fn cone_frusta_mesh_within_delta() {
    let mut t = Tally::new(24);
    let shapes: [(f64, f64, f64); 8] = [
        (1.5, 0.05, 1.7),
        (0.05, 1.5, 1.7),
        (1.0, 0.0, 1.0),
        (1.0, 0.0, 0.05),
        (1.0, 0.0, 20.0),
        (2.0, 1.9, 0.02),
        (0.3, 3.0, 0.4),
        (1.0, 0.98, 5.0),
    ];
    for (r0, r1, h) in shapes {
        for rev in [
            Revolution::Full,
            Revolution::Partial(0.2),
            Revolution::Partial(PI / 6.0),
            Revolution::Partial(2.5),
        ] {
            for d in DELTAS {
                t.row(
                    &format!("frustum {r0}->{r1} h {h} {rev:?}"),
                    frustum(r0, r1, h, rev),
                    d,
                );
            }
        }
    }
    t.report("cone");
}

#[test]
fn uneven_cylinder_rims_mesh_within_delta() {
    let mut t = Tally::new(24);
    for big in [1.05, 1.5, 3.0, 10.0] {
        for rev in [
            Revolution::Full,
            Revolution::Partial(0.4),
            Revolution::Partial(2.0),
        ] {
            for d in DELTAS {
                t.row(
                    &format!("domed big {big} {rev:?}"),
                    domed_cylinder(big, rev),
                    d,
                );
            }
        }
    }
    t.report("uneven cylinder");
}

/// **The rounding edge**: δ chosen so a full
/// rim's chord count is exactly `n` — a user asking for an n-gon,
/// `δ = r·(1 − cos(π/n))` — so the cylinder's worst triangle certifies
/// at δ up to the last bit; the cone's analogue; and the torus's, at the
/// δ whose rim step is exactly `2π/n`, where the torus's sizing and its
/// certificate are an inverse pair. None refuses: a face whose worst
/// triangle reads past δ by the last bit is read again with one chord
/// more (`mesh::tessellate`).
#[test]
fn a_worst_triangle_at_delta_to_the_last_bit_certifies() {
    let mut t = Tally::new(6);
    for r in [1.0_f64, 0.5, 2.0, 0.1, 3.0] {
        for n in (9..=400).step_by(1) {
            #[allow(clippy::cast_precision_loss)]
            let d = r * (1.0 - (PI / n as f64).cos());
            t.row(
                &format!("cyl r {r} n {n}"),
                frustum(r, r, 1.0, Revolution::Full),
                d,
            );
        }
    }
    // Cone: δ = ρ_max·cos α·(1 − cos(π/n)), radii 1 → 0.5 over height 1.
    let alpha = (0.5_f64).atan();
    for n in 9..=200 {
        #[allow(clippy::cast_precision_loss)]
        let d = alpha.cos() * (1.0 - (PI / n as f64).cos());
        t.row(
            &format!("cone n {n}"),
            frustum(1.0, 0.5, 1.0, Revolution::Full),
            d,
        );
    }
    // Torus: R = 2, r = 0.5, δ such that the rim step
    // `√(4δ/((1+β)(R+r)))` is exactly 2π/n.
    let (major, minor) = (2.0_f64, 0.5_f64);
    let beta = (minor / (major + minor)).sqrt();
    let donut = revolve(
        bulge_loop(vec![
            (Point2::new(major, -minor), 1.0),
            (Point2::new(major, minor), 1.0),
        ]),
        Revolution::Full,
    );
    for n in (16..=400).step_by(4) {
        #[allow(clippy::cast_precision_loss)]
        let hu = 2.0 * PI / n as f64;
        let d = hu * hu * (1.0 + beta) * (major + minor) / 4.0;
        t.row(&format!("torus n {n}"), donut.clone(), d);
    }
    t.report("rounding edge");
}

/// The rounding edge on ROUND inputs: round radii, round δ, round
/// wedge angles, every curved kind. None may refuse.
#[test]
fn round_inputs_never_refuse() {
    let mut rows = 0;
    let mut refused = Vec::new();
    let radii = [
        0.01, 0.02, 0.05, 0.1, 0.2, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 2.5, 3.0, 5.0, 10.0,
    ];
    let mut deltas = Vec::new();
    for k in 1..=6 {
        for m in [1.0, 2.0, 2.5, 5.0] {
            deltas.push(m * 10f64.powi(-k));
        }
    }
    let revs = [
        Revolution::Full,
        Revolution::Partial(PI / 2.0),
        Revolution::Partial(PI / 3.0),
        Revolution::Partial(PI / 4.0),
        Revolution::Partial(PI),
        Revolution::Partial(1.0),
    ];
    for &r in &radii {
        for rev in revs {
            let bodies: Vec<(&str, Option<topo::AtRestBody<f64>>)> = vec![
                ("cyl", frustum(r, r, r, rev)),
                ("cone", frustum(r, 0.5 * r, r, rev)),
                ("apexcone", frustum(r, 0.0, r, rev)),
                ("ball", zone(r, -PI / 2.0, PI / 2.0, rev)),
                ("donut", {
                    let lp = bulge_loop(vec![
                        (Point2::new(3.0 * r, -r), 1.0),
                        (Point2::new(3.0 * r, r), 1.0),
                    ]);
                    revolve(lp, rev)
                }),
            ];
            for (name, body) in &bodies {
                let Some(body) = body else { continue };
                for &d in &deltas {
                    if d > 0.5 * r || d < 2e-4 * r {
                        continue;
                    }
                    rows += 1;
                    if let Err(e) = mesh::tessellate(body, d, Tol::witness()) {
                        println!("REFUSED {name} r {r} {rev:?} δ {d:e}: {e:?}");
                        refused.push(format!("{name} r {r} {rev:?} δ {d:e}: {e:?}"));
                    }
                }
            }
        }
    }
    println!("== round inputs: {rows} rows, {} refused", refused.len());
    for r in &refused {
        println!("   refused: {r}");
    }
    assert!(rows > 1000, "the sweep reached {rows} rows");
    assert!(
        refused.is_empty(),
        "{} round-input rows refused:\n{}",
        refused.len(),
        refused.join("\n")
    );
}

/// A unit cylinder (height 1) revolved about an axis `x0` metres from
/// the origin: the revolve's own result.
fn try_far_cylinder(x0: f64) -> Result<topo::AtRestBody<f64>, sweep::RevolveError> {
    let lp = ProfileLoop::polygon([
        Point2::new(x0, 0.0),
        Point2::new(x0 + 1.0, 0.0),
        Point2::new(x0 + 1.0, 1.0),
        Point2::new(x0, 1.0),
    ]);
    let axis = sweep::RevolveAxis {
        origin: Point2::new(x0, 0.0),
        dir: geom_core::Vec2::new(0.0, 1.0),
    };
    sweep::revolve(&validated(vec![lp]), axis, Revolution::Full, Tol::witness())
        .map(|built| built.body)
}

/// [`try_far_cylinder`], which builds.
fn far_cylinder(x0: f64) -> topo::AtRestBody<f64> {
    try_far_cylinder(x0).expect("the far cylinder revolves")
}

/// **A face its certificate reads past δ in the last bit is read again
/// with one chord more**: the unit cylinder at δ = 1 − cos(π/11), whose
/// eleven-chord rims land the walk's worst triangle on δ and whose
/// certificate reads it 1e-16 past, meshes with twelve chords on each
/// rim (`mesh::tessellate`'s re-read), every wall triangle within δ.
///
/// *Breaks if* the re-read goes: the face refuses `CertificateExceeded`.
#[test]
fn a_face_read_past_delta_in_the_last_bit_takes_one_chord_more() {
    let d = 1.0 - (PI / 11.0).cos();
    let body = frustum(1.0, 1.0, 1.0, Revolution::Full).unwrap();
    let mesh = mesh::tessellate(&body, d, Tol::witness()).expect("the eleven-gon meshes");
    let mut wall = 0;
    for patch in &mesh.patches {
        let surface = body.face_surface(patch.face).unwrap();
        if matches!(surface, geom::Surface::Cylinder { .. }) {
            wall += patch.triangles.len();
            for t in &patch.triangles {
                let tri = t.map(|i| mesh.positions[i as usize]);
                let worst = sampled_deviation(surface, tri, 6);
                assert!(worst <= d, "a wall point {worst:e} from the wall, δ {d:e}");
            }
        }
    }
    assert_eq!(
        wall,
        2 * 12,
        "twelve chords on each rim, two triangles each"
    );
}

/// **Every tied face is raised, not only the first**: a shaft of four
/// unit-radius bands at δ = 1 − cos(π/11) meshes, every triangle within
/// δ. Breaks if the re-read raises one face per body.
#[test]
fn a_body_with_several_tied_faces_raises_each() {
    let d = 1.0 - (PI / 11.0).cos();
    let mut pts = vec![Point2::new(0.0, 0.0)];
    let mut y = 0.0;
    for i in 0..4 {
        pts.push(Point2::new(1.0, y));
        pts.push(Point2::new(1.0, y + 1.0));
        y += 1.0;
        if i < 3 {
            pts.push(Point2::new(1.5, y));
            pts.push(Point2::new(1.5, y + 1.0));
            y += 1.0;
        }
    }
    pts.push(Point2::new(0.0, y));
    let body = revolve(ProfileLoop::polygon(pts), Revolution::Full).unwrap();
    let mesh = mesh::tessellate(&body, d, Tol::witness()).expect("four tied bands mesh");
    for patch in &mesh.patches {
        let surface = body.face_surface(patch.face).unwrap();
        for t in &patch.triangles {
            let tri = t.map(|i| mesh.positions[i as usize]);
            let worst = sampled_deviation(surface, tri, 6);
            assert!(
                worst <= d + Tol::witness().eps(),
                "a point {worst:e} from its face, δ {d:e}"
            );
        }
    }
}

/// **The n-gon 900 m from the origin meshes, certified**: the cylinder
/// at δ = 1 − cos(π/n), its worst triangle on δ to the last bit, takes
/// `n` chords on its rims or, where the certificate reads that triangle
/// past δ, one more (`mesh::tessellate`'s re-read), and every one of its
/// wall's triangles lies within δ of the wall. Nothing here reads ε. A
/// body past the 1 km session box is refused at its revolve.
#[test]
fn the_n_gon_far_from_the_origin_meshes_at_n_or_one_more_chords() {
    let near = far_cylinder(9e2);
    for n in 9..=200_usize {
        #[allow(clippy::cast_precision_loss)]
        let d = 1.0 - (PI / n as f64).cos();
        let mesh = mesh::tessellate(&near, d, Tol::witness())
            .unwrap_or_else(|e| panic!("900 m out, n {n}: the n-gon refuses: {e:?}"));
        let mut wall = 0;
        for patch in &mesh.patches {
            let surface = near.face_surface(patch.face).unwrap();
            if !matches!(surface, geom::Surface::Cylinder { .. }) {
                continue;
            }
            for t in &patch.triangles {
                wall += 1;
                let tri = t.map(|i| mesh.positions[i as usize]);
                let worst = sampled_deviation(surface, tri, 6);
                assert!(
                    worst <= d + Tol::witness().eps() + 16.0 * f64::EPSILON * 1e3,
                    "900 m out, n {n}: a wall point {worst:e} from the wall, δ {d:e}"
                );
            }
        }
        // The walk's two triangles per chord.
        assert!(
            wall == 2 * n || wall == 2 * (n + 1),
            "900 m out, n {n}: {wall} wall triangles, not 2n or 2(n + 1)"
        );
    }
    // Past the box at ε 1e-12 its edge certification refuses it first
    // (`work/oneround/a-body-past-the-session-box-refuses-at-certifications-residual-first-by-its-spelling.md`).
    let far = try_far_cylinder(1e6).map(|_| "a body");
    let refused = format!("{far:?}");
    assert!(
        refused.contains("OutsideSessionBox") || refused.contains("DescriptionUncertified"),
        "1e6 m out, past the session box: refused at its revolve by the box or by its \
         edge's certification, got {refused}"
    );
}
