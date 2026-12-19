#!/usr/bin/env python3
"""construn.py: one small constant compared with two objects in memory, only
a branch between: from a register or repeated (codegen-patterns 7.1, "One
constant compared several times"; bead domain-pascal-y6fe).

Reads the SR10.2 /lib images.  `next': the second comparison follows the
branch; `target': it is where the branch goes; `single': a constant in a
register for one comparison."""
import collections
import os
import re
import struct
import subprocess
import sys
import tempfile
L = os.path.expanduser('~/src/domainos-archeology/sr10.2-install/install/ri.apollo.os.v.10.2/lib/')
def image(lib):
    b=open(L+lib,'rb').read(); ns=struct.unpack('>H',b[2:4])[0]; opt=struct.unpack('>H',b[16:18])[0]; S=[]
    for i in range(ns):
        h=b[20+opt+40*i:60+opt+40*i]; pa,v,sz,ptr=struct.unpack('>4I',h[8:24])
        if ptr: S.append((v,sz,ptr))
    return b,S
def dis(im,a,e):
    b,S=im
    for v,sz,ptr in S:
        if v<=a<v+sz:
            e=min(e,v+sz); t=tempfile.NamedTemporaryFile(); t.write(b[ptr+a-v:ptr+e-v]); t.flush()
            o=subprocess.run(['m68k-elf-objdump','-D','-b','binary','-m','m68k:68020','--adjust-vma=%#x'%a,t.name],capture_output=True,text=True).stdout
            return [(int(l.split(':')[0],16),' '.join(l.split('\t')[2:]).strip()) for l in o.splitlines()[7:] if l.count('\t')>=2]
    return []
def go(nm,I):
    ix={a:i for i,(a,_) in enumerate(I)}; C=collections.Counter(); ex=collections.defaultdict(list)
    def kc(t):
        m=re.match(r'cmpiw #(-?\d+),(.*@.*|0x[0-9a-f]+)$',t); return m and int(m[1])!=0 and -128<=int(m[1])<128 and (m[1],m[2])
    for i,(a,t) in enumerate(I[:-2]):
        br=re.match(r'b(\w\w)[swl] 0x([0-9a-f]+)$',I[i+1][1])
        if not br or br[1] in('ra','sr'): continue
        p=[('next',i+2)]
        if int(br[2],16) in ix: p.append(('target',ix[int(br[2],16)]))
        k=kc(t)
        if k:
            for w,j in p:
                q=j<len(I) and kc(I[j][1])
                if q and q[0]==k[0] and q[1]!=k[1]: C['repeat',w]+=1; ex['repeat',w].append('%x'%a)
        m=re.match(r'moveq #(-?\d+),(%d\d)$',I[i-1][1]); c=re.match(r'cmpw (.*@.*|0x[0-9a-f]+),(%d\d)$',t)
        mw=re.match(r'movew #(-1),(%d\d)$',I[i-1][1])
        m=m or mw
        if m and c and c[2]==m[2]:
            hit=0
            for w,j in p:
                q=j<len(I) and re.match(r'cmpw (.*@.*|0x[0-9a-f]+),'+m[2]+'$',I[j][1])
                if q: C['shared',w]+=1; ex['shared',w].append('%x'%a); hit=1
            if not hit: C['single','']+=1; ex['single',''].append('%x'%a)
    print(nm,dict(C)); [print('   ',k,v[:16]) for k,v in ex.items()]
for lib in ('gprlib','streams','kslib','swtlib','pmlib','dialoglib'):
    if not os.path.exists(L+lib): continue
    im=image(lib); I=[]
    for v,sz,ptr in im[1][:1]: I=dis(im,v,v+sz)
    go(lib,I)
