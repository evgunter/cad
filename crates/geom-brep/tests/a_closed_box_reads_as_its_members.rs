//! **A box that leaves nothing open answers and records as each of its
//! members does**: the test of an edge against a face it lies on, touches or
//! crosses (`geom_brep::curve_face::cross`), and of two conics (`meet`).
//!
//! A leaf is certified where its readings leave nothing open. So a reading that
//! is dropped, though some member of the box could have answered by it, would
//! certify a leaf that does not hold what its members do. Each draw is a conic
//! beside a surface, or beside another conic, a gap apart that is about the
//! band's, and one length of it moves over a box.
#![allow(clippy::unwrap_used, clippy::panic, clippy::expect_used)]

use core::f64::consts::{PI, TAU};

use geom::{Curve3, StoresFoot, Surface};
use geom_brep::curve_pair::{Span, SpanEnd};
use geom_core::{Band, Interval, Point3, Real, Size, Tol, Vec3};
use test_utils::fuzz::Rng;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
fn unit(r: &mut Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
        if v.norm() > 0.1 && v.norm() < 1.0 {
            return v.normalize();
        }
    }
}
fn lift<T: Real>(v: Vec3<f64>) -> Vec3<T> {
    Vec3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z))
}
fn pt<T: Real>(v: Vec3<f64>) -> Point3<T> {
    Point3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z))
}

/// A conic: centre, normal, reference, semi-axes (`None`, a circle), span.
#[derive(Clone, Copy, Debug)]
struct Arc {
    c: Vec3<f64>,
    n: Vec3<f64>,
    u: Vec3<f64>,
    a: f64,
    b: Option<f64>,
    span: (f64, f64),
}
/// What the box's parameter `d` moves.
#[derive(Clone, Copy, Debug)]
enum Moves {
    Conic(Vec3<f64>),
    Size,
}
fn arc<T: StoresFoot>(k: &Arc, m: Moves, d: T) -> Curve3<T> {
    let (c, a) = match m {
        Moves::Conic(w) => (pt::<T>(k.c) + lift::<T>(w) * d, T::from_f64(k.a)),
        Moves::Size => (pt(k.c), T::from_f64(k.a) + d),
    };
    match k.b {
        None => Curve3::circle(c, lift(k.n), Size::fixture(a), lift(k.u)),
        Some(b) => Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(c, lift(k.n), lift(k.u)),
            Size::fixture(a),
            Size::fixture(T::from_f64(b)),
        )),
    }
}
#[derive(Clone, Copy, Debug)]
struct Face {
    kind: usize,
    o: Vec3<f64>,
    n: Vec3<f64>,
    u: Vec3<f64>,
    r: f64,
    small: f64,
}
fn face<T: geom_core::Decide>(f: &Face) -> Surface<T> {
    let frame = geom::Frame::new(pt::<T>(f.o), lift(f.n), lift(f.u));
    let k = T::from_f64;
    let tol = Tol::witness();
    match f.kind {
        0 => Surface::Sphere {
            frame,
            radius: geom::Radius::fixture(k(f.r), tol),
        },
        1 => Surface::Cylinder {
            frame,
            radius: geom::Radius::fixture(k(f.r), tol),
        },
        2 => Surface::Cone(geom::Cone::at_apex(
            frame,
            geom::ConeSlope::fixture_half_angle(k(f.r)),
        )),
        _ => Surface::Torus {
            frame,
            ring: geom::RingTorus::fixture(k(f.r), k(f.small), tol),
        },
    }
}

