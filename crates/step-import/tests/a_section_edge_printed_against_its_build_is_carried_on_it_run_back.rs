//! **A marched section's edge runs from its start vertex to its end one,
//! whichever way the file prints it and the march runs.**
//!
//! A wedge of a peg of radius 5 meets a drum of radius 10 whose axis
//! crosses the peg's (mm). The arc they meet along is a cylinder ×
//! cylinder section, which import marches in a sense of its own. Where
//! the printed arc runs against the march, the edge takes the built
//! spline run back (`geom::NurbsCurve3::reversed`), on a negative
//! domain; where it runs with it, the built spline as it stands.
//!
//! The side of the drum the wedge stands on picks between the two, and
//! the printed sense does not. Import marches the pair of walls in the
//! order of the edge's uses, the forward one's wall first. Printing the
//! arc the other way round swaps the uses, so the march turns with it;
//! moving the wedge across the drum's wall swaps them and leaves the
//! printed arc as it was. So the wedge is stated on both sides, its arc
//! printed each way.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Curve3;
use geom_core::Tol;
use step_import::{
    ImportOptions, InterpretationReading, InterpretationRefusal, StepImport, StepImportError,
    import_step,
};

use crate::common::step_text::{Text, refs};

/// The peg's radius, the drum's, and the height of the wedge's flat end
/// outside the drum (mm); inside, that end is on the drum's axis.
const PEG: f64 = 5.0;
const DRUM: f64 = 10.0;
const TOP: f64 = 20.0;
/// The azimuths the wedge's wall runs between.
const FROM: f64 = 0.6;
const TO: f64 = 1.0;
/// The spans the printed arc is fitted on: its cubic lies within the
/// declared 1e-5 mm of the section.
const SPANS: usize = 8;

/// The most a wedge's volume pad may be, in mm² to the run's ε. The arc
/// is marched and fitted within ε of the section, so where it bounds the
/// two walls is known within ε and the pad follows ε: it reads 0.5 to 2.2
/// of these at ε 1e-6, 1e-9 and 1.37e-12. The arc is about 2 mm long.
const PAD_AREA: f64 = 4.0;

/// The section at the peg's azimuth `a`, and its derivative there.
fn section(a: f64) -> ([f64; 3], [f64; 3]) {
    let (s, c) = a.sin_cos();
    let z = (DRUM * DRUM - PEG * PEG * s * s).sqrt();
    (
        [PEG * c, PEG * s, z],
        [-PEG * s, PEG * c, -PEG * PEG * s * c / z],
    )
}

/// How a wedge's arc is printed: [`section_spline`]'s own arc by default.
#[derive(Clone, Copy, Default)]
struct Printed {
    /// The spans the spline runs on past the arc at each end. Past an end,
    /// the first knot in from the spline's own is of full multiplicity: a
    /// crease by structure, off the edge.
    past: usize,
    /// How far the whole spline is slid along the section (mm), which at one
    /// span past sets a crease that far from each end of the arc.
    slide: f64,
    /// A corner halfway, at a crease this far off the section (mm).
    corner: Option<f64>,
}

/// The section from azimuth `from` to `to` as a C¹ cubic through its
/// own points and tangents, printed as `printed` says.
fn section_spline(t: &mut Text, (from, to): (f64, f64), printed: Printed) -> usize {
    let Printed {
        past,
        slide,
        corner,
    } = printed;
    #[allow(clippy::cast_precision_loss)]
    let h = (to - from) / SPANS as f64;
    let from = from + slide / section(from).1.map(|d| d * d).iter().sum::<f64>().sqrt();
    #[allow(clippy::cast_precision_loss)]
    let at = |k: usize| section(from + h * (k as f64 - past as f64));
    let spans = SPANS + 2 * past;
    let halfway = |k: usize| corner.is_some() && 2 * k == spans;
    let crease = |k: usize| past > 0 && (k == 1 || k + 1 == spans) || halfway(k);
    let step =
        |(p, d): ([f64; 3], [f64; 3]), s: f64| [0, 1, 2].map(|i| d[i].mul_add(s * h / 3.0, p[i]));
    let mut net = vec![at(0).0];
    for k in 0..spans {
        if crease(k) {
            let [x, y, z] = at(k).0;
            net.push([x, y, z + corner.filter(|_| halfway(k)).unwrap_or(0.0)]);
        }
        net.extend([step(at(k), 1.0), step(at(k + 1), -1.0)]);
    }
    net.push(at(spans).0);
    let net: Vec<usize> = net.into_iter().map(|p| t.point(p)).collect();
    let mults: Vec<&str> = (0..=spans)
        .map(|k| match k {
            _ if k == 0 || k == spans => "4",
            _ if crease(k) => "3",
            _ => "2",
        })
        .collect();
    let knots: Vec<String> = (0..=spans).map(|k| format!("{k}.")).collect();
    t.add(format!(
        "B_SPLINE_CURVE_WITH_KNOTS('',3,({}),.UNSPECIFIED.,.F.,.F.,({}),({}),.UNSPECIFIED.)",
        refs(&net),
        mults.join(","),
        knots.join(",")
    ))
}

