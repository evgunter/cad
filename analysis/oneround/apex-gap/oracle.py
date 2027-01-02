import collections


def predict(eps, row):
    if row[0] != "cone":
        return None
    params, gap = row[1], float(row[2])
    D, M, K = float(row[4]), float(row[5]), float(row[6])
    L = float(params.split("lever=")[1])
    g = abs(gap)
    if abs(g - eps) <= 0.01 * eps or abs(g - K * eps) <= 0.01 * K * eps:
        return "edge-gap"
    if g > K * eps:
        return "conic"
    if g > eps:
        return "Escalated:pn_apex_on_plane"
    dl = D * L

    def edge(x, t):
        return abs(x - t) <= 0.01 * t

    if edge(abs(dl) + g, eps) or edge(abs(dl) - g, K * eps):
        return None
    # decide_across(dl, swing g): Zero if |dl|+g<=eps; definite if |dl|-g > K eps (approx); else in band
    if abs(dl) + g <= eps:
        lane = "tangent"
    elif abs(dl) - g > K * eps:
        lane = "pair" if dl > 0 else "point"
    else:
        return "band:section"
    if lane == "pair":
        return None
    b = g / abs(D) if lane == "point" else g / M
    if edge(b, eps) or edge(b, K * eps):
        return None
    if b <= eps:
        return {"point": "ApexPoint", "tangent": "ApexTangentLine"}[lane]
    if b <= K * eps:
        return "Escalated:pn_apex_%s_reach" % lane
    return "conic"


def agrees(pred, v):
    if pred is None or pred == "edge-gap":
        return pred
    if pred == "conic":
        return v in ("TiltedEllipse", "OpenConic", "AxisNormalCircle")
    if pred == "band:section":
        return v.startswith("Escalated:pn_apex_section")
    return v == pred


for e in ["1e-9", "1e-12"]:
    eps = float(e)
    b = [line.rstrip("\n").split("\t") for line in open(f"base-{e}.tsv")]
    h = [line.rstrip("\n").split("\t") for line in open(f"head-{e}.tsv")]
    tally = collections.Counter()
    allt = collections.Counter()
    for x, y in zip(b, h, strict=True):
        p = predict(eps, x)
        if p is None:
            continue
        allt[("base", agrees(p, x[3]))] += 1
        allt[("head", agrees(p, y[3]))] += 1
        if x[3] != y[3]:
            tally[(agrees(p, x[3]), agrees(p, y[3]))] += 1
            if not agrees(p, y[3]) and tally[(agrees(p, x[3]), agrees(p, y[3]))] <= 3:
                print(
                    "  HEAD DISAGREES",
                    e,
                    x[1],
                    "gap",
                    x[2],
                    "D",
                    x[4],
                    "pred",
                    p,
                    "base",
                    x[3],
                    "head",
                    y[3],
                )
    print(e, "moved (base agrees, head agrees):", dict(tally))
    print(e, "all judged bodies:", dict(allt))