/// An answer's class, its verdicts and what it leaves open.
type Read = (String, Vec<String>, Vec<String>);
fn recorded(work: impl FnOnce() -> String) -> Read {
    let bracket = geom_core::k_stats::Bracket::open();
    let class = work();
    let record = bracket.finish();
    let verdicts = record.verdicts.iter();
    let verdicts = verdicts.map(|v| format!("{}:{:?}:{:?}", v.predicate, v.sign, v.role));
    let open = record.escalations.iter();
    (
        class,
        verdicts.collect(),
        open.map(|e| e.predicate().to_string()).collect(),
    )
}
/// The conic against the face: the pose and how many meetings, or a refusal
/// and how many were found.
fn crossed<T: geom_brep::ScalarLanes + StoresFoot>(k: &Arc, f: &Face, m: Moves, d: T) -> Read {
    use geom_brep::curve_face::Pose;
    let (c, s) = (arc(k, m, d), face::<T>(f));
    let span = Span::new(&c, (T::from_f64(k.span.0), T::from_f64(k.span.1)));
    recorded(|| match geom_brep::curve_face::cross(&span, &s, band()) {
        Ok(x) => {
            let pose = match x.pose {
                Pose::Lies(_) => "lies",
                // One answer by the pose's contract.
                Pose::Apart => "none",
                Pose::Isolated(_) if x.meetings.is_empty() => "none",
                Pose::Tangent(_) => "tangent",
                Pose::Through(_) => "through",
                Pose::Isolated(_) => "isolated",
            };
            format!("{pose} {}", x.meetings.len())
        }
        Err(r) => format!("refused {}", r.found.len()),
    })
}
/// The two conics: how many meetings and whether they share a run.
fn met<T: StoresFoot>(a: &Arc, b: &Arc, m: Moves, d: T) -> Read {
    let still = Moves::Conic(Vec3::new(0.0, 0.0, 0.0));
    let (ca, cb) = (arc(a, m, d), arc(b, still, T::from_f64(0.0)));
    let k = T::from_f64;
    let sa = Span::new(&ca, (k(a.span.0), k(a.span.1)));
    let sb = Span::new(&cb, (k(b.span.0), k(b.span.1)));
    recorded(|| match geom_brep::curve_pair::meet(&sa, &sb, band()) {
        Ok(x) => format!("met {} {}", x.points.len(), x.shares_a_run()),
        Err(_) => "refused".to_string(),
    })
}

/// A gap near the band: zero, within ε, about Kε and past it, or far.
fn gap(r: &mut Rng) -> f64 {
    let e = band().escalate();
    let s = if r.unit() < 0.5 { 1.0 } else { -1.0 };
    s * match (r.unit() * 6.0) as usize {
        0 => 0.0,
        1 => r.range(0.0, 0.15) * e,
        2 => r.range(0.1, 1.2) * e,
        3 => r.range(0.9, 4.0) * e,
        4 => r.log_uniform(4.0, 1e4) * e,
        _ => r.log_uniform(1e-5, 1e-1),
    }
}
fn span(r: &mut Rng) -> (f64, f64) {
    if r.unit() < 0.4 {
        return (-PI, PI);
    }
    let lo = r.range(-PI, PI);
    (lo, lo + r.range(0.05, TAU))
}
fn width(r: &mut Rng) -> f64 {
    r.log_uniform(1e-4, 1e4) * band().escalate()
}

