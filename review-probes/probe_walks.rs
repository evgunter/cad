/// A wall over the x axis, `x` in `[0, 1]`, quadratic along it and
/// straight across, leaving it by `steps` at its three control points.
fn zz_ruled(steps: [[f64; 3]; 3]) -> Surface<f64> {
    let control = [0.0, 0.5, 1.0]
        .into_iter()
        .zip(steps)
        .flat_map(|(x, [dx, dy, dz])| [Point3::new(x, 0.0, 0.0), Point3::new(x + dx, dy, dz)]);
    let ku = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2);
    let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1);
    let chart = geom::NurbsSurface::new(ku.unwrap(), kv.unwrap(), control.collect(), vec![1.0; 6]);
    Surface::Nurbs(std::sync::Arc::new(chart.unwrap()))
}

fn zz_walk<'a>(
    (plus, plus_row): (&'a Surface<f64>, bool),
    (minus, minus_row): (&'a Surface<f64>, bool),
    senses: [crate::FaceSense; 2],
    axis: &'a geom::Curve3<f64>,
    (t0, t1): (f64, f64),
) -> WedgeWalk<'a, f64> {
    let row = || crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
    WedgeWalk::along_edge(face(plus, senses[0]), face(minus, senses[1]), axis, t0, t1)
        .on_rows(plus_row.then(row), minus_row.then(row))
        .bounded_by(Some(crate::NurbsLane::<f64>::certified()))
}

fn zz_rng(seed: &mut u64) -> f64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 11) as f64 / (1_u64 << 53) as f64
}

/// A crease that one piece of the cover decides whole: which way it
/// turns beside each end.
#[test]
fn zz_turn_beside_of_a_plain_crease_at_both_ends() {
    let reach = crate::ReachBounds::exact(fixture_lever(1.0));
    let floor = plane(Vec3::unit_z());
    let axis = line(0.0, 1.0);
    let n = crate::FaceSense::ALONG;
    for (what, steps) in [
        ("open at both ends", [[0.0, 1.0, 1.0]; 3]),
        (
            "folds at the finish",
            [[0.0, -1.0, 1.0], [0.0, -1.0, 0.5], [0.0, -1.0, 0.0]],
        ),
        (
            "folds at the start",
            [[0.0, -1.0, 0.0], [0.0, -1.0, 0.5], [0.0, -1.0, 1.0]],
        ),
    ] {
        let wall = zz_ruled(steps);
        let walk = zz_walk((&wall, true), (&floor, false), [n, n], &axis, (0.0, 1.0));
        println!(
            "ZZ {what}: class {:?} start {:?} finish {:?} stands {:?} {:?}",
            edge_wedge_over(&walk, reach, band()),
            walk.turn_beside(EdgeEnd::Start, reach, band()),
            walk.turn_beside(EdgeEnd::Finish, reach, band()),
            walk.stands_at(EdgeEnd::Start, reach, band())
                .map(|r| r.map_err(|e| e.rung())),
            walk.stands_at(EdgeEnd::Finish, reach, band())
                .map(|r| r.map_err(|e| e.rung())),
        );
    }
}

/// A wall in the floor's own plane, its first knot span across `h` long.
#[test]
fn zz_a_flat_wall_with_a_short_first_span() {
    let reach = crate::ReachBounds::exact(fixture_lever(1.0));
    let floor = plane(Vec3::unit_z());
    let axis = line(0.0, 1.0);
    let e = band().zero();
    for h in [0.5, 1e3 * e, 30.0 * e, 3.0 * e, 0.3 * e, 1e-3 * e] {
        for p in [1, 3] {
            let wall = wall_off_its_edge(p, h, &[0.0, 0.0], 0.0);
            let row = crate::Pcurve::iso_row(0.0, (-1.0, 1.0), (-1.0, 1.0));
            let walk = WedgeWalk::along_edge(
                face(&wall, crate::FaceSense::ALONG),
                face(&floor, crate::FaceSense::ALONG),
                &axis,
                -1.0,
                1.0,
            )
            .on_rows(Some(row), None);
            println!(
                "ZZ h {h:e} degree {p}: {:?}",
                walk.stands_at(EdgeEnd::Start, reach, band())
                    .map(|r| r.map_err(|e| e.rung()))
            );
        }
    }
}

