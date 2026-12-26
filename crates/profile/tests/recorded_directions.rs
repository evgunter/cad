//! **A validated segment records the unit directions its construction
//! made**: a line's director, an arc's radial at each end
//! (`crates/profile/README.md`, the profile format). A verb feeds what it
//! holds exactly; a hop between two points is given its director by the
//! one mint, in the verb; an arc that holds only its points has its
//! radials minted at validate; a table's recorded direction is checked
//! there; the lift carries them; reversal swaps and negates.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp
)]

use super::common::plane_differential as plane;
use geom_core::sym::with_session_rules;
use geom_core::test_support::RawEnds as _;
use geom_core::{
    Arc2, Band, Bounds, Decide, Interval, ParamSymbol, Point2, Real, Sym, SymBudget, SymRules, Tol,
    Vec2,
};
use profile::test_support::arc_verb_loop;
use profile::{
    ArcSweep, ConstructedLoop, ConstructedProfile, ConstructedSegment, End, Gate, Open, Profile,
    ProfileError, ProfileLoop, Segment, SketchPlane, Start, ValidatedProfile,
};

/// Where the plane instance and `profile::seg` differ on this suite's pairs
/// today ([`plane::Difference`], which says who is right).
const KNOWN: plane::Known = &[(
    "a_circles_radials_are_exactly_plus_and_minus_x_over_a_box",
    plane::Shows::These(&["InstanceRefuses geom_brep::EdgePairPose::OneCurve"]),
)];

fn tol() -> Tol {
    Tol::witness()
}

fn validated<T: geom::StoresFoot>(loops: Vec<ConstructedLoop<T>>) -> ValidatedProfile<T> {
    plane::compare_at_a_lane(&loops, KNOWN, Band::linear(tol()).expect("the run's band"));
    ConstructedProfile::new(SketchPlane::xy(), loops)
        .validate(tol())
        .expect("the profile validates")
}

fn bits(v: Vec2<f64>) -> [u64; 2] {
    [v.x.to_bits(), v.y.to_bits()]
}

fn bounds<T: Bounds>(v: Vec2<T>) -> [(f64, f64); 2] {
    [(v.x.lo(), v.x.hi()), (v.y.lo(), v.y.hi())]
}

/// The lane a box replays in: `Sym<Interval>`, each named value a
/// parameter over its box.
type Lane = Sym<Interval>;

/// `f` run inside a symbolic session, as the driver runs a leaf.
fn in_session<R>(f: impl FnOnce() -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), f).0
}

/// A box half-width small enough that unguided validation's pair
/// readings decide at the run's ε (a sixty-fourth of it): the boxed
/// polygon rows are about the directions' width, which is none at any
/// box, not about how wide a box validation reads.
fn small() -> f64 {
    tol().eps() / 64.0
}

/// The parameter `name` over `c ± h`.
fn param(name: &str, c: f64, h: f64) -> Lane {
    Sym::param(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(c - h, c + h),
    )
}

/// A constructed arc's recorded radials.
fn radials<T: Real>(s: ConstructedSegment<T>) -> (Vec2<T>, Vec2<T>) {
    match s {
        ConstructedSegment::Arc {
            radials: Some([start, end]),
            ..
        } => (start.get(), end.get()),
        _ => panic!("an arc that records its radials: {s:?}"),
    }
}

/// A validated arc's radials.
fn arc_radials<T: Real>(k: profile::SegmentKind<T>) -> (Vec2<T>, Vec2<T>) {
    match k {
        profile::SegmentKind::Arc {
            radials: [start, end],
            ..
        } => (start.get(), end.get()),
        profile::SegmentKind::Line { .. } => panic!("an arc's directions are radials"),
        profile::SegmentKind::Ellipse { .. } => profile::test_support::no_ellipse_arc(),
    }
}

/// A validated line's director.
fn line_director<T: Real>(k: profile::SegmentKind<T>) -> Vec2<T> {
    match k {
        profile::SegmentKind::Line { stride } => stride.director().get(),
        profile::SegmentKind::Arc { .. } => panic!("a line's direction is its director"),
        profile::SegmentKind::Ellipse { .. } => profile::test_support::no_ellipse_arc(),
    }
}

/// A constructed line's recorded director.
fn director<T: Real>(s: ConstructedSegment<T>) -> Vec2<T> {
    match s {
        ConstructedSegment::Line { stride } => stride.director().get(),
        _ => panic!("a line that records its director: {s:?}"),
    }
}

/// **The circle verb's radials are exactly ±x**, at `f64` and over a
/// box on its centre and radius: the verb places its vertices at
/// `centre ± r·x̂`, so it holds the radial without a quotient, and the
/// validated segment stores it with no width.
#[test]
fn a_circles_radials_are_exactly_plus_and_minus_x_over_a_box() {
    let vp = validated(vec![
        profile::circle(Point2::new(0.3, 0.2), 0.05, tol())
            .unwrap()
            .into(),
    ]);
    let segs = vp.loops()[0].segments();
    let (one, zero) = (1.0f64, 0.0f64);
    let want = [((one, zero), (-one, zero)), ((-one, zero), (one, zero))];
    for (k, ((sx, sy), (ex, ey))) in want.into_iter().enumerate() {
        let (start, end) = arc_radials(segs[k].kind);
        assert_eq!(
            bits(start),
            bits(Vec2::new(sx, sy)),
            "f64 segment {k}'s start radial"
        );
        assert_eq!(
            bits(end),
            bits(Vec2::new(ex, ey)),
            "f64 segment {k}'s end radial"
        );
    }
    in_session(|| {
        let centre = Point2::new(param("cx", 0.3, 1e-3), param("cy", 0.2, 1e-3));
        let vp = validated(vec![
            profile::circle(centre, param("r", 0.05, 1e-4), tol())
                .unwrap()
                .into(),
        ]);
        let band = geom_core::Band::linear(tol()).unwrap();
        let segs = vp.loops()[0].segments();
        for (k, ((sx, sy), (ex, ey))) in want.into_iter().enumerate() {
            let (start, end) = arc_radials(segs[k].kind);
            assert_eq!(
                bounds(start),
                [(sx, sx), (sy, sy)],
                "boxed segment {k}'s start radial"
            );
            assert_eq!(
                bounds(end),
                [(ex, ex), (ey, ey)],
                "boxed segment {k}'s end radial"
            );
            // The centre plus the stored radius along each radial IS the
            // vertex through the tier: the radius is stored as authored,
            // so the difference is the zero polynomial.
            let profile::SegmentKind::Arc {
                arc,
                radials: [us, ue],
                ..
            } = segs[k].kind
            else {
                panic!("a circle's segments are arcs");
            };
            for (v, d, end) in [(segs[k].start, us, "start"), (segs[k].end, ue, "end")] {
                let miss = arc.on_radial(d) - v;
                for (c, axis) in [(miss.x, "x"), (miss.y, "y")] {
                    let sign = c.sign_within(band).map(|d| d.sign);
                    assert_eq!(
                        sign.ok(),
                        Some(geom_core::Sign::Zero),
                        "segment {k}'s {end} radial, {axis}"
                    );
                }
            }
        }
    });
}

/// **A hole's reversal swaps its radials and rotates nothing.** The
/// same circle as a hole is canonicalized clockwise, which retraces each
/// arc: its radials are the outer reading's swapped, bit for bit.
#[test]
fn a_reversed_loop_swaps_its_radials_and_negates_its_directors() {
    let circle = || profile::circle(Point2::new(0.0, 0.0), 1.0, tol()).unwrap();
    let outer = validated(vec![circle().into()]);
    let square = profile::rectangle(Point2::new(0.0, 0.0), 4.0, 4.0, tol()).unwrap();
    let holed = validated(vec![square.into(), circle().into()]);
    let hole = &holed.loops()[1];
    assert_eq!(hole.role(), profile::LoopRole::Hole);
    let n = hole.segments().len();
    for k in 0..n {
        let (s, e) = arc_radials(hole.segments()[k].kind);
        let (os, oe) = arc_radials(outer.loops()[0].segments()[(n - k - 1) % n].kind);
        assert_eq!((bits(s), bits(e)), (bits(oe), bits(os)), "hole segment {k}");
    }
    // A constructed loop read both ways: reversing negates a director
    // exactly.
    let lp = profile::rectangle(Point2::new(0.5, 0.5), 1.0, 1.0, tol())
        .unwrap()
        .loop_;
    let rev = lp.reversed();
    for (k, &d) in rev.segments().iter().enumerate() {
        let (d, o) = (director(d), director(lp.segments()[(4 - k - 1) % 4]));
        assert_eq!(bits(d), bits(-o), "reversed director {k}");
    }
    let back = rev.reversed();
    for (k, &d) in back.segments().iter().enumerate() {
        let (d, o) = (director(d), director(lp.segments()[k]));
        assert_eq!(bits(d), bits(o), "reversed twice is the identity: {k}");
    }
}

/// **The rectangle's directors are the axes**, with no width over a box.
#[test]
fn a_rectangles_directors_are_the_axes_over_a_box() {
    in_session(|| {
        let centre = Point2::new(param("x", 1.0, small()), param("y", 0.0, small()));
        let lp = profile::rectangle(
            centre,
            param("w", 2.0, small()),
            param("h", 1.0, small()),
            tol(),
        )
        .unwrap();
        let vp = validated(vec![lp.into()]);
        let want = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
        for (k, (x, y)) in want.into_iter().enumerate() {
            let d = line_director(vp.loops()[0].segments()[k].kind);
            assert_eq!(bounds(d), [(x, x), (y, y)], "side {k}");
        }
    });
}

/// **A leg drawn along a director records that director with no
/// width**, though its start carries a box; a leg between two authored
/// points has its director minted by its verb, and where the two
/// points share a variable and no component is zero it is stored with
/// the width of the quotient
/// that mints it: never narrower than the direction over the box (its
/// enclosure holds the direction at both ends), and wider than that
/// hull by the quotient's dependency on `t` (measured: about three
/// times in `x`), which the row bounds at four.
#[test]
fn a_directed_leg_records_its_director_and_a_hop_its_true_width() {
    in_session(|| {
        let t = param("t", 1.0, small());
        let (z, one) = (Lane::from_f64(0.0), Lane::from_f64(1.0));
        let lp = Open
            .at(Point2::new(t, z))
            .toward(Lane::from_f64(1.0), z, tol())
            .unwrap()
            .line(one, tol())
            .unwrap()
            .line_to(Point2::new(t + t, t + one), tol())
            .unwrap()
            .line_to(Start, tol())
            .unwrap();
        let vp = validated(vec![lp.loop_]);
        let segs = vp.loops()[0].segments();
        let d0 = line_director(segs[0].kind);
        assert_eq!(
            bounds(d0),
            [(1.0, 1.0), (0.0, 0.0)],
            "the directed leg's director"
        );
        // The hop from (t + 1, 0) to (2t, t + 1): direction (t − 1, t + 1)/|·|,
        // whose x runs from negative to positive across the box.
        let d1 = bounds(line_director(segs[1].kind));
        let truth = |tv: f64| {
            let (dx, dy) = (tv - 1.0, tv + 1.0);
            let n = dx.hypot(dy);
            (dx / n, dy / n)
        };
        let ends = [truth(1.0 - small()), truth(1.0 + small())];
        let encloses = |e: [(f64, f64); 2], (wx, wy): (f64, f64)| {
            e[0].0 <= wx && wx <= e[0].1 && e[1].0 <= wy && wy <= e[1].1
        };
        for w in ends {
            assert!(encloses(d1, w), "the hop's director {d1:?} holds {w:?}");
        }
        // The check can fail: a direction without the width, the hop's
        // own at the box's centre, holds neither end.
        let centre = [(0.0, 0.0), (1.0, 1.0)];
        assert!(ends.iter().all(|&w| !encloses(centre, w)));
        let hull = ends[1].0 - ends[0].0;
        assert!(
            d1[0].1 - d1[0].0 <= 4.0 * hull,
            "the hop's director {d1:?} against its hull {hull:e}"
        );
    });
}

