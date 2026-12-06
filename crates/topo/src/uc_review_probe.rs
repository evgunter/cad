// REVIEW PROBE (head only): the table and the scans. See uc_review_common.rs.

/// The near sets tried at vertex `i` (0-based) of a `k`-gon: the edges
/// into and out of it are `i` and `i + 1`.
fn nears(i: usize, k: usize) -> Vec<(Vec<usize>, Vec<VertexKey>)> {
    let (e_in, e_out) = (i, (i + 1) % k);
    let v = vertex((i + 1) as u64);
    let w = vertex(((i + 1) % k + 1) as u64);
    let far = (0..k).find(|e| *e != e_in && *e != e_out);
    let mut out = vec![
        (vec![], vec![v]),
        (vec![e_in], vec![]),
        (vec![e_out], vec![]),
        (vec![e_in, e_out], vec![]),
        (vec![e_in], vec![v]),
        (vec![e_out], vec![v]),
        (vec![], vec![v, w]),
    ];
    if let Some(f) = far {
        out.push((vec![f], vec![v]));
    }
    out
}

/// **Table: which chart reads each corner.** For each fixture, vertex and
/// near set: the stored chart and every pose of the face, each as `L`
/// (the walls are all coordinate lines), `C` (`corner_read` reads it) or
/// `-`; a pose is marked `*` where it is of a circle through the vertex.
/// Flags a vertex read ONLY by a pose of a circle not through it (the
/// "narrowed to reach" mutant's witness) and one read only by the stored
/// chart (the "stored chart dropped" mutant's).
#[test]
fn table_of_which_chart_reads_each_corner() {
    let s = sphere();
    for (name, planes) in fixtures() {
        let (b, verts) = polygon(&planes);
        let k = planes.len();
        let face_poses = FacePoses::default();
        let all = face_poses.get(&s, &b, band());
        println!(
            "FIXTURE {name}: {} poses, of edges {:?}; iso {:?}; curved {:?}",
            all.len(),
            all.iter().map(|p| p.edges.clone()).collect::<Vec<_>>(),
            b.edges
                .iter()
                .map(|e| e.uses[0].iso.map(|i| i.held))
                .collect::<Vec<_>>(),
            b.edges.iter().map(|e| is_curved(&s, e)).collect::<Vec<_>>(),
        );
        for i in 0..k {
            let v = vertex((i + 1) as u64);
            let at_v = [i, (i + 1) % k];
            for (ne, nv) in nears(i, k) {
                let mark = |sf: &Surface<Interval>, cb: &Boundary| {
                    if lines(cb, &at_v) {
                        'L'
                    } else if corner_read(sf, cb, false, &at_v, &ne, &nv, v, band()) {
                        'C'
                    } else {
                        '-'
                    }
                };
                let st = mark(&s, &b);
                let ps: Vec<(char, bool)> = all
                    .iter()
                    .map(|p| {
                        (
                            mark(&p.surface, &p.boundary),
                            p.edges.iter().any(|e| at_v.contains(e)),
                        )
                    })
                    .collect();
                let through = ps.iter().any(|&(m, t)| t && m != '-');
                let off = ps.iter().any(|&(m, t)| !t && m != '-');
                let flag = if st == '-' && !through && off {
                    "  <== READ ONLY BY A POSE OF A CIRCLE NOT THROUGH v"
                } else if st != '-' && !through && !off {
                    "  <== read only by the stored chart"
                } else {
                    ""
                };
                println!(
                    "  v{} {:?} near ({ne:?},{}) stored {st} poses {}{flag}",
                    i + 1,
                    chart_of(verts[i]),
                    nv.len(),
                    ps.iter()
                        .map(|&(m, t)| format!("{m}{}", if t { "*" } else { "" }))
                        .collect::<Vec<_>>()
                        .join(" "),
                );
            }
        }
    }
}

