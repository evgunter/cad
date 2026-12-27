//! **A printed edge that runs back on itself at its middle** is built the way
//! it runs from end to end, and not the way its middle points.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Curve3;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::Revolution;
use sweep::test_support as ts;
use topo::{AtRestBody, Body, BooleanResult};

use crate::common::at_rest;

fn tol() -> Tol {
    Tol::witness()
}
fn solid(r0: f64, r1: f64, half: f64) -> AtRestBody<f64> {
    let outline = [(0.0, -half), (r0, -half), (r1, half), (0.0, half)];
    let corners = outline.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    at_rest(&ts::revolved_about_y(corners, Revolution::Full, tol()))
}
fn moved(b: &AtRestBody<f64>, axis: Vec3<f64>, deg: f64) -> AtRestBody<f64> {
    if deg == 0.0 {
        return b.clone();
    }
    let t = Affine3::rotation_about_axis(Point3::origin(), axis, deg.to_radians());
    let t = geom_core::test_support::rigid(&t, tol());
    at_rest(&topo::transform_rigid(b, &t).unwrap())
}
fn shifted(b: &AtRestBody<f64>, z: f64) -> AtRestBody<f64> {
    if z == 0.0 {
        return b.clone();
    }
    let t = Affine3::translation(Vec3::new(0.0, 0.0, z));
    let t = geom_core::test_support::rigid(&t, tol());
    at_rest(&topo::transform_rigid(b, &t).unwrap())
}
fn vol(b: &Body<f64>) -> (f64, f64) {
    let r = topo::test_support::pinned_volume("probe", &at_rest(b), tol());
    (r.volume, r.volume_pad)
}

/// The number of the first control point of a curve put into a file.
const FIRST: usize = 900_000;

/// The record `id` of the cubic `c`, whose control points are the records
/// from [`FIRST`] on.
fn spline_record(id: &str, c: &geom::NurbsCurve3<f64>) -> String {
    let list = |items: Vec<String>| items.join(", ");
    let points = (0..c.control().len()).map(|j| format!("#{}", FIRST + j));
    let (values, counts): (Vec<_>, Vec<_>) = c
        .knot_values()
        .runs()
        .map(|(value, count)| (format!("{value:?}"), count.to_string()))
        .unzip();
    format!(
        "{id} = B_SPLINE_CURVE_WITH_KNOTS('', 3, ({}), .UNSPECIFIED., .U., .U., ({}), ({}), \
         .UNSPECIFIED.);",
        list(points.collect()),
        list(counts),
        list(values)
    )
}

