// MEASUREMENT ONLY: the departure arm's non-certifying exits, counted per
// face pair, with the last cell pair each was read on.
thread_local! {
    static LAST_AT: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    static LAST_XY: std::cell::Cell<(u32, u32)> = const { std::cell::Cell::new((0, 0)) };
}
fn local_at(line: u32) -> Unpresented {
    LAST_AT.set(line);
    Unpresented::Local(None)
}
fn structural_at(line: u32, at: Stuck) -> Unpresented {
    LAST_AT.set(line);
    Unpresented::Structural(at)
}
pub(crate) type ExitKey = (FaceKey, FaceKey, &'static str, (&'static str, u32), (&'static str, u32));
pub(crate) static EXITS: std::sync::Mutex<std::collections::BTreeMap<ExitKey, (u64, [f64; 8], [usize; 4])>> =
    std::sync::Mutex::new(std::collections::BTreeMap::new());
static NOTED: std::sync::Mutex<std::collections::BTreeSet<String>> = std::sync::Mutex::new(std::collections::BTreeSet::new());
fn exit_note(
    site: &'static str,
    x: &Piece<'_>,
    y: &Piece<'_>,
    read: Option<(&Result<Presentation<'_>, Unpresented>, &Result<Presentation<'_>, Unpresented>)>,
) {
    let word = |p: &Result<Presentation<'_>, Unpresented>| match p {
        Ok(_) => "ok",
        Err(Unpresented::Structural(_)) => "Structural",
        Err(Unpresented::Collapsed(_)) => "Collapsed",
        Err(Unpresented::Local(None)) => "Local",
        Err(Unpresented::Local(Some(_))) => "LocalAxis",
    };
    let (a, b) = read.map_or(("ok", "ok"), |(a, b)| (word(a), word(b)));
    if let Some((px, py)) = read {
        for (me, it, p, q) in [(x, y, px, py), (y, x, py, px)] {
            let (vs, how) = match p {
                Err(Unpresented::Structural(Stuck::Vertices(vs))) => (vs.clone(), "structural"),
                Err(Unpresented::Local(_)) if me.local.vertices.len() == 1 && me.u.1 - me.u.0 < 1e-4 => (me.local.vertices.to_vec(), "local-deep"),
                _ => continue,
            };
            for v in vs {
                if NOTED.lock().is_ok_and(|mut n| n.insert(format!("{:?}{:?}{v:?}{site}{how}", me.face, it.face))) {
                    corner_note(me, it, v, &format!("{} {site} {how}@{}", word(q), LAST_XY.get().0.max(LAST_XY.get().1)));
                }
            }
        }
    }
    let cell = [x.u.0, x.u.1, x.v.0, x.v.1, y.u.0, y.u.1, y.v.0, y.v.1];
    let held = [x.local.edges.len(), x.local.vertices.len(), y.local.edges.len(), y.local.vertices.len()];
    if let Ok(mut m) = EXITS.lock() {
        let (lx, ly) = LAST_XY.get();
        let at = |w: &'static str, l: u32| (w, if w == "ok" || read.is_none() { 0 } else { l });
        let e = m.entry((x.face, y.face, site, at(a, lx), at(b, ly))).or_insert((0, cell, held));
        e.0 += 1;
        e.1 = cell;
        e.2 = held;
    }
}

fn corner_note(me: &Piece<'_>, it: &Piece<'_>, v: VertexKey, other: &str) {
    use std::io::Write as _;
    let Some(path) = std::env::var_os("CAD_CORNER_LOG") else { return };
    let mid = |i: Interval| 0.5 * (i.lo() + i.hi());
    let shared = |k: EdgeKey| it.boundary.edges.iter().any(|e| e.key == k);
    let mut parts = Vec::new();
    let (mut out, mut inn) = (None, None);
    let mut n = 0;
    for e in me.boundary.edges.iter().filter(|e| e.ends.contains(&v)) {
        let Some((c, (t0, t1))) = e.arc.as_ref() else { continue };
        for (end, t, away) in [(End::Start, *t0, 1.0), (End::Finish, *t1, -1.0)] {
            if e.ends[usize::from(end == End::Finish)] != v { continue; }
            let d = c.deriv(t);
            let d = [mid(d.x) * away, mid(d.y) * away, mid(d.z) * away];
            for u in &e.uses {
                n += 1;
                let leaves = u.plus == (end == End::Start);
                let q = u.image.as_ref().map(|w| { let w = &w[usize::from(end == End::Finish)]; (w.x, w.y) });
                parts.push(format!("{}{:?}/{}{}", if shared(e.key) { "S:" } else { "u:" }, c.kind(),
                    u.iso.as_ref().map_or("noiso", |i| if i.held == Axis::U { "iso-u" } else { "iso-v" }),
                    if leaves { "/out" } else { "/in" }));
                if leaves { out = Some((d, q)); } else { inn = Some((d, q)); }
            }
        }
    }
    let angle = match (out, inn) {
        (Some((o, q)), Some((i, r))) if n == 2 => {
            let nrm = q.or(r).map(|(a, b)| { let j = me.surface.jet(a, b); let c = j.du.cross(j.dv); [mid(c.x), mid(c.y), mid(c.z)] });
            let side = me.boundary.orientation().to_interior(1.0);
            let x = [o[1]*i[2]-o[2]*i[1], o[2]*i[0]-o[0]*i[2], o[0]*i[1]-o[1]*i[0]];
            let dot = o[0]*i[0]+o[1]*i[1]+o[2]*i[2];
            let nx = (x[0]*x[0]+x[1]*x[1]+x[2]*x[2]).sqrt();
            let s = nrm.map_or(0.0, |m| (m[0]*x[0]+m[1]*x[1]+m[2]*x[2]) * side);
            let a = nx.atan2(dot).to_degrees();
            format!("{:.6}", if s < 0.0 { 360.0 - a } else { a })
        }
        _ => "-".to_owned(),
    };
    parts.sort();
    let line = format!("{}\t{:?}\t{:?}\t{:?}\t{v:?}\tother {other}\tuses {n}\tangle {angle}\t{}\t{}x\n",
        std::env::var("NEXTEST_TEST_NAME").unwrap_or_default(), me.surface.kind(), it.surface.kind(), me.face, parts.join(" , "), me.local.vertices.len());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) { let _ = f.write_all(line.as_bytes()); }
}
