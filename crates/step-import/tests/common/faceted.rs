//! **A planar-faced solid as a mesh-based writer states it**: every face
//! on a `PLANE` of its own, every edge a `LINE`.
#![allow(dead_code)] // each consumer uses a subset
#![allow(unreachable_pub)] // why: root Cargo.toml, the `unreachable_pub` stanza
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom_core::{Point3, Tol, Vec3};
use topo::test_support::{brick, finished};

/// The solid of `faces`, each a loop of `points` by place, anticlockwise
/// from outside. The file states `uncertainty` in metres, or the run's ε.
pub fn faceted(points: &[Point3<f64>], faces: &[Vec<usize>], uncertainty: Option<f64>) -> String {
    // The rest of the file is a box's export, its shell given these faces.
    let tol = Tol::witness();
    let cube = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let options = step_export::StepOptions::default();
    let text = step_export::step_string(&finished("a box", cube, tol), &options, tol)
        .expect("the box exports");
    let mut entities: Vec<String> = Vec::new();
    let mut entity = |stated: String| {
        let id = 10_000 + entities.len();
        entities.push(format!("#{id} = {stated};"));
        id
    };
    let triple = |[x, y, z]: [f64; 3]| format!("('',({x:?},{y:?},{z:?}))");
    let point = |p: Point3<f64>| format!("CARTESIAN_POINT{}", triple([p.x, p.y, p.z]));
    let direction = |d: Vec3<f64>| {
        let d = d * (1.0 / d.norm());
        format!("DIRECTION{}", triple([d.x, d.y, d.z]))
    };
    let vertices: Vec<(usize, usize)> = points
        .iter()
        .map(|&p| {
            let at = entity(point(p));
            (at, entity(format!("VERTEX_POINT('',#{at})")))
        })
        .collect();
    let mut edges = BTreeMap::new();
    let mut stated = Vec::new();
    for face in faces {
        let sides = || face.iter().zip(face.iter().cycle().skip(1));
        let uses: Vec<String> = sides()
            .map(|(&a, &b)| {
                let (s, t) = (a.min(b), a.max(b));
                let edge = *edges.entry((s, t)).or_insert_with(|| {
                    let along = entity(direction(points[t] - points[s]));
                    let along = entity(format!("VECTOR('',#{along},1.)"));
                    let line = entity(format!("LINE('',#{},#{along})", vertices[s].0));
                    let (s, t) = (vertices[s].1, vertices[t].1);
                    entity(format!("EDGE_CURVE('',#{s},#{t},#{line},.T.)"))
                });
                let sense = if a < b { 'T' } else { 'F' };
                let used = entity(format!("ORIENTED_EDGE('',*,*,#{edge},.{sense}.)"));
                format!("#{used}")
            })
            .collect();
        let bound = entity(format!("EDGE_LOOP('',({}))", uses.join(",")));
        let bound = entity(format!("FACE_OUTER_BOUND('',#{bound},.T.)"));
        let from = points[face[0]];
        let area = sides().fold(Vec3::new(0.0, 0.0, 0.0), |sum, (&a, &b)| {
            sum + (points[a] - from).cross(points[b] - from)
        });
        let normal = entity(direction(area));
        let across = entity(direction(points[face[1]] - from));
        let origin = vertices[face[0]].0;
        let placed = entity(format!(
            "AXIS2_PLACEMENT_3D('',#{origin},#{normal},#{across})"
        ));
        let plane = entity(format!("PLANE('',#{placed})"));
        stated.push(format!(
            "#{}",
            entity(format!("ADVANCED_FACE('',(#{bound}),#{plane},.T.)"))
        ));
    }
    let shell = text
        .lines()
        .find(|l| l.contains(" = CLOSED_SHELL("))
        .expect("the box's shell");
    let id = &shell[..shell.find(' ').expect("an id")];
    let restated = format!(
        "{}\n{id} = CLOSED_SHELL('',({}));",
        entities.join("\n"),
        stated.join(",")
    );
    let text = text.replace(shell, &restated);
    let Some(uncertainty) = uncertainty else {
        return text;
    };
    let head = "LENGTH_MEASURE(";
    let at = text.find(head).expect("the uncertainty") + head.len();
    let end = at + text[at..].find(')').expect("its end");
    format!("{}{uncertainty:E}{}", &text[..at], &text[end..])
}
