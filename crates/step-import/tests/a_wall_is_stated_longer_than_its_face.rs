//! **A wall whose surface the file states further round than the face goes**
//! is read as its kind: a face needs an image on the kind's chart, and not
//! its surface, which STEP lets run on past it. Where an edge does go round
//! more than once the surface stays the spline that the file states, for
//! every face on it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, TAU};
use core::fmt::Write as _;

use geom_core::{Point2, Tol};
use profile::{ConstructedProfile, SketchPlane};
use step_import::{ImportOptions, StepImport, StepImportError};
use topo::{AtRestBody, Built};

/// A rod of radius 1 along `z` from 0 to 1, with a pocket in its wall or
/// not, and what a file of it says.
fn rod(pocket: bool) -> (AtRestBody<f64>, String) {
    let tol = Tol::witness();
    let round = profile::circle(Point2::new(0.0, 0.0), 1.0, tol).unwrap();
    let round = ConstructedProfile::new(SketchPlane::xy(), vec![round.loop_])
        .validate(tol)
        .unwrap();
    let along = sweep::Extrusion::straight(1.0, sweep::ExtrudeSide::Along);
    let rod = sweep::extrude(&round, along, tol).unwrap().body;
    let mut body = topo::finish(Built::of((*rod).clone()), tol).unwrap();
    if pocket {
        let block = topo::test_support::brick::<f64>((0.5, 1.5), (0.3, 0.6), (0.3, 0.6), tol);
        let block = topo::finish(Built::of(block), tol).unwrap();
        let cut = topo::subtract(&body, &block, tol).unwrap();
        body = cut.body().unwrap().body.clone();
    }
    let options = step_export::StepOptions::default();
    let text = step_export::step_string(&body, &options, tol).unwrap();
    (body, text)
}

/// The poles of a unit circle's rational arc from `from` over `sweep`, in
/// `spans` spans: each its place, and its weight.
fn arc(from: f64, sweep: f64, spans: u32) -> Vec<([f64; 2], f64)> {
    let half = sweep / f64::from(spans) / 2.0;
    (0..=2 * spans)
        .map(|i| {
            let a = from + half * f64::from(i);
            let w = if i % 2 == 1 { half.cos() } else { 1.0 };
            ([a.cos() / w, a.sin() / w], w)
        })
        .collect()
}

/// The multiplicities and values of such an arc's knots.
fn knots(spans: u32) -> (String, String) {
    let list = |of: &dyn Fn(u32) -> String| (0..=spans).map(of).collect::<Vec<_>>().join(",");
    let ends = |k| if k == 0 || k == spans { "3" } else { "2" };
    (list(&|k| ends(k).to_string()), list(&|k| format!("{k}.")))
}

/// `points` as records from `#id` on, and the list of their names.
fn printed(points: &[[f64; 3]], id: u32, out: &mut String) -> Vec<String> {
    (id..)
        .zip(points)
        .map(|(id, [x, y, z])| {
            writeln!(out, "#{id}=CARTESIAN_POINT('',({x:?},{y:?},{z:?}));").unwrap();
            format!("#{id}")
        })
        .collect()
}

/// The unit cylinder from `z` -0.5 to 1.5 as the rational surface `name`,
/// over `arc`.
fn band(name: &str, id: u32, arc: &[([f64; 2], f64)]) -> String {
    let mut out = String::new();
    let points = arc
        .iter()
        .flat_map(|&([x, y], _)| [[x, y, -0.5], [x, y, 1.5]]);
    let names = printed(&points.collect::<Vec<_>>(), id, &mut out);
    let rows = |of: &dyn Fn(usize) -> String| (0..arc.len()).map(of).collect::<Vec<_>>().join(",");
    let net = rows(&|i| format!("({},{})", names[2 * i], names[2 * i + 1]));
    let weights = rows(&|i| format!("({0:?},{0:?})", arc[i].1));
    let (mults, values) = knots(u32::try_from(arc.len() / 2).unwrap());
    writeln!(
        out,
        "{name}=(BOUNDED_SURFACE()B_SPLINE_SURFACE(2,1,({net}),.UNSPECIFIED.,.F.,.F.,.F.)\
         B_SPLINE_SURFACE_WITH_KNOTS(({mults}),(2,2),({values}),(-0.5,1.5),.UNSPECIFIED.)\
         GEOMETRIC_REPRESENTATION_ITEM()RATIONAL_B_SPLINE_SURFACE(({weights}))\
         REPRESENTATION_ITEM('')SURFACE());"
    )
    .unwrap();
    out
}

