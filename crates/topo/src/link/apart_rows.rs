//! **A gathered cone's reading by apexes**: what each decision charges
//! where the cone's corners stand off its point, against the truth of
//! rays that each leave their own point.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{
    Against, ArcEnd, ArcReach, Cone, ConeReading, Dir, Fan, LinkRead, Material, Picture, Reading,
    Sector, Sign, Unread,
};
use geom_brep::LeverBounds;
use geom_core::test_support::RawEnds as _;
use geom_core::test_support::fixture_lever;
use geom_core::{Band, Decide, Interval, Point3, Real, UnitVec3, Vec3};
use test_utils::fuzz;

const ZERO: f64 = 1e-9;

/// `K = 1.4`: a gap narrower than any tie the rows stand a corner off by.
fn band() -> Band {
    Band::new(ZERO, 1.4 * ZERO).unwrap()
}

fn v(x: f64, y: f64, z: f64) -> Vec3<f64> {
    Vec3::new(x, y, z)
}

/// A random unit vector.
fn unit(rng: &mut fuzz::Rng) -> Vec3<f64> {
    loop {
        let u = v(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        );
        if u.norm() > 0.1 && u.norm() < 1.0 {
            return u.normalize();
        }
    }
}

/// `v` turned by `t` about the unit `axis`.
fn turned(v: Vec3<f64>, axis: Vec3<f64>, t: f64) -> Vec3<f64> {
    v * t.cos() + axis.cross(v) * t.sin() + axis * (axis.dot(v) * (1.0 - t.cos()))
}

/// `v` at the scalar a row reads at.
fn lift<T: Decide>(v: Vec3<f64>) -> Vec3<T> {
    let [x, y, z] = v.to_array();
    Vec3::new(T::from_f64(x), T::from_f64(y), T::from_f64(z))
}

/// The convex corner at `apex` between the three directions `e`, a
/// right-handed frame: face `k` spans the two others, outward `−e[k]`.
fn corner<T: Decide>(apex: Point3<f64>, e: [Vec3<f64>; 3], l: [f64; 3]) -> Vec<Fan<T>> {
    (0..3)
        .map(|k| {
            let (i, j) = ((k + 1) % 3, (k + 2) % 3);
            Fan {
                outward: lift(-e[k]),
                apex: Point3::origin() + lift(apex - Point3::origin()),
                rays: vec![Dir::row(lift(e[j] * l[j])), Dir::row(lift(e[i] * l[i]))],
            }
        })
        .collect()
}

fn octant<T: Decide>(apex: Point3<f64>) -> Vec<Fan<T>> {
    corner(
        apex,
        [v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)],
        [1.0; 3],
    )
}

fn gathered<T: Decide>(p: Point3<T>, fans: Vec<Fan<T>>) -> Cone<T, Dir<T>> {
    Cone::gathered(p, fans, Vec::new()).expect("a cone")
}

/// The cone of `fans` at `p`, every ray leaving `p`.
fn at_the_point_of<T: Decide>(p: Point3<T>, fans: Vec<Fan<T>>) -> Cone<T, Dir<T>> {
    let sectors = fans.into_iter().map(|f| Sector {
        outward: f.outward,
        apex: f.apex,
        wedges: f.rays.windows(2).map(|w| (w[0], w[1])).collect(),
        closed: false,
    });
    Cone::of(p, sectors.collect()).expect("a cone")
}

