//! **An arc's end beside a crossing of a cone** (C5's end rule and its end
//! pass; `cross::owed_ends`, `Span::place_root`): the end is read by the
//! cone's elevation, and the run from a root to it by the cone's reach over
//! that run (`carrier_distance::reach_over`), so an end on the cone holds its
//! meeting and an end in the band's gap is refused. A random arc seldom ends
//! near a crossing, and an arc that a split leaves always does, so these arcs
//! are aimed at the crossings. Each answer is judged against the exact oracle
//! ([`settled_outside`]).

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_4, TAU};

use geom::{Curve3, Surface};
use geom_core::{Band, Point3, Size, Vec3};
use test_utils::fuzz;

use super::conic_oracle::{exact, settled_outside, unit};
use super::cross::{CrossRefusal, Crossings, MeetingKind};
use super::{Pose, cross};
use crate::curve_pair::Span;

fn band(eps: f64) -> Band {
    Band::new(eps, 10.0 * eps).unwrap()
}

fn cone(apex: Point3<f64>, axis: Vec3<f64>, half_angle: f64) -> Surface<f64> {
    Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(apex, axis, axis.orthonormal_basis().0),
        geom::ConeSlope::fixture_half_angle(half_angle),
    ))
}

/// The circle or ellipse of semi-axes `a` along `u` and `b`.
fn conic(centre: [f64; 3], u: [f64; 3], v: [f64; 3], (a, b): (f64, f64)) -> Curve3<f64> {
    let (u, v) = (Vec3::from_array(u), Vec3::from_array(v));
    let frame = geom::Frame::new(Point3::from_array(centre), u.cross(v).normalize(), u);
    if a.to_bits() == b.to_bits() {
        return Curve3::Circle(geom::Circle::new(frame, Size::fixture(a)));
    }
    Curve3::Ellipse(geom::Ellipse::new(
        frame,
        Size::fixture(a),
        Size::fixture(b),
    ))
}

/// Whether what `cross` answers on `arc` holds against the oracle: `Ok(true)`
/// answered, `Ok(false)` refused. An end within a five hundredth of the
/// band's zero reads either side.
fn judged(
    read: &Result<Crossings<f64>, CrossRefusal<f64>>,
    (carrier, surface): (&Curve3<f64>, &Surface<f64>),
    arc: (f64, f64),
    eps: f64,
) -> Result<bool, String> {
    let truth = exact::truth(carrier, surface);
    let Ok(answer) = read else {
        return Ok(false);
    };
    if matches!(answer.pose, Pose::Lies(_)) {
        let at = |k: u32| arc.0 + (arc.1 - arc.0) * f64::from(k) / 64.0;
        let far = (0..=64).map(|k| truth.distance_at(at(k)).abs());
        let far = far.fold(0.0, f64::max);
        return (far <= 1.002 * eps)
            .then_some(true)
            .ok_or_else(|| format!("lies on the cone, {far:e} m off it"));
    }
    let edge = Band::new(1.002 * eps, 10.0 * eps).unwrap();
    let distance = |t| truth.distance_at(t);
    settled_outside(
        &answer.meetings,
        &[],
        (&truth.roots, distance),
        carrier,
        arc,
        edge,
    )
    .map(|()| true)
}

