//! Review probe (PR 10814, reviewer R2): a generic runner. It reads cases from
//! the file named by `R2_CASES`, builds the two faces that each describes on
//! the frame's plane, and prints what every reader of the census says of them
//! at the point asked, to the file named by `R2_OUT`. The cases and the
//! reference answers are made by `scripts/review/r2_10814_survey.py`.
//!
//! Case lines, tokens parted by blanks, coordinates in the plane's `(u, v)`
//! about the frame's centre:
//!
//! - `F <id> | <loop A> | <loop B> | <qx> <qy> | <on A> | <on B>`: two faces.
//!   A loop is pieces, each from where the last stopped, counterclockwise
//!   about the plane's normal: `C cx cy r t0 t1`, `E cx cy a b rot t0 t1`,
//!   `S x y`. A conic piece with `t1 < t0` runs clockwise. `<on>` is `V<i>`
//!   (the start of piece `i`) or `E<i>` (inside piece `i`).
//! - `K <id> | <curve> t0 t1 at | <curve> t0 t1 at`: two courses, for
//!   `touch_arc::about`. A curve is `C cx cy r`, `E cx cy a b rot` or
//!   `L px py dx dy`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fmt::Write as _;

use super::*;

fn plane_point(x: f64, y: f64) -> Point3<f64> {
    let (c, _, u, v) = frame();
    c + u * x + v * y
}

/// A conic of the plane, counterclockwise about its normal or clockwise.
fn conic(kind: &str, p: &[f64], clockwise: bool) -> Curve3<f64> {
    let (_, n, u, v) = frame();
    let size = geom_core::Size::fixture;
    let axis = if clockwise { -n } else { n };
    match kind {
        "C" => Curve3::circle(plane_point(p[0], p[1]), axis, size(p[2]), u),
        "E" => {
            let x = u * p[4].cos() + v * p[4].sin();
            Curve3::ellipse(plane_point(p[0], p[1]), axis, size(p[2]), size(p[3]), x).unwrap()
        }
        other => panic!("no conic {other}"),
    }
}

pub(crate) enum Piece {
    Curve(Curve3<f64>, (f64, f64)),
    Segment(Point3<f64>),
}

pub(crate) fn pieces(tokens: &[&str]) -> Vec<Piece> {
    let mut out = Vec::new();
    let mut i = 0;
    let nums = |from: usize, n: usize| -> Vec<f64> {
        tokens[from..from + n]
            .iter()
            .map(|t| t.parse().unwrap())
            .collect()
    };
    while i < tokens.len() {
        match tokens[i] {
            "C" | "E" => {
                let n = if tokens[i] == "C" { 5 } else { 7 };
                let p = nums(i + 1, n);
                let (t0, t1) = (p[n - 2], p[n - 1]);
                let clockwise = t1 < t0;
                let curve = conic(tokens[i], &p, clockwise);
                let span = if clockwise { (-t0, -t1) } else { (t0, t1) };
                out.push(Piece::Curve(curve, span));
                i += n + 1;
            }
            "S" => {
                let p = nums(i + 1, 2);
                out.push(Piece::Segment(plane_point(p[0], p[1])));
                i += 3;
            }
            other => panic!("no piece {other}"),
        }
    }
    out
}