/// **The bulge and tangent lowerings record their radials**: each is the
/// unit from the centre to its vertex, at `f64`, for both turn senses
/// and at turns off a right angle.
#[test]
fn bulge_and_tangent_arcs_record_their_centre_to_vertex_radials() {
    let check = |vp: &ValidatedProfile<f64>, what: &str| {
        let lp = &vp.loops()[0];
        for (k, s) in lp.segments().iter().enumerate() {
            let profile::SegmentKind::Arc { arc, .. } = s.kind else {
                continue;
            };
            let (rs, re) = arc_radials(s.kind);
            for (v, r, end) in [(s.start, rs, "start"), (s.end, re, "end")] {
                let want = (v - arc.centre) / arc.radius;
                assert!(
                    (r - want).norm() < 1e-12,
                    "{what} segment {k} {end}: {r:?} vs {want:?}"
                );
            }
        }
    };
    for b in [0.4, -0.3] {
        let lp = Open
            .at(Point2::new(0.0, 0.0))
            .line_to(Point2::new(4.0, 0.0), tol())
            .unwrap()
            .arc_to(
                profile::Bulge {
                    p: Point2::new(4.0, 4.0),
                    b,
                },
                tol(),
            )
            .unwrap()
            .line_to(Point2::new(0.0, 4.0), tol())
            .unwrap()
            .line_to(Start, tol())
            .unwrap();
        check(&validated(vec![lp.loop_]), &format!("bulge {b}"));
    }
    // A quarter turn each way, and turns off a right angle each way.
    for y in [1.0, -1.0, 0.4, -0.25] {
        let lp = Open
            .at(Point2::new(0.0, 0.0))
            .line_to(Point2::new(2.0, 0.0), tol())
            .unwrap()
            .tangent()
            .arc_to(
                End {
                    p: Point2::new(3.0, y),
                },
                tol(),
            )
            .unwrap()
            .line_to(Point2::new(0.0, 2.0 * y), tol())
            .unwrap()
            .line_to(Start, tol())
            .unwrap();
        check(
            &validated(vec![lp.loop_]),
            &format!("tangent arc to y = {y}"),
        );
    }
    let _ = ArcSweep::Ccw;
}

fn table(lp: ProfileLoop<f64>) -> Result<ValidatedProfile<f64>, ProfileError> {
    Profile::new(SketchPlane::xy(), vec![lp]).validate(tol())
}

/// **A table carries no directions, and has them minted**: each verb's
/// loop read back as a table (`into_loop`) gives up the directions its
/// verb recorded and validates whole, at `f64` and at `Sym<Interval>`
/// over a box, each direction decided from its vertices.
#[test]
fn a_verbs_loop_read_back_as_a_table_carries_no_directions_and_validates() {
    let t = tol();
    let p = |x: f64, y: f64| Point2::new(x, y);
    let f64_loops: Vec<(&str, ProfileLoop<f64>)> = vec![
        (
            "circle",
            profile::circle(p(0.3, 0.2), 0.05, t)
                .unwrap()
                .loop_
                .into_loop(),
        ),
        (
            "split circle",
            profile::circle_split(p(1.0, 0.5), 0.4, 3, 0.25, t)
                .unwrap()
                .loop_
                .into_loop(),
        ),
        (
            "rectangle",
            profile::rectangle(p(1.0, 0.0), 2.0, 1.0, t)
                .unwrap()
                .loop_
                .into_loop(),
        ),
        (
            "directed leg",
            Open.at(p(0.0, 0.0))
                .toward(1.0, 0.0, t)
                .unwrap()
                .line(2.0, t)
                .unwrap()
                .line_to(p(2.0, 1.0), t)
                .unwrap()
                .line_to(Start, t)
                .unwrap()
                .loop_
                .into_loop(),
        ),
        (
            "bulge",
            Open.at(p(0.0, 0.0))
                .line_to(p(4.0, 0.0), t)
                .unwrap()
                .arc_to(
                    profile::Bulge {
                        p: p(4.0, 4.0),
                        b: 0.4,
                    },
                    t,
                )
                .unwrap()
                .line_to(p(0.0, 4.0), t)
                .unwrap()
                .line_to(Start, t)
                .unwrap()
                .loop_
                .into_loop(),
        ),
        (
            "via",
            Open.at(p(0.0, 0.0))
                .line_to(p(4.0, 0.0), t)
                .unwrap()
                .arc_to(
                    profile::Via {
                        q: p(5.0, 2.0),
                        p: p(4.0, 4.0),
                    },
                    t,
                )
                .unwrap()
                .line_to(p(0.0, 4.0), t)
                .unwrap()
                .line_to(Start, t)
                .unwrap()
                .loop_
                .into_loop(),
        ),
        (
            "tangent arc",
            Open.at(p(0.0, 0.0))
                .line_to(p(2.0, 0.0), t)
                .unwrap()
                .tangent()
                .arc_to(End { p: p(3.0, 1.0) }, t)
                .unwrap()
                .line_to(p(0.0, 2.0), t)
                .unwrap()
                .line_to(Start, t)
                .unwrap()
                .loop_
                .into_loop(),
        ),
        (
            "the B (onto)",
            Open.at(p(0.0, 0.0))
                .toward(0.0, 1.0, t)
                .unwrap()
                .line(2.0, t)
                .unwrap()
                .toward(1.0, 0.0, t)
                .unwrap()
                .arc_to(End { p: p(0.25, 1.0) }, t)
                .unwrap()
                .arc_onto(Start, t)
                .unwrap()
                .toward(-1.0, 0.0, t)
                .unwrap()
                .loop_
                .into_loop(),
        ),
    ];
    for (what, lp) in f64_loops {
        if let Err(e) = table(lp) {
            panic!("{what} read back as a table: {e:?}");
        }
    }
    in_session(|| {
        let h = small();
        let centre = Point2::new(param("cx", 1.0, h), param("cy", 0.5, h));
        let split = profile::circle_split(centre, param("r", 0.4, h), 3, param("ph", 0.25, h), t)
            .unwrap()
            .loop_
            .into_loop();
        let (z, four) = (Lane::from_f64(0.0), Lane::from_f64(4.0));
        let bulge = Open
            .at(Point2::new(z, z))
            .line_to(Point2::new(four, z), t)
            .unwrap()
            .arc_to(
                profile::Bulge {
                    p: Point2::new(four, four),
                    b: param("b", 0.4, h),
                },
                t,
            )
            .unwrap()
            .line_to(Point2::new(z, four), t)
            .unwrap()
            .line_to(Start, t)
            .unwrap()
            .loop_
            .into_loop();
        let tangent = Open
            .at(Point2::new(z, z))
            .line_to(Point2::new(param("L", 2.0, h), z), t)
            .unwrap()
            .tangent()
            .arc_to(
                End {
                    p: Point2::new(Lane::from_f64(3.0), param("Y", 1.0, h)),
                },
                t,
            )
            .unwrap()
            .line_to(Point2::new(z, Lane::from_f64(2.0)), t)
            .unwrap()
            .line_to(Start, t)
            .unwrap()
            .loop_
            .into_loop();
        for (what, lp) in [
            ("split circle", split),
            ("bulge", bulge),
            ("tangent arc", tangent),
        ] {
            if let Err(e) = Profile::new(SketchPlane::xy(), vec![lp]).validate(t) {
                panic!("{what} over ±{h:e} at Sym, read back as a table: {e:?}");
            }
        }
    });
}

/// **A verb-built loop read as a table has its arcs' radials minted at
/// validation; the constructed door keeps the verb's.** A tangent arc
/// off an oblique hop: through `ConstructedProfile` each validated
/// radial is the one the verb recorded (its departure turned a quarter),
/// bit for bit; through `Profile::new` of the same loop (`into()`, which
/// gives the provenance up) each is the vertex's offset from the centre
/// over its own length, as validation mints any table's. The two are
/// spellings of one direction, unit to rounding, and here they differ in
/// their last bits: a caller that wants the verb's directions validates
/// the loop it built ([`ConstructedProfile`]).
#[test]
fn a_tables_arcs_radials_are_minted_and_the_constructed_door_keeps_the_verbs() {
    let t = tol();
    let built = || {
        Open.at(Point2::new(0.0, 0.0))
            .line_to(Point2::new(3.0, 1.0), t)
            .unwrap()
            .tangent()
            .arc_to(
                End {
                    p: Point2::new(2.0, 3.0),
                },
                t,
            )
            .unwrap()
            .line_to(Start, t)
            .unwrap()
    };
    let (vs, ve) = radials(built().loop_.segments()[1]);
    let constructed = validated(vec![built().loop_]);
    let table = Profile::new(SketchPlane::xy(), vec![built().into()])
        .validate(t)
        .expect("the table validates");
    let arc_of = |vp: &ValidatedProfile<f64>| {
        let s = vp.loops()[0]
            .segments()
            .iter()
            .find(|s| matches!(s.kind, profile::SegmentKind::Arc { .. }))
            .copied()
            .expect("an arc");
        let profile::SegmentKind::Arc { arc, .. } = s.kind else {
            unreachable!("found as an arc")
        };
        (s, arc)
    };
    let (cs, _) = arc_of(&constructed);
    let (crs, cre) = arc_radials(cs.kind);
    assert_eq!(
        (bits(crs), bits(cre)),
        (bits(vs), bits(ve)),
        "the constructed door keeps the verb's radials"
    );
    let (ts, tarc) = arc_of(&table);
    let (trs, tre) = arc_radials(ts.kind);
    let minted = |p: Point2<f64>| (p - tarc.centre).normalize();
    assert_eq!(
        (bits(trs), bits(tre)),
        (bits(minted(ts.start)), bits(minted(ts.end))),
        "the table's radials are minted from its points"
    );
    assert_ne!(
        (bits(trs), bits(tre)),
        (bits(vs), bits(ve)),
        "the two spellings differ here, so the row tells them apart"
    );
}

/// **A hop between two points that share a variable mints its axis with
/// no width**: the slab whose width `W` carries a box, drawn through its
/// four corners. The side from (W, 0) to (W, 1) is (0, 1) at every `W`,
/// and the mint asks the chord's `W − W` whether it is zero as an
/// expression, where the quotient would carry the box's width twice.
#[test]
fn a_hop_along_an_axis_mints_its_director_with_no_width() {
    in_session(|| {
        let w = param("W", 1.0, small());
        let (z, one) = (Lane::from_f64(0.0), Lane::from_f64(1.0));
        let lp = Open
            .at(Point2::new(z, z))
            .line_to(Point2::new(w, z), tol())
            .unwrap()
            .line_to(Point2::new(w, one), tol())
            .unwrap()
            .line_to(Point2::new(z, one), tol())
            .unwrap()
            .line_to(Start, tol())
            .unwrap();
        let vp = validated(vec![lp.loop_]);
        let want = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
        for (k, (x, y)) in want.into_iter().enumerate() {
            let d = line_director(vp.loops()[0].segments()[k].kind);
            assert_eq!(bounds(d), [(x, x), (y, y)], "side {k}");
        }
    });
}

