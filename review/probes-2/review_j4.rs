//! Review probe for PR 10651: `seg`'s verdict on corners read from the file
//! that `J4_CASES` names, one `eps a.. b..` a line, the first segment ending at the
//! vertex where the second starts.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::Segment;
use crate::seg::{Consistency, Seg, build_seg};
use geom_core::{Arc2, Band, Point2};

fn seg(it: &mut std::str::SplitWhitespace<'_>, band: Band) -> Option<Seg<f64>> {
    let kind = it.next().unwrap();
    let n = if kind == "L" { 4 } else { 8 };
    let x: Vec<f64> = (0..n).map(|_| it.next().unwrap().parse().unwrap()).collect();
    let s = if kind == "L" {
        Segment::Line
    } else {
        Segment::Arc(Arc2 { centre: Point2::new(x[4], x[5]), radius: x[6], sweep: x[7] })
    };
    build_seg(Point2::new(x[0], x[1]), Point2::new(x[2], x[3]), s, Consistency::Decide, band).ok()
}

#[test]
#[ignore = "a probe"]
fn seg_says() {
    let text = std::fs::read_to_string(std::env::var("J4_CASES").unwrap()).unwrap();
    let mut out = String::new();
    for l in text.lines() {
        let mut it = l.split_whitespace();
        let eps: f64 = it.next().unwrap().parse().unwrap();
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let (mut one, mut two) = (it.clone(), it.clone());
        let a = seg(&mut one, band);
        let _ = seg(&mut two, band);
        let b = seg(&mut two, band);
        let c = seg(&mut it, band);
        let said = match (a, b, c) {
            (Some(a), Some(b), Some(c)) => {
                match crate::validate::judge_pair(&[vec![a, b, c]], (0, 0), (0, 1), band) {
                    Ok(()) => "clear".to_owned(),
                    Err(crate::ProfileError::NonSimple { kind, .. }) => format!("{kind:?}"),
                    Err(crate::ProfileError::TangentialContact { .. }) => "tangential".to_owned(),
                    Err(crate::ProfileError::Escalated { .. }) => "escalated".to_owned(),
                    Err(e) => format!("{e:?}"),
                }
            }
            _ => "unbuilt".to_owned(),
        };
        out += &said;
        out.push('\n');
    }
    std::fs::write(std::env::var("J4_OUT").unwrap(), out).unwrap();
}

/// A table arc whose end vertex stands 0.9 ε outside its circle, and a leg
/// back from there `turn` inside its tangent: it enters the circle
/// `0.9 ε / turn` from the vertex. What today's validation says of the closed
/// loop, and what a pass that excuses the vertex where `joined` is empty reads.
#[test]
fn a_leg_that_crosses_beside_a_vertex_off_its_arc() {
    use geom_brep::curve_pair::{InOnePlane, SpanEnd};
    let band = Band::linear(geom_core::Tol::witness()).unwrap();
    let eps = band.zero();
    for turn in [1e-2, 1e-3, 2e-4] {
        let pt = |x: f64, y: f64| Point2::new(x, y);
        let v = pt(1.0 + 0.9 * eps, 0.0);
        let (sin, cos) = f64::sin_cos(turn);
        let w = pt(v.x - turn * sin, -turn * cos);
        let start = pt(f64::cos(1.0), -f64::sin(1.0));
        let arc = Segment::Arc(Arc2 { centre: pt(0.0, 0.0), radius: 1.0, sweep: 1.0 });
        let far = pt(0.0, -0.3);
        let vertices = vec![start, v, w, far];
        let segments = vec![arc, Segment::Line, Segment::Line, Segment::Line];
        let build = |a, b, s| build_seg(a, b, s, Consistency::Decide, band).ok().unwrap();
        let (p, q) = (build(start, v, arc), build(v, w, Segment::Line));
        let raw = <crate::ProfileLoop<f64> as crate::RawLoop<f64>>::new(vertices.into_iter().zip(segments));
        let profile = crate::Profile::new(crate::SketchPlane::xy(), vec![raw]);
        let today = profile.validate(geom_core::Tol::witness()).map(|_| ());
        let read = crate::test_support::PairAsRead::of(&p, &q, &[crate::seg::SharedEnds::EndToStart], band).unwrap();
        let [one, two] = [0, 1].map(|k| crate::plane_differential::reads::lowered(&read.pair[k]));
        let met = InOnePlane::in_sketch(one, two)
            .sharing(&[(SpanEnd::Stop, SpanEnd::Start)], band)
            .meet(band);
        println!("differential's ruling: {:?}", crate::plane_differential::reads::judge_pair(&read, band));
        println!("turn {turn:e}, crossing {:.3e} m from the vertex: today {today:?}\n  instance: {:?}", 0.9 * eps / turn,
            met.map(|m| (m.points.len(), m.took_in.len())).map_err(|r| r.fault));
    }
}

