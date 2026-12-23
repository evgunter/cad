import sys,glob; sys.argv=[sys.argv[0]]+sys.argv[1:]
from tab import rd
# cert.py DIR main-status del-status(-=missing): names
D,a,b=sys.argv[1:4]
for f in sorted(glob.glob(f'/home/user/swp-out/{D}/*.main')):
    x=rd(f); y=rd(f[:-5]+'.'+__import__('os').environ.get('T2','del'))
    if x[0]==a and ((b=='-' and y is None) or (y and y[0]==b) or (b=='notcert' and y and y[0]!='cert')): print(f.split('/')[-1][:-5])
