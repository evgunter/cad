# How far f64 moves the length of two lines' common perpendicular. The lines
# truly meet, `x` apart across the lean where they are stored, so the true
# length is 0 and what is printed is the error, in metres.
import numpy as np


def error(x, lean, n=3000):
    rng = np.random.default_rng(1)
    worst = []
    for _ in range(n):
        q, _ = np.linalg.qr(rng.normal(size=(3, 3)))
        da = q[2] / np.linalg.norm(q[2])
        db = np.cos(lean) * q[2] + np.sin(lean) * q[0]
        db /= np.linalg.norm(db)
        oa = rng.uniform(-0.1, 0.1, 3)
        ob = oa + x * q[0]
        across = np.cross(da, db)
        worst.append(abs((ob - oa) @ across) / np.linalg.norm(across))
    return np.median(worst), max(worst)


for x in (0.01, 0.1, 1):
    for lean in (1e-5, 1e-6, 1e-7, 1e-8, 1e-9, 1e-10, 1e-11, 3e-12):
        median, most = error(x, lean)
        print(f"x {x:<5} lean {lean:7g}  median {median:.0e}  max {most:.0e}")