/// `text` with every cylinder stated as the spline over `arc` instead.
fn walled(text: &str, arc: &[([f64; 2], f64)]) -> String {
    let mut out = String::new();
    let mut id = 900_000;
    for line in text.lines() {
        if line.contains("CYLINDRICAL_SURFACE") {
            out += &band(line.split('=').next().unwrap().trim(), id, arc);
            id += 1000;
        } else {
            out += line;
            out.push('\n');
        }
    }
    assert!(id > 900_000, "a cylinder is stated");
    out
}

fn import(text: &str) -> Result<StepImport, StepImportError> {
    step_import::import_step(text, &ImportOptions::default(), Tol::witness())
}

/// The bands: from a quarter's start or beside it, a turn, a turn and a
/// hair in and past the file's band, and five to eight quarters.
fn bands() -> Vec<(String, Vec<([f64; 2], f64)>)> {
    let zero = Tol::witness().eps();
    [
        (0.0, TAU, 4),
        (3.3, TAU, 4),
        (0.0, TAU + 0.1 * zero, 4),
        (0.0, TAU + 3.0 * zero, 4),
        (0.0, TAU + 100.0 * zero, 4),
        (0.0, 5.0 * FRAC_PI_2, 5),
        (3.0, 5.0 * FRAC_PI_2, 5),
        (-1.0, 6.0 * FRAC_PI_2, 6),
        (0.0, 2.0 * TAU, 8),
    ]
    .into_iter()
    .map(|(from, sweep, spans)| {
        let what = format!("{sweep} rad from {from}");
        (what, arc(from, sweep, spans))
    })
    .collect()
}

/// **A rod is read whole from a wall stated a turn round or more**, with a
/// pocket in the wall and without: every wall a cylinder again, at the
/// volume that went out.
#[test]
fn a_rod_is_read_off_a_wall_wound_past_a_turn() {
    let tol = Tol::witness();
    let volume = |body: &AtRestBody<f64>| {
        let resolution = topo::test_support::pinned_resolution(tol);
        let read = topo::mass_properties(body, tol, resolution).unwrap();
        (read.enclosure.volume, read.enclosure.volume_pad)
    };
    for pocket in [false, true] {
        let (body, text) = rod(pocket);
        let (sent, pad) = volume(&body);
        for (what, arc) in bands() {
            let read = import(&walled(&text, &arc))
                .unwrap_or_else(|e| panic!("{what}, pocket {pocket}: {}", e.render()));
            let StepImport::Solid { body: back, .. } = &read else {
                panic!("{what} is one solid")
            };
            let walls = |body: &AtRestBody<f64>| {
                body.faces()
                    .filter(|&(f, _)| {
                        body.face_surface(f).unwrap().kind() == geom::SurfaceKind::Cylinder
                    })
                    .count()
            };
            assert_eq!(walls(back), walls(&body), "{what}, pocket {pocket}");
            let (came, back_pad) = volume(back);
            assert!(
                (came - sent).abs() <= pad + back_pad + 1e-6,
                "{what}, pocket {pocket}: {came} for {sent}"
            );
        }
    }
}

/// `text` with each circle round the rod's axis stated as `turns` turns of
/// it, one spline from its seam to its seam.
fn rims_wound(text: &str, turns: u32) -> String {
    let refs = |line: &str| -> Vec<String> {
        line.split(|c: char| c != '#' && !c.is_ascii_digit())
            .filter(|t| t.starts_with('#'))
            .map(String::from)
            .collect()
    };
    let line = |id: &str| {
        text.lines()
            .find(|l| l.split('=').next().unwrap().trim() == id)
            .unwrap()
    };
    let numbers = |line: &str| -> Vec<f64> {
        let list = line.rsplit_once("',(").unwrap().1;
        list.split([',', ')'])
            .filter_map(|t| t.trim().parse().ok())
            .collect()
    };
    let mut out = String::new();
    let mut wound = 0;
    for l in text.lines() {
        if !l.contains("=CIRCLE(") && !l.contains("= CIRCLE(") {
            writeln!(out, "{l}").unwrap();
            continue;
        }
        let ids = refs(l);
        let placed = refs(line(&ids[1]));
        let centre = numbers(line(&placed[1]));
        let seam = numbers(line(&placed[3]));
        let spans = 4 * turns;
        let from = seam[1].atan2(seam[0]);
        let poles = arc(from, TAU * f64::from(turns), spans);
        let points: Vec<_> = poles.iter().map(|&([x, y], _)| [x, y, centre[2]]).collect();
        let names = printed(&points, 800_000 + 1000 * wound, &mut out);
        let weights: Vec<_> = poles.iter().map(|&(_, w)| format!("{w:?}")).collect();
        let (mults, values) = knots(spans);
        writeln!(
            out,
            "{}=(BOUNDED_CURVE()B_SPLINE_CURVE(2,({}),.UNSPECIFIED.,.F.,.F.)\
             B_SPLINE_CURVE_WITH_KNOTS(({mults}),({values}),.UNSPECIFIED.)CURVE()\
             GEOMETRIC_REPRESENTATION_ITEM()RATIONAL_B_SPLINE_CURVE(({}))\
             REPRESENTATION_ITEM(''));",
            ids[0],
            names.join(","),
            weights.join(",")
        )
        .unwrap();
        wound += 1;
    }
    assert!(wound > 0, "a circle is stated");
    out
}