/// **Three arcs of the conic roots' review**, each ending beside a shallow
/// crossing. The first starts in the band's gap and is refused, there or on a
/// root's own reading, which is in the gap too. The other two start and stop on
/// the cone, and each end holds its meeting.
///
/// Mutant: a cone's end and run unread, red on the last two.
#[test]
fn an_arc_ending_at_a_shallow_crossing_of_a_cone_owes_its_ends() {
    let circle = conic(
        [
            -0.0856405144854824,
            -0.1215590063855613,
            0.02681833984377382,
        ],
        [0.5070042095537607, -0.33542525453273014, 0.7940003967986538],
        [-0.5610850109122344, 0.5708464041782848, 0.5994313917091263],
        (2.5601555795793143, 2.5601555795793143),
    );
    let flat = cone(
        Point3::new(
            0.16854928332801913,
            0.1943419513930899,
            -0.028861720558194966,
        ),
        Vec3::new(
            -0.6543172415058799,
            -0.7494154930570386,
            0.10121939653155376,
        ),
        1.4111611639981985,
    );
    let arc = (9.22358583036649, 9.22391871775135);
    let read = cross(&Span::new(&circle, arc), &flat, band(1.37e-12));
    assert!(read.is_err(), "{read:?}");
    for (eps, carrier, surface, arc) in [
        (
            1.37e-12,
            conic(
                [-8.729251158869888, -11.12623460722577, 1.6382397175125403],
                [
                    -0.24726175090793906,
                    -0.8877606385410031,
                    -0.3882559403218589,
                ],
                [0.67809223894473, -0.4447657721143103, 0.5851276129516403],
                (7.3154260300246685, 4.770795556658669),
            ),
            cone(
                Point3::new(
                    0.03692185537921353,
                    0.05857967796772251,
                    -0.01892241812561326,
                ),
                Vec3::new(-0.6619568396490746, -0.715523921907268, 0.22324573819056673),
                0.3496553363905259,
            ),
            (12.566433091316263, 18.84949344373357),
        ),
        (
            1e-9,
            conic(
                [-21.439170607285085, 7.758059408538777, 10.629306564342155],
                [-0.8229417599254666, 0.05204214635963304, 0.565737107474009],
                [
                    -0.3037077714007298,
                    -0.8818643570799289,
                    -0.3606616770642616,
                ],
                (24.125422148505177, 12.461309669295469),
            ),
            cone(
                Point3::new(-4.863754571457519, 7.1474070712365725, -1.8354780782627622),
                Vec3::new(0.3679670949487497, -0.4577376004502638, 0.8093679671008808),
                1.4169065057673451,
            ),
            (1.465748179688214, 4.817437127099455),
        ),
    ] {
        let read = cross(&Span::new(&carrier, arc), &surface, band(eps));
        assert_eq!(
            judged(&read, (&carrier, &surface), arc, eps),
            Ok(true),
            "{arc:?}"
        );
    }
}

/// **An arc aimed at a crossing is answered truly, or refused** (a
/// counterexample search, at ε 1e-6, 1e-9 and the least admitted). A circle
/// near square to a cone crosses it from 3ε to a third of its radius deep,
/// and each arc starts or stops at a crossing or up to 20ε off the cone
/// beside one. A third of them at least are answered, for a refusal is not
/// judged and a door that refused every arc would pass; the least share over
/// 40 seeds is 58%, so no seed comes near the floor.
///
/// Mutant: a cone's end and run unread, red at each ε.
#[test]
fn an_arc_aimed_at_a_crossing_of_a_cone_is_answered_truly_or_refused() {
    let mut rng = fuzz::start("cone_end_rows::aimed_arcs");
    for eps in [1e-6, 1e-9, 1.37e-12] {
        let (mut answered, mut refused) = (0, 0);
        for _ in 0..fuzz::scaled(40) {
            let (r, rho) = (rng.log_uniform(0.05, 5.0), rng.log_uniform(0.05, 5.0));
            let axis = unit(|lo, hi| rng.range(lo, hi));
            let across = axis.orthonormal_basis().0;
            let half_angle = rng.range(0.15, 1.42);
            let apex = Point3::origin() + unit(|lo, hi| rng.range(lo, hi));
            let deep = rng.log_uniform(3.0 * eps, 0.3 * r.min(1.0));
            let centre = apex + axis * (r / half_angle.tan()) + across * (r + deep - rho).abs();
            let lean = (4.0 * r * eps * rng.range(0.0, 1.0)).sqrt() / rho;
            let normal = (axis + unit(|lo, hi| rng.range(lo, hi)) * lean.min(0.5)).normalize();
            let carrier = Curve3::Circle(geom::Circle::new(
                geom::Frame::new(centre, normal, normal.orthonormal_basis().0),
                Size::fixture(rho),
            ));
            let surface = cone(apex, axis, half_angle);
            let truth = exact::truth(&carrier, &surface);
            for &root in &truth.roots {
                let step = 1e-7 / rho;
                let rise = truth.distance_at(root + step) - truth.distance_at(root - step);
                let slope = (rise / (2.0 * step)).abs().max(1e-9 * rho);
                let off = rng.log_uniform(1e-2, 20.0) * eps / slope;
                let aimed = root + [0.0, off, -off][rng.below(3)];
                let length = rng.range(0.02, 5.0);
                let arc = if rng.below(2) == 0 {
                    (aimed, aimed + length)
                } else {
                    (aimed - length, aimed)
                };
                let read = cross(&Span::new(&carrier, arc), &surface, band(eps));
                match judged(&read, (&carrier, &surface), arc, eps) {
                    Ok(true) => answered += 1,
                    Ok(false) => refused += 1,
                    Err(why) => panic!(
                        "ε {eps:e}: {carrier:?} against {surface:?} on {arc:?}: {why} — {}",
                        fuzz::replay()
                    ),
                }
            }
        }
        println!("ε {eps:e}: {answered} answered, {refused} refused");
        assert!(
            2 * answered >= refused,
            "{answered} answered, {refused} refused"
        );
    }
}

