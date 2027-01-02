//! Two walls along one arc, each on sub-arcs, end weights and a pose of its
//! own, read about the arc.
#![allow(clippy::pedantic)]

use super::*;

/// A wall whose row is the unit circle from the angle 0 to `angle`.
#[derive(Clone, Debug)]
pub(super) struct Rim {
    pub(super) angle: f64,
    /// The end weight at each joint of its sub-arcs.
    ends: Vec<f64>,
    /// How each control point leaves the row: out along the radius there,
    /// along the arc and up.
    pub(super) steps: Vec<[f64; 3]>,
    /// The far row's weights, over the row's own.
    far: Vec<f64>,
    /// Each control point's stray off the arc.
    stray: Vec<[f64; 3]>,
    /// Reversed along the row, and across it. An arc rim is a row of its
    /// chart and never a column.
    pub(super) pose: [bool; 2],
}

impl Rim {
    /// A wall of `arcs` sub-arcs that leaves the arc by `step` all along.
    pub(super) fn of(angle: f64, arcs: usize, step: [f64; 3]) -> Self {
        let n = 2 * arcs + 1;
        Self {
            angle,
            ends: vec![1.0; arcs + 1],
            steps: vec![step; n],
            far: vec![1.0; n],
            stray: vec![[0.0; 3]; n],
            pose: [false; 2],
        }
    }

    fn arcs(&self) -> usize {
        self.ends.len() - 1
    }

    /// The wall, scaled by `r` about the arc's centre.
    pub(super) fn surface<T: Decide>(&self, r: T) -> Surface<T> {
        let arcs = self.arcs();
        let half = 0.5 * self.angle / arcs as f64;
        let (mut control, mut weights) = (Vec::new(), Vec::new());
        for i in 0..=2 * arcs {
            let (sin, cos) = (i as f64 * half).sin_cos();
            // A sub-arc's middle control point is where its ends' tangents
            // meet.
            let (out, w) = if i % 2 == 0 {
                (1.0, self.ends[i / 2])
            } else {
                let joint = (self.ends[i / 2] * self.ends[i / 2 + 1]).sqrt();
                (1.0 / half.cos(), half.cos() * joint)
            };
            let at = |[x, y, z]: [f64; 3]| Point3::new(c::<T>(x) * r, c::<T>(y) * r, c::<T>(z) * r);
            let [dx, dy, dz] = self.stray[i];
            let near = [out * cos + dx, out * sin + dy, dz];
            let [rad, tan, up] = self.steps[i];
            let far = [
                near[0] + (rad * cos - tan * sin) * out,
                near[1] + (rad * sin + tan * cos) * out,
                near[2] + up,
            ];
            control.extend([at(near), at(far)]);
            weights.extend([c::<T>(w), c(w * self.far[i])]);
        }
        let joints = (0..=arcs)
            .map(|k| {
                let times = if k == 0 || k == arcs { 3 } else { 2 };
                let at = T::integer(k) / T::integer(arcs);
                (at, core::num::NonZeroUsize::new(times).unwrap())
            })
            .collect();
        let along = geom_core::spline::Knots::new(joints, 2).unwrap();
        let mut chart = geom::NurbsSurface::new(along, bezier(2), control, weights).unwrap();
        if self.pose[0] {
            chart = chart.reversed_u();
        }
        if self.pose[1] {
            chart = chart.reversed_v();
        }
        Surface::Nurbs(std::sync::Arc::new(chart))
    }

    /// Whether the pose turns the chart's normal over.
    fn turned(&self) -> bool {
        self.pose.iter().filter(|&&p| p).count() % 2 == 1
    }
}

pub(super) fn unit<T: Decide>(r: T) -> Curve3<T> {
    Curve3::circle(
        p([0.0; 3]),
        v([0.0, 0.0, 1.0]),
        geom_core::Size::fixture(r),
        v([1.0, 0.0, 0.0]),
    )
}

/// The certified image of the arc from `ends.0` to `ends.1` on `wall`, or
/// `None` where it is not certified.
pub(super) fn image<T: Decide>(
    wall: &Rim,
    surface: &Surface<T>,
    carrier: &Curve3<T>,
    ends: (f64, f64),
) -> Option<crate::PcurveCache<T>> {
    let whole = (T::zero(), c(wall.angle));
    let row = crate::edge_nurbs::pick_arc_rim(carrier, whole, surface, band()).ok()??;
    assert!(matches!(row, crate::Pcurve::IsoArc { .. }), "{row:?}");
    crate::PcurveCache::certify(row, c(ends.0), c(ends.1), carrier, surface, band()).ok()
}

