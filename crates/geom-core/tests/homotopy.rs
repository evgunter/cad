//! A system followed along the straight way from its witness
//! (`geom_core::homotopy`): the sketches that DESIGN `[sketches]` is for,
//! as equations, against their closed forms; the places where a way has to
//! stop; and what the way decides.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::homotopy::{Refusal, Solution, Structure, System, Witness};
use geom_core::{Bounds, Interval, WorkAllowance};
use test_utils::fuzz;

use crate::sketch_equations::{
    Sketch, bracket, chain, four_bars, incircle, plate, rounded_rectangle, slot, triangle, witness,
};

test_utils::gated_to![
    "crates/geom-core/src/homotopy.rs",
    "crates/geom-core/src/homotopy/",
    "crates/geom-core/tests/sketch_equations/"
];

const ONE: WorkAllowance = WorkAllowance::ONE;

/// `from` followed to the dimensions of `to`, two sketches of one kind.
fn edited(from: &Sketch, to: &Sketch) -> Result<Solution, Refusal> {
    let system = from.system().unwrap();
    system.solve(&witness(from, &from.values()), &to.values(), ONE)
}

/// `solution` is `x` to `within`, and its box holds it but for the
/// rounding of the closed form.
fn is(what: &str, solution: &Solution, x: &[f64], within: f64) {
    assert_eq!(solution.unknowns().len(), x.len());
    for (k, (got, want)) in solution.unknowns().iter().zip(x).enumerate() {
        assert!(
            (got - want).abs() <= within,
            "{what}: unknown {k} is {got}, and {want} is meant"
        );
        let e = solution.enclosure()[k].ends().unwrap();
        assert!(
            e.lo() - within <= *want
                && *want <= e.hi() + within
                && e.lo() <= *got
                && *got <= e.hi(),
            "{what}: unknown {k}, {got} for {want}, is held in {e:?}"
        );
        assert!(e.width() <= within, "{what}: unknown {k} is held in {e:?}");
    }
}