/// The wedge between the planes `x = x(TO)` and `y = y(FROM)`, from the
/// drum's wall out to `z = TOP`, or, `inside`, down to `z = 0`; its
/// section arc printed against the peg's azimuth where `against`, and
/// otherwise as `printed` says.
///
/// Both are the same six vertices and nine edges up to where the flat
/// end lies. The wedge inside sees each face's boundary from the other
/// side, so its loops are turned round, its struts run down, and its two
/// horizontal faces look the other way.
fn wedge(inside: bool, against: bool, printed: Printed) -> String {
    let mut t = Text::default();
    let (x, z) = ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let (mx, my, mz) = ([-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]);
    let (flat, away) = if inside { (0.0, mz) } else { (TOP, z) };
    let (from, to) = (section(FROM).0, section(TO).0);
    let corner = [to[0], from[1], from[2]];
    let feet = [from, to, corner];
    let tops = feet.map(|[px, py, _]| [px, py, flat]);

    let wall_frame = t.frame([0.0; 3], z, x);
    let wall = t.add(format!("CYLINDRICAL_SURFACE('',#{wall_frame},{PEG:?})"));
    let drum_frame = t.frame([0.0; 3], x, z);
    let drum = t.add(format!("CYLINDRICAL_SURFACE('',#{drum_frame},{DRUM:?})"));
    let [end, x_side, y_side] =
        [([0.0, 0.0, flat], z, x), (corner, mx, z), (corner, my, z)].map(|(at, normal, u)| {
            let f = t.frame(at, normal, u);
            t.add(format!("PLANE('',#{f})"))
        });

    let low = feet.map(|p| t.vertex(p));
    let high = tops.map(|p| t.vertex(p));
    let struts = [0, 1, 2].map(|i| {
        let line = t.line(feet[i], away);
        t.edge(low[i], high[i], line)
    });
    let arc = if against {
        let spline = section_spline(&mut t, (TO, FROM), printed);
        t.edge(low[1], low[0], spline)
    } else {
        let spline = section_spline(&mut t, (FROM, TO), printed);
        t.edge(low[0], low[1], spline)
    };
    // The drum's own circle and ruling on the two side planes.
    let hoop = t.circle([corner[0], 0.0, 0.0], x, z, DRUM);
    let hoop = t.edge(low[1], low[2], hoop);
    let ruling = t.line(corner, x);
    let ruling = t.edge(low[2], low[0], ruling);
    let rim = t.circle([0.0, 0.0, flat], z, x, PEG);
    let rim = t.edge(high[0], high[1], rim);
    let x_top = t.line(tops[1], my);
    let x_top = t.edge(high[1], high[2], x_top);
    let y_top = t.line(tops[2], x);
    let y_top = t.edge(high[2], high[0], y_top);

    let [s0, s1, s2] = struts;
    let faces = [
        (
            wall,
            vec![(arc, !against), (s1, true), (rim, false), (s0, false)],
            true,
        ),
        (
            x_side,
            vec![(hoop, true), (s2, true), (x_top, false), (s1, false)],
            true,
        ),
        (
            y_side,
            vec![(ruling, true), (s0, true), (y_top, false), (s2, false)],
            true,
        ),
        (
            end,
            vec![(rim, true), (x_top, true), (y_top, true)],
            !inside,
        ),
        (
            drum,
            vec![(arc, against), (ruling, false), (hoop, false)],
            inside,
        ),
    ]
    .map(|(surface, mut uses, sense)| {
        if inside {
            uses.reverse();
            uses.iter_mut()
                .for_each(|(_, forward)| *forward = !*forward);
        }
        t.face_sensed(surface, &uses, sense)
    });
    t.solid(&faces, "1.E-05")
}

