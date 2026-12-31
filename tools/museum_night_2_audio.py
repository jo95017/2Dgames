"""Synthesise every sound in Museum Night II. Needs numpy and ffmpeg.

    python3 tools/museum_night_2_audio.py                # everything
    python3 tools/museum_night_2_audio.py music_play     # only the sounds named

All sounds and tunes are original: a music box and a toy piano, half asleep, and a bass
clarinet that is not. The game plays `bone` and `click` higher for each one of a hall, from
C up the scale, so the tune of the halls is in C as well.
"""

from functools import cache

import numpy as np

from synth import (RATE, Song, decay, drive, fade_out, in_turn, into, noise, pitch, reverb, save,
                   seconds, sweep)


# --- instruments -------------------------------------------------------------

@cache
def box(note, length=.5):
    """A music box: a small steel tooth, plucked, and the tick of the pin that lets it go."""
    ring = min(length + 1.1, 2.6)
    t = seconds(ring)
    f = pitch(note)
    wave = (np.sin(2 * np.pi * f * t) * np.exp(-t * 2.4)
            + .28 * np.sin(2 * np.pi * f * 2.002 * t) * np.exp(-t * 4.5)
            + .10 * np.sin(2 * np.pi * f * 6.27 * t) * np.exp(-t * 20))
    pin = noise(ring, 2500, 7000) * np.exp(-t * 260)
    return fade_out(np.minimum(t / .002, 1) * wave + .05 * pin, .3)


@cache
def toy(note, length=.3):
    """A toy piano: a steel rod that is never quite in tune with itself, and a wooden knock."""
    ring = min(length + .5, 1.3)
    t = seconds(ring)
    f = pitch(note)
    wave = sum(gain * np.sin(2 * np.pi * f * k * t) * np.exp(-t * rate)
               for k, gain, rate in ((1, 1, 4.2), (1.006, .35, 5), (2.76, .3, 9), (5.4, .13, 18)))
    knock = noise(ring, 350, 1500) * np.exp(-t * 80)
    return fade_out(np.minimum(t / .002, 1) * wave + .22 * knock, .2)


@cache
def clarinet(note, length, growl=0.0):
    """A bass clarinet up to no good: odd harmonics, a scoop up to the note, and breath."""
    length += .05
    t = seconds(length)
    wobble = 1 + .005 * np.clip((t - .25) / .3, 0, 1) * np.sin(2 * np.pi * 4.9 * t)
    phase = 2 * np.pi * np.cumsum(pitch(note) * wobble * (1 - .03 * np.exp(-t * 26))) / RATE
    # The reed speaks loudest between the third harmonic and the ninth.
    wave = sum(gain * np.sin(k * phase) for k, gain in
               ((1, .62), (2, .05), (3, .62), (4, .06), (5, .42), (7, .3), (9, .16), (11, .08), (13, .04)))
    wave = wave * (1 + growl * np.sin(2 * np.pi * 29 * t)) + .025 * noise(length, 900, 3500)
    shape = np.minimum(t / .03, 1) * (.72 + .28 * np.exp(-t * 6)) * np.minimum((length - t) / .06, 1)
    return wave * shape


@cache
def pluck(note, length=.4):
    """A rubber band on a shoe box, for the bass."""
    length = min(length, .8) + .15
    t = seconds(length)
    phase = 2 * np.pi * np.cumsum(pitch(note) * (1 + .02 * np.exp(-t * 40))) / RATE
    wave = sum(np.sin(k * phase) * np.exp(-t * (3.2 + 1.4 * k)) / k ** .8 for k in range(1, 8))
    return fade_out(np.minimum(t / .005, 1) * wave, .1)


@cache
def shuffle(length=.14):
    """A slipper on a carpet."""
    return noise(length, 700, 3200) * np.hanning(int(length * RATE)) ** 1.4


@cache
def tick(high=1.0):
    t = seconds(.05)
    return fade_out((np.sin(2 * np.pi * 1500 * high * t) + .4 * noise(.05, 1800, 5000)) * np.exp(-t * 130), .01)