/// A conic beside a surface.
fn face_draw(r: &mut Rng, case: usize) -> (Arc, Face, Moves) {
    let e = band().zero();
    let kind = case % 4;
    let n = unit(r);
    let (u, v) = n.orthonormal_basis();
    let phi = r.range(-PI, PI);
    let (u, v) = (u * phi.cos() + v * phi.sin(), v * phi.cos() - u * phi.sin());
    let o = unit(r)
        * if r.unit() < 0.3 {
            0.0
        } else {
            r.log_uniform(0.1, 50.0)
        };
    let size = |r: &mut Rng| {
        if r.unit() < 0.25 {
            r.log_uniform(20.0 * e, 1e-4)
        } else {
            r.log_uniform(1e-3, 1e3)
        }
    };
    let big = if kind == 3 {
        r.log_uniform(1e-2, 1e3)
    } else {
        size(r)
    };
    let f = Face {
        kind,
        o,
        n,
        u,
        r: if kind == 2 { r.range(0.15, 1.4) } else { big },
        small: big * r.range(0.05, 0.9),
    };
    let a = match r.unit() {
        x if x < 0.4 => size(r),
        x if x < 0.7 => big * r.range(0.05, 0.95),
        _ => big,
    };
    let g = gap(r);
    // A point on the surface, its outward normal and the two tangents.
    let along = if kind == 2 {
        a * r.range(0.5, 4.0)
    } else {
        r.range(-2.0, 2.0) * big
    };
    let (p, w, t1, t2) = match kind {
        0 => (o + u * f.r, u, v, n),
        1 => (o + u * f.r + n * along, u, v, n),
        2 => {
            let (s, c) = f.r.sin_cos();
            let gen_ = n * c + u * s;
            (o + gen_ * along, u * c - n * s, v, gen_)
        }
        _ => {
            let psi = r.range(-PI, PI);
            let w = u * psi.cos() + n * psi.sin();
            (
                o + u * f.r + w * f.small,
                w,
                v,
                n * psi.cos() - u * psi.sin(),
            )
        }
    };
    let turn = r.range(-PI, PI);
    let t = if r.unit() < 0.4 {
        if r.unit() < 0.5 { t1 } else { t2 }
    } else {
        t1 * turn.cos() + t2 * turn.sin()
    };
    let mut dir = w;
    let (c, nn, uu, a) = match (r.unit() * 8.0) as usize {
        // Beside it outside, plane through the normal: touches from outside.
        0 | 1 => (p + w * (a + g), t, w * -1.0, a),
        // Inside: touches from inside, or crosses.
        2 => (p - w * (a + g), t, w, a),
        // A circle on it: great, rim or tube circle, moved off by the gap.
        3 | 4 => match kind {
            0 => (o + w * g, t, w, f.r),
            1 => (o + n * along, n, u, (f.r + g).max(f.r * 0.1)),
            2 => {
                dir = n;
                (
                    o + n * (along * f.r.cos() + g),
                    n,
                    u,
                    along.abs().max(1e-6) * f.r.sin(),
                )
            }
            _ if r.unit() < 0.5 => (o + u * (f.r + g), v, u, f.small),
            _ => {
                let psi = r.range(-PI, PI);
                dir = n;
                (
                    o + n * (f.small * psi.sin() + g),
                    n,
                    u,
                    f.r + f.small * psi.cos(),
                )
            }
        },
        // In the tangent plane, touching at its own rim.
        5 => (p + w * g + t1 * a, w, t1 * -1.0, a),
        // Through the axis' point (a cone's apex), or across it at large.
        6 if kind == 2 => (o + t * (a + g), unit(r), t * -1.0, a),
        6 => (p + unit(r) * a * r.range(0.0, 1.5), unit(r), t, a),
        // Tilted, crossing at p.
        _ => {
            let m = unit(r);
            let q = m.orthonormal_basis().0;
            (p + q * a + w * g, m, q * -1.0, a)
        }
    };
    let uu = (uu - nn * uu.dot(nn)).normalize();
    let spun = r.range(-PI, PI);
    let uu = if r.unit() < 0.5 {
        uu
    } else {
        uu * spun.cos() + nn.cross(uu) * spun.sin()
    };
    let b = (r.unit() < 0.3).then(|| a * r.range(0.2, 0.999));
    let m = match r.unit() {
        x if x < 0.6 => Moves::Conic(dir),
        x if x < 0.8 => Moves::Conic(unit(r)),
        _ => Moves::Size,
    };
    (
        Arc {
            c,
            n: nn,
            u: uu,
            a,
            b,
            span: span(r),
        },
        f,
        m,
    )
}