/// What the two walls read along the arc over `ends`, at a size `r`: the
/// class, and each decision's name and sign.
fn read<T: Decide + Debug>(
    pair: [&Rim; 2],
    ends: (f64, f64),
    r: T,
) -> Option<(String, Vec<String>)> {
    let carrier = unit(r);
    let faces = pair.map(|wall| wall.surface::<T>(r));
    let held = [
        image(pair[0], &faces[0], &carrier, ends)?,
        image(pair[1], &faces[1], &carrier, ends)?,
    ];
    let arm = geom_core::test_support::fixture_lever(T::one());
    let bracket = geom_core::k_stats::Bracket::open();
    let got = contact_over(
        [(&faces[0], Some(&held[0])), (&faces[1], Some(&held[1]))],
        &carrier,
        (c(ends.0), c(ends.1)),
        ContactArms {
            crossing: LazyArm::known(arm),
            touching: crate::ReachBounds::exact(arm),
        },
        band(),
    );
    let log = bracket.finish();
    // The turn bound is asked in the place of one left undecided.
    Some(got.map_or_else(
        || ("undecided".to_owned(), Vec::new()),
        |got| said(got, &log),
    ))
}

/// [`read`] over `ends` at a size that moves, along each wall's image
/// as it is stated at `f64`: certifying one that has a joint inside costs
/// gigabytes over a box
/// (`work/pcert/a-line-row-on-an-inner-knot-certifies-over-a-box-past-five-gigabytes.md`).
fn read_stated<T: Decide + Debug>(pair: [&Rim; 2], ends: (T, T), r: T) -> (String, Vec<String>) {
    let whole = (T::zero(), c(pair[0].angle));
    let span = ends;
    let carrier = unit(r);
    let walls = pair.map(|wall| {
        let at_one = wall.surface::<f64>(1.0);
        let held = image(wall, &at_one, &unit(1.0), (0.0, wall.angle)).expect("held");
        let crate::Pcurve::IsoArc {
            g0,
            gd,
            t0,
            angle,
            breaks,
            ends,
            ..
        } = held.pcurve()
        else {
            unreachable!("an arc rim's image")
        };
        let at = (T::zero(), T::zero());
        let crate::Pcurve::IsoLine { line, .. } = crate::Pcurve::iso_row(T::zero(), at, whole)
        else {
            unreachable!("a row")
        };
        let image = crate::Pcurve::IsoArc {
            line,
            g0: c(*g0),
            gd: c(*gd),
            t0: c(*t0),
            angle: c(*angle),
            breaks: breaks.clone(),
            ends: ends.iter().map(|&w| c(w)).collect(),
        };
        (wall.surface::<T>(r), image)
    });
    let arm = geom_core::test_support::fixture_lever(T::one());
    let arms = ContactArms {
        crossing: LazyArm::known(arm),
        touching: crate::ReachBounds::exact(arm),
    };
    let bracket = geom_core::k_stats::Bracket::open();
    let edge = EdgeSpans::of(&carrier, span).unwrap();
    let rows = walls.map(|(wall, image)| {
        PosedRow::of(wall.spline_chart().unwrap(), &image, span, band())
            .unwrap()
            .unwrap()
    });
    let got = net_pieces(&edge, &rows[0], Partner::Row(&rows[1]), span, band())
        .and_then(|cover| decide_cover(cover, arms, None, band()));
    said(got, &bracket.finish())
}

/// A class, and each decision's name and sign.
fn said<T: Decide + Debug>(
    got: Result<Contact<T>, Indeterminate>,
    log: &geom_core::k_stats::Recorded,
) -> (String, Vec<String>) {
    let class = match got {
        Ok(Contact::Crossing(k)) => format!("{:?}", k.sign),
        Ok(Contact::Touching) => "Touching".to_owned(),
        Ok(Contact::Mixed { .. }) => "Mixed".to_owned(),
        Ok(Contact::Crossings { .. }) => "Crossings".to_owned(),
        Err(cause) => format!("undecided on {:?}", cause.predicate),
    };
    let decided = log
        .verdicts
        .iter()
        .map(|d| format!("{:?} {:?}", d.predicate, d.sign));
    (class, decided.collect())
}

const POSES: [[bool; 2]; 4] = [[false, false], [true, false], [false, true], [true, true]];

/// `class` where neither wall's pose or both turn it over.
fn turned(class: &str, pair: [&Rim; 2]) -> String {
    match (class, pair[0].turned() != pair[1].turned()) {
        ("Positive", true) => "Negative",
        ("Negative", true) => "Positive",
        (class, _) => class,
    }
    .to_owned()
}