/// **A cone whose corners stand at its point is read over nothing, bit
/// for bit**: random corners about random points, probes a few bands off
/// their faces and edges, the gathered cone read by apexes against the
/// same sectors, their rays leaving the cone's point, over a slack of
/// zero. Every answer is the same, and every refusal the same to the bits
/// of the margin it carries. Red where a corner at the cone's point is
/// charged anything, or has an extent moved by it.
#[test]
fn a_cone_whose_apexes_coincide_reads_bit_for_bit_as_over_no_tie() {
    let mut rng = fuzz::start("link_apart_coincident");
    let (mut read, mut refused) = (0, 0);
    for _ in 0..fuzz::scaled(2_000) {
        let p = Point3::origin() + unit(&mut rng) * rng.log_uniform(1e-3, 1e3);
        let e0 = unit(&mut rng);
        let e1 = e0.cross(unit(&mut rng)).normalize();
        let e = [e0, e1, e0.cross(e1)];
        let l = [0; 3].map(|_| rng.log_uniform(1e-6, 10.0));
        let cone = gathered(p, corner(p, e, l));
        let at_point = at_the_point_of(p, corner(p, e, l));
        let r = rng.log_uniform(1e-6, 10.0);
        let k = rng.below(3);
        let mut hair = || rng.range(-4.0, 4.0) * ZERO / r;
        let (y, t) = (hair(), hair());
        let q = Dir::row((e[k] + e[(k + 1) % 3] * y + e[(k + 2) % 3] * t).normalize() * r);
        let by_apexes = cone.reads_given(q, &[], ConeReading::ByApexes(band()));
        let over_none = at_point.reads_given(q, &[], Reading::tied(band(), 0.0).into());
        match by_apexes {
            Ok(_) => read += 1,
            Err(_) => refused += 1,
        }
        assert_eq!(
            format!("{by_apexes:?}"),
            format!("{over_none:?}"),
            "{}",
            fuzz::replay()
        );
    }
    assert!(
        read > 100 && refused > 100,
        "both answers and refusals are compared: {read} read, {refused} refused"
    );
}

/// **A reading across two points has the right sign where both run**: a
/// ray leaving one point against a probe leaving another a tie away, the
/// probe within a few ties of the ray's line, at reaches from half a tie
/// up. The truth is the probe's real point at the end of the stretch both
/// run, off the plane through the ray's line. Charged the distance between
/// the two points, no decided turn has the wrong side; charged half of it,
/// many do, so the distance itself is what is owed. Red where
/// [`Dir::apart`] or the charge falls short of it.
#[test]
fn a_turn_across_two_points_is_right_at_the_end_of_the_common_run() {
    let mut rng = fuzz::start("link_apart_pair_sweep");
    let band = Band::new(1e-3 * ZERO, 1.4e-3 * ZERO).unwrap();
    let (mut decided, mut wrong, mut half_wrong) = (0, 0, 0);
    for _ in 0..fuzz::scaled(20_000) {
        let g = ZERO;
        let r = unit(&mut rng);
        let m = r.cross(unit(&mut rng)).normalize();
        let across = m.cross(r);
        let (reach_r, reach_x) = (g * rng.log_uniform(0.5, 1e3), g * rng.log_uniform(0.5, 1e3));
        let common = reach_r.min(reach_x);
        // The probe off the ray's line by up to four ties where both end.
        let sin = (rng.range(-4.0, 4.0) * g / common).clamp(-1.0, 1.0);
        let along = turned(r, across, rng.range(0.0, core::f64::consts::TAU));
        let x = along * (1.0 - sin * sin).sqrt() + across * sin;
        // The probe's point off the ray's, and the end of the stretch both
        // run: no further along the probe than its reach, and no further
        // from the ray's point than the ray's.
        let from = unit(&mut rng) * g;
        let b = from.dot(x);
        let within = b * b - (g * g - reach_r * reach_r);
        if within < 0.0 {
            continue;
        }
        let end = reach_x.min(-b + within.sqrt());
        if end <= 0.0 {
            continue;
        }
        let truth = across.dot(from + x * end);
        let ray = Dir::row(r * reach_r);
        let probe = Dir::row(x * reach_x).leaving(1, from);
        let wrong_side = |s: Sign| match s {
            Sign::Zero => false,
            Sign::Positive => truth <= 0.0,
            Sign::Negative => truth >= 0.0,
        };
        let p = Point3::origin();
        if let Ok(got) = Picture::turn(ray, p, m, probe, ConeReading::ByApexes(band)) {
            decided += usize::from(got != Sign::Zero);
            wrong += usize::from(wrong_side(got));
        }
        if let Ok(got) = ray.turn(
            (LinkRead::Wedge, LinkRead::WedgeStraddle),
            m,
            probe,
            Reading::apart(band, 0.5 * g),
        ) {
            half_wrong += usize::from(wrong_side(got));
        }
    }
    println!("{decided} decided, {wrong} wrong; at half the distance {half_wrong} wrong");
    assert_eq!(wrong, 0, "of {decided} decided; {}", fuzz::replay());
    assert!(
        decided > 1_000 && half_wrong > 100,
        "the sweep reaches the charge: {decided} decided, {half_wrong} wrong at half"
    );
}