/// Two conics that share a point, or stand a gap apart there, their spans
/// ending at it or running through it.
fn pair_draw(r: &mut Rng) -> (Arc, Arc, Moves) {
    let p = unit(r) * r.log_uniform(0.01, 50.0);
    let na = unit(r);
    let (ua, _) = na.orthonormal_basis();
    let ta = na.cross(ua);
    // `b`'s tangent at the point: across `a`, along it, or shallow to it.
    let lean = match (r.unit() * 4.0) as usize {
        0 => PI / 2.0,
        1 => 0.0,
        2 => r.log_uniform(1e-8, 1e-1),
        _ => r.range(0.0, PI),
    };
    let tilt = match (r.unit() * 4.0) as usize {
        0 => PI / 2.0,
        1 => r.log_uniform(1e-8, 1e-1),
        _ => r.range(0.0, PI),
    };
    let ub = ua * lean.cos() + (ta * lean.sin());
    let ub = if r.unit() < 0.5 { ub } else { unit(r) };
    let perp = (na - ub * na.dot(ub)).normalize();
    let nb = perp * tilt.cos() + ub.cross(perp) * tilt.sin();
    let (a, b) = (
        r.log_uniform(1e-3, 1e3),
        if r.unit() < 0.3 {
            0.0
        } else {
            r.log_uniform(1e-2, 1e2)
        },
    );
    let b = if b == 0.0 { a } else { b };
    let g = gap(r);
    let off = match (r.unit() * 3.0) as usize {
        0 => na,
        1 => ua,
        _ => unit(r),
    };
    let ends = |r: &mut Rng| match (r.unit() * 4.0) as usize {
        0 => (0.0, r.range(0.05, PI)),
        1 => (-r.range(0.05, PI), 0.0),
        2 => (-PI, PI),
        _ => (-r.range(0.02, 3.0), r.range(0.02, 3.0)),
    };
    let (sa, sb) = (ends(r), ends(r));
    let e = |r: &mut Rng, x: f64| (r.unit() < 0.25).then(|| x * r.range(0.2, 0.999));
    let (ea, eb) = (e(r, a), e(r, b));
    let m = match r.unit() {
        x if x < 0.4 => Moves::Conic(off),
        x if x < 0.8 => Moves::Conic(unit(r)),
        _ => Moves::Size,
    };
    (
        Arc {
            c: p - ua * a + off * g,
            n: na,
            u: ua,
            a,
            b: ea,
            span: sa,
        },
        Arc {
            c: p - ub * b,
            n: nb,
            u: ub,
            a: b,
            b: eb,
            span: sb,
        },
        m,
    )
}

/// The box of one draw, its ends, and three members inside.
struct Held {
    over: (f64, f64),
    members: [f64; 5],
}
/// A box about the drawn place, no wider than a tenth of `size`.
fn held(r: &mut Rng, size: f64) -> Held {
    let w = width(r).min(size * 0.1);
    let shift = r.range(-1.0, 1.0) * w;
    let (lo, hi) = (shift - w / 2.0, shift + w / 2.0);
    let members = [lo, hi, shift, lo + w * r.unit(), lo + w * r.unit()];
    Held {
        over: (lo, hi),
        members,
    }
}
impl Held {
    /// Every member of a box that leaves nothing open, beside what the box
    /// reads: `told` says what is wrong with one. Nothing for a box left open.
    fn first_wrong(
        &self,
        over: impl Fn(Interval) -> Read,
        at: impl Fn(f64) -> Read,
        told: impl Fn(&Read, &Read) -> bool,
    ) -> Option<String> {
        let (lo, hi) = self.over;
        let whole = over(Interval::from_bounds(lo, hi));
        if !whole.2.is_empty() {
            return None;
        }
        self.members.iter().find_map(|&d| {
            let one = at(d);
            told(&whole, &one).then(|| {
                let same = whole.1.iter().zip(&one.1).take_while(|(x, y)| x == y);
                let i = same.count();
                format!(
                    "box ({lo:e}, {hi:e}) reads {}, its member {d:e} {}; at verdict {i} {:?} against {:?}; the member leaves open {:?}",
                    whole.0, one.0, whole.1.get(i), one.1.get(i), one.2
                )
            })
        })
    }
}

/// Whether a member refuses about no meeting of its box: it finds as many
/// meetings outside its windows as the box answers, and leaves nothing open but
/// its own walk's cuts and where the window they left stands.
fn refused_by_its_own_walk(whole: &Read, member: &Read) -> bool {
    let found = |read: &Read| read.0.rsplit(' ').next().map(str::to_owned);
    let walks = |name: &String| name.contains("::Sub") || name.contains("WindowRead::Gap");
    !whole.0.starts_with("refused")
        && found(whole) == found(member)
        && member.0.starts_with("refused")
        && !member.2.is_empty()
        && member.2.iter().all(walks)
}