/// **Two crossings with less than ε between them are one touch**: a circle
/// nearly along a cone's parallel crosses it twice, 0.0016 rad apart, and is
/// 0.48ε past it between. The reader answers the double root that the band
/// reads, and its stretch holds both crossings.
///
/// Mutant: a touch that accounts for one true root, as a crossing does, red.
#[test]
fn two_crossings_under_eps_apart_in_depth_are_one_touch() {
    let eps = 1e-6;
    let frame = |origin, axis, u| {
        geom::Frame::new(
            Point3::from_array(origin),
            Vec3::from_array(axis),
            Vec3::from_array(u),
        )
    };
    let carrier = Curve3::Circle(geom::Circle::new(
        frame(
            [-0.4828722961419425, 0.850226146789207, 0.21488834910749643],
            [0.5288994485223543, 0.6535053772354928, -0.5414758492094044],
            [
                -0.7153655726934891,
                -2.7755575615628914e-17,
                -0.6987503827583326,
            ],
        ),
        Size::fixture(0.5656656274549028),
    ));
    let surface = Surface::Cone(geom::Cone::at_apex(
        frame(
            [-0.22098530721187967, 0.7766134655208022, 0.5899466239993586],
            [0.5290116597537898, 0.6533412062567221, -0.5415643378690587],
            [-0.715348552308106, 0.0, -0.6987678074372753],
        ),
        geom::ConeSlope::fixture(1.0316435143793938),
    ));
    let arc = (3.1347264822997976, 3.532574195640327);
    let roots = exact::truth(&carrier, &surface).roots;
    assert_eq!(roots.len(), 2, "{roots:?}");
    let read = cross(&Span::new(&carrier, arc), &surface, band(eps));
    assert_eq!(judged(&read, (&carrier, &surface), arc, eps), Ok(true));
    let met = read.unwrap().meetings;
    let [touch] = met.as_slice() else {
        panic!("{met:?}");
    };
    let MeetingKind::Touch { arc: (from, to) } = touch.kind else {
        panic!("{touch:?}");
    };
    assert!(roots.iter().all(|&r| from < r && r < to), "{roots:?}");
}

/// **A closed circle through a cone's apex is answered from a seam beside
/// it**: both ends stand on the cone within the band of the apex, which is
/// the pose's singular point a turn from one of them, and neither is owed a
/// meeting.
///
/// Mutant: the apex's run read from the copy the pose names, red.
#[test]
fn a_circle_through_the_apex_owes_no_meeting_at_a_seam_beside_it() {
    let surface = cone(Point3::origin(), Vec3::unit_z(), FRAC_PI_4);
    // Its tangent at the apex is square to the axis, out of the cone.
    let carrier = conic(
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        (1.0, 1.0),
    );
    for eps in [1e-6, 1e-9, 1.37e-12] {
        for off in [0.0, 0.3, -0.3] {
            for turn in [0.0, TAU, 2.0 * TAU] {
                let from = turn + off * eps;
                let span = Span::new(&carrier, (from, from + TAU));
                let read = cross(&span, &surface, band(eps));
                let Ok(answer) = &read else {
                    panic!(
                        "ε {eps:e}, {off}ε, from {turn}: {:?}",
                        read.unwrap_err().leading()
                    );
                };
                assert!(matches!(answer.pose, Pose::Through(_)));
                assert_eq!(answer.meetings.len(), 0, "ε {eps:e}, {off}ε");
            }
        }
    }
}