/// **Scan of cells about each vertex**, over every fixture and near set:
/// - claim 2: a cell typed `Structural` at `v`, and a smaller cell inside
///   it that holds `v` and is READ under the same near set;
/// - claim 3: a cell whose `unread` is non-empty while a pose in its
///   reach presents it (main's guard would have let the pose be tried);
/// - claim 5: a cell on which the posed ask over the poses in reach, or
///   without the stored chart, answers differently from the ask over
///   the stored chart and every pose.
#[test]
fn scan_of_cells_about_each_vertex() {
    let s = sphere();
    for (name, planes) in fixtures() {
        let (b, verts) = polygon(&planes);
        let k = planes.len();
        let (mut cells, mut holding) = (0usize, 0usize);
        let (mut stuck_v, mut child_read, mut pose_presents, mut reach_diff, mut stored_diff) =
            (0usize, 0usize, 0usize, 0usize, 0usize);
        let mut main_diff = 0usize;
        let mut tally: BTreeMap<String, usize> = BTreeMap::new();
        for i in 0..k {
            let v = vertex((i + 1) as u64);
            let c = chart_of(verts[i]);
            for (ne, nv) in nears(i, k) {
                // (rectangle, result, holds v)
                let mut seen: Vec<(((f64, f64), (f64, f64)), Got)> = Vec::new();
                for depth in 0..11 {
                    let w = 0.45 * 0.5f64.powi(depth);
                    for &(fu, fv) in &[
                        (0.5, 0.5),
                        (0.1, 0.5),
                        (0.9, 0.5),
                        (0.5, 0.1),
                        (0.5, 0.9),
                        (0.15, 0.2),
                        (0.85, 0.8),
                        (0.2, 0.85),
                        (0.8, 0.15),
                        (-0.05, 0.5),
                        (0.5, -0.05),
                        (1.05, 0.5),
                        (0.5, 1.05),
                    ] {
                        let cell = (
                            (c.0 - w * fu, c.0 + w * (1.0 - fu)),
                            (
                                (c.1 - w * fv).max(-1.55),
                                (c.1 + w * (1.0 - fv)).min(1.55),
                            ),
                        );
                        cells += 1;
                        let (got, local) = present_at(&s, &b, cell, (&ne, &nv));
                        if !local.vertices.contains(&v) {
                            continue;
                        }
                        holding += 1;
                        let key = match &got {
                            Got::Stuck(Stuck::Vertices(vs)) => format!(
                                "Stuck{:?}",
                                vs.iter()
                                    .map(|x| (1..=k as u64).find(|n| vertex(*n) == *x).unwrap())
                                    .collect::<Vec<_>>()
                            ),
                            other => format!("{other:?}"),
                        };
                        *tally
                            .entry(format!("v{} near({ne:?},{}) {key}", i + 1, nv.len()))
                            .or_default() += 1;
                        // The posed ask's three sets, and whether a pose in
                        // reach presents.
                        let ball = chart_ball(&s, cell.0, cell.1);
                        let piece = piece_of(&s, &b, cell, &local, ball);
                        let face_poses = FacePoses::default();
                        let set = poses_of(&piece, &ne, &nv, band(), &face_poses);
                        let all = face_poses.get(&s, &b, band());
                        let walls: Vec<usize> = local.edges.clone();
                        let stored_chart: Chart<'_> = (&s, &b, false);
                        let in_reach: Vec<Chart<'_>> = core::iter::once(stored_chart)
                            .chain(
                                all.iter()
                                    .filter(|p| p.edges.iter().any(|e| local.edges.contains(e)))
                                    .map(|p| (&p.surface, &p.boundary, false)),
                            )
                            .collect();
                        let no_stored: Vec<Chart<'_>> =
                            all.iter().map(|p| (&p.surface, &p.boundary, false)).collect();
                        let charted: Vec<&FacePose> = all
                            .iter()
                            .filter(|p| p.edges.iter().any(|e| local.edges.contains(e)))
                            .collect();
                        let was = unread_corner_main(&piece, &charted, &ne, &nv, band());
                        if was.map(|x| vec![x]).unwrap_or_default() != set.unread {
                            main_diff += 1;
                        }
                        if unread_corners(&piece, &walls, &in_reach, &ne, &nv, band())
                            != set.unread
                        {
                            reach_diff += 1;
                            println!(
                                "  REACH-ONLY DIFFERS {name} v{} near ({ne:?},{}) cell {cell:?} local {local:?} every {:?}",
                                i + 1,
                                nv.len(),
                                set.unread
                            );
                        }
                        if unread_corners(&piece, &walls, &no_stored, &ne, &nv, band())
                            != set.unread
                        {
                            stored_diff += 1;
                        }
                        if !set.unread.is_empty() {
                            let would = set.poses.iter().any(|p| {
                                let posed = Piece {
                                    face: piece.face,
                                    surface: &p.pose.surface,
                                    whole: false,
                                    boundary: &p.pose.boundary,
                                    u: p.x,
                                    v: p.y,
                                    local: &p.local,
                                    ball: p.ball,
                                };
                                matches!(
                                    present_chart_in(&posed, &ne, &nv, band(), true),
                                    Ok(Presentation::Of(_) | Presentation::Pair(..))
                                )
                            });
                            if would {
                                pose_presents += 1;
                                println!(
                                    "  UNREAD {:?} YET A POSE IN REACH PRESENTS: {name} v{} near ({ne:?},{}) cell {cell:?} main's {was:?} final {got:?}",
                                    set.unread,
                                    i + 1,
                                    nv.len()
                                );
                            }
                        }
                        seen.push((cell, got));
                    }
                }
                let inside = |a: ((f64, f64), (f64, f64)), p: ((f64, f64), (f64, f64))| {
                    p.0.0 <= a.0.0 && a.0.1 <= p.0.1 && p.1.0 <= a.1.0 && a.1.1 <= p.1.1
                };
                for (parent, got) in &seen {
                    let Got::Stuck(Stuck::Vertices(vs)) = got else {
                        continue;
                    };
                    if !vs.contains(&v) {
                        continue;
                    }
                    stuck_v += 1;
                    for (child, g) in &seen {
                        if inside(*child, *parent) && *g == Got::Read {
                            child_read += 1;
                            println!(
                                "  STRUCTURAL PARENT, READ CHILD: {name} v{} near ({ne:?},{}) parent {parent:?} child {child:?}",
                                i + 1,
                                nv.len()
                            );
                        }
                    }
                }
            }
        }
        println!(
            "SCAN {name}: cells {cells}, holding their vertex {holding}; Structural at v {stuck_v}, with a READ smaller cell {child_read}; unread yet a pose in reach presents {pose_presents}; reach-only differs {reach_diff}; stored-dropped differs {stored_diff}; main's predicate differs {main_diff}"
        );
        for (key, n) in &tally {
            println!("    {key}: {n}");
        }
    }
}

