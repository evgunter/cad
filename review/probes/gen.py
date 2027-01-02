"""gen.py SEED COUNT MODE > cases"""
import sys, random
sys.path.insert(0, __file__.rsplit('/', 1)[0])
from cases import *
seed, count, mode = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
R = random.Random(seed)
for i in range(count):
    far = mode == 'far'
    c = draw(R, far=far)
    w = 0.0 if not mode.startswith('wide') else float(mode[4:])
    print(line(i, c, R, width=w, plain=(mode == 'plain')))