# --- effects -----------------------------------------------------------------

def layer(*waves):
    mix = np.zeros(max(wave.size for wave in waves))
    for wave in waves:
        mix[:wave.size] += wave
    return mix


def later(wave, wait):
    return np.concatenate([np.zeros(int(wait * RATE)), wave])


def honk(start, top, end, length):
    """One word of goose: a reed that cracks upward, through a long nose."""
    t = np.linspace(0, 1, int(length * RATE))
    freq = np.interp(t, (0, .16, .3, 1), (start, top, top * .93, end))
    phase = 2 * np.pi * np.cumsum(freq * (1 + .012 * np.sin(2 * np.pi * 38 * length * t))) / RATE
    wave = np.zeros(t.size)
    for k in range(1, 16):
        f = freq * k
        nose = (.1 + np.exp(-(np.log2(f / 1050) / .42) ** 2) + .55 * np.exp(-(np.log2(f / 2700) / .35) ** 2))
        wave += nose * np.sin(k * phase) * (f < 9000)
    wave = drive(wave / np.abs(wave).max(), 1.8)
    return wave * np.minimum(t / .05, 1) * np.minimum((1 - t) / .22, 1)


def pan_lid(f, length, rate):
    """Something of iron that has been hit."""
    t = seconds(length)
    return sum(g * np.sin(2 * np.pi * f * k * t) * np.exp(-t * rate * (1 + .3 * i))
               for i, (k, g) in enumerate(((1, 1), (1.51, .7), (2.36, .6), (3.17, .4), (4.6, .3))))


def boing(start, end, length, wobble=9):
    t = seconds(length)
    freq = start * (end / start) ** (t / length) * (1 + .16 * np.exp(-t * 4) * np.sin(2 * np.pi * wobble * t))
    phase = 2 * np.pi * np.cumsum(freq) / RATE
    return fade_out((np.sin(phase) + .35 * np.sin(2 * phase) + .15 * np.sin(3 * phase))
                    * np.minimum(t / .005, 1) * np.exp(-t * 4.5 / length), .05)


def yawn(length, top):
    """Up, and all the way down again."""
    t = np.linspace(0, 1, int(length * RATE))
    freq = top * (.62 + .38 * np.sin(np.pi * t ** .7)) * (1 + .01 * np.sin(2 * np.pi * 5 * length * t))
    phase = 2 * np.pi * np.cumsum(freq) / RATE
    wave = sum(g * np.sin(k * phase) for k, g in ((1, 1), (2, .5), (3, .22), (4, .08)))
    return (wave + .1 * noise(length, 500, 2500)) * np.sin(np.pi * t) ** .8


def ringing(length, f=1900):
    """The bell of an alarm clock, with a hammer that goes both ways."""
    return in_turn([pan_lid(f * (1 if k % 2 else 1.06), .16, 24) for k in range(int(length / .045))], .045)


def rolled(count, gap):
    """A roll on a toy drum, getting louder."""
    t = seconds(.12)
    hit = noise(.12, 260, 3800) * np.exp(-t * 42) + .5 * np.sin(2 * np.pi * 210 * t) * np.exp(-t * 34)
    return in_turn([hit * (.3 + .7 * k / count) for k in range(count)], gap)