/// **Two copies of one arc read one class**, at `f64`, at a box of no width
/// and over a size that moves, on one record: on one, two and four
/// sub-arcs, in end weights of their own and in every pose, a wall over the
/// wall that runs on below it, and beside the annulus square to it. Red
/// where a wall is compared with the other's copy.
#[test]
fn two_copies_of_an_arc_read_one_class_over_a_box() {
    let up = [0.0, 0.0, 1.0];
    for (below, class) in [
        ([0.0, 0.0, -1.0], "Touching"),
        ([1.0, 0.0, 0.0], "Positive"),
    ] {
        for (arcs, weighted, poses) in [
            ([1, 1], false, &POSES[..]),
            ([1, 1], true, &POSES[..2]),
            ([2, 2], false, &POSES[..1]),
            ([1, 2], false, &POSES[..2]),
            ([2, 4], true, &POSES[2..]),
        ] {
            for &pose in poses {
                let one = Rim::of(1.0, arcs[0], up);
                let mut other = Rim::of(1.0, arcs[1], below);
                other.pose = pose;
                if weighted {
                    for (k, w) in other.ends.iter_mut().enumerate() {
                        *w = [1.0, 1.7, 0.6, 2.0, 1.0][k];
                    }
                }
                let pair = [&one, &other];
                let point = read::<f64>(pair, (0.0, 1.0), 1.0).expect("the walls hold the arc");
                assert_eq!(point.0, turned(class, pair), "{arcs:?} {weighted} {pose:?}");
                for width in [0.0, 1e-9, 1e-6] {
                    let what = format!("±{width:e}: {arcs:?} {weighted} {pose:?}");
                    let boxed = over_one(width, |r| {
                        if arcs == [1, 1] {
                            read(pair, (0.0, 1.0), r).expect("the walls hold the arc")
                        } else {
                            read_stated(pair, (Boxed::zero(), Boxed::one()), r)
                        }
                    });
                    assert_eq!(boxed, point, "{what}");
                }
            }
        }
    }
}

/// A cone's band that leaves the unit arc from 0 to 1 upward (`way` 1) or
/// downward (-1), out along the radius by `lean` a unit of height.
fn cone_band(arcs: usize, lean: Boxed, way: f64) -> Surface<Boxed> {
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    let half = 0.5 / arcs as f64;
    for i in 0..=2 * arcs {
        let (sin, cos) = (i as f64 * half).sin_cos();
        let w = if i % 2 == 0 { 1.0 } else { half.cos() };
        let near = p::<Boxed>([cos / w, sin / w, 0.0]);
        let out = lean * c(way);
        let far = Point3::new(near.x + near.x * out, near.y + near.y * out, c(way));
        control.extend([near, far]);
        weights.extend([c::<Boxed>(w), c(w)]);
    }
    let joints = (0..=arcs)
        .map(|k| {
            let times = if k == 0 || k == arcs { 3 } else { 2 };
            let at = Boxed::integer(k) / Boxed::integer(arcs);
            (at, core::num::NonZeroUsize::new(times).unwrap())
        })
        .collect();
    let along = geom_core::spline::Knots::new(joints, 2).unwrap();
    Surface::Nurbs(std::sync::Arc::new(
        geom::NurbsSurface::new(along, bezier(2), control, weights).unwrap(),
    ))
}

/// **A touch along an arc is proved over a wide box**: a cone above the arc
/// and the same cone below it, at a lean that moves by a hundredth. The one
/// below has its lean by another formula, alike at every member, so the
/// bound on their sine is wide and the sine is zero. Leaning a tenth more,
/// the one below crosses, on two sub-arcs as on one. Red where the sine is
/// asked for no identity.
#[test]
fn a_touch_along_an_arc_is_proved_over_a_wide_box() {
    for (arcs, more, class) in [(1, 0.0, "Touching"), (2, 0.1, "Negative")] {
        let got = over_box(0.3, 1e-2, |lean| {
            let half = c::<Boxed>(0.5);
            let again = (lean * lean - half * half) / (lean + half) + half;
            let walls = [
                cone_band(1, lean, 1.0),
                cone_band(arcs, again + c(more), -1.0),
            ];
            let carrier = unit(Boxed::one());
            let ends = (c(0.0), c(1.0));
            let held = [0, 1].map(|k| {
                let row = crate::edge_nurbs::pick_arc_rim(&carrier, ends, &walls[k], band());
                let row = row.unwrap().expect("the wall's row is the arc");
                crate::PcurveCache::certify(row, ends.0, ends.1, &carrier, &walls[k], band())
                    .expect("the wall holds the arc")
            });
            let faces = [0, 1].map(|k| (&walls[k], Some(&held[k])));
            let got = contact_over(faces, &carrier, ends, unit_arms(), band());
            got.map(|got| said(got, &geom_core::k_stats::Bracket::open().finish()).0)
        });
        assert_eq!(
            got.as_deref(),
            Some(class),
            "{arcs} below, leaning {more} more"
        );
    }
}