/// **Two partners each off the point, the probe beside one**: disjoint
/// corners, each off the cone's point by up to a tie and most often
/// opposite, a probe within a few ties of a face or an edge of one. The
/// class read is the real one of the probe's far point against the two
/// corners where they stand. Red where a partner's faces are charged less
/// than its own distance: charged half, some classes are wrong.
#[test]
fn two_partners_off_the_point_never_read_the_probes_end_wrong() {
    let mut rng = fuzz::start("link_apart_two_partners");
    let (mut decided, mut wrong, mut half_wrong) = (0, 0, 0);
    for _ in 0..fuzz::scaled(1_800) {
        let tie = rng.log_uniform(3.0 * ZERO, 300.0 * ZERO);
        let base = unit(&mut rng);
        let e0 = unit(&mut rng);
        let e1 = e0.cross(unit(&mut rng)).normalize();
        let first = [e0, e1, e0.cross(e1)];
        // The first corner's mirror in its point, turned about its axis:
        // two edges change places, so the frame stays right-handed.
        let axis = (first[0] + first[1] + first[2]).normalize();
        let t = rng.range(0.0, core::f64::consts::TAU);
        let second = [first[0], first[2], first[1]].map(|e| -turned(e, axis, t));
        let other = if rng.below(2) == 0 {
            -base
        } else {
            unit(&mut rng)
        };
        let o = Point3::origin();
        let solid = [(o + base * tie, first), (o + other * tie, second)];
        let fans = solid
            .iter()
            .flat_map(|&(at, e)| corner(at, e, [0; 3].map(|_| rng.log_uniform(1e-6, 10.0))))
            .collect();
        let cone = gathered(o, fans);
        let e = solid[rng.below(2)].1;
        let k = rng.below(3);
        let r = rng.log_uniform(1e-6, 10.0);
        let mut hair = || rng.range(-3.0, 3.0) * tie / r;
        let (y, z) = (hair(), hair());
        let y = if rng.below(2) == 0 {
            y
        } else {
            rng.range(-1.0, 1.0)
        };
        let u = (e[k] + e[(k + 1) % 3] * y + e[(k + 2) % 3] * z).normalize();
        let truth = solid
            .iter()
            .any(|(at, e)| e.iter().all(|n| n.dot(o + u * r - *at) > 0.0));
        let q = Dir::row(u * r);
        let class = |rd| match cone.reads_given(q, &[], rd) {
            Ok(Material::In) => Some(true),
            Ok(Material::Out) => Some(false),
            _ => None,
        };
        if let Some(got) = class(ConeReading::ByApexes(band())) {
            decided += 1;
            wrong += usize::from(got != truth);
        }
        // `Reading::apart` charges every decision alike: half the tie.
        half_wrong += usize::from(
            class(Reading::apart(band(), 0.5 * tie).into()).is_some_and(|got| got != truth),
        );
    }
    println!("{decided} decided, {wrong} wrong; at half a tie {half_wrong} wrong");
    assert_eq!(wrong, 0, "of {decided} decided; {}", fuzz::replay());
    assert!(
        decided > 400 && half_wrong > 0,
        "the draws reach the charge: {decided} decided, {half_wrong} wrong at half"
    );
}