def effects():
    # A switch, and then all the lamps of the doll's house, one after another.
    save("lights_on", reverb(layer(.7 * tick(.6), later(in_turn([.4 * box(n) for n in (72, 76, 79, 84)], .07), .05)),
                             .6, .14), .5)
    save("jump", fade_out(layer(.8 * sweep(.17, 300, 660, .8) * decay(.17, 11, .01), .25 * shuffle(.1))), .36)
    # Two slippers, flap flap.
    flap = noise(.09, 220, 1500) * decay(.09, 42)
    save("land", layer(flap, later(.7 * flap, .055)), .5)
    save("bone", reverb(layer(.8 * toy(72, .2), later(.6 * box(84, .4), .06), later(.4 * box(88, .5), .12)),
                        .5, .12), .5)
    t = seconds(.6)
    spin = pan_lid(720, .6, 3.5) * (.5 + .5 * np.sin(2 * np.pi * np.cumsum(9 + 26 * t) / RATE))
    save("bump_armour", reverb(layer(pan_lid(410, .5, 9), later(.5 * pan_lid(560, .4, 12), .1),
                                     later(.32 * spin, .22), .5 * sweep(.16, 200, 90) * decay(.16, 18)), .5, .12), .62)
    save("bump_goose", reverb(layer(.8 * honk(380, 620, 430, .26), later(.55 * boing(250, 620, .6), .16),
                                    later(.3 * shuffle(.5), .2)), .4, .1), .62)
    splat = noise(.2, 120, 900) * decay(.2, 24)
    save("bump_fall", reverb(layer(splat, .6 * sweep(.2, 190, 85) * decay(.2, 15), later(.6 * boing(190, 330, .7, 7), .12)),
                             .4, .1), .6)
    # The bell, a hand that stops it, and good night.
    save("bump_clock", reverb(layer(.55 * ringing(.6), later(.6 * flap, .66), later(.5 * yawn(.95, 420), .8)), .5, .12), .58)
    save("wake", reverb(layer(.5 * boing(260, 440, .35), later(in_turn([.5 * toy(n, .1) for n in (67, 72)], .1), .16)),
                        .4, .1), .42)
    # "Honk. HONK HONK." It has a lanyard, and it means it.
    save("honk", reverb(layer(.75 * honk(330, 480, 350, .24), later(honk(380, 590, 400, .22), .34),
                              later(honk(390, 620, 360, .42), .6)), .35, .08), .72)
    save("goose_leaves", reverb(layer(.5 * honk(330, 400, 270, .2), later(in_turn([flap] * 5, .11), .22)), .4, .1), .36)
    save("lift", reverb(box(84, .3)[:int(.9 * RATE)], .4, .1), .3)
    cuckoo = in_turn([.7 * sum(g * np.sin(2 * np.pi * pitch(n) * k * seconds(.22)) for k, g in ((1, 1), (2, .2)))
                      * np.hanning(int(.22 * RATE)) ** .5 for n in (79, 75, 79, 75)], .27)
    save("hurry", reverb(layer(cuckoo, .5 * in_turn([tick(1), tick(.8)] * 5, .108)), .5, .12), .52)
    # The page takes one second to put the dinosaur together.
    save("drum_roll", rolled(22, .043), .46)
    save("slipper", shuffle(.1) + .5 * noise(.1, 200, 700) * decay(.1, 40), .32)
    t = seconds(.11)
    save("rung", fade_out(np.sin(2 * np.pi * 392 * t) * np.exp(-t * 45) + .3 * noise(.11, 400, 1600) * np.exp(-t * 90)), .32)
    # In through the visor, and out with a whistle.
    t = seconds(.8)
    into_it = noise(.8, 160, 800) * np.hanning(t.size) * (.6 + .4 * np.sin(2 * np.pi * 21 * t))
    whistle = sweep(.7, 880, 520) * np.hanning(int(.7 * RATE))
    save("snore", layer(into_it, later(.14 * whistle, .85), later(.12 * noise(.7, 700, 2500) * np.hanning(whistle.size), .85)), .34)
    save("click", reverb(layer(.9 * toy(60, .1)[:int(.3 * RATE)], .7 * tick(.5)), .25, .08), .46)
    ta = [((60, 64, 67, 72), .12), ((60, 64, 67, 72), .12), ((65, 69, 72, 77), .12), ((64, 67, 72, 76), .9)]
    chords = in_turn([.3 * sum(toy(n, d) for n in notes) for notes, d in ta], .13)
    save("finished", reverb(layer(chords, later(in_turn([.35 * box(n) for n in (84, 88, 91, 96)], .08), .4),
                                  later(.5 * clarinet(48, .7), .39), later(.25 * pan_lid(1150, .8, 5), .39)), .8, .16), .62)
    save("ui_move", fade_out(toy(72)[:int(.16 * RATE)], .1), .3)
    save("ui_select", reverb(in_turn([.6 * toy(72)[:int(.25 * RATE)], .6 * box(79)[:int(.5 * RATE)]], .08), .3, .1), .42)


