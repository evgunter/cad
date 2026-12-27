//! **A thread whose flanks the file states in patches** beside a crest and a
//! root that it states whole. An edge ends where a flank's patch does, so no
//! edge goes round the crest more than once, though the crest does: it is
//! read as the cylinder that it lies on. The patches come back as they are.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom::NurbsCurve3;
use geom_core::spline::KnotVector;
use geom_core::{Point3, Tol};
use step_import::{ImportOptions, StepImport, import_step};

use super::a_screw_round_trips::{read, rod};

/// A file's records by their numbers, each without its number and its end.
struct Records {
    of: BTreeMap<u32, String>,
}

/// Every `#n` in a record, in order.
fn refs(record: &str) -> Vec<u32> {
    (record.split('#').skip(1))
        .map(|t| {
            let end = t.find(|c: char| !c.is_ascii_digit()).unwrap_or(t.len());
            t[..end].parse().unwrap()
        })
        .collect()
}

/// The lists of a record that hold no list, in order.
fn lists(record: &str) -> Vec<&str> {
    let ends = record.match_indices(')').map(|(end, _)| end);
    ends.filter_map(|end| {
        let before = &record[..end];
        let open = before.rfind('(')?;
        (before.rfind(')') < Some(open)).then(|| &record[open + 1..end])
    })
    .collect()
}

fn numbers(list: &str) -> Vec<f64> {
    list.split(',').map(|x| x.trim().parse().unwrap()).collect()
}

fn joined(ids: &[u32]) -> String {
    let named: Vec<_> = ids.iter().map(|i| format!("#{i}")).collect();
    named.join(", ")
}

/// The clamped knots that a file's multiplicities and values state.
fn knots(many: &str, values: &str) -> KnotVector {
    let many: Vec<usize> = (many.split(','))
        .map(|m| m.trim().parse().unwrap())
        .collect();
    let values = numbers(values);
    let all = values.into_iter().zip(&many);
    let all = all.flat_map(|(v, &m)| core::iter::repeat_n(v, m)).collect();
    KnotVector::clamped(all, many[0] - 1).unwrap()
}

/// What a file states of `knots`: the multiplicities and the values.
fn stated(knots: &KnotVector) -> (String, String) {
    let mut runs: Vec<(f64, usize)> = Vec::new();
    for &k in knots.knots() {
        match runs.last_mut() {
            Some((last, many)) if last.to_bits() == k.to_bits() => *many += 1,
            _ => runs.push((k, 1)),
        }
    }
    let many: Vec<_> = runs.iter().map(|(_, m)| m.to_string()).collect();
    let values: Vec<_> = runs.iter().map(|(v, _)| format!("{v:?}")).collect();
    (many.join(", "), values.join(", "))
}

/// `curve` in two at the middle of its domain.
fn halves(curve: &NurbsCurve3<f64>) -> [NurbsCurve3<f64>; 2] {
    let (from, to) = curve.domain();
    curve.split_at(f64::midpoint(from, to)).unwrap().into()
}

fn first(curve: &NurbsCurve3<f64>) -> Point3<f64> {
    curve.control()[0]
}

/// A helix of the thread as two edges, one after the other.
struct Cut {
    edges: [u32; 2],
    middle: (u32, Point3<f64>),
}

/// One use of an edge: the edge, and whether it is run along.
type Use = (u32, bool);

impl Records {
    fn of(text: &str) -> Self {
        let records = text.lines().filter_map(|l| {
            let (id, record) = l.strip_prefix('#')?.split_once(" = ")?;
            Some((id.parse().unwrap(), record.trim_end_matches(';').into()))
        });
        Self {
            of: records.collect(),
        }
    }

    fn add(&mut self, record: String) -> u32 {
        let id = self.of.last_key_value().unwrap().0 + 1;
        self.of.insert(id, record);
        id
    }

    /// The numbers of the records of one kind.
    fn all(&self, kind: &str) -> Vec<u32> {
        let some = self.of.iter().filter(|(_, r)| r.starts_with(kind));
        some.map(|(&id, _)| id).collect()
    }

    fn point(&self, id: u32) -> Point3<f64> {
        let [x, y, z] = numbers(lists(&self.of[&id])[0])[..] else {
            panic!("a point")
        };
        Point3::new(x, y, z)
    }

    fn vertex(&self, id: u32) -> Point3<f64> {
        self.point(refs(&self.of[&id])[0])
    }