/// **A partner's own distance is what its faces are charged, not twice
/// it, and not another partner's.** The octant's corner `0.9·zero` along
/// `+z` off the point, read by a probe under its floor `z = 0`:
/// - `2.6·zero` under, the sign holds over the pair's distance
///   (`1.7·zero`, past `K·zero`) and would not over twice it
///   (`0.8·zero`): `Out`. Red where the charge is twice the tie;
/// - `2·zero` under, it does not hold over the distance (`1.1·zero`, in
///   band): refused, on that face. Red where nothing is charged.
///
/// With the octant at the point and another corner across from it off by
/// `0.9·zero`, the octant's floor is charged nothing: `1.5·zero` under it
/// reads `Out`. Red where a face is charged the cone's tie.
#[test]
fn a_partners_own_distance_is_what_its_faces_are_charged() {
    partners_own_distance::<f64>();
    partners_own_distance::<Interval>();
}

fn partners_own_distance<T: Decide>() {
    let o = Point3::origin();
    let off = o + v(0.0, 0.0, 0.9 * ZERO);
    let probe = |depth: f64| Dir::<T>::row(lift(v(0.5, 0.5, -depth * ZERO)));
    let tied = gathered(Point3::origin(), octant(off));
    assert_eq!(
        tied.reads_tied(probe(2.6), &[], band()).ok(),
        Some(Material::Out),
        "decided over the pair's own distance"
    );
    let under = tied.reads_tied(probe(2.0), &[], band());
    assert!(
        matches!(under, Err(Unread::Side { sector: 2, .. })),
        "the floor's side, in band over the distance: {under:?}"
    );
    // Across from the octant, facing away from the probe.
    let across = corner(
        o - v(0.9 * ZERO, 0.0, 0.0),
        [v(-1.0, 0.0, 0.0), v(0.0, 0.0, -1.0), v(0.0, -1.0, 0.0)],
        [1.0; 3],
    );
    let two = gathered(
        Point3::origin(),
        octant(o).into_iter().chain(across).collect(),
    );
    assert_eq!(
        two.reads_tied(probe(1.5), &[], band()).ok(),
        Some(Material::Out),
        "the octant stands at the point, whatever stands off it"
    );
}

/// **A parity reference is read at the probe's extent widened by the
/// distance between their points.** The reference `x̂` on the sector
/// `z = 0`, its apex `0.9·zero` off the point, and a second sector of that
/// apex `30°` off it; the probe leaves the point, in front of both. The
/// reference's rise off the second sector is half the extent it is read
/// over, charged nothing, the two leaving one apex. With the probe
/// `2.8·zero + 0.45·zero` long that rise clears `K·zero` over the probe's
/// extent as it stands and not over that less the distance: the second face
/// refuses that reference, and the one out at its own ray's reach reads. A tie
/// longer and the first reads. Red where the probe's extent is carried to the
/// reference as it stands.
#[test]
fn a_reference_is_read_at_the_probes_extent_less_the_distance_between_them() {
    references_extent::<f64>();
    references_extent::<Interval>();
}

/// Two corners' faces, the first `z = 0` holding the ray `x̂`, the second
/// `30°` off it, each leaving its own point, their rays as long as `runs`
/// says: the parity reference `x̂` rises half the extent it is read over off
/// the second face. That face holds the reference, seen square to it, where
/// `under`, and else lies behind the probe, so it is only ever a plane.
fn two_faces<T: Decide>(
    [first, second]: [Vec3<f64>; 2],
    runs: [f64; 2],
    under: bool,
) -> Vec<Fan<T>> {
    let (c, s) = (30f64.to_radians().cos(), 30f64.to_radians().sin());
    let side = if under { 1.0 } else { -1.0 };
    let fan = |at: Vec3<f64>, run: f64, outward: Vec3<f64>, a: Vec3<f64>, b: Vec3<f64>| Fan {
        outward: lift(outward),
        apex: Point3::origin() + lift(at),
        rays: [a, b].map(|r| Dir::row(lift(r.normalize() * run))).to_vec(),
    };
    vec![
        fan(
            first,
            runs[0],
            v(0.0, 0.0, 1.0),
            v(1.0, -0.1, 0.0),
            v(1.0, 0.1, 0.0),
        ),
        fan(
            second,
            runs[1],
            v(s, 0.0, c),
            v(side * c, 0.1, -side * s),
            v(side * c, -0.1, -side * s),
        ),
    ]
}

