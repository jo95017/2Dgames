"""Synthesise every sound in Museum Night I. Needs numpy and ffmpeg.

    python3 tools/museum_night_1_audio.py                # everything
    python3 tools/museum_night_1_audio.py music_play     # only the sounds named

All sounds and tunes are original: a grand and slightly pompous nocturne on tiptoe, in C minor
and E flat, for plucked strings, a bassoon, a celesta and a few bows.
"""

from functools import cache

import numpy as np

from synth import (RATE, Song, decay, drive, fade_out, in_turn, into, noise, pitch, reverb, save, seconds,
                   sweep)


# --- instruments -------------------------------------------------------------

@cache
def pizz(note, length=.4):
    """Several plucked strings: a finger, then a short warm note."""
    length = .55 if note > 55 else .75
    t = seconds(length)
    f = pitch(note)
    wave = np.zeros(t.size)
    for off in (-.0022, .0016):
        wave += sum(np.sin(2 * np.pi * f * (1 + off) * k * t + 1.7 * k * k) * np.exp(-t * (6 + 3.2 * k)) / k ** 1.05
                    for k in range(1, 11) if f * k < 7000)
    finger = noise(length, 500, 2600) * np.exp(-t * 130)
    return fade_out(np.minimum(t / .003, 1) * wave / 2 + .16 * finger, .1)


@cache
def bassoon(note, length):
    """A reed at the end of a long pipe, which is loudest near 500 Hz whatever it plays."""
    length += .05
    t = seconds(length)
    wobble = 1 + .004 * np.clip((t - .3) / .3, 0, 1) * np.sin(2 * np.pi * 5 * t)
    phase = 2 * np.pi * np.cumsum(pitch(note) * wobble * (1 - .012 * np.exp(-t * 45))) / RATE
    wave = np.zeros(t.size)
    for k in range(1, 24):
        f = pitch(note) * k
        if f > 4200:
            break
        reed = .22 + np.exp(-(np.log2(f / 480) / .75) ** 2) + .3 * np.exp(-(np.log2(f / 1200) / .5) ** 2)
        wave += reed * np.sin(k * phase + .4 * k * k) / k ** .45
    shape = np.minimum(t / .025, 1) * (.8 + .2 * np.exp(-t * 8)) * np.minimum((length - t) / .06, 1)
    return wave / np.abs(wave).max() * shape


@cache
def celesta(note, length=.5):
    """Small steel plates over wooden boxes."""
    t = seconds(1.5)
    f = pitch(note)
    wave = (np.sin(2 * np.pi * f * t) * np.exp(-t * 3.4) + .16 * np.sin(2 * np.pi * f * 2 * t) * np.exp(-t * 5)
            + .2 * np.sin(2 * np.pi * f * 4 * t) * np.exp(-t * 13))
    return fade_out(np.minimum(t / .003, 1) * wave, .3)


@cache
def bows(note, length):
    """A few violins or cellos, none quite in tune with the rest."""
    length += .2
    t = seconds(length)
    f = pitch(note)
    wave = np.zeros(t.size)
    for off, late in ((-.003, 0), (.0012, 1.3), (.0038, 2.9)):
        phase = 2 * np.pi * np.cumsum(f * (1 + off + .0028 * np.sin(2 * np.pi * 5 * t + late))) / RATE
        wave += sum(np.sin(k * phase + late * k) / k ** 1.5 for k in range(1, 12) if f * k < 4800)
    shape = np.minimum(t / .1, 1) * np.minimum((length - t) / .22, 1)
    return wave / np.abs(wave).max() * shape


@cache
def kettle(note, length=.9):
    """A kettle drum, struck politely."""
    t = seconds(length)
    phase = 2 * np.pi * np.cumsum(pitch(note) * (1 + .04 * np.exp(-t * 26))) / RATE
    wave = np.sin(phase) * np.exp(-t * 5) + .5 * np.sin(1.5 * phase) * np.exp(-t * 7) + .3 * np.sin(2 * phase) * np.exp(-t * 9)
    return fade_out(np.minimum(t / .004, 1) * wave + .2 * noise(length, 100, 900) * np.exp(-t * 60), .1)


@cache
def ting():
    """A triangle at the back of the band."""
    t = seconds(.9)
    wave = sum(np.sin(2 * np.pi * f * t) * np.exp(-t * r) for f, r in ((2630, 5), (4170, 8), (5890, 12)))
    return fade_out(np.minimum(t / .002, 1) * wave, .2)


