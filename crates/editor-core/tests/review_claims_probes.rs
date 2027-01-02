//! Throwaway probes of the release and least draft claims.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout, clippy::disallowed_methods, clippy::disallowed_types, clippy::float_cmp, clippy::indexing_slicing)]

use crate::corpus::eval;
use crate::fixture::{self, ang, fname, len};
use editor_core::mould::{DraftVerdict, ReleaseVerdict};
use editor_core::pose::{PoseDef, PoseRole, RoleRead};
use editor_core::{
    AssertionVerdict, CapEnd, DocEdit, EvalOptions, Evaluation, Node, Operand, OperandSlot,
    ProfileDoc, RecipeNodeId, RoleSeg, SiteName, SlotId, ValuePayload, apply,
};
use geom_core::Tol;

struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
}

type P2 = (f64, f64);

fn star(r: &mut R) -> Vec<P2> {
    let n = 4 + (r.u() * 5.0) as usize;
    (0..n)
        .map(|i| {
            let a = core::f64::consts::TAU * (i as f64 + r.r(-0.3, 0.3)) / n as f64;
            let q = r.r(0.5, 2.0);
            (q * a.cos(), q * a.sin())
        })
        .collect()
}

fn prism(doc: ProfileDoc, outline: Vec<P2>, h: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = fixture::insert(doc, Node::Profile(fixture::desc(vec![outline])));
    fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(h),
            slide: editor_core::straight(),
        },
    )
}

fn pull(doc: &ProfileDoc, body: RecipeNodeId, along: [f64; 3]) -> RoleRead<Operand> {
    let plane = fixture::plane_on_frame(doc, Operand::output(body, 0), [0.0; 3], along);
    RoleRead::through(plane.read, PoseRole::Z)
}

fn said(ev: &Evaluation<f64>, claim: RecipeNodeId) -> AssertionVerdict<f64> {
    match ev.value(claim).map(|v| &v.payload) {
        Some(ValuePayload::Assertion(verdict)) => verdict.clone(),
        other => panic!("a verdict, got {other:?}: {:?}", ev.node_error(claim)),
    }
}
fn rel(ev: &Evaluation<f64>, c: RecipeNodeId) -> ReleaseVerdict {
    match said(ev, c) {
        AssertionVerdict::Releases(v) => *v,
        o => panic!("{o:?}"),
    }
}
fn dra(ev: &Evaluation<f64>, c: RecipeNodeId) -> DraftVerdict {
    match said(ev, c) {
        AssertionVerdict::LeastDraft(v) => *v,
        o => panic!("{o:?}"),
    }
}

/// How deep the outline overhangs itself along the in-plane `d`: the least
/// rise of a second peak, zero where it is monotone.
fn overhang(p: &[P2], d: P2) -> f64 {
    let s: Vec<f64> = p.iter().map(|q| -q.0 * d.1 + q.1 * d.0).collect();
    let n = s.len();
    let max = (0..n).max_by(|&a, &b| s[a].total_cmp(&s[b])).unwrap();
    let min = (0..n).min_by(|&a, &b| s[a].total_cmp(&s[b])).unwrap();
    // Each chain from max to min must fall; the worst climb on it.
    let mut worst = 0.0f64;
    for step in [1, n - 1] {
        let mut low = s[max];
        let mut i = max;
        while i != min {
            i = (i + step) % n;
            worst = worst.max(s[i] - low);
            low = low.min(s[i]);
        }
    }
    worst
}

fn inside(p: &[P2], q: P2) -> bool {
    let mut c = false;
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        if (a.1 > q.1) != (b.1 > q.1) && q.0 < (b.0 - a.0) * (q.1 - a.1) / (b.1 - a.1) + a.0 {
            c = !c;
        }
    }
    c
}