/// The probe in front of both of [`two_faces`], `l` long, read by the
/// first face's references alone.
fn past_two_faces<T: Decide>(
    cone: &Cone<T, Dir<T>>,
    l: f64,
    rd: impl Into<ConeReading<T>>,
) -> Result<Material, Unread<T>> {
    let q = Dir::row(lift(v(0.6, 0.0, 0.8) * l));
    cone.reads_with(
        q,
        &[],
        (&[], &[1]),
        rd.into(),
        (Cone::end_on_sheets, super::Premise::Taken),
    )
}

/// [`past_two_faces`] by apexes: its answer, and whether the second face
/// refuses the first reference, read at the probe's extent.
fn read_past_the_first<T: Decide>(cone: &Cone<T, Dir<T>>, l: f64) -> (Option<Material>, bool) {
    let rd = ConeReading::ByApexes(band());
    let q = Dir::row(lift(v(0.6, 0.0, 0.8) * l));
    let [on, crossed] = &cone.sectors[..] else {
        panic!("two faces");
    };
    let (a, b) = on.wedges[0];
    let [first, _] = a.references(b, cone.p, q, ArcReach::Near);
    let end = Cone::end_on_sheets(first.expect("a centroid"), on, crossed);
    // The probe is in front of both.
    let side = Some(Sign::Positive);
    let refused = cone.crossing(crossed, side, q, end, None, rd).is_err();
    (past_two_faces(cone, l, rd).ok(), refused)
}

/// Whether the second face's plane refused the reference.
fn refused_by_the_second<T>(read: &Result<Material, Unread<T>>) -> bool {
    matches!(
        read,
        Err(Unread::Arc {
            sector: Some(1),
            ..
        })
    )
}

fn references_extent<T: Decide>() {
    let g = 0.9 * ZERO;
    let at = v(0.0, g, 0.0);
    let cone = gathered::<T>(Point3::origin(), two_faces([at, at], [1.0, 1.0], false));
    assert_eq!(
        read_past_the_first(&cone, 2.8 * ZERO + 0.5 * g),
        (Some(Material::Out), true),
        "the reference's rise at the widened extent is in band"
    );
    assert_eq!(
        read_past_the_first(&cone, 2.8 * ZERO + 2.5 * g),
        (Some(Material::Out), false),
        "a longer probe's reference reads"
    );
}

/// **A point between two partners on opposite sides, an edge a few
/// zero-bands long, is refused first.** The two faces above leave points `0.9·zero`
/// either side of the cone's, `2g` apart, so the reference's rise off the
/// second is charged `2g`, and it is read over the probe's extent `l` less
/// `g`: decided where `(l − g)/2 ≥ K·zero + 2g`. Charged twice the tie with
/// the extent as it stands (the first reading below), `l/2 ≥ K·zero + 2g`
/// decides it, over an extent the reference is not known to have. Between
/// the two, `l = 2(K·zero + 2g) + g/2`, that reference is refused, and the
/// one out at its ray's reach reads; an edge longer by the distance `g`
/// decides it at once. Red where the probe's extent is carried to the
/// reference as it stands.
#[test]
fn a_point_between_two_partners_refuses_a_reference_short_by_the_distance() {
    between_two_partners::<f64>();
    between_two_partners::<Interval>();
}

