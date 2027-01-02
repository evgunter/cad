//! **`topo::releases_along`**: whether every line along a pull meets a
//! body's material in one stretch (`docs/DRAFT-DESIGN.md` DR6).
//!
//! Each body here comes with its material written down again by hand, as a
//! function of a point, which knows no face, edge or normal. Dense lines
//! along the pull are followed through that function and their stretches
//! counted. A proof is held to no line that has two, and a refutation to
//! the line that it names and to lines all round it.
//!
//! A part and its pull turned together are the same question, so each row
//! that is answered is asked again turned by drawn turns, and answers alike.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec2, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop, SketchPlane};
use std::rc::Rc;
use sweep::test_support::{ball_poled_y, corners, extruded, finished, sketch_at};
use topo::{Body, Release, Undercut, Unproven, releases_along};

trait Lane: topo::props::CertifiedPolicy + geom_core::CertifiedBounds {
    /// How many turns a row is asked at.
    const TURNS: usize;
    /// Whether a torus turned is as sharp.
    const RINGS_TURN: bool;
    /// Whether a body that is turned is enclosed to far less than ε: a turn
    /// widens an enclosure to some hundreds of roundings.
    fn turns_are_sharp() -> bool;
    /// Whether every line that a ring is refuted by reads past the band: a
    /// line that leans little on a tube is enclosed to some hundreds of
    /// roundings there, and near that ε some are left open.
    fn rings_are_sharp() -> bool;
}
impl Lane for f64 {
    const TURNS: usize = 6;
    const RINGS_TURN: bool = true;
    fn turns_are_sharp() -> bool {
        true
    }
    fn rings_are_sharp() -> bool {
        true
    }
}
impl Lane for Interval {
    const TURNS: usize = 2;
    const RINGS_TURN: bool = false;
    fn turns_are_sharp() -> bool {
        eps() > 1e-11
    }
    fn rings_are_sharp() -> bool {
        eps() > 1e-11
    }
}

type Done<T> = <T as topo::AtRestPolicy>::Finished;
type P = [f64; 3];
type Outline = Vec<(f64, f64)>;

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// ε, in metres.
fn eps() -> f64 {
    band().zero()
}

// ---- The material by hand. ----

/// Whether `(x, y)` is inside a polygon, by the sides a level ray crosses.
fn in_polygon(outline: &[(f64, f64)], x: f64, y: f64) -> bool {
    let n = outline.len();
    let crossed = (0..n).filter(|&i| {
        let ((x0, y0), (x1, y1)) = (outline[i], outline[(i + 1) % n]);
        (y0 > y) != (y1 > y) && x < x0 + (y - y0) / (y1 - y0) * (x1 - x0)
    });
    crossed.count() % 2 == 1
}

fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn plus(a: P, b: P, t: f64) -> P {
    [a[0] + b[0] * t, a[1] + b[1] * t, a[2] + b[2] * t]
}

fn unit(a: P) -> P {
    let n = dot(a, a).sqrt();
    [a[0] / n, a[1] / n, a[2] / n]
}

/// `x` turned by `by` about the unit `k`.
fn spun(x: P, k: P, by: f64) -> P {
    let (sin, cos) = by.sin_cos();
    let side = [
        k[1] * x[2] - k[2] * x[1],
        k[2] * x[0] - k[0] * x[2],
        k[0] * x[1] - k[1] * x[0],
    ];
    let turned = plus(x.map(|v| v * cos), side, sin);
    plus(turned, k, dot(k, x) * (1.0 - cos))
}

/// Two directions square to `p` and to each other.
fn square_to(p: P) -> [P; 2] {
    let other = if p[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = unit(plus(other, p, -dot(other, p)));
    let v = [
        p[1] * u[2] - p[2] * u[1],
        p[2] * u[0] - p[0] * u[2],
        p[0] * u[1] - p[1] * u[0],
    ];
    [u, v]
}

/// How many stretches of material the line through `at` along `p` meets.
fn stretches(holds: &dyn Fn(P) -> bool, at: P, p: P, far: f64) -> usize {
    let steps = 400;
    let (mut count, mut was) = (0, false);
    for k in 0..=steps {
        let t = far * (2.0 * f64::from(k) / f64::from(steps) - 1.0);
        let is = holds(plus(at, p, t));
        count += usize::from(is && !was);
        was = is;
    }
    count
}

/// The most stretches that any of many lines along `p` meets, over a ball
/// of radius `far` about `middle`.
fn most_stretches(holds: &dyn Fn(P) -> bool, middle: P, p: P, far: f64) -> usize {
    let [u, v] = square_to(p);
    let n = 45;
    let mut most = 0;
    for i in 0..n {
        for j in 0..n {
            // Off every round number, so that no line runs in a face.
            let place = |k: i32| far * (2.0 * (f64::from(k) + 0.4142) / f64::from(n) - 1.0);
            let at = plus(plus(middle, u, place(i)), v, place(j) * 0.9917);
            most = most.max(stretches(holds, at, p, far));
        }
    }
    most
}

// ---- The bodies. ----

struct Part<T: Lane> {
    body: Done<T>,
    holds: Rc<dyn Fn(P) -> bool>,
    middle: P,
    far: f64,
}

impl<T: Lane> Part<T> {
    fn new(body: Body<T>, (middle, far): (P, f64), holds: impl Fn(P) -> bool + 'static) -> Self {
        Self {
            body: finished("the part", body, tol()),
            holds: Rc::new(holds),
            middle,
            far,
        }
    }
}

fn polygon<T: Lane>(outline: &[(f64, f64)]) -> ProfileLoop<T> {
    bulge_loop(corners(outline))
}

/// `outline` in the plane of `x` and `y`, a metre deep, less round holes.
fn prism<T: Lane>(outline: Outline, holes: Vec<(f64, f64, f64)>) -> Part<T> {
    let mut loops = vec![polygon(&outline)];
    for &(x, y, r) in &holes {
        let [x, y, r] = [x, y, r].map(T::from_f64);
        loops.push(profile::circle(Point2::new(x, y), r, tol()).unwrap().into());
    }
    let body = extruded(sketch_at(T::zero()), loops, T::one(), tol());
    Part::new(body, ([0.0, 0.0, 0.5], 2.6), move |[x, y, z]| {
        (0.0..=1.0).contains(&z)
            && in_polygon(&outline, x, y)
            && holes
                .iter()
                .all(|&(a, b, r)| (x - a).powi(2) + (y - b).powi(2) > r * r)
    })
}

/// An outline's corners, each with the bulge of the side that leaves it: the
/// tangent of a quarter of the arc's turn, and zero where it is straight.
type Bulged = Vec<(f64, f64, f64)>;

fn bulged<T: Lane>(outline: &[(f64, f64, f64)]) -> ProfileLoop<T> {
    let corner =
        |&(x, y, bulge): &(f64, f64, f64)| (Point2::new(x, y).map(T::from_f64), T::from_f64(bulge));
    bulge_loop(outline.iter().map(corner).collect())
}

/// The bulge of a quarter of a circle.
const QUARTER: f64 = 0.414_213_562_373_095_1;

/// Whether the point is inside, by the times that the way out from it
/// crosses the outline.
fn in_bulged(outline: &Bulged, x: f64, y: f64) -> bool {
    let next = outline.iter().cycle().skip(1);
    let crossed = |&(ax, ay, bulge): &(f64, f64, f64), &(bx, by, _): &(f64, f64, f64)| {
        if bulge == 0.0 {
            let on = (ay > y) != (by > y);
            return usize::from(on && x < ax + (y - ay) / (by - ay) * (bx - ax));
        }
        let (ux, uy) = (bx - ax, by - ay);
        let in_by = (1.0 - bulge * bulge) / (4.0 * bulge);
        let (cx, cy) = (0.5 * (ax + bx) - uy * in_by, 0.5 * (ay + by) + ux * in_by);
        let half = (ax - cx).powi(2) + (ay - cy).powi(2) - (y - cy).powi(2);
        if half <= 0.0 {
            return 0;
        }
        // The arc is on the right of its chord where it turns left.
        let on = |at: f64| at > x && (ux * (y - ay) - uy * (at - ax)) * bulge < 0.0;
        [cx - half.sqrt(), cx + half.sqrt()]
            .into_iter()
            .filter(|&at| on(at))
            .count()
    };
    let times: usize = outline.iter().zip(next).map(|(a, b)| crossed(a, b)).sum();
    times % 2 == 1
}

/// A rectangle about the origin with these four radii to its corners.
fn rounded(a: f64, b: f64, radii: [f64; 4]) -> Bulged {
    let [r, s, t, u] = radii;
    vec![
        (a - r, -b, QUARTER),
        (a, -b + r, 0.0),
        (a, b - s, QUARTER),
        (a - s, b, 0.0),
        (-a + t, b, QUARTER),
        (-a, b - t, 0.0),
        (-a, -b + u, QUARTER),
        (-a + u, -b, 0.0),
    ]
}

/// These corners, against the clock, each an arc of this radius.
fn round_corners(corners: &[(f64, f64)], radius: f64) -> Bulged {
    let n = corners.len();
    let way = |a: (f64, f64), b: (f64, f64)| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let long = dx.hypot(dy);
        (dx / long, dy / long)
    };
    (0..n)
        .flat_map(|i| {
            let at = corners[i];
            let before = way(corners[(i + n - 1) % n], at);
            let after = way(at, corners[(i + 1) % n]);
            let turn = (before.0 * after.1 - before.1 * after.0)
                .atan2(before.0 * after.0 + before.1 * after.1);
            let cut = radius * (turn / 2.0).tan();
            [
                (
                    at.0 - before.0 * cut,
                    at.1 - before.1 * cut,
                    (turn / 4.0).tan(),
                ),
                (at.0 + after.0 * cut, at.1 + after.1 * cut, 0.0),
            ]
        })
        .collect()
}

/// A loop turned once about `y`, or `None` where a corner of it or the
/// rounding of what it makes is in the band.
fn turned<T: Lane>(loop_: ProfileLoop<T>) -> Option<Body<T>> {
    let profile = Profile::new(SketchPlane::<T>::xy(), vec![loop_])
        .validate(tol())
        .ok()?;
    let axis = sweep::RevolveAxis {
        origin: Point2::new(T::zero(), T::zero()),
        dir: Vec2::new(T::zero(), T::one()),
    };
    let made = sweep::revolve(&profile, axis, sweep::Revolution::Full, tol()).ok()?;
    Some(topo::FinishedBody::into_body(made.body))
}

/// `outline`, its first number a distance from the `y` axis, turned about it.
fn lathe<T: Lane>(outline: Outline) -> Option<Part<T>> {
    let body = turned(polygon(&outline))?;
    Some(Part::new(body, ([0.0; 3], 1.5), move |[x, y, z]| {
        in_polygon(&outline, x.hypot(z), y)
    }))
}

fn lathed<T: Lane>(outline: Outline) -> Part<T> {
    lathe(outline).expect("the outline turns")
}

fn torus<T: Lane>() -> Part<T> {
    ring(1.5, 0.5, 0.0)
}

/// A torus about `y`, at a height.
fn ring<T: Lane>(major: f64, minor: f64, height: f64) -> Part<T> {
    let at = Point2::new(major, height).map(T::from_f64);
    let circle = profile::circle(at, T::from_f64(minor), tol());
    Part::new(
        turned(circle.unwrap().into()).expect("the circle turns"),
        ([0.0; 3], 2.1),
        move |[x, y, z]| (x.hypot(z) - major).powi(2) + (y - height).powi(2) < minor * minor,
    )
}

/// The outline of the part turned end over end.
fn over(outline: &Bulged) -> Bulged {
    let count = outline.len();
    (0..count)
        .rev()
        .map(|k| {
            let (x, y, _) = outline[k];
            (x, -y, outline[(k + count - 1) % count].2)
        })
        .collect()
}

