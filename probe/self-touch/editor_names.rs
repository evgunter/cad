#![allow(warnings, clippy::all)]
use crate::blocks::{failure, run};
use crate::fixture::{self, against, band, desc, insert, len, table};
use editor_core::{Bodies, BodyRead, Node, ProfileDoc, RecipeNodeId};
use geom_core::Tol;
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { core::array::from_fn(|k| a[k] - b[k]) }
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn unit(a: [f64; 3]) -> [f64; 3] { let n = dot(a, a).sqrt(); a.map(|x| x / n) }
type Frame = ([f64; 3], [[f64; 3]; 3]);
/// The prism drawn in its own frame, and that frame.
fn prism(doc: ProfileDoc, base: &[[f64; 3]], along: [f64; 3]) -> (ProfileDoc, RecipeNodeId, Frame) {
    let q = |p: [f64; 3]| p.map(|x| 0.25 * x);
    let base: Vec<_> = base.iter().map(|&p| q(p)).collect();
    let along = q(along);
    let x = unit(sub(base[1], base[0]));
    let mut n = unit(cross(x, sub(base[2], base[0])));
    let mut out: Vec<[f64; 3]> = base.clone();
    if dot(n, along) < 0.0 { n = n.map(|x| -x); out.reverse(); }
    let y = cross(n, x);
    let o = base[0];
    let loop_ = out.iter().map(|&p| (dot(sub(p, o), x), dot(sub(p, o), y))).collect();
    let (doc, p) = insert(doc, Node::Profile(desc(vec![loop_])));
    let (doc, e) = insert(doc, Node::Extrude { profile: p.into(), distance: len(dot(along, n)), slide: [len(dot(along, x)), len(dot(along, y))] });
    (doc, e, (o, [x, y, n]))
}
/// `f` seen from `w`, as a rotation and a translation.
fn seen(w: Frame, f: Frame) -> geom_core::RigidMotion<f64> {
    let r: [[f64; 3]; 3] = core::array::from_fn(|i| core::array::from_fn(|j| dot(w.1[i], f.1[j])));
    let t = core::array::from_fn(|i| dot(w.1[i], sub(f.0, w.0)));
    let tr = r[0][0] + r[1][1] + r[2][2];
    let v = [r[2][1] - r[1][2], r[0][2] - r[2][0], r[1][0] - r[0][1]];
    let s = 0.5 * dot(v, v).sqrt();
    let by = s.atan2(0.5 * (tr - 1.0));
    let axis = if s > 1e-9 { unit(v) } else if by < 1.0 { [0.0, 0.0, 1.0] } else {
        // Half a turn: the axis is a column of R + 1.
        let k = (0..3).max_by(|&i, &j| r[i][i].total_cmp(&r[j][j])).unwrap();
        unit(core::array::from_fn(|i| r[i][k] + f64::from(i == k)))
    };
    editor_core::rotate_then_translate(axis, by, t, band()).unwrap()
}
#[test]
fn zz() {
    let text = std::fs::read_to_string(std::env::var("PIECES").unwrap()).unwrap();
    let mut docs: std::collections::BTreeMap<String, [Vec<Vec<[f64; 3]>>; 2]> = Default::default();
    for l in text.lines() {
        let p: Vec<&str> = l.split(' ').collect();
        let f: Vec<f64> = p[3..].iter().map(|x| x.parse().unwrap()).collect();
        docs.entry(format!("{} {}", p[0], p[1])).or_default()[usize::from(p[2] == "b")].push(f.chunks(3).map(|c| [c[0], c[1], c[2]]).collect());
    }
    for (name, [a, b]) in docs {
        for op in 0..6 {
            let got = std::panic::catch_unwind(|| {
                let mut doc = ProfileDoc::empty_derived("zz", Tol::witness());
                let mut world: Option<(RecipeNodeId, Frame)> = None;
                let mut sides = Vec::new();
                for ps in [&a, &b] {
                    let mut at: Option<RecipeNodeId> = None;
                    for p in ps {
                        let (base, far) = p.split_at(p.len() - 1);
                        let (d, one, f) = prism(doc, base, sub(far[0], base[0]));
                        let (d, one) = match world {
                            None => { let read = fixture::body_read(&d, one.into()); let (d, one) = insert(d, fixture::stood(BodyRead::plain(read))); world = Some((one, f)); (d, one) }
                            Some((first, w)) => against(d, first, one, &seen(w, f)),
                        };
                        doc = d;
                        at = Some(match at { None => one, Some(x) => { let (d, u) = insert(doc, Node::Union { members: Bodies::spelled(vec![x.into(), one.into()]) }); doc = d; u } });
                    }
                    sides.push(at.unwrap());
                }
                let (x, y): (BodyRead<_>, BodyRead<_>) = if op % 2 == 1 { (sides[1].into(), sides[0].into()) } else { (sides[0].into(), sides[1].into()) };
                let (doc, out) = insert(doc, match op / 2 { 0 => Node::Union { members: Bodies::spelled(vec![x, y]) }, 1 => Node::Intersect { members: Bodies::spelled(vec![x, y]) }, _ => Node::Subtract { from: x, tool: Bodies::spelled(vec![y]) } });
                let ev = run(&doc);
                match failure(&ev, out) { Some(e) => vec![format!("FAILED {}", format!("{e:?}").chars().take(300).collect::<String>())], None => { let mut v: Vec<String> = table(&ev, out).iter().map(|(n, e)| format!("{:?}", n.path)).collect(); v.sort(); v } }
            });
            let got = got.unwrap_or_else(|_| vec!["PANIC".into()]);
            for g in got { println!("N {name} {op} {g}"); }
        }
    }
}