fn rot(r: &mut R) -> [[f64; 3]; 3] {
    let q: Vec<f64> = (0..4).map(|_| r.r(-1.0, 1.0)).collect();
    let n = q.iter().map(|x| x * x).sum::<f64>().sqrt();
    let (w, x, y, z) = (q[0] / n, q[1] / n, q[2] / n, q[3] / n);
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y)],
        [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + w * x)],
        [2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y)],
    ]
}
fn carry(m: &[[f64; 3]; 3], t: [f64; 3], p: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| m[0][i] * p[0] + m[1][i] * p[1] + m[2][i] * p[2] + t[i])
}
fn back(m: &[[f64; 3]; 3], t: [f64; 3], p: [f64; 3]) -> [f64; 3] {
    let q = [p[0] - t[0], p[1] - t[1], p[2] - t[2]];
    [0, 1, 2].map(|i| m[i][0] * q[0] + m[i][1] * q[1] + m[i][2] * q[2])
}

/// Every claim of a random prism, at home, placed far off and turned, and
/// mirrored; pulled in its plane and askew, both ways. Against the outline.
#[test]
fn p_random_prisms_answer_as_their_outline_does() {
    let n: u64 = std::env::var("PROBE_N").ok().and_then(|x| x.parse().ok()).unwrap_or(12);
    let seed: u64 = std::env::var("PROBE_SEED").ok().and_then(|x| x.parse().ok()).unwrap_or(1);
    let (mut decided, mut open, mut drafts, mut dopen) = (0, 0, 0, 0);
    let mut bad = Vec::new();
    for case in 0..n {
        let mut r = R(seed * 1000 + case);
        let p = star(&mut r);
        let h = r.r(0.3, 2.0);
        let doc = ProfileDoc::empty_derived(&format!("probe{case}"), Tol::witness());
        let (doc, home) = prism(doc, p.clone(), h);
        let (doc, copy) = fixture::insert(doc, fixture::stood(Operand::output(home, 0)));
        let m = rot(&mut r);
        let far = if case % 2 == 0 { 300.0 } else { 3.0 };
        let t = [r.r(-far, far), r.r(-far, far), r.r(-far, far)];
        let at = editor_core::test_support::pose(m, t);
        let doc = fixture::pin(doc, copy, &at, &EvalOptions::default());
        // The mirror across the plane through the origin square to x.
        let plane = fixture::plane_on_frame(&doc, Operand::output(home, 0), [0.0; 3], [1.0, 0.0, 0.0]);
        let (mut doc, image) = fixture::insert(doc, Node::mirror(Operand::output(home, 0), plane));
        let th = r.r(0.0, core::f64::consts::TAU);
        let flat = [th.cos(), th.sin(), 0.0];
        let el = r.r(0.05, 1.5);
        let askew = [th.cos() * el.cos(), th.sin() * el.cos(), el.sin()];
        let neg = |d: [f64; 3]| d.map(|x| -x);
        let mut asked = Vec::new();
        for (bi, body) in [home, copy, image].into_iter().enumerate() {
            for (di, d) in [flat, neg(flat), askew, neg(askew)].into_iter().enumerate() {
                let al = pull(&doc, body, d);
                let (d2, c) = fixture::insert(doc, Node::releases(Operand::output(body, 0), al.clone()));
                let theta = r.r(0.0, 0.6);
                let (d3, l) = fixture::insert(
                    d2,
                    Node::least_draft(Operand::output(body, 0), None, al, ang(theta)),
                );
                doc = d3;
                asked.push((bi, di, d, c, l, theta));
            }
        }
        let ev = eval::<f64>(&doc);
        let mut pair: Vec<Option<bool>> = Vec::new();
        for (bi, di, d, c, l, theta) in asked {
            // `plane_on` reads off the body's own frame for home and copy; for
            // the image it is the image's own faces in the same space.
            let v = rel(&ev, c);
            pair.push(v.holds());
            if di % 2 == 1 {
                let a = pair[pair.len() - 2];
                if a != v.holds() {
                    println!("case {case} body {bi} dir {di}: one way {a:?}, other {:?}", v.holds());
                }
            }
            let q: Vec<P2> = if bi == 2 {
                p.iter().rev().map(|a| (-a.0, a.1)).collect()
            } else {
                p.clone()
            };
            let over = overhang(&q, (flat[0] * if di % 2 == 1 { -1.0 } else { 1.0 }, flat[1] * if di % 2 == 1 { -1.0 } else { 1.0 }));
            match v.holds() {
                Some(_) => decided += 1,
                None => open += 1,
            }
            if di < 2 {
                if v.holds() == Some(true) && over > 1e-6 {
                    bad.push(format!("case {case} body {bi} dir {di}: RELEASES though it overhangs {over}"));
                }
                if v.holds() == Some(false) && over == 0.0 {
                    bad.push(format!("case {case} body {bi} dir {di}: UNDERCUT though monotone"));
                }
            }
            if let ReleaseVerdict::Undercut(u) = &v {
                let (f, e) = if bi == 1 {
                    (back(&m, t, u.from), back(&m, t, u.to))
                } else {
                    (u.from, u.to)
                };
                let along = [e[0] - f[0], e[1] - f[1], e[2] - f[2]];
                let g = along.iter().map(|x| x * x).sum::<f64>().sqrt();
                let dot = along[0] * d[0] + along[1] * d[1] + along[2] * d[2];
                let inp = |x: [f64; 3]| x[2] > 0.0 && x[2] < h && inside(&q, (x[0], x[1]));
                let on = |s: f64| [f[0] + d[0] * s, f[1] + d[1] * s, f[2] + d[2] * s];
                let ok = (g - dot).abs() < 1e-7
                    && u.gap <= g + 1e-7
                    && u.gap > 0.9 * g
                    && inp(on(-1e-6))
                    && inp(on(g + 1e-6))
                    && (1..40).all(|k| !inp(on(g * f64::from(k) / 40.0)));
                if !ok {
                    bad.push(format!("case {case} body {bi} dir {di}: bad line {f:?}->{e:?} d {d:?} gap {} g {g} dot {dot}", u.gap));
                }
                for face in [&u.leaves, &u.enters] {
                    if !matches!(&face.cited, SiteName::Named(n) if n.node == home || n.node == image) {
                        bad.push(format!("case {case} body {bi}: face {face:?}"));
                    }
                }
            }
            // By sampling, askew: a line that meets the prism twice.
            if di >= 2 && v.holds() == Some(true) {
                let mut s = R(case * 77 + 5);
                for _ in 0..1500 {
                    let o = [s.r(-2.0, 2.0), s.r(-2.0, 2.0), s.r(0.0, h)];
                    let mut runs = 0;
                    let mut prev = false;
                    for k in -400..=400 {
                        let u = f64::from(k) * 0.0125;
                        let x = [o[0] + d[0] * u, o[1] + d[1] * u, o[2] + d[2] * u];
                        let now = x[2] > 0.0 && x[2] < h && inside(&q, (x[0], x[1]));
                        if now && !prev {
                            runs += 1;
                        }
                        prev = now;
                    }
                    if runs > 1 {
                        bad.push(format!("case {case} body {bi} dir {di}: RELEASES, yet a line meets it {runs} times"));
                        break;
                    }
                }
            }
            // The draft: the walls lean by asin |n.d|, the caps by asin |dz|.
            let mut shortest = f64::INFINITY;
            let mut sines = vec![d[2].abs()];
            for i in 0..q.len() {
                let (a, b) = (q[i], q[(i + 1) % q.len()]);
                let w = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
                sines.push((((b.1 - a.1) * d[0] - (b.0 - a.0) * d[1]) / w).abs());
            }
            for s in sines {
                shortest = shortest.min(s.min(1.0).asin());
            }
            let w = dra(&ev, l);
            match w.holds() {
                Some(_) => drafts += 1,
                None => dopen += 1,
            }
            if w.holds() == Some(true) && shortest < theta - 1e-6 {
                bad.push(format!("case {case} body {bi} dir {di}: DRAFTED at {theta}, least lean {shortest}"));
            }
            if w.holds() == Some(false) && shortest > theta - 1e-12 {
                bad.push(format!("case {case} body {bi} dir {di}: SHORT at {theta}, least lean {shortest}"));
            }
            if w.holds() != Some(shortest >= theta) {
                println!("case {case} body {bi} dir {di}: draft {:?} theta {theta} least {shortest}", w.holds());
            }
            if let DraftVerdict::Short(x) = &w {
                let a = if bi == 1 { back(&m, t, x.at) } else { x.at };
                if !(a[2] > -1e-6 && a[2] < h + 1e-6) {
                    bad.push(format!("case {case} body {bi}: short point off the part {a:?}"));
                }
            }
        }
        let _ = carry;
    }
    println!("release decided {decided} open {open}; draft decided {drafts} open {dopen}");
    assert!(bad.is_empty(), "{} bad:\n{}", bad.len(), bad.join("\n"));
}

