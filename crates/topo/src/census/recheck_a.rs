//! Recheck probe: corners whose spline edge's slope is off, beside faces of each kind that "cannot say".
#![allow(clippy::print_stdout, clippy::many_single_char_names)]
use super::super::self_touch_curved::graft_in;
use super::*;
use geom::{Frame, NurbsSurface, Surface};
type V = Vec3<f64>;
/// Straight from `p` to `p + d`, leaving at `d/|d| + s` and back within 0.4 eps.
fn bent(p: P, d: V, s: V) -> Curve3<f64> {
    let l = d.norm();
    let d = d / l;
    let h = if s.norm() > 0.0 {
        (0.4 * tol().eps() / (4.0 / 27.0 * s.norm())).min(0.25 * l)
    } else {
        0.25 * l
    };
    let pts = vec![
        p,
        p + (d + s) * (h / 3.0),
        p + d * (2.0 * h / 3.0),
        p + d * (h + (l - h) / 3.0),
        p + d * (l - (l - h) / 3.0),
        p + d * l,
    ];
    let k = h / l;
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, k, k, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    Curve3::Nurbs(std::sync::Arc::new(
        NurbsCurve3::new(knots, pts, vec![1.0; 6]).unwrap(),
    ))
}
fn reversed_to(body: &Body<f64>, e: EdgeKey, p: P, d: V, s: V) -> Curve3<f64> {
    let (a, _) = body.edge_vertices(e).unwrap();
    if near(at(body, a), p) {
        return bent(p, d, s);
    }
    let Curve3::Nurbs(c) = bent(p, d, s) else {
        unreachable!()
    };
    Curve3::Nurbs(std::sync::Arc::new(c.reversed()))
}
fn top_of(body: &Body<f64>, z: f64) -> FaceKey {
    body.faces()
        .map(|(f, _)| f)
        .find(|&f| {
            body.proven_face(f)
                .half_edges()
                .iter()
                .all(|&h| (at(body, body.half_edges[h].start).z - z).abs() < 1e-12)
        })
        .unwrap()
}
/// The tool with its corner at (0,0,1), local rays a = x, b = y, d = −z.
fn tool(kind: &str, slope: V) -> Result<Body<f64>, String> {
    let o = P::new(0.0, 0.0, 1.0);
    if kind.starts_with("one surface") || kind.starts_with("tangent") {
        let mut body = Body::<f64>::new();
        prism_ops(
            &mut body,
            &[
                (-1.0, -1.0),
                (1.0, -1.0),
                (1.0, 0.0),
                (0.0, 0.0),
                (0.0, 1.0),
                (-1.0, 1.0),
            ],
            (0.0, 1.0),
            |x, y, z| P::new(x, y, z),
            FaceGeometry::Certified,
            tol(),
        );
        let top = top_of(&body, 1.0);
        let hs = body.proven_face(top).half_edges().to_vec();
        let far = P::new(-1.0, -1.0, 1.0);
        let he = |q: P| {
            *hs.iter()
                .find(|&&h| near(at(&body, body.half_edges[h].start), q))
                .unwrap()
        };
        let (h0, h1) = (he(o), he(far));
        let (key, sense) = {
            let f = body.get_face(top).unwrap();
            (f.surface, f.sense)
        };
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart(key),
            carrier: geom_brep::StatedCurve::new(bent(o, far - o, slope)),
            param_start: 0.0,
            param_end: 1.0,
        };
        let made = body
            .mef(
                crate::euler::MefSite::Chords { he1: h0, he2: h1 },
                spec,
                FaceSurface::Shared { key, sense },
                tol(),
            )
            .map_err(|e| format!("mef {e:?}"))?;
        if kind.starts_with("tangent") {
            let e = body
                .edges()
                .map(|(e, _)| e)
                .find(|&e| {
                    let (a, b) = body.edge_vertices(e).unwrap();
                    let (a, b) = (at(&body, a), at(&body, b));
                    (near(a, o) && near(b, far)) || (near(b, o) && near(a, far))
                })
                .unwrap();
            let ax = (far - o).normalize();
            let r = 5.0;
            let cyl = Surface::Cylinder {
                frame: Frame::new(o - V::unit_z() * r, ax, V::unit_z()),
                radius: geom::Radius::fixture(r, tol()),
            };
            body.set_face_surface_unvouched_for_tests(
                made.face,
                FaceSurface::New {
                    surface: cyl,
                    sense: FaceSense::ALONG,
                },
            )
            .map_err(|e| format!("cyl {e:?}"))?;
            let (f, g) = crate::readback::edge_sides(&body, e).unwrap().faces();
            let k = |f| body.get_face(f).unwrap().surface;
            let carrier = reversed_to(&body, e, o, far - o, slope);
            let spec = EdgeCurveSpec {
                description: EdgeDescriptionSpec::OnPair {
                    pair: SurfacePair::new(k(f), k(g)),
                    declared: None,
                },
                carrier: geom_brep::StatedCurve::new(carrier),
                param_start: 0.0,
                param_end: 1.0,
            };
            body.set_edge_curve(e, spec, tol())
                .map_err(|e| format!("tangent {e:?}"))?;
        }
        return Ok(body);
    }
    let mut body = if kind == "spline face" {
        crate::test_support_fixtures::cube_topped_by(crate::test_support_fixtures::raised_top(0.0))
            .0
    } else {
        crate::test_support_fixtures::mapped_cube::<f64>(|x, y, z| P::new(x, y, z), tol())
    };
    let to = P::new(1.0, 0.0, 1.0);
    let (e, _) = edge(&body, o, to);
    let (f, g) = crate::readback::edge_sides(&body, e).unwrap().faces();
    let top = top_of(&body, 1.0);
    let side = if f == top { g } else { f };
    let k = |f| body.get_face(f).unwrap().surface;
    let carrier = reversed_to(&body, e, o, to - o, slope);
    let description = if kind == "planes" {
        EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(k(f), k(g)),
            selector: CurveSelector::Witness(carrier.eval(0.5)),
        }
    } else {
        EdgeDescriptionSpec::chart(k(side))
    };
    body.set_edge_curve(
        e,
        EdgeCurveSpec {
            description,
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: 0.0,
            param_end: 1.0,
        },
        tol(),
    )
    .map_err(|e| format!("edge {e:?}"))?;
    if kind == "cone apex" {
        let axis = V::new(1.0, 1.0, -3.0).normalize();
        let half = axis.x.acos();
        let radial = (V::unit_x() - axis * axis.x).normalize();
        let cone = Surface::Cone {
            frame: Frame::new(o, axis, radial),
            slope: geom::ConeSlope::fixture_half_angle(half),
        };
        body.set_face_surface_unvouched_for_tests(
            top,
            FaceSurface::New {
                surface: cone,
                sense: FaceSense::ALONG,
            },
        )
        .map_err(|e| format!("cone {e:?}"))?;
    }
    Ok(body)
}
#[test]
fn ra_kinds() {
    let o = P::new(0.0, 0.0, 1.0);
    for kind in [
        "planes",
        "spline face",
        "cone apex",
        "one surface",
        "tangent",
    ] {
        for crosses in [true, false] {
            let lsmooth = kind == "one surface" || kind == "tangent";
            // world up, in the tool's own frame
            let up = match (lsmooth, crosses) {
                (true, true) => V::new(0.3, 0.3, -0.9),
                (true, false) => continue,
                (false, true) => V::new(-0.42, 0.64, -0.64),
                (false, false) => V::new(0.42, 0.64, -0.64),
            }
            .normalize();
            let lift = if lsmooth {
                V::new(0.0, 0.0, -1.0)
            } else {
                V::new(0.0, 1.0, -1.0) * 0.75
            } * if crosses { 1.0 } else { -1.0 };
            for s in [0.0, 0.3, 1.0, 1.5] {
                let mut body = match tool(kind, lift * s) {
                    Ok(b) => b,
                    Err(e) => {
                        println!(
                            "[ra] {kind} crosses {crosses} s {s}: not built {}",
                            e.chars().take(200).collect::<String>()
                        );
                        continue;
                    }
                };
                let minted = crate::pcurves::mint_pcurves(&mut body, tol()).is_ok();
                let ax = up.cross(V::unit_z());
                let m = Affine3::rotation_about_axis(o, ax.normalize(), ax.norm().atan2(up.z));
                let m = geom_core::test_support::rigid(&m, tol());
                let mut body = match crate::transform_rigid(&body, &m) {
                    Ok(b) => b,
                    Err(e) => {
                        println!("[ra] {kind}: motion {e:?}");
                        continue;
                    }
                };
                let own = body
                    .vertices()
                    .map(|(v, _)| v)
                    .find(|&v| near(at(&body, v), o))
                    .unwrap();
                let ray = |k: f64| {
                    let x = 0.4 + k * core::f64::consts::TAU / 3.0;
                    V::new(x.cos(), x.sin(), -0.087)
                };
                let (a, b, c) = (ray(0.0), ray(2.0), ray(1.0));
                let (a, b) = if a.cross(b).dot(c) > 0.0 {
                    (a, b)
                } else {
                    (b, a)
                };
                let part = crate::test_support_fixtures::mapped_cube::<f64>(
                    move |u, v, w| o + a * u + b * v + c * w,
                    tol(),
                );
                let before: BTreeSet<VertexKey> = body.vertices.keys().collect();
                graft_in(&mut body, &part);
                let other = body
                    .vertices
                    .keys()
                    .find(|&v| !before.contains(&v) && near(at(&body, v), o))
                    .unwrap();
                let (old, key) = (body.vertices[other].point, body.vertices[own].point);
                body.vertices[other].point = key;
                body.points.remove(old);
                let (geo, ties) = (snapshot(&body), Ties::default());
                let keys = touch_keys(&geo, &ties, &[other]).unwrap();
                let sol = census_entity_solid(&body, EntityId::Vertex(other)).unwrap();
                let got = self_touch_verdict(
                    &body,
                    &geo,
                    &ties,
                    sol,
                    &keys,
                    geo.vmap[&other],
                    Band::linear(tol()).unwrap(),
                );
                println!(
                    "[ra] {kind} | truth {} | slope off {s} | minted {minted} | {got:?}",
                    if crosses { "CROSSES" } else { "RESTS" }
                );
            }
        }
    }
}
/// A net on the very cylinder patch of a floor of the pocket, its edges described on their other faces.
fn net_floor(body: &mut Body<f64>, side: f64, r2: f64) -> Result<(), String> {
    let up = V::new(0.0, -side * r2, r2);
    let f = body
        .faces()
        .map(|(f, _)| f)
        .find(|&f| matches!(body.get_surface(body.get_face(f).unwrap().surface), Ok(Surface::Cylinder { frame, .. }) if frame.axis().dot(V::new(0.0, side * r2, r2)).abs() > 0.99))
        .ok_or("no floor")?;
    let (surface, sense) = {
        let face = body.get_face(f).unwrap();
        (body.get_surface(face.surface).unwrap().clone(), face.sense)
    };
    let Surface::Cylinder { frame, radius } = surface else {
        panic!()
    };
    let r = radius.get();
    let (c, ax) = (frame.origin(), frame.axis());
    let toward = {
        let w = P::origin() - c;
        let w = w - ax * w.dot(ax);
        w.normalize()
    };
    let q = |x: f64| {
        let t = V::unit_x() * x;
        (t, (r * r - x * x).sqrt())
    };
    let hx = HALF * 1.02;
    let (_, y) = q(hx);
    let cosphi = y / r;
    // rows across x (rational quadratic arc), lines along the axis
    let base = P::origin() - ax * ax.dot(P::origin() - c);
    let _ = base;
    let along0 = ax.dot(P::origin() - c);
    let mut ctl = Vec::new();
    let mut w = Vec::new();
    for (x, h, wt) in [(-hx, y, 1.0), (0.0, r / cosphi, cosphi), (hx, y, 1.0)] {
        for s in [-0.02, 0.22, 0.46] {
            ctl.push(
                c + ax
                    * (along0
                        + s * side.signum()
                            * if ax.y * side > 0.0 {
                                side.signum()
                            } else {
                                -side.signum()
                            })
                    + V::unit_x() * x
                    + toward * h,
            );
            w.push(wt);
        }
    }
    let k = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let net = NurbsSurface::new(k(), k(), ctl, w).map_err(|e| format!("net {e:?}"))?;
    let edges: Vec<EdgeKey> = body
        .proven_face(f)
        .half_edges()
        .iter()
        .map(|&h| body.half_edges[h].edge)
        .collect();
    let surf = Surface::Nurbs(std::sync::Arc::new(net.clone()));
    let (q0, qu, qv) = (
        surf.eval(0.5, 0.5),
        surf.eval(0.5 + 1e-4, 0.5),
        surf.eval(0.5, 0.5 + 1e-4),
    );
    let along = (qu - q0).cross(qv - q0).dot(up) < 0.0;
    println!("[ra-floor] net mid {q0:?} axis side {ax:?} along {along}");
    {
        let flip = !along;

        let mut b = body.clone();
        let s = if flip {
            FaceSense::ALONG.reversed()
        } else {
            FaceSense::ALONG
        };
        let _ = sense;
        b.set_face_surface_unvouched_for_tests(
            f,
            FaceSurface::New {
                surface: Surface::Nurbs(std::sync::Arc::new(net.clone())),
                sense: s,
            },
        )
        .map_err(|e| format!("set {e:?}"))?;
        for &e in &edges {
            let (g, h) = crate::readback::edge_sides(&b, e).unwrap().faces();
            let other = b.get_face(if g == f { h } else { g }).unwrap().surface;
            let c = b.edge(e).unwrap().certified().unwrap();
            let (carrier, (t0, t1)) = (c.carrier().clone(), c.params());
            b.set_edge_curve(
                e,
                EdgeCurveSpec {
                    description: EdgeDescriptionSpec::chart(other),
                    carrier: geom_brep::StatedCurve::new(carrier),
                    param_start: t0,
                    param_end: t1,
                },
                tol(),
            )
            .map_err(|e| format!("edge {e:?}"))?;
        }
        crate::pcurves::mint_pcurves(&mut b, tol()).map_err(|e| format!("mint {e:?}"))?;
        *body = b;
    }
    Ok(())
}
/// `block` with one of the pocket's floors a net.
#[test]
fn ra_spline_floor() {
    let k = keel();
    let r2 = core::f64::consts::FRAC_1_SQRT_2;
    for down in [true, false] {
        for slope in [0.0, k.slope, -k.slope] {
            let mut tool = pocket::<f64>(k, down, slope);
            if let Err(e) = net_floor(&mut tool, 1.0, r2) {
                println!(
                    "[ra-floor] down {down} slope {slope:e}: {}",
                    e.chars().take(400).collect::<String>()
                );
                continue;
            }
            let mut body = brick::<f64>((-1.0, 1.0), (-1.0, 1.0), (0.0, 1.0), tol());
            let own: Vec<VertexKey> = body.vertices.keys().collect();
            let facing = |body: &Body<f64>, z: f64| {
                body.faces()
                    .map(|(f, _)| f)
                    .find(|&f| faces(body, f, V::new(0.0, 0.0, z)))
                    .unwrap()
            };
            let (top, bottom) = (facing(&body, 1.0), facing(&body, -1.0));
            let of: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
            graft_in(&mut body, &tool.reverted());
            let lid = body
                .faces()
                .map(|(f, _)| f)
                .find(|&f| !of.contains(&f) && faces(&body, f, V::new(0.0, 0.0, -1.0)))
                .unwrap();
            let carried = body.kfmrh_carried_redescriptions(top, lid).unwrap();
            body.kfmrh_describing(top, lid, &carried, tol()).unwrap();
            let minted = crate::pcurves::mint_pcurves(&mut body, tol()).is_ok();
            let ties: Vec<_> = body
                .vertices()
                .map(|(v, _)| v)
                .filter(|&v| !own.contains(&v) && at(&body, v).z.abs() < 1e-9)
                .map(|v| (crate::Cell::Vertex(v), crate::Cell::Face(bottom)))
                .collect();
            let records = crate::test_support::records(&body, ties);
            let got = validate_pseudomanifold(&body, &records, tol());
            println!(
                "[ra-floor] truth {} slope {slope:e} minted {minted}: {}",
                if down { "CROSSES" } else { "RESTS" },
                got.map_or_else(
                    |e| format!("{e:?}").chars().take(500).collect(),
                    |_| "PASSES".to_string()
                )
            );
        }
    }
}
/// What a corner hands the second order for a spline edge beside a silent kind.
#[test]
fn ra_bends() {
    let o = P::new(0.0, 0.0, 1.0);
    for kind in [
        "planes",
        "spline face",
        "cone apex",
        "one surface",
        "tangent",
    ] {
        for s in [0.0, 1.0] {
            let Ok(body) = tool(kind, V::new(0.0, 1.0, -1.0) * s) else {
                println!("[ra-bend] {kind} not built");
                continue;
            };
            let v = body
                .vertices()
                .map(|(v, _)| v)
                .find(|&v| near(at(&body, v), o))
                .unwrap();
            for (h, half) in body.half_edges.iter() {
                if half.start != v {
                    continue;
                }
                let c = body.edge(half.edge).unwrap().certified().unwrap();
                if !matches!(c.carrier(), Curve3::Nurbs(_)) {
                    continue;
                }
                let got = departure(&body, v, h, Band::linear(tol()).unwrap());
                println!(
                    "[ra-bend] {kind} slope off {s}: {}",
                    got.map_or_else(
                        |e| format!("{e:?}"),
                        |l| format!("dir {:?} bend {:?}", l.dir.unit().get(), l.bend)
                    )
                );
            }
        }
    }
}

