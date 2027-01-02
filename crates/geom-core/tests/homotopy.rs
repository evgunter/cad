//! A system followed along the straight way from its witness
//! (`geom_core::homotopy`): the sketches that DESIGN `[sketches]` is for,
//! as equations, against their closed forms; the places where a way has to
//! stop; and what the way decides.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::homotopy::{
    Cause, Found, NotHeld, Refusal, Solution, Start, Structure, System, Term,
};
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
    for (k, (found, want)) in solution.unknowns().iter().zip(x).enumerate() {
        let got = found.value;
        assert!(
            (got - want).abs() <= within,
            "{what}: unknown {k} is {got}, and {want} is meant"
        );
        let e = found.enclosure().ends().unwrap();
        let give = 0.1 * within;
        assert!(
            e.lo() - give <= *want && *want <= e.hi() + give && e.lo() <= got && got <= e.hi(),
            "{what}: unknown {k}, {got} for {want}, is held in {e:?}"
        );
        assert!(e.width() <= within, "{what}: unknown {k} is held in {e:?}");
    }
}

fn depends(sets: &[&[usize]]) -> Cause {
    Cause::Found {
        lost: Vec::new(),
        dependent: sets.iter().map(|s| s.to_vec()).collect(),
    }
}
fn loses(lost: &[usize]) -> Cause {
    Cause::Found {
        lost: lost.to_vec(),
        dependent: Vec::new(),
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
        let Err(Refusal::Stopped { reached, cause }) = to(w) else {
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
            reached.unknowns[5].value > 0.0 && reached.unknowns[5].value < 0.1,
            "{reached:?}"
        );
        // The three lengths, and not what lays the base at the origin.
        assert_eq!(cause, depends(&[&[3, 4, 5]]));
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
    let Err(Refusal::Stopped { reached, cause }) = refused else {
        panic!("it should stop at 0°: {refused:?}");
    };
    let angle = *reached.values.last().unwrap();
    assert!(angle > 0.0 && angle < 1e-6, "it stopped at {angle} rad");
    // The four bars, all along one line.
    assert_eq!(cause, depends(&[&[3, 4, 5, 6]]));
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
    let from = |values| Start {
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
    let Err(Refusal::Stopped { reached, cause }) = through else {
        panic!("the two solutions meet halfway: {through:?}");
    };
    // Each loses its gradient, and by itself.
    assert_eq!(cause, depends(&[&[0], &[1]]));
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
        let witness = Start {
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
    let witness = Start {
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
        let witness = Start {
            unknowns: &drawn,
            values: &from,
        };
        let solution = system.solve(&witness, &to, ONE).unwrap();
        let by = 1e-7;
        let over = solution
            .over(&hold(&to, by))
            .unwrap_or_else(|why| panic!("{from:?} to {to:?}: {why:?}"));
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
                ("x", over.unknowns()[0], x, a),
                ("y", over.unknowns()[1], y, a),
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
    // Here a piece is so long that it holds the one way and no wider box.
    let from = [2.840996506467838, 6.0568783952790755, 3.8291258857246815];
    let to = [1.4343612195893054, 5.168432677611597, 4.6434017053741865];
    let start = Start {
        unknowns: &apex_at(from, 1.0),
        values: &from,
    };
    let solution = system.solve(&start, &to, ONE).unwrap();
    assert!(solution.over(&hold(&to, 1e-7)).is_ok());
    let (from, to) = ([6.0, 5.0, 5.0], [9.0, 5.0, 5.0]);
    let witness = Start {
        unknowns: &[3.0, 4.0],
        values: &from,
    };
    let solution = system.solve(&witness, &to, ONE).unwrap();
    // A member of this one is flat.
    let wide = solution.over(&hold(&to, 1.0));
    assert!(matches!(wide, Err(NotHeld::TooWide { .. })), "{wide:?}");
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
        let witness = Start { unknowns, values };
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
    let from = Start {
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
    let Err(Refusal::Stopped { reached, cause }) = through else {
        panic!("1/v has no value at 0, on the way to −1: {through:?}");
    };
    assert_eq!(cause, loses(&[0]));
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
    let from = Start {
        unknowns: &[1.0, 1.0],
        values: &[1.0],
    };
    let at_nothing = cancels.solve(&from, &[0.0], ONE);
    assert!(
        matches!(&at_nothing, Err(Refusal::Stopped { cause, .. }) if *cause == loses(&[1])),
        "{at_nothing:?}"
    );
}

/// The same call gives the same bits. Equations in another order are
/// promised the same solution and not the same bits. A sketch a power of
/// two larger takes the same pieces, since no constant is a length.
#[test]
fn what_is_promised_of_the_bits() {
    let bits = |s: &Solution| -> Vec<(u64, u64)> {
        let one = |f: &Found| (f.value.to_bits(), f.within.to_bits());
        s.unknowns().iter().map(one).collect()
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
    for (a, b) in once.unknowns().iter().zip(other.unknowns()) {
        let [a, b] = [a, b].map(|f| f.enclosure().ends().unwrap());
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
    for (one, small) in one.unknowns().iter().zip(small.unknowns()) {
        assert_eq!(one.value, small.value * 2f64.powi(20));
        assert_eq!(one.within, small.within * 2f64.powi(20));
    }
}

fn within(lo: f64, hi: f64) -> Interval {
    Interval::from_bounds(lo, hi)
}

fn length<'g>(x: Term<'g>, y: Term<'g>) -> Term<'g> {
    (x.square() + y.square()).sqrt()
}

/// The two lengths that place an apex over a base `w`, 50 and 40 long.
fn flattening<'g>(
    s: &geom_core::homotopy::Scope<'g>,
    x: Term<'g>,
    y: Term<'g>,
    w: Term<'g>,
) -> [Term<'g>; 2] {
    [
        length(x, y) - s.constant(50.0),
        length(x - w, y) - s.constant(40.0),
    ]
}
/// The apex at a base of 50.
const OVER_50: [f64; 2] = [34.0, 36.660_605_559_646_72];

/// **Equations that all but repeat each other** leave their unknowns loose.
/// Each number says so, whatever the coefficients, and the exact answer is
/// within what it says. `y = (v₁ − v₀)/e` here, and `x = v₀ − y`.
#[test]
fn a_loose_answer_says_how_loose_it_is() {
    let mut last = 0.0;
    for k in [10, 20, 30, 40] {
        // What `1 + e` rounds to is the coefficient, and `e` what is over 1.
        let e = (1.0 + 0.7 * 2f64.powi(-k)) - 1.0;
        // Each as constants, which are eliminated, and as a value, which is
        // followed.
        let eliminated = System::new(2, 2, |s| {
            let ([x, y], v) = (s.unknowns(), s.values()) else {
                panic!()
            };
            vec![*x + *y - v[0], *x + *y * s.constant(1.0 + e) - v[1]]
        });
        let followed = System::new(2, 3, |s| {
            let ([x, y], v) = (s.unknowns(), s.values()) else {
                panic!()
            };
            vec![*x + *y - v[0], *x + *y * v[2] - v[1]]
        });
        let ends = [
            vec![2.0, 2.0 + e, 1.0 + e],
            vec![3.3, 3.3 + 2.2 * e, 1.0 + e],
        ];
        // The difference is exact.
        let y = (ends[1][1] - ends[1][0]) / e;
        for (system, n) in [(eliminated.unwrap(), 2), (followed.unwrap(), 3)] {
            let start = Start {
                unknowns: &[1.0, 1.0],
                values: &ends[0][..n],
            };
            let solution = system.solve(&start, &ends[1][..n], ONE).unwrap();
            for (found, exact) in solution.unknowns().iter().zip([3.3 - y, y]) {
                assert!(
                    (found.value - exact).abs() <= found.within + 1e-15,
                    "{e}: {found:?} for {exact}"
                );
                assert!(found.within <= 64.0 * f64::EPSILON / e, "{e}: {found:?}");
            }
            assert_eq!(solution.loosened_by(1), [0, 1]);
            if n == 3 {
                let looser = solution.unknowns()[1].within;
                assert!(looser > last, "{e}: {looser} after {last}");
                last = looser;
            }
        }
    }
    // What two loose numbers add up to can be known to the last digit:
    // `c = a + b`, `c² = v₀`, `a·v₁ + b = v₂`.
    let sum = System::new(3, 3, |s| {
        let ([c, a, b], v) = (s.unknowns(), s.values()) else {
            panic!()
        };
        vec![*c - *a - *b, c.square() - v[0], *a * v[1] + *b - v[2]]
    })
    .unwrap();
    let near = 1.0 + 0.7e-2;
    let start = Start {
        unknowns: &[2.0, 1.0, 1.0],
        values: &[4.0, near, 1.0 + near],
    };
    let solution = sum
        .solve(&start, &[5.0, near, 1.2 * near + 5f64.sqrt() - 1.2], ONE)
        .unwrap();
    let [c, a, _] = solution.unknowns() else {
        panic!()
    };
    assert!(
        c.within < 1e-15 && (c.value - 5f64.sqrt()).abs() < 1e-15,
        "{c:?}"
    );
    assert!(a.within > 1e-14 && a.within < 1e-11, "{a:?}");
    // Tenths that say it twice as they are written, and not as an `f64`
    // holds them.
    let tenths = System::new(2, 2, |s| {
        let ([x, y], v) = (s.unknowns(), s.values()) else {
            panic!()
        };
        let c = |c| s.constant(c);
        vec![*x + *y * c(3.0) - v[0], *x * c(0.1) + *y * c(0.3) - v[1]]
    })
    .unwrap();
    let start = Start {
        unknowns: &[1.0, 1.0],
        values: &[4.0, 0.4],
    };
    let solution = tenths.solve(&start, &[8.0, 0.8], ONE).unwrap();
    let [x, y] = solution.unknowns() else {
        panic!()
    };
    assert!(
        (x.value + 3.0 * y.value - 8.0).abs() < 1e-12,
        "{x:?} and {y:?} miss the first"
    );
    assert!(
        (0.1 * x.value + 0.3 * y.value - 0.8).abs() < 1e-12,
        "{x:?} and {y:?} miss the second"
    );
    assert!(x.within > 1.0, "{x:?} is anywhere on a line");
    assert_eq!(solution.loosened_by(0), [0, 1]);
}

/// `k·x + 2y = v`, `x² + y² = 4`, in every order of the unknowns and with
/// `x` told in other units: the elimination solves for what counts.
#[test]
fn a_small_coefficient_costs_no_digit_and_no_piece() {
    for k in [1.0f64, 1e-3, 1e-6, 1e-9, 1e-12] {
        for unit in [1.0, 2f64.powi(30), 2f64.powi(-30)] {
            for flip in [false, true] {
                let system = System::new(2, 1, |s| {
                    let (mut x, mut y) = (s.unknowns()[0], s.unknowns()[1]);
                    if flip {
                        (x, y) = (y, x);
                    }
                    let c = |c| s.constant(c);
                    vec![
                        x * c(k * unit) + y * c(2.0) - s.values()[0],
                        (x * c(unit)).square() + y.square() - c(4.0),
                    ]
                })
                .unwrap();
                let x = 3.75f64.sqrt();
                let order = |x: f64, y: f64| if flip { [y, x / unit] } else { [x / unit, y] };
                let v: f64 = k * x + 1.0;
                let start = Start {
                    unknowns: &order(x, 0.5),
                    values: &[v],
                };
                let solution = system.solve(&start, &[v + 0.3], ONE).unwrap();
                // y = (v − k·x)/2, so (4 + k²)·x² − 2k·v·x + v² − 16 = 0.
                let v = v + 0.3;
                let x: f64 = (k * v + (k * k * v * v - (4.0 + k * k) * (v * v - 16.0)).sqrt())
                    / (4.0 + k * k);
                let want = order(x, (v - k * x) / 2.0);
                let what = format!("k = {k}, unit {unit}, flipped {flip}");
                assert_eq!(solution.pieces(), 1, "{what}");
                for (found, want) in solution.unknowns().iter().zip(want) {
                    assert!(
                        (found.value - want).abs() <= 1e-14 * want.abs(),
                        "{what}: {found:?} for {want}"
                    );
                    assert!(found.within <= 1e-14 * want.abs(), "{what}: {found:?}");
                }
            }
        }
    }
}

/// A direction told by its cosine hardly moves it near the line, and each
/// piece there is short. The allowed work covers a point 0.2° off.
#[test]
fn a_cosine_is_followed_close_to_its_line() {
    let system = System::new(2, 2, |s| {
        let ([x, y], [height, cosine]) = (s.unknowns(), s.values()) else {
            panic!()
        };
        vec![*y - *height, *x / length(*x, *y) - *cosine]
    })
    .unwrap();
    let (x, y) = (-312.877, -2.461);
    let start = Start {
        unknowns: &[x, y],
        values: &[y, x / (x * x + y * y).sqrt()],
    };
    let to = [-1.7, start.values[1]];
    let solution = system.solve(&start, &to, ONE).unwrap();
    let x = &solution.unknowns()[0];
    assert!((x.value - -1.7 * 312.877 / 2.461).abs() < 1e-8, "{x:?}");
}

/// What a refusal names is what goes wrong, whatever stands beside it and
/// in whatever units.
#[test]
fn a_refusal_names_what_goes_wrong_and_no_bystander() {
    let cause =
        |system: Result<System, Structure>, unknowns: &[f64], values: &[f64], to: &[f64]| {
            let ended = system.unwrap().solve(&Start { unknowns, values }, to, ONE);
            match ended {
                Err(Refusal::Stopped { cause, .. }) => cause,
                other => panic!("{other:?}"),
            }
        };
    // A length goes to nothing as its unknowns do, beside `z² = w`.
    let beside = System::new(3, 2, |s| {
        let (x, v) = (s.unknowns(), s.values());
        vec![x[0] - x[1], length(x[0], x[1]) - v[0], x[2].square() - v[1]]
    });
    let root = 2f64.sqrt();
    assert_eq!(
        cause(beside, &[1.0, 1.0, 2.0], &[root, 4.0], &[-1.0, 5.0]),
        loses(&[1])
    );
    // One gradient goes to nothing: `x² + y² = v`, beside `z² = 4` and
    // `3x = yz`.
    let gradient = System::new(3, 1, |s| {
        let (x, c) = (s.unknowns(), |c| s.constant(c));
        vec![
            x[2].square() - c(4.0),
            x[0].square() + x[1].square() - s.values()[0],
            x[0] * c(3.0) - x[1] * x[2],
        ]
    });
    let y = (9.0f64 / 13.0).sqrt();
    assert_eq!(
        cause(gradient, &[y * 2.0 / 3.0, y, 2.0], &[1.0], &[-1.0]),
        depends(&[&[1]])
    );
    // A triangle flattens beside a regular pair joined by a short lever, in
    // units far apart.
    for lever in [1e-3, 1e-6, 1e-13] {
        for unit in [1e-6, 1e9] {
            let system = System::new(4, 3, |s| {
                let (x, v, c) = (s.unknowns(), s.values(), |c| s.constant(c));
                let [a, b] = flattening(s, x[0], x[1], v[0]);
                let short = x[2] - v[1] - c(lever) * x[3].sin();
                vec![a, b, short * c(unit), x[2].square() - v[2]]
            });
            let p = 1.0 + lever * 0.5f64.sin();
            let from = [34.0, OVER_50[1], p, 0.5];
            let named = cause(system, &from, &[50.0, 1.0, p * p], &[95.0, 1.0, p * p]);
            assert_eq!(named, depends(&[&[0, 1]]), "lever {lever}, unit {unit}");
        }
    }
    // A triangle flattens beside `1/v`, which moves a long way over the
    // whole way and quickly at its end, and before a point that hangs from
    // the apex.
    let hangs = System::new(4, 2, |s| {
        let (x, v, c) = (s.unknowns(), s.values(), |c| s.constant(c));
        let [a, b] = flattening(s, x[0], x[1], v[0]);
        let from_apex = x[0] * c(1000.0) + x[1] * c(777.0) - x[3].square() * x[3];
        vec![x[2] * v[1] - c(1.0), a, from_apex, b]
    });
    let p = (34.0 * 1000.0 + OVER_50[1] * 777.0).cbrt();
    let from = [34.0, OVER_50[1], 1.0, p];
    let named = cause(hangs, &from, &[50.0, 1.0], &[95.0, -0.1]);
    assert_eq!(named, depends(&[&[1, 3]]));
    // The wall is next to the witness, as the way asked for is so long,
    // and `w` starts at 0 beside it: `w = v₁`, `z² + w² = 25`.
    for long in [1e7, 1e8, 1e10] {
        let system = System::new(4, 2, |s| {
            let (x, v, c) = (s.unknowns(), s.values(), |c| s.constant(c));
            let [a, b] = flattening(s, x[0], x[1], v[0]);
            let (w, z) = (x[2], x[3]);
            vec![a, b, z.square() + w.square() - c(25.0), w - v[1]]
        });
        let from = [34.0, OVER_50[1], 0.0, 5.0];
        let to = [long, 2.0 * (long - 50.0) / 40.0];
        let named = cause(system, &from, &[50.0, 0.0], &to);
        assert_eq!(named, depends(&[&[0, 1]]), "a way to {long}");
    }
    // Two triangles flatten at once, and each is a set of its own.
    let twice = System::new(4, 1, |s| {
        let (x, w) = (s.unknowns(), s.values()[0]);
        let [a, b] = flattening(s, x[0], x[1], w);
        let [c, d] = flattening(s, x[2], x[3], w);
        vec![a, c, b, d]
    });
    let [x, y] = OVER_50;
    assert_eq!(
        cause(twice, &[x, y, x, -y], &[50.0], &[95.0]),
        depends(&[&[0, 2], &[1, 3]])
    );
}

/// Where nothing can be told nobody is named. The value here goes further
/// than an `f64` holds, from a witness with nothing wrong with it.
#[test]
fn a_refusal_that_cannot_tell_says_so() {
    let square = System::new(1, 1, |s| vec![s.unknowns()[0].square() - s.values()[0]]).unwrap();
    let start = Start {
        unknowns: &[1.0],
        values: &[-1.7e308],
    };
    let ended = square.solve(&start, &[1.7e308], ONE);
    assert!(
        matches!(
            &ended,
            Err(Refusal::Stopped {
                cause: Cause::Unclear,
                ..
            })
        ),
        "{ended:?}"
    );
}

/// The proof holds what the elimination cancelled, where the equations as
/// they were stated would have no value over the box: `x₂ = √(x₁ − x₀)`
/// with `x₁ = x₀ + 1`.
#[test]
fn what_cancels_exactly_is_held_far_away_and_over_a_wide_box() {
    let system = System::new(3, 2, |s| {
        let (x, v) = (s.unknowns(), s.values());
        vec![x[0] - v[0], x[1] - x[0] - v[1], x[2] - (x[1] - x[0]).sqrt()]
    })
    .unwrap();
    let start = Start {
        unknowns: &[0.0, 1.0, 1.0],
        values: &[0.0, 1.0],
    };
    let far = system.solve(&start, &[1e17, 1.0], ONE).unwrap();
    is("far away", &far, &[1e17, 1e17, 1.0], 64.0);
    assert!((far.unknowns()[2].value - 1.0).abs() < 1e-15, "{far:?}");
    let near = system.solve(&start, &[1.0, 1.0], ONE).unwrap();
    let over = near.over(&[within(0.0, 2.0), within(1.0, 1.0)]).unwrap();
    let held: Vec<(f64, f64)> = over
        .unknowns()
        .iter()
        .map(|e| e.ends().unwrap().pair())
        .collect();
    assert_eq!(held[..2], [(0.0, 2.0), (1.0, 3.0)]);
    assert!(held[2].0 <= 1.0 && 1.0 <= held[2].1 && held[2].1 - held[2].0 < 1e-15);
}

/// `x₀ = v₀`, `x₁ = x₀ + v₁²`, `x₂² = x₁`: an eliminated unknown moves with
/// a value of its own as well as with what it is put in terms of. And over
/// a box, everything is of the box's members, though the answer is at
/// other values.
#[test]
fn a_derivative_is_of_the_values_that_were_asked() {
    let system = System::new(3, 2, |s| {
        let (x, v) = (s.unknowns(), s.values());
        vec![
            x[0] - v[0],
            x[1] - x[0] - v[1].square(),
            x[2].square() - x[1],
        ]
    })
    .unwrap();
    let start = Start {
        unknowns: &[1.0, 5.0, 5f64.sqrt()],
        values: &[1.0, 2.0],
    };
    let solution = system.solve(&start, &[3.0, 2.5], ONE).unwrap();
    let along = [1.0, 0.5];
    let at = |[a, b]: [f64; 2]| {
        let square = 1.0 + 2.0 * b * 0.5;
        [1.0, square, square / (2.0 * (a + b * b).sqrt())]
    };
    let near = solution.derivative(&along).unwrap();
    let held = solution
        .derivative_enclosure(&along.map(|a| within(a, a)))
        .unwrap();
    for ((near, held), want) in near.iter().zip(&held).zip(at([3.0, 2.5])) {
        let e = held.ends().unwrap();
        assert!((near - want).abs() < 1e-14 && e.lo() <= *near && *near <= e.hi());
        assert!(e.width() < 1e-13, "{e:?}");
    }
    let over = solution
        .over(&[within(3.1, 3.1001), within(2.6, 2.6001)])
        .unwrap();
    let held = over
        .derivative_enclosure(&along.map(|a| within(a, a)))
        .unwrap();
    for member in [[3.1f64, 2.6], [3.1001, 2.6001]] {
        let x1 = member[0] + member[1] * member[1];
        for (e, x) in over.unknowns().iter().zip([member[0], x1, x1.sqrt()]) {
            let e = e.ends().unwrap();
            assert!(e.lo() <= x + 1e-15 && x - 1e-15 <= e.hi(), "{x} in {e:?}");
        }
        for (e, d) in held.iter().zip(at(member)) {
            let e = e.ends().unwrap();
            assert!(e.lo() <= d + 1e-15 && d - 1e-15 <= e.hi(), "{d} in {e:?}");
        }
    }
    for bad in [within(f64::NAN, 1.0), within(0.0, f64::INFINITY)] {
        assert_eq!(
            solution.over(&[within(3.0, 3.0), bad]).unwrap_err(),
            NotHeld::Input
        );
    }
    assert_eq!(
        solution.over(&[within(3.0, 3.0)]).unwrap_err(),
        NotHeld::Input
    );
}

/// No input panics: any numbers, however large, small or not numbers, in
/// systems of every operation.
#[test]
fn no_numbers_make_it_panic() {
    let mut rng = fuzz::start("homotopy_any_numbers");
    let odd = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        0.1,
        5e-324,
        1e-300,
        1e17,
        1.7e308,
        -1.7e308,
        f64::INFINITY,
        f64::NAN,
    ];
    for _ in 0..fuzz::scaled(40) {
        let mut some = || {
            if rng.below(3) == 0 {
                odd[rng.below(12)]
            } else {
                rng.range(-3.0, 3.0)
            }
        };
        let c: Vec<f64> = (0..6).map(|_| some()).collect();
        let numbers: Vec<Vec<f64>> = (0..3).map(|_| (0..3).map(|_| some()).collect()).collect();
        let stated = System::new(3, 3, |s| {
            let (x, v, k) = (s.unknowns(), s.values(), |k: usize| s.constant(c[k]));
            vec![
                x[0] * k(0) + x[1] * k(1) - v[0],
                (x[0] - x[2]).sqrt() * k(2) + x[1] / v[1] - k(3).cos(),
                x[2].square() + (x[1] * k(4)).sin() - v[2] / k(5),
            ]
        });
        let Ok(system) = stated else { continue };
        let start = Start {
            unknowns: &numbers[0],
            values: &numbers[1],
        };
        let few = WorkAllowance::ONE;
        if let Ok(solution) = system.solve(&start, &numbers[2], few) {
            let about = |by: f64| -> Vec<Interval> {
                numbers[2].iter().map(|v| within(v - by, v + by)).collect()
            };
            for by in [0.0, 1e-9, 1.0, 1e300] {
                if let Ok(over) = solution.over(&about(by)) {
                    let _ = over.derivative_enclosure(&about(by));
                }
            }
            for k in 0..4 {
                let _ = solution.loosened_by(k);
            }
            let _ = (solution.derivative(&numbers[0]), solution.derivative(&[]));
        }
    }
}