/// The outline turned about `y`, all the way or `by` of the way from `x`
/// toward `−z`, or `None` where it makes no body.
fn round_part<T: Lane>(outline: &Bulged, by: Option<f64>) -> Option<Part<T>> {
    let corners = (outline.iter())
        .map(|&(x, y, bulge)| (Point2::new(x, y).map(T::from_f64), T::from_f64(bulge)))
        .collect();
    let loop_ = bulge_loop(corners);
    let body = match by {
        None => turned(loop_)?,
        Some(angle) => {
            let section = Profile::new(SketchPlane::<T>::xy(), vec![loop_]);
            let axis = sweep::RevolveAxis {
                origin: Point2::new(T::zero(), T::zero()),
                dir: Vec2::new(T::zero(), T::one()),
            };
            let by = sweep::Revolution::Partial(T::from_f64(angle));
            let made = sweep::revolve(&section.validate(tol()).ok()?, axis, by, tol());
            topo::FinishedBody::into_body(made.ok()?.body)
        }
    };
    let outline = outline.clone();
    Some(Part::new(body, ([0.0; 3], 1.7), move |[x, y, z]| {
        let turn = (-z).atan2(x).rem_euclid(core::f64::consts::TAU);
        by.is_none_or(|by| turn < by) && in_bulged(&outline, x.hypot(z), y)
    }))
}

fn ball<T: Lane>() -> Part<T> {
    let at = Vec3::new(T::zero(), T::zero(), T::zero());
    Part::new(ball_poled_y(T::one(), at, tol()), ([0.0; 3], 1.1), |p| {
        dot(p, p) < 1.0
    })
}

type Bounds3 = [(f64, f64); 3];

fn brick<T: Lane>(at: Bounds3) -> Body<T> {
    sweep::test_support::brick(at[0], at[1], at[2], tol())
}

fn in_brick(at: Bounds3, p: P) -> bool {
    (0..3).all(|i| at[i].0 <= p[i] && p[i] <= at[i].1)
}

/// Bricks united into one body.
fn united<T: Lane>(bricks: Vec<Bounds3>) -> Part<T> {
    let mut all = finished("a brick", brick::<T>(bricks[0]), tol());
    for &next in &bricks[1..] {
        let next = finished("a brick", brick::<T>(next), tol());
        let out = topo::union(&all, &next, tol()).expect("the bricks unite");
        all = out.body().unwrap().body.clone();
    }
    Part::new(all.into_raw(), ([0.0, 0.0, 1.8], 2.6), move |p| {
        bricks.iter().any(|&at| in_brick(at, p))
    })
}

type Shaped<T> = (Done<T>, Rc<dyn Fn(P) -> bool>);

/// `a` less `b`, or with it.
fn less<T: Lane>((a, in_a): Shaped<T>, (b, in_b): Shaped<T>) -> Shaped<T> {
    let out = topo::subtract(&a, &b, tol()).expect("the one is cut by the other");
    let body = out.body().unwrap().body.clone();
    (body, Rc::new(move |p| in_a(p) && !in_b(p)))
}

fn with<T: Lane>((a, in_a): Shaped<T>, (b, in_b): Shaped<T>) -> Shaped<T> {
    let out = topo::union(&a, &b, tol()).expect("the two unite");
    let body = out.body().unwrap().body.clone();
    (body, Rc::new(move |p| in_a(p) || in_b(p)))
}

fn block<T: Lane>(at: Bounds3) -> Shaped<T> {
    let body = finished("a block", brick::<T>(at), tol());
    (body, Rc::new(move |p| in_brick(at, p)))
}

/// What is over an outline, from the one height to the other.
fn bar<T: Lane>(outline: &Bulged, (z0, z1): (f64, f64)) -> Shaped<T> {
    let [z, by] = [z0, z1 - z0].map(T::from_f64);
    let body = extruded(sketch_at(z), vec![bulged(outline)], by, tol());
    let outline = outline.clone();
    let holds = move |[x, y, z]: P| z0 < z && z < z1 && in_bulged(&outline, x, y);
    (finished("a bar", body, tol()), Rc::new(holds))
}

/// A part that stands from the ground to about a metre up.
fn whole<T: Lane>(shaped: Shaped<T>) -> Part<T> {
    let holds = shaped.1;
    let about = ([0.0, 0.0, 0.5], 1.7);
    Part::new(shaped.0.into_raw(), about, move |p| holds(p))
}

/// The faces of one kind put on one surface, each side kept.
fn on_one_surface<T: Lane>(body: &Done<T>, kind: geom::SurfaceKind) -> Body<T> {
    use topo::construction::{Construct as _, Rechart, Redescription};
    let faces: Vec<_> = body
        .face_views()
        .filter(|face| face.surface().unwrap().kind() == kind)
        .map(|face| (face.key(), face.sense()))
        .collect();
    let surface = |face| body.get_face(face).unwrap().surface;
    let one = surface(faces[0].0);
    let mut out: Body<T> = body.clone().into_raw();
    for &(face, sense) in faces.iter().filter(|(face, _)| surface(*face) != one) {
        let charts = vec![Rechart::shared(one, face, sense)];
        let specs = out.carried_redescriptions(&charts).expect("redescribes");
        out.set_face_surfaces_describing(charts, &Redescription::keeping_curves(specs), tol())
            .expect("the faces are on one surface");
    }
    out
}

/// Two bodies held as two solids of one, uncut where they overlap.
fn beside<T: Lane>(a: Part<T>, b: Part<T>) -> Part<T> {
    let mut body = a.body.clone().into_raw();
    topo::graft_disjoint(&mut body, &b.body).expect("the graft takes the second solid");
    let (one, two) = (a.holds, b.holds);
    Part::new(body, (a.middle, a.far.max(b.far)), move |p| {
        one(p) || two(p)
    })
}

trait Raw<T: Lane> {
    fn into_raw(self) -> Body<T>;
}

impl<T: Lane, F: topo::FinishedBody<Scalar = T>> Raw<T> for F {
    fn into_raw(self) -> Body<T> {
        self.into_body()
    }
}

// ---- Asking, and holding the answer to the lines. ----

fn mid<T: Lane>(x: T) -> f64 {
    0.5 * (x.lo() + x.hi())
}

fn at<T: Lane>(p: Point3<T>) -> P {
    [mid(p.x), mid(p.y), mid(p.z)]
}

fn pulled<T: Lane>(p: P) -> UnitVec3<T> {
    match p {
        [1.0, 0.0, 0.0] => UnitVec3::exact_x(),
        [0.0, 1.0, 0.0] => UnitVec3::exact_y(),
        [0.0, 0.0, 1.0] => UnitVec3::exact_z(),
        [x, y, z] => UnitVec3::along(Vec3::new(x, y, z).map(T::from_f64)),
    }
}

/// Whether the wall that the line goes into at `end` is still gone into `far`
/// aside: `into` is the way into the material. It is followed out from `end`,
/// since the material behind it can be as thin there as it likes.
fn wall_goes_on<T: Lane>(
    part: &Part<T>,
    (end, into): (P, P),
    (aside, far): (P, f64),
    gap: f64,
) -> bool {
    const STEPS: u32 = 64;
    let (mut height, mut climb) = (0.0, 0.0);
    for k in 1..=STEPS {
        let foot = plus(end, aside, far * f64::from(k) / f64::from(STEPS));
        let solid = |height: f64| (part.holds)(plus(foot, into, height));
        // Where it would be if it went on straight, and from there the way
        // that the wall is, each step a hundredth of how far it has come.
        let guess = height + climb;
        let inside = solid(guess);
        let (way, most) = if inside {
            (-1.0, gap / 2.0)
        } else {
            (1.0, 2.0 * gap)
        };
        let (mut near, mut off) = (guess, 1e-9 * gap);
        while solid(guess + way * off) == inside {
            near = guess + way * off;
            off *= 1.01;
            if off > most {
                return false;
            }
        }
        let mut beyond = guess + way * off;
        for _ in 0..40 {
            let half = 0.5 * (near + beyond);
            if solid(half) == inside {
                near = half;
            } else {
                beyond = half;
            }
        }
        (height, climb) = (near, near - height);
    }
    true
}