# --- music -------------------------------------------------------------------

# A note for the bass, another for later in the bar, and three for the chord.
CHORDS = {
    "C": (48, 43, (64, 67, 72)), "F": (53, 48, (65, 69, 72)), "G7": (43, 50, (65, 67, 71)),
    "Am": (45, 52, (64, 69, 72)), "Dm": (50, 45, (65, 69, 74)), "Em": (52, 47, (64, 67, 71)),
    "D7": (50, 45, (66, 69, 72)), "A7": (45, 52, (64, 67, 73)), "Bb": (46, 53, (65, 70, 74)),
    "Gm": (43, 50, (67, 70, 74)), "C7": (48, 52, (64, 67, 70)), "E7": (52, 47, (64, 68, 74)),
}
LONG, SHORT = 2 / 3, 1 / 3    # the two halves of a swung beat

# Original tunes. Each inner list is one bar of (note, beats): a waltz for the title...
GOOD_NIGHT = [
    [(81, 2), (77, 1)], [(79, 1), (77, 1), (74, 1)], [(77, 2), (74, 1)], [(76, 1), (72, 2)],
    [(81, 2), (77, 1)], [(84, 1), (82, .5), (81, .5), (77, 1)], [(79, 1), (82, 1), (79, 1)], [(76, 3)],
    [(81, 2), (84, 1)], [(85, 1), (81, 2)], [(86, 2), (81, 1)], [(82, 1), (77, 2)],
    [(81, 1), (77, 1), (72, 1)], [(74, 1), (76, 1), (79, 1)], [(77, 3)], [(0, 3)],
]
GOOD_NIGHT_CHORDS = ["F", "Dm", "Bb", "C7", "F", "Dm", "Gm", "C7", "F", "A7", "Dm", "Bb", "F", "C7", "F", "F"]
OUT_OF_BED = [
    [(50, 1), (53, .5), (52, .5), (50, 1)], [(49, 1), (0, 2)], [(50, 1), (57, .5), (56, .5), (57, 1)], [(58, 1.5), (55, 1.5)],
    [(55, 1), (58, .5), (57, .5), (55, 1)], [(53, 1), (0, 2)], [(52, 1), (49, .5), (52, .5), (57, 1)], [(50, 1), (0, 2)],
]
OUT_OF_BED_CHORDS = ["Dm", "A7", "Dm", "Gm", "Gm", "Dm", "A7", "Dm"]
WHO_IS_THERE = [
    [(0, 3)], [(0, 1), (81, .5), (79, .5), (76, 1)], [(0, 3)], [(0, 1), (82, .5), (81, .5), (79, 1)],
    [(0, 3)], [(0, 1), (81, .5), (77, .5), (74, 1)], [(0, 3)], [(0, 1), (74, .5), (77, .5), (81, 1)],
]