/// A recorded direction's bits, `None` where none is recorded: the form
/// an expectation is written in and a loop's directions are read into.
type Rec = Option<Vec<u64>>;

/// One recorded direction's bits, for an exact comparison.
fn recorded_bits(s: ConstructedSegment<f64>) -> Rec {
    match s {
        ConstructedSegment::Line { stride } => Some(bits(stride.director().get()).to_vec()),
        ConstructedSegment::Arc { radials, .. } => {
            radials.map(|[start, end]| [bits(start.get()), bits(end.get())].concat())
        }
        ConstructedSegment::Ellipse { .. } => None,
    }
}

fn arc_rec(start: Vec2<f64>, end: Vec2<f64>) -> Rec {
    Some([bits(start), bits(end)].concat())
}

fn line_rec(x: f64, y: f64) -> Rec {
    Some(bits(Vec2::new(x, y)).to_vec())
}

/// What a point-to-point verb records at `f64` for the hop `a → b`: the
/// chord over its length.
fn hop(a: (f64, f64), b: (f64, f64)) -> Rec {
    Some(bits((Point2::new(b.0, b.1) - Point2::new(a.0, a.1)).normalize()).to_vec())
}

/// `lp`'s recorded directions are `want`, bit for bit, `None` included.
fn records(lp: &ConstructedLoop<f64>, want: &[Rec], what: &str) {
    let got: Vec<_> = lp.segments().iter().map(|&s| recorded_bits(s)).collect();
    assert_eq!(got, want, "{what}: {:?}", lp.segments());
}

/// **What each verb records on its loop**, before validation reads it:
/// the exact direction where the verb holds one, and on every other line
/// its chord's minted director (at `f64` its chord over its length,
/// [`hop`]); `None` on an arc that holds only points (validation then
/// mints its radials). A verb that stopped recording, or one that
/// recorded where it holds no direction, goes red here; the validated
/// rows above cannot see either, since validation mints a missing
/// direction to the same value.
#[test]
fn each_verb_records_what_it_holds_on_the_loop() {
    let x = |x: f64, y: f64| Vec2::new(x, y);
    let circle = profile::circle(Point2::new(0.3, 0.2), 0.05, tol()).unwrap();
    records(
        &circle.loop_,
        &[
            arc_rec(x(1.0, 0.0), x(-1.0, 0.0)),
            arc_rec(x(-1.0, 0.0), x(1.0, 0.0)),
        ],
        "circle",
    );
    let split = profile::circle_split(Point2::new(1.0, 0.5), 0.4, 3, 0.25, tol()).unwrap();
    let unit = |k: usize| {
        let theta = 0.25 + 2.0 * core::f64::consts::PI * (k as f64) / 3.0;
        let (s, c) = Real::sin_cos(theta);
        x(c, s)
    };
    records(
        &split.loop_,
        &[
            arc_rec(unit(0), unit(1)),
            arc_rec(unit(1), unit(2)),
            arc_rec(unit(2), unit(0)),
        ],
        "split circle",
    );
    let rect = profile::rectangle(Point2::new(1.0, 0.0), 2.0, 1.0, tol()).unwrap();
    records(
        &rect.loop_,
        &[
            line_rec(1.0, 0.0),
            line_rec(0.0, 1.0),
            line_rec(-1.0, 0.0),
            line_rec(0.0, -1.0),
        ],
        "rectangle",
    );
    // A leg along a director records it, and a hop and a leg to a point
    // target continuing a director each its chord's minted director.
    let legs = Open
        .at(Point2::new(0.0, 0.0))
        .toward(1.0, 0.0, tol())
        .unwrap()
        .line(2.0, tol())
        .unwrap()
        .tangent()
        .line_to(Point2::new(3.0, 0.0), tol())
        .unwrap()
        .line_to(Point2::new(3.0, 1.0), tol())
        .unwrap()
        .line_to(Start, tol())
        .unwrap();
    records(
        &legs.loop_,
        &[
            line_rec(1.0, 0.0),
            hop((2.0, 0.0), (3.0, 0.0)),
            hop((3.0, 0.0), (3.0, 1.0)),
            hop((3.0, 1.0), (0.0, 0.0)),
        ],
        "directed leg, point target, hops",
    );
    // Bulge and via: the lowering's own radials at the literal sign.
    let (a, b) = (Point2::new(4.0, 0.0), Point2::new(4.0, 4.0));
    let lowered = |bulge: f64| {
        let [s, e] =
            Arc2::from_chord_radials(a, b, bulge, geom_core::ArcSweep::of_constant(bulge)).1;
        arc_rec(s.get(), e.get())
    };
    for bulge in [0.4, -0.3] {
        let lp = Open
            .at(Point2::new(0.0, 0.0))
            .line_to(a, tol())
            .unwrap()
            .arc_to(profile::Bulge { p: b, b: bulge }, tol())
            .unwrap()
            .line_to(Point2::new(0.0, 4.0), tol())
            .unwrap()
            .line_to(Start, tol())
            .unwrap();
        records(
            &lp.loop_,
            &[
                hop((0.0, 0.0), (4.0, 0.0)),
                lowered(bulge),
                hop((4.0, 4.0), (0.0, 4.0)),
                hop((0.0, 4.0), (0.0, 0.0)),
            ],
            &format!("bulge {bulge}"),
        );
    }
    let q = Point2::new(5.0, 2.0);
    let via = Open
        .at(Point2::new(0.0, 0.0))
        .line_to(a, tol())
        .unwrap()
        .arc_to(profile::Via { q, p: b }, tol())
        .unwrap()
        .line_to(Point2::new(0.0, 4.0), tol())
        .unwrap()
        .line_to(Start, tol())
        .unwrap();
    records(
        &via.loop_,
        &[
            hop((0.0, 0.0), (4.0, 0.0)),
            lowered(profile::bulge_from_via(a, q, b)),
            hop((4.0, 4.0), (0.0, 4.0)),
            hop((0.0, 4.0), (0.0, 0.0)),
        ],
        "via",
    );
    // A centred arc holds its points and its centre, not its radials.
    let center = Open
        .at(Point2::new(0.0, 0.0))
        .line_to(a, tol())
        .unwrap()
        .arc_to(
            profile::Center {
                c: Point2::new(5.0, 2.0),
                winding: ArcSweep::Ccw,
                p: b,
            },
            tol(),
        )
        .unwrap()
        .line_to(Point2::new(0.0, 4.0), tol())
        .unwrap()
        .line_to(Start, tol())
        .unwrap();
    records(
        &center.loop_,
        &[
            hop((0.0, 0.0), (4.0, 0.0)),
            None,
            hop((4.0, 4.0), (0.0, 4.0)),
            hop((0.0, 4.0), (0.0, 0.0)),
        ],
        "centred arc",
    );
    // Tangent arcs: σ·(t.y, −t.x) at each end, the tangent turned away
    // from the turn's centre; left from east, the end tangent north.
    let tangent = Open
        .at(Point2::new(0.0, 0.0))
        .line_to(Point2::new(2.0, 0.0), tol())
        .unwrap()
        .tangent()
        .arc_to(
            End {
                p: Point2::new(3.0, 1.0),
            },
            tol(),
        )
        .unwrap()
        .line_to(Point2::new(0.0, 2.0), tol())
        .unwrap()
        .line_to(Start, tol())
        .unwrap();
    records(
        &tangent.loop_,
        &[
            hop((0.0, 0.0), (2.0, 0.0)),
            arc_rec(x(0.0, -1.0), x(1.0, -0.0)),
            hop((3.0, 1.0), (0.0, 2.0)),
            hop((0.0, 2.0), (0.0, 0.0)),
        ],
        "tangent arc",
    );
    // The B: a tangent arc then `arc_onto(Start)`, each recording its
    // radials (the onto arc's are the tangent construction's swapped);
    // checked against the vertices, not bitwise.
    let b_loop = Open
        .at(Point2::new(0.0, 0.0))
        .toward(0.0, 1.0, tol())
        .unwrap()
        .line(2.0, tol())
        .unwrap()
        .toward(1.0, 0.0, tol())
        .unwrap()
        .arc_to(
            End {
                p: Point2::new(0.25, 1.0),
            },
            tol(),
        )
        .unwrap()
        .arc_onto(Start, tol())
        .unwrap()
        .toward(-1.0, 0.0, tol())
        .unwrap()
        .loop_;
    assert_eq!(recorded_bits(b_loop.segments()[0]), line_rec(0.0, 1.0));
    let n = b_loop.vertices().len();
    for k in 1..n {
        let Segment::Arc(arc) = b_loop.segments()[k].segment() else {
            panic!("the B's segment {k} is an arc");
        };
        let (rs, re) = radials(b_loop.segments()[k]);
        let ends = [b_loop.vertices()[k], b_loop.vertices()[(k + 1) % n]];
        for (v, r) in ends.into_iter().zip([rs, re]) {
            let want = (v - arc.centre) / arc.radius;
            assert!(
                (r - want).norm() < 1e-15,
                "the B's segment {k}: {r:?} vs {want:?}"
            );
        }
    }
    // A line×line fillet records the radials it holds: each leg's
    // director turned a quarter away from the centre, the leg's own unit
    // and no root. Its run in records the incoming leg's director beside
    // its length along it (the first side's too, retrimmed at the seam),
    // the unit `angle` built (`of_angle`, no axis decided: `π/2` at `f64`
    // is not the axis, so neither is its director). The arc_fillet's
    // side arc holds its tangency points, not a direction: nothing
    // recorded.
    let (east, north) = (0.0_f64, core::f64::consts::FRAC_PI_2);
    let (west, south) = (core::f64::consts::PI, -north);
    let t = tol();
    let rounded = Open
        .at(Point2::new(0.0, -1.0))
        .angle(east, t)
        .unwrap()
        .fillet(0.25, t)
        .unwrap()
        .at(Point2::new(1.0, 0.0), t)
        .unwrap()
        .angle(north, t)
        .unwrap()
        .fillet(0.25, t)
        .unwrap()
        .at(Point2::new(0.0, 1.0), t)
        .unwrap()
        .angle(west, t)
        .unwrap()
        .fillet(0.25, t)
        .unwrap()
        .at(Point2::new(-1.0, 0.0), t)
        .unwrap()
        .angle(south, t)
        .unwrap()
        .fillet(0.25, t)
        .unwrap()
        .to(Start, t)
        .unwrap();
    let leg = |theta: f64| {
        let (sin, cos) = Real::sin_cos(theta);
        Vec2::new(cos, sin)
    };
    // Counterclockwise corners: the radial is the director turned
    // clockwise, (y, −x).
    let away = |u: Vec2<f64>| Vec2::new(u.y, -u.x);
    let sides = [east, north, west, south];
    let want: Vec<Rec> = (0..4)
        .flat_map(|k| {
            let (u_in, u_out) = (leg(sides[k]), leg(sides[(k + 1) % 4]));
            [line_rec(u_in.x, u_in.y), arc_rec(away(u_in), away(u_out))]
        })
        .collect();
    records(&rounded.loop_, &want, "the rounded square");
    let side = Open
        .arc_fillet(
            profile::Center {
                c: Point2::new(0.0, 0.0),
                winding: ArcSweep::Cw,
                p: Point2::new(0.0, 2.0),
            },
            0.5,
            t,
        )
        .unwrap()
        .toward(1.0, 0.0, t)
        .unwrap()
        .to(Point2::new(4.0, 0.0), t)
        .unwrap()
        .line_to(Point2::new(4.0, 3.0), t)
        .unwrap()
        .line_to(Point2::new(-1.0, 3.0), t)
        .unwrap()
        .line_to(Start, t)
        .unwrap();
    records(
        &side.loop_,
        &[
            None,
            None,
            hop(
                (side.loop_.vertices()[2].x, side.loop_.vertices()[2].y),
                (4.0, 0.0),
            ),
            hop((4.0, 0.0), (4.0, 3.0)),
            hop((4.0, 3.0), (-1.0, 3.0)),
            hop((-1.0, 3.0), (0.0, 2.0)),
        ],
        "arc_fillet",
    );
}