/// **An arc rim's place is the one its image states, and its forms are the
/// wall's own along the edge**: over parts of each knot span of a row in end
/// weights of its own, the place of the edge's parameter is
/// [`crate::pcurve_cache::iso_arc_g`]'s, and a wall's direction read from
/// its scaled form is the chart's derivative there. So too where the row has
/// more knots than its arc has joints, as a loft's has beside a section of
/// more pieces: each knot is a breakpoint, at its own place on the arc. Red
/// where either spelling of the map moves alone, where the scaling is off by
/// a power, or where a row with a knot inside a sub-arc is not read.
#[test]
fn an_arc_rims_forms_run_with_the_edge() {
    let angle = 2.4;
    let mut wall = Rim::of(angle, 3, [0.3, 0.1, 1.0]);
    wall.ends = vec![1.0, 1.7, 0.6, 2.0];
    for (i, step) in wall.steps.iter_mut().enumerate() {
        step[2] += 0.2 * i as f64;
    }
    wall.far = vec![1.0, 1.3, 0.8, 1.0, 1.6, 0.7, 1.0];
    let carrier = unit(1.0);
    for (pose, inside) in [
        (POSES[0], &[][..]),
        (POSES[1], &[]),
        (POSES[0], &[0.1, 0.4, 0.45, 0.9]),
        (POSES[1], &[0.1, 0.4, 0.45, 0.9]),
    ] {
        wall.pose = pose;
        let surface = wall.surface::<f64>(1.0);
        let held = image(&wall, &surface, &carrier, (0.0, angle)).expect("held");
        let chart = inside.iter().fold(
            surface.spline_chart().unwrap().clone(),
            |chart, &u: &f64| {
                let u = if pose[0] { -u } else { u };
                chart.insert_knot_u(u, 1).unwrap()
            },
        );
        let row = PosedRow::of(&chart, held.pcurve(), (0.0, angle), band())
            .unwrap()
            .unwrap();
        // How far along the row, from its start on the edge, the image has
        // the edge's parameter.
        let from = held.pcurve().eval(0.0).x;
        let along = |t: f64| (held.pcurve().eval(t).x - from).abs();
        let mut knots: Vec<f64> = (0..=3).map(|k| k as f64 / 3.0).collect();
        knots.extend(inside);
        knots.sort_by(f64::total_cmp);
        assert_eq!(row.breaks.len(), knots.len());
        for (t, u) in row.breaks.iter().zip(&knots) {
            assert!((along(*t) - u).abs() < 1e-12, "a breakpoint at {t}, {u}");
        }
        for j in 0..knots.len() - 1 {
            let (start, end) = (row.breaks[j], row.breaks[j + 1]);
            let inner = |x: f64| Some(start + x * (end - start));
            for at in [
                [None, None],
                [inner(0.25), None],
                [None, inner(0.6)],
                [inner(0.1), inner(0.9)],
            ] {
                let (a, b) = (at[0].unwrap_or(start), at[1].unwrap_or(end));
                let stretch = Stretch {
                    ends: (a, b),
                    parts: vec![Part {
                        span: j,
                        ends: at.map(|t| t.map(|t| row.place(j, t).at)),
                        bend: row.bend(j, at),
                    }],
                    open: None,
                };
                let leaves = stretch.restrict_vec(0, &row.leaves[j]);
                let conic = carrier.conic().unwrap();
                let (_, map) = conic_piece(conic, (a, b));
                for x in [0.0, 0.2, 0.5, 0.9, 1.0] {
                    let t = map.at(x);
                    let image = held.pcurve().eval(t);
                    let want = (along(t) - knots[j]) / (knots[j + 1] - knots[j]);
                    assert!(
                        (row.place(j, t).at - want).abs() < 1e-11,
                        "the place at {t}"
                    );
                    let [dx, dy, dz] = leaves.clone().map(|f| f.split_at(x).1.0[0]);
                    let got = Vec3::new(dx, dy, dz).normalize();
                    let want = chart.ders(image.x, image.y).dv.normalize();
                    assert!(
                        (got - want).norm() < 1e-11,
                        "{at:?} at {x}: {got:?} {want:?}"
                    );
                }
            }
        }
    }
}