/// A wall that folds at 0.31, and whose second turn, at 0.69, leaves
/// the edge by `near` alone.
#[test]
fn zz_a_decided_fold_beside_an_undecided_turn() {
    let reach = crate::ReachBounds::exact(fixture_lever(1.0));
    let floor = plane(Vec3::unit_z());
    let axis = line(0.0, 1.0);
    let n = crate::FaceSense::ALONG;
    for (p, q) in [
        (0.31, 0.69),
        (1e-4, 0.9999),
        (1e-3, 0.999),
        (1e-2, 0.99),
        (1e-5, 0.9999),
    ] {
        for near in [0.0, 1.5 * band().zero(), 3.0 * band().zero(), 0.1] {
            // dz = (x - p)(x - q); dy = -(x - q)^2 - near, off the stations.
            let dz = [p * q, p * q - (p + q) / 2.0, p * q - (p + q) + 1.0];
            let dy = [-q * q, -q * q + q, -(1.0 - q) * (1.0 - q)].map(|y| y - near);
            let wall = zz_ruled([0, 1, 2].map(|k| [0.0, dy[k], dz[k]]));
            let walk = zz_walk((&wall, true), (&floor, false), [n, n], &axis, (0.0, 1.0));
            println!(
                "ZZ p {p} q {q} near {near:e}: class {} changes {:?}",
                match edge_wedge_over(&walk, reach, band()) {
                    WedgeVerdict::InBand(e) => format!("InBand {:?}", e.rung()),
                    v => format!("{v:?}"),
                },
                walk.changes(reach, band()).map(|r| r
                    .map(|c| c.iter().map(|c| (c.t, c.kind)).collect::<Vec<_>>())
                    .map_err(|e| e.rung()))
            );
        }
    }
}

/// `stands_at` and `turn_beside` of the two pieces of an edge cut at a
/// change against what `changes` says of it on the whole edge.
#[test]
fn zz_a_cut_reads_as_the_whole_edge_did() {
    let e = band().zero();
    let (mut bad, mut seen) = (Vec::new(), std::collections::BTreeMap::new());
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    let axis = line(0.0, 1.0);
    let floor = plane(Vec3::unit_z());
    for case in 0..1500 {
        let reach =
            crate::ReachBounds::exact(fixture_lever([1.0, 1e-3, 1e-5][case % 3].max(300.0 * e)));
        let mut walls = [(); 2]
            .map(|()| zz_ruled([(); 3].map(|()| [(); 3].map(|()| 2.0 * zz_rng(&mut seed) - 1.0))));
        if case % 5 == 0 {
            // One that pinches: no way off the edge at x = p.
            let p = 0.2 + 0.6 * zz_rng(&mut seed);
            let way = [(); 3].map(|()| 2.0 * zz_rng(&mut seed) - 1.0);
            walls[0] = zz_ruled([0.0, 0.5, 1.0].map(|x| way.map(|w| w * (x - p))));
        }
        let sense = |b: bool| {
            if b {
                crate::FaceSense::AGAINST
            } else {
                crate::FaceSense::ALONG
            }
        };
        let senses = [sense(case % 2 == 0), sense(case % 4 < 2)];
        let faces = match case % 3 {
            0 => [(&walls[0], true), (&floor, false)],
            1 => [(&floor, false), (&walls[0], true)],
            _ => [(&walls[0], true), (&walls[1], true)],
        };
        let walk = |span| zz_walk(faces[0], faces[1], senses, &axis, span);
        let Some(Ok(changes)) = walk((0.0, 1.0)).changes(reach, band()) else {
            *seen.entry("unread".to_owned()).or_insert(0) += 1;
            continue;
        };
        for (k, change) in changes.iter().enumerate() {
            let from = if k == 0 { 0.0 } else { changes[k - 1].t };
            let to = changes.get(k + 1).map_or(1.0, |c| c.t);
            *seen.entry(format!("{:?}", change.kind)).or_insert(0) += 1;
            for (piece, end, turn) in [
                ((from, change.t), EdgeEnd::Finish, false),
                ((change.t, to), EdgeEnd::Start, true),
            ] {
                let cut = walk(piece);
                let stands = cut.stands_at(end, reach, band());
                if stands != Some(Ok(change.kind)) {
                    bad.push(format!("STANDS case {case} {change:?} {end:?} {stands:?}"));
                }
                // What check 4 has: a class, silence (`Span`), or a finding.
                let class = match edge_wedge_over(&cut, reach, band()) {
                    WedgeVerdict::Crease { .. } => "crease",
                    WedgeVerdict::InBand(e) if e.rung() == WedgeRung::Span => "SILENT",
                    _ => "finding",
                };
                let class = format!("{class} {:?}", change.kind);
                let got = cut.turn_beside(end, reach, band());
                let want = if turn {
                    change.to
                } else {
                    match change.to {
                        Convexity::Convex => Convexity::Concave,
                        Convexity::Concave => Convexity::Convex,
                    }
                };
                if got != Some(want) {
                    let key = format!(
                        "turn {end:?} read {} class {class}",
                        if got.is_none() { "None" } else { "WRONG" }
                    );
                    *seen.entry(key).or_insert(0) += 1;
                } else {
                    *seen
                        .entry(format!("turn {end:?} right class {class}"))
                        .or_insert(0) += 1;
                }
            }
        }
    }
    println!("ZZ {seen:#?}");
    println!("ZZ {} bad", bad.len());
    for b in bad.iter().take(20) {
        println!("ZZ {b}");
    }
}