/// The witness is what it says, by the material alone.
fn holds_up<T: Lane>(name: &str, part: &Part<T>, p: P, found: &Undercut<T>) {
    let (from, to) = (at(found.from), at(found.to));
    let (gap, reach) = (mid(found.gap), mid(found.reach));
    let least = band().escalate();
    assert!(gap > least && reach > least, "{name}: {gap} {reach}");
    let across = plus(plus(to, from, -1.0), p, -gap);
    assert!(
        dot(across, across).sqrt() < 1e-9,
        "{name}: one line, {across:?}"
    );
    // The faces lean there by a sine of at least `reach / gap`, so this far
    // along the line is past the rounding of a point on one.
    let near = (1e-4 * gap.min(reach)).max(1e-14 * gap / reach);
    let reads = [
        (from, -near, true),
        (from, near, false),
        (to, -near, false),
        (to, near, true),
    ];
    for (x, by, solid) in reads {
        assert_eq!(
            (part.holds)(plus(x, p, by)),
            solid,
            "{name}: {by} from {x:?}"
        );
    }
    for k in 1..50 {
        let between = plus(from, p, gap * f64::from(k) / 50.0);
        assert!(!(part.holds)(between), "{name}: air at {between:?}");
    }
    let [u, v] = square_to(p);
    for k in 0..12 {
        let turn = f64::from(k) * core::f64::consts::TAU / 12.0;
        let aside = plus(plus([0.0; 3], u, turn.cos()), v, turn.sin());
        let middle = plus(plus(from, p, gap / 2.0), aside, reach * 0.99);
        let open = (-20..=20).any(|k| !(part.holds)(plus(middle, p, gap * f64::from(k) / 41.0)));
        let solid = |way: f64| {
            let end = plus(plus(from, p, gap / 2.0), p, way * gap / 2.0);
            wall_goes_on(
                part,
                (end, plus([0.0; 3], p, way)),
                (aside, reach * 0.99),
                gap,
            )
        };
        assert!(
            open && solid(-1.0) && solid(1.0),
            "{name}: a line {reach} aside at {turn}: {found:?}"
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Says {
    Proven,
    Refuted,
    Open,
}

fn said<T: Lane>(release: &Release<T>) -> Says {
    match release {
        Release::Proven => Says::Proven,
        Release::Refuted(_) => Says::Refuted,
        Release::NotDecided { .. } => Says::Open,
    }
}

/// `part` asked along the unit direction `p` and against it, each witness
/// held to the material, and the two answers of one kind.
fn asked<T: Lane>(name: &str, part: &Part<T>, p: P) -> [Release<T>; 2] {
    let both = asked_along(name, part, pulled(p));
    let [along, back] = &both;
    assert_eq!(said(along), said(back), "{name}: {along:?}, back {back:?}");
    both
}

/// [`asked`], the two answers not held to each other.
fn asked_along<T: Lane>(name: &str, part: &Part<T>, pull: UnitVec3<T>) -> [Release<T>; 2] {
    [pull, -pull].map(|pull| {
        let said = releases_along(&part.body, pull, band(), tol());
        if let Release::Refuted(found) = &said {
            let [x, y, z] = [pull.get().x, pull.get().y, pull.get().z].map(mid);
            holds_up(name, part, [x, y, z], found);
        }
        said
    })
}

/// The part turned by an angle about an axis through the origin.
fn part_turned<T: Lane>(part: &Part<T>, axis: P, by: f64) -> (Part<T>, RigidMotion<T>) {
    let motion = RigidMotion::rotation(pulled(axis), T::from_f64(by)).unwrap();
    let body = topo::transform_rigid(&part.body.clone().into_raw(), &motion).expect("it turns");
    let k = unit(axis);
    let holds = part.holds.clone();
    let turned = Part {
        body: finished("the part, turned", body, tol()),
        holds: Rc::new(move |x| holds(spun(x, k, -by))),
        middle: spun(part.middle, k, by),
        far: part.far,
    };
    (turned, motion)
}

/// The part and its pull turned together, about a drawn axis by a drawn
/// angle, and what to call it.
fn turned_together<T: Lane>(
    rng: &mut test_utils::fuzz::Rng,
    part: &Part<T>,
    pull: UnitVec3<T>,
) -> (String, Part<T>, UnitVec3<T>) {
    let axis = [(); 3].map(|()| rng.range(-1.0, 1.0));
    let by = rng.range(0.0, core::f64::consts::TAU);
    let (turned, motion) = part_turned(part, axis, by);
    let name = format!(
        "turned by {by} about {axis:?}; {}",
        test_utils::fuzz::replay()
    );
    (name, turned, motion.turn(pull))
}

/// Asks `part` along `p` and against it, holds each answer to the lines,
/// and wants `want`. `releases` is what is true of the part.
#[track_caller]
fn as_drawn<T: Lane>(name: &str, part: &Part<T>, p: P, releases: bool, want: Says) -> Release<T> {
    let counted = most_stretches(&*part.holds, part.middle, p, part.far);
    assert_eq!(counted <= 1, releases, "{name}: {counted} stretches");
    let [along, back] = asked(name, part, p);
    assert_eq!(said(&along), want, "{name}: {along:?}");
    assert_eq!(said(&back), want, "{name}, pulled back: {back:?}");
    assert!(want != Says::Proven || releases, "{name}: a false proof");
    assert!(
        want != Says::Refuted || !releases,
        "{name}: a false witness"
    );
    along
}

/// Asks a part that releases where its enclosures may be too wide beside ε
/// for a proof: it is never refuted.
#[track_caller]
fn never_refuted<T: Lane>(name: &str, part: &Part<T>, p: P) {
    let counted = most_stretches(&*part.holds, part.middle, p, part.far);
    assert!(counted <= 1, "{name}: {counted} stretches");
    for got in asked_along(name, part, pulled(p)) {
        println!("{name}: {:?}", said(&got));
        assert_ne!(said(&got), Says::Refuted, "{name}: {got:?}");
    }
}

/// [`as_drawn`], and where that is an answer the same `turns` times with the
/// part and its pull turned together. Where a turn leaves the part's
/// enclosures too wide beside ε, no answer will do there, and the other one
/// never.
#[track_caller]
fn row_at<T: Lane>(
    name: &str,
    (part, p): (&Part<T>, P),
    (releases, want): (bool, Says),
    turns: usize,
) -> Release<T> {
    let p = unit(p);
    let along = as_drawn(name, part, p, releases, want);
    if want != Says::Open {
        let mut rng = test_utils::fuzz::start(name);
        for _ in 0..test_utils::fuzz::scaled(turns) {
            let (how, part, pull) = turned_together(&mut rng, part, pulled(p));
            let name = format!("{name}, {how}");
            for said_so in asked_along(&name, &part, pull) {
                let wide = !T::turns_are_sharp() && said(&said_so) == Says::Open;
                assert!(wide || said(&said_so) == want, "{name}: {said_so:?}");
            }
        }
    }
    along
}

#[track_caller]
fn row<T: Lane>(name: &str, part: &Part<T>, p: P, releases: bool, want: Says) -> Release<T> {
    row_at(name, (part, p), (releases, want), T::TURNS)
}

const X: P = [1.0, 0.0, 0.0];
const Y: P = [0.0, 1.0, 0.0];
const Z: P = [0.0, 0.0, 1.0];

fn rect(x: (f64, f64), y: (f64, f64)) -> Outline {
    vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
}

/// A part of plane faces.
fn planes<T: Lane>() {
    let cube = prism::<T>(rect((-1.0, 1.0), (-1.0, 1.0)), vec![]);
    for p in [X, Y, Z] {
        row("a box", &cube, p, true, Says::Proven);
    }
    row("a box askew", &cube, [1.0, 2.0, 3.0], true, Says::Proven);

    let drafted = prism::<T>(
        vec![(-1.0, -1.0), (1.0, -1.0), (0.8, 1.0), (-0.8, 1.0)],
        vec![],
    );
    row("a drafted box", &drafted, Y, true, Says::Proven);
    let both_ways = vec![
        (-0.8, -1.0),
        (0.8, -1.0),
        (1.0, 0.0),
        (0.8, 1.0),
        (-0.8, 1.0),
        (-1.0, 0.0),
    ];
    row(
        "a box drafted both ways",
        &prism::<T>(both_ways, vec![]),
        Y,
        true,
        Says::Proven,
    );

    let pocket = vec![
        (-1.0, -1.0),
        (1.0, -1.0),
        (1.0, 1.0),
        (0.5, 1.0),
        (0.4, 0.0),
        (-0.4, 0.0),
        (-0.5, 1.0),
        (-1.0, 1.0),
    ];
    row(
        "an open pocket",
        &prism::<T>(pocket, vec![]),
        Y,
        true,
        Says::Proven,
    );
    let dovetail = vec![
        (-1.0, -1.0),
        (1.0, -1.0),
        (1.0, 1.0),
        (0.2, 1.0),
        (0.6, 0.0),
        (-0.6, 0.0),
        (-0.2, 1.0),
        (-1.0, 1.0),
    ];
    row(
        "a dovetail",
        &prism::<T>(dovetail, vec![]),
        Y,
        false,
        Says::Refuted,
    );
    let groove = vec![
        (-1.0, -1.0),
        (1.0, -1.0),
        (1.0, -0.4),
        (0.2, 0.1),
        (1.0, 0.4),
        (1.0, 1.0),
        (-1.0, 1.0),
    ];
    row(
        "a groove in the side",
        &prism::<T>(groove, vec![]),
        Y,
        false,
        Says::Refuted,
    );
    let slot = vec![
        (-1.0, -1.0),
        (1.0, -1.0),
        (1.0, -0.3),
        (0.0, -0.3),
        (0.0, 0.3),
        (1.0, 0.3),
        (1.0, 1.0),
        (-1.0, 1.0),
    ];
    let slot = prism::<T>(slot, vec![]);
    row("a level slot", &slot, Y, false, Says::Refuted);
    row("a level slot, along it", &slot, X, true, Says::Proven);
    let towers = vec![
        (-2.0, -1.0),
        (2.0, -1.0),
        (2.0, 1.5),
        (-0.6, 1.5),
        (-0.6, 1.0),
        (0.4, 1.0),
        (0.4, 0.0),
        (-1.0, 0.0),
        (-1.0, 0.7),
        (-2.0, 0.7),
    ];
    row(
        "two towers, one over the other",
        &prism::<T>(towers, vec![]),
        Y,
        false,
        Says::Refuted,
    );
}

/// Walls that lean by less than ε, by as much as the band, and many
/// together.
fn nearly_upright<T: Lane>() {
    let sheared = |by: f64| {
        prism::<T>(
            vec![(-1.0, -1.0), (1.0, -1.0), (1.0 + by, 1.0), (-1.0 + by, 1.0)],
            vec![],
        )
    };
    row(
        "a wall within ε",
        &sheared(0.3 * eps()),
        Y,
        true,
        Says::Proven,
    );
    row(
        "a wall in the band",
        &sheared(3.0 * eps()),
        Y,
        true,
        Says::Proven,
    );
    row("a wall past the band", &sheared(0.3), Y, true, Says::Proven);

    row(
        "a wall within ε, by over half",
        &sheared(0.7 * eps()),
        Y,
        true,
        Says::Proven,
    );

    // Ten slots from the top, each wall leaning 0.3ε the same way over the
    // one floor. The slivers they double add up to more than ε, though no
    // two are beside each other.
    let by = 0.3 * eps();
    let mut comb = vec![(-2.0, -1.0), (2.0, -1.0), (2.0, 1.0)];
    for k in 0..10 {
        let right = 1.8 - 0.38 * f64::from(k);
        comb.extend([
            (right + by, 1.0),
            (right, 0.0),
            (right - 0.15, 0.0),
            (right - 0.15 + by, 1.0),
        ]);
    }
    comb.push((-2.0, 1.0));
    row(
        "many walls within ε",
        &prism::<T>(comb, vec![]),
        Y,
        true,
        Says::Open,
    );

    let askew = |by: f64| [by * eps(), 0.0, 1.0];
    // A shelf that starts so far in over the block below it, along a line and
    // round an axis far off: either way what is `d` wide is `(2/π)·d` of what
    // may pass. The ring is parted by its sides, by no more than ε.
    let shelf = |over: f64| {
        let over = over * eps();
        let left = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (-0.3, -1.0)];
        let mut outline = left.to_vec();
        outline.extend([(0.0, 0.0), (-over, 0.5), (1.0, 0.5)]);
        prism::<T>(outline, vec![])
    };
    let collar = |over: f64| {
        let inner = 0.5 - over * eps();
        beside(
            lathed::<T>(vec![(0.0, -1.0), (0.5, -1.0), (0.5, 0.0), (0.0, 0.0)]),
            lathed::<T>(vec![(inner, 0.5), (1.0, 0.5), (1.0, 1.0), (inner, 1.0)]),
        )
    };
    for (over, says) in [(1.5, Says::Proven), (2.2, Says::Open)] {
        let name = format!("a shelf {over} of ε over its block");
        row(&name, &shelf(over), Y, true, says);
    }
    for (over, says) in [(0.45, Says::Proven), (0.9, Says::Proven), (1.2, Says::Open)] {
        let name = format!("a collar {over} of ε over its rod");
        row(&name, &collar(over), Y, true, says);
    }

    // Leaning by a part of ε, the one end of a square boss comes as much of
    // that over the step round it as it is long, and its walls count too. By
    // its sides only the one that it comes over is charged.
    let plate = [(-1.0, 1.0), (-1.0, 1.0), (1.0, 2.0)];
    let boss = [(-0.4, 0.5), (-0.3, 0.6), (0.4, 2.6)];
    let through = united::<T>(vec![plate, boss]);
    for (by, says) in [(0.49, Says::Proven), (1.2, Says::Proven), (1.5, Says::Open)] {
        // Its boxes leave less of ε than its sides are enclosed by there.
        if by == 1.2 && !T::turns_are_sharp() {
            never_refuted("a square boss off by 1.2 of ε", &through, askew(by));
            continue;
        }
        let name = format!("a square boss on both sides, off by {by} of ε");
        row(&name, &through, askew(by), true, says);
    }

    // A round hole's wall leans the same way inside the face that it opens,
    // so no direction and no middle parts the two, and each counts.
    let holes = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)];
    let holed = |many: usize| {
        let holes = holes[..many].iter().map(|&(x, y)| (x, y, 0.2));
        prism::<T>(rect((-1.0, 1.0), (-1.0, 1.0)), holes.collect())
    };
    let plate = holed(4);
    row(
        "holes within ε together",
        &plate,
        askew(0.04),
        true,
        Says::Proven,
    );
    let more = row(
        "holes past ε together",
        &plate,
        askew(0.15),
        true,
        Says::Open,
    );
    let together = |said: &Release<T>| {
        matches!(
            said,
            Release::NotDecided {
                against: Unproven::Together,
                with: Unproven::Together,
            }
        )
    };
    assert!(together(&more), "{more:?}");
    // Each wall counts twice as wide as it is, and once is too little: with
    // the block's own side the first two would be within ε. In the last no
    // way parts the one wall from the end that it opens in.
    for (many, by) in [(1, 0.3), (2, 0.15), (1, 0.9)] {
        let name = format!("{many} round, leaning by {by} of ε");
        let said = row(&name, &holed(many), askew(by), true, Says::Open);
        assert!(together(&said), "{name}: {said:?}");
    }
    // Shelves side by side, each over the block by less than ε, which are
    // past it together. No one of them is what keeps it from a proof.
    let ledge = |k: u32| {
        let z = 0.1 + 0.3 * f64::from(k);
        let x = (0.5 - 0.8 * eps(), 1.0);
        united::<T>(vec![[x, (0.5, 0.7), (z, z + 0.2)]])
    };
    let base = united::<T>(vec![[(-0.5, 0.5), (0.0, 0.3), (0.0, 1.0)]]);
    let ledges = (0..3).map(ledge).fold(base, beside);
    let said = row("shelves past ε together", &ledges, Y, true, Says::Open);
    assert!(together(&said), "{said:?}");
    // Walls of a square hole are strips, no wider than they lean.
    let square = |x: f64, y: f64| rect((x - 0.2, x + 0.2), (y - 0.2, y + 0.2));
    let loops = [rect((-1.0, 1.0), (-1.0, 1.0))]
        .into_iter()
        .chain(holes.map(|(x, y)| square(x, y)));
    let body = extruded(
        sketch_at(T::zero()),
        loops.map(|outline| polygon(&outline)).collect(),
        T::one(),
        tol(),
    );
    let plate = Part::<T>::new(body, ([0.0, 0.0, 0.5], 1.8), move |[x, y, z]| {
        let hole = |(a, b): (f64, f64)| (x - a).abs() < 0.2 && (y - b).abs() < 0.2;
        x.abs() < 1.0 && y.abs() < 1.0 && 0.0 < z && z < 1.0 && !holes.into_iter().any(hole)
    });
    row(
        "square holes within ε together",
        &plate,
        askew(0.2),
        true,
        Says::Proven,
    );
}