fn between_two_partners<T: Decide>() {
    let g = 0.9 * ZERO;
    let apart = [v(0.0, g, 0.0), v(0.0, -g, 0.0)];
    let cone = gathered::<T>(Point3::origin(), two_faces(apart, [1.0, 1.0], false));
    let l = 2.0 * (1.4 * ZERO + 2.0 * g) + 0.5 * g;
    let unmoved = at_the_point_of(Point3::origin(), two_faces::<T>(apart, [1.0, 1.0], false));
    assert_eq!(
        past_two_faces(&unmoved, l, Reading::tied(band(), T::from_f64(g))).ok(),
        Some(Material::Out),
        "over twice the tie, the reference at the probe's own extent"
    );
    assert_eq!(
        read_past_the_first(&cone, l),
        (Some(Material::Out), true),
        "the reference's rise off the other partner's face"
    );
    assert_eq!(
        read_past_the_first(&cone, l + g),
        (Some(Material::Out), false),
        "an edge longer by the distance"
    );
}

/// **A parity reference is read no farther out than its own sheet runs,
/// however long the probe.** The two faces above, one apex, the reference's
/// `r` long and the second longer than any probe: with `r = 2.7·zero` its
/// rise off the second is in band, and with `3·zero` it clears `K·zero`. Red
/// where the reference is read over the probe's extent.
#[test]
fn a_reference_is_read_over_its_own_sheets_run_and_not_the_probes() {
    own_run::<f64>();
    own_run::<Interval>();
}

fn own_run<T: Decide>() {
    let at = v(0.0, 0.9 * ZERO, 0.0);
    for l in [10.0 * ZERO, 1.0] {
        let read = |r: f64| {
            let faces = two_faces([at, at], [r, 2.0], false);
            let cone = gathered::<T>(Point3::origin(), faces);
            past_two_faces(&cone, l, ConeReading::ByApexes(band()))
        };
        let short = read(2.7 * ZERO);
        assert!(refused_by_the_second(&short), "probe {l}: {short:?}");
        assert_eq!(read(3.0 * ZERO).ok(), Some(Material::Out), "probe {l}");
    }
}

/// **Nor farther than the other sheet runs under it, less the distance
/// between their points.** The two faces above, `0.9·zero` either side of the
/// cone's point and so `2g` apart, the reference's as long as the probe and
/// the second, which holds it seen square to itself, `r` long: that runs
/// `r / (c·|(1, 0.1)|)`, `1.15·r`, along the reference, whose rise there is
/// charged `2g`. Over `r − 2g` it is decided from `7.4·zero` on, and over `r`
/// as it stands it would be from `5.6·zero`. Red at `6.5·zero` where the run
/// is used at the other's point as it stands, or where the crossed sheet's
/// run is not read.
#[test]
fn a_reference_is_read_over_the_crossed_sheets_run_less_the_distance() {
    crossed_run::<f64>();
    crossed_run::<Interval>();
}

fn crossed_run<T: Decide>() {
    let g = 0.9 * ZERO;
    let read = |r: f64| {
        let faces = two_faces([v(0.0, g, 0.0), v(0.0, -g, 0.0)], [1.0, r], true);
        let cone = gathered::<T>(Point3::origin(), faces);
        past_two_faces(&cone, 1.0, ConeReading::ByApexes(band()))
    };
    let short = read(6.5 * ZERO);
    assert!(refused_by_the_second(&short), "{short:?}");
    assert_eq!(read(8.0 * ZERO).ok(), Some(Material::Out));
}