/// The generic builder against the hand-built `triangle()`: one answer on
/// every cell of a grid, under each near set of the rows.
#[test]
fn the_generic_triangle_is_the_rows_triangle() {
    let s = sphere();
    let hand = charted(triangle());
    let (mine, _) = polygon(&[(x(), A), (y(), A), (z(), 0.0)]);
    // hand: edges 0,1,2 = x-circle, y-circle, equator; vertices 1=E1, 3=T, 2=E2.
    // mine: edges the same; vertices 1=T, 2=E2, 3=E1.
    let map = |v: u64| match v {
        1 => 3,
        2 => 2,
        _ => 1,
    };
    let (mut n, mut differ) = (0, 0);
    for (ne, nv) in [
        (vec![], vec![1u64]),
        (vec![], vec![3]),
        (vec![], vec![1, 3]),
        (vec![0], vec![]),
        (vec![1], vec![]),
        (vec![2], vec![]),
        (vec![0, 1], vec![]),
    ] {
        let hand_nv: Vec<VertexKey> = nv.iter().map(|&v| vertex(v)).collect();
        let mine_nv: Vec<VertexKey> = nv.iter().map(|&v| vertex(map(v))).collect();
        for iu in 0..14 {
            for iv in 0..14 {
                for w in [0.4, 0.1, 0.02] {
                    let cell = (
                        (0.1 + 0.1 * iu as f64, 0.1 + 0.1 * iu as f64 + w),
                        (-0.05 + 0.1 * iv as f64, -0.05 + 0.1 * iv as f64 + w),
                    );
                    let a = present_at(&s, &hand, cell, (&ne, &hand_nv)).0;
                    let b = present_at(&s, &mine, cell, (&ne, &mine_nv)).0;
                    let a = match a {
                        Got::Stuck(Stuck::Vertices(vs)) => Got::Stuck(Stuck::Vertices(
                            vs.iter()
                                .map(|x| {
                                    vertex(map((1..=3u64).find(|n| vertex(*n) == *x).unwrap()))
                                })
                                .collect(),
                        )),
                        o => o,
                    };
                    n += 1;
                    if a != b {
                        differ += 1;
                        if differ < 10 {
                            println!("  differ at {cell:?} near ({ne:?},{nv:?}): hand {a:?} mine {b:?}");
                        }
                    }
                }
            }
        }
    }
    println!("GENERIC VS HAND TRIANGLE: {n} cells, {differ} differ");
}