type ZzPose = (
    [f64; 3],
    [f64; 3],
    f64,
    [f64; 3],
    [f64; 3],
    [f64; 3],
    f64,
    f64,
    (f64, f64),
    f64,
);
#[test]
fn zz_replay() {
    use core::f64::consts::TAU;
    let poses: &[ZzPose] = &[
        (
            [
                8.072736595592132e-1,
                7.8175794220565e-1,
                7.826058006838947e-1,
            ],
            [
                6.757699406738132e-1,
                -6.15529653431725e-1,
                4.0553450288222237e-1,
            ],
            8.618943618078869e-4,
            [
                8.081016125590104e-1,
                7.810007438506238e-1,
                7.831023609494275e-1,
            ],
            [
                -9.705857959654042e-1,
                -3.362956407122496e-2,
                2.383951868024652e-1,
            ],
            [
                -9.395328946909459e-2,
                9.645923789826776e-1,
                -2.464433440092771e-1,
            ],
            2.6997856855930955e-6,
            9.911876166041716e-7,
            (-1.0954000024365413e0, 5.724832636927499e-1),
            1e-6,
        ),
        (
            [
                -3.877155198439213e-1,
                6.1308013441323e-1,
                -9.813537122565663e-1,
            ],
            [
                -8.422962165481873e-1,
                -9.471717922140684e-2,
                -5.306276844916301e-1,
            ],
            2.8008737604341128e-2,
            [
                -3.886428915171001e-1,
                6.130076034665292e-1,
                -9.819294214212483e-1,
            ],
            [
                -7.015254761494516e-1,
                -5.768223814327959e-3,
                -7.126210310588041e-1,
            ],
            [
                -2.4648989214426656e-1,
                -9.362837967736618e-1,
                2.5023066352828166e-1,
            ],
            1.6657464896506555e-6,
            2.9213302593822983e-7,
            (-1.0601504527632282e0, 6.643997402048356e-1),
            1e-6,
        ),
        (
            [
                5.62565190600266e-2,
                -3.425941205254546e-2,
                -6.36523526774575e-1,
            ],
            [
                -2.6633834798617373e-1,
                -8.25725144741368e-1,
                4.972342201959179e-1,
            ],
            9.657216242817815e-2,
            [
                5.548833035459228e-2,
                -3.5972538548003086e-2,
                -6.354034377457364e-1,
            ],
            [
                9.267626091113139e-1,
                -3.68059705302926e-1,
                7.512070077890114e-2,
            ],
            [
                3.7525192191290724e-1,
                8.979110143021842e-1,
                -2.300908635637065e-1,
            ],
            1.2955430382748563e-5,
            6.580218774623137e-6,
            (-5.25002114178056e-1, 6.082170615103508e-1),
            1e-6,
        ),
        (
            [
                3.350840260792791e-1,
                9.640174946984674e-1,
                -5.828876598525408e-1,
            ],
            [
                5.086931255401649e-2,
                -3.04696590862719e-1,
                -9.510900591200177e-1,
            ],
            1.4387798413948625e0,
            [
                3.363681546937929e-1,
                9.656279428862905e-1,
                -5.836378715662998e-1,
            ],
            [
                9.630995743753693e-1,
                -3.934351929356426e-2,
                2.6625419682622725e-1,
            ],
            [
                -1.2017126447402349e-1,
                -9.480354042678711e-1,
                2.9459758900807104e-1,
            ],
            3.5222942052043096e-6,
            8.021565188379002e-7,
            (-9.63819283643857e-1, 1.9483930056564631e0),
            1e-6,
        ),
        (
            [
                -2.0287782652313924e-1,
                -1.6858359952653035e-1,
                -8.363595825240588e-1,
            ],
            [
                4.459012088874411e-1,
                -8.826807310408875e-1,
                -1.484817798985544e-1,
            ],
            1.5622502288619964e0,
            [
                -2.0384570076002634e-1,
                -1.6908573336955826e-1,
                -8.363380688359658e-1,
            ],
            [
                -7.278708441545485e-1,
                -5.712306663369984e-1,
                -3.793409549019638e-1,
            ],
            [
                2.4092430753960115e-1,
                -7.309754236654343e-1,
                6.384594020246726e-1,
            ],
            1.320225067384676e-6,
            3.224327514185774e-7,
            (-1.6467731757398272e0, 1.2180855116846807e0),
            1e-6,
        ),
        (
            [
                6.47092556195936e-1,
                8.369239765600145e-1,
                -1.2145980874335383e-1,
            ],
            [
                4.940022153124005e-1,
                -8.454882424026193e-1,
                -2.027595699970047e-1,
            ],
            1.4794428392796042e0,
            [
                6.477585226038894e-1,
                8.36999102135516e-1,
                -1.2063241606575369e-1,
            ],
            [
                -9.028569061068621e-1,
                4.298123938773274e-1,
                -1.0522032341030522e-2,
            ],
            [
                1.4497228436674564e-1,
                3.273839741017362e-1,
                9.337037915028733e-1,
            ],
            1.218789341390003e-6,
            4.0261965194840177e-7,
            (-1.8047453269010845e0, 1.4171124223266047e0),
            1e-6,
        ),
        (
            [
                -3.80392222777987e-1,
                4.610095744392528e-2,
                -2.0932488118041426e-1,
            ],
            [
                4.085231260811976e-1,
                -8.151377951715039e-1,
                -4.106814219559794e-1,
            ],
            1.5202057402880707e0,
            [
                -5.21623629438174e-1,
                -4.89636912074999e-3,
                -2.677571288744938e-1,
            ],
            [
                -2.1941623451839343e-1,
                7.755495532128031e-1,
                -5.9192854851003e-1,
            ],
            [
                9.45294771587557e-1,
                1.887584146335715e-2,
                -3.2567084213708575e-1,
            ],
            5.129324295373816e-4,
            4.851954261628491e-4,
            (-1.1745243115012156e0, 2.944232884546271e0),
            1e-6,
        ),
        (
            [
                -4.1518203991139524e-1,
                -3.281386987174941e-1,
                3.690300268393454e-1,
            ],
            [
                9.058475120520695e-1,
                1.746093110417116e-1,
                -3.8594283696761955e-1,
            ],
            1.4560545053229896e0,
            [
                -4.148682663064537e-1,
                -3.292251301308616e-1,
                3.68937028766224e-1,
            ],
            [
                4.967939846604433e-1,
                4.896038422985273e-1,
                7.165778495123318e-1,
            ],
            [
                -6.144133513839971e-1,
                7.815529299176385e-1,
                -1.0803356597946609e-1,
            ],
            1.8788046426156854e-6,
            4.83710540693951e-7,
            (-5.412325083483331e-1, 2.7393123075751054e0),
            1e-6,
        ),
        (
            [
                8.775219982489681e-1,
                -1.1110967530259352e-1,
                -4.437144942418587e-1,
            ],
            [
                4.065688026542308e-2,
                -2.3303810383437149e-1,
                9.716173425008241e-1,
            ],
            1.4739961923111995e0,
            [
                8.754935217810119e-1,
                -1.1223723680819525e-1,
                -4.4367071770991284e-1,
            ],
            [
                -9.337965133387987e-1,
                3.974696763175653e-3,
                3.5778243872770443e-1,
            ],
            [
                1.5746066580750587e-1,
                -8.933408718435547e-1,
                4.208898019877111e-1,
            ],
            2.5512872202578134e-6,
            6.000285366466777e-7,
            (-1.6013667130866034e0, 2.207127622716097e0),
            1e-9,
        ),
        (
            [
                -5.22724732799662e-1,
                1.61425207568054e-1,
                -8.102116189457631e-1,
            ],
            [
                -9.439328051313708e-1,
                2.1258515994023078e-1,
                -2.5258346970854595e-1,
            ],
            6.723324860122684e-2,
            [
                -5.262200754787825e-1,
                1.6236651906407354e-1,
                -8.113687659314194e-1,
            ],
            [
                6.732520150097282e-1,
                6.96708231469922e-1,
                -2.4764766198652943e-1,
            ],
            [
                -7.075852877262789e-1,
                7.042690590934371e-1,
                5.769014644602555e-2,
            ],
            4.617278074613052e-6,
            1.8140689323992546e-6,
            (-2.559173677235526e0, 1.0110349844429338e0),
            1e-6,
        ),
        (
            [
                5.270484064476075e-1,
                -9.141784552402348e-1,
                7.539718509747206e-1,
            ],
            [
                -4.4686329103717976e-1,
                -6.212491185541515e-1,
                -6.43710130275352e-1,
            ],
            1.1666423629650631e-1,
            [
                5.259225055551434e-1,
                -9.162138844081996e-1,
                7.522774191621953e-1,
            ],
            [
                2.6999904566325256e-1,
                -8.342273163879352e-1,
                4.807965265401953e-1,
            ],
            [
                4.748060611912196e-1,
                -3.1905305178402005e-1,
                -8.202221372307524e-1,
            ],
            1.627765860595143e-5,
            2.9300097148662214e-6,
            (-7.452602183610636e-1, 2.3140034515399854e0),
            1e-6,
        ),
        (
            [
                9.794347620625787e-1,
                6.210118841698367e-1,
                6.495045799560806e-1,
            ],
            [
                1.1107692914724981e-1,
                -5.82763176007549e-1,
                8.05014904520911e-1,
            ],
            1.5078364758025267e0,
            [
                9.804645251584416e-1,
                6.224322325494115e-1,
                6.505489328416345e-1,
            ],
            [
                1.9494932085408118e-1,
                -2.8567958722533926e-1,
                9.382867023150718e-1,
            ],
            [
                -8.55242324977771e-1,
                -5.178411276444805e-1,
                2.002828216571271e-2,
            ],
            3.982471472726005e-6,
            7.094465508623935e-7,
            (-8.979264475585542e-1, 7.800614779895774e-1),
            1e-6,
        ),
        (
            [
                -7.141963128328821e-1,
                4.931423131738373e-1,
                9.745002456894678e-1,
            ],
            [
                9.978600891673496e-1,
                -4.389423245321741e-2,
                4.846172514750332e-2,
            ],
            1.5443532353123581e0,
            [
                -7.141564619515638e-1,
                4.9241723301933416e-1,
                9.73624044208625e-1,
            ],
            [
                -9.625927239941566e-1,
                2.664126829377165e-1,
                4.9391599320502654e-2,
            ],
            [
                2.709176584055453e-1,
                9.492653667846026e-1,
                1.5968370545346824e-1,
            ],
            3.753992267294899e-6,
            8.659391188659037e-7,
            (-7.119439095925812e-1, 8.656566699938041e-1),
            1e-6,
        ),
        (
            [
                2.3354670151693946e-1,
                -1.4636512637722143e-2,
                -6.589016251551831e-1,
            ],
            [
                -7.468715135864293e-1,
                -1.1474458138114574e-3,
                6.649673868403025e-1,
            ],
            1.5361219978154836e0,
            [
                2.3339173934339943e-1,
                -1.0762372233931856e-2,
                -6.58865421078799e-1,
            ],
            [
                -2.9284331596398977e-1,
                -4.3160435709958415e-2,
                9.551858296083237e-1,
            ],
            [
                1.4995435247038644e-1,
                9.845458829017997e-1,
                9.046047002035139e-2,
            ],
            1.089117257896135e-5,
            2.3749816418243053e-6,
            (-2.2265265699525876e0, 5.454075211830327e-1),
            1e-6,
        ),
        (
            [
                -6.607101241664104e-2,
                -8.974778591002215e-1,
                -1.9258056323314454e-2,
            ],
            [
                4.98879110886676e-1,
                6.906162526179593e-1,
                -5.236113294618887e-1,
            ],
            1.4273764360126966e0,
            [
                -6.553557794573632e-2,
                -8.968979654235144e-1,
                -1.831602827201986e-2,
            ],
            [
                -2.0143111479536585e-1,
                9.781719635390967e-1,
                5.104033442645193e-2,
            ],
            [
                2.156129001164517e-1,
                9.511004539442379e-2,
                -9.718359720490097e-1,
            ],
            1.7062356802989163e-6,
            9.259895091314689e-7,
            (-1.177971867752777e0, 6.598834663408368e-1),
            1e-9,
        ),
    ];
    let ellipse = |c: Point3<f64>, n: Vec3<f64>, u: Vec3<f64>, a: f64, b: f64| {
        Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(c, n, u),
            Size::fixture(a),
            Size::fixture(b),
        ))
    };
    let tell = |r: &Result<Crossings<f64>, CrossRefusal<f64>>| match r {
        Ok(c) => {
            let p = format!("{:?}", c.pose);
            format!(
                "{} with {} meetings",
                p.split(|x: char| !x.is_alphanumeric()).next().unwrap(),
                c.meetings.len()
            )
        }
        Err(e) => {
            let w = format!("{:?}", e.windows);
            let p: Vec<_> = w
                .split("predicate: ")
                .skip(1)
                .map(|x| x.split('"').nth(1).unwrap_or("?").to_owned())
                .collect();
            let v: Vec<_> = w
                .split("Value(")
                .skip(1)
                .map(|x| x.split(',').next().unwrap().to_owned())
                .collect();
            format!("REFUSED {p:?} {v:?}")
        }
    };
    for (i, &(tip, axis, a, c, n, u, big, small, arc, eps)) in poses.iter().enumerate() {
        let v = Vec3::from_array;
        let s = cone(Point3::from_array(tip), v(axis), a);
        let e = ellipse(Point3::from_array(c), v(n), v(u), big, small);
        let read = cross(&Span::new(&e, arc), &s, band(eps));
        let th = exact::truth(&e, &s);
        let far = |a: f64, b: f64| {
            (0..=400)
                .map(|k| th.distance_at(a + (b - a) * f64::from(k) / 400.0).abs())
                .fold(0.0, f64::max)
        };
        eprintln!(
            "RP {i} eps {eps:e}: arc's farthest {:.3} eps, turn's {:.3} eps: {}; judged {:?}",
            far(arc.0, arc.1) / eps,
            far(0.0, TAU) / eps,
            tell(&read),
            judged(&read, (&e, &s), arc, eps)
        );
    }
    let mut rng = test_utils::fuzz::start("zz");
    let mut count = std::collections::BTreeMap::<String, usize>::new();
    let eps = 1e-6;
    for _ in 0..60000 {
        let axis = unit(|lo, hi| rng.range(lo, hi));
        let (x, y) = axis.orthonormal_basis();
        let r = rng.log_uniform(1e-3, 1.0);
        let phi = rng.range(0.0, TAU);
        let n = unit(|lo, hi| rng.range(lo, hi));
        let w = unit(|lo, hi| rng.range(lo, hi));
        let u = (w - n * w.dot(n)).normalize();
        let big = rng.log_uniform(1e-6, 2e-5);
        let small = big / rng.range(1.0, 6.0);
        let o = Point3::new(0.1, -0.2, 0.3);
        let on = o + (x * phi.cos() + y * phi.sin()) * r;
        let e = ellipse(on - u * big, n, u, big, small);
        let arc = (-rng.range(0.5, 3.0), rng.range(0.5, 3.0));
        let s = Surface::Cylinder {
            frame: geom::Frame::new(o, axis, x),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        };
        let at = |t: f64| {
            let d = (on - u * big) + u * (big * t.cos()) + n.cross(u) * (small * t.sin()) - o;
            let p = d - axis * d.dot(axis);
            p.norm() - r
        };
        let far = |a: f64, b: f64| {
            (0..=200)
                .map(|k| at(a + (b - a) * f64::from(k) / 200.0).abs())
                .fold(0.0, f64::max)
        };
        let (on_arc, turn) = (far(arc.0, arc.1), far(0.0, TAU));
        if on_arc > 0.99 * eps || turn < 1.05 * eps || turn > 9.0 * eps {
            continue;
        }
        let t = tell(&cross(&Span::new(&e, arc), &s, band(eps)));
        let key = t
            .split(" [\"-")
            .next()
            .unwrap()
            .split("\"] ")
            .next()
            .unwrap()
            .to_owned();
        let seen = count.entry(key).or_default();
        *seen += 1;
        let nn = n;
        if *seen == 1 {
            eprintln!(
                "WALL o {o:?} axis {axis:?} r {r:e} centre {:?} normal {nn:?} u {u:?} big {big:e} small {small:e} arc {arc:?}: arc {:.3} eps, turn {:.3} eps: {t}",
                on - u * big,
                on_arc / eps,
                turn / eps
            );
        }
    }
    eprintln!("WALLS {count:?}");
}

