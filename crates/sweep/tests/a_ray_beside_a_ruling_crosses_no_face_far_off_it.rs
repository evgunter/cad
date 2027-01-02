//! **A ray meets a wall or a cone far off the face that is on it, and that is
//! no crossing of the face.** It meets a wall there where it is all but along one
//! of its rulings, about the radius over the sine away, and a cone wherever the
//! ray starts that far off. The face's trim read such a place by a path back to
//! the face, whose rounding over the distance is past the band.
//!
//! The first three rows and `a_point_far_from_a_cone_is_outside_it` are red at
//! the least ε with the trim asked of every root, and the last two where a root on
//! the face is left out.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, TAU};
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use sweep::test_support::{brick, finished, prism, revolved_about_y_at};
use topo::{Body, SolidContainment};

/// A rod of radius `r` from `z = 0` to `height`.
fn rod(r: f64, height: f64, tol: Tol) -> Body<f64> {
    let round = [(r, 1.0), (-r, 1.0)];
    let round = round.map(|(x, bulge)| (Point2::new(x, 0.0), bulge));
    prism(round.to_vec(), height, tol)
}

fn moved(b: &Body<f64>, m: Affine3<f64>, tol: Tol) -> Body<f64> {
    topo::transform_rigid(b, &geom_core::test_support::rigid(&m, tol)).unwrap()
}

fn about_x(angle: f64) -> Affine3<f64> {
    Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), angle)
}

/// The profile spun whole about `z`, its points as (distance from the axis, `z`).
fn spun(profile: &[(f64, f64)], tol: Tol) -> Body<f64> {
    let points = profile.iter().map(|&(r, z)| (Point2::new(r, z), 0.0));
    let about_y = revolved_about_y_at(points.collect(), sweep::Revolution::Full, tol);
    moved(&about_y, about_x(FRAC_PI_2), tol)
}

/// `body` under a plane at 0.4 to its axis.
fn cut(body: Body<f64>, tol: Tol) -> Body<f64> {
    let tool = brick((-3.0, 3.0), (-3.0, 3.0), (-4.0, 0.5), tol);
    let tool = finished("the tool", moved(&tool, about_x(-0.4), tol), tol);
    let cut = topo::intersect(&finished("the body", body, tol), &tool, tol).expect("the cut");
    topo::FinishedBody::into_body(cut.body().expect("a body").body.clone())
}

/// A rod of radius 0.5 from `z = -1`, cut.
fn cut_rod(tol: Tol) -> Body<f64> {
    let profile = [(0.0, -1.0), (0.5, -1.0), (0.5, 2.0), (0.0, 2.0)];
    cut(spun(&profile, tol), tol)
}

/// A cone of radius `1 - 0.7z` from `z = 0`, cut.
fn cut_cone(tol: Tol) -> Body<f64> {
    let profile = [(0.0, 0.0), (1.0, 0.0), (0.3, 1.0), (0.0, 1.0)];
    cut(spun(&profile, tol), tol)
}

/// Off every axis.
fn turned() -> Affine3<f64> {
    let axis = Vec3::new(1.0, 2.0, 3.0).normalize();
    let m = Affine3::rotation_about_axis(Point3::origin(), axis, 0.7);
    Affine3::from_parts(m.linear, m.translation + Vec3::new(0.3, -0.45, 0.6))
}

/// The net count of the ray through `q` along `d` from far outside, and `None`
/// where it is set aside.
fn net(body: &Body<f64>, q: Point3<f64>, d: Vec3<f64>, band: Band) -> Option<i32> {
    let ray = geom::Ray::starting(q, geom::stated_direction(d), -50.0);
    let (face, _) = body.faces().next().unwrap();
    let hits = topo::test_support::ray_counts(body, face, &ray, band, (0, false)).ok()?;
    let sideless = hits.iter().any(|h| h.3);
    (!sideless).then(|| hits.iter().map(|h| h.2).sum())
}