/// **An arc's ends are its vertices as a line's are**: an edge that covers
/// part of its walls' row reads as all of it does, one that ends within the
/// band past a joint of either wall reads its crease, and a crease that
/// closes at an end is one, on whichever side. Red where a stretch before a
/// joint beside the vertex is read by itself, or a closing end is not read
/// one order down.
#[test]
fn an_arc_ends_at_its_vertices() {
    let e = band().zero();
    let up = [0.0, 0.0, 1.0];
    let flat = Rim::of(1.0, 1, up);
    let below = Rim::of(1.0, 2, [0.0, 0.0, -1.0]);
    let out = Rim::of(1.0, 2, [1.0, 0.0, 0.0]);
    for ends in [
        (0.0, 0.5),
        (0.25, 1.0),
        (0.1, 0.9),
        (0.0, 0.5 + 0.5 * e),
        (0.5 - 0.9 * e, 1.0),
        (0.0, 0.5 + 5.0 * e),
    ] {
        let class = |pair| read::<f64>(pair, ends, 1.0).map(|r| r.0);
        assert_eq!(
            class([&flat, &out]).as_deref(),
            Some("Positive"),
            "{ends:?}"
        );
        assert_eq!(
            class([&flat, &below]).as_deref(),
            Some("Touching"),
            "{ends:?}"
        );
    }
    // A wall below that leans out by more and more from the start, and one
    // from the end.
    for back in [false, true] {
        for ends in [(0.0, 1.0), (0.5 - 0.5 * e, 1.0), (0.0, 0.5 + 0.5 * e)] {
            let closes = if back { ends.1 } else { ends.0 };
            // Closing at a joint needs the lean to be zero there.
            let mut lean = Rim::of(1.0, 2, [0.0, 0.0, -1.0]);
            for (i, step) in lean.steps.iter_mut().enumerate() {
                step[0] = (0.25 * i as f64 - (closes * 4.0).round() * 0.25).abs();
            }
            let got = read::<f64>([&flat, &lean], ends, 1.0).expect("held");
            assert_eq!(got.0, "Positive", "{ends:?}, back {back}: {got:?}");
            let boxed = read::<Interval>([&flat, &lean], ends, Interval::from_f64(1.0));
            assert_eq!(boxed, Some(got), "{ends:?}, back {back}");
        }
    }
}

/// **A class read along an arc holds about it at its every point**: walls
/// drawn on sub-arcs, end weights, poses and leans of their own, their rows
/// straying from the arc within the band, against the angle between the
/// charts' own derivatives across the row, seen along the arc's tangent, at
/// dense points; and turned round, the pair reads the other sign.
#[test]
fn a_class_of_two_walls_along_an_arc_holds_about_it() {
    let mut rng = test_utils::fuzz::start("contact_arc_walls");
    let (zero, escalate) = (band().zero(), band().escalate());
    let mut seen = [0; 2];
    for _ in 0..test_utils::fuzz::scaled(250) {
        let angle = rng.range(0.3, 4.0);
        let base = [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)];
        let law = rng.below(4);
        let mut wall = |side: f64| {
            let arcs = (angle / 1.5).ceil() as usize + rng.below(3);
            let mut wall = Rim::of(angle, arcs, [0.0; 3]);
            for w in &mut wall.ends {
                if rng.below(2) == 0 {
                    *w = rng.log_uniform(0.4, 2.5);
                }
            }
            let ripple = rng.below(2) == 0;
            // Alike all along where the walls are to lie in one plane about
            // the arc: a mean of steps that turn with it is no step of it.
            let alike = [rng.log_uniform(0.3, 3.0), rng.range(-0.5, 0.5), 1.0];
            for i in 0..wall.steps.len() {
                let [long, slide, far] = if law == 0 {
                    alike
                } else {
                    [
                        rng.log_uniform(0.3, 3.0),
                        rng.range(-0.5, 0.5),
                        rng.log_uniform(0.4, 2.5),
                    ]
                };
                let turn = match law {
                    0 => 0.0,
                    1 => 0.6,
                    2 => 0.6 * i as f64 / (2 * arcs) as f64,
                    _ => rng.range(-0.2, 1.0),
                };
                let turn = if side < 0.0 { turn } else { 0.0 };
                let (sin, cos) = turn.sin_cos();
                let [x, y] = [base[0] * cos - base[1] * sin, base[0] * sin + base[1] * cos];
                wall.steps[i] = [side * long * x, slide, side * long * y];
                wall.far[i] = far;
                if ripple {
                    wall.stray[i] = core::array::from_fn(|_| rng.range(-0.3, 0.3) * zero);
                }
            }
            wall.pose = POSES[rng.below(4)];
            wall
        };
        let (one, other) = (wall(1.0), wall(-1.0));
        let pair = [&one, &other];
        let Some((class, _)) = read::<f64>(pair, (0.0, angle), 1.0) else {
            continue;
        };
        let round = read::<f64>([pair[1], pair[0]], (0.0, angle), 1.0).expect("held");
        let flip = |class: &str| match class {
            "Positive" => "Negative".to_owned(),
            "Negative" => "Positive".to_owned(),
            other => other.to_owned(),
        };
        let replay = test_utils::fuzz::replay();
        assert_eq!(round.0, flip(&class), "turned round: {pair:?} ({replay})");
        if !matches!(&*class, "Positive" | "Negative" | "Touching") {
            continue;
        }
        seen[usize::from(class == "Touching")] += 1;
        let carrier = unit(1.0);
        let faces = pair.map(|wall| wall.surface::<f64>(1.0));
        let held = [0, 1].map(|k| image(pair[k], &faces[k], &carrier, (0.0, angle)).unwrap());
        for k in 0..=200 {
            let t = angle * f64::from(k) / 200.0;
            let tangent = carrier.deriv(t).normalize();
            let normals = [0, 1].map(|k| {
                let at = held[k].pcurve().eval(t);
                let jet = faces[k].spline_chart().unwrap().ders(at.x, at.y);
                // The derivative along the row stood on the arc's tangent.
                let along = if jet.du.dot(tangent) > 0.0 {
                    tangent
                } else {
                    -tangent
                };
                along.cross(jet.dv).normalize()
            });
            let sine = normals[0].cross(normals[1]).dot(tangent);
            let holds = match &*class {
                "Positive" => sine > -zero,
                "Negative" => sine < zero,
                _ => sine.abs() <= escalate,
            };
            assert!(holds, "{class} at {t}: {sine:e}, {pair:?} ({replay})");
        }
    }
    assert!(seen.iter().all(|&n| n > 0), "crossings, touches: {seen:?}");
}