/// The draw of `seed` against a surface of `kind` (sphere, wall, cone, torus).
///
/// **What it does not hold of:** a member that refuses by its own walk
/// ([`refused_by_its_own_walk`]). A walk refuses the piece that it could not
/// settle, and a member that cuts elsewhere refuses another. The box's stands
/// clear of the span, so every meeting that a member has is one that the box
/// answers; a member's own may reach the span's end, where it has none.
fn face_case(kind: usize, seed: u64) -> Option<String> {
    let mut r = Rng::from_seed(seed);
    let (k, f, m) = face_draw(&mut r, kind);
    held(&mut r, k.a.min(k.b.unwrap_or(k.a))).first_wrong(
        |d| crossed(&k, &f, m, d),
        |d| crossed(&k, &f, m, d),
        |whole, one| whole != one && !refused_by_its_own_walk(whole, one),
    )
}
/// The draw of `seed`, two conics.
///
/// **What it does not hold of, neither of them the window's or the planes'
/// screen's:** a member that is left open itself, whose box is not, by its
/// spans' ends (`SpanRead::On`); and a record that parts by which conic is read
/// across the other
/// (`work/boxfinish/which-conic-is-read-across-the-other-parts-a-box-from-its-members.md`)
/// or by which road says that the found meetings are all.
fn pair_case(seed: u64) -> Option<String> {
    let mut r = Rng::from_seed(seed);
    let (a, b, m) = pair_draw(&mut r);
    held(&mut r, a.a.min(b.a)).first_wrong(
        |d| met(&a, &b, m, d),
        |d| met(&a, &b, m, d),
        |whole, one| whole.0 != one.0 && one.2.is_empty(),
    )
}

/// The draws of one search, a tenth of a second or so in a dev build.
const DRAWS: usize = 16;