fn towers(doc: ProfileDoc, z: f64, x: f64) -> (ProfileDoc, RecipeNodeId) {
    // Two separate unit blocks, the second moved by (x, 0, z), unioned.
    let sq = |x0: f64| vec![(x0, 0.0), (x0 + 1.0, 0.0), (x0 + 1.0, 1.0), (x0, 1.0)];
    let (doc, a) = prism(doc, sq(0.0), 1.0);
    let (doc, src) = prism(doc, sq(0.0), 1.0);
    let at = editor_core::test_support::pose(
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        [x, 0.0, z],
    );
    let target = fixture::space(&doc, a);
    let (doc, b) = fixture::insert(
        doc,
        Node::place(
            editor_core::BodyRead::plain(Operand::output(src, 0)),
            Operand::Var(target),
            editor_core::stand().bundle(),
        ),
    );
    let doc = fixture::pin(doc, b, &at, &EvalOptions::default());
    fixture::union_over(doc, &[a, b])
}

/// Two solids in one body: one over the other is held, side by side is not.
#[test]
fn p_a_body_of_two_solids() {
    for (z, x, want) in [(3.0, 0.5, Some(false)), (0.0, 2.0, Some(true)), (3.0, 2.0, Some(true))] {
        let doc = ProfileDoc::empty_derived("towers", Tol::witness());
        let (doc, u) = towers(doc, z, x);
        let al = pull(&doc, u, [0.0, 0.0, 1.0]);
        let (doc, c) = fixture::insert(doc, Node::releases(Operand::output(u, 0), al));
        let v = rel(&eval::<f64>(&doc), c);
        println!("{z} {x}: {v:?}");
        assert_eq!(v.holds(), want);
    }
}