/// Two walls that rise `0.2` from an arc of angle `rows[k].0` in `rows[k].1`
/// sub-arcs, one sliding by `slide` along it as it goes and one by `-slide`, the
/// second leaning out by `lean`: they lie in one cone's band but for the
/// lean.
fn sliding(rows: [(f64, usize); 2], slide: f64, lean: f64) -> [Rim; 2] {
    [
        Rim::of(rows[0].0, rows[0].1, [0.0, slide, 0.2]),
        Rim::of(
            rows[1].0,
            rows[1].1,
            [0.2 * lean.sin(), -slide, 0.2 * lean.cos()],
        ),
    ]
}

/// What `pair`'s first rows read as one spline edge, over `ends` of its
/// parameter in the walls' own `[0, 1]`.
fn along_a_spline(pair: [&Rim; 2], ends: (f64, f64)) -> Option<String> {
    let faces = pair.map(|wall| wall.surface::<f64>(1.0));
    let chart = faces[0].spline_chart().unwrap();
    let curve = geom::NurbsCurve3::new(
        chart.knot_values_u().clone(),
        chart.control().iter().step_by(2).copied().collect(),
        chart.weights().iter().step_by(2).copied().collect(),
    )
    .unwrap();
    let carrier = Curve3::Nurbs(std::sync::Arc::new(curve));
    let held = faces.each_ref().map(|face| {
        let image = crate::Pcurve::iso_row(0.0, ends, ends);
        crate::PcurveCache::certify(image, ends.0, ends.1, &carrier, face, band())
            .expect("the wall holds the spline")
    });
    let pair = [0, 1].map(|k| (&faces[k], Some(&held[k])));
    let got = contact_over(pair, &carrier, ends, unit_arms(), band())?;
    Some(said(got, &geom_core::k_stats::Bracket::open().finish()).0)
}

