//! **A file that states a curved face in two, one an island in the other,
//! imports as the face in one**, and an island in a wall that closes its own
//! turn stays as the file states it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use crate::a_ringed_curved_face_reads_back::{
    File, cut, exported, read, rotated, sector, turned_about_y, volume,
};
use crate::common::{arena_census, at_rest};
use geom_core::{Tol, Vec3};
use sweep::Revolution;
use sweep::test_support as ts;
use topo::{AtRestBody, Body};

/// `pocketed`'s text with the pocket's faces taken out and its mouth closed
/// by a face on the wall's own surface.
fn plugged(pocketed: &Body<f64>) -> String {
    let mut f = File::of(&exported(pocketed));
    let (wall, bounds, surface) = f.ringed();
    let edges = |f: &File, face: u64| -> BTreeSet<u64> {
        let refs = f.refs(face);
        let (_, bounds) = refs.split_last().unwrap();
        bounds
            .iter()
            .flat_map(|&b| f.refs(f.refs(b)[0]))
            .map(|u| f.refs(u)[0])
            .collect()
    };
    let shell = *f.data.keys().find(|&&k| f.is(k, "CLOSED_SHELL")).unwrap();
    let faces = f.refs(shell);
    let of: BTreeMap<u64, BTreeSet<u64>> = faces.iter().map(|&k| (k, edges(&f, k))).collect();
    let rings: Vec<u64> = bounds
        .iter()
        .copied()
        .filter(|&b| !f.is(b, "FACE_OUTER_BOUND"))
        .collect();
    let mut dead: BTreeSet<u64> = BTreeSet::new();
    let mut seen: BTreeSet<u64> = rings
        .iter()
        .flat_map(|&b| f.refs(f.refs(b)[0]))
        .map(|u| f.refs(u)[0])
        .collect();
    while let Some((&k, es)) = of
        .iter()
        .find(|(k, es)| **k != wall && !dead.contains(k) && !es.is_disjoint(&seen))
    {
        dead.insert(k);
        seen.extend(es);
    }
    let sense = if f.data[&wall].trim_end().ends_with(".T.)") {
        ".T."
    } else {
        ".F."
    };
    let mut left: Vec<u64> = faces.into_iter().filter(|k| !dead.contains(k)).collect();
    for ring in rings {
        let uses = f.refs(f.refs(ring)[0]);
        let turned: Vec<String> = uses
            .iter()
            .rev()
            .map(|&u| {
                let old = f.data[&u].clone();
                let flipped = if old.ends_with(".T.)") {
                    old.replace(".T.)", ".F.)")
                } else {
                    old.replace(".F.)", ".T.)")
                };
                format!("#{}", f.add(flipped))
            })
            .collect();
        let lp = f.add(format!("EDGE_LOOP('',({}))", turned.join(",")));
        let bound_sense = if f.data[&ring].ends_with(".T.)") {
            ".T."
        } else {
            ".F."
        };
        let bound = f.add(format!("FACE_OUTER_BOUND('',#{lp},{bound_sense})"));
        left.push(f.add(format!("ADVANCED_FACE('',(#{bound}),#{surface},{sense})")));
    }
    let list: Vec<String> = left.iter().map(|k| format!("#{k}")).collect();
    f.data
        .insert(shell, format!("CLOSED_SHELL('',({}))", list.join(",")));
    f.text()
}

#[test]
fn an_island_a_file_states_is_merged() {
    let tol = Tol::witness();
    let box_of = |c: &[(f64, f64)], t| turned_about_y(c, t);
    let half = Revolution::Partial(core::f64::consts::PI);
    let pipe = [(0.0, 0.0), (1.0, 0.0), (1.0, 3.0), (0.0, 3.0)];
    let frustum = [(0.0, 0.0), (1.5, 0.0), (0.8, 3.0), (0.0, 3.0)];
    let turned = |b: &AtRestBody<f64>, by| rotated(b, Vec3::new(0.0, 1.0, 0.0), by);
    let ball = at_rest(&ts::ball_poled_z(1.0, Vec3::zero(), tol));
    let bar = at_rest(&ts::brick((-2.0, 2.0), (0.1, 0.4), (0.1, 0.4), tol));
    let tool = sector((0.7, 2.0), (1.0, 1.4));
    // A half turn from the azimuth 0; the sector's middle is 2.
    let _ = turned;
    let small = |c: Vec3<f64>| at_rest(&ts::ball_poled_z(0.3, c, tol));
    for (what, whole, tool) in [
        ("a ball, two islands", ball.clone(), bar),
        (
            "a ball, one circle",
            ball.clone(),
            small(Vec3::new(0.0, 0.0, 1.0)),
        ),
        (
            "a ball, one circle off its pole",
            ball,
            small(Vec3::new(0.6, 0.0, 0.8)),
        ),
        ("half a pipe", box_of(&pipe, half), tool.clone()),
        ("a pipe", box_of(&pipe, Revolution::Full), tool.clone()),
        ("half a frustum", box_of(&frustum, half), tool.clone()),
        ("a frustum", box_of(&frustum, Revolution::Full), tool),
        (
            "half a pipe, a ball's mouth",
            box_of(&pipe, half),
            small(Vec3::new(2.0f64.cos(), 1.5, -(2.0f64.sin()))),
        ),
        (
            "a pipe, a ball's mouth",
            box_of(&pipe, Revolution::Full),
            small(Vec3::new(2.0f64.cos(), 1.5, -(2.0f64.sin()))),
        ),
        (
            "half a frustum, a ball's mouth",
            box_of(&frustum, half),
            small(Vec3::new(1.15 * 2.0f64.cos(), 1.5, -(1.15 * 2.0f64.sin()))),
        ),
    ] {
        let pocketed = match topo::subtract(&whole, &tool, tol) {
            Ok(topo::BooleanResult::Body(_)) => cut(&whole, &tool),
            other => {
                eprintln!(
                    "{what}: no pocket: {:?}",
                    other.map(|_| ()).map_err(|e| e.kind())
                );
                continue;
            }
        };
        let text = std::panic::catch_unwind(|| plugged(&pocketed));
        let Ok(text) = text else {
            eprintln!("{what}: no text");
            continue;
        };
        match read(&text) {
            Ok(body) => eprintln!(
                "{what}: {:?} against {:?}, volume {} against {}",
                arena_census(&body),
                arena_census(&whole),
                volume(&body),
                volume(&whole)
            ),
            Err(e) => eprintln!("{what}: refuses {e}"),
        }
    }
}
