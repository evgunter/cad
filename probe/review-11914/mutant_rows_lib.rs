#[cfg(test)] mod kernel_rows;
#[cfg(test)] mod doc_rows;
#[cfg(test)] mod fix {
    use editor_core::*; use geom_core::Tol;
    pub use editor_core::test_support::{axes_at, len};
    pub fn insert(doc: ProfileDoc, node: AuthoredNode) -> (ProfileDoc, RecipeNodeId) { let a = doc.apply(&DocEdit::InsertNode { node: Box::new(node), fresh: vec![] }, Tol::witness()).unwrap(); (a.doc, a.record.minted.unwrap()) }
    pub fn against(d: ProfileDoc, t: impl Into<Operand>, b: impl Into<Operand>, at: &geom_core::RigidMotion<f64>) -> (ProfileDoc, RecipeNodeId) { editor_core::test_support::against(d, t, b, at, Tol::witness()) }
    pub fn desc(loops: Vec<Vec<(f64, f64)>>) -> ProfileProgram<Formula> { ProfileProgram { loops: loops.into_iter().map(|p| LoopProgram::polygon(p).unwrap().into()).collect(), ids: vec![], on: None } }
    pub fn table(ev: &Evaluation<f64>, id: RecipeNodeId) -> &names::NameTable { ev.table_at(id).unwrap() }
}