    /// A net's rows, or a curve as the one row, each a curve on its last
    /// knots.
    fn rows(&self, id: u32) -> Vec<NurbsCurve3<f64>> {
        let lists = lists(&self.of[&id]);
        let nets = if lists.len() == 3 { 1 } else { lists.len() - 4 };
        let last = lists.len() - 1;
        let many = lists[if nets == 1 { 1 } else { last - 2 }];
        let knots = knots(many, lists[last]);
        let row = |list: &&str| {
            let points: Vec<_> = refs(list).into_iter().map(|p| self.point(p)).collect();
            let ones = vec![1.0; points.len()];
            NurbsCurve3::new(knots.clone(), points, ones).unwrap()
        };
        lists[..nets].iter().map(row).collect()
    }

    fn points(&mut self, of: &[Point3<f64>]) -> String {
        let ids: Vec<_> = (of.iter())
            .map(|p| {
                self.add(format!(
                    "CARTESIAN_POINT('', ({:?}, {:?}, {:?}))",
                    p.x, p.y, p.z
                ))
            })
            .collect();
        joined(&ids)
    }

    fn edge(&mut self, (from, to): (u32, u32), knots: &KnotVector, on: &[Point3<f64>]) -> u32 {
        let (points, (many, values)) = (self.points(on), stated(knots));
        let curve = self.add(format!(
            "B_SPLINE_CURVE_WITH_KNOTS('', {}, ({points}), .UNSPECIFIED., .F., .F., \
             ({many}), ({values}), .UNSPECIFIED.)",
            knots.degree()
        ));
        self.add(format!("EDGE_CURVE('', #{from}, #{to}, #{curve}, .T.)"))
    }

    /// An edge along the thread as two, each on a curve of its own.
    fn cut(&mut self, edge: u32) -> Cut {
        let [a, b, curve] = refs(&self.of[&edge])[..] else {
            panic!("an edge")
        };
        let [low, high] = halves(&self.rows(curve)[0]);
        let point = first(&high);
        let at = self.points(&[point]);
        let middle = self.add(format!("VERTEX_POINT('', {at})"));
        let edges = [((a, middle), low), ((middle, b), high)];
        Cut {
            edges: edges.map(|(ends, on)| self.edge(ends, on.knots_f64_interim(), on.control())),
            middle: (middle, point),
        }
    }

    /// The loop of a face, as its uses.
    fn uses(&self, looped: u32) -> Vec<Use> {
        let used = refs(&self.of[&looped]).into_iter().map(|u| &self.of[&u]);
        used.map(|u| (refs(u)[0], u.ends_with(".T.)"))).collect()
    }

    fn looped(&mut self, uses: &[Use]) -> String {
        let ids: Vec<_> = (uses.iter())
            .map(|&(edge, along)| {
                let sense = if along { "T" } else { "F" };
                self.add(format!("ORIENTED_EDGE('', *, *, #{edge}, .{sense}.)"))
            })
            .collect();
        format!("EDGE_LOOP('', ({}))", joined(&ids))
    }

    /// The two patches of a flank, faces over the first half of its thread
    /// and the second.
    fn patches(&mut self, surface: u32, uses: &[Use], cuts: &BTreeMap<u32, Cut>) -> [u32; 2] {
        let rows: Vec<_> = self.rows(surface).iter().map(halves).collect();
        let lists = lists(&self.of[&surface]);
        let across = knots(lists[lists.len() - 4], lists[lists.len() - 2]);
        let foot = first(&rows[0][0]).x;
        // The edge between the patches runs as the rows are counted.
        let ends = [&rows[0], &rows[rows.len() - 1]].map(|row| {
            let near = |c: &&Cut| (c.middle.1 - first(&row[1])).norm() < 1e-9;
            cuts.values().find(near).expect("a row's helix").middle.0
        });
        let on: Vec<_> = rows.iter().map(|row| first(&row[1])).collect();
        let between = self.edge((ends[0], ends[1]), &across, &on);
        [0, 1].map(|half| {
            let of_half: Vec<Use> = (0..uses.len())
                .map(|k| {
                    let (edge, along) = uses[k];
                    if let Some(cut) = cuts.get(&edge) {
                        return (cut.edges[half], along);
                    }
                    let at_foot = (self.vertex(refs(&self.of[&edge])[0]).x - foot).abs() < 1e-9;
                    if at_foot == (half == 0) {
                        return (edge, along);
                    }
                    // The rim of the other half: the edge between them, run
                    // on from the helix that comes before it.
                    let before = uses[(k + uses.len() - 1) % uses.len()].0;
                    (between, cuts[&before].middle.0 == ends[0])
                })
                .collect();
            let looped = self.looped(&of_half);
            let looped = self.add(looped);
            let bound = self.add(format!("FACE_OUTER_BOUND('', #{looped}, .T.)"));
            let net: Vec<_> = (rows.iter())
                .map(|row| format!("({})", self.points(row[half].control())))
                .collect();
            let along = rows[0][half].knots_f64_interim();
            let ((mu, u), (mv, v)) = (stated(&across), stated(along));
            let surface = self.add(format!(
                "B_SPLINE_SURFACE_WITH_KNOTS('', {}, {}, ({}), .UNSPECIFIED., .F., .F., .F., \
                 ({mu}), ({mv}), ({u}), ({v}), .UNSPECIFIED.)",
                across.degree(),
                along.degree(),
                net.join(", ")
            ));
            self.add(format!("ADVANCED_FACE('', (#{bound}), #{surface}, .T.)"))
        })
    }
}

