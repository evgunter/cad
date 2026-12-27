#[cfg(test)]
mod shim {
    use super::*;
    pub(crate) fn all(n: &NurbsSurface<Interval>, splits: usize) -> Vec<PatchCell> {
        let Ok(c) = crate::patch_bound::quotient_span_cells(n) else { return vec![] };
        c.iter().flat_map(|&(at, ..)| crate::patch_bound::span_cell_quotients_of(n, splits, at).unwrap()).collect()
    }
}