/// **A joint within the band of a cut moves no wall along the edge**: on a
/// curved edge a wall that slides along it as it leaves would lean by what
/// the edge turns over the move times how far it slides, which no band
/// bounds. Along an arc and along the same curve as a spline, the edge
/// starts or ends beside a joint of both walls' rows, up to the band on
/// either side of it and past the band: walls in one cone's band touch, and
/// one that leans thirty bands crosses. Red where a wall is read from its
/// own joint in the place of the edge's end.
#[test]
fn a_joint_beside_an_edges_end_moves_no_wall() {
    let e = band().zero();
    for slide in [0.2, 2.0, 8.0] {
        for past in [0.0, 0.3, 0.95, -0.3, -0.95, 1.05] {
            for (lean, class) in [
                (0.0, "Touching"),
                (30.0 * e, "Positive"),
                (-30.0 * e, "Negative"),
            ] {
                let [one, other] = sliding([(1.0, 2); 2], slide, lean);
                for ends in [(0.5 + past * e, 1.0), (0.0, 0.5 + past * e)] {
                    let what = format!("slide {slide}, {past} bands past, lean {lean:e}, {ends:?}");
                    let arc = read::<f64>([&one, &other], ends, 1.0).expect("held").0;
                    assert_eq!(arc, class, "{what}");
                    let spline = along_a_spline([&one, &other], ends);
                    assert_eq!(spline.as_deref(), Some(class), "a spline, {what}");
                }
            }
        }
    }
}

/// **Nor does another wall's joint within the band of its own**: as
/// [`a_joint_beside_an_edges_end_moves_no_wall`], inside the edge, the
/// second wall's row longer than the first's, a joint of it up to the band
/// past the first's own.
#[test]
fn a_joint_beside_the_other_walls_moves_no_wall() {
    let e = band().zero();
    for slide in [0.2, 2.0, 8.0] {
        for past in [0.3, 0.95, 1.05] {
            for (lean, class) in [(0.0, "Touching"), (30.0 * e, "Positive")] {
                let [one, other] = sliding([(1.0, 2), (1.5 + 3.0 * past * e, 3)], slide, lean);
                let what = format!("slide {slide}, {past} bands past, lean {lean:e}");
                let got = read::<f64>([&one, &other], (0.0, 0.9), 1.0)
                    .expect("held")
                    .0;
                assert_eq!(got, class, "{what}");
            }
        }
    }
}

/// **A joint that is the edge's end but for rounding leaves a touch one**,
/// at `f64` and at a box of no width: a quarter of an arc and three
/// quarters of it, each one rounding either side of the walls' joint.
/// A wall's place there is told from its own joint by that rounding alone.
#[test]
fn a_joint_at_an_edges_end_but_for_rounding_reads_the_touch() {
    let angle = 0.7;
    let one = Rim::of(angle, 4, [0.0, 0.2, 0.2]);
    let other = Rim::of(angle, 4, [0.0, -0.2, 0.2]);
    let near = |x: f64| [x.next_down(), x, x.next_up()];
    for at in near(0.25 * angle).into_iter().chain(near(0.75 * angle)) {
        for ends in [(at, angle), (0.0, at)] {
            let point = read_stated::<f64>([&one, &other], ends, 1.0);
            assert_eq!(point.0, "Touching", "{ends:?}");
            let boxed = over_one(0.0, |r| {
                read_stated([&one, &other], (c(ends.0), c(ends.1)), r)
            });
            assert_eq!(boxed.0, "Touching", "{ends:?}, boxed");
        }
    }
}

/// `wall`'s row at a size `r` along the arc over `ends`, on the image it is
/// stated by, certified or not.
fn stated_row(wall: &Rim, ends: (f64, f64), r: f64) -> PosedRow<f64> {
    let surface = wall.surface::<f64>(r);
    let crate::Pcurve::IsoLine { line, .. } = crate::Pcurve::iso_row(0.0, (0.0, 0.0), (0.0, 1.0))
    else {
        unreachable!("a row")
    };
    let arcs = wall.arcs();
    let mut breaks: Vec<f64> = (0..=arcs).map(|k| k as f64 / arcs as f64).collect();
    breaks.insert(0, 0.0);
    breaks.push(1.0);
    let image = crate::Pcurve::IsoArc {
        line,
        g0: 0.0,
        gd: 1.0,
        t0: 0.0,
        angle: wall.angle,
        breaks: geom_core::spline::KnotVector::clamped(breaks, 1).unwrap(),
        ends: wall.ends.clone().into(),
    };
    PosedRow::of(surface.spline_chart().unwrap(), &image, ends, band())
        .unwrap()
        .unwrap()
}

