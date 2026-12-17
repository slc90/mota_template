"""暮钟塔 / Vesper Bell — original score and one-shot synth.
Run: python tools/score.py [dusk tide crown tea fx]  (no arguments = all)
Requires NumPy; a local install in .work/sound also works.
Each line: bass and four voices | melody in eighth notes (colon = length).
The bell signature is a leap of a fourth, then two steps upward.
"""
from pathlib import Path
import sys
import wave

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / '.work/sound'))
import numpy as np
from numpy import exp, sin, pi

OUT = ROOT / 'assets/audio'
SR = 22050
TAU = pi * 2

# A lantern on the stair. D minor; a flash of Dorian in the answer.
DUSK = '''
D2 A3 D4 F4 E5 | -:2 A4 D5 E5 F5:2 E5
Bb2 F3 A3 D4 F4 | C5:2 D5:4 - A4
F2 C4 F4 A4 C5 | G4 A4 C5:3 A4 G4 F4
C2 G3 C4 E4 D5 | E4:3 - G4 A4 C5:2
D2 A3 C4 F4 A4 | A4 D5 E5 F5:2 A5 G5 E5
G2 D4 F4 B4 D5 | D5:3 B4 A4:2 - G4
Bb2 F3 A3 D4 F4 | F4 A4 D5:2 C5:2 A4 G4
A2 E3 A3 C#4 E4 | E4:3 C#4 A4:2 -:2
Bb2 F3 A3 D4 C5 | D5:2 F5:2 A5:3 G5
C3 G3 C4 E4 G4 | E5:2 D5 C5 G4:3 A4
A2 E3 A3 C4 G4 | C5:2 E5:2 G5 E5 C5 A4
D2 A3 C4 F4 A4 | F5:3 E5 D5:2 A4 C5
G2 D4 F4 Bb4 D5 | Bb4:2 D5 F5 G5:2 F5 D5
C3 G3 C4 E4 G4 | E5:3 D5 C5 G4 A4 C5
F2 C4 F4 A4 E5 | A4:4 - C5 A4 F4
A2 E3 A3 C#4 G4 | E4:2 A4:2 C#5:2 -:2
D2 A3 D4 F4 E5 | A4 D5 E5 F5:3 E5 D5
Bb2 F3 A3 D4 F4 | C5:2 A4 D5:3 -:2
G2 D4 F4 Bb4 D5 | G4 A4 Bb4:2 D5:2 F4 G4
A2 E3 A3 C#4 E4 | A4:4 -:4
'''

# Slow 6/8. The second half answers the submerged music box with a reed.
TIDE = '''
A2 E3 B3 C4 E4 | -:3 E4 A4 B4
F2 C4 E4 A4 C5 | C5:3 B4:2 A4
C3 G3 C4 E4 B4 | G4:4 -:2
G2 D4 G4 A4 B4 | -:2 D4 G4:2 A4
A2 E3 G3 C4 E4 | B4:2 C5 E5:2 D5
F2 C4 E4 A4 C5 | C5:2 A4 E4:3
D2 A3 C4 F4 A4 | F4 A4 C5 D5:2 C5
E2 B3 D4 G#4 B4 | B4:3 -:3
F2 C4 E4 A4 C5 | E5:3 D5 C5 A4
G2 D4 G4 B4 D5 | B4:2 G4 D4:2 G4
E2 B3 D4 G4 B4 | B4 D5 E5 G5:2 E5
A2 E3 B3 C4 E4 | C5:4 - B4
D2 A3 C4 F4 A4 | A4:2 D5 F5:2 E5
G2 D4 G4 B4 D5 | D5:2 B4 G4:2 E4
C3 G3 B3 E4 G4 | E4:2 G4 B4:2 C5
E2 B3 D4 G#4 B4 | B4:2 G#4 E4:2 -
A2 E3 B3 C4 E4 | E4 A4 B4 C5:2 E5
F2 C4 E4 A4 C5 | A5:3 G5 E5 C5
D2 A3 C4 F4 A4 | D5:3 - C5 A4
E2 B3 D4 G#4 B4 | B4:3 G#4:2 E4
A2 E3 G3 C4 E4 | A4:5 -
G2 D4 G4 B4 D5 | -:3 D5 B4 G4
F2 C4 E4 A4 C5 | E4:3 A4:2 G4
E2 B3 E4 A4 B4 | E4:3 -:3
'''