/// **Claim 3, large cells**: cells large enough to hold two or more
/// vertices, under near sets of two or more shared vertices or a shared
/// edge and a vertex off it (each filtered to the cell's reach, as
/// `Near::of` does). Counts the cells whose `unread` is non-empty while a
/// pose in reach presents them, and of those the ones main's guarded
/// predicate left to the poses (main presents, the head refuses).
#[test]
fn large_cells_with_two_shared_vertices() {
    let s = sphere();
    for (name, planes) in fixtures() {
        let (b, verts) = polygon(&planes);
        let k = planes.len();
        let charts: Vec<(f64, f64)> = verts.iter().map(|p| chart_of(*p)).collect();
        let lo = |ax: usize| charts.iter().map(|c| if ax == 0 { c.0 } else { c.1 }).fold(f64::INFINITY, f64::min);
        let hi = |ax: usize| charts.iter().map(|c| if ax == 0 { c.0 } else { c.1 }).fold(f64::NEG_INFINITY, f64::max);
        let mut shared: Vec<(Vec<usize>, Vec<VertexKey>)> = Vec::new();
        for i in 0..k {
            for j in (i + 1)..k {
                shared.push((vec![], vec![vertex((i + 1) as u64), vertex((j + 1) as u64)]));
            }
        }
        shared.push((vec![], (1..=k as u64).map(vertex).collect()));
        for e in 0..k {
            // edge e runs from vertex e (1-based: e) to vertex e + 1.
            let off: Vec<VertexKey> = (0..k)
                .filter(|&i| i != e && i != (e + k - 1) % k)
                .map(|i| vertex((i + 1) as u64))
                .collect();
            shared.push((vec![e], off));
        }
        let (mut asked, mut two, mut unread_n, mut pose_presents, mut main_presents) = (0, 0, 0, 0, 0);
        let mut finals: BTreeMap<String, usize> = BTreeMap::new();
        for w in [1.6, 1.1, 0.7, 0.45] {
            let steps = 7;
            for iu in 0..steps {
                for iv in 0..steps {
                    let cu = lo(0) - 0.15 + (hi(0) - lo(0) + 0.3) * iu as f64 / (steps - 1) as f64;
                    let cv = lo(1) - 0.15 + (hi(1) - lo(1) + 0.3) * iv as f64 / (steps - 1) as f64;
                    let cell = (
                        (cu - 0.5 * w, cu + 0.5 * w),
                        ((cv - 0.5 * w).max(-1.55), (cv + 0.5 * w).min(1.55)),
                    );
                    let (local, ball) = reach(&s, &b, cell);
                    for (se, sv) in &shared {
                        let ne: Vec<usize> = se.iter().copied().filter(|e| local.edges.contains(e)).collect();
                        let nv: Vec<VertexKey> = sv.iter().copied().filter(|v| local.vertices.contains(v)).collect();
                        if ne.is_empty() && nv.is_empty() {
                            continue;
                        }
                        asked += 1;
                        if nv.len() >= 2 {
                            two += 1;
                        }
                        let piece = piece_of(&s, &b, cell, &local, ball);
                        let face_poses = FacePoses::default();
                        let set = poses_of(&piece, &ne, &nv, band(), &face_poses);
                        if set.unread.is_empty() {
                            continue;
                        }
                        unread_n += 1;
                        let (got, _) = present_at(&s, &b, cell, (&ne, &nv));
                        *finals.entry(format!("{got:?}").chars().take(40).collect()).or_default() += 1;
                        let would = set.poses.iter().any(|p| {
                            let posed = Piece {
                                face: piece.face,
                                surface: &p.pose.surface,
                                whole: false,
                                boundary: &p.pose.boundary,
                                u: p.x,
                                v: p.y,
                                local: &p.local,
                                ball: p.ball,
                            };
                            matches!(
                                present_chart_in(&posed, &ne, &nv, band(), true),
                                Ok(Presentation::Of(_) | Presentation::Pair(..))
                            )
                        });
                        if would {
                            pose_presents += 1;
                            let all = face_poses.get(&s, &b, band());
                            let charted: Vec<&FacePose> = all
                                .iter()
                                .filter(|p| p.edges.iter().any(|e| local.edges.contains(e)))
                                .collect();
                            let was = unread_corner_main(&piece, &charted, &ne, &nv, band());
                            if was.is_none() {
                                main_presents += 1;
                            }
                            println!(
                                "  UNREAD {:?} YET A POSE IN REACH PRESENTS: {name} cell {cell:?} near ({ne:?}, {nv:?}) main's predicate {was:?} head's answer {got:?}",
                                set.unread
                            );
                        }
                    }
                }
            }
        }
        println!(
            "LARGE {name}: asks {asked}, with two or more shared vertices in reach {two}, unread non-empty {unread_n}, of which a pose in reach presents {pose_presents}, of which main left it to the poses {main_presents}; head's answers where unread: {finals:?}"
        );
    }
}
