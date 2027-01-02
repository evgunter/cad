//! Review of PR 12470: three models written through `pncad`, with faces that
//! rest on each other and faces that do not. Run at several
//! `CAD_TOLERANCE_EPS`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use pncad::document::pose::{PoseRole, RoleRead};
use pncad::document::*;
use pncad::geom_core::Tol;
use pncad::prelude::{AuthoredNode, CapEnd, Dimension};
use pncad::select::{EntityKind, NamePat, SegPat, SegTag, Selector, GeomPred, SurfaceKindSet, select_where};

fn len(x: f64) -> Formula {
    if x == 0.0 { Formula::zero(Dimension::Length) } else { Formula::literal(x, Dimension::Length).unwrap() }
}
fn ang(x: f64) -> Formula {
    if x == 0.0 { Formula::zero(Dimension::Angle) } else { Formula::literal(x, Dimension::Angle).unwrap() }
}
struct M {
    doc: ProfileDoc,
    tol: Tol,
}
impl M {
    fn new(name: &str) -> Self {
        let tol = Tol::witness();
        Self { doc: ProfileDoc::empty_derived(name, tol), tol }
    }
    fn put(&mut self, node: AuthoredNode) -> RecipeNodeId {
        let a = apply(&self.doc, &DocEdit::InsertNode { node: Box::new(node), fresh: Vec::new() }, self.tol).unwrap_or_else(|e| panic!("{e}"));
        self.doc = a.doc;
        a.record.minted.unwrap()
    }
    fn profile(&mut self, loops: Vec<LoopProgram<Formula>>) -> RecipeNodeId {
        self.put(Node::Profile(ProfileProgram { loops: loops.into_iter().map(Into::into).collect(), ids: Vec::new(), on: None }))
    }
    fn prism(&mut self, loops: Vec<LoopProgram<Formula>>, t: f64) -> RecipeNodeId {
        let p = self.profile(loops);
        self.put(Node::Extrude { profile: p.into(), distance: len(t), slide: straight() })
    }
    fn stand(&mut self, body: RecipeNodeId, spin: [f64; 3], slide: [f64; 3]) -> RecipeNodeId {
        let mut values: Vec<(Coord<Operand>, Formula)> = TargetAxis::ALL.into_iter().zip(spin).map(|(a, s)| (Coord::Spin(Some(a)), ang(s))).collect();
        values.extend(TargetAxis::ALL.into_iter().zip(slide).map(|(a, s)| (Coord::slide(a), len(s))));
        self.put(Node::place(BodyRead::plain(Operand::output(body, 0)), Operand::Var(VarId::WORLD), Placed { mates: Vec::new(), values }.bundle()))
    }
    fn run(&self) -> Evaluation<f64> {
        evaluate(&self.doc, None, &CancelToken::new(), &EvalOptions::default(), self.tol).unwrap()
    }
    fn flats(&self, of: RecipeNodeId, sel: NamePat) -> Vec<pncad::prelude::StableName> {
        let flat = [GeomPred::SurfaceKind(SurfaceKindSet::just(pncad::prelude::SurfaceKind::Plane))];
        select_where(&self.run(), of, &Selector::of(sel), &flat, &self.doc.var_env::<f64>(), self.tol).unwrap()
    }
    fn cap(&self, of: RecipeNodeId, site: RecipeNodeId, end: CapEnd) -> SitedRef {
        let own = NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Cap).side(end));
        SitedRef::new(site, self.flats(of, own).remove(0))
    }
    /// What `gap(a, b)` says.
    fn gap(&self, a: &SitedRef, b: &SitedRef) -> Result<f64, String> {
        let read = |r: &SitedRef| -> Operand { r.clone().into() };
        let mut m = Self { doc: self.doc.clone(), tol: self.tol };
        let node = m.put(Node::measure(&MeasurePrimitive::Gap { outer: read(a), inner: read(b) }));
        let ev = m.run();
        ev.reading(&m.doc, m.doc.output(node, 0).unwrap()).map_err(|_| ev.node_error(node).map_or("no reading".into(), |e| format!("{}", e.kind)))
    }
    fn say(&self, what: &str, a: &SitedRef, b: &SitedRef) {
        println!("  {what}: {}", match self.gap(a, b) { Ok(x) => format!("{x:.15}"), Err(e) => format!("REFUSED: {e}") });
    }
}
fn poly(p: &[(f64, f64)]) -> LoopProgram<Formula> {
    LoopProgram::polygon(p.iter().copied()).unwrap()
}
fn rect(x0: f64, x1: f64, y0: f64, y1: f64) -> LoopProgram<Formula> {
    poly(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
}
fn disc(x: f64, y: f64, r: f64) -> LoopProgram<Formula> {
    LoopProgram::Circle { centre: [len(x), len(y)], radius: len(r) }
}

fn main() {
    let eps = Tol::witness().eps();
    println!("eps {eps:e}");
    println!("1. a turned bearing cover on a bored housing, and a 6 mm pad under it");
    for spread in [0.0, 0.5, 5.0, 50.0] {
        let theta = spread * eps / 0.12;
        let mut m = M::new("cover");
        let house = m.prism(vec![rect(-0.075, 0.075, -0.075, 0.075), disc(0., 0., 0.025)], 0.03);
        let ring = m.profile(vec![rect(0.025, 0.06, 0., 0.008)]);
        let cover = m.put(Node::Revolve {
            profile: ring.into(),
            axis: Pose2Def::moved(SketchAxis::Y, [len(0.), len(0.)], ang(0.)).into(),
            angle: Formula::turn_over(1).unwrap(),
        });
        let pad = m.prism(vec![rect(0.04, 0.046, -0.003, 0.003)], 0.01);
        let h = m.stand(house, [0.; 3], [0.; 3]);
        let c = m.stand(cover, [core::f64::consts::FRAC_PI_2, theta, 0.], [0., 0., 0.03]);
        let p = m.stand(pad, [0.; 3], [0., 0., 0.02]);
        let top = m.cap(house, h, CapEnd::End);
        let pad_top = m.cap(pad, p, CapEnd::End);
        let under = m.flats(cover, NamePat::of_kind(EntityKind::Face)).into_iter().map(|n| SitedRef::new(c, n))
            .min_by(|a, b| { let d = |r: &SitedRef| m.gap(&pad_top, r).or_else(|_| m.gap(r, &pad_top)).map_or(1., f64::abs); d(a).total_cmp(&d(b)) }).unwrap();
        println!(" the cover leans by {spread} eps over its 120 mm");
        m.say("gap(housing, cover)", &top, &under);
        m.say("gap(cover, housing)", &under, &top);
        m.say("gap(cover, pad)    ", &under, &pad_top);
        m.say("gap(pad, cover)    ", &pad_top, &under);
    }
    println!("2. a foot drawn 0.8 m off, and its mirror image, over a floor that leans");
    for lean in [0.0, 10.0 * eps, 1e4 * eps] {
        let mut m = M::new("feet");
        let floor = m.prism(vec![rect(-1., 1., -0.1, 0.1)], 0.02);
        let foot = m.prism(vec![poly(&[(0.78, -0.01), (0.82, -0.01), (0.78, 0.03)])], 0.05);
        let datum = m.put(Node::datum(Operand::Var(m.doc.operand_space(&Operand::from(foot)).unwrap()), Placed { mates: Vec::new(), values: TargetAxis::ALL.into_iter().map(|a| (Coord::Spin(Some(a)), ang(0.))).chain(TargetAxis::ALL.into_iter().map(|a| (Coord::slide(a), len(0.)))).collect() }.bundle()));
        let twin = m.put(Node::Mirror {
            body: BodyRead::plain(Operand::output(foot, 0)),
            plane: RoleRead::through(Operand::output(datum, 0), PoseRole::Yz),
        });
        let f = m.stand(floor, [0., lean, 0.], [0.; 3]);
        let (a, b) = (m.stand(foot, [0.; 3], [0., 0., 0.02]), m.stand(twin, [0.; 3], [0., 0., 0.02]));
        let top = m.cap(floor, f, CapEnd::End);
        let under = |at| m.cap(foot, at, CapEnd::Start);
        println!(" the floor leans by {lean:e}: a point 0.79333 along stands {:e} off", 0.793_333_333 * lean);
        m.say("gap(floor, foot)", &top, &under(a));
        m.say("gap(floor, twin)", &top, &under(b));
        m.say("gap(foot, floor)", &under(a), &top);
    }
    println!("3. a taper shim: 1e-6 rad over 40 mm, and a shim ground flat to an eighth of eps");
    for lean in [1e-6, eps / 8. / 0.04] {
        let mut m = M::new("shim");
        let bed = m.prism(vec![rect(-0.2, 0.2, -0.2, 0.2)], 0.02);
        let shim = m.prism(vec![rect(0., 0.04, 0., 0.02)], 0.001);
        let (b, s) = (m.stand(bed, [0.; 3], [0.; 3]), m.stand(shim, [0., lean, 0.], [0., 0., 0.02]));
        m.say("gap(bed, shim)", &m.cap(bed, b, CapEnd::End), &m.cap(shim, s, CapEnd::Start));
    }
}