/// The seed of the `n`th written draw.
const fn written(n: u64) -> u64 {
    n.wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

/// **Draws whose box is left open, and would not be were a reading dropped that
/// a member rests on.** Drawn at the default ε; at another they are draws like
/// any. Each was found red under one change:
///
/// - the ball cull dropped whatever the answer behind it;
/// - the rungs' record dropped where the cull stays;
/// - `Apart` said once with a rung left open.
#[test]
fn a_box_is_left_open_where_a_member_rests_on_a_reading_of_the_cull() {
    for (kind, n) in [(0, 34), (1, 90), (0, 5), (2, 10), (0, 25), (0, 44)] {
        let wrong = face_case(kind, written(n));
        assert_eq!(wrong, None, "kind {kind}, draw {n}");
    }
}

/// As above, of two conics: red where the window's record is dropped though it
/// does not hold.
#[test]
fn a_box_is_left_open_where_a_member_rests_on_the_window() {
    for n in [11, 83, 194] {
        assert_eq!(pair_case(written(n)), None, "draw {n}");
    }
}

/// **Past the span a box may refuse a window where a member finds roots**, and
/// neither says so: the walk goes round the whole turn, and the span has no
/// meeting there. A cone, beside a draw whose box and member part only there.
/// Red where a root's own readings, or its place past the span, stay on the record.
#[test]
fn a_root_past_the_span_leaves_nothing() {
    assert_eq!(face_case(2, 0x0314_6625_8413_0a79), None);
}

/// **A walk that reads the surface past the span does not change the record**: a
/// box whose walk round the turn reads a zero there, and a member whose walk does
/// not. Neither has a meeting on the span, and the two leave one record. Red where
/// the one is said clear and the other keeps its walk's readings.
#[test]
fn a_zero_read_past_the_span_does_not_change_the_record() {
    assert_eq!(face_case(1, 0x213d_8a33_7932_848c), None);
}

#[test]
fn a_closed_box_of_an_edge_and_a_face_reads_as_its_members() {
    let mut r = test_utils::fuzz::start("a_closed_box::faces");
    for case in 0..test_utils::fuzz::scaled(DRAWS) {
        let seed = r.next_u64();
        let wrong = face_case(case % 4, seed);
        assert_eq!(
            wrong,
            None,
            "kind {}, draw {seed:#x}; {}",
            case % 4,
            test_utils::fuzz::replay()
        );
    }
}

#[test]
fn a_closed_box_of_two_conics_answers_as_its_members() {
    let mut r = test_utils::fuzz::start("a_closed_box::pairs");
    for _ in 0..test_utils::fuzz::scaled(DRAWS) {
        let seed = r.next_u64();
        let wrong = pair_case(seed);
        assert_eq!(
            wrong,
            None,
            "draw {seed:#x}; {}",
            test_utils::fuzz::replay()
        );
    }
}

/// The side that a conic leaves a face to, from an end of its span.
fn leaves<T: geom_brep::ScalarLanes + StoresFoot>(
    k: &Arc,
    f: &Face,
    m: Moves,
    from: SpanEnd,
    d: T,
) -> Read {
    let (c, s) = (arc(k, m, d), face::<T>(f));
    leaves_from(&c, &s, k.span, from)
}

/// The side that `c` leaves `s` to from an end of `span`.
fn leaves_from<T: geom_brep::ScalarLanes>(
    c: &Curve3<T>,
    s: &Surface<T>,
    span: (f64, f64),
    from: SpanEnd,
) -> Read {
    use geom_brep::curve_face::{CrossRead, carrier_distance};
    let span = Span::new(c, (T::from_f64(span.0), T::from_f64(span.1)));
    let (t0, t1) = span.params();
    let at = c.eval(if from == SpanEnd::Start { t0 } else { t1 });
    let own = carrier_distance::foot(s, at).unwrap().normal;
    let facing = (s, own.map(geom_core::Real::without_tangent));
    let reads = [CrossRead::Apart; 2];
    recorded(
        || match carrier_distance::departure(reads, &span, from, facing, band()) {
            Ok(side) => format!("{side:?}"),
            Err(_) => "refused".to_owned(),
        },
    )
}

/// **An end of the span moved to a place where the whole turn meets the face**,
/// or beside it, and one span in seven a whole turn from there.
fn snapped(r: &mut Rng, k: &mut Arc, f: &Face, m: Moves, d: f64) {
    if r.unit() < 0.2 {
        return;
    }
    let (c, s) = (arc(k, m, d), face::<f64>(f));
    let turn = Span::new(&c, (-PI, PI));
    let (found, windows) = match geom_brep::curve_face::cross(&turn, &s, band()) {
        Ok(x) => (x.meetings, Vec::new()),
        Err(x) => (x.found, x.windows),
    };
    let middles = windows.iter().map(|w| 0.5 * (w.window.0 + w.window.1));
    let at: Vec<f64> = found
        .iter()
        .map(|q| q.place.value())
        .chain(middles)
        .collect();
    if at.is_empty() {
        return;
    }
    let e = band().zero() / k.a;
    let off = match (r.unit() * 5.0) as usize {
        0 | 1 => 0.0,
        2 => r.range(-3.0, 3.0) * e,
        3 => r.range(-30.0, 30.0) * e,
        _ => r.range(-1.0, 1.0) * r.log_uniform(1e-7, 1e-2),
    };
    let t = off + at[(r.unit() * at.len() as f64) as usize % at.len()];
    let len = if r.unit() < 0.15 {
        TAU
    } else {
        r.range(0.05, 6.0)
    };
    k.span = if r.unit() < 0.5 {
        (t, t + len)
    } else {
        (t - len, t)
    };
}

/// The draw of `seed`, the departure from each end.
fn departure_case(kind: usize, seed: u64) -> Option<String> {
    let mut r = Rng::from_seed(seed);
    let (mut k, f, m) = face_draw(&mut r, kind);
    let held = held(&mut r, k.a.min(k.b.unwrap_or(k.a)));
    snapped(&mut r, &mut k, &f, m, held.members[2]);
    [SpanEnd::Start, SpanEnd::Stop]
        .into_iter()
        .find_map(|from| {
            held.first_wrong(
                |d| leaves(&k, &f, m, from, d),
                |d| leaves(&k, &f, m, from, d),
                |whole, one| whole.0 != one.0,
            )
            .map(|wrong| format!("from {from:?}: {wrong}"))
        })
}

/// **A box that leaves nothing open leaves the face to the side that each of its
/// members does**, from either end, where an end stands on a root or a touch,
/// beside one, or on the seam of a whole turn. Red where a window stepped over
/// leaves nothing, and where a closed edge's meeting is one end's alone.
#[test]
fn a_closed_boxs_departure_is_its_members() {
    let mut r = test_utils::fuzz::start("a_closed_box::departures");
    for case in 0..test_utils::fuzz::scaled(4 * DRAWS) {
        let seed = r.next_u64();
        assert_eq!(
            departure_case(case % 4, seed),
            None,
            "kind {}, draw {seed:#x}; {}",
            case % 4,
            test_utils::fuzz::replay()
        );
    }
}

/// The side that a circle leaves the wall of radius `1 + wider` about `z` to, from
/// its parameter 0. Its radius is 0.5 and its centre `(1, 0, 0)`, in the plane
/// `x = 1` turned by `turned` about its diameter along `z`. So it starts on the wall
/// of radius 1 at every turn, and touches it there at none.
fn beside_the_wall<T: geom_brep::ScalarLanes + StoresFoot>(turned: T, wider: T) -> Read {
    let (k, o) = (T::from_f64, T::from_f64(0.0));
    let (s, c) = turned.sin_cos();
    let up = Vec3::new(o, o, k(1.0));
    let circle = Curve3::circle(
        Point3::new(k(1.0), o, o),
        Vec3::new(o - c, s, o),
        Size::fixture(k(0.5)),
        up,
    );
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), up, Vec3::new(k(1.0), o, o)),
        radius: geom::Radius::fixture(k(1.0) + wider, Tol::witness()),
    };
    leaves_from(&circle, &wall, (0.0, 1.0), SpanEnd::Start)
}