# A 3+3+2 climb, broad chorale, return above a tonic pedal.
CROWN = '''
E2 B3 E4 G4 B4 | B4 E5 F#5 G5:2 F#5 E5 B4
C2 G3 C4 E4 B4 | C5:3 E5:2 B4 G4:2
A2 E3 A3 C4 E4 | A4 C5 E5 A5:2 G5 E5 C5
B2 F#3 B3 D#4 A4 | B4:3 F#4 B4:2 -:2
E2 B3 E4 G4 B4 | B4 E5 F#5 G5:2 B5 A5 G5
D2 A3 D4 F#4 A4 | F#5:3 D5 A4:2 F#4 A4
C2 G3 C4 E4 G4 | C5:2 E5 G5:2 F#5 E5 C5
B2 F#3 B3 D#4 A4 | D#5:4 - B4 C5 D#5
C2 G3 C4 E4 B4 | E5:4 B4:2 C5 D5
D2 A3 D4 F#4 A4 | A5:3 G5 F#5:3 D5
G2 D4 G4 B4 D5 | B4:2 D5:2 G5:2 A5 B5
E2 B3 E4 G4 B4 | G5:4 E5:3 D5
A2 E3 A3 C4 G4 | C5:3 E5 A5:2 G5 E5
C3 G3 C4 E4 G4 | G5:2 C5:2 E5:2 D5 C5
B2 F#3 B3 E4 A4 | B4 E5 F#5 A5:2 G5 F#5 E5
B2 F#3 B3 D#4 A4 | D#5:3 B4:2 -:3
E2 B3 E4 G4 B4 | B4 E5 F#5 G5:2 F#5 G5 B5
E2 C4 E4 G4 C5 | C6:3 B5 A5:2 G5 E5
E2 A3 C4 E4 A4 | A5:3 E5 G5 E5 D5 C5
B2 F#3 B3 D#4 F#4 | B4:2 D#5:2 F#5:2 - B4
C2 G3 C4 E4 G4 | E5 F#5 G5 B5:2 A5 G5 E5
D2 A3 D4 F#4 A4 | F#5:2 A5:2 D5:2 E5 F#5
E2 B3 E4 G4 B4 | G5:3 F#5 E5:2 B4 G4
B2 F#3 B3 D#4 A4 | F#4:2 B4:2 D#5:2 -:2
'''

# Swing, pizzicato and a cupboard of tiny spoons.
TEA = '''
F2 C4 F4 A4 D5 | C5 F5 G5 A5:2 F5 C5 A4
D2 A3 C4 F4 A4 | D5:2 - F5 E5:2 C5:2
G2 D4 F4 Bb4 D5 | Bb4 D5 F5:2 - D5 Bb4 G4
C3 G3 Bb3 E4 A4 | A4 G4 E4:2 - G4 A4 Bb4
F2 C4 F4 A4 D5 | C5 F5 G5 A5:2 C6 A5 F5
D2 A3 C4 F#4 A4 | F#5:2 D5:2 A4:2 - A4
G2 D4 F4 Bb4 D5 | Bb4 D5 G5:2 F5 D5 Bb4 G4
C3 G3 Bb3 E4 A4 | C5:3 -:2 C5 D5 E5
Bb2 F3 A3 D4 F4 | F5:2 D5:2 Bb4:2 - D5
C3 G3 Bb3 E4 A4 | E5 G5 A5:2 G5:2 E5 C5
A2 E3 G3 C4 E4 | A4:2 C5 E5 G5:2 E5 C5
D2 A3 C4 F#4 A4 | D5:3 F#5 A5:2 -:2
G2 D4 F4 Bb4 D5 | D5 G5 A5 Bb5:2 G5 D5 Bb4
C3 G3 Bb3 E4 A4 | C5 E5 G5 A5 G5:2 E5:2
F2 C4 F4 A4 D5 | F5:2 C5 A4 F4:2 -:2
C3 G3 Bb3 E4 A4 | -:2 G4 A4 Bb4:2 -:2
'''


def freq(n):
    semis = 'C D EF G A B'.index(n[0]) + n.count('#') - n.count('b')
    return 440 * 2 ** ((semis - 9) / 12 + int(n[-1]) - 4)


