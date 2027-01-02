//! **A block with a slot narrower than two walls shells when it is read back
//! from STEP**, to its closed form, however the file turns its planes'
//! reference directions.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom_core::{Tol, Vec3};
use step_export::{StepOptions, step_string};
use step_import::{StepImport, import_step};
use sweep::test_support::cut_block::CutBlock;
use sweep::test_support::drawn_in::{SLOTTED_BAR_LENGTH, prism_walls, slotted_bar};
use sweep::test_support::{corners, finished, prism};
use topo::AtRestBody;

use crate::common;

const MM: f64 = 1e-3;

/// The solid that `text` holds, shelled by `t`, has the volume `want`.
fn read_back_shells(label: &str, text: &str, t: f64, want: f64) {
    let tol = Tol::witness();
    let back = match import_step(text, &common::own_import_options(), tol) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(other) => panic!("{label}: imported as no solid: {other:?}"),
        Err(e) => panic!("{label}: import: {}", e.render()),
    };
    let out = topo::shell(&back, t, tol, geom_core::WorkAllowance::ONE)
        .unwrap_or_else(|e| panic!("{label}: shells, got {e}"))
        .body;
    let got = topo::mass_properties(&out, tol, topo::test_support::pinned_resolution(tol))
        .expect("the walls are measured")
        .enclosure;
    let slack = got.volume_pad + tol.eps() * 0.1 + 1e-15;
    assert!(
        (got.volume - want).abs() <= slack,
        "{label}: volume {} (pad {}), want {want}",
        got.volume,
        got.volume_pad,
    );
}

fn written(body: &AtRestBody<f64>) -> String {
    step_string(body, &StepOptions::default(), Tol::witness()).unwrap()
}

#[test]
fn a_grooved_block_read_back_shells() {
    let range = |(lo, hi): (f64, f64)| (lo * MM, hi * MM);
    let part = CutBlock {
        block: [(0.0, 60.0), (0.0, 40.0), (0.0, 30.0)].map(range),
        cuts: vec![
            [(15.0, 18.0), (-1.0, 41.0), (10.0, 31.0)].map(range),
            [(40.0, 40.5), (10.0, 30.0), (10.0, 31.0)].map(range),
        ],
    };
    let (text, t) = (written(&part.body(Tol::witness())), 2.0 * MM);
    read_back_shells("a groove and a slot", &text, t, part.walls(t));
}

/// `text` with the reference direction of each PLANE turned by `turn` about
/// its normal: the same solid, its planes' frames stated otherwise.
fn planes_turned(text: &str, turn: f64) -> String {
    let entities: BTreeMap<&str, &str> = (text.lines())
        .filter_map(|line| line.strip_suffix(';')?.split_once('='))
        .map(|(id, says)| (id.trim(), says.trim()))
        .collect();
    let refs = |says: &str| -> Vec<String> {
        let ids = says.split('#').skip(1).map(|rest| {
            let end = rest.find(|c: char| !c.is_ascii_digit());
            format!("#{}", &rest[..end.unwrap_or(rest.len())])
        });
        ids.collect()
    };
    let direction = |id: &str| {
        let says = entities[id];
        let (open, close) = (says.rfind('(').unwrap(), says.find(')').unwrap());
        let xyz: Vec<f64> = (says[open + 1..close].split(','))
            .map(|x| x.trim().parse().unwrap())
            .collect();
        Vec3::new(xyz[0], xyz[1], xyz[2])
    };
    let mut out = text.to_owned();
    let mut added = String::new();
    let planes = entities.values().filter(|says| says.starts_with("PLANE"));
    for (i, plane) in planes.enumerate() {
        let place = &refs(plane)[0];
        let says = entities[place.as_str()];
        let [_, normal, along] = &refs(says)[..] else {
            panic!("a plane's placement: {says}");
        };
        let (n, u) = (direction(normal), direction(along));
        let u = u * turn.cos() + n.cross(u) * turn.sin();
        let id = format!("#{}", 900_000 + i);
        added += &format!(
            "{id}=DIRECTION('',({:.17E},{:.17E},{:.17E}));\n",
            u.x, u.y, u.z
        );
        let turned = says.replace(&format!("{along})"), &format!("{id})"));
        assert_ne!(says, turned, "{says}");
        out = out.replace(&format!("{place}={says};"), &format!("{place}={turned};"));
    }
    assert!(!added.is_empty(), "no plane is stated");
    out.insert_str(out.rfind("ENDSEC;").unwrap(), &added);
    out
}

/// **Whether air stands between two walls does not turn on how their planes'
/// frames are stated.** A leaning side's box in a turned frame runs on past
/// the slot's floor, and there through the other side's plane.
#[test]
fn a_slot_whose_planes_are_stated_turned_shells() {
    let tol = Tol::witness();
    let outline = slotted_bar(1.0, 0.1);
    let bar = prism(corners(&outline), SLOTTED_BAR_LENGTH, tol);
    let text = written(&finished("the bar", bar, tol));
    for turn in [0.3, 0.785, 1.2] {
        let turned = planes_turned(&text, turn);
        for t in [3.0 * MM, 4.0 * MM, 4.8 * MM] {
            let label = format!("planes turned {turn}, wall {t}");
            read_back_shells(
                &label,
                &turned,
                t,
                prism_walls(&outline, SLOTTED_BAR_LENGTH, t),
            );
        }
    }
}