/// `text`, a rod's file, with each flank stated as two patches, one after
/// the other along the thread, and each edge along the thread as two.
fn in_patches(text: &str) -> String {
    let mut file = Records::of(text);
    let radius = |p: Point3<f64>| p.y.hypot(p.z);
    // The axis is the world's `x`: a rim keeps to one, and a helix does not.
    let mut cuts = BTreeMap::new();
    for edge in file.all("EDGE_CURVE(") {
        let ends = refs(&file.of[&edge]);
        if (file.vertex(ends[0]).x - file.vertex(ends[1]).x).abs() > 1e-6 {
            cuts.insert(edge, file.cut(edge));
        }
    }
    assert_eq!(cuts.len(), 4, "the helices of a thread");
    let mut flanks = BTreeMap::new();
    for face in file.all("ADVANCED_FACE(") {
        let [bound, surface] = refs(&file.of[&face])[..] else {
            panic!("a face of one bound")
        };
        let looped = refs(&file.of[&bound])[0];
        let uses = file.uses(looped);
        let wall = file.of[&surface].starts_with("B_SPLINE_SURFACE");
        let rows = if wall { file.rows(surface) } else { Vec::new() };
        // A crest and a root keep their distance from the axis.
        if wall && (radius(first(&rows[0])) - radius(first(&rows[rows.len() - 1]))).abs() > 1e-6 {
            assert!(file.of[&face].ends_with(".T.)"), "a face with its surface");
            flanks.insert(face, file.patches(surface, &uses, &cuts));
            continue;
        }
        let uses: Vec<Use> = (uses.into_iter())
            .flat_map(|(edge, along)| match cuts.get(&edge) {
                Some(Cut { edges: [a, b], .. }) if along => vec![(*a, true), (*b, true)],
                Some(Cut { edges: [a, b], .. }) => vec![(*b, false), (*a, false)],
                None => vec![(edge, along)],
            })
            .collect();
        let uses = file.looped(&uses);
        file.of.insert(looped, uses);
    }
    assert_eq!(flanks.len(), 2, "the flanks of a thread");
    let shell = file.all("CLOSED_SHELL(")[0];
    let faces: Vec<_> = (refs(&file.of[&shell]).into_iter())
        .flat_map(|f| flanks.get(&f).map_or(vec![f], |two| two.to_vec()))
        .collect();
    let faces = format!("CLOSED_SHELL('', ({}))", joined(&faces));
    file.of.insert(shell, faces);
    // What nothing cites is left out.
    for gone in flanks.keys().chain(cuts.keys()) {
        file.of.remove(gone);
    }
    let (head, rest) = text.split_once("DATA;").unwrap();
    let (_, tail) = rest.split_once("ENDSEC;").unwrap();
    let records: Vec<_> = file
        .of
        .iter()
        .map(|(id, r)| format!("#{id} = {r};\n"))
        .collect();
    format!("{head}DATA;\n{}ENDSEC;{tail}", records.concat())
}

/// **A crest of two turns is a cylinder where every edge of it is one turn**:
/// a left-hand rod of two turns with each flank stated as two patches has
/// eight faces, its crest and its root cylinders, and the rod's volume.
/// *Red where* a wall is kept a spline for how far round it goes, or its
/// loop, and not an edge: a cylinder and a spline then meet nowhere that the
/// kernel builds.
#[test]
fn a_crest_whole_beside_flanks_in_patches_is_a_cylinder() {
    let tol = Tol::witness();
    let body = rod(-1e-3, 2.0);
    let (_, volume, pad) = read(&body);
    let text = step_export::step_string(&body, &step_export::StepOptions::default(), tol).unwrap();
    let StepImport::Solid { body: back, .. } =
        import_step(&in_patches(&text), &ImportOptions::default(), tol)
            .unwrap_or_else(|e| panic!("{}", e.render()))
    else {
        panic!("one solid")
    };
    let ([faces, ..], measured, back_pad) = read(&back);
    let round = (back.faces())
        .filter(|&(f, _)| back.face_surface(f).unwrap().kind() == geom::SurfaceKind::Cylinder)
        .count();
    assert_eq!((faces, round), (8, 2));
    assert!(
        (measured - volume).abs() <= pad + back_pad,
        "{measured} ± {back_pad} is {volume} ± {pad}"
    );
}