/// Two equal notched parts, each claimed: each verdict names its own part,
/// afresh and served over a prior run that held only the first.
#[test]
fn p_equal_bodies_are_named_as_themselves() {
    let notch = || vec![(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0), (0.0, 2.0), (1.0, 1.5), (0.0, 1.0)];
    let doc = ProfileDoc::empty_derived("twins", Tol::witness());
    let (doc, a) = prism(doc, notch(), 2.0);
    let al = pull(&doc, a, [0.0, 1.0, 0.0]);
    let (doc, ca) = fixture::insert(doc, Node::releases(Operand::output(a, 0), al.clone()));
    let (doc, da) = fixture::insert(doc, Node::least_draft(Operand::output(a, 0), None, al, ang(0.1)));
    let prior = eval::<f64>(&doc);
    let (doc, b) = prism(doc, notch(), 2.0);
    let al = pull(&doc, b, [0.0, 1.0, 0.0]);
    let (doc, cb) = fixture::insert(doc, Node::releases(Operand::output(b, 0), al.clone()));
    let (doc, db) = fixture::insert(doc, Node::least_draft(Operand::output(b, 0), None, al, ang(0.1)));
    for ev in [eval::<f64>(&doc), fixture::run_with_prior(&doc, &prior)] {
        for (c, want) in [(ca, a), (cb, b)] {
            let ReleaseVerdict::Undercut(u) = rel(&ev, c) else { panic!() };
            for f in [&u.leaves, &u.enters] {
                let SiteName::Named(n) = &f.cited else { panic!() };
                assert_eq!(n.node, want, "release");
            }
        }
        for (c, want) in [(da, a), (db, b)] {
            let DraftVerdict::Short(s) = dra(&ev, c) else { panic!() };
            let SiteName::Named(n) = &s.face.cited else { panic!() };
            assert_eq!(n.node, want, "draft");
        }
    }
}

