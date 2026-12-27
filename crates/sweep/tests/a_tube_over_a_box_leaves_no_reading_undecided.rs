//! **A tube's finish decides every question over a box**: a solid bend
//! and a hollow one from their intent parameters
//! ([`sweep::tube_along_arc`]), one parameter boxed, built and finished at
//! the box scalars, log no undecided reading, so a drive's leaf rests on
//! none.
//!
//! What the rows hold is the point-in-face walk of an aimed ray on a torus
//! wall. It crosses each edge's circle with its leg's plane, and reads the
//! run from each crossing to the edge's ends
//! (`geom_brep::curve_face::carrier_distance`), whose answer is the end's:
//! the crossing's own height above the plane is zero by construction and
//! wide over a box. It then reads which of a meridian plane's two circles
//! a crossing lies on by its side of the axis
//! (`geom_brep::curve_pair::on_surface`), which over a box also decides
//! whether the walk's first ray answers at all.
//!
//! The door itself refuses these tubes from about `± 3e-5` on either
//! radius (`geom_brep::ChartIncidence::Torus`), so no wider box reaches a
//! finish. The real width is held by the reading's own row,
//! `geom_brep`'s `end_rule_rows::a_run_with_an_end_off_the_surface_asks_nothing_of_its_root_over_a_box`,
//! and by the turned pin below.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use geom_core::k_stats;
use geom_core::sym::with_session_rules;
use geom_core::{
    Decide, Interval, ParamSymbol, Point2, Real, RigidMotion, Sym, SymBudget, SymRules, Tol,
    UnitVec3,
};
use profile::{Profile, RawLoop, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, TubeWindow, extrude, tube_along_arc, tube_along_arc_hollow};

type Boxed = Sym<Interval>;

/// The undecided readings of `work`, by predicate.
fn undecided<R>(work: impl FnOnce() -> R) -> (R, BTreeMap<geom_core::Predicate, usize>) {
    let (out, record) = k_stats::detached(work);
    let mut by_name = BTreeMap::new();
    for escalation in &record.recorded().escalations {
        *by_name.entry(escalation.predicate()).or_default() += 1;
    }
    (out, by_name)
}

fn boxed(name: &str, c: f64, h: f64) -> Boxed {
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(c - h, c + h),
        c - h,
        c + h,
    )
}

fn in_session(work: impl FnOnce()) {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), work);
}

/// A bend of major radius 2 and tube radius 0.5, each parameter through
/// `of` by its name; hollow, a wall of 0.125 over 1.5 radians, solid over
/// one. Built, finished, and nothing left undecided. Answers which attempt
/// of the side reader's (each face's aimed ray in turn, then the volume)
/// read the body's side.
fn a_bend_decides<T: Decide + topo::AtRestPolicy>(
    what: &str,
    hollow: bool,
    of: &dyn Fn(&str, f64) -> T,
) -> Vec<usize> {
    let tol = Tol::witness();
    let watch = k_stats::door_watch::watch();
    let ((), left) = undecided(|| {
        let frame = RigidMotion::identity();
        let window = TubeWindow::Arc {
            t0: of("t0", 0.0),
            t1: of("t1", if hollow { 1.5 } else { 1.0 }),
        };
        let (major, minor) = (of("major", 2.0), of("minor", 0.5));
        let tube = if hollow {
            tube_along_arc_hollow(frame, major, window, minor, of("wall", 0.125), tol)
        } else {
            tube_along_arc(frame, major, window, minor, tol)
        };
        let leaf = tube.unwrap_or_else(|e| panic!("{what}: the door refuses {e:?}"));
        topo::take::<T>(&Arc::new(leaf.body), tol)
            .unwrap_or_else(|e| panic!("{what}: the finish refuses {e:?}"));
    });
    let answered = watch.finish();
    assert!(left.is_empty(), "{what}: {left:?}");
    answered
        .iter()
        .filter(|a| a.name == topo::SideAtInfinityRead::Side.erased())
        .map(|a| a.at)
        .collect()
}