# --- effects -----------------------------------------------------------------

def layer(*waves):
    mix = np.zeros(max(wave.size for wave in waves))
    for wave in waves:
        mix[:wave.size] += wave
    return mix


def later(wave, wait):
    return np.concatenate([np.zeros(int(wait * RATE)), wave])


def cloth(length, low=300, high=2200):
    return noise(length, low, high) * np.hanning(int(length * RATE)) ** 1.5


def voice(points, length, throat, growl=0.0):
    """A reedy voice that slides through `points` of (when, Hz), in a throat of (Hz, width, how much)."""
    t = seconds(length)
    f = np.interp(t / length, *zip(*points))
    phase = 2 * np.pi * np.cumsum(f) / RATE
    wave = np.zeros(t.size)
    for k in range(1, 26):
        heard = f * k
        loud = sum(g * np.exp(-((heard - at) / wide) ** 2) for at, wide, g in throat) + .04
        wave += loud * np.sin(k * phase) * (heard < 7000)
    wave *= 1 + growl * np.sin(2 * np.pi * 47 * t)
    return wave / np.abs(wave).max()


def honk(length, high=1.0):
    """The voice cracks upwards in the middle, as a goose's does."""
    t = seconds(length)
    wave = voice([(0, 250 * high), (.12, 330 * high), (.3, 350 * high), (.36, 470 * high), (.7, 450 * high), (1, 300 * high)],
                 length, ((950, 260, 1), (1750, 330, .75), (2900, 450, .3)), .28)
    return wave * np.minimum(t / .018, 1) * np.minimum((length - t) / .06, 1)


def snore():
    """In with a rattle, and out with a little whistle."""
    t = seconds(.62)
    rattle = .5 + .5 * np.sin(2 * np.pi * np.cumsum(np.linspace(19, 26, t.size)) / RATE) ** 3
    gasp = (noise(.62, 180, 620) + .5 * voice([(0, 78), (1, 96)], .62, ((300, 160, 1), (620, 150, .4)))) * rattle
    gasp *= np.sin(np.pi * t / .62) ** .8
    whistle = sweep(.5, 760, 430) * np.hanning(int(.5 * RATE)) * .16 + .12 * cloth(.5, 600, 2000)
    return layer(gasp, later(whistle, .72))


def plate(low, length, rate):
    """Sheet steel. Its notes belong to no scale."""
    t = seconds(length)
    return sum(np.sin(2 * np.pi * low * k * t + k) * np.exp(-t * rate * (1 + .35 * k)) / k ** .5
               for k in (1, 1.48, 2.31, 3.07, 4.63, 6.2)) * np.minimum(t / .002, 1)


@cache
def clack(note):
    """One bone on another: hollow, dry and in tune."""
    t = seconds(.3)
    f = pitch(note)
    wave = np.sin(2 * np.pi * f * t) * np.exp(-t * 20) + .5 * np.sin(2 * np.pi * f * 2.93 * t) * np.exp(-t * 48)
    return fade_out(np.minimum(t / .0015, 1) * wave + .25 * noise(.3, 900, 4500) * np.exp(-t * 180), .05)