/// A pull read through a role of a frame: another role of it is another
/// question, and served answers follow it. And what does not matter is served.
#[test]
fn p_a_pulls_role_is_in_the_key() {
    let notch = vec![(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0), (0.0, 2.0), (1.0, 1.5), (0.0, 1.0)];
    let doc = ProfileDoc::empty_derived("roles", Tol::witness());
    let (doc, a) = prism(doc, notch, 2.0);
    let frame = editor_core::test_support::frame_on(
        &doc,
        &Operand::from(a),
        &geom_core::RigidMotion::identity(),
        Tol::witness(),
    );
    let role = |r| RoleRead::through(frame.clone(), r);
    let (doc, c) = fixture::insert(doc, Node::releases(Operand::output(a, 0), role(PoseRole::Y)));
    let (doc, l) = fixture::insert(
        doc,
        Node::least_draft(Operand::output(a, 0), Some(vec![fname(a, RoleSeg::Cap(CapEnd::End))]), role(PoseRole::Y), ang(0.1)),
    );
    let prior = eval::<f64>(&doc);
    assert_eq!((rel(&prior, c).holds(), dra(&prior, l).holds()), (Some(false), Some(false)));
    let set = |doc: &ProfileDoc, n, r| {
        let v = editor_core::pose::RoleRead::through(frame.clone(), r);
        let e = DocEdit::SetParam { node: n, slot: SlotId::Operand(OperandSlot::Pull), value: v.into(), fresh: Vec::new() };
        apply(doc, &e, Tol::witness()).expect("repointed").doc
    };
    let doc2 = set(&set(&doc, c, PoseRole::Z), l, PoseRole::Z);
    let after = fixture::run_with_prior(&doc2, &prior);
    assert_eq!((rel(&after, c).holds(), dra(&after, l).holds()), (Some(true), Some(true)));
    // Something apart moves neither key.
    let (doc3, _) = prism(doc.clone(), vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)], 1.0);
    let again = fixture::run_with_prior(&doc3, &prior);
    for n in [c, l] {
        assert_eq!(prior.value(n).unwrap().content_key, again.value(n).unwrap().content_key);
    }
    // A pull the other way is no other answer.
    let flipped = RoleRead::plain(Operand::Pose(Box::new(PoseDef::Flip { pose: role(PoseRole::Y) })));
    let (doc4, f) = fixture::insert(doc, Node::releases(Operand::output(a, 0), flipped));
    assert_eq!(rel(&eval::<f64>(&doc4), f).holds(), Some(false));
}

/// Both claims at a dual.
#[test]
fn p_the_claims_at_a_dual() {
    let doc = ProfileDoc::empty_derived("dual", Tol::witness());
    let (doc, a) = prism(doc, vec![(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)], 1.0);
    let al = pull(&doc, a, [0.0, 0.0, 1.0]);
    let (doc, l) = fixture::insert(doc, Node::least_draft(Operand::output(a, 0), None, al.clone(), ang(0.1)));
    let (doc, z) = fixture::insert(doc, Node::least_draft(Operand::output(a, 0), None, al, ang(0.0)));
    let ev = eval::<geom_core::Dual64>(&doc);
    for (n, want) in [(l, Some(false)), (z, Some(true))] {
        let Some(ValuePayload::Assertion(v)) = ev.value(n).map(|v| &v.payload) else {
            panic!("{:?}", ev.node_error(n))
        };
        assert_eq!(v.holds(), want);
    }
}

