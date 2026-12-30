//! **A polygon drawn in by a wall**, and the volume of the walls that a
//! shell leaves of a prism over it: the closed form of an upright shell.
//! Nothing of the kernel's is in it.

/// The signed area of `outline`, positive where it runs counterclockwise.
#[must_use]
pub fn area(outline: &[(f64, f64)]) -> f64 {
    let ends = outline.iter().zip(outline.iter().cycle().skip(1));
    ends.map(|(&(x0, y0), &(x1, y1))| x0 * y1 - x1 * y0)
        .sum::<f64>()
        / 2.0
}

/// `outline` with every side moved in by `t` and run on to where it meets the
/// next one's. The outline runs counterclockwise, and no two neighbours are
/// parallel.
#[must_use]
pub fn drawn_in(outline: &[(f64, f64)], t: f64) -> Vec<(f64, f64)> {
    let n = outline.len();
    let line = |i: usize| -> (f64, f64, f64, f64) {
        let (px, py) = outline[i];
        let (qx, qy) = outline[(i + 1) % n];
        let (dx, dy) = (qx - px, qy - py);
        let l = (dx.powi(2) + dy.powi(2)).sqrt();
        let (nx, ny) = (-dy / l, dx / l);
        (px + t * nx, py + t * ny, dx, dy)
    };
    (0..n)
        .map(|i| {
            let (x0, y0, dx0, dy0) = line((i + n - 1) % n);
            let (x1, y1, dx1, dy1) = line(i);
            let det = dx0 * (-dy1) - (-dx1) * dy0;
            let a = ((x1 - x0) * (-dy1) - (-dx1) * (y1 - y0)) / det;
            (x0 + a * dx0, y0 + a * dy0)
        })
        .collect()
}

/// What a shell by `t` leaves of a prism over `outline`, `h` high.
#[must_use]
pub fn prism_walls(outline: &[(f64, f64)], h: f64, t: f64) -> f64 {
    area(outline) * h - area(&drawn_in(outline, t)) * (h - 2.0 * t)
}

/// A bar 60 by 40 by 30 mm with a slot 20 mm deep across its top, in metres:
/// its outline, extruded [`SLOTTED_BAR_LENGTH`]. The slot is `mouth` mm wide
/// at the top and `floor` mm at its floor.
#[must_use]
pub fn slotted_bar(mouth: f64, floor: f64) -> [(f64, f64); 8] {
    [
        (0.0, 0.0),
        (60.0, 0.0),
        (60.0, 30.0),
        (30.0 + mouth / 2.0, 30.0),
        (30.0 + floor / 2.0, 10.0),
        (30.0 - floor / 2.0, 10.0),
        (30.0 - mouth / 2.0, 30.0),
        (0.0, 30.0),
    ]
    .map(|(x, z)| (x * 1e-3, z * 1e-3))
}

/// How long [`slotted_bar`] is, in metres.
pub const SLOTTED_BAR_LENGTH: f64 = 40e-3;
