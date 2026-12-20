//! REVIEW PROBES of `corner_on_its_edge` at `sign_on`'s level (PR 9666, R1).
//! Not for merge as they stand.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use geom_core::Tol;

const THETA: f64 = 0.4;

fn iv0(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}
fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
fn eps() -> f64 {
    Tol::witness().eps()
}
fn vertex(n: u64) -> VertexKey {
    slotmap::KeyData::from_ffi((1u64 << 32) | n).into()
}
fn edge(n: u64) -> EdgeKey {
    slotmap::KeyData::from_ffi((1u64 << 32) | n).into()
}
fn plane_at(origin: (f64, f64), w: f64) -> Surface<Interval> {
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(iv0(origin.0), iv0(origin.1), iv0(0.0)),
            Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0)),
            Vec3::new(Interval::from_bounds(1.0 - w, 1.0 + w), iv0(0.0), iv0(0.0)),
        ),
    }
}
/// Edge 1 from `(0,0,z)` at angle `θ₀ ± δ`, `dz` its direction's rise, over `[0, 1]`.
fn rim(delta: f64, z: Interval, dz: f64) -> Rim {
    let theta = Interval::from_bounds(THETA - delta, THETA + delta);
    let (s, c) = theta.sin_cos();
    let (dir, _) = geom_core::UnitVec3::chord(Vec3::new(c, s, iv0(dz)));
    Rim {
        key: edge(1),
        arc: Some((
            Curve3::line(Point3::new(iv0(0.0), iv0(0.0), z), dir),
            (iv0(0.0), iv0(1.0)),
        )),
        stated: None,
        ends: [vertex(2), vertex(1)],
        uses: Vec::new(),
    }
}
fn across() -> Vec3<f64> {
    Vec3::new(-THETA.sin(), THETA.cos(), 0.0)
}
/// The plane through `rim` by the one minter, along `m`.
fn built(rim: &Rim, m: Vec3<f64>) -> (Psi, On) {
    let (psi, built) = through_one_line::plane(rim, m.map(iv0)).expect("a line edge");
    let on = On {
        edges: vec![rim.key],
        vertices: rim.ends.to_vec(),
        whole: true,
        built: Some(built),
        ..On::default()
    };
    (psi, on)
}
fn lean45() -> Vec3<f64> {
    let a = across();
    Vec3::new(a.x, a.y, 1.0)
}
fn piece<'a>(
    surface: &'a Surface<Interval>,
    point: Point3<Interval>,
    from: Option<CornerEdge>,
) -> Presented<'a> {
    let Surface::Plane { frame } = surface else {
        unreachable!()
    };
    let d = point - frame.origin();
    let o = [d.dot(frame.u_ref()), d.dot(frame.v_ref())];
    let (a, back) = (across(), Vec3::new(-THETA.cos(), -THETA.sin(), 0.0));
    Presented {
        surface,
        map: Map::Affine {
            o,
            a: [iv0(0.1 * a.x), iv0(0.1 * a.y)],
            b: [iv0(0.1 * (a.x + back.x)), iv0(0.1 * (a.y + back.y))],
        },
        x: (0.0, 1.0),
        y: (0.0, 1.0),
        zero: Zero::Point(Side::XLo, Side::YLo, vertex(1)),
        corner: false,
        cache: Cache::default(),
        corner_edge: from,
    }
}
fn end_of(rim: &Rim) -> Point3<Interval> {
    let (line, _) = rim.arc.as_ref().unwrap();
    line.eval(iv0(1.0))
}
fn off(edge: EdgeKey, on_plane: bool) -> Option<CornerEdge> {
    Some(CornerEdge { edge, on_plane })
}
/// Check 5's own read of `rim` on `surface`, at this lane.
fn check5(rim: &Rim, surface: &Surface<Interval>) -> bool {
    let (line, (t0, t1)) = rim.arc.as_ref().unwrap();
    geom_brep::read_edge_incidence(line, *t0, *t1, surface, band()).is_ok()
}