/// The wedge's volume, `∫ (√(PEG² − y²) − x(TO))·h(y) dy` from `y(FROM)`
/// to `y(TO)`, by Simpson's rule in the azimuth: `h` is `√(DRUM² − y²)`
/// inside the drum and `TOP − √(DRUM² − y²)` outside.
fn volume_mm3(inside: bool) -> f64 {
    let n = 400;
    let h = (TO - FROM) / f64::from(n);
    let f = |k: i32| {
        let [x, _, z] = section(FROM + h * f64::from(k)).0;
        (x - PEG * TO.cos()) * if inside { z } else { TOP - z } * x
    };
    let inner: f64 = (1..n)
        .map(|k| if k % 2 == 1 { 4.0 } else { 2.0 } * f(k))
        .sum();
    (f(0) + inner + f(n)) * h / 3.0
}

/// `text` imported as one solid, with the file's census and `want` mm³.
fn imported(what: &str, text: &str, want: f64) -> topo::AtRestBody<f64> {
    let StepImport::Solid { body, .. } =
        import_step(text, &ImportOptions::default(), Tol::witness())
            .unwrap_or_else(|e| panic!("{what}: {}", e.render()))
    else {
        panic!("{what}: a solid was expected")
    };
    assert_eq!(
        (
            body.faces().count(),
            body.edges().count(),
            body.vertices().count()
        ),
        (5, 9, 6),
        "{what}: the file's census"
    );
    let measured = topo::mass_properties(
        &body,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap_or_else(|e| panic!("{what}: {}", e.render(geom_brep::recourse::Reading::AtRest)))
    .enclosure;
    let (got, pad) = (measured.volume * 1e9, measured.volume_pad * 1e9);
    let bar = PAD_AREA * Tol::witness().eps() * 1e3;
    assert!(
        pad <= bar && (got - want).abs() <= pad + 1e-9 * want,
        "{what}: volume {got} mm³ against {want}, pad {pad} mm³ over {bar}"
    );
    body
}

/// **Each wedge imports, exports and imports again**: the file's census
/// and the wedge's volume both times, and its arc on a carrier that
/// stands on the edge's own start and end vertices, run back outside the
/// drum and as it was marched inside it.
/// Pinned red at the least ε since SECT's PR 11224: `work/sect/two-step-import-read-backs-turned-at-pr-11224.md`.
#[test]
fn a_section_edge_imports_in_either_sense() {
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[test_utils::least_eps()],
        "a_section_edge_imports_in_either_sense",
        &[
            "outside the drum, the arc printed along the azimuth: volume",
            "mm³ over",
        ],
        a_section_edge_imports_in_either_sense_row,
    );
}

fn a_section_edge_imports_in_either_sense_row() {
    for (inside, against) in [(false, false), (false, true), (true, false), (true, true)] {
        let what = format!(
            "{} the drum, the arc printed {} the azimuth",
            if inside { "inside" } else { "outside" },
            if against { "against" } else { "along" }
        );
        let want = volume_mm3(inside);
        let body = imported(&what, &wedge(inside, against, Printed::default()), want);

        let splines: Vec<_> = body
            .edges()
            .filter_map(|(key, e)| Some((key, body.get_curve_geom(e.curve)?.certified()?)))
            .filter_map(|(key, c)| match c.carrier() {
                Curve3::Nurbs(n) => Some((key, c, n.domain())),
                _ => None,
            })
            .collect();
        let [(key, arc, domain)] = splines[..] else {
            panic!("{what}: the arc is the one marched spline")
        };
        let (start, end) = body.edge_vertices(key).unwrap();
        let (t0, t1) = arc.params();
        for (t, vertex, which) in [(t0, start, "start"), (t1, end, "end")] {
            let at = *body
                .get_point(body.get_vertex(vertex).unwrap().point)
                .unwrap();
            let gap = arc.carrier().eval(t).distance(at);
            assert!(
                gap < 1e-8,
                "{what}: the arc's {which} is {gap:e} m off its vertex"
            );
        }
        // The march starts at 0, so the carrier's domain says which arm
        // the edge took: both have to be read.
        assert_eq!(
            domain.1 <= 0.0,
            !inside,
            "{what}: whether the carrier on {domain:?} is run back"
        );

        let text =
            step_export::step_string(&body, &step_export::StepOptions::default(), Tol::witness())
                .unwrap_or_else(|e| panic!("{what}: the export: {e:?}"));
        imported(&format!("{what}, exported"), &text, want);
    }
}