/// The face to the left of the loop of `pieces`, with its vertices (each the
/// start of its piece) and its edges.
pub(crate) fn add_loop(
    body: &mut Body<f64>,
    pieces: &[Piece],
) -> (FaceKey, Vec<VertexKey>, Vec<EdgeKey>) {
    let (origin, n, u, _) = frame();
    let tol = Tol::witness();
    let count = pieces.len();
    let starts: Vec<Point3<f64>> = (0..count)
        .map(|i| match (&pieces[i], &pieces[(i + count - 1) % count]) {
            (Piece::Curve(curve, span), _) => curve.eval(span.0),
            (Piece::Segment(_), Piece::Curve(curve, span)) => curve.eval(span.1),
            (Piece::Segment(_), Piece::Segment(to)) => *to,
        })
        .collect();
    // A loop is turned so that a conic comes first, where it has one: the
    // plane is then on an edge from the start.
    let turn = pieces
        .iter()
        .position(|p| matches!(p, Piece::Curve(..)))
        .unwrap_or(0);
    let seed = body
        .mvfs(starts[turn], geom_brep::FaceSense::ALONG)
        .unwrap();
    let curved = matches!(pieces[turn], Piece::Curve(..));
    let plane_frame = geom::Frame::new(origin, n, u);
    let early = curved.then(|| body.add_surface(Surface::Plane { frame: plane_frame }));
    let plane = early.unwrap_or_default();
    let spec = |i: usize| match &pieces[i] {
        Piece::Curve(curve, span) => EdgeCurveSpec {
            description: EdgeDescriptionSpec::Chart {
                surface: plane,
                image: None,
                wrap: false,
                declared: None,
            },
            carrier: curve.clone(),
            param_start: span.0,
            param_end: span.1,
        },
        Piece::Segment(_) => EdgeCurveSpec::line_between(starts[i], starts[(i + 1) % count]),
    };
    let at = |k: usize| (turn + k) % count;
    let mut vertices = vec![seed.vertex; count];
    let mut edges = Vec::new();
    let first = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            starts[at(1)],
            spec(at(0)),
            tol,
        )
        .expect("the first piece");
    vertices[at(1)] = first.vertex;
    edges.push(first.edge);
    let mut last = first.he_minus;
    for k in 1..count - 1 {
        let made = body
            .mev(
                MevSite::Fan {
                    he1: last,
                    he2: last,
                },
                starts[at(k + 1)],
                spec(at(k)),
                tol,
            )
            .expect("a piece");
        vertices[at(k + 1)] = made.vertex;
        edges.push(made.edge);
        last = made.he_minus;
    }
    let plane = early.unwrap_or_else(|| body.add_surface(Surface::Plane { frame: plane_frame }));
    let on = FaceSurface::Shared {
        key: plane,
        sense: geom_brep::FaceSense::AGAINST,
    };
    let site = MefSite::Chords {
        he1: last,
        he2: first.he_plus,
    };
    let closed = body
        .mef(site, spec(at(count - 1)), on, tol)
        .expect("the close");
    edges.push(closed.edge);
    edges.rotate_right(turn);
    (closed.face, vertices, edges)
}

fn on(token: &str, vertices: &[VertexKey], edges: &[EdgeKey]) -> FaceContainment {
    let i: usize = token[1..].parse().unwrap();
    match &token[..1] {
        "V" => FaceContainment::OnVertex(vertices[i]),
        "E" => FaceContainment::OnEdge(edges[i]),
        other => panic!("no place {other}"),
    }
}

fn said<E: core::fmt::Debug>(read: &Result<bool, E>) -> String {
    match read {
        Ok(true) => "T".into(),
        Ok(false) => "F".into(),
        Err(why) => format!("U:{why:?}").replace(' ', ""),
    }
}

fn faces_case(tokens: &[&str]) -> String {
    let parts: Vec<&[&str]> = tokens.split(|t| *t == "|").collect();
    let mut body = Body::<f64>::new();
    let (fa, va, ea) = add_loop(&mut body, &pieces(parts[1]));
    let (fb, vb, eb) = add_loop(&mut body, &pieces(parts[2]));
    let q = plane_point(parts[3][0].parse().unwrap(), parts[3][1].parse().unwrap());
    let on_a = on(parts[4][0], &va, &ea);
    let on_b = on(parts[5][0], &vb, &eb);
    let geo = snapshot(&body);
    let mut out = String::new();
    for (tag, [(x, on_x), (y, on_y)]) in [
        ("ab", [(fa, on_a), (fb, on_b)]),
        ("ba", [(fb, on_b), (fa, on_a)]),
    ] {
        let axis = crate::face_normal::face_outward_normal(&body, x)
            .unwrap()
            .vec();
        for (name, facing) in [("s", Facing::Same), ("o", Facing::Opposite)] {
            let mut errors = Vec::new();
            let pair = [(x, on_x), (y, on_y)];
            let at = (q, Angles::Asked);
            let cones = cones_meet(&body, &geo, pair, at, axis, facing, band(), &mut errors);
            write!(out, " cones{name}_{tag}={}", said(&cones)).unwrap();
            let at = (q, Angles::Decided);
            let old = cones_meet(&body, &geo, pair, at, axis, facing, band(), &mut errors);
            write!(out, " tang{name}_{tag}={}", said(&old)).unwrap();
        }
        let mut read = Vec::new();
        let meets = meets_at(
            &body,
            &geo,
            (x, on_x),
            (y, Facing::Same),
            q,
            band(),
            &mut read,
        );
        write!(out, " meets_{tag}={}", said(&meets)).unwrap();
        let cells = (EntityId::Face(x), EntityId::Face(y));
        let mut errors = Vec::new();
        let spot = Spot::Corner(q);
        let closure = in_overlap_closure(&body, &geo, (x, y), cells, spot, band(), &mut errors);
        let closure = closure.ok_or_else(|| {
            errors
                .iter()
                .map(|e| match e {
                    ValidationError::CensusUndecidable { .. } => "Undecidable",
                    ValidationError::CensusEscalated { .. } => "Escalated",
                    _ => "Other",
                })
                .collect::<Vec<_>>()
                .join("+")
        });
        write!(out, " clos_{tag}={}", said(&closure)).unwrap();
        let faces = face_interiors_meet(&body, &geo, x, y, Facing::Same, band());
        write!(out, " faces_{tag}={}", said(&faces)).unwrap();
        let arcs = arc_interiors_meet(&body, &geo, x, y, Facing::Same, band());
        write!(out, " arcs_{tag}={}", said(&arcs)).unwrap();
    }
    out
}