// ---- the direction mint: one document, one branch ---------------------

/// The symbolic sessions a build runs in: eager (each Zero offered to
/// the tier as it is decided) and deferring (the coincidence door's
/// replay, which proves nothing as it decides).
#[derive(Clone, Copy, Debug)]
enum Session {
    Eager,
    Deferring,
}

const SESSIONS: [Session; 2] = [Session::Eager, Session::Deferring];

fn run<R>(kind: Session, f: impl FnOnce() -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    match kind {
        Session::Eager => with_session_rules(budget, SymRules::shipped(), f).0,
        Session::Deferring => {
            geom_core::sym::deferred::with_deferred_session(
                budget,
                SymRules::shipped(),
                geom_core::SymRetry::none(),
                f,
            )
            .0
        }
    }
}

/// A parameter at `Sym<f64>`.
fn pf(name: &str, v: f64) -> Sym<f64> {
    Sym::param(ParamSymbol::new(test_utils::symbol_id(name)), v)
}

/// The quadrilateral (0, 0) → (x1, 0) → (x2, y) → (0, y), as its verbs
/// answer it.
fn quad<T: Decide>(x1: T, x2: T, y: T) -> Result<ConstructedLoop<T>, profile::PathError<T>> {
    let z = T::from_f64(0.0);
    Ok(Open
        .at(Point2::new(z, z))
        .line_to(Point2::new(x1, z), tol())?
        .line_to(Point2::new(x2, y), tol())?
        .line_to(Point2::new(z, y), tol())?
        .line_to(Start, tol())?
        .loop_)
}

/// The gate a verb's escalation names, or what the verb answered
/// instead, rendered.
fn escalated_gate<T: Real>(
    built: Result<ConstructedLoop<T>, profile::PathError<T>>,
) -> Result<Gate, String> {
    match built {
        Err(profile::PathError::Escalated { gate, .. }) => Ok(gate),
        Err(other) => Err(format!("{other:?}")),
        Ok(_) => Err("built".to_owned()),
    }
}

/// [`quad`]'s second side's stored director, the quad one unit tall.
fn quad_director<T: geom::StoresFoot>(x1: T, x2: T) -> Vec2<T> {
    let lp = quad(x1, x2, T::from_f64(1.0)).expect("the quad builds");
    line_director(validated(vec![lp]).loops()[0].segments()[1].kind)
}

/// The same director as the verb stored it, unvalidated: at a scalar the
/// planar reader does not read at.
fn constructed_director<T: Decide>(x1: T, x2: T) -> Vec2<T> {
    let lp = quad(x1, x2, T::from_f64(1.0)).expect("the quad builds");
    match lp.segments()[1] {
        profile::ConstructedSegment::Line { stride } => stride.director().get(),
        ref other => panic!("a side is a line: {other:?}"),
    }
}

/// [`quad_director`], as bounds.
fn quad_hop<T: geom::StoresFoot + Bounds>(x1: T, x2: T) -> [(f64, f64); 2] {
    bounds(quad_director(x1, x2))
}

const AXIS_UP: [(f64, f64); 2] = [(0.0, 0.0), (1.0, 1.0)];

/// The predicate and sign of each decision a build took.
fn answers(
    d: &[geom_core::sym::revalue::Decision],
) -> Vec<(geom_core::Predicate, Option<geom_core::Sign>)> {
    d.iter().map(|d| (d.predicate, d.sign)).collect()
}

/// The signs of the `profile::Gate::SegmentDirectionAxis` readings a build took: one
/// per director stored as an axis, `None` for one that escalated.
fn axis_readings(d: &[geom_core::sym::revalue::Decision]) -> Vec<Option<geom_core::Sign>> {
    d.iter()
        .filter(|d| d.predicate == profile::Gate::SegmentDirectionAxis.erased())
        .map(|d| d.sign)
        .collect()
}

/// The three literal axis sides of [`quad`], each signed by one
/// reading of its other component: +x, then −x, then −y.
const LITERAL_SIDES: [Option<geom_core::Sign>; 3] = [
    Some(geom_core::Sign::Positive),
    Some(geom_core::Sign::Negative),
    Some(geom_core::Sign::Negative),
];

/// **A coincidence of values takes one branch at every valuation, in
/// both sessions** (ERROR-DESIGN E12): a hop between two corners whose
/// `x` are different parameters, equal at the nominal, has a chord
/// component that reads exactly `0.0` there and is no identity. Built at
/// `Sym<f64>` at the nominal and with one corner moved, every decision
/// the two builds take answers the same sign, and both store the
/// quotient and read no sign for this side. A mint that took a
/// component reading `0.0` for a zero stores a constant at the nominal
/// where the computation varies with the parameters, and is red on the
/// readings.
#[test]
fn a_value_coincident_hop_takes_one_branch_at_every_valuation() {
    use geom_core::sym::revalue::record;
    for kind in SESSIONS {
        let build = |x2: f64| record(|| run(kind, || quad_hop(pf("x1", 1.0), pf("x2", x2))));
        let ((d0, at0), (d1, at1)) = (build(1.0), build(1.0 + 1.0e-7));
        assert_eq!(answers(&at0), answers(&at1), "{kind:?}: one branch");
        assert_eq!(
            axis_readings(&at0),
            LITERAL_SIDES,
            "{kind:?}: no sign read here"
        );
        assert_eq!(d0[0], (0.0, 0.0), "{kind:?}: the nominal's quotient");
        assert!(d1[0].0 > 0.0, "{kind:?}: the moved build leans: {d1:?}");
    }
}

/// **One document, one branch: an identity mints its axis at every
/// valuation, in both sessions.** The hop `(x, 0) → ((x + w) − w, 1)` at
/// `Sym<f64>`, whose chord `x` is zero as an expression. At
/// `(x, w) = (1, 1)` `f64` computes it as `0.0`; at `(0.1, 0.3)` it
/// rounds to `2.8e-17`. Both store the axis, sign it by one reading of
/// the other component, and take the same decisions with the same
/// answers; so does the hop `(w, 0) → (w, 1)`.
///
/// A mint that asks the expression only where the value channel reads
/// zero (what a sign reading does: the tier is consulted only where the
/// value reads no definite sign) stores the quotient at `(0.1, 0.3)`,
/// one ulp off the axis, and is red there.
#[test]
fn an_identity_that_rounds_mints_its_axis_at_every_valuation() {
    use geom_core::sym::revalue::record;
    let rounds = |x: f64, w: f64| ((x + w) - w) - x;
    assert_eq!(rounds(1.0, 1.0), 0.0);
    assert_ne!(rounds(0.1, 0.3), 0.0);
    let up = [
        LITERAL_SIDES[0],
        LITERAL_SIDES[0],
        LITERAL_SIDES[1],
        LITERAL_SIDES[2],
    ];
    for kind in SESSIONS {
        let at = |x: f64, w: f64| {
            record(|| {
                run(kind, || {
                    let (x, w) = (pf("x", x), pf("w", w));
                    quad_hop(x, (x + w) - w)
                })
            })
        };
        let ((d0, at0), (d1, at1)) = (at(1.0, 1.0), at(0.1, 0.3));
        assert_eq!(d0, AXIS_UP, "{kind:?}: reads zero: the axis");
        assert_eq!(d1, AXIS_UP, "{kind:?}: rounds: the axis");
        assert_eq!(answers(&at0), answers(&at1), "{kind:?}: one branch");
        assert_eq!(axis_readings(&at1), up, "{kind:?}: one sign read per axis");
        let (d, same) = record(|| {
            run(kind, || {
                let w = pf("w", 1.0);
                quad_hop(w, w)
            })
        });
        assert_eq!(d, AXIS_UP, "{kind:?}: one variable twice");
        assert_eq!(axis_readings(&same), up, "{kind:?}: one variable twice");
    }
}

/// **The slab's side is proved in every symbolic session, over a box
/// and over a point, and is never read as a sign**: `W − W` over a box
/// straddles zero, so a sign reading of it escalates, and a deferring
/// session returns the escalation without asking the tier. The mint
/// asks the expression: the axis in all four, and every
/// `profile::Gate::SegmentDirectionAxis` reading the build takes is of an axis's
/// other component and is definite.
///
/// A mint that learned the zero from a sign reading stores the
/// quotient, straddling the axis, in the deferring session over a box,
/// and is red there. A plain `Interval` carries no expression: there
/// the side is the quotient, as wide as the box makes it.
#[test]
fn the_slabs_side_is_proved_in_every_session_and_never_escalates() {
    use geom_core::sym::revalue::record;
    let side = |kind: Session, h: f64| {
        record(|| {
            run(kind, || {
                let w = param("W", 1.0, h);
                quad_hop(w, w)
            })
        })
    };
    let cases = SESSIONS.map(|kind| [small(), 0.0].map(|h| (kind, h, side(kind, h))));
    for (kind, h, (d, _)) in cases.iter().flatten() {
        assert_eq!(*d, AXIS_UP, "{kind:?}, half-width {h:e}");
    }
    for (kind, h, (_, readings)) in cases.iter().flatten() {
        assert_eq!(
            axis_readings(readings),
            [
                LITERAL_SIDES[0],
                LITERAL_SIDES[0],
                LITERAL_SIDES[1],
                LITERAL_SIDES[2]
            ],
            "{kind:?}, half-width {h:e}: every reading definite"
        );
    }
    let w = Interval::from_bounds(1.0 - small(), 1.0 + small());
    let d = quad_hop(w, w);
    assert!(
        d[0].0 < 0.0 && 0.0 < d[0].1,
        "a plain interval: the quotient, straddling the axis: {d:?}"
    );
}

/// **A `max` in a corner is no identity, on either side of its
/// comparison**: the hop `(max(a, b), 0) → (b, 1)` at `Sym<Interval>`
/// over point boxes. Where `a < b` the chord's `x`, `max(a, b) − b`,
/// reads `[0, 0]` as a value; the question reads no value, so not the
/// arm the `max` takes either, and the mint stores the quotient, whose
/// value is the axis's. Where `a > b` the chord is `b − a`, the quotient
/// leaning back. No sign is read for this side on either.
///
/// A mint that took a component's Zero for proof is red where `a < b`
/// (a fourth reading).
#[test]
fn a_max_in_a_corner_is_no_identity_the_mint_proves() {
    let at = |a: f64| {
        geom_core::sym::revalue::record(|| {
            in_session(|| {
                let (a, b) = (param("a", a, 0.0), param("b", 1.0, 0.0));
                quad_hop(Real::max(a, b), b)
            })
        })
    };
    let (d, kept) = at(0.5);
    assert_eq!(d, AXIS_UP, "a < b: the quotient, whose value is the axis's");
    assert_eq!(
        axis_readings(&kept),
        LITERAL_SIDES,
        "a < b: no sign read here"
    );
    let (d, kept) = at(1.5);
    assert_eq!(
        axis_readings(&kept),
        LITERAL_SIDES,
        "a > b: no sign read here"
    );
    assert!(
        d[0].1 < 0.0,
        "a > b: the quotient, (b − a) leaning back: {d:?}"
    );
}

