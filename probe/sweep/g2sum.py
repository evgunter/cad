import glob,os; from tab import rd
bad=[];n=0
for d in('g2','g0'):
    for f in glob.glob(f'/home/user/swp-out/{d}/*.all3'):
        n+=1; r=rd(f)
        if r[0]!='cert' or 'c1 r0' not in r[1]: bad.append((os.path.basename(f),r[0],r[1],r[2][:200]))
print(n,bad)
