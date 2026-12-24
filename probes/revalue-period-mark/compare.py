import sys
import glob

F31 = {
    "period_near_mark",
    "period_window_end",
    "period_window_open_end",
    "period_run_behind",
    "azimuth_near_cut_side",
}
M = {
    "geom_core::PeriodRow::NearMark": "period_near_mark",
    "geom_core::PeriodRow::RunBehind": "period_run_behind",
    "geom_core::PeriodRow::WindowEnd": "period_window_end",
    "geom_core::PeriodRow::WindowOpenEnd": "period_window_open_end",
}
F31 |= {"geom::AzimuthRow::NearCutSide"}


def rd(p):
    return [
        (
            M.get(w[0], w[0]),
            float(w[1]) if w[1] != "NaN" else 0.0,
            w[2],
            int(w[3]),
            w[4],
        )
        for w in (line.split() for line in open(p))
    ]


def ch(v):
    return [d for d in v if d[4] == "Choice"]


def ck(v):
    return [d for d in v if d[4] == "Check"]


def cmp(name, A, B):
    n = 0
    while n < min(len(A), len(B)) and A[n][0] == B[n][0]:
        n += 1
    fl = [
        (i + 1, A[i][0], A[i][1], B[i][1], "ask%d" % A[i][3])
        for i in range(n)
        if A[i][2] != B[i][2]
    ]
    print(
        f"  {name}: {len(A)}/{len(B)} in step {n}",
        "WHOLE"
        if n == len(A) == len(B)
        else "PARTS at %s/%s ask %s"
        % (
            A[n][0] if n < len(A) else "-",
            B[n][0] if n < len(B) else "-",
            A[n][3] if n < len(A) else "-",
        ),
        "flips",
        len(fl),
        fl[:4],
    )


for a in sorted(glob.glob(sys.argv[1] + "/*-p0-decisions.txt")):
    A, B = rd(a), rd(a.replace("-p0-", "-p1-"))
    print(a.split("/")[-2], a.split("/")[-1][:-17])
    for nm, f in [
        ("choices", ch),
        ("checks", ck),
        ("build (outside asks) choices", lambda v: [d for d in ch(v) if d[3] == 0]),
        (
            "build choices less F31",
            lambda v: [d for d in ch(v) if d[3] == 0 and d[0] not in F31],
        ),
        ("all choices less F31", lambda v: [d for d in ch(v) if d[0] not in F31]),
        ("build checks", lambda v: [d for d in ck(v) if d[3] == 0]),
        ("ask less F31", lambda v: [d for d in v if d[3] and d[0] not in F31]),
    ]:
        cmp(nm, f(A), f(B))
    for k in sorted({d[3] for d in A} - {0}):
        cmp(f"ask {k}", [d for d in A if d[3] == k], [d for d in B if d[3] == k])
