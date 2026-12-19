#!/usr/bin/env python3
"""inset.py: `in' on a set of more than a longword in memory or the code,
`btst Dk,(0,An,Dc.w)': the size of the subtraction that forms the byte's
offset, and how constant and element are loaded (codegen-patterns 5.1, bead
domain-pascal-zcfw), in DOMAIN C 6.9's images and SR10.2's /lib."""
import collections
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from popad import dis  # noqa: E402

LIB = os.path.expanduser('~/src/domainos-archeology/sr10.2-install/install/ri.apollo.os.v.10.2/lib/')


def scan(nm,I):
    C=collections.Counter(); ex=collections.defaultdict(list)
    for i,(a,t) in enumerate(I):
        m=re.match(r'btst (%d\d),%a\d@\((?:0x)?0,(%d\d):([wl])\)$',t)
        if not m: continue
        w=[q for _,q in I[max(0,i-9):i]]
        k=next((j for j in range(len(w)-1,-1,-1) if re.match(r'sub[bwl] %d\d,'+m[2]+'$',w[j])),None)
        if k is None: C['no sub']+=1; ex['no sub'].append(hex(a)); continue
        # how E and K were loaded
        pre=w[:k]; E=m[1]; K=m[2]
        def last(r):
            o=[re.sub(r'%d\d','D',re.sub(r'#-?\d+','#k',re.sub(r'[^ ,]*%(a\d|fp|sp|pc)@?[^ ]*(?=,%d)|0x[0-9a-f]+(?=,%d)','mem',q))) for q in pre if re.search(re.escape(r)+'$',q)]
            return ' + '.join(o[-3:])
        key=(w[k].split()[0],'K: '+last(K),'E: '+last(E),' ; '.join(re.sub(r'0x[0-9a-f]+|%a\d|#-?\d+|%d\d|\d+','.',q) for q in w[k+1:]))
        C[key]+=1; ex[key].append(hex(a))
    print(nm,sum(C.values()))
    for k,v in C.most_common(12): print('  ',v,k,ex[k][:3])
if __name__ == '__main__':
    for p in ('m/cc.m68k', 'mpx/cc.a88k'):
        scan(p, dis(p))
    for lib in ('gprlib', 'streams', 'kslib', 'awslib', 'pmlib', 'dialoglib', 'swtlib'):
        scan(lib, dis(LIB + lib))