/// A sixteenth of `ε`, at which main's drives certify these bodies.
fn narrow() -> f64 {
    Tol::witness().eps() / 16.0
}

/// **At `Interval`, `± ε/16` on any one parameter**, solid and hollow.
/// Red with a run's two ends read on the open frame as the parameter
/// runs: 32 undecided readings on the solid bend and 48 on the hollow.
#[test]
fn a_bend_decides_at_interval() {
    let h = narrow();
    for (which, hollow) in [
        ("minor", false),
        ("major", false),
        ("t1", false),
        ("wall", true),
    ] {
        a_bend_decides(&format!("Interval, {which}"), hollow, &|name, c| {
            if name == which {
                Interval::from_bounds(c - h, c + h)
            } else {
                Interval::from_f64(c)
            }
        });
    }
}

fn a_bend_decides_at_sym(which: &str, h: f64, hollow: bool) {
    in_session(|| {
        let side = a_bend_decides(
            &format!("Sym<Interval>, {which} ± {h:e}"),
            hollow,
            &|name, c| {
                if name == which {
                    boxed(name, c, h)
                } else {
                    Boxed::from_f64(c)
                }
            },
        );
        assert_eq!(
            side,
            [0],
            "{which} ± {h:e}: the first aimed ray reads the side"
        );
    });
}

/// **At `Sym<Interval>`, `± ε/16` on the tube's radius**: a drive's leaf.
#[test]
fn a_bend_decides_at_sym_at_a_sixteenth_of_eps() {
    a_bend_decides_at_sym("minor", narrow(), false);
}

/// Whether the door builds a bend over a box of microns: its own chart
/// incidence is second order in the box, `5e-12` at `± 1e-6`, which an ε
/// under `1e-9` does not decide (`geom_brep::ChartIncidence::Torus`), so no
/// finish is reached there and the row stands down.
fn the_door_builds_over_microns() -> bool {
    let builds = Tol::witness().eps() >= 1e-9;
    if !builds {
        test_utils::vacuity::stood_down(
            "ε below 1e-9",
            "the tube door refuses a box of microns, before any finish (`geom_brep::ChartIncidence::Torus`)",
        );
    }
    builds
}

/// **At `± 1e-6` on the tube's radius and on the major radius.**
#[test]
fn a_bend_decides_at_sym_at_a_micron() {
    // Pinned red at the default ε since PR 11092 asked a torus region to
    // be claimed once: at `Sym<Interval>` over a micron of the major radius
    // the finish refuses `VolumeUncomputable`, its margin from 0 to 1.1e-6
    // (`work/scalar/the-tubes-bend-over-a-micron-refuses-its-volume-at-sym-since-pr-11092.md`).
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[1e-9],
        "a bend decides at sym at a micron",
        &[
            "Sym<Interval>, major ± 1e-6: the finish refuses NotFinished { findings: [VolumeUncomputable",
        ],
        a_bend_decides_at_sym_at_a_micron_row,
    );
}

/// The row [`a_bend_decides_at_sym_at_a_micron`] runs, under its pin.
fn a_bend_decides_at_sym_at_a_micron_row() {
    if !the_door_builds_over_microns() {
        return;
    }
    a_bend_decides_at_sym("minor", 1e-6, false);
    a_bend_decides_at_sym("major", 1e-6, false);
}

/// **At `± 1e-5` on the tube's radius**, near the widest the door builds,
/// where the walk's first ray must still answer. Red with a crossing's
/// circle read by its distance from the circle: that zero is wide enough
/// here to set every path of every ray aside, and the side is the
/// volume's (attempt 4, after the bend's four faces), with nothing on the
/// record to say so.
#[test]
fn a_bend_decides_at_sym_at_ten_microns() {
    if !the_door_builds_over_microns() {
        return;
    }
    a_bend_decides_at_sym("minor", 1e-5, false);
}

/// **A hollow bend, `± ε/16` on its wall.**
#[test]
fn a_hollow_bend_decides_at_sym() {
    a_bend_decides_at_sym("wall", narrow(), true);
}