type Edit = (&'static str, f64, Sketch, Sketch, usize);

/// The seven sketches with one dimension edited (the plate's width and
/// height), by 1%, by half and three times, and the most pieces that each
/// may take: what a measured prototype took.
fn edits() -> Vec<Edit> {
    let mut out: Vec<Edit> = Vec::new();
    for (f, most) in [(1.01, 1), (1.5, 8), (3.0, 21)] {
        let kind = |w| rounded_rectangle([w, 60.0, 10.0]);
        out.push(("rounded rectangle", f, kind(100.0), kind(100.0 * f), most));
    }
    for (f, most) in [(1.01, 1), (1.5, 4), (3.0, 12)] {
        let kind = |l| slot([l, 12.0]);
        out.push(("slot", f, kind(60.0), kind(60.0 * f), most));
    }
    for (f, most) in [(1.01, 1), (1.5, 4), (3.0, 11)] {
        let kind = |w| bracket([w, 60.0, 15.0, 8.0]);
        out.push(("bracket", f, kind(80.0), kind(80.0 * f), most));
    }
    for (f, most) in [(1.01, 1), (1.5, 15), (1.0 / 3.0, 18)] {
        let kind = |a| chain([40.0, 12.0, a, 30.0]);
        out.push(("chain", f, kind(1.0), kind(f), most));
    }
    for (f, most) in [(1.01, 1), (1.5, 4), (1.0 / 3.0, 10)] {
        let kind = |s| triangle([50.0, 40.0, s]);
        out.push(("triangle", f, kind(35.0), kind(35.0 * f), most));
        let kind = |s| incircle([50.0, 40.0, s]);
        out.push(("incircle", f, kind(35.0), kind(35.0 * f), most));
    }
    for (f, most) in [(1.01, 1), (1.5, 14), (3.0, 41)] {
        let kind = |f| plate([160.0 * f, 120.0 * f, 10.0, 25.0]);
        out.push(("plate", f, kind(1.0), kind(f), most));
    }
    out
}

#[test]
fn sketches_with_tangent_arcs_follow_their_edits() {
    let these = ["slot", "bracket", "chain"];
    follow_their_edits(3, |name, _| these.contains(&name));
}

#[test]
fn a_rounded_rectangle_follows_its_edits() {
    follow_their_edits(1, |name, _| name == "rounded rectangle");
}

#[test]
fn a_triangle_and_its_incircle_follow_their_edits() {
    follow_their_edits(2, |name, _| matches!(name, "triangle" | "incircle"));
}

#[test]
fn a_plate_of_holes_follows_its_edits() {
    follow_their_edits(1, |name, f| name == "plate" && f < 3.0);
}

#[test]
fn a_plate_of_holes_grows_three_times() {
    follow_their_edits(1, |name, f| name == "plate" && f == 3.0);
}

fn follow_their_edits(kinds: usize, which: impl Fn(&str, f64) -> bool) {
    let edits: Vec<Edit> = edits().into_iter().filter(|e| which(e.0, e.1)).collect();
    let names: std::collections::BTreeSet<&str> = edits.iter().map(|e| e.0).collect();
    assert_eq!(names.len(), kinds);
    for (name, f, from, to, most) in edits {
        let what = format!("{name} ×{f:.2}");
        let solution = edited(&from, &to).unwrap_or_else(|why| panic!("{what}: {why:?}"));
        is(&what, &solution, &to.x, 1e-11 * to.extent());
        assert!(
            solution.pieces() <= most,
            "{what} took {} pieces, not {most}",
            solution.pieces()
        );
    }
}

/// Pieces, tries and time beside each edit, for a person to read.
#[test]
#[ignore = "a measurement: cargo test -p geom-core --release --test all -- --ignored --nocapture homotopy::what_the_edits_take"]
fn what_the_edits_take() {
    for (name, f, from, to, most) in edits() {
        let mut best = f64::INFINITY;
        let mut stated = f64::INFINITY;
        let mut solution = None;
        for _ in 0..5 {
            let clock = std::time::Instant::now();
            let system = from.system().unwrap();
            stated = stated.min(clock.elapsed().as_secs_f64() * 1e6);
            let values = (from.values(), to.values());
            let clock = std::time::Instant::now();
            solution = Some((
                system.solve(&witness(&from, &values.0), &values.1, ONE),
                system.followed(),
            ));
            best = best.min(clock.elapsed().as_secs_f64() * 1e6);
        }
        let (solution, followed) = solution.unwrap();
        match solution {
            Ok(s) => println!(
                "{name:18} x{f:.2}: {followed:3} of {:3} unknowns, {:3} pieces (prototype {most}), {best:7.0} us, stated in {stated:.0} us",
                from.x.len(),
                s.pieces()
            ),
            Err(why) => println!("{name:18} x{f:.2}: {followed} unknowns, {best:.0} us, {why:?}"),
        }
    }
}

/// Sides 50 and 40 on a base that is asked to grow from 60 to 95. At 90
/// the triangle is flat, and there is none past it.
#[test]
fn a_triangle_stops_at_the_base_that_flattens_it() {
    let at = |w| triangle([w, 50.0, 40.0]);
    let drawn = at(60.0);
    let system = drawn.system().unwrap();
    let to = |w: f64| system.solve(&witness(&drawn, &drawn.values()), &at(w).values(), ONE);
    for w in [95.0, 90.0] {
        let Err(Refusal::Stopped { reached, equations }) = to(w) else {
            panic!("a base of {w} should stop: {:?}", to(w));
        };
        // The base's length is the third value: two are fixed coordinates.
        let base = reached.values[2];
        assert!(
            (90.0 - 1e-6..90.0).contains(&base),
            "it stopped at {base}, asked for {w}"
        );
        // Nearly flat, still above.
        assert!(
            reached.unknowns[5] > 0.0 && reached.unknowns[5] < 0.1,
            "{reached:?}"
        );
        // The three lengths, and not what lays the base at the origin.
        assert_eq!(equations, [3, 4, 5]);
    }
    // Short of it, it is above the base, as it was drawn.
    is("a base of 85", &to(85.0).unwrap(), &at(85.0).x, 1e-9);
}

/// Sides 50, 30, 50, 30 with the angle at one corner taken from 20° to
/// −20°. At 0° it is flat, and a parallelogram and a crossed figure both
/// carry on from there.
#[test]
fn a_four_bar_figure_stops_where_it_can_go_on_two_ways() {
    let at = |degrees: f64| four_bars([50.0, 30.0, 50.0, 30.0, degrees * PI / 180.0]);
    let drawn = at(20.0);
    let refused = edited(&drawn, &at(-20.0));
    let Err(Refusal::Stopped { reached, equations }) = refused else {
        panic!("it should stop at 0°: {refused:?}");
    };
    let angle = *reached.values.last().unwrap();
    assert!(angle > 0.0 && angle < 1e-6, "it stopped at {angle} rad");
    // The four bars, all along one line.
    assert_eq!(equations, [3, 4, 5, 6]);
    is("5°", &edited(&drawn, &at(5.0)).unwrap(), &at(5.0).x, 1e-9);
}

/// The unit vector halfway round to a turning one is one of two, opposite
/// each other: `(x + iy)² = c + is`. Said by its angle, one whole turn
/// carries each to the other. Said by its two coordinates, the same end is
/// where it began, and so is the answer.
#[test]
fn which_solution_is_built_is_the_way_s() {
    let by_angle = System::new(2, 1, |s| {
        let (x, y, turn) = (s.unknowns()[0], s.unknowns()[1], s.values()[0]);
        vec![
            x.square() - y.square() - turn.cos(),
            x * y * s.constant(2.0) - turn.sin(),
        ]
    })
    .unwrap();
    let by_coordinates = System::new(2, 2, |s| {
        let (x, y) = (s.unknowns()[0], s.unknowns()[1]);
        vec![
            x.square() - y.square() - s.values()[0],
            x * y * s.constant(2.0) - s.values()[1],
        ]
    })
    .unwrap();
    let from = |values| Witness {
        unknowns: &[1.0, 0.0],
        values,
    };
    let turned = |angle: f64| by_angle.solve(&from(&[0.0]), &[angle], ONE).unwrap();
    is("a turn", &turned(2.0 * PI), &[-1.0, 0.0], 1e-14);
    is("two turns", &turned(4.0 * PI), &[1.0, 0.0], 1e-14);
    is("half a turn", &turned(PI), &[0.0, 1.0], 1e-14);
    is("half a turn back", &turned(-PI), &[0.0, -1.0], 1e-14);
    let still = by_coordinates
        .solve(&from(&[1.0, 0.0]), &[1.0, 0.0], ONE)
        .unwrap();
    is("no way at all", &still, &[1.0, 0.0], 1e-14);
    // Straight through the middle, where the two meet.
    let through = by_coordinates.solve(&from(&[1.0, 0.0]), &[-1.0, 0.0], ONE);
    let Err(Refusal::Stopped { reached, .. }) = through else {
        panic!("the two solutions meet halfway: {through:?}");
    };
    assert!((0.5 - 1e-6..0.5).contains(&reached.share), "{reached:?}");
}

/// The apex of a triangle on the base from (0, 0) to (`w`, 0), at `a` from
/// the one end and `b` from the other.
fn apex() -> System {
    System::new(2, 3, |s| {
        let (x, y) = (s.unknowns()[0], s.unknowns()[1]);
        let [w, a, b] = s.values() else { panic!() };
        vec![
            (x.square() + y.square()).sqrt() - *a,
            ((x - *w).square() + y.square()).sqrt() - *b,
        ]
    })
    .unwrap()
}

/// [`apex`] in closed form, on the given side of the base.
fn apex_at([w, a, b]: [f64; 3], side: f64) -> [f64; 2] {
    let x = (w * w + a * a - b * b) / (2.0 * w);
    [x, side * (a * a - x * x).sqrt()]
}

fn drawn_triangle(rng: &mut fuzz::Rng) -> [f64; 3] {
    let (w, a) = (rng.log_uniform(1.0, 50.0), rng.log_uniform(1.0, 50.0));
    let (least, most) = ((w - a).abs(), w + a);
    [w, a, least + (most - least) * rng.range(0.02, 0.98)]
}

/// **Any drawing with the apex off the base leads to the triangle on the
/// side that it was drawn on**, however far off its lengths were and
/// whatever they become. What the drawing misses goes to nothing in a
/// straight line, so its three lengths go straight to today's, and lengths
/// that make a triangle are a convex set. So no way here may stop.
#[test]
fn a_triangle_is_built_on_the_side_that_it_was_drawn_on() {
    let system = apex();
    let mut rng = fuzz::start("homotopy_apex");
    for _ in 0..fuzz::scaled(25) {
        let (w, values) = (rng.log_uniform(1.0, 50.0), drawn_triangle(&mut rng));
        let side = if rng.below(2) == 0 { 1.0 } else { -1.0 };
        let drawn = [
            w * rng.range(-0.5, 1.5),
            side * w * rng.log_uniform(0.05, 2.0),
        ];
        // What the drawing was accepted at says nothing true of it but `w`.
        let then = [w, rng.range(1.0, 50.0), rng.range(1.0, 50.0)];
        let witness = Witness {
            unknowns: &drawn,
            values: &then,
        };
        let what = format!("{drawn:?} at {then:?}, to {values:?}");
        let solution = system
            .solve(&witness, &values, ONE)
            .unwrap_or_else(|why| panic!("{what}: {why:?}"));
        is(&what, &solution, &apex_at(values, side), 1e-10 * values[1]);
    }
}

/// An edit on which Newton's first steps from the piece's start do not
/// halve, while a wide box about where they are left can be proved.
#[test]
fn an_answer_is_as_good_as_the_arithmetic() {
    let witness = Witness {
        unknowns: &[10.187526495796984, 0.6075808257135423],
        values: &[10.352735122646706, 33.905969244428746, 13.991057691551326],
    };
    let values = [7.187397537108648, 6.970729670217802, 0.923201899923283];
    let solution = apex().solve(&witness, &values, ONE).unwrap();
    is(
        "an unsettled proposal",
        &solution,
        &apex_at(values, 1.0),
        1e-12,
    );
}

/// Over a box of values every member's solution is held, and so is how it
/// moves. A box that the pieces of the way do not hold is refused.
#[test]
fn a_box_of_values_holds_every_member() {
    let system = apex();
    let mut rng = fuzz::start("homotopy_box");
    let hold = |v: &[f64], by: f64| -> Vec<Interval> {
        v.iter()
            .map(|v| Interval::from_bounds(v - by, v + by))
            .collect()
    };
    for _ in 0..fuzz::scaled(12) {
        let (from, to) = (drawn_triangle(&mut rng), drawn_triangle(&mut rng));
        let drawn = apex_at(from, 1.0);
        let witness = Witness {
            unknowns: &drawn,
            values: &from,
        };
        let solution = system.solve(&witness, &to, ONE).unwrap();
        let by = 1e-7;
        let over = solution
            .over(&hold(&to, by))
            .unwrap_or_else(|why| panic!("{from:?} to {to:?}: {why:?}"));
        assert_eq!(over.unknowns(), solution.unknowns());
        let along = [
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        ];
        let rates = over.derivative_enclosure(&hold(&along, 0.0)).unwrap();
        for _ in 0..8 {
            let member = to.map(|v| v + by * rng.range(-1.0, 1.0));
            let [x, y] = apex_at(member, 1.0);
            // x = (w² + a² − b²)/2w, and x² + y² = a².
            let ([w, a, b], [dw, da, db]) = (member, along);
            let dx = ((w - x) * dw + a * da - b * db) / w;
            let dy = (a * da - x * dx) / y;
            for (what, held, exact, scale) in [
                ("x", over.enclosure()[0], x, a),
                ("y", over.enclosure()[1], y, a),
                ("x′", rates[0], dx, a / w + 1.0),
                ("y′", rates[1], dy, a / y * (a / w + 1.0)),
            ] {
                let e = held.ends().unwrap();
                let give = 1e-11 * scale;
                assert!(
                    e.lo() - give <= exact && exact <= e.hi() + give,
                    "{what} at {member:?} of {to:?} from {from:?} is {exact}, outside {e:?}"
                );
            }
        }
        let near = solution.derivative(&along).unwrap();
        for (near, held) in near.iter().zip(&rates) {
            let e = held.ends().unwrap();
            assert!(
                e.lo() <= *near && *near <= e.hi(),
                "{near} is outside {e:?}"
            );
        }
    }
    let (from, to) = ([6.0, 5.0, 5.0], [9.0, 5.0, 5.0]);
    let witness = Witness {
        unknowns: &[3.0, 4.0],
        values: &from,
    };
    let solution = system.solve(&witness, &to, ONE).unwrap();
    // A member of this one is flat.
    let wide = solution.over(&hold(&to, 1.0));
    assert!(matches!(wide, Err(Refusal::TooWide { .. })), "{wide:?}");
}

/// What a combination of equations eliminates every unknown from is said
/// twice, whether it agrees or not, and the refusal names that set alone.
#[test]
fn what_is_said_twice_is_named_without_a_number() {
    let sets = |state: Result<System, Structure>| match state {
        Err(Structure::Repeats(sets)) => sets,
        other => panic!("{other:?}"),
    };
    // x₀ = v₀; x₁ = 3; x₂ − x₀ = v₁; x₂ = v₂.
    let linear = System::new(4, 3, |s| {
        let (x, v) = (s.unknowns(), s.values());
        vec![
            x[0] - v[0],
            x[1] - s.constant(3.0),
            x[2] - x[0] - v[1],
            x[2] - v[2],
        ]
    });
    assert_eq!(sets(linear), [vec![0, 2, 3]]);
    // Tenths and thirds are exact here: 0.1·x + y/3 twice, once times 3.
    let thirds = System::new(2, 0, |s| {
        let (x, y, c) = (s.unknowns()[0], s.unknowns()[1], |c| s.constant(c));
        vec![x * c(0.1) + y / c(3.0), x * (c(0.1) * c(3.0)) + y]
    });
    assert_eq!(sets(thirds), [vec![0, 1]]);
    // A length between two points that others place, once those are put in.
    let length = System::new(3, 2, |s| {
        let (x, v) = (s.unknowns(), s.values());
        let across = (x[1] - x[0]).square() + s.constant(9.0);
        vec![x[0] - v[0], x[1] - v[1], across.sqrt() - s.constant(5.0)]
    });
    assert_eq!(sets(length), [vec![0, 1, 2]]);
}

#[test]
fn a_system_has_as_many_equations_as_unknowns() {
    let mut loose = triangle([50.0, 40.0, 35.0]);
    loose.relations.pop();
    let count = Structure::Count {
        equations: 5,
        unknowns: 6,
    };
    assert_eq!(loose.system().unwrap_err(), count);
}

/// Where the witness is itself a place where solutions meet, or its
/// equations have no value, there is no branch to follow.
#[test]
fn a_witness_that_names_no_branch_refuses() {
    let system = apex();
    let from = |unknowns, values| {
        let witness = Witness { unknowns, values };
        system.solve(&witness, &[8.0, 5.0, 5.0], ONE).unwrap_err()
    };
    let flat = from(&[5.0, 0.0], &[10.0, 5.0, 5.0]);
    assert_eq!(
        flat,
        Refusal::Singular {
            sets: vec![vec![0, 1]]
        }
    );
    let nothing = from(&[0.0, 0.0], &[6.0, 5.0, 5.0]);
    assert_eq!(nothing, Refusal::Undefined { equations: vec![0] });
    assert_eq!(from(&[3.0], &[6.0, 5.0, 5.0]), Refusal::Input);
    assert_eq!(from(&[3.0, f64::NAN], &[6.0, 5.0, 5.0]), Refusal::Input);
}

/// The way is held to where every equation has a value, though it be one
/// that is solved without following anything.
#[test]
fn a_way_out_of_what_has_a_value_stops() {
    let inverse = System::new(1, 1, |s| {
        vec![s.unknowns()[0] - s.constant(1.0) / s.values()[0]]
    })
    .unwrap();
    assert_eq!(inverse.followed(), 0);
    let from = Witness {
        unknowns: &[1.0],
        values: &[1.0],
    };
    is(
        "a quarter",
        &inverse.solve(&from, &[4.0], ONE).unwrap(),
        &[0.25],
        0.0,
    );
    let through = inverse.solve(&from, &[-1.0], ONE);
    let Err(Refusal::Stopped { reached, equations }) = through else {
        panic!("1/v has no value at 0, on the way to −1: {through:?}");
    };
    assert_eq!(equations, [0]);
    assert!(
        reached.values[0] > 0.0 && reached.values[0] < 1e-9,
        "{reached:?}"
    );
    // `x = y` does not cancel what has no value at the end of the way.
    let cancels = System::new(2, 1, |s| {
        let (x, y, v) = (s.unknowns()[0], s.unknowns()[1], s.values()[0]);
        vec![x - y, x - s.constant(1.0) + (x - y) / v]
    })
    .unwrap();
    let from = Witness {
        unknowns: &[1.0, 1.0],
        values: &[1.0],
    };
    let at_nothing = cancels.solve(&from, &[0.0], ONE);
    assert!(
        matches!(&at_nothing, Err(Refusal::Stopped { equations, .. }) if equations == &[1]),
        "{at_nothing:?}"
    );
}

/// The same call gives the same bits. Equations in another order are
/// promised the same solution and not the same bits. A sketch a power of
/// two larger takes the same pieces, since no constant is a length.
#[test]
fn what_is_promised_of_the_bits() {
    let bits = |s: &Solution| -> Vec<(u64, u64, u64)> {
        let ends = s.enclosure().iter().map(|e| e.ends().unwrap().pair());
        s.unknowns()
            .iter()
            .zip(ends)
            .map(|(x, (lo, hi))| (x.to_bits(), lo.to_bits(), hi.to_bits()))
            .collect()
    };
    let (from, to) = (
        chain([40.0, 12.0, 1.0, 30.0]),
        chain([40.0, 12.0, 1.5, 30.0]),
    );
    let once = edited(&from, &to).unwrap();
    assert_eq!(bits(&once), bits(&edited(&from, &to).unwrap()));

    let turned = |s: &Sketch| Sketch {
        x: s.x.clone(),
        relations: s.relations.iter().rev().copied().collect(),
    };
    let other = edited(&turned(&from), &turned(&to)).unwrap();
    for (a, b) in once.enclosure().iter().zip(other.enclosure()) {
        let (a, b) = (a.ends().unwrap(), b.ends().unwrap());
        assert!(
            a.lo() <= b.hi() && b.lo() <= a.hi(),
            "{a:?} and {b:?} hold no one solution"
        );
    }

    let sized = |k: f64| {
        let at = |w: f64| triangle([w * k, 50.0 * k, 40.0 * k]);
        edited(&at(60.0), &at(85.0)).unwrap()
    };
    let (one, small) = (sized(1.0), sized(2f64.powi(-20)));
    assert_eq!(one.pieces(), small.pieces());
    let larger: Vec<f64> = small.unknowns().iter().map(|x| x * 2f64.powi(20)).collect();
    assert_eq!(one.unknowns(), larger);
}