/// **The axis is signed by one reading of the other component, and
/// where that reading does not decide the verb refuses.** The hop
/// `(W, 0) → (W, H)` with `H` over a box:
///
/// - `H` definitely negative: the axis `(0, −1)`. A mint that signed
///   every axis `+1` is red here.
/// - `H` straddling zero: `line_to` refuses with the reading's
///   escalation under `profile::Gate::SegmentDirectionAxis`, in an eager and in a
///   deferring session, and does not store a quotient whose enclosure
///   is the whole circle. A mint that fell back to the quotient where
///   the reading escalates is red here.
///
/// At a plain `Interval` the same hop reads no sign (it carries no
/// expression): what refuses the chord that may have no length is the
/// junction's own gate, on the quotient.
#[test]
fn the_axis_is_signed_by_one_reading_and_an_undecided_sign_refuses() {
    for kind in SESSIONS {
        let d = run(kind, || {
            let w = param("W", 1.0, small());
            let lp = quad(w, w, param("H", -1.0, small())).expect("the quad builds");
            let vp = validated(vec![lp]);
            // Wound clockwise as drawn, so the outer loop is stored
            // reversed: the drawn hop is the stored one negated.
            vp.loops()[0]
                .segments()
                .iter()
                .map(|s| bounds(line_director(s.kind)))
                .find(|d| d[0] == (0.0, 0.0) && d[1].0 > 0.0)
        });
        assert_eq!(
            d,
            Some(AXIS_UP),
            "{kind:?}: the drawn (0, −1), stored reversed"
        );
        let refused = run(kind, || {
            let w = param("W", 1.0, small());
            escalated_gate(quad(w, w, param("H", 0.0, 0.5)))
        });
        assert_eq!(
            refused,
            Ok(Gate::SegmentDirectionAxis),
            "{kind:?}: the undecided sign refuses"
        );
    }
    let w = Interval::from_bounds(1.0 - small(), 1.0 + small());
    assert_eq!(
        escalated_gate(quad(w, w, Interval::from_bounds(-0.5, 0.5))),
        Ok(Gate::PathJunctionTurn),
        "a plain interval reads no sign"
    );
}

/// **A symbolic scalar over a dual mints the axis, with no tangent**:
/// `Sym<Dual64>` carries an expression, the hop `(w, 0) → (w, 1)` is
/// proved as at any symbolic scalar, and the stored director is the
/// literal `(0, 1)`, whose derivative along `w` is zero, as the
/// direction's is. A plain `Dual64` carries none and stores the
/// quotient, whose value and tangent are the same.
#[test]
fn a_symbolic_dual_mints_the_axis_and_a_plain_dual_the_quotient() {
    use geom_core::Dual64;
    let parts = |d: Vec2<Dual64>| [(d.x.value, d.x.deriv), (d.y.value, d.y.deriv)];
    let literal = [(0.0, 0.0), (1.0, 0.0)];
    let sym = in_session(|| {
        let w = Sym::param(
            ParamSymbol::new(test_utils::symbol_id("w")),
            Dual64::variable(1.0),
        );
        let d = constructed_director(w, w);
        Vec2::new(d.x.value(), d.y.value())
    });
    assert_eq!(parts(sym), literal, "Sym<Dual64>: the axis");
    let w = Dual64::variable(1.0);
    assert_eq!(parts(quad_director(w, w)), literal, "Dual64: the quotient");
}

/// **A radial takes one branch at every valuation, in both sessions**:
/// an arc about `(cx, 2)` from `(ax, 0)`, where `ax` and `cx` are
/// different parameters equal at the nominal, so the start radial's `x`
/// reads exactly `0.0` there and is no identity. The centred arc records
/// no direction, so validation mints both radials; the end radial
/// `(cx + 2, 2) − (cx, 2)` has its `y` an identity. Moved apart, every
/// decision answers alike, the start radial takes the quotient at both
/// valuations and the end radial the axis at both.
#[test]
fn a_radial_takes_one_branch_at_every_valuation() {
    use geom_core::sym::revalue::record;
    for kind in SESSIONS {
        let build = |ax: f64| {
            record(|| {
                run(kind, || {
                    let (ax, cx) = (pf("ax", ax), pf("cx", 5.0));
                    let (z, two) = (Sym::from_f64(0.0), Sym::from_f64(2.0));
                    let lp = Open
                        .at(Point2::new(ax, z))
                        .arc_to(
                            profile::Center {
                                c: Point2::new(cx, two),
                                winding: ArcSweep::Ccw,
                                p: Point2::new(cx + two, two),
                            },
                            tol(),
                        )
                        .unwrap()
                        .line_to(Start, tol())
                        .unwrap();
                    let vp: ValidatedProfile<Sym<f64>> = validated(vec![lp.loop_]);
                    let arc = vp.loops()[0]
                        .segments()
                        .iter()
                        .find(|s| matches!(s.kind, profile::SegmentKind::Arc { .. }))
                        .expect("the arc")
                        .kind;
                    let (s, e) = arc_radials(arc);
                    (bounds(s), bounds(e))
                })
            })
        };
        let (((s0, e0), at0), ((s1, e1), at1)) = (build(5.0), build(5.0 + 1.0e-7));
        assert_eq!(answers(&at0), answers(&at1), "{kind:?}: one branch");
        assert_eq!(
            s0[0],
            (0.0, 0.0),
            "{kind:?}: the nominal start radial's quotient"
        );
        assert!(s1[0].0 != 0.0, "{kind:?}: moved, it leans: {s1:?}");
        for e in [e0, e1] {
            assert_eq!(
                e,
                [(1.0, 1.0), (0.0, 0.0)],
                "{kind:?}: the end radial's axis"
            );
        }
    }
}

/// **At `f64` a minted direction is the quotient, and these are its
/// bits**: `f64` carries no expression, so no axis is ever stored. An
/// arc's radial is validation's `(v − c)/|·|`. A hop's director is its
/// verb's: the drawn chord over its length, and where validation stores
/// the loop reversed (drawn clockwise) that director negated. Where a
/// component is zero that is `±0`, the sign of the drawn difference
/// (`b − a` is `−0` exactly where `b` is `−0` and `a` is `+0`), flipped
/// by a reversal; the other component is `±1` exactly (`√(0 + y²)` is
/// `|y|`). So against the quotient of the stored ends, a hop's director
/// differs only in the sign of a zero, on a reversed loop: value-equal.
/// Rectangles of either winding and of every scale, corners on the
/// signed zeros among them, and centred arcs whose radials lie on the
/// axes.
#[test]
fn at_f64_a_minted_direction_is_the_quotient_with_its_zeros_sign() {
    let check = |vp: &ValidatedProfile<f64>, reversed: bool, what: &str| {
        for (k, s) in vp.loops()[0].segments().iter().enumerate() {
            let want = |v: Vec2<f64>| v / v.norm();
            match s.kind {
                profile::SegmentKind::Line { stride } => {
                    let d = stride.director().get();
                    let stored = s.end - s.start;
                    let drawn = if reversed { s.start - s.end } else { stored };
                    let minted = if reversed { -want(drawn) } else { want(drawn) };
                    assert_eq!(bits(d), bits(minted), "{what}: side {k}");
                    assert!(
                        d.equals_exactly(want(stored)),
                        "{what}: side {k}: value-equal to the stored ends' quotient"
                    );
                    let zero = |c: f64| if reversed { -c } else { c }.to_bits();
                    if drawn.x == 0.0 {
                        assert_eq!(d.x.to_bits(), zero(drawn.x), "{what}: side {k}'s zero");
                        assert_eq!(d.y.abs(), 1.0, "{what}: side {k}");
                    }
                    if drawn.y == 0.0 {
                        assert_eq!(d.y.to_bits(), zero(drawn.y), "{what}: side {k}'s zero");
                        assert_eq!(d.x.abs(), 1.0, "{what}: side {k}");
                    }
                }
                profile::SegmentKind::Arc {
                    arc,
                    radials: [start, end],
                    ..
                } => {
                    for (v, r) in [(s.start, start), (s.end, end)] {
                        assert_eq!(bits(r.get()), bits(want(v - arc.centre)), "{what}: arc {k}");
                    }
                }
                profile::SegmentKind::Ellipse { .. } => profile::test_support::no_ellipse_arc(),
            }
        }
    };
    let rect = |x0: f64, y0: f64, w: f64, h: f64| {
        Open.at(Point2::new(x0, y0))
            .line_to(Point2::new(x0 + w, y0), tol())
            .unwrap()
            .line_to(Point2::new(x0 + w, y0 + h), tol())
            .unwrap()
            .line_to(Point2::new(x0, y0 + h), tol())
            .unwrap()
            .line_to(Start, tol())
            .unwrap()
    };
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    for _ in 0..200 {
        let scale = 10f64.powf(6.0 * next() - 3.0);
        let (x0, y0) = ((next() - 0.5) * 8.0 * scale, (next() - 0.5) * 8.0 * scale);
        let (w, h) = ((0.1 + next()) * scale, (0.1 + next()) * scale);
        let (w, h) = (
            if next() < 0.5 { w } else { -w },
            if next() < 0.5 { h } else { -h },
        );
        check(
            &validated(vec![rect(x0, y0, w, h).loop_]),
            w * h < 0.0,
            &format!("rect {x0:e} {y0:e} {w:e} {h:e}"),
        );
    }
    // Corners on the signed zeros: a side drawn from `+0` to `−0` stores
    // `−0`.
    for (x0, y0) in [(0.0, 0.0), (-0.0, 0.0), (0.0, -0.0), (-0.0, -0.0)] {
        for (w, h) in [(1.0, 2.0), (-1.0, 2.0), (1.0, -2.0)] {
            check(
                &validated(vec![rect(x0, y0, w, h).loop_]),
                w * h < 0.0,
                &format!("rect at ({x0:?}, {y0:?})"),
            );
        }
    }
    let quad = Open
        .at(Point2::new(-0.0, 0.0))
        .line_to(Point2::new(1.0, 0.0), tol())
        .unwrap()
        .line_to(Point2::new(1.0, 1.0), tol())
        .unwrap()
        .line_to(Point2::new(0.0, 1.0), tol())
        .unwrap()
        .line_to(Start, tol())
        .unwrap();
    let vp = validated(vec![quad.loop_]);
    check(&vp, false, "a side from +0 to −0");
    let last = line_director(vp.loops()[0].segments().last().unwrap().kind);
    assert_eq!(
        bits(last),
        bits(Vec2::new(-0.0, -1.0)),
        "the side (0, 1) → (−0, 0) stores −0 in its zero component"
    );
    // Centred arcs whose radials lie on the axes, the centre on a signed
    // zero.
    for cx in [0.0, -0.0] {
        let lp = Open
            .at(Point2::new(cx, -2.0))
            .arc_to(
                profile::Center {
                    c: Point2::new(cx, 0.0),
                    winding: ArcSweep::Ccw,
                    p: Point2::new(2.0, 0.0),
                },
                tol(),
            )
            .unwrap()
            .line_to(Start, tol())
            .unwrap();
        check(
            &validated(vec![lp.loop_]),
            false,
            &format!("arc about ({cx:?}, 0)"),
        );
    }
}

