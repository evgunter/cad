//! **`topo::releases_along`**: whether every line along a pull meets a
//! body's material in one stretch (`docs/DRAFT-DESIGN.md` DR6).
//!
//! Each body here comes with its material written down again by hand, as a
//! function of a point, which knows no face, edge or normal. Dense lines
//! along the pull are followed through that function and their stretches
//! counted. A proof is held to no line that has two, and a refutation to
//! the line that it names and to lines all round it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point2, Point3, Tol, UnitVec3, Vec2, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop, SketchPlane};
use sweep::test_support::{ball_poled_y, corners, extruded, finished, sketch_at};
use topo::{Body, Release, Undercut, Unproven, releases_along};

trait Lane: topo::props::CertifiedPolicy + geom_core::CertifiedBounds {
    /// Whether where a line meets a torus is enclosed to less than ε.
    fn rings_are_sharp() -> bool;
}
impl Lane for f64 {
    fn rings_are_sharp() -> bool {
        true
    }
}
impl Lane for Interval {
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
    holds: Box<dyn Fn(P) -> bool>,
    middle: P,
    far: f64,
}

impl<T: Lane> Part<T> {
    fn new(body: Body<T>, (middle, far): (P, f64), holds: impl Fn(P) -> bool + 'static) -> Self {
        Self {
            body: finished("the part", body, tol()),
            holds: Box::new(holds),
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
    Some(topo::LeafBody::into_body(made.body))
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
    let circle = profile::circle(
        Point2::new(T::from_f64(1.5), T::zero()),
        T::from_f64(0.5),
        tol(),
    );
    Part::new(
        turned(circle.unwrap().into()).expect("the circle turns"),
        ([0.0; 3], 2.1),
        |[x, y, z]| (x.hypot(z) - 1.5).powi(2) + y * y < 0.25,
    )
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
        [x, y, z] => UnitVec3::squared(Vec3::new(x, y, z).map(T::from_f64)),
    }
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
        // Followed out from the middle for the air, and out from either end
        // for the material, which can be as thin there as it likes: each
        // step is a hundredth of how far it has come.
        let middle = plus(plus(from, p, gap / 2.0), aside, reach * 0.99);
        let open = (-20..=20).any(|k| !(part.holds)(plus(middle, p, gap * f64::from(k) / 41.0)));
        let solid = |way: f64| {
            let end = plus(middle, p, way * gap / 2.0);
            (0..1800).any(|k| {
                let off = 2.0 * gap * 0.99_f64.powi(k);
                (part.holds)(plus(end, p, way * off))
                    || off < gap / 2.0 && (part.holds)(plus(end, p, -way * off))
            })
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
    let both = [1.0, -1.0].map(|way| {
        let p = p.map(|x| if x == 0.0 { 0.0 } else { x * way });
        let pull = if way > 0.0 {
            pulled(p)
        } else {
            -pulled::<T>(p.map(|x| -x))
        };
        let said = releases_along(&part.body, pull, band(), tol());
        if let Release::Refuted(found) = &said {
            holds_up(name, part, p, found);
        }
        said
    });
    let [along, back] = &both;
    assert_eq!(said(along), said(back), "{name}: {along:?}, back {back:?}");
    both
}

/// Asks `part` along `p` and against it, holds each answer to the lines,
/// and wants `want`. `releases` is what is true of the part.
#[track_caller]
fn row<T: Lane>(name: &str, part: &Part<T>, p: P, releases: bool, want: Says) -> Release<T> {
    let p = unit(p);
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

    // Four round holes, each wall leaning the same way inside the face that
    // it opens, so no direction and no middle parts them.
    let holes = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)];
    let plate = prism::<T>(
        rect((-1.0, 1.0), (-1.0, 1.0)),
        holes.map(|(x, y)| (x, y, 0.2)).to_vec(),
    );
    let askew = |by: f64| [by * eps(), 0.0, 1.0];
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
    assert!(
        matches!(
            more,
            Release::NotDecided {
                against: Unproven::Together | Unproven::Unsettled { .. },
                ..
            }
        ),
        "{more:?}"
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

    row("a ring", &torus::<T>(), Y, true, Says::Open);
    let across = if T::rings_are_sharp() {
        Says::Refuted
    } else {
        Says::Open
    };
    row("a ring across", &torus::<T>(), X, false, across);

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
        Says::Open,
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

/// Drawn outlines, drawn out and turned, pulled every way: no proof has a
/// doubled line, and every witness holds.
#[test]
fn drawn_parts_answer_as_their_lines_count() {
    let mut rng = test_utils::fuzz::start("a_body_releases_along_a_pull");
    let (mut proofs, mut witnesses, mut unbuilt) = (0, 0, 0);
    let (mut missed, mut open) = (0, 0);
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
            let said = asked(&name, &part, p);
            match said[0] {
                Release::Proven => {
                    proofs += 1;
                    let counted = most_stretches(&*part.holds, part.middle, p, part.far);
                    assert!(counted <= 1, "{name}: proven, with {counted} stretches");
                }
                Release::Refuted(_) => witnesses += 1,
                Release::NotDecided { .. } => {
                    let counted = most_stretches(&*part.holds, part.middle, p, part.far);
                    if counted > 1 {
                        missed += 1;
                        println!("missed: {name}");
                    } else {
                        open += 1;
                        println!("open: {turned} {p:?} {:?}", said[0]);
                    }
                }
            }
        }
    }
    assert!(unbuilt <= draws / 10, "{unbuilt} of {draws} were not built");
    println!("{missed} that do not release and {open} that do were not decided");
    assert!(
        missed <= witnesses / 20,
        "{missed} missed beside {witnesses}"
    );
    println!("{proofs} proofs and {witnesses} witnesses of {}", 3 * draws);
    assert!(
        proofs > draws / 10 && witnesses > draws / 10,
        "{proofs} proofs and {witnesses} witnesses of {}",
        3 * draws
    );
}