/// Round parts, and round holes.
fn round<T: Lane>() {
    let holed = prism::<T>(rect((-1.0, 1.0), (-1.0, 1.0)), vec![(0.1, 0.2, 0.4)]);
    row("a hole along the pull", &holed, Z, true, Says::Proven);
    row("a side hole", &holed, Y, false, Says::Refuted);
    row(
        "a side hole askew",
        &holed,
        [1.0, 2.0, 0.4],
        false,
        Says::Refuted,
    );

    row("a ball", &ball::<T>(), [1.0, 2.0, 3.0], true, Says::Proven);
    row(
        "a ball along its poles",
        &ball::<T>(),
        Y,
        true,
        Says::Proven,
    );

    let across = if T::rings_are_sharp() {
        Says::Refuted
    } else {
        Says::Open
    };
    // Turned, where a line meets it is enclosed no closer than ε at Interval.
    let ring = torus::<T>();
    if T::RINGS_TURN {
        row("a ring across", &ring, X, false, across);
    } else {
        as_drawn("a ring across", &ring, X, false, across);
    }

    let cone = lathed::<T>(vec![(0.0, -1.0), (1.0, -1.0), (0.0, 1.0)]);
    row("a cone", &cone, Y, true, Says::Proven);
    row(
        "a cone within its apex angle",
        &cone,
        [0.2, 1.0, 0.0],
        true,
        Says::Proven,
    );
    row(
        "a cone past its apex angle",
        &cone,
        [1.0, 1.0, 0.0],
        true,
        Says::Proven,
    );

    let mushroom = lathed::<T>(vec![
        (0.0, -1.0),
        (0.4, -1.0),
        (0.4, 0.3),
        (1.0, 0.3),
        (1.0, 0.8),
        (0.0, 0.8),
    ]);
    row("a mushroom", &mushroom, Y, true, Says::Proven);
    row("a mushroom across", &mushroom, X, true, Says::Proven);
    row(
        "a mushroom askew",
        &mushroom,
        [1.0, 1.0, 0.0],
        false,
        Says::Refuted,
    );

    let spool = lathed::<T>(vec![
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, -0.5),
        (0.5, 0.0),
        (1.0, 0.7),
        (1.0, 1.0),
        (0.0, 1.0),
    ]);
    row("a groove round a rod", &spool, Y, false, Says::Refuted);

    let both_ways = lathed::<T>(vec![
        (0.0, -1.0),
        (0.8, -1.0),
        (1.0, 0.0),
        (0.7, 1.0),
        (0.0, 1.0),
    ]);
    row("a rod drafted both ways", &both_ways, Y, true, Says::Proven);
    let shaft = lathed::<T>(vec![
        (0.0, -1.0),
        (0.3, -1.0),
        (0.3, -0.6),
        (0.6, -0.6),
        (0.6, 0.0),
        (1.0, 0.0),
        (1.0, 0.3),
        (0.5, 0.3),
        (0.5, 0.8),
        (0.2, 0.8),
        (0.2, 1.0),
        (0.0, 1.0),
    ]);
    row("a shaft with shoulders", &shaft, Y, true, Says::Proven);
    row(
        "a shaft with shoulders, across",
        &shaft,
        X,
        true,
        Says::Proven,
    );
    let pulley = lathed::<T>(vec![
        (0.0, -0.5),
        (1.0, -0.5),
        (1.0, -0.2),
        (0.4, -0.2),
        (0.4, 0.2),
        (1.0, 0.2),
        (1.0, 0.5),
        (0.0, 0.5),
    ]);
    row(
        "a square groove round a rod",
        &pulley,
        Y,
        false,
        Says::Refuted,
    );
}

/// **Tori about the pull**: rounded at both ends a part leans each way by
/// one, and proves nothing by a side that has none.
fn rings<T: Lane>() {
    let q = QUARTER;
    let knob = vec![
        (0.0, -1.0, 0.0),
        (0.7, -1.0, q),
        (1.0, -0.7, 0.0),
        (1.0, 0.8, q),
        (0.8, 1.0, 0.0),
        (0.0, 1.0, 0.0),
    ];
    let mut coned = knob.clone();
    coned[0].1 = -1.3;
    coned[5].1 = 1.2;
    let washer = vec![
        (0.5, -0.3, 0.0),
        (0.9, -0.3, q),
        (1.0, -0.2, 0.0),
        (1.0, 0.2, q),
        (0.9, 0.3, 0.0),
        (0.5, 0.3, q),
        (0.4, 0.2, 0.0),
        (0.4, -0.2, q),
    ];
    let handle = vec![
        (0.0, -1.0, 0.0),
        (0.5, -1.0, q),
        (0.6, -0.9, 0.0),
        (0.6, -0.8, q),
        (0.5, -0.7, 0.0),
        (0.4, -0.7, -q),
        (0.3, -0.6, 0.0),
        (0.3, 0.9, q),
        (0.2, 1.0, 0.0),
        (0.0, 1.0, 0.0),
    ];
    // A groove in each end, whose floor is half a tube.
    let grooved = vec![
        (0.0, -1.0, 0.0),
        (0.5, -1.0, 0.0),
        (0.5, -0.4, -1.0),
        (0.8, -0.4, 0.0),
        (0.8, -1.0, 0.0),
        (1.0, -1.0, 0.0),
        (1.0, 1.0, 0.0),
        (0.8, 1.0, 0.0),
        (0.8, 0.4, -1.0),
        (0.5, 0.4, 0.0),
        (0.5, 1.0, 0.0),
        (0.0, 1.0, 0.0),
    ];
    for (name, outline) in [
        ("a knob", &knob),
        ("a knob with coned ends", &coned),
        ("a washer", &washer),
        ("a handle", &handle),
        ("a groove in each end", &grooved),
    ] {
        for (turn, outline, by) in [
            ("", outline, None),
            (", upside down", &over(outline), None),
            (", a third of a turn", outline, Some(2.0)),
            (", a half turn", outline, Some(core::f64::consts::PI)),
        ] {
            let part = round_part::<T>(outline, by).expect("it turns");
            let turns = if turn.is_empty() { T::TURNS } else { 1 };
            row_at(
                &format!("{name}{turn}"),
                (&part, Y),
                (true, Says::Proven),
                turns,
            );
        }
    }

    // However far off its axis up to a tilt of 0.3, a ring is entered once.
    let one = torus::<T>();
    for by in [
        0.0,
        0.1 * eps(),
        eps(),
        10.0 * eps(),
        100.0 * eps(),
        0.01,
        0.29,
    ] {
        let name = format!("a ring, off its axis by {by}");
        row(&name, &one, [by, 1.0, 0.0], true, Says::Proven);
    }
    row(
        "a ring off its axis by 0.31",
        &one,
        [0.31, 1.0, 0.0],
        true,
        Says::Open,
    );
    // A knob's wall leans too, by as much as its height makes of the angle.
    let part = round_part::<T>(&knob, None).expect("it turns");
    for (by, says) in [
        (0.1, Says::Proven),
        (1.0, Says::Open),
        (10.0, Says::Open),
        (100.0, Says::Open),
    ] {
        let name = format!("a knob, off its axis by {by} of ε");
        row(&name, &part, [by * eps(), 1.0, 0.0], true, says);
    }

    // Neither end of one with no wall is over any of its tube.
    let bead = vec![
        (0.0, -0.3, 0.0),
        (0.7, -0.3, 1.0),
        (0.7, 0.3, 0.0),
        (0.0, 0.3, 0.0),
    ];
    let part = round_part::<T>(&bead, None).expect("it turns");
    for by in [0.0, 0.1, 1.0, 10.0, 100.0] {
        let name = format!("a disc with a round rim, off its axis by {by} of ε");
        row(&name, &part, [by * eps(), 1.0, 0.0], true, Says::Proven);
    }

    // A wall that swells past both its ends comes over a hole that is wider
    // than either: the edges of its shadow are where it turns over.
    let barrel = vec![
        (0.0, -0.3, 0.0),
        (0.7, -0.3, 0.8),
        (0.5, 0.3, 0.0),
        (0.0, 0.3, 0.0),
    ];
    let under = vec![
        (0.78, -1.2, 0.0),
        (1.3, -1.2, 0.0),
        (1.3, -0.9, 0.0),
        (0.78, -0.9, 0.0),
    ];
    let made = |outline| round_part::<T>(outline, None).expect("it turns");
    let part = beside(made(&barrel), made(&under));
    if T::rings_are_sharp() {
        as_drawn("a barrel over a hole", &part, Y, false, Says::Refuted);
    }

    tube_halves::<T>();
    let two = |major: f64| beside(ring::<T>(1.0, 0.3, 0.0), ring::<T>(major, 0.2, 0.8));
    // Turned, an interval's ring has no line that is certain to miss it.
    let refuted = |name: &str, part: &Part<T>| {
        if T::RINGS_TURN {
            row(name, part, Y, false, Says::Refuted);
        } else {
            as_drawn(name, part, Y, false, Says::Refuted);
        }
    };
    refuted("a ring well over another", &two(1.3));
    let (name, over) = ("a ring partly over another", two(1.4));
    if T::rings_are_sharp() {
        refuted(name, &over);
    } else {
        // Each way tries its own lines, and the one that one way refutes by
        // can be too wide for the other
        // (`work/newverbs/a-pull-is-refuted-one-way-and-undecided-the-other.md`).
        let both = asked_along(name, &over, pulled(Y)).map(|way| said(&way));
        assert!(
            both.contains(&Says::Refuted) && !both.contains(&Says::Proven),
            "{name}: {both:?}"
        );
    }
    row("a ring within another", &two(1.7), Y, true, Says::Proven);
}