/// **Each arc verb's stored arc is exact over a box on the quantity
/// that fixes its radius.** For the circle, the split circle, a bulge
/// leg of either sign, a via arc on either side of its chord, a tangent
/// arc to either side, the onto arc, a swept-angle arc to either side
/// and a line×line fillet, at
/// `Sym<Interval>` over a box about a tenth of the quantity wide, with
/// the registered-identity door shut (open for the fillet, whose own
/// door reads the tangency it registers):
///
/// - the stored radius is positive over the whole box;
/// - each vertex reads on its carrier ([`Arc2::off_carrier`] decides
///   Zero), though the read's enclosure is far wider than the band;
/// - where the verb records its radials, the centre plus the radius
///   along each is its vertex, in both components;
/// - the rim less the radius, `√(…) − radius`, does not decide: the
///   reading this row's readers no longer take;
/// - and each member of the box, built at `f64`, stores a centre, a
///   radius, a sweep and radials inside the boxed build's enclosures.
///
/// - and a verb whose radius is the authored quantity stores it as
///   written: the stored radius less the parameter is the zero form.
///
/// Red on a verb that stores its radius as a magnitude: with
/// `radius.abs()` in `circle_loop`, `rho.abs()` in `tangent_arc` or
/// `.abs()` on `Arc2::from_chord_radials`' radius, that verb's
/// along-the-radial readings come back undecided; with `r.abs()` in a
/// verb that records no radial (the swept-angle and arc-length legs,
/// the `Radius` arrival, the fillet), its stored radius is no longer
/// the parameter as a form.
#[test]
fn each_arc_verbs_stored_arc_is_exact_over_a_box() {
    use geom_core::Sign;
    let band = geom_core::Band::linear(tol()).unwrap();
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let inside = |x: f64, e: Lane| e.lo() <= x && x <= e.hi();
    for (verb, c, h) in profile::test_support::ARC_VERBS {
        // The fillet's own door reads its joints through the tangency it
        // registers at its incoming foot, so it runs with the door open.
        let rules = if matches!(verb, "fillet" | "radius") {
            SymRules::shipped()
        } else {
            SymRules::shipped_without_the_door()
        };
        with_session_rules(budget, rules, || {
            let authored = param("q", c, h);
            let lp = arc_verb_loop::<Lane>(verb, authored, tol());
            let members: Vec<ConstructedLoop<f64>> = [c - h, c, c + h]
                .into_iter()
                .map(|q| arc_verb_loop::<f64>(verb, q, tol()))
                .collect();
            let n = lp.vertices().len();
            let zero = |m: Lane| m.sign_within(band).map(|d| d.sign).ok() == Some(Sign::Zero);
            let (mut arcs, mut authored_radii) = (0, 0);
            for k in 0..n {
                let ConstructedSegment::Arc {
                    arc,
                    radials: recorded,
                } = lp.segments()[k]
                else {
                    continue;
                };
                arcs += 1;
                authored_radii += usize::from(zero(arc.radius - authored));
                let ends = [lp.vertices()[k], lp.vertices()[(k + 1) % n]];
                assert!(
                    arc.radius.lo() > 0.0,
                    "{verb} segment {k}: a positive radius"
                );
                // A fillet in its carrier form trims the extended arc at
                // a tangent point placed along a measured spoke,
                // `c + spoke·(R/‖spoke‖)`: no sign is read off a number
                // there, but the spoke's length is a root the tier holds
                // as an atom, so the point is on the carrier to a
                // decision and not as a form.
                if verb != "radius" {
                    for (v, end) in ends.into_iter().zip(["start", "end"]) {
                        assert!(
                            zero(arc.off_carrier(v)),
                            "{verb} segment {k}: the {end} vertex on its carrier"
                        );
                    }
                }
                if let Some([start, end]) = recorded {
                    let mut widest = 0.0_f64;
                    for (v, d, at) in [(ends[0], start, "start"), (ends[1], end, "end")] {
                        let miss = arc.on_radial(d) - v;
                        for (m, axis) in [(miss.x, "x"), (miss.y, "y")] {
                            widest = widest.max(m.hi() - m.lo());
                            assert!(
                                zero(m),
                                "{verb} segment {k}: the radius along the {at} radial is \
                                 its vertex, {axis}"
                            );
                        }
                    }
                    if verb != "onto" || k == 1 {
                        assert!(
                            widest > 1e3 * band.escalate(),
                            "{verb} segment {k}: no enclosure decided it ({widest:e})"
                        );
                        assert!(
                            !zero(arc.rim(ends[0]) - arc.radius),
                            "{verb} segment {k}: the rim less the radius does not decide"
                        );
                    }
                } else {
                    assert!(
                        matches!(
                            verb,
                            "fillet" | "sweep" | "sweep cw" | "arc len" | "arc len cw" | "radius"
                        ),
                        "{verb} segment {k} records its radials"
                    );
                }
                for (q, member) in members.iter().enumerate() {
                    let Segment::Arc(m) = member.segments()[k].segment() else {
                        panic!("{verb} member {q} segment {k} is an arc");
                    };
                    let mut pairs = vec![
                        (m.centre.x, arc.centre.x, "centre.x"),
                        (m.centre.y, arc.centre.y, "centre.y"),
                        (m.radius, arc.radius, "radius"),
                        (m.sweep, arc.sweep, "sweep"),
                    ];
                    if let (
                        ConstructedSegment::Arc {
                            radials: Some(_), ..
                        },
                        Some([bs, be]),
                    ) = (member.segments()[k], recorded)
                    {
                        let (s, e) = radials(member.segments()[k]);
                        let (bs, be) = (bs.get(), be.get());
                        pairs.extend([
                            (s.x, bs.x, "start radial x"),
                            (s.y, bs.y, "start radial y"),
                            (e.x, be.x, "end radial x"),
                            (e.y, be.y, "end radial y"),
                        ]);
                    }
                    for (x, e, what) in pairs {
                        assert!(
                            inside(x, e),
                            "{verb} member {q} segment {k} {what}: {x:e} outside [{:e}, {:e}]",
                            e.lo(),
                            e.hi()
                        );
                    }
                }
            }
            assert!(arcs > 0, "{verb} stores an arc");
            // A verb whose radius is the authored quantity stores that
            // quantity: its difference from the parameter is the zero
            // form. A magnitude of it is not (`|q| − q` over a box).
            let stores_the_authored = match verb {
                "circle" | "sweep" | "sweep cw" | "arc len" | "arc len cw" => arcs,
                "split circle" => 3,
                "fillet" => 4,
                "radius" => 1,
                _ => 0,
            };
            assert!(
                authored_radii >= stores_the_authored,
                "{verb}: {authored_radii} of {arcs} arcs store the authored radius as written, \
                 {stores_the_authored} pinned"
            );
        });
    }
}

/// **The value channel keeps each arc's radial at the end it was
/// recorded at.** A quarter arc's two radials differ, so a channel that
/// handed the end radial back as the start one reads differently from
/// the `f64` form it was lifted from.
#[test]
fn the_value_channel_keeps_an_arcs_radials_at_their_own_ends() {
    use profile::SegmentKind;
    fn radials<T: geom_core::Real>(kind: SegmentKind<T>) -> [Vec2<T>; 2] {
        match kind {
            SegmentKind::Arc { radials, .. } => radials.map(geom_core::UnitVec2::get),
            SegmentKind::Line { .. } => panic!("an arc"),
            profile::SegmentKind::Ellipse { .. } => profile::test_support::no_ellipse_arc(),
        }
    }
    let q = (std::f64::consts::PI / 8.0).tan();
    let vp = Profile::new(
        SketchPlane::<f64>::xy(),
        vec![profile::test_support::bulge_loop(vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(2.0, 0.0), q),
            (Point2::new(1.0, 1.0), q),
        ])],
    )
    .validate(geom_core::Tol::witness())
    .expect("the D validates");
    let channel = vp
        .clone()
        .lift_onto(SketchPlane::<Interval>::xy())
        .expect("the lift")
        .value_channel()
        .expect("a point channel");
    let bits = |v: Vec2<f64>| (v.x.to_bits(), v.y.to_bits());
    let mut arcs = 0;
    for (s, c) in vp.loops()[0]
        .segments()
        .iter()
        .zip(channel.loops()[0].segments())
    {
        if matches!(s.kind, SegmentKind::Line { .. }) {
            continue;
        }
        arcs += 1;
        let ([rs, re], [cs, ce]) = (radials(s.kind), radials(c.kind));
        assert_ne!(bits(rs), bits(re), "a quarter arc's radials differ");
        assert_eq!(bits(cs), bits(rs), "the channel's start radial");
        assert_eq!(bits(ce), bits(re), "the channel's end radial");
    }
    assert_eq!(arcs, 2, "the D has two arcs");
}

/// What a build of [`quad`] came to: built and validated, or the head
/// of the verb's or validation's refusal.
fn outcome<T: geom::StoresFoot>(r: Result<ConstructedLoop<T>, profile::PathError<T>>) -> String {
    let head = |s: String| s.chars().take(60).collect::<String>();
    match r {
        Ok(lp) => match ConstructedProfile::new(SketchPlane::xy(), vec![lp]).validate(tol()) {
            Ok(_) => "built and validated".to_owned(),
            Err(e) => format!("validate: {}", head(format!("{e:?}"))),
        },
        Err(e) => format!("verb: {}", head(format!("{e:?}"))),
    }
}

/// **A chord with no length is refused in every lane, and the mint
/// gives it no axis.** The hop `(x1, 0) → (x2, y)` of [`quad`] with
/// both components zero: both proved, one proved and the other reading
/// Zero, and both merely reading zero. At a value the chord is exactly
/// zero, and `line_to` refuses the leg by name (`NonpositiveLeg`)
/// before a direction is read. Over a box the mint stores the
/// quotient, which is no direction there, and the verb's junction gate
/// escalates `profile::Gate::PathJunctionTurn` on it; where the other component
/// straddles zero the sign reading itself escalates. No lane builds;
/// no box lane names the zero chord as such
/// (`work/profile/a-hop-whose-chord-is-proved-zero-is-refused-by-the-junction-gate-not-by-name.md`).
#[test]
fn a_chord_with_no_length_is_refused_in_every_lane() {
    const NAMED: &str = "verb: NonpositiveLeg";
    const JUNCTION: &str = "verb: Escalated { site: Door, gate: PathJunctionTurn";
    const SIGN: &str = "verb: Escalated { site: Door, gate: SegmentDirectionAxis";
    let i = |v: f64| Interval::from_bounds(v, v);
    let mut rows = vec![
        ("f64".to_owned(), NAMED, outcome(quad(1.0, 1.0, 0.0))),
        (
            "Interval".to_owned(),
            NAMED,
            outcome(quad(i(1.0), i(1.0), i(0.0))),
        ),
    ];
    for kind in SESSIONS {
        let boxed = || param("w", 1.0, small());
        let lanes: [(&str, &str, &dyn Fn() -> String); 6] = [
            ("both proved", NAMED, &|| {
                let w = pf("w", 1.0);
                outcome(quad(w, w, Sym::from_f64(0.0)))
            }),
            ("x proved, y reads 0", NAMED, &|| {
                let w = pf("w", 1.0);
                outcome(quad(w, w, pf("h", 0.0)))
            }),
            ("both read 0", NAMED, &|| {
                outcome(quad(pf("a", 1.0), pf("b", 1.0), pf("h", 0.0)))
            }),
            ("box, both proved", JUNCTION, &|| {
                outcome(quad(boxed(), boxed(), Sym::from_f64(0.0)))
            }),
            ("box, x proved, y the point 0", JUNCTION, &|| {
                outcome(quad(boxed(), boxed(), param("h", 0.0, 0.0)))
            }),
            ("box, x proved, y straddles 0", SIGN, &|| {
                outcome(quad(boxed(), boxed(), param("h", 0.0, small())))
            }),
        ];
        for (lane, want, build) in lanes {
            rows.push((format!("{kind:?}: {lane}"), want, run(kind, build)));
        }
    }
    for (lane, want, got) in rows {
        assert!(got.starts_with(want), "{lane}: {got}");
    }
}