def times(d):
    return np.arange(round(d * SR)) / SR


def edges(t, attack, gate, release):
    return np.minimum(t / attack, 1) * np.maximum(0, 1 - np.maximum(0, t-gate)/release)**2


def voice(kind, f, gate):
    attack, release = {
        'reed': (.024, .16), 'glass': (.005, .65), 'pad': (.32, .56),
        'lute': (.004, .29), 'bass': (.012, .14), 'wood': (.002, .13),
        'bell': (.006, 1.05), 'pluck': (.004, .18),
    }[kind]
    t = times(gate + release)
    p = TAU * f * t
    if kind == 'reed':
        p += .0011*f*sin(TAU*4.9*t)*(1-exp(-6*t)) + .16*exp(-50*t)
        y = sin(p) + .16*sin(2*p) + .13*sin(3*p) + .042*sin(5*p)
        y *= .86 + .14*exp(-8*t) + .035*sin(TAU*4.9*t)
    elif kind == 'pad':
        y = .55*sin(.998*p) + .45*sin(1.002*p) + .19*sin(2.001*p) + .085*sin(3*p)
    elif kind == 'bass':
        y = (sin(p)+.42*sin(2*p)+.19*sin(3*p)+.08*sin(4*p))*exp(-.49*t)
    elif kind == 'glass':
        y = (sin(p + .32*sin(2.012*p)*exp(-9*t))+.24*sin(2*p)*exp(-5*t))*exp(-1.5*t)
    elif kind == 'bell':
        y = (sin(p)+.32*sin(2.006*p)*exp(-1.9*t)+.16*sin(2.76*p)*exp(-4*t)
             +.13*sin(4.08*p)*exp(-7*t))*exp(-1.25*t)
    elif kind == 'wood':
        y = (sin(p)+.36*sin(3.94*p)*exp(-36*t)+.16*sin(2*p))*exp(-5*t)
    else:
        y = (sin(p)+.32*sin(2*p)*exp(-6*t)+.17*sin(3*p)*exp(-8*t)
             +.09*sin(5*p)*exp(-16*t))*exp((-4.5 if kind=='pluck' else -2.7)*t)
    return y * edges(t, attack, gate, release) * min(1, (510/f)**.55)


def sweep(a, b, d, fall=3, grit=.0):
    t = times(d)
    k = 5 / d
    p = TAU*(b*t + (a-b)*(1-exp(-k*t))/k)
    return (sin(p)+grit*sin(3*p)) * exp(-fall*t/d)*edges(t,.002,.72*d,.28*d)


def hiss(rng, d, width, fall=4):
    t = times(d)
    x = rng.normal(size=len(t))
    y = np.convolve(x, np.ones(width)/np.sqrt(width), mode='same')
    return y * exp(-fall*t/d)*edges(t,.002,.7*d,.3*d)


def add(bus, second, y, gain):
    # All tails and anticipations wrap around the period, including the room send.
    i = round(second*SR) % len(bus)
    n = min(len(bus)-i, len(y))
    bus[i:i+n] += gain*y[:n]
    if n < len(y):
        bus[:len(y)-n] += gain*y[n:]


def room(x, rng, decay):
    # A dark hall impulse with a brief pre-delay; circular convolution at exact bar length.
    t = times(decay)
    ir = rng.normal(size=len(t))*exp(-6*t/decay)*np.minimum(t/.065,1)
    ir = np.convolve(ir, [.1,.2,.4,.2,.1])
    ir /= np.sqrt(ir@ir)
    n = len(x)
    f = np.fft.rfft(x)*np.fft.rfft(ir,n)
    return np.roll(np.fft.irfft(f,n),round(.027*SR))


def save(name, x, target=None, peak=.70):
    def rms(a):
        return np.sqrt(np.mean(a*a))
    x -= x.mean()
    if target is not None:
        x = .85*np.tanh(x*10**(target/20)/(.85*rms(x)))
    else:
        x *= peak/np.max(abs(x))
        x[:25] *= np.linspace(0,1,25)
        x[-100:] *= np.linspace(1,0,100)
    data = np.round(x*32767).astype('<i2')
    with wave.open(str(OUT/(name+'.wav')), 'wb') as wav:
        wav.setparams((1,2,SR,0,'NONE','not compressed'))
        wav.writeframes(data.tobytes())
    print(f'{name:8s} {len(x)/SR:6.2f}s  RMS {20*np.log10(rms(x)):5.1f} dBFS  peak {20*np.log10(np.max(abs(x))):5.1f} dBFS')