/// A ramp that turns more than once, and bodies of two solids.
fn stacked<T: Lane>() {
    let quarters = [(0.0, 0.0), (-1.0, 0.0), (-1.0, -1.0), (0.0, -1.0)];
    let steps = (0..6).map(|k: u32| {
        let (x, y) = quarters[(k % 4) as usize];
        let z = 0.5 * f64::from(k);
        // Each reaches a little into the next, off every other's planes.
        let more = 0.01 * f64::from(k + 1);
        [
            (x - more, x + 1.0 + more),
            (y - more, y + 1.0 + more),
            (z, z + 0.8),
        ]
    });
    row(
        "a ramp of over one turn",
        &united::<T>(steps.collect()),
        Z,
        false,
        Says::Refuted,
    );

    let block = |y: f64, x: f64| prism::<T>(rect((x, x + 1.0), (y, y + 1.0)), vec![]);
    row(
        "a box over another",
        &beside(block(-1.0, 0.0), block(0.5, 0.25)),
        Y,
        false,
        Says::Refuted,
    );
    row(
        "a box beside another",
        &beside(block(-1.0, 0.0), block(-0.7, 1.5)),
        Y,
        true,
        Says::Proven,
    );

    row(
        "a wide box over a small one",
        &beside(
            block(-1.0, 0.0),
            prism::<T>(rect((-1.0, 2.0), (0.5, 1.0)), vec![]),
        ),
        Y,
        false,
        Says::Refuted,
    );
    // Over a corner alone, where the edges of the two shadows cross.
    let low = united::<T>(vec![[(-1.0, 1.0), (-1.0, 1.0), (-1.0, 0.0)]]);
    let high = united::<T>(vec![[(0.88, 2.0), (0.88, 2.0), (0.5, 1.0)]]);
    row(
        "a box over another's corner",
        &beside(low, high),
        Z,
        false,
        Says::Refuted,
    );
    // The rod's shadow ends where it turns over, and no edge is there.
    let rod = lathed::<T>(vec![(0.0, -3.0), (1.0, -3.0), (1.0, 3.0), (0.0, 3.0)]);
    let under = united::<T>(vec![[(-3.0, -2.0), (-1.0, 1.0), (0.4, 2.6)]]);
    row(
        "a rod over a part of a box",
        &beside(rod, under),
        X,
        false,
        Says::Refuted,
    );

    let plate = [(-1.0, 1.0), (-1.0, 1.0), (1.0, 2.0)];
    let boss = |z0: f64, z1: f64| [(-0.4, 0.5), (-0.3, 0.6), (z0, z1)];
    let stepped = united::<T>(vec![plate, boss(1.5, 2.6)]);
    row("a boss on one side", &stepped, Z, true, Says::Proven);
    let stepped = united::<T>(vec![plate, boss(0.4, 2.6)]);
    row(
        "a square boss on both sides",
        &stepped,
        Z,
        true,
        Says::Proven,
    );
    // Neither the boss nor the hole that it stands in is convex.
    let bar = |z0: f64, z1: f64| [(-0.4, -0.1), (-0.3, 0.6), (z0, z1)];
    let foot = |z0: f64, z1: f64| [(-0.2, 0.5), (-0.3, 0.1), (z0, z1)];
    let stepped = united::<T>(vec![plate, bar(0.4, 2.6), foot(0.4, 2.6)]);
    row(
        "a boss of an L on both sides",
        &stepped,
        Z,
        true,
        Says::Proven,
    );
    let bridge = united::<T>(vec![
        [(-1.0, 1.0), (-1.0, 1.0), (0.0, 0.5)],
        [(-0.9, -0.5), (-0.8, 0.8), (0.3, 2.2)],
        [(-0.8, 0.9), (-0.7, 0.7), (2.0, 2.5)],
    ]);
    row("a shelf on a post", &bridge, Z, false, Says::Refuted);

    // The groove of one is full of the other.
    let groove = vec![
        (-1.0, -1.0),
        (1.0, -1.0),
        (1.0, -0.4),
        (0.2, 0.1),
        (1.0, 0.4),
        (1.0, 1.0),
        (-1.0, 1.0),
    ];
    let filled = beside(
        prism::<T>(groove, vec![]),
        prism::<T>(rect((0.1, 1.2), (-0.7, 0.7)), vec![]),
    );
    row(
        "a groove filled by another solid",
        &filled,
        Y,
        true,
        Says::Open,
    );
}

/// **A groove filled but for slits**, `half` wide to either side of where a
/// line is sought: the lines that leave the groove's floor and enter its roof
/// are doubled in the slits alone.
fn slit<T: Lane>() {
    let groove: Outline = vec![
        (-1.0, -1.0),
        (1.0, -1.0),
        (1.0, -0.4),
        (0.2, 0.1),
        (1.0, 0.4),
        (1.0, 1.0),
        (-1.0, 1.0),
    ];
    let filled = |half: f64| {
        let mut all = prism::<T>(groove.clone(), vec![]);
        let mut from = -0.1;
        let slits = (0..8).map(|k| (2.0 * f64::from(k) + 1.0) / 16.0);
        for slit in slits.chain([1.2]) {
            let (body, holds) = block::<T>([(0.1, 1.2), (-0.7, 0.7), (from, slit - half)]);
            all = beside(
                all,
                Part {
                    body,
                    holds,
                    middle: [0.0; 3],
                    far: 0.0,
                },
            );
            from = slit + half;
        }
        all
    };
    for (half, refuted) in [
        (0.5 * eps(), false),
        (5.0 * eps(), false),
        (15.0 * eps(), true),
        (0.01, true),
    ] {
        let name = format!("a groove filled but for slits {half} to a side");
        let [said, back] = asked(&name, &filled(half), Y);
        for said in [said, back] {
            match said {
                Release::Refuted(found) => {
                    let reach = mid(found.reach);
                    assert!(refuted && reach <= half * (1.0 + 1e-6), "{name}: {found:?}");
                    assert!(reach > 0.9 * half, "{name}: {found:?}");
                }
                said => assert!(!refuted, "{name}: {said:?}"),
            }
        }
    }
}

/// **Fins in a groove, each with an edge on a line that is sought**: where a
/// line meets a face's own edge is not decided, and is not taken for a miss.
fn fins<T: Lane>() {
    let groove: Outline = vec![
        (-1.0, -1.0),
        (1.0, -1.0),
        (1.0, -0.4),
        (0.2, 0.1),
        (1.0, 0.4),
        (1.0, 1.0),
        (-1.0, 1.0),
    ];
    let cut = prism::<T>(groove, vec![]);
    let mut all: Shaped<T> = (cut.body, cut.holds);
    // A post outside the groove's mouth, held to the part below it.
    all = with::<T>(all, block::<T>([(0.9, 1.4), (-0.9, -0.7), (-0.1, 1.1)]));
    all = with::<T>(all, block::<T>([(1.2, 1.3), (-0.8, 0.2), (-0.05, 1.05)]));
    for k in 0..8 {
        let z = (2.0 * f64::from(k) + 1.0) / 16.0;
        let fin = [(0.205, 1.25), (0.0985, 0.101), (z, z + 0.03)];
        all = with::<T>(all, block::<T>(fin));
    }
    let part = Part::new(all.0.into_raw(), ([0.2, 0.0, 0.5], 2.0), move |p| all.1(p));
    // So little off the fins' sides that a line from beside one crosses its
    // two level faces a few ε in from their edges, where the band does not
    // say which side it is on.
    let along = [0.0, 1.0, 300.0 * eps()];
    row("a groove with fins", &part, along, false, Says::Refuted);
}

#[test]
fn fins_f64() {
    fins::<f64>();
}

/// **Two faces on one surface, on two sides of it**: a line enters by the one
/// and by the other, so that they share the surface proves nothing.
fn two_sides<T: Lane>() {
    let on = |outline: Vec<(f64, f64, f64)>| {
        let loop_ = bulge_loop(
            (outline.into_iter())
                .map(|(x, y, bulge)| (Point2::new(x, y).map(T::from_f64), T::from_f64(bulge)))
                .collect(),
        );
        finished("turned", turned(loop_).expect("it turns"), tol())
    };
    let nappes = [
        (0.0, 0.0),
        (1.0, -1.0),
        (1.0, -0.1),
        (0.2, -0.1),
        (0.2, 0.2),
        (1.0, 1.0),
        (0.0, 1.0),
    ];
    let body = on(nappes.iter().map(|&(x, y)| (x, y, 0.0)).collect());
    let body = on_one_surface::<T>(&body, geom::SurfaceKind::Cone);
    let holds = move |[x, y, z]: P| in_polygon(&nappes, x.hypot(z), y);
    let part = Part::new(body, ([0.0; 3], 1.5), holds);
    row("two nappes of one cone", &part, Y, false, Says::Refuted);

    // Material inside the ball under its middle, and outside it over that.
    let arc = |a: f64, b: f64| ((b - a) / 4.0).tan();
    let down = -core::f64::consts::FRAC_PI_2;
    let (foot, rim, up) = ((-0.6_f64).asin(), 0.6_f64.asin(), 0.96_f64.sqrt().asin());
    let body = on(vec![
        (0.0, -1.0, arc(down, foot)),
        (0.8, -0.6, 0.0),
        (0.8, -0.5, 0.0),
        (0.2, -0.5, 0.0),
        (0.2, 0.96_f64.sqrt(), arc(up, rim)),
        (0.8, 0.6, 0.0),
        (0.8, 1.5, 0.0),
        (0.0, 1.5, 0.0),
    ]);
    let body = on_one_surface::<T>(&body, geom::SurfaceKind::Sphere);
    let holds = |[x, y, z]: P| {
        let r = x.hypot(z);
        if y < -0.5 {
            r < 0.8 && r * r + y * y < 1.0
        } else {
            y < 1.5 && (r < 0.2 || r < 0.8 && y > 0.0 && r * r + y * y > 1.0)
        }
    };
    let part = Part::new(body, ([0.0, 0.2, 0.0], 1.6), holds);
    row("two sides of one ball", &part, Y, false, Says::Refuted);

    // A half rod under a block that the same rod grooved, joined at one end.
    let rod = || {
        let circle = profile::circle(Point2::new(T::zero(), T::zero()), T::one(), tol());
        let two = T::from_f64(2.0);
        let body = extruded(
            sketch_at(T::zero()),
            vec![circle.unwrap().into()],
            two,
            tol(),
        );
        let holds: Rc<dyn Fn(P) -> bool> =
            Rc::new(|[x, y, z]| x * x + y * y < 1.0 && 0.0 < z && z < 2.0);
        (finished("a rod", body, tol()), holds)
    };
    let half = less::<T>(rod(), block::<T>([(-3.0, 3.0), (-0.2, 3.0), (-1.0, 3.0)]));
    let top = less::<T>(block::<T>([(-0.8, 0.8), (0.1, 2.0), (0.0, 2.0)]), rod());
    let bridge = block::<T>([(-0.4, 0.4), (-0.5, 1.5), (1.3, 1.8)]);
    let (body, holds) = with::<T>(with::<T>(half, bridge), top);
    let body = on_one_surface::<T>(&body, geom::SurfaceKind::Cylinder);
    let part = Part::new(body, ([0.0, 0.5, 1.0], 2.0), move |p| holds(p));
    row("two sides of one rod", &part, Y, false, Says::Refuted);
}