/// **The sign is read at the least band.** A hop whose proved-zero
/// component leaves the other a sixty-fourth of ε long: its direction
/// is `+y` however short it is, the reading answers Positive, and the
/// axis is stored; the junction gate then refuses the short side by
/// name. A reading at the working band answers Zero here and is red on
/// the readings.
#[test]
fn the_axis_sign_is_read_at_the_least_band() {
    use geom_core::Sign::Positive;
    use geom_core::sym::revalue::record;
    for kind in SESSIONS {
        let (at_value, d) = record(|| {
            run(kind, || {
                let w = pf("w", 1.0);
                outcome(quad(w, w, pf("h", small())))
            })
        });
        assert_eq!(
            axis_readings(&d),
            [Some(Positive), Some(Positive)],
            "{kind:?}"
        );
        assert!(
            at_value.starts_with("verb: JunctionTurnWithinTolerance"),
            "{kind:?}: {at_value}"
        );
        let (_, d) = record(|| {
            run(kind, || {
                let w = param("w", 1.0, small());
                outcome(quad(w, w, param("h", small(), 0.0)))
            })
        });
        assert_eq!(
            axis_readings(&d),
            [Some(Positive), Some(Positive)],
            "{kind:?}: over a box"
        );
    }
}

/// **What was asked before does not move the branch.** The sum `x + w`
/// is minted before the session is installed, and the hop
/// `(x, 0) → (that − w, 1)` asks about a graph the session does not
/// hold. The same document built inside the session afterwards mints
/// the axis whether or not that hop was asked first: each ask starts
/// from the expression alone.
#[test]
fn an_earlier_ask_does_not_move_the_branch() {
    for kind in SESSIONS {
        let build = |ask_first: bool| {
            let minted_before = pf("x", 0.1) + pf("w", 0.3);
            run(kind, || {
                let (x, w) = (pf("x", 0.1), pf("w", 0.3));
                if ask_first {
                    let _ = quad(x, minted_before - w, Sym::from_f64(1.0));
                }
                quad_hop(x, (x + w) - w)
            })
        };
        assert_eq!(build(false), AXIS_UP, "{kind:?}");
        assert_eq!(build(true), AXIS_UP, "{kind:?}: asked first");
    }
}

/// **The one-branch statement is about a graph built inside its
/// session.** The identity `(x + w) − w` computed before the session is
/// installed is a graph the session's table does not hold; the question
/// proves nothing about it, and the hop stores the quotient: the axis
/// where the value channel computes `0.0`, one ulp off it at
/// `(0.1, 0.3)`. Every door builds its document inside the session it
/// decides in.
#[test]
fn a_graph_built_outside_its_session_stores_the_quotient() {
    for kind in SESSIONS {
        let outside = |x: f64, w: f64| {
            let (x, w) = (pf("x", x), pf("w", w));
            let x2 = (x + w) - w;
            run(kind, || quad_hop(x, x2))
        };
        assert_eq!(outside(1.0, 1.0), AXIS_UP, "{kind:?}");
        let leans = outside(0.1, 0.3);
        assert!(leans[0].0 > 0.0, "{kind:?}: {leans:?}");
    }
}

/// **An arc verb whose leg lowers to a line is a hop.** A bulge of the
/// literal zero has no arc; the leg is the line to its end, and its
/// director is minted and recorded as `line_to`'s is: at `f64` the
/// quotient with its zero's sign, and over a box the axis, with no
/// width, where the chord's `x` is proved zero.
#[test]
fn a_bulge_of_zero_records_the_hops_minted_director() {
    let (a, b) = (Point2::new(4.0, 0.0), Point2::new(4.0, 4.0));
    let lp = Open
        .at(Point2::new(0.0, 0.0))
        .line_to(a, tol())
        .unwrap()
        .arc_to(profile::Bulge { p: b, b: 0.0 }, tol())
        .unwrap()
        .line_to(Point2::new(0.0, 4.0), tol())
        .unwrap()
        .line_to(Start, tol())
        .unwrap();
    records(
        &lp.loop_,
        &[
            hop((0.0, 0.0), (4.0, 0.0)),
            hop((4.0, 0.0), (4.0, 4.0)),
            hop((4.0, 4.0), (0.0, 4.0)),
            hop((0.0, 4.0), (0.0, 0.0)),
        ],
        "bulge 0",
    );
    for kind in SESSIONS {
        let side = run(kind, || {
            let (w, z) = (param("W", 4.0, small()), Lane::from_f64(0.0));
            let h = Lane::from_f64(4.0);
            let lp = Open
                .at(Point2::new(z, z))
                .line_to(Point2::new(w, z), tol())
                .unwrap()
                .arc_to(
                    profile::Bulge {
                        p: Point2::new(w, h),
                        b: z,
                    },
                    tol(),
                )
                .unwrap()
                .line_to(Point2::new(z, h), tol())
                .unwrap()
                .line_to(Start, tol())
                .unwrap();
            bounds(line_director(
                validated(vec![lp.loop_]).loops()[0].segments()[1].kind,
            ))
        });
        assert_eq!(side, AXIS_UP, "{kind:?}");
    }
}

/// A value's enclosure as bits, `lo` and `hi`: the exact comparison at
/// any scalar (a point's two are its one value).
fn enclosure_bits<T: Bounds>(v: Vec2<T>) -> [u64; 4] {
    [v.x.lo(), v.x.hi(), v.y.lo(), v.y.hi()].map(f64::to_bits)
}

/// A clockwise loop that records a direction on every segment: three
/// hops' directors (two oblique, one along the axis back to the start)
/// and a bulge arc's radials (its lowering's).
fn clockwise<T: Decide>(l: impl Fn(f64) -> T) -> ConstructedLoop<T> {
    let p = |x: f64, y: f64| Point2::new(l(x), l(y));
    let t = tol();
    Open.at(p(0.0, 0.0))
        .line_to(p(0.3, 2.0), t)
        .unwrap()
        .line_to(p(2.0, 2.4), t)
        .unwrap()
        .arc_to(
            profile::Bulge {
                p: p(2.0, 0.0),
                b: l(0.2),
            },
            t,
        )
        .unwrap()
        .line_to(Start, t)
        .unwrap()
        .loop_
}

/// **A reversed constructed loop validates to the reversed loop's
/// kinds**: `c` is authored clockwise, so `c.reversed()` is an outer
/// loop validation keeps as it is, and each validated segment `k` runs
/// from `c`'s vertex `n − k` to its vertex `n − k − 1` and holds what `c`
/// recorded on segment `n − k − 1`, turned by hand here (an arc's
/// carrier kept and its sweep negated, a director negated, the radials
/// swapped), bit for bit, at `f64` and over a box at `Sym<Interval>`. A reversal that turned a
/// segment and not its directions validates to the unturned ones.
#[test]
fn a_reversed_constructed_loop_validates_to_the_reversed_loops_kinds() {
    fn check<T: geom::StoresFoot + Bounds>(c: &ConstructedLoop<T>, what: &str) {
        let n = c.vertices().len();
        let (mut directors, mut arcs) = (0, 0);
        let canonical = validated(vec![c.reversed()]);
        let got = canonical.loops()[0].segments();
        assert_eq!(got.len(), n, "{what}: the segment count");
        let point = |p: Point2<T>| enclosure_bits(Vec2::new(p.x, p.y));
        for (k, s) in got.iter().enumerate() {
            assert_eq!(
                (point(s.start), point(s.end)),
                (
                    point(c.vertices()[(n - k) % n]),
                    point(c.vertices()[(n - k - 1) % n])
                ),
                "{what} segment {k}: the vertices retraced"
            );
            match (c.segments()[(n - k - 1) % n], s.kind) {
                (ConstructedSegment::Line { stride: d }, profile::SegmentKind::Line { stride }) => {
                    directors += 1;
                    assert_eq!(
                        enclosure_bits(stride.director().get()),
                        enclosure_bits((-d.director()).get()),
                        "{what} segment {k}: the director negated"
                    );
                }
                (
                    ConstructedSegment::Arc {
                        arc: recorded,
                        radials: Some([start, end]),
                    },
                    profile::SegmentKind::Arc { arc, radials, .. },
                ) => {
                    arcs += 1;
                    let carrier = |a: Arc2<T>| {
                        [a.centre.x, a.centre.y, a.radius, a.sweep]
                            .map(|v| [v.lo().to_bits(), v.hi().to_bits()])
                    };
                    assert_eq!(
                        carrier(arc),
                        carrier(Arc2 {
                            sweep: -recorded.sweep,
                            ..recorded
                        }),
                        "{what} segment {k}: the arc's carrier kept, its sweep negated"
                    );
                    assert_eq!(
                        radials.map(|r| enclosure_bits(r.get())),
                        [end, start].map(|r| enclosure_bits(r.get())),
                        "{what} segment {k}: the radials swapped"
                    );
                }
                (recorded, kind) => {
                    panic!("{what} segment {k}: {recorded:?} validated as {kind:?}")
                }
            }
        }
        assert_eq!((directors, arcs), (3, 1), "{what}: each kind recorded");
    }
    check(&clockwise(|x| x), "f64");
    in_session(|| {
        let named = core::cell::Cell::new(0);
        check(
            &clockwise(|x| {
                named.set(named.get() + 1);
                param(&format!("v{}", named.get()), x, small())
            }),
            "Sym<Interval>",
        );
    });
}

/// A closed polygon through `pts` (in order), each side spelled as its
/// midpoint and its angle, every corner filleted at `r`; `lift` lifts
/// each midpoint coordinate (its index `2k`, `2k + 1`) into the scalar.
fn filleted_polygon<T: Decide>(
    pts: &[(f64, f64)],
    r: T,
    lift: &dyn Fn(f64, usize) -> T,
) -> Result<ConstructedLoop<T>, profile::PathError<T>> {
    let t = tol();
    let n = pts.len();
    let side = |k: usize| {
        let (a, b) = (pts[k % n], pts[(k + 1) % n]);
        let mid = Point2::new(
            lift(0.5 * (a.0 + b.0), 2 * k),
            lift(0.5 * (a.1 + b.1), 2 * k + 1),
        );
        (mid, T::from_f64((b.1 - a.1).atan2(b.0 - a.0)))
    };
    let (m0, a0) = side(0);
    let mut path = Open.at(m0).angle(a0, t)?.fillet(r, t)?;
    for k in 1..n {
        let (m, a) = side(k);
        path = path.at(m, t)?.angle(a, t)?.fillet(r, t)?;
    }
    Ok(path.to(Start, t)?.loop_)
}

/// The polygons the fillet rows round: both handednesses, turns off a
/// right angle, and a reflex corner in a counter-clockwise loop.
/// A named polygon (its corners in order) and the fillet radius at
/// each corner.
type Polygon = (&'static str, &'static [(f64, f64)], f64);

const POLYGONS: [Polygon; 5] = [
    (
        "ccw square",
        &[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)],
        0.25,
    ),
    (
        "cw square",
        &[(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, -1.0)],
        0.25,
    ),
    (
        "ccw skew triangle",
        &[(0.0, 0.0), (3.1, 0.4), (0.7, 2.3)],
        0.2,
    ),
    (
        "cw skew triangle",
        &[(0.0, 0.0), (0.7, 2.3), (3.1, 0.4)],
        0.2,
    ),
    (
        "ccw L with a reflex corner",
        &[
            (0.0, 0.0),
            (3.0, 0.0),
            (3.0, 1.0),
            (1.0, 1.1),
            (1.2, 3.0),
            (0.0, 3.0),
        ],
        0.15,
    ),
];