/// S2: what check 5 itself says of the fixtures' edges.
#[test]
fn review_check5_reads_the_fixtures_edges() {
    let e = eps();
    let p = plane_at((-0.5, -1.0), 0.0);
    let far = plane_at((-1e5, -1e5), 4e-3 * e.sqrt());
    let rows = [
        ("delta 1e-3 lift 0", check5(&rim(1e-3, iv0(0.0), 0.0), &p), true),
        ("delta 0 lift 0", check5(&rim(0.0, iv0(0.0), 0.0), &p), true),
        ("delta 1e-3 lift 0.5eps", check5(&rim(1e-3, iv0(0.5 * e), 0.0), &p), true),
        ("delta 1e-3 lift 0.95eps", check5(&rim(1e-3, iv0(0.95 * e), 0.0), &p), true),
        ("delta 1e-3 lift 3eps", check5(&rim(1e-3, iv0(3.0 * e), 0.0), &p), false),
        (
            "delta 1e-3 lift [0,3eps] family",
            check5(&rim(1e-3, Interval::from_bounds(0.0, 3.0 * e), 0.0), &p),
            false,
        ),
        ("delta 1e-3 rising 5eps over its span", check5(&rim(1e-3, iv0(0.0), 5.0 * e), &p), false),
        ("delta 0 rising 1e-3", check5(&rim(0.0, iv0(0.0), 1e-3), &p), false),
        ("far slack frame, delta 1e-3 lift 0", check5(&rim(1e-3, iv0(0.0), 0.0), &far), true),
    ];
    for (what, got, _) in rows {
        println!("REVIEW-CHECK5 {what}: on_plane={got}");
    }
    for (what, got, want) in rows {
        assert_eq!(got, want, "{what}");
    }
}

/// S7a/S7b: a family whose edge leaves the plane, and a plane through an edge the face
/// does not hold: with check 5's own answer as `on_plane`, never signed.
#[test]
fn review_edges_check5_refuses_are_never_signed() {
    let e = eps();
    let p = plane_at((-0.5, -1.0), 0.0);
    for (what, r) in [
        ("lift [0,3eps] family", rim(1e-3, Interval::from_bounds(0.0, 3.0 * e), 0.0)),
        ("lift [0,30eps] family", rim(1e-3, Interval::from_bounds(0.0, 30.0 * e), 0.0)),
        ("rising 5eps", rim(1e-3, iv0(0.0), 5.0 * e)),
        ("rising 1e-3, one member", rim(0.0, iv0(0.0), 1e-3)),
        ("rising 1e-3, family", rim(1e-3, iv0(0.0), 1e-3)),
    ] {
        let read = check5(&r, &p);
        assert!(!read, "{what}: check 5 refuses");
        for m in [lean45(), Vec3::new(0.0, 0.0, 1.0), across()] {
            let (psi, on) = built(&r, m);
            let c = piece(&p, end_of(&r), off(edge(1), read));
            let got = sign_on(&psi, Some(&on), &c, None, band());
            let value = psi
                .corner_value(c.corner(Side::XLo, Side::YLo))
                .map(|x| x / psi.gradient_norm());
            println!("REVIEW-REFUSE {what} m={m:?}: signed={} value/eps={:?}", got.is_some(),
                value.map(|v| (v.lo() / e, v.hi() / e)));
            // Along the face normal's own direction a rising edge's end is on the plane
            // by value only if it is within eps; assert no sign where the value is past eps.
            if value.is_some_and(|v| v.hi().abs().max(v.lo().abs()) > e) {
                assert!(got.is_none(), "{what} m={m:?}: signed with its value past eps");
            }
        }
    }
}

/// S3: the corner asked is not the rectangle's origin.
#[test]
fn review_a_corner_that_is_not_the_origin_is_read_by_value() {
    let p = plane_at((-0.5, -1.0), 0.0);
    let r = rim(1e-3, iv0(0.0), 0.0);
    let (psi, on) = built(&r, lean45());
    let base = piece(&p, end_of(&r), off(edge(1), true));
    assert!(sign_on(&psi, Some(&on), &base, None, band()).is_some(), "the origin signs");
    // A sub-rectangle off the origin, its zero still named at its low corner.
    let mut sub = piece(&p, end_of(&r), off(edge(1), true));
    sub.x = (0.5, 1.0);
    assert!(
        !corner_on_its_edge(&psi, &on, &sub, (Side::XLo, Side::YLo), band()),
        "a rectangle starting at x = 0.5"
    );
    let mut suby = piece(&p, end_of(&r), off(edge(1), true));
    suby.y = (1e-3, 1.0);
    assert!(
        !corner_on_its_edge(&psi, &on, &suby, (Side::XLo, Side::YLo), band()),
        "a rectangle starting at y = 1e-3"
    );
    for (s, t) in [(Side::XHi, Side::YLo), (Side::XLo, Side::YHi), (Side::XHi, Side::YHi)] {
        assert!(
            !corner_on_its_edge(&psi, &on, &base, (s, t), band()),
            "the corner {s:?} {t:?}"
        );
        let mut far = piece(&p, end_of(&r), off(edge(1), true));
        far.zero = Zero::Point(s, t, vertex(1));
        assert!(
            sign_on(&psi, Some(&on), &far, None, band()).is_none(),
            "a far corner named as the zero is not signed: {s:?} {t:?}"
        );
    }
}