/// A box over which the answer changes is never a pass, nor a failure.
#[test]
fn p_a_box_that_holds_both_answers_is_not_decided() {
    use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
    use editor_core::{Dimension, Formula, FreeVar, LoopProgram, ProfileProgram, VarDecl, VarName};
    let var = |doc: &ProfileDoc, name: &'static str, dim, value, w: f64| {
        let v = FreeVar::Continuous {
            dim,
            value,
            display_unit: editor_core::UnitSym::canonical_for(dim),
            distribution: Some(editor_core::Distribution::Uniform { lo: -w, hi: w }),
        };
        let e = DocEdit::DeclareVar { name: VarName::from_static(name), def: VarDecl::Free(v) };
        apply(doc, &e, Tol::witness()).expect("declared").doc
    };
    let mut bad = Vec::new();
    let mut ask = |doc: &ProfileDoc, what: String, c, want: Option<bool>| {
        let over = analyzed_box(doc, &AnalysisPolicy::default());
        let got = editor_core::drive::assertion_at(
            doc, c, &ParamBox::of(&over), editor_core::drive::SymbolicDials::default(),
            &editor_core::Stop::default(), Tol::witness(),
        );
        let holds = got.as_ref().ok().and_then(|v| v.as_ref()).map(|v| v.holds());
        println!("{what}: {holds:?} want {want:?}");
        if holds != Some(want) && !(holds == Some(None) || holds.is_none()) {
            bad.push(what);
        }
    };
    // The asked angle runs over a box; the slanted sides lean by atan 0.1.
    for (mid, want) in [(0.05, Some(true)), (0.0997, None), (0.15, Some(false))] {
        let doc = ProfileDoc::empty_derived("boxed", Tol::witness());
        let doc = var(&doc, "asked", Dimension::Angle, mid, 0.01);
        let (doc, a) = prism(doc, vec![(0.0, 0.0), (4.0, 0.0), (3.7, 3.0), (0.3, 3.0)], 2.0);
        let walls = [1, 3].map(|i| fname(a, fixture::wall(&doc, a, i))).to_vec();
        let al = pull(&doc, a, [0.0, 1.0, 0.0]);
        let (doc, c) = fixture::insert(
            doc,
            Node::least_draft(Operand::output(a, 0), Some(walls), al, Formula::named(VarName::from_static("asked"), Dimension::Angle)),
        );
        ask(&doc, format!("draft {mid}"), c, want);
    }
    // A side's corner runs in and out: a notch where it is in past zero.
    for (mid, want) in [(-0.5, Some(true)), (0.05, None), (0.5, Some(false))] {
        let doc = ProfileDoc::empty_derived("boxed2", Tol::witness());
        let doc = var(&doc, "tip", Dimension::Length, mid, 0.2);
        let corner = |x: f64, y: f64| [len(x), len(y)];
        let tip = [Formula::named(VarName::from_static("tip"), Dimension::Length), len(1.5)];
        let p = LoopProgram::polygon_expr([corner(0.0, 0.0), corner(4.0, 0.0), corner(4.0, 3.0), corner(0.0, 3.0), tip]);
        let (doc, profile) = fixture::insert(doc, Node::Profile(ProfileProgram { loops: vec![p.into()], ids: Vec::new(), on: None }));
        let (doc, a) = fixture::insert(doc, Node::Extrude { profile: profile.into(), distance: len(2.0), slide: editor_core::straight() });
        let plane = fixture::plane_on(&doc, Operand::output(a, 0), [0.0; 3], [0.0, 1.0, 0.0]);
        let (doc, c) = fixture::insert(doc, Node::releases(Operand::output(a, 0), RoleRead::through(plane.read, PoseRole::Normal)));
        ask(&doc, format!("notch {mid}"), c, want);
    }
    assert!(bad.is_empty(), "{bad:?}");
}