/// The verdict where the tool's corner, turned so `up` is up, meets the narrow partner under it.
fn verdict(kind: &str, slope: V, up: V) -> Result<TouchVerdict, String> {
    let o = P::new(0.0, 0.0, 1.0);
    let mut body = tool(kind, slope)?;
    let _ = crate::pcurves::mint_pcurves(&mut body, tol());
    let ax = up.cross(V::unit_z());
    let m = Affine3::rotation_about_axis(o, ax.normalize(), ax.norm().atan2(up.z));
    let m = geom_core::test_support::rigid(&m, tol());
    let mut body = crate::transform_rigid(&body, &m).map_err(|e| format!("{e:?}"))?;
    let own = body
        .vertices()
        .map(|(v, _)| v)
        .find(|&v| near(at(&body, v), o))
        .unwrap();
    let ray = |k: f64| {
        let x = 0.4 + k * core::f64::consts::TAU / 3.0;
        V::new(x.cos(), x.sin(), -0.087)
    };
    let (a, b, c) = (ray(0.0), ray(2.0), ray(1.0));
    let (a, b) = if a.cross(b).dot(c) > 0.0 {
        (a, b)
    } else {
        (b, a)
    };
    let part = crate::test_support_fixtures::mapped_cube::<f64>(
        move |u, v, w| o + a * u + b * v + c * w,
        tol(),
    );
    let before: BTreeSet<VertexKey> = body.vertices.keys().collect();
    graft_in(&mut body, &part);
    let other = body
        .vertices
        .keys()
        .find(|&v| !before.contains(&v) && near(at(&body, v), o))
        .unwrap();
    let (old, key) = (body.vertices[other].point, body.vertices[own].point);
    body.vertices[other].point = key;
    body.points.remove(old);
    let (geo, ties) = (snapshot(&body), Ties::default());
    let keys = touch_keys(&geo, &ties, &[other]).unwrap();
    let sol = census_entity_solid(&body, EntityId::Vertex(other)).unwrap();
    Ok(self_touch_verdict(
        &body,
        &geo,
        &ties,
        sol,
        &keys,
        geo.vmap[&other],
        Band::linear(tol()).unwrap(),
    ))
}
#[test]
fn ra_corner_fuzz() {
    let n: u64 = std::env::var("RA_N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(150);
    let most: f64 = std::env::var("RA_SLOPE")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1.0);
    for kind in ["planes", "spline face", "one surface", "tangent"] {
        let l = kind == "one surface" || kind == "tangent";
        let r = core::f64::consts::FRAC_1_SQRT_2;
        let mut rays = vec![
            V::new(1.0, 0.0, 0.0),
            V::new(0.0, 1.0, 0.0),
            V::new(0.0, 0.0, -1.0),
        ];
        if l {
            rays.push(V::new(-r, -r, 0.0));
        }
        let along = if l { rays[3] } else { rays[0] };
        let mut tally: std::collections::BTreeMap<(bool, String), usize> = Default::default();
        let mut shown = 0;
        for i in 0..n {
            let mut x = 0x9e37_79b9_7f4a_7c15u64.wrapping_mul(i + 1);
            let mut next = || {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                (x >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
            };
            let up = V::new(next(), next(), next()).normalize();
            let lift = V::new(next(), next(), next());
            let lift = (lift - along * along.dot(lift)).normalize() * (most * (0.6 + 0.4 * next()));
            let low = rays.iter().map(|r| r.dot(up)).fold(f64::INFINITY, f64::min);
            let crosses = if low > 0.02 {
                false
            } else if low < -0.25 && low > -0.7 {
                true
            } else {
                continue;
            };
            let got = match verdict(kind, lift, up) {
                Ok(g) => g,
                Err(e) => {
                    *tally
                        .entry((
                            crosses,
                            format!("not built {}", &e.chars().take(150).collect::<String>()),
                        ))
                        .or_default() += 1;
                    continue;
                }
            };
            let name = match &got {
                TouchVerdict::Rest(_) => "Rest".to_string(),
                TouchVerdict::Crossing => "Crossing".into(),
                TouchVerdict::Unread(w) => format!("{w:?}"),
            };
            if name == "Rest" && crosses && shown < 4 {
                shown += 1;
                println!("[ra-fuzz] WRONG REST {kind} up {up:?} slope {lift:?} low {low}");
            }
            *tally.entry((crosses, name)).or_default() += 1;
        }
        println!("[ra-fuzz] {kind} slope<={most} (truth crosses, verdict): {tally:?}");
    }
}