#[test]
fn zz_level() {
    use core::f64::consts::TAU;
    let mut rng = test_utils::fuzz::start("zz");
    let set = |m: u8| crate::implicit::SCALE.store(m, core::sync::atomic::Ordering::Relaxed);
    let mut wrongs = 0;
    for eps in [1e-9, 1.37e-12] {
        for k in [1.0, 2.0, 6.0, 20.0, 60.0, 300.0, 4500.0] {
            for tilt in [0.0, 1e-8, 1e-6] {
                let mut count = std::collections::BTreeMap::<String, usize>::new();
                let mut why = std::collections::BTreeMap::<String, usize>::new();
                let mut shown = 0;
                for i in 0..1200usize {
                    let kind = ["own", "beside"][i % 2];
                    let axis = unit(|lo, hi| rng.range(lo, hi));
                    let tip = Point3::new(
                        rng.range(-1.0, 1.0),
                        rng.range(-1.0, 1.0),
                        rng.range(-1.0, 1.0),
                    );
                    let s = cone(tip, axis, f64::atan(k));
                    let r = rng.log_uniform(1e-3, 10.0);
                    let (x, y) = axis.orthonormal_basis();
                    let phi = rng.range(0.0, TAU);
                    let d = x * phi.cos() + y * phi.sin();
                    let n = (axis + d * tilt * rng.range(0.1, 1.0)).normalize();
                    // Its own section, its size a hair off it; or as large and set to one side.
                    let (size, aside) = if i % 2 == 0 {
                        (r * (1.0 + rng.range(-1.0, 1.0) * tilt / k), 0.0)
                    } else {
                        (r * rng.range(0.3, 1.5), r * rng.range(0.1, 1.2))
                    };
                    let w = y * phi.cos() - x * phi.sin();
                    let u = (w - n * w.dot(n)).normalize();
                    let c = tip + axis * (r / k) + d * aside;
                    let e = if i % 4 < 2 {
                        Curve3::Circle(geom::Circle::new(
                            geom::Frame::new(c, n, u),
                            Size::fixture(size),
                        ))
                    } else {
                        Curve3::Ellipse(geom::Ellipse::new(
                            geom::Frame::new(c, n, u),
                            Size::fixture(size),
                            Size::fixture(
                                size * if i % 2 == 0 {
                                    1.0 - tilt * 1e-1
                                } else {
                                    rng.range(0.3, 0.99)
                                },
                            ),
                        ))
                    };
                    let arc = (-rng.range(0.5, 3.0), rng.range(0.5, 3.0));
                    let mut got = Vec::new();
                    let mut text = String::new();
                    for m in [0u8, 1] {
                        set(m);
                        let read = cross(&Span::new(&e, arc), &s, band(eps));
                        if let Err(w) = &read {
                            let w = format!("{:?}", w.windows);
                            text = w
                                .split("fault: ")
                                .nth(1)
                                .unwrap_or(w.split("predicate: ").nth(1).unwrap_or(&w))
                                .chars()
                                .take(60)
                                .collect();
                        }
                        got.push(match judged(&read, (&e, &s), arc, eps) { Ok(true) => "right", Ok(false) => "refused", Err(w) => { wrongs += 1; if wrongs < 12 { eprintln!("  WRONG {eps:e} k {k} tilt {tilt:e} {kind} mode {m} r {r:e}: {w}"); } "WRONG" } });
                    }
                    set(1);
                    *count
                        .entry(format!("{kind} {} -> {}", got[0], got[1]))
                        .or_default() += 1;
                    if got[0] != "refused" && got[1] == "refused" {
                        *why.entry(text.clone()).or_default() += 1;
                        if shown < 2 && k < 100.0 {
                            shown += 1;
                            eprintln!(
                                "  POSE {eps:e} k {k} tip {:?} axis {:?} centre {:?} normal {:?} u {:?} semi {size:e} {} arc {arc:?} truth {:?}",
                                [tip.x, tip.y, tip.z],
                                [axis.x, axis.y, axis.z],
                                [c.x, c.y, c.z],
                                [n.x, n.y, n.z],
                                [u.x, u.y, u.z],
                                if i % 4 < 2 {
                                    "circle".to_owned()
                                } else {
                                    format!("{:e}", size * (1.0 - tilt * 1e-1))
                                },
                                exact::truth(&e, &s).roots
                            );
                            eprintln!(
                                "  LOST {eps:e} k {k} tilt {tilt:e} {kind} circle {} r {r:e} size {size:e} aside {aside:e}: {text}",
                                i % 4 < 2
                            );
                        }
                    }
                }
                let g = |s: &str| count.get(s).copied().unwrap_or(0);
                let side = |kind: &str| {
                    let (rr, rf, fr, ff) = (
                        g(&format!("{kind} right -> right")),
                        g(&format!("{kind} right -> refused")),
                        g(&format!("{kind} refused -> right")),
                        g(&format!("{kind} refused -> refused")),
                    );
                    format!(
                        "{kind}: refuses {} -> {}, lost {rf} gained {fr} (of {})",
                        ff + fr,
                        ff + rf,
                        rr + rf + fr + ff
                    )
                };
                eprintln!(
                    "LV {eps:e} k {k:>5} tilt {tilt:e}  {}  {}  {why:?}",
                    side("own"),
                    side("beside")
                );
            }
        }
    }
}