/// **A wall whose map turns back within a stretch reads no class there**: a
/// joint of one wall five bands past the other's leaves the cut open, so a
/// pairing reads the wall whose joint comes first past its own span, and an
/// end weight there many orders over the last makes the denominator of its
/// map negative at the far side. That pairing is undecided, and every one is
/// read where the end weights are alike. Red where the denominators are not
/// asked ([`Regular::about`]), or not handed over.
#[test]
fn a_map_that_turns_back_reads_no_class() {
    let e = band().zero();
    let up = [0.0, 0.0, 1.0];
    let later = Rim::of(1.0 + 10.0 * e, 2, [0.0, 0.0, -1.0]);
    for (weight, all) in [(1.0, true), (1e4 / (e * e), false)] {
        let mut wall = Rim::of(1.0, 2, up);
        wall.ends = vec![1.0, weight, weight];
        let ends = (0.0, 1.0);
        let rows = [stated_row(&wall, ends, 1.0), stated_row(&later, ends, 1.0)];
        let carrier = unit(1.0);
        let edge = EdgeSpans::of(&carrier, ends).unwrap();
        let pieces = net_pieces(&edge, &rows[0], Partner::Row(&rows[1]), ends, band()).unwrap();
        let pairings: Vec<_> = pieces.iter().filter(|p| p.open.is_some()).collect();
        assert!(!pairings.is_empty(), "the joints' order is open");
        let read = pairings
            .iter()
            .all(|p| !matches!(p.regular, Regular::Undecided(_)));
        assert_eq!(read, all, "end weight {weight:e}");
    }
}

/// **An arc's run is its length**: one of 1.4 times the least length past
/// the band, turning through 3 radians, has a direction and reads its
/// crossing. Red where its rate is over the square of the half-angle's
/// weight, as a spline's is over its own: that reads it shorter by nearly
/// two.
#[test]
fn a_short_arcs_run_is_its_length() {
    let angle = 3.0;
    let r = 1.4 * band().escalate() / angle;
    let walls = [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0]].map(|step| {
        // A metre off the arc whatever its size.
        Rim::of(angle, 1, step.map(|x| x / r))
    });
    let carrier = unit(r);
    let edge = EdgeSpans::of(&carrier, (0.0, angle)).unwrap();
    let [one, other] = walls.map(|wall| stated_row(&wall, (0.0, angle), r));
    let got = net_pieces(&edge, &one, Partner::Row(&other), (0.0, angle), band())
        .and_then(|cover| decide_cover(cover, unit_arms(), None, band()));
    assert!(matches!(got, Ok(Contact::Crossing(_))), "{got:?}");
}

/// **What a wall's weights are all multiplied by is no part of what its arc
/// reads**: a wall square to the floor crosses it, one in the floor touches it and
/// leaves the arc one way, or two where it is folded back over part of the arc, and
/// one whose far row lies some ε from the arc reads no class.
#[test]
fn an_arc_reads_alike_at_every_scale_of_its_walls_weights() {
    let carrier = unit(1.0);
    let ground = floor::<f64>();
    let near = 4.0 * band().zero();
    let out = |step: [f64; 3]| step.map(|x| [x, 0.0, 0.0]);
    for (steps, class, leaves) in [
        ([[0.0, 0.0, 1.0]; 3], "crossing", None),
        (out([0.3; 3]), "touching", Some("one way")),
        (out([0.3, 0.1, -0.5]), "touching", Some("turns")),
        ([[0.0, 0.0, near]; 3], "open", None),
    ] {
        for scale in [1e-6, 1e-4, 1e-2, 1.0, 1e2, 1e4, 1e6] {
            let mut wall = Rim::of(1.0, 1, [0.0; 3]);
            wall.steps = steps.to_vec();
            wall.ends = vec![scale; 2];
            let surface = wall.surface::<f64>(1.0);
            let held =
                image(&wall, &surface, &carrier, (0.0, 1.0)).expect("the wall holds the arc");
            let faces = [(&surface, Some(&held)), (&ground, None)];
            let arm = geom_core::test_support::fixture_lever(1.0);
            let arms = ContactArms {
                crossing: LazyArm::known(arm),
                touching: crate::ReachBounds::exact(arm),
            };
            let got = contact_over(faces, &carrier, (0.0, 1.0), arms, band());
            let said = match &got {
                Some(Ok(Contact::Crossing(_))) => "crossing",
                Some(Ok(Contact::Touching)) => "touching",
                None | Some(Err(_)) => "open",
                Some(Ok(_)) => "another",
            };
            assert_eq!(said, class, "{steps:?}, scale {scale}: {got:?}");
            let Some(leaves) = leaves else { continue };
            let faces = faces.map(|(face, held)| (face, held.map(HeldImage::of)));
            let got = sides_along(faces, &carrier, (0.0, 1.0), arm, band());
            let said = match &got {
                Some(Ok(Leaving::OneWay(_))) => "one way",
                Some(Ok(Leaving::Turns { .. })) => "turns",
                None | Some(Err(_)) => "open",
            };
            assert_eq!(said, leaves, "{steps:?}, scale {scale}: {got:?}");
        }
    }
}
