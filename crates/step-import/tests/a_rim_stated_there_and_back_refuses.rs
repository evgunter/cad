//! **A rim split in two arcs of which one runs back over the other** bounds
//! nothing, and the file contradicts itself. The join takes the vertex between
//! two arcs of one circle out only where the circle passes it from the one to
//! the other.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};
use core::fmt::Write as _;

use geom_core::Tol;
use step_import::{ImportOptions, StepImport, import_step};

fn tol() -> Tol {
    Tol::witness()
}

/// Which way the two arcs of a split rim say they run on its circle, as
/// `same_sense`. Both vertices are listed in the circle's own order, so only
/// `.T.` is true of either.
type Senses = [bool; 2];

const HONEST: Senses = [true, true];

/// The top rim at radius `r`, from the seam to `split` of a turn and on round.
#[derive(Clone, Copy)]
struct Rim {
    r: f64,
    split: f64,
    senses: Senses,
}

/// The records of a file, and the number of the last one.
struct File {
    text: String,
    last: usize,
}

impl File {
    fn put(&mut self, record: &str) -> String {
        self.last += 1;
        writeln!(self.text, "#{}={record};", self.last).unwrap();
        format!("#{}", self.last)
    }

    fn vertex(&mut self, r: f64, turn: f64, z: f64) -> (String, String) {
        let (s, c) = (TAU * turn).sin_cos();
        let (x, y) = (r * c, r * s);
        let at = self.put(&format!("CARTESIAN_POINT('',({x:?},{y:?},{z:?}))"));
        let vertex = self.put(&format!("VERTEX_POINT('',{at})"));
        (at, vertex)
    }

    /// A loop of `edges`, each with the way the loop runs it, as a bound.
    fn bound(&mut self, kind: &str, edges: &[(&String, bool)]) -> String {
        let run = |way: bool| if way { ".T." } else { ".F." };
        let uses: Vec<_> = edges
            .iter()
            .map(|(edge, way)| self.put(&format!("ORIENTED_EDGE('',*,*,{edge},{})", run(*way))))
            .collect();
        let around = self.put(&format!("EDGE_LOOP('',({}))", uses.join(",")));
        self.put(&format!("{kind}('',{around},.T.)"))
    }
}

/// A wall about the axis from `z` 0 to 2 with its seam, its bottom rim and the
/// two arcs of its top one.
struct Wall {
    surface: String,
    seam: String,
    bottom: String,
    top: [String; 2],
}

fn wall(file: &mut File, rim: Rim, [low, high, up]: [&String; 3]) -> Wall {
    let Rim { r, split, senses } = rim;
    let surface = file.put(&format!("CYLINDRICAL_SURFACE('',{low},{r:?})"));
    let circles = [low, high].map(|at| file.put(&format!("CIRCLE('',{at},{r:?})")));
    let (foot, v0) = file.vertex(r, 0.0, 0.0);
    let (_, v1) = file.vertex(r, 0.0, 2.0);
    let (_, v2) = file.vertex(r, split, 2.0);
    let along = file.put(&format!("VECTOR('',{up},1.)"));
    let line = file.put(&format!("LINE('',{foot},{along})"));
    let mut edge = |from: &str, to: &str, curve: &str, way: bool| {
        let way = if way { ".T." } else { ".F." };
        file.put(&format!("EDGE_CURVE('',{from},{to},{curve},{way})"))
    };
    Wall {
        surface,
        seam: edge(&v0, &v1, &line, true),
        bottom: edge(&v0, &v0, &circles[0], true),
        top: [
            edge(&v1, &v2, &circles[1], senses[0]),
            edge(&v2, &v1, &circles[1], senses[1]),
        ],
    }
}