/// Each fillet of `lp` (the odd segments of a [`filleted_polygon`] or
/// a [`rounded_square`]) with the directors its run in and the next run
/// in recorded, its stored arc, and its own recorded radials.
#[allow(clippy::type_complexity)]
fn fillets<T: Real>(
    lp: &ConstructedLoop<T>,
) -> Vec<(
    [geom_core::UnitVec2<T>; 2],
    Arc2<T>,
    [geom_core::UnitVec2<T>; 2],
)> {
    let segs = lp.segments();
    let director = |k: usize| match segs[k % segs.len()] {
        ConstructedSegment::Line { stride } => stride.director(),
        other => panic!("segment {k} is a run in recording its director: {other:?}"),
    };
    (0..segs.len() / 2)
        .map(|k| {
            let ConstructedSegment::Arc {
                arc,
                radials: Some(radials),
            } = segs[2 * k + 1]
            else {
                panic!("segment {} is a fillet recording its radials", 2 * k + 1)
            };
            ([director(2 * k), director(2 * k + 2)], arc, radials)
        })
        .collect()
}

/// A tangent turned a quarter away from the centre of an arc turning
/// `sense`: the radial a fillet records at the end that tangent leaves.
fn away<T: Real>(u: geom_core::UnitVec2<T>, sense: ArcSweep) -> geom_core::UnitVec2<T> {
    u.quarter_turn().sensed(match sense {
        ArcSweep::Ccw => ArcSweep::Cw,
        ArcSweep::Cw => ArcSweep::Ccw,
    })
}

/// The turn sense of a stored arc whose sweep's sign is decided.
fn sense_of<T: Bounds>(arc: &Arc2<T>) -> ArcSweep {
    if arc.sweep.lo() > 0.0 {
        ArcSweep::Ccw
    } else {
        assert!(arc.sweep.hi() < 0.0, "the sweep's sign is decided");
        ArcSweep::Cw
    }
}

/// **A line×line fillet's radials are its legs' directors turned, and
/// its tangent points carry no sign atom.** Over the reals the centre is
/// each tangent point moved `σ·r` along its leg's left normal (the fillet
/// spells it from `t2`; `t1` closes through the registered tangency), so
/// the radial there is that leg's recorded director turned a quarter
/// away from the centre,
/// the way the fillet turns: bit for bit at `f64`, and at
/// `Sym<Interval>` the very node the turn builds from the director, over
/// a box on the first side's midpoint and the radius; on both
/// handednesses, at turns off a right angle, and at a reflex corner of a
/// counter-clockwise loop ([`POLYGONS`]). The setback is `σ·r·tan(φ/2)`
/// with `σ` the corner's decided turn as the literal ±1, so no `abs`
/// atom reaches a tangent point's form.
///
/// The `abs` is read through the renderer (`render_of`), the one public
/// reader of a node's structure, which spells `SymOp::Abs` `abs`; a
/// renamed atom passes this check, so a renderer change is a change to
/// this row.
///
/// Mutants: a radial minted from its vertex, `(v − c)/‖v − c‖`, is a
/// quotient through a root and not the turned director (red at both
/// scalars); the turn sense dropped at the fillet (every radial turned
/// as on a left turn) is red on every clockwise corner; a setback
/// spelled `r·|tan(φ/2)|` puts an `abs` atom into every tangent point
/// (red at `Sym<Interval>`).
#[test]
fn a_line_line_fillets_radials_are_its_legs_directors_turned() {
    let mut senses = std::collections::BTreeSet::new();
    for (name, pts, r) in POLYGONS {
        let lp = filleted_polygon(pts, r, &|x, _| x).expect("the polygon builds");
        for (k, (legs, arc, radials)) in fillets(&lp).into_iter().enumerate() {
            let sense = sense_of(&arc.fixture_at(Interval::from_f64));
            senses.insert(format!("{name} {sense:?}"));
            assert_eq!(
                radials.map(|r| bits(r.get())),
                legs.map(|u| bits(away(u, sense).get())),
                "f64, {name}: fillet {k}'s radials are its legs' directors turned"
            );
        }
    }
    assert!(
        senses.contains("ccw L with a reflex corner Cw")
            && senses.contains("cw square Cw")
            && senses.contains("ccw square Ccw"),
        "premise: both turn senses and a reflex corner are read: {senses:?}"
    );
    in_session(|| {
        let h = 1.0e-3;
        for (name, pts, r) in POLYGONS {
            let lp = filleted_polygon(pts, param("r", r, h * r), &|x, i| {
                if i < 2 {
                    param(&format!("m{i}"), x, h)
                } else {
                    Lane::from_f64(x)
                }
            })
            .expect("the boxed polygon builds");
            for (k, (legs, arc, radials)) in fillets(&lp).into_iter().enumerate() {
                let sense = sense_of(&arc);
                let nodes = |v: Vec2<Lane>| [v.x.node(), v.y.node()];
                assert_eq!(
                    radials.map(|r| nodes(r.get())),
                    legs.map(|u| nodes(away(u, sense).get())),
                    "Sym<Interval>, {name}: fillet {k}'s radials are the nodes its legs' \
                     directors turn to"
                );
            }
            for (i, v) in lp.vertices().iter().enumerate() {
                for c in [v.x, v.y] {
                    let form = geom_core::sym::report::render_of(c.node())
                        .expect("the tier is on, so the node renders");
                    assert!(
                        !form.contains("abs"),
                        "{name}: vertex {i} carries a sign atom: {form}"
                    );
                }
            }
        }
    });
}

/// A swept leg of radius `r` through `angle` with its centre on `side`,
/// departing at `DEPARTURE`, then home.
fn swept_leg<T: profile::ArcCarrierScalar>(
    r: T,
    side: profile::ArcSide,
    angle: T,
) -> Result<ConstructedLoop<T>, profile::PathError<T>> {
    let t = tol();
    let z = T::from_f64(0.0);
    Ok(Open
        .at(Point2::new(z, z))
        .angle(T::from_f64(DEPARTURE), t)?
        .arc_to(profile::Sweep { r, side, angle }, t)?
        .line_to(Start, t)?
        .loop_)
}

/// The swept leg's departure angle, off every axis.
const DEPARTURE: f64 = 0.3;

/// **An endpoint-free leg's radials are its tangents turned.** A
/// `Sweep` leg's centre is its start moved `r` along the departure's
/// normal toward its side and its end is the start turned through the
/// sweep, on either side, so
/// the radial at the start is the departure turned a quarter away from
/// the centre, and each radial points at its vertex. At `Sym<Interval>`,
/// over a box on the radius and the angle, the start radial is the very
/// node the turn builds and neither radial's form takes a root.
///
/// Mutants: radials minted from the vertices, `(v − c)/‖v − c‖`, are
/// not the turned departure (red at both scalars) and take a root (red
/// at `Sym<Interval>`); the leg's winding dropped from the turn (every
/// radial turned as on the left) is red on the right-hand leg.
#[test]
fn an_endpoint_free_legs_radials_are_its_tangents_turned() {
    fn leg<T: Real>(lp: &ConstructedLoop<T>) -> (Arc2<T>, [geom_core::UnitVec2<T>; 2]) {
        match lp.segments()[0] {
            ConstructedSegment::Arc {
                arc,
                radials: Some(radials),
            } => (arc, radials),
            other => panic!("the leg records its radials: {other:?}"),
        }
    }
    for (side, sense) in [
        (profile::ArcSide::Left, ArcSweep::Ccw),
        (profile::ArcSide::Right, ArcSweep::Cw),
    ] {
        let lp = swept_leg(1.5, side, 1.0).expect("the swept leg builds");
        let (arc, [start, end]) = leg(&lp);
        assert_eq!(
            bits(start.get()),
            bits(away(geom_core::UnitVec2::of_angle(DEPARTURE), sense).get()),
            "f64, {side:?}: the start radial is the departure turned"
        );
        for (r, v) in [(start, lp.vertices()[0]), (end, lp.vertices()[1])] {
            let want = (v - arc.centre) / arc.radius;
            assert!(
                (r.get() - want).norm() < 1e-15,
                "f64, {side:?}: {r:?} points at {v:?}"
            );
        }
        in_session(|| {
            let lp = swept_leg(param("r", 1.5, 1e-3), side, param("angle", 1.0, 1e-3))
                .expect("the boxed swept leg builds");
            let (_, [start, end]) = leg(&lp);
            let departure = geom_core::UnitVec2::of_angle(Lane::from_f64(DEPARTURE));
            let nodes = |v: Vec2<Lane>| [v.x.node(), v.y.node()];
            assert_eq!(
                nodes(start.get()),
                nodes(away(departure, sense).get()),
                "Sym<Interval>, {side:?}: the start radial is the node the departure turns to"
            );
            for r in [start, end] {
                for c in [r.get().x, r.get().y] {
                    let form = geom_core::sym::report::render_of(c.node())
                        .expect("the tier is on, so the node renders");
                    assert!(
                        !form.contains("sqrt"),
                        "{side:?}: a radial takes a root: {form}"
                    );
                }
            }
        });
    }
}

/// Every pair and every ray of every row here, and every difference that a
/// row lists still there: one that is mended comes off the list.
#[test]
fn every_row_shows_the_differences_it_lists() {
    super::common::every_plane_row!(
        KNOWN,
        a_circles_radials_are_exactly_plus_and_minus_x_over_a_box,
        a_reversed_loop_swaps_its_radials_and_negates_its_directors,
        a_rectangles_directors_are_the_axes_over_a_box,
        a_directed_leg_records_its_director_and_a_hop_its_true_width,
        bulge_and_tangent_arcs_record_their_centre_to_vertex_radials,
        a_verbs_loop_read_back_as_a_table_carries_no_directions_and_validates,
        a_tables_arcs_radials_are_minted_and_the_constructed_door_keeps_the_verbs,
        a_hop_along_an_axis_mints_its_director_with_no_width,
        each_verb_records_what_it_holds_on_the_loop,
        a_value_coincident_hop_takes_one_branch_at_every_valuation,
        an_identity_that_rounds_mints_its_axis_at_every_valuation,
        the_slabs_side_is_proved_in_every_session_and_never_escalates,
        a_max_in_a_corner_is_no_identity_the_mint_proves,
        the_axis_is_signed_by_one_reading_and_an_undecided_sign_refuses,
        a_symbolic_dual_mints_the_axis_and_a_plain_dual_the_quotient,
        a_radial_takes_one_branch_at_every_valuation,
        at_f64_a_minted_direction_is_the_quotient_with_its_zeros_sign,
        each_arc_verbs_stored_arc_is_exact_over_a_box,
        the_value_channel_keeps_an_arcs_radials_at_their_own_ends,
        a_chord_with_no_length_is_refused_in_every_lane,
        the_axis_sign_is_read_at_the_least_band,
        an_earlier_ask_does_not_move_the_branch,
        a_graph_built_outside_its_session_stores_the_quotient,
        a_bulge_of_zero_records_the_hops_minted_director,
        a_reversed_constructed_loop_validates_to_the_reversed_loops_kinds,
        a_line_line_fillets_radials_are_its_legs_directors_turned,
        an_endpoint_free_legs_radials_are_its_tangents_turned,
    );
}