/// **Two rays beside a turned rod's ruling count nothing from infinity to
/// infinity**, found by the second review of PR 11018. The first counted a
/// crossing 4.5e6 m away. The second meets the wall 6e9 m away, where a path of
/// its trim started a circle at a point off it, which a debug build panicked at.
#[test]
fn a_ray_beside_a_rods_ruling_counts_no_crossing_far_off_it() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let rod = moved(&cut_rod(tol), turned(), tol);
    let rays = [
        (
            Point3::new(0.03757473305873182, -0.748279966370707, 1.0449249081598295),
            Vec3::new(
                -0.3947396638123654,
                0.07139265802634061,
                -0.9160151124262277,
            ),
        ),
        (
            Point3::new(
                0.5233979016745746,
                -0.14466155825179958,
                0.06450997843046875,
            ),
            Vec3::new(0.3947397982093791, -0.07139249941315846, 0.9160150668723526),
        ),
    ];
    for (q, d) in rays {
        let got = net(&rod, q, d, band);
        assert!(got.is_none_or(|net| net == 0), "{q:?} along {d:?}: {got:?}");
    }
}

/// **No ray beside a ruling counts a side of infinity but outside**: rays at a
/// sine of 1e-11 to 1e-5 to rulings all round a cut rod and a cut cone, turned
/// and not, through the wall, inside of it and past it.
#[test]
fn rays_beside_rulings_come_from_outside() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let (mut read, mut wrong) = (0, Vec::new());
    for (name, body, slope) in [("rod", cut_rod(tol), 0.0), ("cone", cut_cone(tol), -0.7)] {
        let radius = if slope == 0.0 { 0.5 } else { 1.0 };
        for m in [Affine3::identity(), turned()] {
            let body = moved(&body, m, tol);
            for k in 0..4_000_u32 {
                // Every number of the pose off the others' steps.
                let part = |by: f64| (f64::from(k) * by).fract();
                let (sin, cos) = (TAU * part(0.618_033_988_75)).sin_cos();
                let along = Vec3::new(slope * cos, slope * sin, 1.0).normalize();
                let round = Vec3::new(-sin, cos, 0.0);
                let out = along.cross(round);
                let sine = 10f64.powf(-11.0 + 6.0 * part(0.754_877_666_25));
                let (lean, lean_out) = (TAU * part(0.569_840_290_99)).sin_cos();
                let way = if k % 2 == 0 { 1.0 } else { -1.0 };
                let d = (along + (round * lean + out * lean_out) * sine) * way;
                let z = 0.4 * part(0.324_717_957_24);
                let r = radius + slope * z;
                let off = [0.0, 5.0 * tol.eps(), -1e-4, 1e-4][(k / 2 % 4) as usize];
                let q = Point3::new(r * cos, r * sin, z) + out * off;
                let (q, d) = (m.transform_point(q), m.transform_vec(d));
                match net(&body, q, d, band) {
                    None => {}
                    Some(0) => read += 1,
                    Some(net) => wrong.push(format!("{name} {net} at {sine:.1e}: {q:?} {d:?}")),
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} of them: {}", wrong.len(), wrong[0]);
    // Most rays run along a cone's generator within the band and read nothing.
    assert!(read > 1_500, "{read} read");
}

/// **A point under a cone is outside it**, where one of its rulings runs all
/// but along the first ray that a point is read by, the `x` axis. That ray's
/// first crossing was the one far off the cone, which says inside.
#[test]
fn a_point_beside_a_cone_is_not_inside_by_a_crossing_far_off_it() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let cone = cut_cone(tol);
    let (mut out, mut inside) = (0, Vec::new());
    for k in 0..60_u32 {
        let part = |by: f64| (f64::from(k) * by).fract();
        let (sin, cos) = (TAU * part(0.618_033_988_75)).sin_cos();
        let way = if k % 2 == 0 { 1.0 } else { -1.0 };
        let ruling = Vec3::new(-0.7 * cos, -0.7 * sin, 1.0).normalize() * way;
        let sine = 10f64.powf(-11.0 + 6.0 * part(0.754_877_666_25));
        let (lean, lift) = (TAU * part(0.569_840_290_99)).sin_cos();
        let to = Vec3::new(1.0, lean * sine, lift * sine).normalize();
        let axis = ruling.cross(to);
        let angle = axis.norm().atan2(ruling.dot(to));
        let m = Affine3::rotation_about_axis(Point3::origin(), axis.normalize(), angle);
        let cone = moved(&cone, m, tol);
        for j in 1..=16_u32 {
            let part = |by: f64| (f64::from(j) * by).fract();
            let (sin, cos) = (TAU * part(0.618_033_988_75)).sin_cos();
            let (r, z) = (part(0.754_877_666_25), -0.02 - 0.3 * part(0.569_840_290_99));
            let q = m.transform_point(Point3::new(r * cos, r * sin, z));
            match topo::point_in_solid(&cone, q, band, tol) {
                Ok(SolidContainment::Out) => out += 1,
                Ok(_) => inside.push(format!("{q:?} at {sine:.1e}")),
                Err(_) => {}
            }
        }
    }
    assert!(inside.is_empty(), "{} of them: {}", inside.len(), inside[0]);
    assert!(out > 900, "{out} read outside");
}

/// **A point a million metres from a cone is outside it**, found by the review of PR 12309.
/// The first ray that it is read by meets the cone 833 km on, still far off
/// the face, and was told that it leaves the face there.
#[test]
fn a_point_far_from_a_cone_is_outside_it() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let profile = [(0.0, 0.0), (1.0, 0.0), (0.3, 1.0), (0.0, 1.0)];
    let profile = profile.map(|(r, y)| (Point2::new(r, y), 0.0)).to_vec();
    let cone = revolved_about_y_at(profile, sweep::Revolution::Full, tol);
    let turn = geom_core::Mat3 {
        c0: Vec3::new(0.30475378709462986, 0.8017891542700357, 0.5140615540442819),
        c1: Vec3::new(0.3055775473551959, 0.428890180472153, -0.8501032735185458),
        c2: Vec3::new(-0.902079537404471, 0.4161578609007709, -0.11430285651124637),
    };
    let cone = moved(&cone, Affine3::from_parts(turn, Vec3::zero()), tol);
    let q = Point3::new(-654549.758911348, -93659.4488605035, 1001061.5458154685);
    let got = topo::point_in_solid(&cone, q, band, tol);
    assert!(matches!(got, Ok(SolidContainment::Out)), "{got:?}");
}