/// A rod of height 2 whose wall ends in `outer`, with a hole through it whose
/// wall ends in `inner`, if there is one.
fn rod(outer: Rim, inner: Option<Rim>) -> String {
    let mut file = File {
        text: String::new(),
        last: 0,
    };
    let f = &mut file;
    let up = f.put("DIRECTION('',(0.,0.,1.))");
    let out = f.put("DIRECTION('',(1.,0.,0.))");
    let [low, high] = ["0.", "2."].map(|z| {
        let at = f.put(&format!("CARTESIAN_POINT('',(0.,0.,{z}))"));
        f.put(&format!("AXIS2_PLACEMENT_3D('',{at},{up},{out})"))
    });
    let planes = [&low, &high].map(|at| f.put(&format!("PLANE('',{at})")));
    let places = [&low, &high, &up];
    let out = wall(f, outer, places);
    let hole = inner.map(|rim| wall(f, rim, places));
    let (first, second) = (&out.top[0], &out.top[1]);
    let round = [
        (&out.bottom, true),
        (&out.seam, true),
        (second, false),
        (first, false),
        (&out.seam, false),
    ];
    let side = f.bound("FACE_OUTER_BOUND", &round);
    let mut tops = vec![f.bound("FACE_OUTER_BOUND", &[(first, true), (second, true)])];
    let mut bottoms = vec![f.bound("FACE_OUTER_BOUND", &[(&out.bottom, false)])];
    let mut faces = vec![f.put(&format!("ADVANCED_FACE('',({side}),{},.T.)", out.surface))];
    if let Some(hole) = &hole {
        let (first, second) = (&hole.top[0], &hole.top[1]);
        let round = [
            (&hole.seam, true),
            (first, true),
            (second, true),
            (&hole.seam, false),
            (&hole.bottom, false),
        ];
        let side = f.bound("FACE_OUTER_BOUND", &round);
        tops.push(f.bound("FACE_BOUND", &[(second, false), (first, false)]));
        bottoms.push(f.bound("FACE_BOUND", &[(&hole.bottom, true)]));
        faces.push(f.put(&format!("ADVANCED_FACE('',({side}),{},.F.)", hole.surface)));
    }
    for (bounds, plane, way) in [(tops, &planes[1], ".T."), (bottoms, &planes[0], ".F.")] {
        let bounds = bounds.join(",");
        faces.push(f.put(&format!("ADVANCED_FACE('',({bounds}),{plane},{way})")));
    }
    let shell = f.put(&format!("CLOSED_SHELL('',({}))", faces.join(",")));
    let solid = f.put(&format!("MANIFOLD_SOLID_BREP('',{shell})"));
    let length = f.put("(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT($,.METRE.))");
    let angle = f.put("(NAMED_UNIT(*)PLANE_ANGLE_UNIT()SI_UNIT($,.RADIAN.))");
    let cone = f.put("(NAMED_UNIT(*)SI_UNIT($,.STERADIAN.)SOLID_ANGLE_UNIT())");
    let near = f.put(&format!(
        "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-9),{length},'','')"
    ));
    let context = f.put(&format!(
        "(GEOMETRIC_REPRESENTATION_CONTEXT(3)GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT(({near}))\
         GLOBAL_UNIT_ASSIGNED_CONTEXT(({length},{angle},{cone}))REPRESENTATION_CONTEXT('',''))"
    ));
    f.put(&format!(
        "ADVANCED_BREP_SHAPE_REPRESENTATION('',({solid}),{context})"
    ));
    format!(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\n\
         FILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\n\
         DATA;\n{}ENDSEC;\nEND-ISO-10303-21;\n",
        file.text
    )
}

/// The faces, edges and vertices of `text`'s one body and its volume, or the
/// refusal as it is rendered.
fn read(text: &str) -> Result<([usize; 3], f64), String> {
    match import_step(text, &ImportOptions::default(), tol()) {
        Ok(StepImport::Solid { body, .. }) => Ok((
            [
                body.faces().count(),
                body.edges().count(),
                body.vertices().count(),
            ],
            topo::test_support::pinned_volume("the rod", &body, tol()).volume,
        )),
        Ok(other) => panic!("one solid: {other:?}"),
        Err(e) => Err(e.render()),
    }
}

const SPLITS: [f64; 4] = [0.04, 0.25, 0.6, 0.96];

/// **A rim of two arcs that run on from one another is one circle**, whatever
/// vertex the file puts on it.
#[test]
fn a_rim_split_in_two_arcs_joins() {
    for split in SPLITS {
        let rim = |r| Rim {
            r,
            split,
            senses: HONEST,
        };
        let (cells, volume) = read(&rod(rim(1.0), None)).unwrap();
        assert_eq!(cells, [3, 3, 2], "split at {split}");
        assert!((volume - TAU).abs() < 1e-6, "{volume}");
        let (cells, volume) = read(&rod(rim(1.0), Some(rim(0.5)))).unwrap();
        assert_eq!(cells, [4, 6, 4], "both split at {split}");
        assert!((volume - 1.5 * PI).abs() < 1e-6, "{volume}");
    }
}

/// **A rim that runs there and back refuses**, on the rod's own wall and on its
/// hole's, whichever of the two arcs says so. Red on the first arc's if the
/// join takes two arcs that leave their vertex the same way for one circle
/// that passes it.
#[test]
fn a_rim_stated_there_and_back_refuses() {
    for split in SPLITS {
        for senses in [[false, true], [true, false], [false, false]] {
            let rim = |r, senses| Rim { r, split, senses };
            let files = [
                ("the rod's rim", rod(rim(1.0, senses), None)),
                (
                    "the hole's rim",
                    rod(rim(1.0, HONEST), Some(rim(0.5, senses))),
                ),
            ];
            for (which, text) in files {
                let what = format!("{which} split at {split}, {senses:?}");
                let refused = read(&text).map(drop).expect_err(&what);
                // Both false is a rim the other way round, which its faces deny.
                let back = refused.contains("and then back over it along edge #");
                assert_eq!(back, senses[0] != senses[1], "{what}: {refused}");
            }
        }
    }
}
