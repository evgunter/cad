# REVIEW-9238: the lemma's identity S^(P(t)) = H(t) + R(t) rho(u(t)), for any A, at 50 digits, random draws.
from mpmath import mp, mpf, cos, sin, sqrt, atan2, rand, pi
mp.dps = 50
worst = 0
for trial in range(20000):
    r = lambda lo, hi: lo + (hi - lo) * rand()
    al = r(0.05, 1.5); beta = r(-0.999999, 0.999999) if trial % 3 else (1 - mpf(10) ** (-r(1, 12))) * (1 if trial % 2 else -1)
    u0 = r(-7, 7); t0 = r(-4, 4); sense = 1 if rand() < 0.5 else -1; A = r(-50, 50) * mpf(10) ** r(-3, 9)
    v = r(-5, 5); t = r(-8, 8); E = t - t0
    e = 2 * beta / (1 + beta ** 2); q = (1 - beta ** 2) / (1 + beta ** 2)
    u = u0 + sense * (E + 2 * atan2(beta * sin(E), 1 - beta * cos(E)))
    d0 = (cos(u0), sin(u0), 0); d1 = (-sense * sin(u0), sense * cos(u0), 0)   # sense * (z x d0)
    rho = (cos(u), sin(u), 0)
    S = [sin(al) * v * rho[0], sin(al) * v * rho[1], cos(al) * v]             # about the apex
    H = [A * (1 - e) * d0[j] + A * (cos(E) - 1) * d0[j] + A * q * sin(E) * d1[j] for j in range(3)]; H[2] += cos(al) * v
    R = sin(al) * v - A * (1 - e) + A * e * (cos(E) - 1)
    err = sqrt(sum((S[j] - H[j] - R * rho[j]) ** 2 for j in range(3))) / (1 + abs(A) + abs(v))
    worst = max(worst, err)
    assert abs((1 - e) - (1 - beta) ** 2 / (1 + beta ** 2)) < mpf(10) ** -45
print('worst relative identity error over 20000 draws: %.3e' % worst)
