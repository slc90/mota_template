"""Night Shift Courier. Regenerate with Python + NumPy; no samples or MIDI needed."""
from pathlib import Path
import wave
import numpy as np

SR = 22050
OUT = Path(__file__).resolve().parents[1] / 'assets' / 'audio'
OUT.mkdir(parents=True, exist_ok=True)
sin, exp, tau = np.sin, np.exp, np.pi * 2

# One line per bar: bass, shell voicing, then swung eighth position:pitch:length
# (colons omitted; a single extra digit = duration, otherwise an eighth).
POST = '''
Eb2 G3 Bb3 D4 F4    | 1G4 2Bb4 3D52 5C5 6Bb4
C2 Eb3 G3 Bb3 D4    | 0G43 4Eb4 5G4 7D5
F2 Ab3 C4 Eb4 G4    | 0C52 3Ab4 4G42 6F4
Bb1 Ab3 C4 D4 G4    | 1D4 2F4 3G43 7F4
G2 F3 Bb3 D4 F4     | 0Bb42 2D5 3F52 6D5
C2 E3 Bb3 Db4 G4    | 0Db5 1C5 2Bb42 5G4 6E4
F2 Ab3 C4 Eb4 G4    | 0F42 2Ab4 3C53 7Eb5
Bb1 Ab3 C4 D4 G4    | 0D52 3C5 4Bb42
Ab1 G3 Bb3 C4 Eb4   | 0C54 5G4 7Bb4
Ab1 Gb3 B3 Eb4 F4   | 0B43 4Eb5 5B4 6Ab4
G2 F3 Bb3 D4 F4     | 1Bb4 2D5 3F53 7D5
C2 E3 G3 Bb3 D4     | 0E53 4D5 5Bb42
F2 Ab3 C4 Eb4 G4    | 1C5 2Eb52 5C5 6G4
F2 A3 C4 Eb4 G4     | 0A43 4C5 6Eb5
Bb1 Ab3 C4 D4 G4    | 0D52 3G4 4Bb43
Bb1 Ab3 D4 Gb4      | 3Gb4 5Ab4 6Bb4
Eb2 G3 Bb3 C4 F4    | 1G4 2Bb4 3C52 5Bb4 6G4
G2 F3 B3 D4 Ab4     | 0Ab42 3B4 4D52 6F5
C2 Eb3 G3 Bb3 D4    | 0Eb53 4D5 5C52
Bb1 Ab3 C4 D4 G4    | 0Bb42 3F4 4G42
'''
SNEAK = '''
D2 F3 A3 C4 E4     | 0A4 3F4 4E4 6D4
D2 F3 B3 D4 E4     | 1A4 2B4 3A42 7F4
E2 G3 Bb3 D4 F4    | 0G42 3Bb4 5D5 6C5
A1 G3 Bb3 Db4 E4   | 0Db52 4E4 6G4
D2 F3 A3 C4 E4     | 0A4 3F4 4E4 6D4
G2 F3 A3 B3 D4     | 1B4 2D5 3A42 6G4
Bb1 A3 C4 D4 F4    | 0F42 3D4 5A4 6F4
A1 G3 Bb3 Db4 E4   | 0E43 6Db4 7E4
G2 F3 Bb3 D4 A4    | 0G42 2Bb4 5A4 6G4
C2 E3 Bb3 D4 G4    | 1E4 2G4 3Bb43
F2 E3 A3 C4 G4     | 0C52 3A4 4G4 7E4
F2 Eb3 A3 C4 F4    | 0F43 5A4 6C5
Bb1 A3 C4 D4 F4    | 0D5 3F5 4D5 6C5
Eb2 G3 Bb3 Db4 F4  | 0Bb42 2G4 3F42
E2 G3 Bb3 D4 F4    | 1E4 2G4 4Bb4 6D5
A1 G3 Bb3 Db4 E4   | 0Db53 5A4 7Bb4
D2 F3 A3 C4 E4     | 0A4 3F4 4E4 6D4
D2 F3 B3 D4 E4     | 1A4 2B4 3D52 6A4
G2 F3 Bb3 D4 A4    | 0Bb42 3G4 4D4 6F4
G2 F3 A3 B3 D4     | 1G4 3A4 4B42
Bb1 A3 C4 D4 F4    | 0D53 4F5 6D5
A1 G3 Bb3 Db4 E4   | 0E52 3Db5 4A4 6G4
D2 F3 A3 B3 E4     | 0F42 3E4 4D42
A1 G3 Bb3 Db4 E4   | 5E4 6F4 7G4
'''
ROOF = '''
Bb1 A3 C4 D4 F4     | 0F43 3A4 4C53
D2 F3 A3 C4 E4      | 0D55 6A4 7G4
Eb2 G3 Bb3 D4 F4    | 0F42 3G4 4Bb43
Eb2 Gb3 Bb3 C4 Eb4  | 0C53 4Gb42
Bb1 A3 C4 D4 F4     | 1F4 2A4 3C52 5D5 6F52
G2 F3 B3 D4 Ab4     | 0D53 4B43
C2 Eb3 G3 Bb3 D4    | 0C54 5G4 6Bb42
F2 Eb3 G3 A3 D4     | 0A44 6C5
G2 F3 A3 Bb3 D4     | 0D53 3F5 4A53
C2 E3 G3 Bb3 D4     | 0G54 5E5 6D5
F2 Eb3 G3 A3 D4     | 0C52 3A4 4F43
Bb1 Ab3 C4 D4 G4    | 1Ab4 2C5 3D54
Eb2 G3 Bb3 D4 F4    | 0G54 5F5 6D5
Eb2 Gb3 Bb3 C4 Eb4  | 0Eb53 4C53
Bb1 F3 A3 C4 D4     | 0D53 4C5 5Bb42
F2 Eb3 G3 A3 D4     | 0A43 4G42
'''


