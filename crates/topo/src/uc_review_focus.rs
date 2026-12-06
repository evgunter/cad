// REVIEW PROBE (compiles on the base and on the head): focused ladders,
// read through `present` alone.

/// The near set a pair has on a cell: of the shared edges and vertices
/// given, those in the cell's reach (`Near::of`'s filter, one side).
fn near_in(local: &Local, edges: &[usize], vertices: &[VertexKey]) -> (Vec<usize>, Vec<VertexKey>) {
    (
        edges.iter().copied().filter(|e| local.edges.contains(e)).collect(),
        vertices.iter().copied().filter(|v| local.vertices.contains(v)).collect(),
    )
}

fn ladder(
    name: &str,
    s: &Surface<Interval>,
    b: &Boundary,
    centre: (f64, f64),
    shared: (&[usize], &[VertexKey]),
    widths: &[f64],
) {
    for &w in widths {
        let cell = (
            (centre.0 - w, centre.0 + w),
            ((centre.1 - w).max(-1.55), (centre.1 + w).min(1.55)),
        );
        let (local, _) = reach(s, b, cell);
        let (ne, nv) = near_in(&local, shared.0, shared.1);
        let (got, _) = present_at(s, b, cell, (&ne, &nv));
        println!(
            "LADDER {name} half-width {w:e}: reach edges {:?} vertices {}; near ({ne:?}, {} vertices) => {got:?}",
            local.edges,
            local.vertices.len(),
            nv.len()
        );
    }
}

const WIDTHS: [f64; 10] = [1.2, 0.9, 0.6, 0.3, 0.1, 0.03, 0.01, 1e-3, 1e-4, 1e-6];

/// The pie about the `x` pole: the cap `x >= 0.6` between two great
/// circles through the `x` axis, 0.8 rad apart. Its apex `(1, 0, 0)` is
/// vertex 2, where edges 1 and 2 (the great circles) meet; edge 0 is the
/// circle `x = 0.6`, whose pose has the apex for its pole.
#[test]
fn the_pie_apex_ladder() {
    let s = sphere();
    for (name, a, bb) in [
        ("pie(1.1, 0.3)", 1.1, 0.3),
        ("pie(0.9, 0.0: one wall the equator)", 0.9, 0.0),
        ("pie(perpendicular)", 0.3 + core::f64::consts::FRAC_PI_2, 0.3),
    ] {
        let (b, _) = polygon(&[
            ([1.0, 0.0, 0.0], 0.6),
            ([0.0, a.sin(), -a.cos()], 0.0),
            ([0.0, -bb.sin(), bb.cos()], 0.0),
        ]);
        ladder(&format!("{name} apex shared alone"), &s, &b, (0.0, 0.0), (&[], &[vertex(2)]), &WIDTHS);
        ladder(&format!("{name} apex and the cap circle shared"), &s, &b, (0.0, 0.0), (&[0], &[vertex(2)]), &WIDTHS);
    }
}