/// What `seg`, the plane reader and the PR's `judge_pair` say of the corners in `J4_CASES`,
/// `eps host | leg | leg`, the leg the hull of the two.
#[test]
#[ignore = "a probe"]
fn over_boxes() {
    use crate::plane_differential::reads;
    use geom_core::{Interval};
    type Words<'a> = std::str::SplitWhitespace<'a>;
    /// The hull of the segments next in `it` and in `other`.
    fn lifted<'a>(it: &mut Words<'a>, other: &mut Words<'a>, band: Band) -> Option<Seg<Interval>> {
        let kind = it.next().unwrap();
        assert_eq!(kind, other.next().unwrap());
        let n = if kind == "L" { 4 } else { 8 };
        let x: Vec<Interval> =
            (0..n)
                .map(|_| {
                    let [p, q] = [&mut *it, &mut *other].map(|w| w.next().unwrap().parse::<f64>().unwrap());
                    Interval::from_bounds(p.min(q), p.max(q))
                })
                .collect();
        let s = if kind == "L" {
            Segment::Line
        } else {
            Segment::Arc(Arc2 { centre: Point2::new(x[4], x[5]), radius: x[6], sweep: x[7] })
        };
        build_seg(Point2::new(x[0], x[1]), Point2::new(x[2], x[3]), s, Consistency::Decide, band).ok()
    }
    let text = std::fs::read_to_string(std::env::var("J4_CASES").unwrap()).unwrap();
    for l in text.lines() {
        let mut it = l.split_whitespace();
        let eps: f64 = it.next().unwrap().parse().unwrap();
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let (host, legs) = l.split_once('|').unwrap();
        let (one, two) = legs.split_once('|').unwrap();
        let host = host.trim_start().split_once(' ').unwrap().1;
        let words = str::split_whitespace;
        let [a, c] = [(); 2].map(|()| lifted(&mut words(host), &mut words(host), band));
        let b = lifted(&mut words(one), &mut words(two), band);
        let (Some(a), Some(b), Some(c)) = (a, b, c) else { println!("unbuilt"); continue };
        let read = crate::test_support::PairAsRead::of(&a, &b, &[crate::seg::SharedEnds::EndToStart], band).unwrap();
        let ruled = reads::judge_pair(&read, band).map(|d| d.map(reads::Difference::name));
        let [p, q] = [0, 1].map(|k| reads::lowered(&read.pair[k]));
        let met = geom_brep::curve_pair::InOnePlane::in_sketch(p, q)
            .sharing(&[(geom_brep::curve_pair::SpanEnd::Stop, geom_brep::curve_pair::SpanEnd::Start)], band)
            .meet(band);
        let met = met.map_or("refuses".to_owned(), |m| format!("{} point, took in {}", m.points.len(), m.took_in.len()));
        let seg = match crate::validate::judge_pair(&[vec![a, b, c]], (0, 0), (0, 1), band) {
            Ok(()) => "clear".to_owned(),
            Err(crate::ProfileError::NonSimple { kind, .. }) => format!("{kind:?}"),
            Err(e) => format!("{e:?}").chars().take(30).collect(),
        };
        println!("CASE seg {seg} | reader {met} | judge {:.60}", format!("{ruled:?}"));
    }
}