/// `profile`, as (distance from the axis, height), spun whole about `y`.
fn about(profile: &[(f64, f64)], tol: Tol) -> Body<f64> {
    let profile = profile.iter().map(|&(r, y)| (Point2::new(r, y), 0.0));
    revolved_about_y_at(profile.collect(), sweep::Revolution::Full, tol)
}

/// A cone from its apex at the origin up `y` to `high`, of radius `slope·y`, with
/// grooves cut round it, each from one height to another and down to a radius:
/// its walls stand on one carrier.
struct Grooved {
    slope: f64,
    high: f64,
    grooves: Vec<(f64, f64, f64)>,
}

impl Grooved {
    fn body(&self, tol: Tol) -> Body<f64> {
        let top = self.slope * self.high;
        let whole = about(&[(0.0, 0.0), (top, self.high), (0.0, self.high)], tol);
        let body = self.grooves.iter().fold(whole, |body, &(lo, hi, to)| {
            let past = 2.0 * top;
            let ring = about(&[(to, lo), (past, lo), (past, hi), (to, hi)], tol);
            let cut = topo::subtract(
                &finished("the cone", body, tol),
                &finished("the ring", ring, tol),
                tol,
            )
            .expect("the groove");
            topo::FinishedBody::into_body(cut.body().expect("a body").body.clone())
        });
        let walls: Vec<_> = (body.faces())
            .filter(|(_, f)| matches!(body.get_surface(f.surface), Ok(geom::Surface::Cone(_))))
            .map(|(_, f)| f.surface)
            .collect();
        assert_eq!(walls.len(), self.grooves.len() + 1, "{walls:?}");
        assert!(walls.iter().all(|&w| w == walls[0]), "one cone: {walls:?}");
        body
    }

    /// Whether `p` is inside, and how far it stands from the nearest of the
    /// lines that bound the section, each taken without its ends, or nearer.
    fn holds(&self, p: Point3<f64>) -> (bool, f64) {
        let (r, y) = (p.x.hypot(p.z), p.y);
        let wall = (self.slope * y - r) / self.slope.hypot(1.0);
        let mut inside = wall > 0.0 && y < self.high;
        let mut off = wall.abs().min((self.high - y).abs());
        for &(lo, hi, to) in &self.grooves {
            inside &= !(lo < y && y < hi && r > to);
            off = [y - lo, y - hi, r - to]
                .iter()
                .fold(off, |off, d| off.min(d.abs()));
        }
        (inside, off)
    }
}