/// **A torus that leans both ways by about ε**: about the pull it is parted
/// from what it carries, for twice what is over it, and off it nothing
/// bounds that.
fn torus_slivers<T: Lane>() {
    let tube = |[x, y, z]: P| y.abs() < 0.5 && x.hypot(z) < 1.0 + (0.25 - y * y).sqrt();
    let profile = |low: f64, high: f64| {
        let at = |a: f64| (1.0 + 0.5 * a.cos(), 0.5 * a.sin());
        let ((x0, y0), (x1, y1)) = (at(low), at(high));
        let bulge = ((high - low) / 4.0).tan();
        let corners = [
            (0.0, y0, 0.0),
            (x0, y0, bulge),
            (x1, y1, 0.0),
            (0.0, y1, 0.0),
        ];
        bulge_loop(
            corners
                .map(|(x, y, bulge)| (Point2::new(x, y).map(T::from_f64), T::from_f64(bulge)))
                .to_vec(),
        )
    };
    // It runs `0.5(1 − cos)` past the tube's widest, and leans along the
    // pull over what it stands on alone.
    for runs in [0.2, 0.6, 30.0] {
        let past = (4.0 * runs * eps()).sqrt();
        let body = turned(profile(-past, 1.0)).expect("it turns");
        let holds = move |p: P| tube(p) && p[1] > -0.5 * past.sin() && p[1] < 0.5 * 1.0_f64.sin();
        let part = Part::new(body, ([0.0, 0.2, 0.0], 1.8), holds);
        let name = format!("a rod with a round side, past it by {runs} of ε");
        row(&name, &part, Y, true, Says::Proven);
    }
    // Two rings on one axis, the shadow of one this far over the other's.
    for (over, says) in [(0.4, Says::Proven), (0.8, Says::Open)] {
        let major = 1.5 - over * eps();
        let part = beside(ring::<T>(1.0, 0.3, 0.0), ring::<T>(major, 0.2, 0.8));
        let name = format!("a ring over another by {over} of ε");
        row(&name, &part, Y, true, says);
    }
    // Clear of it by half as far as a tilt, or a step aside, brings the one
    // over the other. Two bodies that a line can enter twice, by less than
    // is refuted.
    let clear = 5.0 * eps();
    let high = ring::<T>(1.5 + clear, 0.2, 0.8);
    let part = beside(ring::<T>(1.0, 0.3, 0.0), high);
    let tilt = 2.0 * clear / 0.8;
    row("a ring clear of another", &part, Y, true, Says::Proven);
    let tilted = [tilt, 1.0, 0.0];
    row(
        "a ring tilted over another",
        &part,
        tilted,
        true,
        Says::Open,
    );
    let step = Vec3::new(2.0 * clear, 0.0, 0.0).map(T::from_f64);
    let aside = |part: Part<T>| {
        let by = topo::Isometry::Proper(geom_core::RigidMotion::translation(step).unwrap());
        let body = topo::FinishedBody::moved_by(&part.body, &by, tol());
        Part::new(
            body.expect("it moves").into_raw(),
            (part.middle, part.far),
            move |[x, y, z]| (part.holds)([x - 2.0 * clear, y, z]),
        )
    };
    let part = beside(
        ring::<T>(1.0, 0.3, 0.0),
        aside(ring::<T>(1.5 + clear, 0.2, 0.8)),
    );
    row("a ring stepped over another", &part, Y, true, Says::Open);

    // A sixth of a turn of a wheel, pulled so that its side and the one end
    // lean along the pull, and a sliver of the side by the other end leans
    // back with that end.
    let sixth = core::f64::consts::FRAC_PI_3;
    let wheel = Profile::new(SketchPlane::<T>::xy(), vec![profile(-0.6, 0.6)])
        .validate(tol())
        .unwrap();
    let axis = sweep::RevolveAxis {
        origin: Point2::new(T::zero(), T::zero()),
        dir: Vec2::new(T::zero(), T::one()),
    };
    let by = sweep::Revolution::Partial(T::from_f64(sixth));
    let made = sweep::revolve(&wheel, axis, by, tol()).unwrap();
    let holds = move |[x, y, z]: P| {
        let turned = (-z).atan2(x);
        tube([x, y, z]) && y.abs() < 0.5 * 0.6_f64.sin() && 0.0 < turned && turned < sixth
    };
    let part = Part::new(
        topo::FinishedBody::into_body(made.body),
        ([0.0; 3], 1.8),
        holds,
    );
    // Its lean's sine is within ε over its size, or it would be unsettled.
    let past = 0.01 * eps();
    let back = sixth - core::f64::consts::FRAC_PI_2 - past;
    let said = row(
        "a wheel's sixth, past the widest of its side",
        &part,
        [back.cos(), 0.0, -back.sin()],
        true,
        Says::Open,
    );
    assert!(
        matches!(
            said,
            Release::NotDecided {
                against: Unproven::Uncounted { .. },
                ..
            }
        ),
        "{said:?}"
    );
}

/// A boss and a pocket of this outline on both sides of a plate, asked at
/// this many turns; `None` where only a refutation would be wrong.
#[track_caller]
fn on_both_sides<T: Lane>(name: &str, outline: &Bulged, turns: Option<usize>) {
    let square = [(-1.0, 1.0), (-1.0, 1.0)];
    let plate = block::<T>([square[0], square[1], (0.3, 0.6)]);
    let boss = whole::<T>(with::<T>(plate, bar::<T>(outline, (-0.1, 1.1))));
    let cut = block::<T>([square[0], square[1], (0.0, 1.0)]);
    let cut = less::<T>(cut, bar::<T>(outline, (0.7, 1.5)));
    let cut = whole::<T>(less::<T>(cut, bar::<T>(outline, (-0.5, 0.3))));
    for (how, part) in [("on", boss), ("cut in", cut)] {
        let name = format!("{name} {how} both sides");
        match turns {
            Some(turns) => drop(row_at(&name, (&part, Z), (true, Says::Proven), turns)),
            None => never_refuted(&name, &part, Z),
        }
    }
}

fn sharp(corners: &[(f64, f64)]) -> Bulged {
    corners.iter().map(|&(x, y)| (x, y, 0.0)).collect()
}

/// Steps whose outline is not convex.
fn hollow_steps<T: Lane>() {
    let q = QUARTER;
    let l = sharp(&[
        (-0.6, -0.6),
        (0.6, -0.6),
        (0.6, 0.0),
        (0.0, 0.0),
        (0.0, 0.6),
        (-0.6, 0.6),
    ]);
    let r = 0.1;
    let round_l = vec![
        (-0.6 + r, -0.6, 0.0),
        (0.6 - r, -0.6, q),
        (0.6, -0.6 + r, 0.0),
        (0.6, -r, q),
        (0.6 - r, 0.0, 0.0),
        (r, 0.0, -q),
        (0.0, r, 0.0),
        (0.0, 0.6 - r, q),
        (-r, 0.6, 0.0),
        (-0.6 + r, 0.6, q),
        (-0.6, 0.6 - r, 0.0),
        (-0.6, -0.6 + r, q),
    ];
    // A bay of half a disc, and the middle of a side marked.
    let bay = vec![
        (-0.5, -0.5, 0.0),
        (0.0, -0.5, 0.0),
        (0.5, -0.5, 0.0),
        (0.5, 0.5, 0.0),
        (0.2, 0.5, -1.0),
        (-0.2, 0.5, 0.0),
        (-0.5, 0.5, 0.0),
    ];
    let mut comb = vec![(0.8, -0.5), (0.8, -0.2)];
    for k in (0..8).rev() {
        let x = 0.2 * f64::from(k) - 0.8;
        comb.extend([
            (x + 0.15, -0.2),
            (x + 0.15, 0.5),
            (x + 0.05, 0.5),
            (x + 0.05, -0.2),
        ]);
    }
    comb.extend([(-0.8, -0.2), (-0.8, -0.5)]);
    let arm = |r: f64| {
        (0..=14).map(move |k| {
            let t = 0.7 * f64::from(k);
            let r = r + 0.06 * t;
            (r * t.cos(), r * t.sin())
        })
    };
    let spiral: Vec<(f64, f64)> = arm(0.3).chain(arm(0.12).rev()).collect();
    for (name, outline, turns) in [
        ("an L", l.clone(), T::TURNS),
        ("a rounded L", round_l.clone(), T::TURNS),
        (
            "a T",
            sharp(&[
                (-0.6, 0.2),
                (-0.2, 0.2),
                (-0.2, -0.6),
                (0.2, -0.6),
                (0.2, 0.2),
                (0.6, 0.2),
                (0.6, 0.6),
                (-0.6, 0.6),
            ]),
            1,
        ),
        (
            "a U",
            sharp(&[
                (-0.6, -0.5),
                (0.6, -0.5),
                (0.6, 0.5),
                (0.2, 0.5),
                (0.2, -0.1),
                (-0.2, -0.1),
                (-0.2, 0.5),
                (-0.6, 0.5),
            ]),
            1,
        ),
        (
            "a cross",
            sharp(&[
                (-0.2, -0.6),
                (0.2, -0.6),
                (0.2, -0.2),
                (0.6, -0.2),
                (0.6, 0.2),
                (0.2, 0.2),
                (0.2, 0.6),
                (-0.2, 0.6),
                (-0.2, 0.2),
                (-0.6, 0.2),
                (-0.6, -0.2),
                (-0.2, -0.2),
            ]),
            1,
        ),
        ("a square with a bay", bay.clone(), 1),
        ("a comb", sharp(&comb), 1),
        ("a spiral", sharp(&spiral), 1),
    ] {
        // At the least ε intervals enclose the ends of those arcs by more than
        // a box may be wide by.
        let sure = name != "a rounded L" || T::turns_are_sharp();
        on_both_sides::<T>(name, &outline, sure.then_some(turns));
    }

    // A post over the hole of its shape, off it to one side: it goes over
    // two sides of the hole, by as much.
    let post = |outline: &Bulged| whole::<T>(bar::<T>(outline, (0.7, 1.0)));
    let hole = |outline: &Bulged| {
        let plate = block::<T>([(-1.0, 1.0), (-1.0, 1.0), (0.0, 0.3)]);
        whole::<T>(less::<T>(plate, bar::<T>(outline, (-0.5, 0.7))))
    };
    let holed = || hole(&l);
    for (by, says) in [
        (0.1, Says::Proven),
        (0.3, Says::Proven),
        (0.6, Says::Proven),
        (1.5, Says::Open),
    ] {
        let to: Bulged = l.iter().map(|&(x, y, b)| (x + by * eps(), y, b)).collect();
        let name = format!("an L over its hole, off it by {by} of ε");
        let part = beside(holed(), post(&to));
        // What it is off by leaves less of ε for the boxes.
        if by == 0.6 && !T::turns_are_sharp() {
            never_refuted(&name, &part, Z);
            continue;
        }
        as_drawn(&name, &part, Z, true, says);
    }
    // Round corners and bays are read as near as sharp ones.
    for (name, outline) in [("a rounded L", &round_l), ("a square with a bay", &bay)] {
        for (by, says) in [(0.01, Says::Proven), (0.3, Says::Proven), (1.5, Says::Open)] {
            let aside =
                |&(x, y, b): &(f64, f64, f64)| (x + 0.8 * by * eps(), y + 0.6 * by * eps(), b);
            let to: Bulged = outline.iter().map(aside).collect();
            let name = format!("{name} over its hole, off it by {by} of ε");
            let part = beside(hole(outline), post(&to));
            if outline.len() < 12 || T::turns_are_sharp() {
                as_drawn(&name, &part, Z, true, says);
            } else {
                never_refuted(&name, &part, Z);
            }
        }
    }
    // Turned half round, it stands on the plate.
    let half: Bulged = l.iter().map(|&(x, y, b)| (-x, -y, b)).collect();
    let part = beside(holed(), post(&half));
    row(
        "an L over its hole, half round",
        &part,
        Z,
        false,
        Says::Refuted,
    );
    let less: Bulged = l
        .iter()
        .map(|&(x, y, b)| (0.5 * x - 0.2, 0.5 * y - 0.2, b))
        .collect();
    let part = beside(holed(), post(&less));
    row(
        "a small L over the hole of another",
        &part,
        Z,
        true,
        Says::Proven,
    );
    // A thin post wholly under a round one, the middle of each of its sides on
    // the line between two quarter points of the circle.
    for (triangle, (x, y), r) in [
        (
            [
                (-0.203_187_598_283_214_3, -0.690_664_639_543_336_5),
                (0.007_352_671_317_910_772, -0.501_936_889_026_343_1),
                (-0.033_096_252_020_430_164, -0.518_691_381_656_473_5),
            ],
            (-0.490_983_262_900_134_5, -0.118_854_647_971_454_95),
            0.640_259_301_337_128_7,
        ),
        (
            [
                (-0.260_941_222_927_951_63, 0.435_821_391_050_808_86),
                (-0.592_008_849_605_751_7, 0.166_913_301_327_674),
                (-0.514_858_191_264_778_4, 0.198_870_150_358_518_07),
            ],
            (0.088_549_204_909_939, -0.346_613_669_688_570_44),
            0.861_311_041_524_150_3,
        ),
    ] {
        let low = whole::<T>(bar::<T>(&sharp(&triangle), (0.0, 0.3)));
        let mut part = beside(post(&vec![(x - r, y, 1.0), (x + r, y, 1.0)]), low);
        // The lines are counted about the middle of the triangle, which none of
        // those as far apart as elsewhere goes through.
        let middle = |of: fn(&(f64, f64)) -> f64| triangle.iter().map(of).sum::<f64>() / 3.0;
        part.middle = [middle(|at| at.0), middle(|at| at.1), 0.5];
        part.far = 0.7;
        let name = "a triangle under a round post";
        as_drawn(name, &part, Z, false, Says::Refuted);
    }
}