/// A course in the scalar `T`, each number of it lifted by `lift`: the
/// centre's or the line's point, the sizes, and the parameters.
fn course_of<T: geom::StoresFoot>(
    tokens: &[&str],
    lift: &impl Fn(f64) -> T,
) -> touch_arc::Course<T> {
    let nums: Vec<f64> = tokens[1..].iter().map(|t| t.parse().unwrap()).collect();
    let (c, n, u, v) = frame();
    let exact = |w: Vec3<f64>| w.map(T::from_f64);
    let point = |x: f64, y: f64| {
        let (x, y) = (lift(x), lift(y));
        c.map(T::from_f64) + exact(u) * x + exact(v) * y
    };
    let size = |x: f64| geom_core::Size::fixture(lift(x));
    let (curve, rest) = match tokens[0] {
        "C" => (
            Curve3::circle(point(nums[0], nums[1]), exact(n), size(nums[2]), exact(u)),
            &nums[3..],
        ),
        "E" => {
            let x = exact(u * nums[4].cos() + v * nums[4].sin());
            let at = point(nums[0], nums[1]);
            (
                Curve3::ellipse(at, exact(n), size(nums[2]), size(nums[3]), x).unwrap(),
                &nums[5..],
            )
        }
        "L" => {
            let dir = geom_core::UnitVec3::squared(exact(u * nums[2] + v * nums[3]));
            (Curve3::line(point(nums[0], nums[1]), dir), &nums[4..])
        }
        other => panic!("no curve {other}"),
    };
    touch_arc::Course {
        curve,
        span: (T::from_f64(rest[0]), T::from_f64(rest[1])),
        at: lift(rest[2]),
        stops: true,
    }
}

/// What `about` says, and where it says a touch, how the second leaves beside
/// the first for each two ways (`touch_arc::beside`): `P`, `N`, `A` (along),
/// `R` (the two leave the touch opposite ways), `u` (unread).
fn about_said<T: geom::StoresFoot + core::fmt::Debug>(
    a: &touch_arc::Course<T>,
    b: &touch_arc::Course<T>,
) -> String {
    let (_, n, _, _) = frame();
    let axis = n.map(T::from_f64);
    match touch_arc::about(a, b, band()) {
        touch_arc::About::Tangents => "Tangents".to_string(),
        touch_arc::About::Undecided => "Undecided".to_string(),
        touch_arc::About::Along => "Along".to_string(),
        touch_arc::About::Touch(parting) => {
            let mut out = format!("Touch:{:?}:{:?}:", parting.of_first, parting.of_second);
            for ways in [[true, true], [true, false], [false, true], [false, false]] {
                if (ways[0] == ways[1]) != parting.alike() {
                    out.push('R');
                    continue;
                }
                out.push(
                    match touch_arc::beside(&parting, [a, b], ways, axis, band()) {
                        Ok(crate::ray_order::Leave::Beside(geom_core::NonzeroSign::Positive)) => {
                            'P'
                        }
                        Ok(crate::ray_order::Leave::Beside(geom_core::NonzeroSign::Negative)) => {
                            'N'
                        }
                        Ok(crate::ray_order::Leave::Along) => 'A',
                        Ok(_) => '?',
                        Err(_) => 'u',
                    },
                );
            }
            out
        }
    }
}

/// Whether a member's answer denies a box's: both definite, and different.
/// `Tangents` against a touch is a denial too, since the one reads directions
/// and the other does not.
fn denies(boxed: &str, member: &str) -> bool {
    if boxed == "Undecided" || member == "Undecided" {
        return false;
    }
    let head = |s: &str| s.split(':').next().unwrap_or("").to_string();
    if head(boxed) != head(member) {
        return true;
    }
    if head(boxed) != "Touch" {
        return false;
    }
    let tail = |s: &str| s.rsplit(':').next().unwrap_or("").to_string();
    let sides = |s: &str| s.split(':').take(3).collect::<Vec<_>>().join(":");
    sides(boxed) != sides(member)
        || tail(boxed)
            .chars()
            .zip(tail(member).chars())
            .any(|(x, y)| x != 'u' && y != 'u' && x != y)
}