/// **A direction drawn between two points is charged from the farther.**
/// A crossing drawn between an end leaving the point and one leaving
/// `0.9·zero` off it, at a weight of a hundredth toward the second, read
/// against a ray leaving the point: the turn, `2·zero` at the stretch both
/// run, does not hold over `0.9·zero` and would over a hundredth of it. A
/// charge holds from either end. Red where it is taken from the nearer end
/// or the weight's point.
#[test]
fn a_crossing_is_charged_from_the_farther_of_its_arcs_ends() {
    let p = Point3::origin();
    let (x, m) = (v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0));
    let probe = v(1.0, 2.0 * ZERO, 0.0);
    let near = Dir::row(probe);
    let far = near.leaving(0, v(0.0, 0.9 * ZERO, 0.0));
    let drawn = near
        .between(far, 0.01)
        .expect("a direction between the two");
    let rd = ConeReading::ByApexes(band());
    assert!(
        Picture::turn(Dir::row(x), p, m, near, rd).is_ok(),
        "the end at the ray's point turns"
    );
    assert!(
        Picture::turn(Dir::row(x), p, m, drawn, rd).is_err(),
        "the crossing's turn does not hold over the farther end's distance"
    );
    assert!(
        Picture::turn(
            Dir::row(x).leaving(0, v(0.0, 0.9 * ZERO, 0.0)),
            p,
            m,
            drawn,
            rd
        )
        .is_err(),
        "nor against a ray leaving the farther end's point"
    );
    for (name, end) in [("near", near), ("far", far)] {
        for d in [drawn, far.between(near, 0.99).expect("the same, turned")] {
            assert_eq!(
                (d.apart(end), end.apart(d)),
                (0.9 * ZERO, 0.9 * ZERO),
                "the farther end from the {name} one, whichever is named first"
            );
        }
    }
}

/// **No direction is drawn from a crossing**: it would leave between three
/// points, which nothing charges.
#[test]
#[should_panic(expected = "a direction is drawn from an arc's crossing")]
fn no_direction_is_drawn_from_a_crossing() {
    let near = Dir::row(v(1.0, 0.0, 0.0));
    let crossing = near
        .between(near.leaving(0, v(0.0, ZERO, 0.0)), 0.5)
        .unwrap();
    let _ = crossing.between(near, 0.5);
}

/// **Whether a direction leads ahead of a ray is charged the distance
/// between their points.** A direction along the ray, leaving a point `g`
/// behind the ray's own, leads it by its extent less `g`: short of
/// `K·zero` by half of `g` the lead refuses, though the extent alone is
/// past it, and past it by half of `g` it reads ahead. Red where a lead is
/// charged nothing.
#[test]
fn a_lead_is_charged_the_distance_between_the_two_points() {
    let g = 0.9 * ZERO;
    let x = v(1.0, 0.0, 0.0);
    let lead = |l: f64, g: f64| {
        let probe = Dir::row(x * l).leaving(0, x * -g);
        let rd = ConeReading::ByApexes(band());
        Picture::ahead(Dir::row(x), Point3::origin(), probe, rd).ok()
    };
    let short = 1.4 * ZERO + 0.5 * g;
    assert_eq!(lead(short, 0.0), Some(Sign::Positive), "from one point");
    assert_eq!(lead(short, g), None, "its real lead in band");
    assert_eq!(lead(short + g, g), Some(Sign::Positive), "ahead");
}

/// **A line read from one vertex and used at another widens by the
/// distance between them**, and by nothing where the two read one point.
/// Red where [`Dir::moved`] keeps the extent.
#[test]
fn a_line_used_at_another_vertex_widens_by_the_distance() {
    let line = Dir::at(
        UnitVec3::along(v(0.0, 0.0, 1.0)),
        LeverBounds::Exact(fixture_lever(5.0)),
    );
    let (a, b) = (Point3::new(1.0, 2.0, 3.0), Point3::new(1.0, 2.0, 5.0));
    let ends = |d: Dir<f64>| (d.arm().below().length(), d.arm().above().length());
    assert_eq!(ends(line.moved(a, b)), (3.0, 7.0));
    assert_eq!(ends(line.moved(a, a)), (5.0, 5.0));
}