# ...and four beats, swung, for the halls.
SNEAK = [
    [(48, 1), (0, 1), (51, LONG), (52, SHORT), (55, 1)], [(57, LONG), (55, SHORT), (52, 1), (0, 2)],
    [(53, 1), (0, 1), (56, LONG), (57, SHORT), (60, 1)], [(59, LONG), (57, SHORT), (55, 1), (0, 2)],
    [(57, LONG), (56, SHORT), (57, 1), (52, LONG), (51, SHORT), (52, 1)], [(54, 1), (57, 1), (60, 2)],
    [(59, LONG), (60, SHORT), (59, 1), (55, LONG), (54, SHORT), (53, 1)], [(52, 1), (50, 1), (48, 2)],
]
SNEAK_CHORDS = ["C", "C", "F", "C", "Am", "D7", "G7", "C"]
ANSWERS = [
    [(0, 4)], [(0, 2), (79, LONG), (76, SHORT), (72, 1)], [(0, 4)], [(0, 2), (76, LONG), (74, SHORT), (72, 1)],
    [(0, 4)], [(0, 3), (78, LONG), (81, SHORT)], [(0, 4)], [(0, 2), (79, LONG), (83, SHORT), (84, 1)],
]
DREAM = [
    [(76, 2), (79, 1), (84, 1)], [(83, 1 + LONG), (81, SHORT), (76, 2)], [(81, 1), (84, 1), (81, 1), (77, 1)], [(79, 3), (0, 1)],
    [(79, 2), (83, 1), (79, 1)], [(81, 1 + LONG), (79, SHORT), (76, 2)], [(77, 1), (74, 1), (79, 1), (83, 1)], [(84, 3), (0, 1)],
]
DREAM_CHORDS = ["C", "Am", "F", "G7", "Em", "Am", "G7", "C"]
UNDER = [
    [(0, 2), (55, 2)], [(57, 2), (60, 2)], [(57, 4)], [(55, 1), (53, 1), (50, 2)],
    [(52, 2), (55, 2)], [(52, 2), (57, 2)], [(53, 2), (55, 2)], [(52, 1), (55, 1), (48, 2)],
]
PARADE = [
    [(72, LONG), (76, SHORT), (79, 1), (76, LONG), (79, SHORT), (84, 1)], [(83, LONG), (79, SHORT), (77, 1), (74, 2)],
    [(72, LONG), (76, SHORT), (79, 1), (81, LONG), (79, SHORT), (76, 1)], [(78, LONG), (76, SHORT), (74, 1), (0, 2)],
    [(77, LONG), (81, SHORT), (84, 1), (81, LONG), (77, SHORT), (72, 1)], [(76, LONG), (79, SHORT), (76, 1), (72, 2)],
    [(74, LONG), (76, SHORT), (77, 1), (79, 1), (71, 1)], [(72, 1), (79, 1), (72, 2)],
]
PARADE_CHORDS = ["C", "G7", "C", "D7", "F", "C", "G7", "C"]
# Everybody turns over in bed.
TURNING = ["Am", "E7", "Am", "D7", "F", "C", "Dm", "G7"]


def waltz(song, names, start, loud=1.0):
    for bar, name in enumerate(names):
        low, _, notes = CHORDS[name]
        at = start + bar * 3
        song.add(pluck(low, .7), at, .2 * loud)
        for k in (1, 2):
            for i, note in enumerate(notes):
                song.add(box(note, .3), at + k, .055 * loud, -.4 + .4 * i)
        song.add(shuffle(), at + 2, .03 * loud, .3)


def tiptoe(song, names, start, loud=1.0, drowsy=False):
    """Bass on one and three, chords just after two and four, slippers, and a clock."""
    for bar, name in enumerate(names):
        low, other, notes = CHORDS[name]
        at = start + bar * 4
        song.add(pluck(low, .5), at, .2 * loud)
        if not drowsy:
            song.add(pluck(other, .4), at + 2, .15 * loud)
        for k in range(4):
            song.add(tick(1 if k % 2 else .8), at + k, .018 * loud, -.5)
            if k % 2:
                song.add(shuffle(), at + k, .045 * loud, .35)
        if drowsy:
            # A chord comes apart, one note at a time.
            for i, note in enumerate((*notes, notes[1] + 12, notes[0] + 12)):
                song.add(box(note, 1), at + i * LONG, .12 * loud, -.4 + .2 * i)
        else:
            for k in (1, 3):
                for i, note in enumerate(notes):
                    song.add(toy(note, .15), at + k + (LONG if (bar + k) % 4 == 3 else 0), .05 * loud, .1 + .2 * i)


