"""Generate Night Courier sprites, portrait and title scene with python -B paint.py."""
import sys
sys.dont_write_bytecode=True
from pixels import *


def terrain(i,t):
    if i in (0,2,4):
        base,seam,shine,grain=[('694654','4c3548','825760','744d57'),('365466','2b4056','496777','3e5968'),('75424a','553049','925354','80464e')][i//2]
        rect(base,0,0,31,31)
        h=8 if not i else 16
        for y in range(0,32,h):
            x=(y*2+7)%32
            rect(seam,0,y,31,y);rect(shine,0,y+1,31,y+1)
            rect(seam,x,y,x,y+h-1);rect(shine,x+1,y+1,x+1,y+h-1)
            rect(grain,x//2,y+3,x//2+6,y+3);rect(grain,x//2+8,y+5,x//2+10,y+5)
            if i: oval(shine,x+3,y+3,0)
        if i==2: line(grain,7,9,15,16,23,9,31,16,23,24,15,16,7,24,0,16,7,9)
    elif i in (1,3,5):
        a,b,c,d=[('204255','296470','418980','75c4a7'),('282944','414567','565d7f','8886a1'),('44283d','693643','964940','cf7452')][i//2]
        rect(K,0,0,31,31)
        for y in (0,8,16,24):
            for x in range(-y%16-16,32,16):
                rect(a,x,y,x+14,y+6);rect(b,x,y,x+13,y+4);rect(c,x,y,x+12,y)
                rect(c,x+1,y+1,x+1,y+2)
        if i==5:
            line(a,-1,24,23,0,n=6);line(c,-1,24,23,0,n=3)
        rect(a,0,0,31,9);rect(c,0,0,30,6);rect(d,0,0,30,1);rect(b,0,5,30,6)
        for x in (3,27): oval(a,x,4,1);oval(d,x,3,0)
        rect(a,0,27,31,30);rect(c,0,27,31,27)
    else:
        down=i==7
        rect(I,3,3,28,28)
        for z in range(5):
            x,y=8-z,5+z*5
            rect([V,D,S,B,W][z if down else 4-z],x,y,31-x,y+2)
            rect([D,S,B,W,W][z if down else 4-z],x,y,31-x,y)
        y=16+t*(1 if down else -1); s=-1 if down else 1
        for c,n in [(K,6),(F if down else N,3)]:
            line(c,16,y+5*s,16,y-6*s,n=n);line(c,10,y,16,y-6*s,22,y,n=n)


def people(i,t):
    lumi,cat,side=i==13,i==12,i==9
    cloth,hi,shade=(L,P,V) if lumi else (M,N,T) if i==14 else (G,W,C)
    for x in [10,18]:
        rect(I,x,24,x+4,29);rect(H,x-1,27,x+3,28)
    offset(0,t)
    if cat:
        line(C,21,26,28,22,28,16,n=4);rect(W,26,15,29,18)
    elif not lumi:
        poly(R,9,16,3,15-t,1,11-t,1,18-t,6,21-t,10,20)
        line(F,1,13-t,4,17-t,9,18)
    rect(shade,7,18,23,25);rect(cloth,9,18,21,24);rect(hi,10,19,14,24)
    line(I,9,18,20,25,n=2);oval(G,15,21,1)
    if side:
        rect(I,5,15,14,25);rect(H,6,16,13,24);rect(C,6,16,13,19);rect(G,9,19,10,21)
    for x in ([16] if side else [7,22]):
        oval(cloth,x,21,2,3);oval(hi,x-1,20,1);oval(I,x,24,2,1)
    oval(I,16,17,9,2);rect(M if lumi else R,9,16,22,18);rect(N if lumi else F,10,16,21,17)
    if cat:
        poly(C,6,12,6,2,14,7,18,7,25,2,25,12);oval(C,15,11,10,6)
        oval(G,14,10,8,5);oval(W,15,14,6,3)
        rect(H,8,6,9,8);rect(H,22,6,23,8)
        for x in (11,20):
            oval(I,x,11,3);oval(T,x,11,2);rect(N,x-1,10,x,10)
        rect(I,14,11,17,11);oval(H,15,14,1,0);oval(Y,15,18,2)
        return
    oval(L if lumi else I,15,11,10,6)
    x=19 if side else 15
    oval(A,x,12,7,4);oval('ffdbac',x,13,7,3)
    for u in ([22] if side else [11,19]):
        rect(I,u,11,u+1,14);rect(W,u,11,u,11);rect(G if lumi else H,u,14,u+1,14)
        rect(A,u-1,15,u+1,15)
    if lumi:
        for x in [6,23]:
            oval(P,x,11,2,5);rect(L,x-2,15,x+1,17);rect(Q,x-1,9,x+1,12)
        poly(Q,6,8,21,6,22,10,18,9,16,12,14,9,8,11)
        poly(V,7,7,13,1,20,1,23,7,29,9,26,10,4,8,2,6)
        line(L,9,5,22,6,n=2);line(M,8,6,22,7)
        star(G,7,8,4);star(W,7,8,2);line(N,22,10,25,12,n=2)
    else:
        oval(shade,15,7,10,4);oval(cloth,15,6,10,4);oval(hi,14,5,8,3)
        rect(I,7,8,26 if side else 23,10);rect(shade,8,8,26 if side else 22,8)
        oval(H,x,7,3);rect(W,x-2,6,x+2,8);line(C,x-2,6,x,8,x+2,6)


def guard(i,t):
    heavy=i==10
    if i!=15:
        for x in [8,19]:
            rect(V,x,21,x+5,29);rect(S,x,26,x+4,28);rect(B,x,26,x+3,26)
        offset(0,t)
        rect(V,7,15,24,25);rect(D,8,16,23,23);line(S,9,18,15,21,22,18,n=2)
        rect(I,9,23,22,24);rect(G,14,23,17,24)
        for x in [6,25]:
            oval(I,x,21,3,4);oval(S,x,21,2,2)
            oval(D,x,17,4 if heavy else 3,3);oval(B,x-1,16,3,2);rect(G if heavy else S,x-3,18,x+3,18)
        if heavy:
            poly(R,12,7,10,2,16,2,24,6,20,6,17,9);rect(F,11,2,16,3)
        else:
            rect(C,26,11,27,27);poly(B,24,10,27,3,29,10,27,12)
    else: offset(0,11)
    x=15; y=12 if heavy else 11
    oval(D,x,y,9,7);oval(S,x-1,y-1,8,6);oval(B,x-3,y-3,5,3)
    rect(I,7,y-1,23,y+3);line(V,7,y,15,y+2,23,y,n=2)
    if i!=15:
        for u in (10,18): rect(Y if heavy else N,u,y,u+2,y+1)
    rect(V,10,y+4,20,y+6)
    for u in [11,14,17,20]: rect(S,u,y+4,u,y+6)
    rect(G if heavy else B,14,y-7,16,y+2);rect(W,14,y-6,14,y-2)
    if heavy:
        poly(I,2,17,9,15,15,17,15,25,9,29,2,25)
        poly(G,3,18,9,16,14,18,14,24,9,28,3,24)
        poly(V,4,19,9,17,13,19,13,23,9,26,4,23);star(Y,9,22,3)


def sprite(i,t):
    from parcels import item
    pic=start(32,32)
    if i<8: terrain(i,t)
    elif i in (10,11,15): guard(i,t)
    elif i<16: people(i,t)
    else: item(i,t)
    if i>=6: edge()
    return pic


def atlas():
    parts=[(i*32,t*32,sprite(i,t)) for t in range(2) for i in range(48)]
    start(1536,64)
    for x,y,p in parts: paste(p,x,y)
    save('atlas.png')


if __name__=='__main__':
    atlas()
    from director import portrait
    from dusk import cover
    portrait()
    cover()