fn about_case(tokens: &[&str]) -> String {
    use geom_brep::curve_pair::{Span, at_an_angle, carriers_meet};
    let parts: Vec<&[&str]> = tokens.split(|t| *t == "|").collect();
    let same = |x: f64| x;
    let (a, b) = (course_of(parts[1], &same), course_of(parts[2], &same));
    let boxed = std::env::var("R2_BOX").ok().map(|w| {
        let w: f64 = w.parse().unwrap();
        let lift = |x: f64| geom_core::Interval::from_bounds(x - w, x + w);
        let (ba, bb) = (course_of(parts[1], &lift), course_of(parts[2], &lift));
        let boxed = about_said(&ba, &bb);
        // Members of the box: each number moved by a fixed share of the
        // half-width, eight ways.
        let mut denied = Vec::new();
        for k in 0..8u32 {
            let count = core::cell::Cell::new(0u32);
            let moved = |x: f64| {
                let i = count.get();
                count.set(i + 1);
                let h = (i
                    .wrapping_mul(2_654_435_761)
                    .wrapping_add(k.wrapping_mul(40_503))
                    >> 7)
                    % 5;
                x + w * (f64::from(h) - 2.0) * 0.499
            };
            let (ma, mb) = (course_of(parts[1], &moved), course_of(parts[2], &moved));
            let member = about_said(&ma, &mb);
            if denies(&boxed, &member) {
                denied.push(member);
            }
        }
        let denied = if denied.is_empty() {
            String::new()
        } else {
            format!(" DENIED_BY={}", denied.join(","))
        };
        format!(" box={boxed}{denied}")
    });
    let (sa, sb) = (Span::new(&a.curve, a.span), Span::new(&b.curve, b.span));
    let angle = at_an_angle(&sa, &sb, (a.at, b.at), band());
    let about = about_said(&a, &b);
    let whole = carriers_meet((&sa, a.at), (&sb, b.at), band());
    let kinds = |points: &[geom_brep::curve_pair::Meeting<f64>]| {
        points
            .iter()
            .map(|m| match m.kind {
                MeetingKind::Touch { .. } => 'T',
                MeetingKind::Crossing => 'X',
                MeetingKind::Along => 'A',
                MeetingKind::AtEnd => 'E',
                MeetingKind::Undecided => 'U',
            })
            .collect::<String>()
    };
    let whole = match whole {
        Ok(met) => format!("Ok:{}:{}", kinds(&met.points), met.undecided.is_some()),
        Err(refused) => {
            let why: String = format!("{:?}", refused.fault)
                .replace(' ', "")
                .chars()
                .take(70)
                .collect();
            format!("Err:{}:{why}", kinds(&refused.found))
        }
    };
    format!(
        " angle={angle} about={about} whole={whole}{}",
        boxed.unwrap_or_default()
    )
}

/// The two faces of a case line, each in a body of its own.
pub(crate) fn two_bodies(tokens: &[&str]) -> [(Body<f64>, FaceKey); 2] {
    let parts: Vec<&[&str]> = tokens.split(|t| *t == "|").collect();
    [1, 2].map(|i| {
        let mut body = Body::<f64>::new();
        let (face, _, _) = add_loop(&mut body, &pieces(parts[i]));
        (body, face)
    })
}

#[test]
fn review_10814_r2_runs_the_cases() {
    let Ok(path) = std::env::var("R2_CASES") else {
        return;
    };
    let out_path = std::env::var("R2_OUT").expect("R2_OUT");
    let text = std::fs::read_to_string(path).unwrap();
    std::panic::set_hook(Box::new(|_| {}));
    let mut out = String::new();
    for line in text.lines() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.is_empty() {
            continue;
        }
        let run = std::panic::catch_unwind(|| match tokens[0] {
            "F" => faces_case(&tokens),
            "K" => about_case(&tokens),
            other => panic!("no case {other}"),
        });
        match run {
            Ok(said) => writeln!(out, "{} {}{said}", tokens[0], tokens[1]).unwrap(),
            Err(why) => {
                let why = why
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| why.downcast_ref::<&str>().map(|s| (*s).to_string()))
                    .unwrap_or_default();
                let why: String = why.chars().take(160).collect();
                writeln!(
                    out,
                    "{} {} PANIC {}",
                    tokens[0],
                    tokens[1],
                    why.replace('\n', " ")
                )
                .unwrap();
            }
        }
    }
    std::fs::write(out_path, out).unwrap();
}