/// **Parts that release or not by which part of a tube leans, and by how near
/// a ring seen askew comes**: each has two shadows that overlap, and a
/// reading of the other half of the tube, or of one that is not askew,
/// parts them.
fn tube_halves<T: Lane>() {
    let half_turn = core::f64::consts::PI;
    // A rim whose tube starts below its widest and ends at its top, and a ring
    // over what the part below alone is under. Its axis goes with the pull and
    // against it.
    let low = 1.0_f64;
    let from = (1.0 + 0.5 * low.cos(), -0.5 * low.sin());
    let disc = vec![
        (0.0, from.1, 0.0),
        (from.0, from.1, ((half_turn / 2.0 + low) / 4.0).tan()),
        (1.0, 0.5, 0.0),
        (0.0, 0.5, 0.0),
    ];
    let collar = |(near, far): (f64, f64), (low, high): (f64, f64)| {
        vec![
            (near, low, 0.0),
            (far, low, 0.0),
            (far, high, 0.0),
            (near, high, 0.0),
        ]
    };
    // A post with a hollow fillet at its foot, and a ring over the fillet: the
    // material is outside that tube, and the half that leans is the lower.
    let post = vec![
        (0.0, -0.5, 0.0),
        (1.0, -0.5, 0.0),
        (1.0, 0.0, 0.0),
        (0.8, 0.0, -QUARTER),
        (0.5, 0.3, 0.0),
        (0.5, 0.8, 0.0),
        (0.0, 0.8, 0.0),
    ];
    for (name, below, above) in [
        ("a ring over a rim", disc, collar((1.05, 1.25), (1.0, 1.2))),
        ("a ring over a fillet", post, collar((0.6, 0.7), (1.0, 1.2))),
    ] {
        for (how, [below, above]) in [
            ("", [below.clone(), above.clone()]),
            (", upside down", [over(&below), over(&above)]),
        ] {
            let [below, above] =
                [below, above].map(|outline| round_part::<T>(&outline, None).expect("it turns"));
            let part = beside(below, above);
            let name = format!("{name}{how}");
            row_at(&name, (&part, Y), (false, Says::Refuted), 1);
            let (part, _) = part_turned(&part, X, half_turn);
            let name = format!("{name}, its axis turned over");
            row_at(&name, (&part, Y), (false, Says::Refuted), 1);
        }
    }

    // Leaning by 0.28 a ring of 3 by 0.1 comes to 2.78 from the line through
    // its middle, and not to 2.9 only.
    let lean = 0.28_f64.atan();
    let (thin, _) = part_turned(&ring::<T>(3.0, 0.1, 0.0), Z, lean);
    let disc = lathed::<T>(vec![(0.0, 1.5), (2.87, 1.5), (2.87, 1.6), (0.0, 1.6)]);
    let mut part = beside(thin, disc);
    part.far = 3.4;
    // Turned, intervals leave it undecided one way at some turns.
    let name = "a disc over a thin ring askew";
    if T::rings_are_sharp() {
        as_drawn(name, &part, Y, false, Says::Refuted);
    }
}

/// **A step round an outline that is convex and has arcs**, as a boss on
/// both sides of a plate and as a pocket in both sides of a block: the
/// outline parts the step from what is inside it all the way round.
fn round_steps<T: Lane>() {
    let steps = [
        ("a rounded square", rounded(0.4, 0.3, [0.1; 4])),
        (
            "one rounded by four radii",
            rounded(0.4, 0.3, [0.05, 0.2, 0.1, 0.25]),
        ),
        (
            "a D",
            vec![
                (-0.4, -0.3, 0.0),
                (0.1, -0.3, 1.0),
                (0.1, 0.3, 0.0),
                (-0.4, 0.3, 0.0),
            ],
        ),
        (
            "a stadium",
            vec![
                (-0.3, -0.2, 0.0),
                (0.3, -0.2, 1.0),
                (0.3, 0.2, 0.0),
                (-0.3, 0.2, 1.0),
            ],
        ),
        ("a lens", vec![(-0.4, 0.1, 0.3), (0.4, 0.1, 0.5)]),
        // Its longest side is behind the middle of each arc, and its ends
        // are far past either side of the arc's ways out.
        (
            "a trapezoid with rounded corners",
            round_corners(&[(-0.5, -0.2), (0.5, -0.2), (0.2, 0.2), (-0.2, 0.2)], 0.05),
        ),
        (
            "a triangle with one round side",
            vec![(-0.5, -0.3, 0.0), (0.5, -0.3, 0.2), (0.1, 0.4, 0.0)],
        ),
    ];
    for (name, outline) in &steps {
        on_both_sides::<T>(name, outline, Some(T::TURNS));
    }
    // Off to one side of each other by more than ε, the two bosses' step is
    // one part's overhang over the other.
    let plate = block::<T>([(-1.0, 1.0), (-1.0, 1.0), (0.3, 0.6)]);
    let up = with::<T>(plate, bar::<T>(&steps[0].1, (0.5, 1.1)));
    let ears = rounded(1.2, 0.3, [0.1; 4]);
    let hung = whole::<T>(with::<T>(up, bar::<T>(&ears, (0.9, 1.1))));
    row("a rounded shelf on a boss", &hung, Z, false, Says::Refuted);

    // A corner goes past an arc between two of the pieces' ends, and past it
    // at neither.
    let near = |shaped: Shaped<T>| Part::<T> {
        body: shaped.0,
        holds: shaped.1,
        middle: [1.75, 1.2, 0.45],
        far: 0.5,
    };
    let plate = block::<T>([(-2.5, 2.5), (-2.5, 2.5), (0.0, 0.3)]);
    let hole = less::<T>(plate, bar::<T>(&rounded(2.1, 2.1, [2.0; 4]), (-0.5, 0.7)));
    let turn = f64::to_radians(33.75);
    let corner = [turn.cos(), turn.sin()].map(|x| 0.1 + 2.03 * x);
    let post = block::<T>([(1.4, corner[0]), (0.9, corner[1]), (0.6, 0.9)]);
    row(
        "a square post over a rounded hole",
        &beside(near(hole), near(post)),
        Z,
        false,
        Says::Refuted,
    );

    // Seen askew a circle is narrower one way than it is round, and the ball
    // over it goes past it there.
    let waisted = lathed::<T>(vec![
        (0.0, -0.6),
        (0.9, -0.6),
        (0.3, 0.0),
        (0.9, 0.6),
        (0.0, 0.6),
    ]);
    let plate = block::<T>([(-1.0, 1.0), (-0.5, 0.5), (-1.0, 1.0)]);
    let plate = less::<T>(plate, (waisted.body, waisted.holds));
    let askew = [f64::sin(0.7), f64::cos(0.7), 0.0];
    let at = askew.map(|x| 1.3 * x);
    let centre = Vec3::new(at[0], at[1], at[2]).map(T::from_f64);
    let ball = Part::new(
        ball_poled_y(T::from_f64(0.298), centre, tol()),
        ([0.0; 3], 1.7),
        move |p| dot(plus(p, at, -1.0), plus(p, at, -1.0)) < 0.298 * 0.298,
    );
    let plate = Part {
        body: plate.0,
        holds: plate.1,
        middle: [0.0; 3],
        far: 1.7,
    };
    let over = beside(ball, plate);
    row(
        "a ball over a hole askew",
        &over,
        askew,
        false,
        Says::Refuted,
    );
}

/// **The same part and pull, turned together**: what is square to the pull
/// and what is along it are told apart by no more than rounding there.
fn turned_parts<T: Lane>() {
    // No edge of the ball's face is but the ones along the pull.
    let at = Vec3::new(0.45, -0.55, 0.22);
    let ball = Part::new(
        ball_poled_y(T::from_f64(0.61), at.map(T::from_f64), tol()),
        ([0.0; 3], 1.9),
        move |[x, y, z]| (x - at.x).powi(2) + (y - at.y).powi(2) + (z - at.z).powi(2) < 0.61 * 0.61,
    );
    let over = united::<T>(vec![[(-1.07, 0.4), (0.4, 0.9), (-0.67, 0.17)]]);
    row_at(
        "a box over a ball",
        (&beside(ball, over), Y),
        (false, Says::Refuted),
        T::TURNS * 20,
    );

    let cube = finished(
        "a cube",
        brick::<T>([(-0.5, 0.5), (-0.4, 0.4), (0.0, 0.6)]),
        tol(),
    );
    let edges: Vec<_> = cube.edges().map(|(edge, _)| edge).collect();
    let round = sweep::blend::fillet_edges(&cube, &edges, T::from_f64(0.1), tol());
    let holds = |[x, y, z]: P| {
        let off = |x: f64, half: f64| (x.abs() - (half - 0.1)).max(0.0);
        let [x, y, z] = [off(x, 0.5), off(y, 0.4), off(z - 0.3, 0.3)];
        x * x + y * y + z * z < 0.01
    };
    let body = round.expect("the cube is rounded").body.into_raw();
    let round = Part::new(body, ([0.0, 0.0, 0.3], 0.9), holds);
    row("a box rounded all over", &round, Z, true, Says::Proven);

    // An arch whose legs end upright, and a post through its crown. The
    // arch's sides lean one way only, but for rounding.
    let post: Bounds3 = [(-0.2, 0.25), (0.3, 1.5), (-0.3, 0.35)];
    let ring = extruded(
        sketch_at(-T::one()),
        vec![bulged(&[
            (1.0, 0.0, 1.0),
            (-1.0, 0.0, 0.0),
            (-0.8, 0.0, -1.0),
            (0.8, 0.0, 0.0),
        ])],
        T::from_f64(2.0),
        tol(),
    );
    let in_ring = |[x, y, z]: P| y > 0.0 && z.abs() < 1.0 && (0.8..1.0).contains(&x.hypot(y));
    let arch: Shaped<T> = (finished("an arch", ring, tol()), Rc::new(in_ring));
    let (body, holds) = with::<T>(arch, block::<T>(post));
    let part = Part::new(body.into_raw(), ([0.0, 0.7, 0.0], 1.7), move |p| holds(p));
    row(
        "an arch with a post through it",
        &part,
        Y,
        true,
        Says::Proven,
    );
}

/// **Where two outlines cross**: one with many sides, and one whose first
/// crossing is filled by another solid.
fn crossings<T: Lane>() {
    let sides = 120;
    let gear = |x: f64| -> Outline {
        (0..sides)
            .map(|k| {
                let turn = core::f64::consts::TAU * (f64::from(k) + 0.3) / f64::from(sides);
                (x + turn.cos(), turn.sin())
            })
            .collect()
    };
    let slab = |x: f64, (z0, z1): (f64, f64)| {
        let outline = gear(x);
        let body = extruded(
            sketch_at(T::from_f64(z0)),
            vec![polygon(&outline)],
            T::from_f64(z1 - z0),
            tol(),
        );
        Part::<T>::new(body, ([0.95, 0.0, 0.6], 0.8), move |[x, y, z]| {
            z0 < z && z < z1 && in_polygon(&outline, x, y)
        })
    };
    row(
        "a slab of many sides over another's edge",
        &beside(slab(0.0, (0.0, 0.4)), slab(1.9, (0.8, 1.2))),
        Z,
        false,
        Says::Refuted,
    );
    for (which, (x, y)) in [("one", (1.0, 0.9)), ("the other", (0.9, 1.0))] {
        let low = united::<T>(vec![[(-1.0, 1.0), (-1.0, 1.0), (-1.0, 0.0)]]);
        let high = united::<T>(vec![[(0.9, 2.0), (0.9, 2.0), (0.5, 1.0)]]);
        let (dx, dy) = if x > y { (0.02, 0.07) } else { (0.07, 0.02) };
        let post = united::<T>(vec![[(x - dy, x + dx), (y - dx, y + dy), (-0.3, 0.8)]]);
        let mut part = beside(beside(low, high), post);
        (part.middle, part.far) = ([0.95, 0.95, 0.2], 0.9);
        row(
            &format!("a box over another's corner, with {which} crossing filled"),
            &part,
            Z,
            false,
            Says::Refuted,
        );
    }
}