def midi(s):
    return 12*(1+int(s[-1])) + 'C D EF G A B'.index(s[0]) - ('b' in s)


def grid(d):
    return np.arange(round(SR*d))/SR


def voice(k, n, d, rng):
    t = grid(d + dict(keys=.36, glass=.44, air=.24).get(k, .075))
    hz = 440 * 2**((n-69)/12)
    x = tau*hz*t
    if k == 'bass':
        x += .45*(1-exp(-120*t))
        y = exp(-2.1*t)*(sin(x)+.56*sin(2*x)+.28*sin(3*x)+.19*sin(4*x)*exp(-12*t))
    elif k == 'keys':
        y = exp(-2*t)*sin(x + .48*sin(2.005*x)*exp(-6*t)) + .27*exp(-4*t)*sin(1.003*x)
    elif k == 'glass':
        y = exp(-4*t)*sin(x)+.22*exp(-11*t)*sin(2.008*x)+.09*exp(-24*t)*sin(4.07*x)
    elif k in ('air', 'reed'):
        x += .48*exp(-48*t)+.28*sin(tau*5.3*t)*(1-exp(-4*t))
        y = sin(x)+.18*sin(2*x)+(.055 if k=='air' else .23)*sin(3*x)+.054*sin(5*x)
        y *= .73+.32*exp(-8*t)
    else:
        noise = rng.standard_normal(len(t))
        if k=='kick':
            y = exp(-17*t)*sin(tau*53*t+10*(1-exp(-62*t)))+.07*noise*exp(-140*t)
        elif k=='rim':
            y = (.6*sin(1330*t)+sin(4170*t))*exp(-53*t)+.54*noise*exp(-25*t)
        else:
            y = np.diff(noise, prepend=0)*exp(-t*4/d)
    a = dict(air=.034, reed=.018, keys=.008, bass=.005).get(k,.0016)
    return y*np.minimum(1,t/a)*np.clip((t[-1]-t)/(t[-1]-d),0,1)**2


def save(name, y, target, loop=False):
    if loop:
        # Periodic master filter keeps delay tails and filter history across the splice.
        f = np.fft.rfftfreq(len(y),1/SR)
        y = np.fft.irfft(np.fft.rfft(y)*(1-exp(-(f/45)**4))/(1+(f/6200)**4), n=len(y))
    else:
        y *= np.clip(np.minimum(grid(len(y)/SR),grid(len(y)/SR)[::-1])/.004,0,1)
    y = .84*np.tanh(y*target/(.84*np.sqrt(np.mean(y*y))))
    with wave.open(str(OUT/(name+'.wav')), 'wb') as w:
        w.setparams((1,2,SR,0,'NONE','not compressed'))
        w.writeframes(np.rint(y*32767).astype('<i2').tobytes())


