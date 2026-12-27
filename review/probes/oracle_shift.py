#!/usr/bin/env python3
"""References for an edge off its spheroid by part of the band: the area of
the radial image (on the sphere) of a circle whose centre is moved along its
axis by `shift`, or whose radius is grown by `grow`, from the true section
(tilt, d).  The image is the cap of cos(beta) = h / hypot(h, rho)."""
import importlib.util, sys
from mpmath import mpf, sqrt, hypot
spec = importlib.util.spec_from_file_location("oracle", "oracle.py"); o = importlib.util.module_from_spec(spec); spec.loader.exec_module(o)
print("pub const SHIFTED: &[(f64, f64, f64, f64, f64, f64, f64)] = &[ // polar, tilt, d, shift, grow, true area, ideal section's area")
for k in (1.0, 1.5, 10.0, 0.1):
    for tilt in (0.0, 0.7):
        for d in (0.3, 0.99, 0.9999):
            for shift, grow in ((3e-10, 0.0), (-3e-10, 0.0), (0.0, 3e-10/(1-d*d)), (0.0, -3e-10/(1-d*d))):
                h = mpf(d) + mpf(shift)
                rho = sqrt(1 - mpf(d)**2)*(1 + mpf(grow))
                dd = h/hypot(h, rho)
                print(f"    ({k!r}, {tilt!r}, {d!r}, {shift!r}, {grow!r}, {float(o.cap(k, tilt, dd))!r}, {float(o.cap(k, tilt, d))!r}),")
print("];")