/// A rational spline through `poles` at the heights `at` gives, as the
/// record `name`, its points from `#id` on.
fn curve(name: &str, id: u32, poles: &[([f64; 2], f64)], at: impl Fn(u32) -> f64) -> String {
    let mut out = String::new();
    let points: Vec<_> = (0..)
        .zip(poles)
        .map(|(i, &([x, y], _))| [x, y, at(i)])
        .collect();
    let names = printed(&points, id, &mut out);
    let weights: Vec<_> = poles.iter().map(|&(_, w)| format!("{w:?}")).collect();
    let (mults, values) = knots(u32::try_from(poles.len() / 2).unwrap());
    writeln!(
        out,
        "{name}=(BOUNDED_CURVE()B_SPLINE_CURVE(2,({}),.UNSPECIFIED.,.F.,.F.)\
         B_SPLINE_CURVE_WITH_KNOTS(({mults}),({values}),.UNSPECIFIED.)CURVE()\
         GEOMETRIC_REPRESENTATION_ITEM()RATIONAL_B_SPLINE_CURVE(({}))\
         REPRESENTATION_ITEM(''));",
        names.join(","),
        weights.join(",")
    )
    .unwrap();
    out
}

/// **The faces on one surface decide together, and a refusal says why.** The
/// rod with a pocket, its wall stated two turns round, and a second face on
/// that surface whose one edge climbs it over `quarters` quarter turns. At
/// four the shell is refused for the second face, which closes nothing; at
/// five the surface stays the spline, and it is the wall that is refused, for
/// its several bounds, though no edge of its own goes round more than once.
#[test]
fn a_face_on_the_same_surface_that_goes_round_again_decides_for_both() {
    let (_, text) = rod(true);
    let text = walled(&text, &arc(0.0, 2.0 * TAU, 8));
    let wall = text
        .lines()
        .find(|l| l.contains("BOUNDED_SURFACE()"))
        .and_then(|l| l.split('=').next())
        .unwrap()
        .to_string();
    let said = |quarters: u32| {
        let poles = arc(0.0, FRAC_PI_2 * f64::from(quarters), quarters);
        let climbs = |i| 0.1 + 0.05 * f64::from(i);
        let mut second = curve("#810000", 800_000, &poles, climbs);
        writeln!(
            second,
            "#810001=VERTEX_POINT('',#800000);\n\
             #810002=VERTEX_POINT('',#{});\n\
             #810003=EDGE_CURVE('',#810001,#810002,#810000,.T.);\n\
             #810004=ORIENTED_EDGE('',*,*,#810003,.T.);\n\
             #810005=EDGE_LOOP('',(#810004));\n\
             #810006=FACE_BOUND('',#810005,.T.);\n\
             #810007=ADVANCED_FACE('',(#810006),{wall},.T.);",
            800_000 + 2 * quarters
        )
        .unwrap();
        let mut out = String::new();
        for l in text.lines() {
            if l.contains("CLOSED_SHELL(") {
                out += &second;
                out += &l.replacen("))", ",#810007))", 1);
            } else {
                out += l;
            }
            out.push('\n');
        }
        assert!(
            out.contains(",#810007))"),
            "the second face is in the shell"
        );
        import(&out).unwrap_err().render()
    };
    let (once, again) = (said(4), said(5));
    assert!(once.contains("traversed exactly twice per shell"), "{once}");
    assert!(
        again.contains("lies on a cylinder") && again.contains("goes round it more than once"),
        "{again}"
    );
}