/// **A rim printed to run back on itself is no rim of the other arc.** A
/// round bar with a flat, 300 degrees of its turn left: both its rims are
/// printed as splines through points of their circles, stepping back by
/// `fold` radians at their middles. Red where a built circle is not asked to
/// run where the printed curve does: its sense is read off the printed middle,
/// so it is the 60 degrees that the bar has lost.
#[test]
fn a_rim_printed_to_step_back_is_not_built_as_its_other_arc() {
    if tol().get().eps < 1e-10 {
        test_utils::vacuity::stood_down("a stepped rim", "an interpolant nearer its circle");
        return;
    }
    let turn = 5.0 * core::f64::consts::FRAC_PI_3;
    let at = |angle: f64| {
        let (y, x) = angle.sin_cos();
        Point2::new(x, y)
    };
    let corners = vec![(at(0.0), f64::tan(turn / 4.0)), (at(turn), 0.0)];
    let native = ts::prism(corners, 1.0, tol());
    let text = step_export::step_string(
        &at_rest(&native),
        &step_export::StepOptions::default(),
        tol(),
    )
    .unwrap();
    let rim = |z: f64, fold: f64| {
        let step = turn / 400.0;
        let mut angles: Vec<f64> = (0..200).map(|k| step * f64::from(k)).collect();
        let middle = turn / 2.0;
        if fold > 0.0 {
            // Closer and closer points up to the step, so the interpolant
            // stays on the circle.
            let near: Vec<f64> = core::iter::successors(Some(0.6 * step), |x| Some(0.6 * x))
                .take_while(|&x| x > 4.0 * fold)
                .collect();
            angles.extend(near.iter().map(|x| middle - x));
            angles.extend([middle + fold, middle - fold]);
            angles.extend(near.iter().rev().map(|x| middle + x));
        } else {
            angles.push(middle);
        }
        angles.extend((201..=400).map(|k| step * f64::from(k)));
        let points: Vec<_> = angles
            .into_iter()
            .map(|angle| Point3::new(at(angle).x, at(angle).y, z))
            .collect();
        geom::NurbsCurve3::interpolate(&points, 3).unwrap()
    };
    // The file, its circles' records those of the rims.
    let printed = |fold: f64| {
        let mut out: Vec<String> = Vec::new();
        let (mut first, mut rims) = (0, 0);
        // The arguments of a record past its empty name.
        let argument = |l: &str| l.split_once("'', ").unwrap().1.to_owned();
        let record = |id: &str| {
            let found = text.lines().find(|l| l.starts_with(&format!("{id} = ")));
            argument(found.unwrap())
        };
        for l in text.lines() {
            let Some((id, _)) = l.split_once(" = CIRCLE") else {
                out.push(l.to_owned());
                continue;
            };
            let placed = argument(l);
            let centre = record(placed.split_once(',').unwrap().0);
            let centre = record(centre.split_once(',').unwrap().0);
            let z = centre.rsplit_once(", ").unwrap().1;
            let c = rim(z.trim_end_matches([')', ';']).parse().unwrap(), fold);
            let moved = |record: String| {
                (0..c.control().len()).rev().fold(record, |r, j| {
                    r.replace(
                        &format!("#{}", FIRST + j),
                        &format!("#{}", FIRST + first + j),
                    )
                })
            };
            for (j, p) in c.control().iter().enumerate() {
                out.push(format!(
                    "#{} = CARTESIAN_POINT('', ({:?}, {:?}, {:?}));",
                    FIRST + first + j,
                    p.x,
                    p.y,
                    p.z
                ));
            }
            out.push(moved(spline_record(id, &c)));
            first += 10_000;
            rims += 1;
        }
        assert_eq!(rims, 2, "two rims");
        out.join("\n") + "\n"
    };
    let (out, pad) = vol(&native);
    for fold in [0.0, 1e-7] {
        let read = import_step(printed(fold), &ImportOptions::default(), tol());
        match read {
            Ok(StepImport::Solid { body, .. }) => {
                let (home, home_pad) = vol(&body.into_body());
                assert!(
                    (home - out).abs() <= pad + home_pad,
                    "{fold}: {home} is {out}"
                );
            }
            Ok(other) => panic!("one solid: {other:?}"),
            Err(e) => {
                let e = e.render();
                assert!(fold > 0.0 && e.contains("EdgeOnDescription"), "{fold}: {e}");
            }
        }
    }
}