def effects():
    thud = sweep(.24, 175, 70, .5) * decay(.24, 15)
    boot = sweep(.09, 190, 105, .6) * decay(.09, 42, .004)
    save("curtain", reverb(layer(cloth(.5, 250, 1700), later(.35 * cloth(.3, 1200, 4200), .1)), .4, .12), .4)
    save("jump", fade_out(layer(.8 * sweep(.17, 235, 520, .8) * np.hanning(int(.17 * RATE)), .5 * pizz(63), .25 * cloth(.14)), .12), .4)
    save("land", fade_out(layer(boot, .6 * noise(.09, 200, 1100) * decay(.09, 50)), .03), .5)
    # It is played higher for each of the seven, so it is the first note of the scale.
    save("bone", reverb(layer(.55 * clack(63), .8 * celesta(75), later(.45 * celesta(87), .07), later(.2 * celesta(94), .13)), .6, .14), .55)
    helmet = layer(plate(410, .8, 5), later(.55 * plate(530, .6, 7), .11), later(.35 * plate(360, .6, 8), .27))
    save("clang", reverb(layer(.55 * fade_out(helmet, .2), thud, later(.35 * bassoon(43, .3), .42)), .6, .14), .55)
    save("goose_bump", reverb(layer(.8 * honk(.24, 1.12), later(.7 * honk(.17, 1.3), .29), later(.5 * cloth(.35, 500, 3200), .2),
                                    later(.7 * thud, .3)), .4, .1), .6)
    save("thud", reverb(layer(1.1 * thud, .4 * noise(.24, 120, 900) * decay(.24, 22), later(.35 * boot, .2),
                              later(.4 * bassoon(41, .22), .34), later(.4 * bassoon(36, .4), .58)), .5, .12), .6)
    t = seconds(1.5)
    yawn = voice([(0, 190), (.35, 330), (.6, 280), (1, 105)], 1.5, ((520, 210, 1), (950, 260, .5)))
    save("yawn", reverb(layer(yawn * np.sin(np.pi * t / 1.5) ** .7, .1 * cloth(1.5, 500, 2500)), .6, .12), .5)
    save("back", reverb(in_turn([.6 * pizz(n) for n in (58, 63, 67)], .085), .4, .12), .42)
    # Twice, and louder the second time. Nobody could take it for anything else.
    save("honk", reverb(layer(.85 * honk(.3), later(honk(.46, 1.09), .42)), .5, .1), .8)
    save("lift", fade_out(layer(.6 * boot, .35 * celesta(82)[:int(.5 * RATE)]), .2), .4)
    alarm = in_turn([celesta(n)[:int(.3 * RATE)] for n in (82, 88) * 4], .085)
    save("hurry", reverb(layer(.5 * alarm, later(.55 * bassoon(58, .16), .1), later(.6 * bassoon(52, .5), .34)), .5, .12), .55)
    save("cleared", reverb(layer(in_turn([.6 * pizz(n) for n in (51, 58, 63, 67, 70, 75)], .06),
                                 later(sum(.22 * bows(n, .45) for n in (63, 67, 70)), .3), later(.4 * celesta(87), .36)), .7, .16), .55)
    save("rung", fade_out(layer(.8 * sweep(.07, 330, 235) * decay(.07, 55, .003), .15 * noise(.07, 500, 1700) * decay(.07, 80)), .02), .4)
    save("step", fade_out(layer(boot, .5 * noise(.09, 250, 1200) * decay(.09, 65)), .03), .4)
    save("snore", fade_out(snore(), .05), .45)
    save("click", reverb(clack(63), .25, .08), .5)
    # Ta-da.
    chord = sum(.2 * bows(n, 1.3) for n in (51, 58, 63, 67, 70, 75))
    save("whole", reverb(layer(.4 * bows(58, .1), later(chord, .15), later(.45 * kettle(39), .15),
                               later(in_turn([.3 * celesta(n) for n in (75, 79, 82, 87, 91)], .07), .2),
                               later(.12 * ting(), .2)), .9, .18), .6)
    save("ui_move", fade_out(pizz(63)[:int(.25 * RATE)], .1), .32)
    save("ui_select", reverb(in_turn([.6 * celesta(75)[:int(.4 * RATE)], .6 * celesta(82)[:int(.6 * RATE)]], .08), .3, .1), .42)


# --- music -------------------------------------------------------------------

# Two bass notes, and three for the plucked chord.
CHORDS = {
    "Cm": (48, 43, (60, 63, 67)), "Fm": (41, 48, (60, 65, 68)), "D0": (50, 44, (60, 62, 65)),
    "G7": (43, 50, (59, 62, 65)), "Eb": (51, 46, (58, 63, 67)), "Bb": (46, 53, (58, 62, 68)),
    "Ab": (44, 51, (60, 63, 68)), "C7": (48, 43, (58, 64, 67)), "Db": (49, 44, (61, 65, 68)),
}