/// **Two corners are two points, however alike they read.** Two corners
/// `1e-3` or less off the cone's point, each known only to that box: an
/// extent read at one and used at the other is known no better than the
/// distance their boxes allow, and one used at its own corner is as it
/// was. Red where the two are taken for one point because their readings
/// are equal.
#[test]
fn two_corners_that_read_alike_are_two_points() {
    let i = Interval::from_f64;
    let box3 = || {
        let c = Interval::from_bounds(-1e-3, 1e-3);
        Vec3::new(c, c, c)
    };
    let ray = Dir::at(
        UnitVec3::along(Vec3::new(i(0.0), i(0.0), i(1.0))),
        LeverBounds::Exact(fixture_lever(i(5.0))),
    );
    let (one, other) = (ray.leaving(0, box3()), ray.leaving(1, box3()));
    let above = |d: Dir<Interval>, at| d.extent_at(at).above().length().hi();
    assert!(above(one, one) <= 5.0, "at its own corner");
    assert!(above(one, other) > 5.0 + 1e-3, "at the other's");
}

/// The sector of `cone` in the plane `z = 0`.
fn floor(cone: &Cone<f64, Dir<f64>>) -> usize {
    cone.sectors
        .iter()
        .position(|s| s.outward.z.abs() > 0.9)
        .expect("the octant's face in z = 0")
}

/// **An arc's end on a sector's plane may stand the sector's distance
/// farther off it.** An octant `0.9·zero` off the point, and an arc from a
/// ray on its floor's plane, `10·zero` outside the quadrant, to one
/// `3·zero` off that plane, `14·zero` inside. The end on the plane stands
/// within the band's zero and that distance of it, so the plane may be met
/// as far along as `1.9/4.9` of the arc, where the arc is at the
/// quadrant's side: unplaced, from either end. An octant at the point
/// holds the end to the zero, `1/4` of the arc, where it is `4·zero`
/// outside: not crossed. Red where the stretch is widened by the band's
/// zero alone.
#[test]
fn an_arcs_stretch_by_a_plane_widens_by_the_corners_own_distance() {
    let p = Point3::origin();
    let rd = ConeReading::ByApexes(band());
    let on = Dir::row(v(-10.0 * ZERO, 1.0, 0.0));
    let off = Dir::row(v(14.0 * ZERO, 1.0, 3.0 * ZERO));
    for (g, crossed) in [(0.0, Some(0)), (0.9 * ZERO, None)] {
        let cone = gathered(p, octant(p + v(0.0, 0.0, g)));
        let s = &cone.sectors[floor(&cone)];
        let side = cone.settle_side(s, off, rd).expect("a side");
        assert_ne!(side, Sign::Zero, "off the plane");
        assert_eq!(
            cone.crossing(s, None, on, ArcEnd::at(off), None, rd).ok(),
            crossed,
            "from the end on the plane, {g:e} apart"
        );
        assert_eq!(
            cone.crossing(s, Some(side), off, ArcEnd::at(on), None, rd)
                .ok(),
            crossed,
            "to the end on the plane, {g:e} apart"
        );
    }
}

/// **A plane the probe is in band of, outside its sector, is within the
/// probe's offset and the sector's distance of it.** The same octant, the
/// probe `1.2·zero` off its floor's plane: the reach an arc's stretch is
/// widened to is `1.2·zero` with the corner's own distance added, and
/// nothing added for a corner at the point. Red where the distance is left
/// out of it.
#[test]
fn a_plane_in_band_reaches_by_the_corners_own_distance() {
    let p = Point3::origin();
    let rd = ConeReading::ByApexes(band());
    let probe = Dir::row(v(-10.0 * ZERO, 1.0, 1.2 * ZERO));
    for g in [0.0, 0.9 * ZERO] {
        let cone = gathered(p, octant(p + v(0.0, 0.0, g)));
        let Ok(Against::Off(Some(reach))) = cone.against(floor(&cone), probe, rd) else {
            panic!("in band of the plane, outside the quadrant");
        };
        assert!(
            (reach - (1.2 * ZERO + g)).abs() < 1e-6 * ZERO,
            "{reach:e} over {g:e}"
        );
    }
}
