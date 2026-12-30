use topo::{AtRestBody, test_support::SaidOrigins};
pub fn import_options() -> step_import::ImportOptions {
    step_import::ImportOptions::default()
}
pub fn kinds(said: &SaidOrigins, before: &AtRestBody<f64>) -> String {
    let [whole, part, gone] = said.other_faces(before);
    format!("W{whole} P{part} G{gone}")
}