fn notched_part(name: &str) -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived(name, Tol::witness());
    prism(doc, vec![(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0), (0.0, 2.0), (1.0, 1.5), (0.0, 1.0)], 2.0)
}

/// Deleting the draft that both claims read hands them the block.
#[test]
fn p_a_deleted_draft_hands_its_claims_the_block() {
    let (doc, block) = notched_part("spliced");
    let walls: Vec<_> = [1, 3].map(|i| fname(block, fixture::wall(&doc, block, i))).to_vec();
    let up = pull(&doc, block, [0.0, 0.0, 1.0]);
    let base = Operand::select(Operand::output(block, 0), vec![fname(block, RoleSeg::Cap(CapEnd::Start))]);
    let node = Node::draft(Operand::output(block, 0), walls.clone(), fixture::plane(base), up.clone(), ang(0.05));
    let (doc, draft) = fixture::insert(doc, node);
    let (doc, a) = fixture::insert(doc, Node::releases(Operand::output(draft, 0), up.clone()));
    let (doc, b) = fixture::insert(doc, Node::least_draft(Operand::output(draft, 0), Some(walls), up, ang(0.04)));
    let show = |doc: &ProfileDoc, what: &str| {
        let ev = eval::<f64>(doc);
        for c in [a, b] {
            println!("{what}: {:?} {:?}", ev.value(c).map(|_| said(&ev, c).holds()), ev.node_error(c).map(ToString::to_string));
        }
    };
    show(&doc, "before");
    let splice = editor_core::continuation::splice(&doc, draft).expect("splices").expect("live");
    let mut run = editor_core::Recording::start(&doc, Tol::witness());
    splice.apply(&mut run).expect("applies");
    let after = run.finish().expect("finishes").doc;
    show(&after, "after");
}

/// A part split out of a document, its claims with it and left behind.
#[test]
fn p_a_split_carries_or_keeps_a_claim() {
    let (doc, part) = notched_part("whole");
    let walls: Vec<_> = [1, 3].map(|i| fname(part, fixture::wall(&doc, part, i))).to_vec();
    let along = pull(&doc, part, [0.0, 1.0, 0.0]);
    let up = pull(&doc, part, [0.0, 0.0, 1.0]);
    let (doc, a) = fixture::insert(doc, Node::releases(Operand::output(part, 0), along));
    let (doc, b) = fixture::insert(doc, Node::least_draft(Operand::output(part, 0), Some(walls), up, ang(0.04)));
    let all: std::collections::BTreeSet<_> = doc.ids().into_iter().filter(|id| *id != RecipeNodeId::WORLD).collect();
    let without: std::collections::BTreeSet<_> = all.iter().copied().filter(|id| ![a, b].contains(id)).collect();
    for (what, cut) in [("claims go", all), ("claims stay", without)] {
        let out = editor_core::split(
            &doc, &cut, editor_core::DocumentId::derive(what), Tol::witness(), None, &editor_core::Stop::default(),
        );
        match out {
            Err(e) => println!("{what}: refused: {e}"),
            Ok(out) => {
                let count = |d: &ProfileDoc| d.ids().into_iter().filter(|id| matches!(d.node(*id), Some(Node::Assertion(_)))).count();
                println!("{what}: remainder {} part {}", count(&out.remainder), count(&out.part));
                let ev = eval::<f64>(&out.part);
                for id in out.part.ids() {
                    if matches!(out.part.node(id), Some(Node::Assertion(_))) {
                        println!("  part's {:?} {:?}", ev.value(id).map(|_| said(&ev, id)), ev.node_error(id).map(ToString::to_string));
                    }
                }
            }
        }
    }
}

