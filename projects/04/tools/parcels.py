from pixels import *


def box(x,y,u,v,c,b,h):
    rect(b,x,y,u,v);rect(c,x,y,u-2,v-2);rect(h,x,y,u-2,y);rect(h,x,y,x,v-2)


def weight(x,y):
    oval(S,x,y-5,5);oval(I,x,y-5,3)
    poly(V,x-6,y-3,x+6,y-3,x+10,y+8,x-10,y+8)
    poly(D,x-6,y-3,x+3,y-3,x+5,y+6,x-9,y+6)
    line(B,x-8,y+4,x-6,y-2,x+4,y-2,n=2);star(W,x,y+2,3)


def bell(x,y,on):
    a,b,c=(F,R,W) if on else (Y,C,W)
    oval(G,x,y+8,3);oval(b,x,y-8,3);oval(b,x,y,8);oval(a,x-1,y,7)
    rect(a,x-7,y,x+6,y+5);rect(b,x+4,y,x+7,y+5)
    line(c,x-5,y+1,x-5,y-3,x-2,y-5,n=2)
    box(x-10,y+5,x+10,y+8,a,b,c)


def item(i,t):
    if i in (16,26,27,30,31,32,33,36): offset(0,-t)
    if i==16:
        for x,y in [(1,2),(0,0)]:
            c=C if x else G
            line(c,7+x,24+y,20+x,11+y,n=4)
            line(c,8+x,23+y,11+x,26+y,n=3);line(c,12+x,19+y,15+x,22+y,n=3)
            oval(c,21+x,10+y,7)
        oval(Y,20,9,6);oval(None,21,10,3);line(W,6,23,15,14);star(W,18,5,2+t)
    elif i in (17,18):
        if i==17:
            rect(H,4,4,27,30)
            for x in range(5,26,5): box(x,4,x+4,29,'ad5740','69303a','df9056')
            for y in [9,24]: box(5,y,26,y+3,G,C,Y)
            oval(H,16,17,7);oval(G,16,17,6);oval(Y,15,16,5)
            oval(I,16,15,2);rect(I,15,16,17,20)
        for x in [1,26]: box(x,3,x+4,30,C,H,G)
        box(1,1,30,6,G,H,Y);star(W,16,4,3)
    elif i in (19,20):
        for x in range(4,30,6):
            y=25 if i==19 else 7
            box(x-1,3,x+2,y,S,V,B);poly(B,x-1,y,x+1,y+4,x+2,y)
        for y in ([2,16] if i==19 else [2]):
            box(1,y,30,y+4,D,I,S)
            for x in range(4,30,6): oval(G,x,y+2,1)
    elif i in (21,22):
        c=N if i==22 else G
        box(2,8,29,27,V,I,S);box(3,5,28,23,D,V,B);rect(T if i==22 else I,6,8,24,20)
        line(c,8,14,15,9,22,14,15,19,8,14,n=2);oval(c,15,14,1+t)
        rect(c,10,24,21,25)
    elif i==23:
        box(4,4,27,27,C,H,G)
        for x in range(7,25,5): box(x,7,x+4,24,'99503b','653042',C)
        for x,u in [(6,25),(25,6)]: line(H,x,6,u,25,n=4);line(G,x,6,u,25,n=2)
        for x in (6,25):
            for y in (6,25): oval(I,x,y,1)
    elif i in (24,44): weight(16,17)
    elif i==25:
        oval(H,16,18,10,10);oval(C,15,17,9);oval(A,12,15,4,6)
        box(10,5,22,10,A,H,W);rect(I,12,6,19,7)
        line(W,7,19,12,22,16,19,21,22,25,19,n=2);line(H,17,10,14,15,17,16,14,21)
    elif i==26:
        for x,y,r in [(18,17,7),(8,22,4)]:
            oval(V,x,y,r,r-2);poly(S,x-r+1,y+1,x-2,y-r+2,x+3,y-r+3,x+2,y+1)
            line(B,x-r+1,y,x-2,y-r+2,x+2,y-r+3)
    elif i==27:
        line(C,6,27,24,7,n=4);line(G,5,26,23,7)
        poly(S,6,4,16,4,24,8,28,16,28,24,19,13)
        line(W,6,4,15,4,24,8,28,16);oval(H,20,10,3);oval(G,20,10,2)
    elif i in (28,29):
        if i==28:
            rect(I,1,2,30,30)
            for y in range(2,29,7):
                for x in range(-12 if y%2 else 1,31,15):
                    box(max(1,x),y,min(30,x+13),y+5,'966260',H,'e0a678')
            line(K,18,2,11,12,18,15,10,23,15,30,n=3);line(K,15,16,21,15,25,11,n=2)
        else:
            for x,y in [(5,6),(13,16),(22,5),(21,25),(4,23)]: box(x,y,x+6,y+3,C,H,A)
    elif i==30:
        oval(B,16,19,10);oval('4868bc',16,19,8);oval('47b8ff',15,18,7)
        rect(B,12,7,20,13);rect(N,12,7,16,12);box(11,4,21,9,C,H,G)
        line(W,10,19,11,16,14,14,n=2);star(W,19,21,3+t)
    elif i==31:
        box(4,8,27,25,G,C,W);rect(Y,5,10,24,14)
        line(H,5,10,15,17,26,10,n=2);rect(R,14,8,17,24)
        oval(F,16,17,5);star(Y,16,17,4);star(W,25,8,3+t)
    elif i==32:
        box(5,6,24,19,C,H,G);rect(I,6,8,23,15);oval(G,13,10,4)
        box(4,11,26,25,'b2603c',H,A);box(18,15,28,21,H,I,C);oval(G,21,18,2)
    elif i==33:
        poly(C,5,15,5,5,13,11,19,11,26,5,26,16);oval(C,16,18,11,9)
        poly(G,6,15,6,7,14,13,18,13,25,7,25,16);oval(G,15,17,10,8)
        for x in (10,20): rect(H,x,15,x+1,17)
        line(H,12,20,14,21,16,19,18,21,20,20);oval(W,11,12,1)
    elif i==34:
        box(11,18,20,29,T,I,M);box(7,27,24,29,M,I,N);oval(R,16,10,10,7)
        box(6,9,26,23,F,R,A);rect(K,9,10,22,12);rect(W,10,14,21,20);line(C,10,14,16,18,21,14)
        rect(Y,25,4,26,14);rect(G,25,4,29,7)
    elif i in (35,36):
        bell(15+t,16,i==35)
        if i==35:
            for x in (3,28): line(Y,x,10-t,x,15-t,n=2)
    elif i==37:
        for x,y in [(10,16),(21,9)]:
            oval(B,x,y,4,6);oval(W,x-1,y-1,3,4);rect(B,x-2,y+9,x+3,y+11)
    elif i==38:
        oval(G,16,19,8);rect(W,9,14,23,21);rect(C,11,25,21,28)
        for x,y in [(10,8),(14,5),(18,7),(22,10)]: line(W,x,y,x,17,n=3)
        line(W,5,15,12,23,n=4)
    elif i==39:
        line(N,7,13,8,8,12,5,19,5,24,9,24,14,19,19,17,25,12,27,9,24,n=3)
        line(M,12,14,14,10,18,10,20,13,15,17,14,20,n=3)
    elif i==40:
        poly(W,3,16,10,9,21,9,29,16,21,23,10,23);oval(M,16,16,7);oval(K,16,16,4);oval(W,13,13,2)
    elif i==41:
        for x in (10,21): oval(F,x,12,7)
        poly(R,3,13,28,13,16,27);poly(F,4,13,24,13,15,24);rect(W,7,9,11,11)
    elif i==42:
        oval(C,16,16,12);oval(Y,15,15,11);oval(C,15,15,9);oval(G,16,16,8);star(W,16,16,6)
    elif i==43:
        rect(C,11,2,21,29);oval(G,16,16,11);oval(I,16,16,9);line(W,16,10,16,16,21,19,n=2)
    elif i==45:
        line(C,18,18,27,27,n=5);oval(B,13,13,10);oval(T,13,13,8);line(N,8,13,10,9,13,8,n=2)
    elif i==46:
        for x in (4,16): poly(Y,x,6,x+12,16,x,26)
    elif i==47:
        poly(R,5,3,12,18,20,18,27,3);oval(C,16,20,9);oval(Y,16,19,8);oval(G,16,19,6);star(W,16,19,5)