/// **A pin turned an eighth of a turn about x beside a cube one of whose
/// edges crosses it, its radius `0.5 ± 1e-4`**: gathered with the cube, the
/// census asks each cell's points against the pin's caps, and no run of
/// the pin's rim is left undecided. Red with a run's two ends read on the
/// open frame as the parameter runs. The census's other readings of this pair are not this row's.
#[test]
fn a_turned_pins_rim_runs_decide_over_its_radius() {
    let tol = Tol::witness();
    in_session(|| {
        let c = Boxed::from_f64;
        let r = boxed("pin", 0.5, 1e-4);
        let turn = RigidMotion::rotation(UnitVec3::exact_x(), c(core::f64::consts::FRAC_PI_4))
            .expect("a turn about x");
        let rim = RawLoop::new([(
            Point2::new(r, c(0.0)),
            profile::Segment::Arc(geom_core::Arc2 {
                centre: Point2::new(c(0.0), c(0.0)),
                radius: r,
                sweep: c(core::f64::consts::TAU),
            }),
        )]);
        let profile = Profile::new(SketchPlane::from_frame(turn), vec![rim])
            .validate(tol)
            .expect("the disc validates");
        let along = Extrusion::straight(c(2.0), ExtrudeSide::Along);
        let pin = extrude(&profile, along, tol).expect("the pin builds").body;
        let pin = topo::take::<Boxed>(&Arc::new(pin), tol).expect("the pin finishes");
        // The pin's axis runs `(0, −sin, cos)`; the cube's edge along z
        // passes `0.3` from it beside the pin's middle.
        let (y, z) = (
            -core::f64::consts::FRAC_1_SQRT_2,
            core::f64::consts::FRAC_1_SQRT_2,
        );
        let cube =
            sweep::test_support::brick::<Boxed>((0.3, 1.3), (y, y + 1.0), (z - 0.5, z + 0.5), tol);
        let cube = topo::finish(topo::Built::of(cube), tol).expect("the cube finishes");
        let (gate, left) = undecided(|| {
            let mut both = topo::Assembled::<Boxed>::new();
            both.graft_finished(&pin, None, tol)
                .expect("the pin grafts");
            both.graft_finished(&cube, None, tol)
                .expect("the cube grafts");
            topo::finish_assembled(both, tol).map(|_| ())
        });
        let runs: Vec<_> = left
            .iter()
            .filter(|&(&name, _)| {
                <geom_brep::EndRunRead as geom_core::decision::Decision>::of(name).is_some()
            })
            .collect();
        assert!(runs.is_empty(), "gate {:?}: {left:?}", gate.is_ok());
    });
}

/// **A bend's torus faces turned are counted over a box too**: the two claim
/// the torus twice, their claims read by the closed form that measures them.
/// The sound bend at `± 1e-6` on its major radius is
/// [`a_bend_decides_at_sym_at_a_micron`]'s.
#[test]
fn a_bend_whose_torus_faces_are_turned_is_counted_over_a_box() {
    if !the_door_builds_over_microns() {
        return;
    }
    let tol = Tol::witness();
    in_session(|| {
        let window = TubeWindow::Arc {
            t0: Boxed::from_f64(0.0),
            t1: Boxed::from_f64(1.0),
        };
        let major = boxed("major", 2.0, 1e-6);
        let minor = Boxed::from_f64(0.5);
        let bend = tube_along_arc(RigidMotion::identity(), major, window, minor, tol).unwrap();
        let faces: Vec<_> = bend
            .body
            .faces()
            .map(|(f, _)| f)
            .filter(|&f| matches!(bend.body.face_surface(f), Ok(geom::Surface::Torus { .. })))
            .collect();
        assert_eq!(faces.len(), 2);
        let turned = faces.iter().fold(bend.body.into_body(), |b, &f| {
            b.flipped_face_sense_for_tests(f, tol).unwrap()
        });
        let found = topo::validate_geometric(&turned, tol).unwrap_err();
        let twice = topo::ValidationError::SeamRegionOvercovered {
            face: faces[0],
            times: 2,
        };
        assert!(found.contains(&twice), "{found:?}");
    });
}