/// A turned copy, pulled along a face of another body that is not turned:
/// the pull is the space's, and not the copy's own.
#[test]
fn p_a_turned_copy_is_pulled_in_its_space() {
    let (doc, part) = notched_part("turned");
    let (doc, block) = prism(doc, vec![(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0)], 2.0);
    let (doc, copy) = fixture::insert(doc, fixture::stood(Operand::output(part, 0)));
    let (doc, other) = fixture::insert(doc, fixture::stood(Operand::output(block, 0)));
    // The part's y along z, its z along -y; the block stands as built.
    let turn = [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]];
    let doc = fixture::pin(doc, copy, &editor_core::test_support::pose(turn, [70.0, -20.0, 50.0]), &EvalOptions::default());
    let id = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let doc = fixture::pin(doc, other, &editor_core::test_support::pose(id, [90.0, 0.0, 0.0]), &EvalOptions::default());
    for (along, want) in [([0.0, 0.0, 1.0], false), ([0.0, 1.0, 0.0], true), ([1.0, 0.0, 0.0], true)] {
        let p = pull(&doc, other, along);
        let (doc, c) = fixture::insert(doc.clone(), Node::releases(Operand::output(copy, 0), p));
        let ev = eval::<f64>(&doc);
        assert_eq!(said(&ev, c).holds(), Some(want), "{along:?}: {:?}", ev.node_error(c).map(ToString::to_string));
    }
}

/// A ring leaning off the pull under a disc (the pose of the tracker row
/// `a-pull-is-refuted-one-way-and-undecided-the-other`), claimed along the
/// pull and against it, at f64 and over a box of no width.
#[test]
fn p_a_release_asked_both_ways() {
    use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
    use editor_core::{LoopProgram, ProfileProgram, TubeWindow};
    let tol = Tol::witness();
    let (s, c) = 0.28_f64.sin_cos();
    for (radius, thick) in [(2.82, 0.1), (2.84, 0.1), (2.85, 0.1), (2.87, 0.1), (2.85, 0.5), (2.82, 0.5)] {
        let doc = ProfileDoc::empty_derived("ringed", tol);
        let (doc, tube) = fixture::insert(doc, Node::Tube { major_radius: len(3.0), window: TubeWindow::Full, minor_radius: len(0.1) });
        let (doc, ring) = fixture::in_world(doc, tube, &editor_core::test_support::axes_at([0.0; 3], [1.0, 0.0, 0.0], [0.0, c, s]));
        let circle = LoopProgram::Circle { centre: [len(0.0), len(0.0)], radius: len(radius) };
        let (doc, flat) = fixture::insert(doc, Node::Profile(ProfileProgram { loops: vec![circle.into()], ids: Vec::new(), on: None }));
        let (doc, disc) = fixture::insert(doc, Node::Extrude { profile: flat.into(), distance: len(thick), slide: editor_core::straight() });
        let (doc, disc) = fixture::in_world(doc, disc, &editor_core::test_support::axes_at([0.0, 0.0, 1.5], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]));
        let (doc, both) = fixture::union_over(doc, &[ring, disc]);
        let cap = |z: f64| {
            let p = fixture::plane_on_frame(&doc, Operand::output(disc, 0), [0.0; 3], [0.0, 0.0, z]);
            RoleRead::through(p.read, PoseRole::Z)
        };
        let mut line = format!("R {radius} h {thick}:");
        for z in [1.0, -1.0] {
            let p = cap(z);
            let (doc, a) = fixture::insert(doc.clone(), Node::releases(Operand::output(both, 0), p));
            let ev = eval::<f64>(&doc);
            let over = analyzed_box(&doc, &AnalysisPolicy::default());
            let boxed = editor_core::drive::assertion_at(
                &doc, a, &ParamBox::of(&over), editor_core::drive::SymbolicDials::default(), &editor_core::Stop::default(), tol,
            );
            line += &format!("  along {z}: f64 {:?} {:?}, box {:?}", ev.value(a).map(|_| said(&ev, a).holds()), ev.node_error(a).map(ToString::to_string), boxed.ok().flatten().map(|v| v.holds()));
        }
        println!("{line}");
    }
}