def song(name, chart, tempo, swing):
    rows = [line.split('|') for line in chart.strip().splitlines()]
    beat = 60/tempo
    size = round(SR*beat*4*len(rows))
    mix = np.zeros(size)
    send = np.zeros(size)
    rng = np.random.default_rng(tempo)
    roof, patrol = name=='roof', name=='sneak'
    for i,(chord, tune) in enumerate(rows):
        root,*keys = map(midi,chord.split())
        nxt = midi(rows[(i+1)%len(rows)][0].split()[0])
        def play(kind, n, pos, dur, vol):
            start = beat*(4*i+pos*.5+swing*(pos%2))+rng.uniform(-.007,.007)
            sig = voice(kind,n,dur*beat*.5,rng)*vol*rng.uniform(.92,1.05)
            at = (round(SR*start)+np.arange(len(sig)))%size
            mix[at] += sig
            if kind in ('glass','keys','reed','air'):
                send[at] += sig
        play('bass',root,0,3.5 if roof else 2.4,.47)
        play('bass',root+(6 if root==40 else 7) if i%2==0 else root+12,4,1.8,.31)
        if not roof or i%2:
            play('bass',nxt+(1 if nxt<=root else -1),7,.73,.24)
        comp = [(0,4),(5,2)] if roof else ([(1,1),(4,1),(7,.6)] if patrol else [(0,2),(3,1),(6,1)])
        if i%2: comp = [(0,2.5),(5,1.8)]
        for pos,d in comp:
            for j,n in enumerate(keys):
                play('keys',n,pos+.021*j,d,.128 if pos==0 else .105)
        for token in tune.split():
            p = int(token[0]); pitch = token[1:4] if 'b' in token else token[1:3]
            d = int(token[1+len(pitch):] or 1)
            lead = 'air' if roof else 'reed'
            if patrol != (8<=i<16): lead='glass' if not roof else 'air'
            play(lead,midi(pitch),p,d*(.74 if patrol else .91),.43 if lead=='glass' else .32)
            if roof and d>=3: play('glass',midi(pitch)+12,p,.8,.102)
        if i%4==3:
            for p,n in zip((5,6,7), keys[-3:]): play('glass',n+12,p,.8,.145)
        play('kick',0,0,.6,.46)
        if not roof: play('kick',0,5 if i%2 else 4,.6,.32)
        for p in ([6] if roof else [2,6]): play('rim',0,p,.5,.135 if roof else .185)
        for p in range(8):
            if roof and p%2==0: continue
            play('hat',0,p,.55 if p%2 else .32,.042 if p%2 else .025)
    for sec,g in ((.034,.07),(.081,.058),(.75*beat,.135),(1.5*beat,.07),(2.25*beat,.039)):
        mix += np.roll(send,round(SR*sec))*g*(1.36 if roof else 1)
    save(name,mix,.152,True)


def cues():
    rng = np.random.default_rng(2404)
    def start(d): return np.zeros(round(d*SR))
    def tap(pos, length, hz, end, level=1, grit=0, tail=3.5):
        t = grid(length)
        x = tau*t*(hz + .5*(end-hz)*t/length)
        tone = sin(x)+.26*sin(2*x)+.13*sin(3*x)
        wind = np.convolve(rng.standard_normal(len(x)),np.ones(6)/2.45,'same')
        env = np.minimum(1,t/.003)*exp(-tail*t/length)*(1-(t/length)**5)
        at = round(pos*SR)
        y[at:at+len(x)] += level*env*(tone+grit*wind)

    y = start(.091)
    tap(0,.089,242,103,1,.55)
    tap(.023,.046,408,280,.26,.34)
    save('step',y,.087)
    y = start(.208)
    tap(0,.094,588,588)
    tap(.062,.143,784,784,.86)
    save('ok',y,.149)
    y = start(.231)
    tap(0,.108,323,276)
    tap(.084,.145,210,174)
    save('error',y,.16)
    y = start(.163)
    tap(0,.11,285,750,1,.14,1.7)
    tap(.078,.083,840,901,.45)
    save('grab',y,.147)
    y = start(.284)
    tap(0,.205,640,139,.52,.64,1.8)
    tap(.188,.092,170,92,.85,.33)
    save('toss',y,.145)
    y = start(.349)
    tap(0,.13,167,78,1,1)
    for i in range(9):
        tap(.022*i,.136,rng.uniform(350,1650),262,.44-i*.036,.84)
    save('break',y,.17)
    y = start(.47)
    tap(0,.18,276,145,.69,.6)
    tap(.046,.34,148,349,.63,.26,1.6)
    tap(.277,.186,550,550,.45,.05)
    tap(.28,.14,202,124,1,.45)
    save('gate',y,.153)
    y = start(.313)
    tap(0,.105,988,988)
    tap(.061,.251,1479,1479,.83)
    tap(.061,.13,2966,2966,.19)
    save('coin',y,.126)
    y = start(.449)
    for t in (0,.21):
        tap(t,.163,466,719,.8,0,1)
        tap(t+.1,.133,698,686,.7)
    save('alarm',y,.154)
    y = start(.204)
    tap(0,.083,448,100,.6,.9)
    tap(.008,.193,179,53,1,.15,2)
    save('hit',y,.183)
    y = start(1.45)
    for i,n in enumerate((67,70,72,74,77,79)):
        f = 440*2**((n-69)/12)
        tap(i*.111,.55 if i<5 else .88,f,f,.8)
    for f in (155.56,233.08,392,523.25): tap(.543,.89,f,f,.38)
    save('win',y,.168)
    y = start(.189)
    tap(0,.085,957,859,.76,.29)
    tap(.093,.094,683,578,.59,.22)
    save('time',y,.113)


if __name__ == '__main__':
    song('post',POST,96,.113)
    song('sneak',SNEAK,108,.145)
    song('roof',ROOF,80,.063)
    cues()