/// What `body` reads at `q` by a schedule whose first ray runs along `d`.
fn read_along(
    body: &Body<f64>,
    (q, d): (Point3<f64>, Vec3<f64>),
    tol: Tol,
) -> Result<SolidContainment, topo::PointInSolidError> {
    let axis = d.cross(Vec3::unit_x());
    let m = Affine3::rotation_about_axis(
        Point3::origin(),
        axis.normalize(),
        axis.norm().atan2(d.dot(Vec3::unit_x())),
    );
    let band = Band::linear(tol).unwrap();
    topo::point_in_solid(&moved(body, m, tol), m.transform_point(q), band, tol)
}

/// **Two faces of one cone pair their crossings by which way the ray makes them**,
/// where the run of the lower face meets the double cone once and the upper
/// face's twice. A groove parts the two. The ray comes in through the upper face,
/// crosses the groove and passes the lower face's rim. Red where the lower
/// face's one root, a way out, is paired with the upper's first, its way in:
/// the rim then stands for both, and a point outside reads inside.
#[test]
fn a_ray_by_the_rim_under_a_cones_groove_came_in_above_it() {
    let tol = Tol::witness();
    let low = 0.1;
    let cone = Grooved {
        slope: 0.5,
        high: 1.5,
        grooves: vec![(low, 2.0 * low, 0.03)],
    };
    let body = cone.body(tol);
    for k in 0..8_u32 {
        let (sin, cos) = (TAU * f64::from(k) / 8.0).sin_cos();
        for lean in [0.58, 0.6, 0.65] {
            // Through the rim, up across the cone, and out of it again at
            // `top`, a little past which the ray starts.
            let top = low * (0.5 + lean) / (lean - 0.5);
            let at = |y: f64| {
                let out = lean * (y - low) - 0.5 * low;
                Point3::new(out * cos, y, out * sin)
            };
            let q = at(top + 0.05);
            assert!(!cone.holds(q).0);
            let got = read_along(&body, (q, (at(low) - q).normalize()), tol);
            assert!(
                matches!(got, Ok(SolidContainment::Out)),
                "{k} {lean}: {got:?}"
            );
        }
    }
}