/// **A printed edge that runs back on itself is not built the other way
/// round its loop.** A rod of 0.4 across one of 0.5, 0.1001 off its axis,
/// meets it in one loop; a plug cut out at the loop's lowest point leaves the
/// loop as one long edge whose ends are 6 mm apart. The file prints that edge
/// on the same curve, slid three times its ε_in along the walls where they
/// cross at a small angle, and run back on itself for 0.01 mm at its middle.
/// Red where the edge's sense is read off the printed middle's tangent: it is
/// refused, or, where the built edge is asked only to lie near the printed one,
/// it is the 6 mm arc that the edge leaves out.
#[test]
fn a_printed_edge_that_folds_back_is_built_the_way_it_runs() {
    let eps = tol().get().eps;
    if !(1e-10..1e-7).contains(&eps) {
        test_utils::vacuity::stood_down("a folded edge", "the file, whose sizes are set for 1e-9");
        return;
    }
    let eps_in = 20.0 * eps;
    let (wide, thin, up) = (0.5, 0.4, 0.1001);
    let (y, z) = (Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
    // The wide rod's seam crosses the loop beside its lowest point.
    let low = up - f64::sqrt(thin * thin - 0.002 * 0.002);
    let out = f64::sqrt(wide * wide - low * low);
    let a = moved(
        &solid(wide, wide, 1.5),
        y,
        f64::asin(-low / wide).to_degrees(),
    );
    let b = shifted(
        &moved(&moved(&solid(thin, thin, 1.5), y, -90.0), z, 90.0),
        up,
    );
    let BooleanResult::Body(both) = topo::union(&a, &b, tol()).unwrap() else {
        panic!("one body")
    };
    let to = Affine3::translation(Vec3::new(out, 0.0, low));
    let to = geom_core::test_support::rigid(&to, tol());
    let plug = at_rest(&topo::transform_rigid(&solid(0.003, 0.003, 0.003), &to).unwrap());
    let BooleanResult::Body(cut) = topo::subtract(&at_rest(&both.body), &plug, tol()).unwrap()
    else {
        panic!("one body")
    };
    let native = (*cut.body).clone();
    let text = step_export::step_string(
        &at_rest(&native),
        &step_export::StepOptions::default(),
        tol(),
    )
    .unwrap();
    // The long edge: of the marched edges, the one of most controls.
    let (n, (lo, hi)) = native
        .edges()
        .filter_map(|(_, e)| match native.get_curve_geom(e.curve) {
            Some(topo::CurveGeom::Certified(c)) => match c.carrier() {
                Curve3::Nurbs(n) => Some((n.clone(), c.params())),
                _ => None,
            },
            _ => None,
        })
        .max_by_key(|(n, _)| n.control().len())
        .unwrap();
    // `p` put on both walls.
    let onto = |mut p: Point3<f64>| {
        for _ in 0..6 {
            let g = [
                Vec3::new(2.0 * p.x, 0.0, 2.0 * p.z),
                Vec3::new(0.0, 2.0 * p.y, 2.0 * (p.z - up)),
            ];
            let f = [
                p.x * p.x + p.z * p.z - wide * wide,
                p.y * p.y + (p.z - up).powi(2) - thin * thin,
            ];
            let (m, k, q) = (g[0].dot(g[0]), g[0].dot(g[1]), g[1].dot(g[1]));
            let det = m * q - k * k;
            p = p - (g[0] * ((f[0] * q - f[1] * k) / det) + g[1] * ((m * f[1] - k * f[0]) / det));
        }
        p
    };
    let printed = |fold: f64| {
        let mut us: Vec<f64> = n
            .knot_values()
            .breakpoints()
            .filter(|&k| lo < k && k < hi)
            .collect();
        us.insert(0, lo);
        us.push(hi);
        let mut us: Vec<f64> = us
            .windows(2)
            .flat_map(|w| {
                (0..3)
                    .map(|k| w[0] + (w[1] - w[0]) * f64::from(k) / 3.0)
                    .collect::<Vec<_>>()
            })
            .collect();
        us.push(hi);
        // The middle by length, which an interpolant's parameter runs by.
        let mut run = vec![0.0];
        for w in us.windows(2) {
            run.push(run[run.len() - 1] + n.eval(w[0]).distance(n.eval(w[1])));
        }
        let half = run[run.len() - 1] / 2.0;
        let i = run.iter().position(|&r| r > half).unwrap();
        let (h, l) = (us[i] - us[i - 1], run[i] - run[i - 1]);
        let mid = us[i - 1] + h * (half - run[i - 1]) / l;
        let f = fold * h / l;
        let near: Vec<f64> = core::iter::successors(Some(h), |x| Some(0.6 * x))
            .take_while(|&x| x > 4.0 * if f > 0.0 { f } else { 0.05 * h })
            .collect();
        let mut ts: Vec<f64> = us.iter().copied().filter(|&u| u < mid - 1.2 * h).collect();
        ts.extend(near.iter().map(|x| mid - x));
        if f > 0.0 {
            ts.extend([mid + f, mid - f]);
        } else {
            ts.push(mid);
        }
        ts.extend(near.iter().rev().map(|x| mid + x));
        ts.extend(us.iter().copied().filter(|&u| u > mid + 1.2 * h));
        let last = ts.len() - 1;
        let points: Vec<_> = ts
            .iter()
            .enumerate()
            .map(|(k, &t)| {
                if k == 0 || k == last {
                    n.eval(t)
                } else {
                    onto(n.eval(t))
                }
            })
            .collect();
        let c = geom::NurbsCurve3::interpolate(&points, 3).unwrap();
        // Its spline record, in the place of the one of as many controls as `n`.
        let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
        let at = lines
            .iter()
            .position(|l| {
                l.contains("B_SPLINE_CURVE_WITH_KNOTS") && {
                    let from = l.find("(#").unwrap();
                    l[from..from + l[from..].find(')').unwrap()]
                        .matches('#')
                        .count()
                        == n.control().len()
                }
            })
            .unwrap();
        let id = lines[at].split(" = ").next().unwrap().to_owned();
        let points: Vec<String> = c
            .control()
            .iter()
            .enumerate()
            .map(|(j, p)| {
                // Slid along the walls where they pass nearest a tangency.
                let y = if p.z > 0.4999 {
                    p.y + 3.0 * eps_in * p.y.signum()
                } else {
                    p.y
                };
                format!(
                    "#{} = CARTESIAN_POINT('', ({:?}, {y:?}, {:?}));",
                    FIRST + j,
                    p.x,
                    p.z
                )
            })
            .collect();
        lines[at] = spline_record(&id, &c);
        lines.splice(at..at, points);
        lines.join("\n") + "\n"
    };
    let options = ImportOptions {
        eps_in: Some(eps_in),
    };
    let (out, pad) = vol(&native);
    let read = |fold: f64| match import_step(printed(fold), &options, tol()) {
        Ok(StepImport::Solid { body, .. }) => Ok(vol(&body.into_body())),
        Ok(other) => panic!("one solid: {other:?}"),
        Err(e) => Err(e.render()),
    };
    let (home, home_pad) = read(0.0).expect("the edge printed without a fold reads back");
    assert!((home - out).abs() <= pad + home_pad, "{home} is {out}");
    let (home, home_pad) = read(1e-5).unwrap_or_else(|e| panic!("the folded edge: {e}"));
    assert!(
        (home - out).abs() <= pad + home_pad,
        "folded: {home} is {out}"
    );
}

/// The numbers of a record's last bracketed list.
fn numbers(l: &str) -> Vec<f64> {
    let (from, to) = (l.rfind('(').unwrap() + 1, l.find(')').unwrap());
    let list = l[from..to].split(',').map(|x| x.trim().parse().unwrap());
    list.collect()
}

/// `text` with each circle and ellipse printed as a closed spline through it,
/// `laps` times round from the angle `start` of its own, run back and used
/// against its sense where `back`. How many there were.
fn printed_whole(text: &str, start: f64, laps: u32, back: bool) -> (String, usize) {
    let record = |id: &str| {
        let found = text.lines().find(|l| l.starts_with(&format!("{id} = ")));
        found.unwrap()
    };
    // A record's arguments past its empty name.
    let arguments = |l: &str| -> Vec<String> {
        let (_, args) = l.split_once("'', ").unwrap();
        let args = args.trim_end_matches([')', ';']).split(", ");
        args.map(str::to_owned).collect()
    };
    let (mut out, mut conics, mut first) = (Vec::new(), Vec::new(), 0);
    for l in text.lines() {
        let radii = match l.split_once(" = ") {
            Some((_, r)) if r.starts_with("CIRCLE") => {
                let args = arguments(l);
                let r: f64 = args[1].parse().unwrap();
                Some((args, (r, r)))
            }
            Some((_, r)) if r.starts_with("ELLIPSE") => {
                let args = arguments(l);
                let radii = (args[1].parse().unwrap(), args[2].parse().unwrap());
                Some((args, radii))
            }
            _ => None,
        };
        let Some((args, (a, b))) = radii else {
            out.push(l.to_owned());
            continue;
        };
        let id = l.split_once(" = ").unwrap().0;
        let frame: Vec<Vec3<f64>> = arguments(record(&args[0]))
            .iter()
            .map(|id| numbers(record(id)))
            .map(|v| Vec3::new(v[0], v[1], v[2]))
            .collect();
        let (o, z, x) = (frame[0], frame[1], frame[2]);
        let y = z.cross(x);
        let steps = 1000 * laps;
        let points: Vec<_> = (0..=steps)
            .map(|k| if back { steps - k } else { k })
            .map(|k| {
                let k = f64::from(k % 1000) / 1000.0;
                let (s, c) = (start + core::f64::consts::TAU * k).sin_cos();
                Point3::origin() + o + x * (a * c) + y * (b * s)
            })
            .collect();
        let c = geom::NurbsCurve3::interpolate(&points, 3).unwrap();
        let mut spline = spline_record(id, &c);
        for (j, p) in c.control().iter().enumerate().rev() {
            let at = format!("#{}", FIRST + first + j);
            out.push(format!(
                "{at} = CARTESIAN_POINT('', ({:?}, {:?}, {:?}));",
                p.x, p.y, p.z
            ));
            spline = spline.replace(&format!("#{}", FIRST + j), &at);
        }
        out.push(spline);
        first += 10_000;
        conics.push(id.to_owned());
    }
    if back {
        for l in &mut out {
            let conic = |id: &String| l.contains(&format!(", {id}, ."));
            if l.contains(" = EDGE_CURVE") && conics.iter().any(conic) {
                *l = match l.contains(".T.") {
                    true => l.replace(".T.", ".F."),
                    false => l.replace(".F.", ".T."),
                };
            }
        }
    }
    (out.join("\n") + "\n", conics.len())
}

/// **A rim that is an arc, printed as its whole closed curve, reads back
/// wherever that curve starts**, inside the arc or out of it, and whichever
/// way it runs: a round bar with a flat, its top cut on a slant, so one rim is
/// of a circle and one of an ellipse. Red where the print is read only from
/// its start to its end. One that runs its curve twice names no arc, and
/// refuses.
#[test]
fn an_arc_printed_as_its_whole_closed_curve_reads_back_from_any_start() {
    if tol().get().eps < 1e-10 {
        test_utils::vacuity::stood_down("a whole print", "an interpolant nearer its circle");
        return;
    }
    let turn = 5.0 * core::f64::consts::FRAC_PI_3;
    let corners = vec![
        (Point2::new(1.0, 0.0), f64::tan(turn / 4.0)),
        (Point2::new(turn.cos(), turn.sin()), 0.0),
    ];
    let bar = at_rest(&ts::prism(corners, 3.0, tol()));
    let half = [(-4.0, -4.0), (4.0, -4.0), (4.0, 4.0), (-4.0, 4.0)];
    let half = half.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let over = at_rest(&ts::prism(half, 8.0, tol()));
    let over = moved(&shifted(&over, 1.5), Vec3::new(1.0, 0.0, 0.0), 20.0);
    let BooleanResult::Body(cut) = topo::subtract(&bar, &over, tol()).unwrap() else {
        panic!("one body")
    };
    let native = (*cut.body).clone();
    let options = step_export::StepOptions::default();
    let text = step_export::step_string(&at_rest(&native), &options, tol()).unwrap();
    let read = |text: &str| match import_step(text, &ImportOptions::default(), tol()) {
        Ok(StepImport::Solid { body, .. }) => Ok(vol(&body.into_body())),
        Ok(other) => panic!("one solid: {other:?}"),
        Err(e) => Err(e.render()),
    };
    let (out, pad) = vol(&native);
    // Three starts inside the arc and, the last, one on the turn's lost sixth.
    for back in [false, true] {
        for start in [0.1, 2.5, 4.8, 5.7] {
            let (printed, conics) = printed_whole(&text, start, 1, back);
            assert_eq!(conics, 2);
            let (home, home_pad) =
                read(&printed).unwrap_or_else(|e| panic!("from {start}, run back {back}: {e}"));
            assert!((home - out).abs() <= pad + home_pad, "{home} is {out}");
        }
        // Each vertex has a foot on either lap, and from these two the feet
        // that are found name an arc: red where the second lap is not looked for.
        for start in [2.5, 5.7] {
            let (twice, _) = printed_whole(&text, start, 2, back);
            let refused = read(&twice).unwrap_err();
            assert!(refused.contains("EdgeOnDescription"), "{refused}");
        }
    }
}

/// **An edge may cross the place where its closed printed curve starts.** A
/// round bar with a flat, 300 degrees of its turn left: each rim is an arc,
/// printed as the whole turn of its circle, a closed spline that starts at
/// `from` of the arc. Red where the print is read whole because its vertices'
/// feet come end first.
#[test]
fn an_arc_may_cross_the_start_of_its_closed_printed_curve() {
    if tol().get().eps < 1e-10 {
        test_utils::vacuity::stood_down("a whole print", "an interpolant nearer its circle");
        return;
    }
    let turn = 5.0 * core::f64::consts::FRAC_PI_3;
    let at = |angle: f64| {
        let (y, x) = angle.sin_cos();
        Point2::new(x, y)
    };
    let corners = vec![(at(0.0), f64::tan(turn / 4.0)), (at(turn), 0.0)];
    let native = ts::prism(corners, 1.0, tol());
    let options = step_export::StepOptions::default();
    let text = step_export::step_string(&at_rest(&native), &options, tol()).unwrap();
    let list = |of: Vec<String>| of.join(", ");
    let printed = |from: f64| {
        let mut out: Vec<String> = Vec::new();
        let (mut next, mut rims) = (900_000, 0);
        let arguments = |id: &str| {
            let found = text.lines().find(|l| l.starts_with(&format!("{id} = ")));
            found.unwrap().split_once("'', ").unwrap().1.to_owned()
        };
        for l in text.lines() {
            let Some((id, _)) = l.split_once(" = CIRCLE") else {
                out.push(l.to_owned());
                continue;
            };
            let placement = arguments(id);
            let centre = arguments(placement.split_once(',').unwrap().0);
            let centre = arguments(centre.split_once(',').unwrap().0);
            let z = centre.rsplit_once(", ").unwrap().1;
            let z: f64 = z.trim_end_matches([')', ';']).parse().unwrap();
            let points: Vec<_> = (0..=480)
                .map(|k| at(turn * from + core::f64::consts::TAU * f64::from(k % 480) / 480.0))
                .map(|p| Point3::new(p.x, p.y, z))
                .collect();
            let c = geom::NurbsCurve3::interpolate(&points, 3).unwrap();
            let first = next;
            for p in c.control() {
                out.push(format!(
                    "#{next} = CARTESIAN_POINT('', ({:?}, {:?}, {:?}));",
                    p.x, p.y, p.z
                ));
                next += 1;
            }
            let (values, counts): (Vec<_>, Vec<_>) = c
                .knot_values()
                .runs()
                .map(|(value, count)| (format!("{value:?}"), count.to_string()))
                .unzip();
            out.push(format!(
                "{id} = B_SPLINE_CURVE_WITH_KNOTS('', 3, ({}), .UNSPECIFIED., .T., .U., ({}), \
                 ({}), .UNSPECIFIED.);",
                list((first..next).map(|j| format!("#{j}")).collect()),
                list(counts),
                list(values),
            ));
            rims += 1;
        }
        assert_eq!(rims, 2, "two rims");
        out.join("\n") + "\n"
    };
    let (out, pad) = vol(&native);
    // From the lost part of the circle, and from two places inside the arc.
    for from in [1.1, 0.4, 0.75] {
        let text = printed(from);
        match import_step(&text, &ImportOptions::default(), tol()) {
            Ok(StepImport::Solid { body, .. }) => {
                let (home, home_pad) = vol(&body.into_body());
                assert!(
                    (home - out).abs() <= pad + home_pad,
                    "{from}: {home} is {out}"
                );
            }
            Ok(other) => panic!("one solid: {other:?}"),
            Err(e) => panic!("started at {from} of the arc: {}", e.render()),
        }
    }
}