/// S5: the frame's slack is a distance: read over |n|. A separator whose `m` is 1e-3 long
/// has |n| about 1.4e-3; the far frame's slack, several eps as a distance, reads under eps
/// as a bare value.
#[test]
fn review_the_frame_slack_is_read_over_the_normals_length() {
    let w = 4e-3 * eps().sqrt();
    let far = plane_at((-1e5, -1e5), w);
    for delta in [1e-3, 0.0] {
        let r = rim(delta, iv0(0.0), 0.0);
        let (psi, on) = built(&r, lean45() * 1e-3);
        let c = piece(&far, end_of(&r), off(edge(1), true));
        assert!(
            sign_on(&psi, Some(&on), &c, None, band()).is_none(),
            "delta {delta}: a short normal does not shrink the slack"
        );
    }
}

/// S4: a sector that is through the plane at every member.
#[test]
fn review_a_sector_through_the_plane_is_not_signed() {
    let p = plane_at((-0.5, -1.0), 0.0);
    let r = rim(1e-3, iv0(0.0), 0.0);
    let (psi, on) = built(&r, lean45());
    let mut c = piece(&p, end_of(&r), off(edge(1), true));
    let a = across();
    if let Map::Affine { a: first, b: second, .. } = &mut c.map {
        *first = [iv0(0.1 * a.x), iv0(0.1 * a.y)];
        *second = [iv0(-0.1 * a.x), iv0(-0.1 * a.y)];
    }
    assert!(corner_on_its_edge(&psi, &on, &c, (Side::XLo, Side::YLo), band()));
    assert!(sign_on(&psi, Some(&on), &c, None, band()).is_none());
}

/// S1: what the read concedes where both of its decided parts are near eps: the edge
/// 0.95 eps off the face (check 5 reads it on), and a frame enclosure whose slack the read
/// decides zero. The selection of the frame's enclosure at its end is then a corner this
/// far off its plane, in eps.
#[test]
fn review_the_two_parts_at_their_ends_together() {
    let e = eps();
    let lift = 0.95 * e;
    // The widest frame leg whose slack the read still decides zero, by bisection.
    let signs = |w: f64, delta: f64| {
        let s = plane_at((-1e5, -1e5), w);
        let r = rim(delta, iv0(lift), 0.0);
        let (psi, on) = built(&r, lean45());
        let c = piece(&s, end_of(&r), off(edge(1), check5(&r, &s)));
        (
            sign_on(&psi, Some(&on), &c, None, band()).is_some(),
            psi.corner_value(c.corner(Side::XLo, Side::YLo))
                .map(|x| x / psi.gradient_norm())
                .map(|v| (v.lo() / e, v.hi() / e)),
        )
    };
    let (mut lo, mut hi) = (0.0, 1e-2 * e.sqrt());
    assert!(signs(lo, 0.0).0 && !signs(hi, 0.0).0);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if signs(mid, 0.0).0 { lo = mid } else { hi = mid }
    }
    let w = lo;
    let s = plane_at((-1e5, -1e5), w);
    let Surface::Plane { frame } = &s else { unreachable!() };
    let (u, v) = (frame.u_ref(), frame.v_ref());
    println!("REVIEW-SUM w={w:e} u={u:?} v={v:?} signed={:?}", signs(w, 0.0));
    // The members: legs (1+k)x and (1+k')y, k and k' in the squared legs' enclosures.
    let (ku, kv) = (u.x.hi() - 1.0, v.y.hi() - 1.0);
    let n = lean45() * (1.0 / 2f64.sqrt());
    let l = Vec3::new(THETA.cos(), THETA.sin(), lift);
    let o = Vec3::new(-1e5, -1e5, 0.0);
    let d = l - o;
    let mut worst: f64 = 0.0;
    for (a, b) in [(ku, kv), (-ku, -kv), (ku, -kv), (-ku, kv)] {
        // c = O + u (u.d) + v (v.d), u = (1+a) x, v = (1+b) y.
        let c = Vec3::new(o.x + (1.0 + a) * (1.0 + a) * d.x, o.y + (1.0 + b) * (1.0 + b) * d.y, 0.0);
        let off = n.dot(c - l);
        worst = worst.max(off.abs());
        println!("REVIEW-SUM selection ({a:e},{b:e}): corner {:.4} eps off its separator", off / e);
    }
    println!("REVIEW-SUM worst {:.4} eps; the edge's own part alone {:.4} eps", worst / e, lift / 2f64.sqrt() / e);
}