/// **An edge covers the part of its curve that its vertices stand on**:
/// the arc printed on a spline that runs two spans past it at each end,
/// with a crease knot out there. The crease is off the edge, so it splits
/// nothing: the wedge keeps the file's census and its volume.
/// Pinned red at the least ε since SECT's PR 11224: `work/sect/two-step-import-read-backs-turned-at-pr-11224.md`.
#[test]
fn a_section_edge_inside_its_printed_spline_imports() {
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[test_utils::least_eps()],
        "a_section_edge_inside_its_printed_spline_imports",
        &[
            "inside false, against false, stated past its ends: volume",
            "mm³ over",
        ],
        a_section_edge_inside_its_printed_spline_imports_row,
    );
}

fn a_section_edge_inside_its_printed_spline_imports_row() {
    for (inside, against) in [(false, false), (true, true)] {
        let what = format!("inside {inside}, against {against}, stated past its ends");
        let printed = Printed {
            past: 2,
            ..Printed::default()
        };
        let _ = imported(&what, &wedge(inside, against, printed), volume_mm3(inside));
    }
}

/// **A crease of a printed arc splits no edge between two analytic faces**,
/// however near a vertex it stands: the arc is carried on the faces' own
/// section, which has no crease. A cut there would leave a sliver as short as
/// the crease is near, from a tenth of the file's uncertainty to a thousand
/// of it, and the band at its vertex would read it.
/// Pinned red at the least ε since SECT's PR 11224: `work/sect/two-step-import-read-backs-turned-at-pr-11224.md`.
#[test]
fn a_crease_beside_a_section_edges_end_splits_nothing() {
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[test_utils::least_eps()],
        "a_crease_beside_a_section_edges_end_splits_nothing",
        &[
            "inside false, against false, creases 0.000001 mm off: volume",
            "mm³ over",
        ],
        a_crease_beside_a_section_edges_end_splits_nothing_row,
    );
}

fn a_crease_beside_a_section_edges_end_splits_nothing_row() {
    for (inside, against) in [(false, false), (true, true)] {
        for slide in [1e-6, 1e-4, 5e-4, 1e-2, -1e-4, -3e-4] {
            let what = format!("inside {inside}, against {against}, creases {slide} mm off");
            let printed = Printed {
                past: 1,
                slide,
                ..Printed::default()
            };
            let text = wedge(inside, against, printed);
            let _ = imported(&what, &text, volume_mm3(inside));
        }
    }
}

/// **A corner of the printed arc is a miss of the section**: the edge is
/// carried on a section that has none, so an arc whose crease stands off it by
/// more than the file's uncertainty refuses by that distance, and one whose
/// crease stands within it imports whole.
/// Pinned red at the least ε since SECT's PR 11224: `work/sect/two-step-import-read-backs-turned-at-pr-11224.md`.
#[test]
fn a_printed_corner_off_the_section_refuses_as_a_miss() {
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[test_utils::least_eps()],
        "a_printed_corner_off_the_section_refuses_as_a_miss",
        &["inside false, against false: volume", "mm³ over"],
        a_printed_corner_off_the_section_refuses_as_a_miss_row,
    );
}

fn a_printed_corner_off_the_section_refuses_as_a_miss_row() {
    for (inside, against) in [(false, false), (true, true)] {
        let cornered = |off: f64| {
            let printed = Printed {
                corner: Some(off),
                ..Printed::default()
            };
            wedge(inside, against, printed)
        };
        let what = format!("inside {inside}, against {against}");
        let _ = imported(&what, &cornered(1e-6), volume_mm3(inside));
        match import_step(cornered(0.1), &ImportOptions::default(), Tol::witness()) {
            Err(StepImportError::Interpretation {
                refusal:
                    InterpretationRefusal::EvidenceMiss {
                        reading: InterpretationReading::EdgeOnDescription,
                        miss,
                        ..
                    },
                ..
            }) => assert!(
                (1e-5..=1e-4).contains(&miss),
                "{what}: a corner 1e-4 m up the drum stands {miss} m off the section"
            ),
            other => panic!("{what}: a corner refuses as a miss: {other:?}"),
        }
    }
}