/// The rows' triangle (hand-built): edges 0 `x = A` (E1 to T), 1 `y = A`
/// (T to E2), 2 the equator; vertices 1 = E1, 2 = E2, 3 = T.
#[test]
fn the_triangle_ladders() {
    let (s, b) = (sphere(), charted(triangle()));
    let (sa, h) = (across(A), (1.0 - 2.0 * A * A).sqrt());
    let e1 = (sa.atan2(A), 0.0);
    let e2 = (A.atan2(sa), 0.0);
    let t = (core::f64::consts::FRAC_PI_4, h.asin());
    // claim 4: two shared vertices, E1 read and T unread.
    ladder("triangle, E1 and T shared, toward T", &s, &b, t, (&[], &[vertex(1), vertex(3)]), &WIDTHS);
    ladder("triangle, E1 and T shared, toward E1", &s, &b, e1, (&[], &[vertex(1), vertex(3)]), &WIDTHS);
    // claim 4: a shared vertex and a shared edge not through it.
    ladder("triangle, equator and T shared, toward T", &s, &b, t, (&[2], &[vertex(3)]), &WIDTHS);
    ladder("triangle, x-circle and E2 shared, toward E2", &s, &b, e2, (&[0], &[vertex(2)]), &WIDTHS);
    ladder("triangle, y-circle and E1 shared, toward E1", &s, &b, e1, (&[1], &[vertex(1)]), &WIDTHS);
    // both circles shared (T their common end).
    ladder("triangle, both circles shared, toward T", &s, &b, t, (&[0, 1], &[]), &WIDTHS);
    ladder("triangle, both circles shared, toward E1", &s, &b, e1, (&[0, 1], &[]), &WIDTHS);
    for (name, cell, ne, nv) in [
        ("whole triangle, x-circle and E2", ((0.2, 1.4), (-0.05, 1.25)), vec![0usize], vec![vertex(2)]),
        ("whole triangle, y-circle and E1", ((0.2, 1.4), (-0.05, 1.25)), vec![1], vec![vertex(1)]),
        ("whole triangle, equator and T", ((0.2, 1.4), (-0.05, 1.25)), vec![2], vec![vertex(3)]),
        ("whole triangle, E1 and T", ((0.2, 1.4), (-0.05, 1.25)), vec![], vec![vertex(1), vertex(3)]),
        ("whole triangle, E1, E2 and T", ((0.2, 1.4), (-0.05, 1.25)), vec![], vec![vertex(1), vertex(2), vertex(3)]),
    ] {
        let (got, local) = present_at(&s, &b, cell, (&ne, &nv));
        println!("CELL {name}: reach {local:?} => {got:?}");
    }
}

/// The halving row's three hard-coded halves: what each child reads, and
/// whether it holds any of the face.
#[test]
fn the_rows_three_halves() {
    let (s, b) = (sphere(), charted(triangle()));
    let at = [vertex(1), vertex(3)];
    for (parent, child) in [
        (((0.2, 0.275), (0.6, 1.25)), ((0.2375, 0.275), (0.6, 1.25))),
        (((1.08828125, 1.09375), (0.925, 1.25)), ((1.08828125, 1.091015625), (0.925, 1.25))),
        (((0.0, 0.8), (1.2609375, 1.275)), ((0.0, 0.8), (1.2609375, 1.26796875))),
    ] {
        let (gp, lp) = present_at(&s, &b, parent, (&[], &at));
        let (gc, lc) = present_at(&s, &b, child, (&[], &at));
        println!("HALF parent {parent:?}: reach {lp:?} => {gp:?}\n     child {child:?}: reach {lc:?} => {gc:?}");
    }
}

/// Cells holding a vertex but not both the arcs that end at it
/// (`Local::of` decides points and arcs apart).
#[test]
fn cells_holding_a_vertex_without_its_arcs() {
    let s = sphere();
    for (name, planes) in fixtures() {
        let (b, verts) = polygon(&planes);
        let k = planes.len();
        let (mut holding, mut missing) = (0usize, 0usize);
        for i in 0..k {
            let c = chart_of(verts[i]);
            for depth in 0..40 {
                let w = 0.45 * 0.5f64.powi(depth);
                for fu in [-0.3, -0.05, 0.1, 0.5, 0.9, 1.05, 1.3] {
                    for fv in [-0.3, -0.05, 0.1, 0.5, 0.9, 1.05, 1.3] {
                        let cell = (
                            (c.0 - w * fu, c.0 + w * (1.0 - fu)),
                            ((c.1 - w * fv).max(-1.55), (c.1 + w * (1.0 - fv)).min(1.55)),
                        );
                        let (local, _) = reach(&s, &b, cell);
                        if local.vertices.contains(&vertex((i + 1) as u64)) {
                            holding += 1;
                            if !local.edges.contains(&i) || !local.edges.contains(&((i + 1) % k)) {
                                missing += 1;
                                if missing < 4 {
                                    println!("  MISSING ARC {name} v{} cell {cell:?} reach {local:?}", i + 1);
                                }
                            }
                        }
                    }
                }
            }
        }
        println!("ARCS {name}: cells holding their vertex {holding}, of which without both its arcs {missing}");
    }
}