/// **A departure rests on the window it steps over, where a member may leave to
/// the other side inside it.** The circle turned by `h` dips `h²/2` into the wall
/// before it leaves outward.
///
/// - Turned either way by up to `√ε`, it dips half the band's zero. No member
///   enters the wall, and the box answers and leaves nothing.
/// - A twentieth past `√(2ε)`, a member dips past the zero, and the box is left
///   open; and so it is where the members enter and answer so.
///
/// Red where a window stepped over leaves nothing whatever it holds, and where
/// it rests though the circle keeps to one side in it.
#[test]
fn a_departure_rests_on_a_window_its_member_may_turn_in() {
    let zero = band().zero();
    let over = |h: f64| beside_the_wall(Interval::from_bounds(-h, h), Interval::from_f64(0.0));
    for h in [0.0, 0.1 * zero.sqrt(), zero.sqrt()] {
        let (said, _, open) = over(h);
        assert_eq!((said.as_str(), open), ("Above", Vec::new()), "±{h:e}");
        for d in [-h, 0.0, h] {
            assert_eq!(beside_the_wall(d, 0.0).0, "Above", "at {d:e}");
        }
    }
    for h in [1.05 * (2.0 * zero).sqrt(), 1e-2] {
        let (said, _, open) = over(h);
        assert!(!open.is_empty(), "±{h:e} answers {said} with nothing open");
    }
    assert_eq!(beside_the_wall(-1e-2, 0.0).0, "Below");
    assert_eq!(beside_the_wall(1e-2, 0.0).0, "Above");
}

/// As above, the wall's radius moved: past the band a member starts inside the
/// wall, or clear of it.
#[test]
fn a_departure_over_a_boxed_wall_is_left_open() {
    for h in [1e3 * band().zero(), 1e-2] {
        let wider = Interval::from_bounds(-h, h);
        let (said, _, open) = beside_the_wall(Interval::from_f64(0.0), wider);
        assert!(
            said == "refused" || !open.is_empty(),
            "±{h:e} answers {said} with nothing open"
        );
    }
}