# Original tunes. Each inner list is one bar of (note, beats).
ROUNDS = [      # The guard goes round, on tiptoe and very upright.
    [(48, .5), (0, .5), (51, .5), (0, .5), (55, .5), (54, .5), (55, 1)], [(56, .5), (0, .5), (53, .5), (0, .5), (50, 1), (0, 1)],
    [(47, .5), (0, .5), (50, .5), (0, .5), (53, .5), (52, .5), (53, 1)], [(55, .5), (0, .5), (51, .5), (0, .5), (48, 1), (0, 1)],
    [(48, .5), (0, .5), (51, .5), (0, .5), (55, .5), (54, .5), (55, 1)], [(60, 1.5), (58, .5), (56, 1), (53, 1)],
    [(55, 1), (54, .5), (55, .5), (56, .5), (55, .5), (50, .5), (47, .5)], [(48, 1), (0, .5), (43, .5), (48, 1), (0, 1)],
]
ROUNDS_CHORDS = ["Cm", "D0", "G7", "Cm", "Cm", "Fm", "G7", "Cm"]
MARBLE = [      # The great hall, and how important it is to look after it.
    [(67, 1.5), (68, .5), (70, 2)], [(68, 1), (65, 1), (62, 2)], [(63, 1.5), (65, .5), (67, 2)], [(72, 2), (68, 2)],
    [(70, 1.5), (72, .5), (75, 2)], [(72, 1.5), (70, .5), (68, 2)], [(70, 1), (68, .5), (65, .5), (62, 1), (65, 1)], [(63, 3), (0, 1)],
]
MARBLE_CHORDS = ["Eb", "Bb", "Cm", "Ab", "Eb", "Fm", "Bb", "Eb"]
MOONLIGHT = [   # Nobody is about.
    [(0, 1), (84, .5), (80, .5), (75, 2)], [(0, 1), (82, .5), (79, .5), (75, 2)],
    [(0, 1), (80, .5), (77, .5), (72, 2)], [(0, 1), (79, .5), (77, .5), (71, 2)],
    [(0, .5), (72, .5), (75, .5), (79, .5), (84, 2)], [(0, .5), (73, .5), (77, .5), (80, .5), (85, 2)],
    [(83, 1), (79, .5), (77, .5), (74, 1), (71, 1)], [(72, 3), (0, 1)],
]
MOONLIGHT_CHORDS = ["Ab", "Eb", "Fm", "G7", "Cm", "Db", "G7", "Cm"]
NOISE = [       # What was that? It was nothing.
    [(0, 1), (55, .5), (56, .5), (55, .5), (0, 1.5)], [(0, 1), (55, .5), (56, .5), (58, .5), (0, 1.5)],
    [(0, 1), (60, .5), (61, .5), (60, .5), (0, 1.5)], [(56, .5), (55, .5), (53, .5), (52, .5), (53, 2)],
    [(0, 1), (53, .5), (55, .5), (53, .5), (0, 1.5)], [(0, 1), (51, .5), (53, .5), (51, .5), (0, 1.5)],
    [(50, .5), (0, .5), (47, .5), (0, .5), (43, .5), (0, 1.5)], [(48, .5), (0, 3.5)],
]
NOISE_CHORDS = ["Cm", "Eb", "C7", "Fm", "Bb", "Cm", "G7", "Cm"]


def band(song, names, start=0, loud=1.0, figure=0):
    """Low plucked notes on tiptoe, and chords between them. `figure` is how busy it is."""
    for bar, name in enumerate(names):
        low, other, notes = CHORDS[name]
        at = start + bar * 4
        song.add(pizz(low), at, .34 * loud, -.15)
        song.add(pizz(other), at + 2, .28 * loud, -.15)
        places = ((1, 3), (1, 1.5, 3), (.5, 1, 2.5, 3), (2,))[figure]
        for k, off in enumerate(places):
            for i, note in enumerate(notes):
                # The hand goes across the strings, so they are not quite together.
                song.add(pizz(note), at + off + .02 * i, (.12 if k % 2 == 0 else .095) * loud, -.4 + .35 * i)
        if bar % 4 == 3:
            song.add(ting(), at + 3, .022 * loud, .5)


def held(song, names, start, loud=1.0):
    """Quiet bows behind it all."""
    for bar, name in enumerate(names):
        for i, note in enumerate(CHORDS[name][2]):
            song.add(bows(note, 3.9 * song.beat), start + bar * 4, .055 * loud, -.5 + .5 * i)