def title_music():
    song = Song(112, 48 * 3)
    waltz(song, GOOD_NIGHT_CHORDS, 0)
    song.tune(0, GOOD_NIGHT, box, .3, -.1)
    waltz(song, OUT_OF_BED_CHORDS * 2, 48, .9)
    song.tune(48, OUT_OF_BED * 2, clarinet, .16, .15, short=.8)
    song.tune(48, WHO_IS_THERE * 2, toy, .22, -.3)
    waltz(song, GOOD_NIGHT_CHORDS, 96)
    song.tune(96, GOOD_NIGHT, box, .26, -.1)
    song.tune(96, GOOD_NIGHT, toy, .09, .3, -12)
    # The clarinet has crept back in, and holds its breath under the end.
    song.tune(96 + 24, [[(57, 3)], [(55, 3)], [(53, 3)], [(50, 3)], [(48, 3)], [(52, 2), (55, 1)], [(53, 3)]],
              clarinet, .09, .2)
    save("music_title", song.echoed(1, .12), .54)


def play_music():
    song = Song(100, 72 * 4)
    parts = [(SNEAK_CHORDS, False), (DREAM_CHORDS, False), (SNEAK_CHORDS, False), (PARADE_CHORDS, False),
             (TURNING, True), (DREAM_CHORDS, False), (PARADE_CHORDS, False), (SNEAK_CHORDS, False), (TURNING, True)]
    for k, (names, drowsy) in enumerate(parts):
        tiptoe(song, names, k * 32, .95, drowsy)
    song.tune(0, SNEAK, clarinet, .13, -.15, short=.75)
    song.tune(32, DREAM, box, .24, .15)
    song.tune(64, SNEAK, clarinet, .13, -.15, short=.75)
    song.tune(64, ANSWERS, toy, .17, .35)
    song.tune(96, PARADE, toy, .18, .1)
    song.tune(160, DREAM, box, .22, .15)
    song.tune(160, UNDER, clarinet, .085, -.3)
    song.tune(192, PARADE, box, .17, .2)
    song.tune(192, PARADE, toy, .08, -.2, -12)
    song.tune(224, SNEAK, clarinet, .12, -.15, short=.75)
    song.tune(224, SNEAK, box, .1, .3, 24)
    song.tune(256, [[(69, 4)], [(68, 4)], [(69, 4)], [(66, 4)], [(65, 4)], [(67, 4)], [(65, 4)], [(67, 4)]], clarinet, .05, -.3, -12)
    save("music_play", song.echoed(LONG, .13), .5)


def jingles():
    song = Song(126, 11)
    for beat, chord, length in [(0, (60, 64, 67), .4), (LONG, (60, 64, 67), .3), (1, (62, 65, 71), .6), (1 + LONG, (64, 67, 72), .3),
                                (2, (65, 69, 77), 1), (3, (67, 71, 79), .6), (3 + LONG, (67, 71, 79), .3), (4, (64, 72, 76), 3)]:
        for k, note in enumerate(chord):
            song.add(toy(note, length * song.beat), beat, .2, (k - 1) * .4)
            song.add(box(note + 12, length * song.beat), beat, .14, (1 - k) * .4)
        song.add(clarinet(chord[0] - 12, length * song.beat * .9), beat, .14)
    for k, note in enumerate((84, 88, 91, 96, 100)):
        song.add(box(note, .6), 4 + k / 3, .13, -.4 + .2 * k)
    save("jingle_win", reverb(song.mix.mean(axis=1), 1.0, .16), .6)
    # The music box runs down, and somebody small is asleep before it stops.
    song = Song(80, 11)
    at = 0
    for k, (note, under) in enumerate(((81, 65), (77, 62), (79, 64), (76, 60), (74, 58), (72, 57))):
        song.add(box(note, 1), at, .24, -.1)
        song.add(toy(under, .5), at, .13, .2)
        at += .6 + .14 * k
    song.add(box(77, 1.6), at + .3, .2)
    song.add(clarinet(53, 1.6), at + .3, .12)
    song.add(.5 * yawn(1.3, 380), 2.2, .16, .3)
    save("jingle_lose", reverb(song.mix.mean(axis=1), 1.2, .18), .56)


if __name__ == "__main__":
    into("museum-night-2")
    effects()
    title_music()
    play_music()
    jingles()