/// **Two plane faces side by side that no outline parts**: a plate sawn
/// through by a cut with two corners, whose halves' tops are on one plane.
fn sawn<T: Lane>() {
    let plate = block::<T>([(-1.0, 1.0), (-1.0, 1.0), (0.0, 0.5)]);
    let cut: Outline = vec![
        (-1.5, -0.5),
        (0.05, -0.5),
        (0.05, 0.5),
        (1.5, 0.5),
        (1.5, 0.55),
        (0.0, 0.55),
        (0.0, -0.45),
        (-1.5, -0.45),
    ];
    let body = extruded(
        sketch_at(-T::one()),
        vec![polygon(&cut)],
        T::from_f64(2.0),
        tol(),
    );
    let holds = move |[x, y, z]: P| z.abs() < 1.0 && in_polygon(&cut, x, y);
    let saw: Shaped<T> = (finished("a saw's cut", body, tol()), Rc::new(holds));
    let (body, holds) = less::<T>(plate, saw);
    let part = Part::new(body.into_raw(), ([0.0, 0.0, 0.25], 1.6), move |p| holds(p));
    row("a plate sawn in two", &part, Z, true, Says::Proven);
}

/// **The hollows of a ball**, whose two sides bend together as fast as they
/// lean: the stated reach is held to the lines about the witness.
fn dents<T: Lane>() {
    let at = Vec3::new(1.0, 0.1, 0.05);
    let ball = || {
        let body = ball_poled_y(T::from_f64(0.6), at.map(T::from_f64), tol());
        let holds: Rc<dyn Fn(P) -> bool> = Rc::new(move |[x, y, z]| {
            (x - at.x).powi(2) + (y - at.y).powi(2) + (z - at.z).powi(2) < 0.36
        });
        (finished("a ball", body, tol()), holds)
    };
    let (body, holds) = less::<T>(block::<T>([(-1.0, 1.0), (-1.0, 1.0), (-1.0, 1.0)]), ball());
    let part = Part::new(body.into_raw(), ([0.0; 3], 1.8), move |p| holds(p));
    row("a ball's dent in the side", &part, Y, false, Says::Refuted);
    row(
        "the dent, askew",
        &part,
        [0.3, 1.0, 0.2],
        false,
        Says::Refuted,
    );
    row("the dent, from the front", &part, X, true, Says::Proven);
}

#[test]
fn slits_between_solids_f64() {
    slit::<f64>();
}

#[test]
fn slits_between_solids_interval() {
    slit::<Interval>();
}

#[test]
fn two_sides_of_one_surface_f64() {
    two_sides::<f64>();
}

#[test]
fn torus_slivers_f64() {
    torus_slivers::<f64>();
}

#[test]
fn torus_slivers_interval() {
    torus_slivers::<Interval>();
}

#[test]
fn hollow_steps_on_both_sides_f64() {
    hollow_steps::<f64>();
}

#[test]
fn hollow_steps_on_both_sides_interval() {
    hollow_steps::<Interval>();
}

#[test]
fn steps_round_arcs_f64() {
    round_steps::<f64>();
}

#[test]
fn steps_round_arcs_interval() {
    round_steps::<Interval>();
}

#[test]
fn parts_turned_with_their_pull_f64() {
    turned_parts::<f64>();
}

#[test]
fn parts_turned_with_their_pull_interval() {
    turned_parts::<Interval>();
}

#[test]
fn where_outlines_cross_f64() {
    crossings::<f64>();
}

#[test]
fn where_outlines_cross_interval() {
    crossings::<Interval>();
}

#[test]
fn halves_of_a_sawn_plate_f64() {
    sawn::<f64>();
}

#[test]
fn halves_of_a_sawn_plate_interval() {
    sawn::<Interval>();
}

#[test]
fn dents_f64() {
    dents::<f64>();
}

#[test]
fn dents_interval() {
    dents::<Interval>();
}

#[test]
fn plane_faces_f64() {
    planes::<f64>();
}

#[test]
fn plane_faces_interval() {
    planes::<Interval>();
}

#[test]
fn nearly_upright_walls_f64() {
    nearly_upright::<f64>();
}

#[test]
fn nearly_upright_walls_interval() {
    nearly_upright::<Interval>();
}

#[test]
fn round_faces_f64() {
    round::<f64>();
}

#[test]
fn round_faces_interval() {
    round::<Interval>();
}

#[test]
fn rings_about_the_pull_f64() {
    rings::<f64>();
}

#[test]
fn rings_about_the_pull_interval() {
    rings::<Interval>();
}

#[test]
fn ramps_and_two_solids_f64() {
    stacked::<f64>();
}

#[test]
fn ramps_and_two_solids_interval() {
    stacked::<Interval>();
}

/// An outline of level and upright sides, which steps in and out on either
/// side: slots, towers and shoulders.
fn stepped(rng: &mut test_utils::fuzz::Rng) -> Outline {
    let steps = 2 + rng.below(4);
    let mut heights = vec![-1.0];
    for _ in 0..steps {
        heights.push(heights[heights.len() - 1] + rng.range(0.2, 0.4));
    }
    let mut side = |way: f64| -> Vec<(f64, f64)> {
        heights
            .windows(2)
            .flat_map(|y| {
                let x = way * rng.range(0.15, 1.0);
                [(x, y[0]), (x, y[1])]
            })
            .collect()
    };
    let right = side(1.0);
    let left = side(-1.0);
    right.into_iter().chain(left.into_iter().rev()).collect()
}

/// What the drawn parts were answered.
#[derive(Default)]
struct Tally {
    proofs: usize,
    witnesses: usize,
    missed: usize,
    open: usize,
}

impl Tally {
    /// Asks `part` along `p`, and holds a proof to the lines.
    fn ask(&mut self, name: &str, part: &Part<f64>, p: P) {
        let said = asked(name, part, p);
        let count = || most_stretches(&*part.holds, part.middle, p, part.far);
        match said[0] {
            Release::Proven => {
                self.proofs += 1;
                let counted = count();
                assert!(counted <= 1, "{name}: proven, with {counted} stretches");
            }
            Release::Refuted(_) => self.witnesses += 1,
            Release::NotDecided { .. } if count() > 1 => {
                self.missed += 1;
                println!("missed: {name}");
            }
            Release::NotDecided { .. } => self.open += 1,
        }
    }

    /// Few are missed, and as many were proven and refuted as `least` says.
    fn close(self, asks: usize, least: (usize, usize)) {
        let Self {
            proofs,
            witnesses,
            missed,
            open,
        } = self;
        println!("{missed} that do not release and {open} that do were not decided");
        println!("{proofs} proofs and {witnesses} witnesses of {asks}");
        assert!(
            missed <= witnesses / 20,
            "{missed} missed beside {witnesses}"
        );
        assert!(
            proofs > least.0 && witnesses > least.1,
            "{proofs} proofs and {witnesses} witnesses of {asks}"
        );
    }
}

/// Drawn outlines, drawn out and turned, pulled every way: no proof has a
/// doubled line, and every witness holds.
#[test]
fn drawn_parts_answer_as_their_lines_count() {
    let mut rng = test_utils::fuzz::start("a_body_releases_along_a_pull");
    let (mut tally, mut unbuilt) = (Tally::default(), 0);
    let draws = test_utils::fuzz::scaled(60);
    for draw in 0..draws {
        let corners = 3 + rng.below(5);
        let turned = draw % 2 == 1;
        // A star about its middle; a turned one is half of one, off its axis.
        let sweep = if turned { 1.0 } else { 2.0 } * core::f64::consts::PI;
        let outline: Outline = (0..corners)
            .map(|k| {
                let at = (f64::from(u32::try_from(k).unwrap()) + rng.range(0.1, 0.9))
                    / f64::from(u32::try_from(corners).unwrap())
                    * sweep;
                let r = rng.range(0.3, 1.0);
                (r * at.sin(), -r * at.cos())
            })
            .collect();
        let part = if turned {
            let mut half = outline;
            let ends = [half[corners - 1].1.max(0.2), half[0].1.min(-0.2)];
            half.extend(ends.map(|y| (0.0, y)));
            lathe::<f64>(half)
        } else {
            let outline = if draw % 4 == 0 {
                stepped(&mut rng)
            } else {
                outline
            };
            let drawn = Profile::new(SketchPlane::<f64>::xy(), vec![polygon(&outline)]);
            let sound = drawn.validate(tol()).is_ok();
            sound.then(|| prism::<f64>(outline, vec![]))
        };
        let Some(part) = part else {
            unbuilt += 1;
            continue;
        };
        for _ in 0..3 {
            let turn = rng.range(0.0, core::f64::consts::TAU);
            let p = match rng.below(3) {
                0 => Y,
                1 => [turn.cos(), turn.sin(), 0.0],
                _ => unit([turn.cos(), turn.sin(), rng.range(-0.5, 0.5)]),
            };
            let name = format!("draw {draw}, along {p:?}; {}", test_utils::fuzz::replay());
            tally.ask(&name, &part, p);
        }
    }
    assert!(unbuilt <= draws / 10, "{unbuilt} of {draws} were not built");
    tally.close(3 * draws, (draws / 30, draws / 10));
}

/// Drawn outlines with round sides, turned and pulled near their axis:
/// tori of every shape, that lines enter once or more.
#[test]
fn drawn_round_parts_answer_as_their_lines_count() {
    let mut rng = test_utils::fuzz::start("a_body_releases_along_a_pull_round");
    let (mut tally, mut hollow) = (Tally::default(), 0);
    let draws = test_utils::fuzz::scaled(60);
    // As many are built as are asked for, of up to four times as many drawn.
    let mut built = 0;
    for draw in 0..4 * draws {
        if built == draws {
            break;
        }
        // Out from the axis and back to it, or a ring clear of it.
        let holed = draw % 3 == 0;
        let corners = 3 + rng.below(3);
        let mut outline: Bulged = (0..corners)
            .map(|k| {
                let part = (f64::from(u32::try_from(k).unwrap()) + rng.range(0.2, 0.8))
                    / f64::from(u32::try_from(corners).unwrap());
                if holed {
                    let (at, r) = (part * core::f64::consts::TAU, rng.range(0.2, 0.45));
                    (0.6 + r * at.sin(), -r * at.cos(), rng.range(-0.5, 0.9))
                } else {
                    (rng.range(0.3, 1.0), 2.0 * part - 1.0, rng.range(-0.5, 0.9))
                }
            })
            .collect();
        if draw % 3 == 1 {
            // Out as far as the widest and in again, as a turned knob is.
            let mut wide: Vec<f64> = outline.iter().map(|at| at.0).collect();
            wide.sort_by(f64::total_cmp);
            let (up, down): (Vec<_>, Vec<_>) = (0..corners).partition(|k| k % 2 == 0);
            for (at, k) in outline
                .iter_mut()
                .zip(up.into_iter().chain(down.into_iter().rev()))
            {
                (at.0, at.2) = (wide[k], at.2.abs() * 0.4);
            }
        }
        // A side is straight where its tube would come to the axis.
        for k in 0..corners {
            let ((ax, ay, bulge), (bx, by, _)) = (outline[k], outline[(k + 1) % corners]);
            let half = 0.5 * (bx - ax).hypot(by - ay);
            let middle = 0.5 * (ax + bx) - (by - ay) * (1.0 - bulge * bulge) / (4.0 * bulge);
            let tube = half * (1.0 + bulge * bulge) / (2.0 * bulge.abs());
            if middle < 1.05 * tube {
                outline[k].2 = 0.0;
            }
        }
        if !holed {
            let ends = [outline[corners - 1].1, outline[0].1];
            outline[corners - 1].2 = 0.0;
            outline.extend(ends.map(|y| (0.0, y, 0.0)));
        }
        let Some(part) = round_part::<f64>(&outline, None) else {
            continue;
        };
        built += 1;
        hollow += usize::from(outline.iter().any(|at| at.2 < 0.0));
        for off in [0.0, 100.0 * eps(), 0.5] {
            let off = rng.range(0.0, 1.0) * off;
            let p = unit([off, 1.0, 0.0]);
            let name = format!(
                "round draw {draw}, along {p:?}; {}",
                test_utils::fuzz::replay()
            );
            tally.ask(&name, &part, p);
        }
    }
    assert_eq!(built, draws, "too few are built");
    // About a third have one, unless they are lost more often than others.
    assert!(6 * hollow > draws, "{hollow} of {draws} have a hollow side");
    tally.close(3 * draws, (draws / 6, draws / 6));
}