SONGS = {'dusk':(DUSK,84,8), 'tide':(TIDE,76,6), 'crown':(CROWN,112,8), 'tea':(TEA,118,8)}


def song(name):
    score, bpm, meter = SONGS[name]
    bars = score.strip().splitlines()
    tick = 30 / bpm
    rng = np.random.default_rng(490+bpm)
    n = round(len(bars)*meter*tick*SR)
    melody, strings, low = np.zeros((3,n))
    dusk, tide, crown, tea = [name == k for k in SONGS]
    swing = .18 if tea else .024 if dusk else 0
    for i, bar in enumerate(bars):
        harmony, tune = bar.split('|')
        chord = list(map(freq, harmony.split()))
        start = i*meter*tick
        bridge = 8 <= i < 16
        lift = 16 <= i < 22 and crown
        thin = i == len(bars)-1 or (i in (0,7,15) and not tea)

        def stamp(j):
            return start + tick*(j + swing*(j%2))

        def note(bus, kind, j, f, length, level):
            when = stamp(j)+rng.uniform(-.006,.009)
            gate = max(.055,(stamp(j+length)-stamp(j))*.94)
            add(bus,when,voice(kind,f,gate),level*rng.uniform(.93,1.06))

        j = 0
        for token in tune.split():
            pitch, _, count = token.partition(':')
            length = int(count or 1)
            if pitch != '-':
                f = freq(pitch)
                lead = ('wood' if tea else 'reed' if (crown or bridge) else 'glass')
                level = (1.04 if tea else .75 if lead=='reed' else .92)
                note(melody,lead,j,f,length,level*(1 if j%2==0 else .87))
                if lift or (crown and j==0) or (tea and length>=2):
                    note(melody,'lute' if tea else 'glass',j,f/2,length,.37)
                if (tea or bridge) and length >= 2:
                    note(melody,'glass',j,f,length,.27)
            j += length
        if j != meter:
            raise ValueError(f'{name} bar {i+1}: {j} eighths')

        if tea:
            for j, ix in enumerate((0,2,0,1)):
                f = chord[ix] if ix==0 else chord[ix]/2
                note(low,'pluck',2*j,f,1.7,.77 if ix==0 else .52)
            for j in ([2,5,7] if i%2==0 else [1,3,6]):
                for f in chord[1:4]:
                    note(strings,'pluck',j,f,.77,.20 if j!=5 else .15)
            if i%4==3:
                for j in range(4,8):
                    note(strings,'wood',j,chord[j-3],1,.36)
        else:
            for k, f in enumerate(chord[1:]):
                note(strings,'pad',0,f if f<510 else f/2,meter, (.205 if bridge else .162)*(1-.09*k))
            if crown and not bridge:
                for j in (0,3,6):
                    note(low,'bass',j,chord[0]*(2 if j==6 else 1),2 if j==6 else 2.74,.52)
            else:
                note(low,'bass',0,chord[0],meter if thin else meter*.72,.54)
                if not thin:
                    note(low,'bass',meter//2+1,chord[1]/2,meter//2-1,.35)
            patterns = (('1-32-4','12-432','1-2342','13-42-') if tide else
                        ('12312432','13243213','12323432','123-421-') if crown else
                        ('1-234-32','12-32-4-','1-324231','123-4-2-'))
            pattern = patterns[i%4]
            for j, index in enumerate(pattern):
                if index=='-' or (thin and j>meter-4) or (bridge and i%2 and j%2):
                    continue
                note(strings,'glass' if tide else 'lute',j,chord[int(index)],1.65,
                     (.29 if crown else .238)*(.80 if j%2 else 1))
            if i%4==0 or (tide and i%2==0):
                note(strings,'bell',0,chord[1]*2,3.2,.25 if not crown else .34)
            if tide and i%4==3:
                t = times(tick*6)
                wavelet = hiss(rng,tick*6,26,.35)*sin(pi*t/(tick*6))**2
                add(strings,start,wavelet,.046)

        if not thin and not tide:
            kicks = (0,3,6) if crown and not bridge else (0,4) if tea or i%2 else (0,)
            for j in kicks:
                add(low,stamp(j),sweep(153,55,.30),.44 if crown else .23)
            for j in (2,6):
                add(low,stamp(j),hiss(rng,.18,7),.092 if crown else .046)
                add(low,stamp(j),sweep(290,167,.107),.18 if crown else .084)
            for j in range(1,8,2):
                air = hiss(rng,.092,3)
                add(low,stamp(j),air-np.roll(air,3),.038 if tea else .026)
        if crown and i in (7,15,23):
            for j in (5,6,7):
                add(low,stamp(j),sweep(215,88,.24),.19+.09*(j-5))
                add(low,stamp(j),hiss(rng,.16,8),.08)

    echo = round(SR*tick*(2 if tea else 3))
    amount = .24 if tide else .08 if tea else .145
    melody += amount*np.roll(melody,echo) + amount**2*np.roll(melody,2*echo)
    wet = room(melody+strings,rng,2.9 if tide else 1.02 if tea else 1.9)
    mix = melody+strings+low+wet*(.255 if tide else .105 if tea else .177)
    save(name,mix,-18.6 if crown else -20.6 if tide else -19.6)


def effects():
    rng = np.random.default_rng(8973)

    def cue(name, peak, *layers):
        # One-shots have no circular processing. Leave room for the longest decay.
        x = np.zeros(max(round(at*SR)+len(y) for at,y,gain in layers))
        for at, y, gain in layers:
            add(x,at,y,gain)
        save(name,x,peak=peak)

    def notes(kind, pitches, spacing, gate, volume=1, at=0):
        return [(at+i*spacing,voice(kind,freq(n),gate),volume)
                for i,n in enumerate(pitches.split())]

    cue('step',.22,(0,hiss(rng,.08,15),.35),(.011,sweep(165,80,.088),1),
        (.035,hiss(rng,.072,6),.18))
    cue('pick',.47,*notes('wood','A5 D6',.057,.099),(.054,sweep(862,1190,.12),.15))
    cue('key',.52,(0,hiss(rng,.045,3),.14),*notes('glass','D5 A5 E6',.062,.139))
    cue('door',.56,(0,sweep(612,291,.09),.47),(.032,hiss(rng,.09,5),.25),
        (.08,sweep(117,59,.33),.91),(.093,hiss(rng,.32,38,2),.32),
        (.092,sweep(199,330,.22,1,.2),.19),(.285,sweep(166,73,.17),.62))
    cue('hit',.76,(0,hiss(rng,.115,3),.43),(.008,sweep(456,66,.162,3,.24),.82),
        (.016,sweep(156,48,.27),1),(.028,hiss(rng,.21,12),.37))
    cue('stairs',.49,*notes('lute','D4 F4 A4 C5 E5 A5',.053,.184),
        *notes('glass','A5',0,.152,.61,.267))
    cue('deny',.39,(0,sweep(241,188,.105,1,.22),1),
        (.108,sweep(189,140,.145,1.8,.21),.94))
    cue('shop',.49,*notes('wood','F5 A5 C6',.064,.14),
        *notes('pluck','F4 C5 A5',.02,.17,.45,.187))
    cue('bell',.60,*notes('bell','D4 A4',.009,1.39),
        (.087,voice('bell',294.9,1.26),.44),(.165,voice('glass',880,.72),.20))
    cue('talk',.32,(0,sweep(320,470,.083,1,.13),1),
        (.088,sweep(476,367,.106,1.5,.16),.88))
    cue('win',.67,*notes('lute','C5 F5 G5 A5',.118,.32),
        *notes('wood','C4 F4 G4 A4',.118,.21,.58),
        *notes('bell','C6 A5',.162,.26,.88,.58),
        *notes('glass','F4 A4 C5 F5',.039,.72,.79,.908),
        (.905,sweep(158,71,.311),.64))
    cue('undo',.45,(0,voice('wood',587,.115)[::-1],.72),
        (.041,sweep(931,366,.224,1.8),.45),*notes('pluck','A4 D4',.062,.18,.86,.18))


if __name__ == '__main__':
    OUT.mkdir(parents=True,exist_ok=True)
    for item in sys.argv[1:] or [*SONGS,'fx']:
        if item == 'fx':
            effects()
        else:
            song(item)