def title_music():
    song = Song(100, 32 * 4)
    for k, (names, figure) in enumerate(((ROUNDS_CHORDS, 0), (MARBLE_CHORDS, 1), (ROUNDS_CHORDS, 2), (MARBLE_CHORDS, 1))):
        band(song, names, k * 32, 1, figure)
    song.tune(0, ROUNDS, bassoon, .24, -.1)
    song.tune(32, MARBLE, bows, .22, .1)
    held(song, MARBLE_CHORDS, 32)
    song.tune(64, ROUNDS, bassoon, .22, -.15)
    song.tune(64, ROUNDS, celesta, .13, .3, 24)
    # The second time, everybody joins in, and there is a drum.
    song.tune(96, MARBLE, bows, .2, .15)
    song.tune(96, MARBLE, celesta, .13, .3, 12)
    song.tune(96, MARBLE, bassoon, .14, -.25, -12)
    held(song, MARBLE_CHORDS, 96, 1.2)
    for bar in range(8):
        song.add(kettle((39, 46)[bar % 2]), 96 + bar * 4, .16)
    save("music_title", drive(song.echoed(.75, .1), 1.7), .4)


def play_music():
    # Nearly three minutes go by before anything comes again, and a third of it has no tune.
    song = Song(92, 64 * 4)
    parts = [(ROUNDS_CHORDS, 0), (MOONLIGHT_CHORDS, 3), (NOISE_CHORDS, 0), (MARBLE_CHORDS, 1),
             (ROUNDS_CHORDS, 2), (NOISE_CHORDS, 1), (MOONLIGHT_CHORDS, 3), (MARBLE_CHORDS, 0)]
    for k, (names, figure) in enumerate(parts):
        band(song, names, k * 32, .95, figure)
    song.tune(0, ROUNDS, bassoon, .17, -.15)
    song.tune(32, MOONLIGHT, celesta, .2, .2)
    held(song, MOONLIGHT_CHORDS, 32, .9)
    song.tune(64, NOISE, bassoon, .15, -.2)
    song.tune(64 + 2, NOISE[:3], pizz, .15, .4, 12)
    song.tune(96, MARBLE, bows, .13, .15)
    # The fifth part is for plucked strings alone, but for the end of it.
    song.tune(144, ROUNDS[4:], celesta, .15, .25, 24)
    song.tune(160, NOISE, pizz, .24, .25, 12)
    song.tune(192, MOONLIGHT, celesta, .17, -.2)
    held(song, MOONLIGHT_CHORDS, 192, .7)
    song.tune(224, MARBLE, bassoon, .16, -.1, -12)
    song.tune(240, MARBLE[4:], celesta, .13, .3, 12)
    save("music_play", drive(song.echoed(.75, .12), 2), .45)


def jingle_win():
    song = Song(116, 12)
    for beat, chord, length in ((0, (58, 63, 67), .4), (.5, (58, 63, 67), .2), (.75, (58, 63, 67), .2), (1, (60, 65, 68), .9),
                                (2, (62, 65, 70), .9), (3, (63, 68, 72), .9), (4, (63, 67, 75), 3)):
        for i, note in enumerate(chord):
            song.add(bows(note, length * song.beat), beat, .2, -.4 + .4 * i)
            song.add(pizz(note), beat, .12, .4 - .4 * i)
        song.add(bassoon(chord[0] - 12, length * song.beat), beat, .16)
        song.add(celesta(chord[2] + 12), beat, .14, .3)
    for beat, note in ((0, 46), (1, 41), (2, 46), (3, 44), (4, 39), (4.5, 39), (5, 39)):
        song.add(kettle(note), beat, .22)
    for k, note in enumerate((75, 79, 82, 87, 91, 94)):
        song.add(celesta(note), 4.25 + .25 * k, .12, .3)
    save("jingle_win", reverb(song.mix.mean(axis=1), 1.1, .18), .6)


def jingle_lose():
    """The watch goes to sleep, a step at a time, and somebody else takes over."""
    song = Song(88, 10)
    for beat, note, length in ((0, 55, .8), (1, 53, .8), (2, 51, .8), (3, 50, .8), (4, 48, .4), (4.5, 47, .4), (5, 43, 1.6)):
        song.add(bassoon(note, length * song.beat), beat, .3)
        song.add(pizz(note + 12), beat, .2, .3)
    song.add(.9 * honk(.2, 1.05), 7.2, .2, .2)
    song.add(honk(.34, 1.12), 7.65, .24, .2)
    save("jingle_lose", reverb(song.mix.mean(axis=1), 1.0, .16), .55)


if __name__ == "__main__":
    into("museum-night-1")
    effects()
    title_music()
    play_music()
    jingle_win()
    jingle_lose()