/// **A point reads as the section holds it, by rays at the rims of a cone's
/// grooves**: cones from a needle to a flat one, with a groove or two, and rays
/// through the rims and the apex and from nothing to a hundredth beside them,
/// every way, along a ruling or nearly, and through the axis. Each answer is held
/// to the section the body is cut to.
#[test]
fn points_by_rays_at_the_rims_of_a_grooved_cone_read_as_its_section_holds_them() {
    let tol = Tol::witness();
    let mut r = test_utils::fuzz::start("rays at a grooved cone's rims");
    let (mut inside, mut outside, mut beside, mut refused) = (0, 0, 0, 0);
    let bodies = test_utils::fuzz::scaled(24);
    for n in 0..bodies {
        let slope = r.log_uniform(0.1, 4.0);
        let high = r.range(0.8, 2.0);
        let count = 1 + n % 2;
        let step = high / f64::from(u32::try_from(count).unwrap());
        let grooves: Vec<_> = (0..count)
            .map(|k| {
                let from = f64::from(u32::try_from(k).unwrap()) * step;
                let lo = from + step * r.range(0.08, 0.4);
                let hi = lo + step * r.range(0.05, 0.4);
                (lo, hi, slope * lo * r.range(0.2, 0.9))
            })
            .collect();
        let cone = Grooved {
            slope,
            high,
            grooves,
        };
        let body = cone.body(tol);
        let heights: Vec<f64> = (cone.grooves.iter().flat_map(|g| [g.0, g.1]))
            .chain([high, 0.0])
            .collect();
        for _ in 0..150 {
            let y = heights[r.below(heights.len())];
            let (sin, cos) = r.range(0.0, TAU).sin_cos();
            let out = Vec3::new(cos, 0.0, sin);
            let ruling = (out * slope + Vec3::unit_y()).normalize();
            let hair = match r.below(3) {
                0 => 0.0,
                1 => r.range(-20.0, 20.0) * tol.eps(),
                _ => r.range(-1e-2, 1e-2),
            };
            let aim = Point3::origin() + out * (slope * y + hair) + Vec3::unit_y() * y;
            let free = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
            let turn = r.log_uniform(1e-7, 0.3);
            let way = [0, 1, 2, 2, 2, 3, 4][r.below(7)];
            let above = y + (high - y) * r.range(0.05, 1.0);
            let across = Point3::origin() - out * (slope * above) + Vec3::unit_y() * above;
            let d = match way {
                0 => ruling,
                1 => ruling + free * turn,
                // Across the axis to the cone above, which the face under the
                // rim may not reach.
                2 => aim - across,
                3 => Vec3::unit_y() * r.range(-1.0, 1.0) - out,
                _ => free,
            };
            let (d, back) = match way {
                // From past where it comes in, or from between.
                2 => (
                    d.normalize(),
                    d.norm() * r.range(0.3, 1.0) + r.range(0.0, 0.7),
                ),
                _ if r.below(2) == 0 => (d.normalize(), r.log_uniform(1e-2, 4.0)),
                _ => (-d.normalize(), r.log_uniform(1e-2, 4.0)),
            };
            let q = aim - d * back;
            let (holds, off) = cone.holds(q);
            if off < 1e-4 {
                beside += 1;
                continue;
            }
            let label = format!(
                "slope {slope} {:?} to {high}: {q:?} along {d:?}",
                cone.grooves
            );
            match read_along(&body, (q, d), tol) {
                Ok(got) => {
                    let want = if holds {
                        SolidContainment::In
                    } else {
                        SolidContainment::Out
                    };
                    assert_eq!(got, want, "{label}");
                    *(if holds { &mut inside } else { &mut outside }) += 1;
                }
                // The ray passes the rim in the band's gap.
                Err(topo::PointInSolidError::Escalated { .. }) => refused += 1,
                Err(e) => panic!("{label}: {e:?}"),
            }
        }
    }
    println!("{inside} in, {outside} out, {beside} too near to ask, {refused} refused");
    assert!(
        inside > 10 * bodies && outside > 40 * bodies && refused < 10 * bodies,
        "{inside} in, {outside} out, {beside} too near to ask, {refused} refused"
    );
}

/// **A ray from far off crosses a thin disc through both sides of its rim.** In
/// the disc's middle plane its far side is the farthest point of what holds the wall, to
/// the last place of a number of the ray's length, so a wall's root is not left
/// out for standing at the edge of that.
#[test]
fn a_ray_from_far_off_leaves_a_thin_disc_that_it_enters() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    // Thick by many ε, and thin beside its radius.
    let thick = (1e4 * tol.eps()).max(1e-5);
    let disc = rod(1.0, thick, tol);
    for k in 0..100_u32 {
        let (sin, cos) = (TAU * (f64::from(k) * 0.618_033_988_75).fract()).sin_cos();
        let d = Vec3::new(cos, sin, 0.0);
        let q = Point3::new(0.0, 0.0, 0.5 * thick) - d * 1e6;
        let ray = geom::Ray::new(q, geom::stated_direction(d));
        let (face, _) = disc.faces().next().unwrap();
        let hits = topo::test_support::ray_counts(&disc, face, &ray, band, (0, false)).unwrap();
        // A ray through a seam meets it as an edge, once for both walls.
        let net: i32 = hits.iter().map(|h| h.2).sum();
        assert!(hits.len() >= 2 && net == 0, "ray {k}: {hits:?}");
    }
}

/// **A point inside a rod is inside it**, though the first ray that it is read by
/// leaves through the wall at the corner that is farthest from the wall's middle.
#[test]
fn a_point_inside_a_rod_is_inside_by_the_walls_far_corner() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let short = 100.0 * tol.eps();
    for (r, height) in [(0.5, 1.0), (0.5, 0.01), (0.01, 1.0), (3.0, 0.2)] {
        let rod = rod(r, height, tol);
        for z in [short, 0.5 * height, height - short] {
            for x in [-0.9, -0.3, 0.6] {
                let q = Point3::new(x * r, 0.01 * r, z);
                let got = topo::point_in_solid(&rod, q, band, tol);
                assert!(matches!(got, Ok(SolidContainment::In)), "{q:?}: {got:?}");
            }
        }
    }
}
