import sys
def L(*fs):
    d={}
    for f in fs:
        for l in open(f):
            a=l.rstrip("\n").split("\t"); d[a[1]]=a
    return d
for t,h,m in (("1e-9",("g9.head.tsv","g9b.head.tsv"),"g9.main.tsv"),("1e-6",("g6.head.tsv",),"g6.main.tsv"),("1.37e-12",("g12.head.tsv",),"g12.main.tsv"),("1e-9 var",("v9.head.tsv",),"v9.main.tsv"),("1e-6 var",("v6.head.tsv",),"v6.main.tsv")):
    try: H,M=L(*h),L(m)
    except Exception as e: print(t,e); continue
    c=[k for k in M if k in H]; ok=lambda D,k:D[k][0]=="OK"
    print(t,"both read",len(c),"head ok",sum(ok(H,k) for k in c),"main ok",sum(ok(M,k) for k in c),"lost",[(k,H[k][3][:260]) for k in c if ok(M,k) and not ok(H,k)],"census differs",[k for k in c if ok(M,k) and ok(H,k) and H[k][2]!=M[k][2]])