/// `turn_beside` of an edge a few bands long, and of one that turns
/// again `far` from its end.
#[test]
fn zz_short_edges_and_a_second_turn() {
    let reach = crate::ReachBounds::exact(fixture_lever(1.0));
    let floor = plane(Vec3::unit_z());
    let n = crate::FaceSense::ALONG;
    let e = band().zero();
    let axis = line(0.0, 1.0);
    // The sine closes at x = 0, folded, and is of one sign past it.
    let wall = zz_ruled([[0.0, -1.0, 0.0], [0.0, -1.0, 0.5], [0.0, -1.0, 1.0]]);
    for long in [0.5, 1.0, 1.5, 2.0, 3.0, 5.0, 8.0, 12.0, 20.0, 1e3, 1e6] {
        let to = (long * e).min(1.0);
        let row = crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
        if crate::PcurveCache::certify(row, 0.0, to, &axis, &wall, band()).is_err() {
            println!("ZZ {long} eps: no certificate");
            continue;
        }
        let walk = zz_walk((&wall, true), (&floor, false), [n, n], &axis, (0.0, to));
        println!(
            "ZZ {long} eps: class {:?} beside {:?} {:?}",
            edge_wedge_over(&walk, reach, band()),
            walk.turn_beside(EdgeEnd::Start, reach, band()),
            walk.turn_beside(EdgeEnd::Finish, reach, band())
        );
    }
    // dz = (x - far)(1 - x) + ...: turns at `far`.
    for far in [0.3 * e, 2.0 * e, 30.0 * e, 1e3 * e, 1e-3, 0.3] {
        let wall = zz_ruled([
            [0.0, -1.0, -far],
            [0.0, -1.0, 0.5 - far],
            [0.0, -1.0, 1.0 - far],
        ]);
        let walk = zz_walk((&wall, true), (&floor, false), [n, n], &axis, (0.0, 1.0));
        println!(
            "ZZ turns at {far:e}: class {} beside {:?} {:?} changes {:?}",
            matches!(
                edge_wedge_over(&walk, reach, band()),
                WedgeVerdict::Crease { .. }
            ),
            walk.turn_beside(EdgeEnd::Start, reach, band()),
            walk.turn_beside(EdgeEnd::Finish, reach, band()),
            walk.changes(reach, band())
                .map(|r| r.map(|c| c.len()).map_err(|e| e.rung()))
        );
    }
}

/// A spheroid's pole on a plane that touches it: its normal there is
/// told, as a sphere's is.
#[test]
fn zz_a_spheroids_pole_has_a_normal() {
    let reach = crate::ReachBounds::exact(fixture_lever(1.0));
    let egg = Surface::Spheroid {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, -1.5), Vec3::unit_z(), Vec3::unit_x()),
        radii: geom::SpheroidRadii::fixture(1.0, 1.5, geom_core::Tol::witness()),
    };
    let (floor, axis) = (plane(Vec3::unit_z()), line(0.0, 1.0));
    for sense in [crate::FaceSense::ALONG, crate::FaceSense::AGAINST] {
        let walk = WedgeWalk::along_edge(
            face(&egg, crate::FaceSense::ALONG),
            face(&floor, sense),
            &axis,
            0.0,
            1.0,
        );
        println!(
            "ZZ spheroid pole {sense:?}: {:?}",
            walk.stands_at(EdgeEnd::Start, reach, band())
                .map(|r| r.map_err(|e| e.rung()))
        );
    }
}
