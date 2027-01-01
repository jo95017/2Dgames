"""Synthesise every sound in Tea Tray Derby. Needs numpy and ffmpeg.

    python3 tools/tea_tray_derby_audio.py                # everything
    python3 tools/tea_tray_derby_audio.py music_play     # only the sounds named

All sounds and tunes are original: a carnival band with a tuba, a wheezy accordion, a cornet
that is not quite in tune, and a big drum, in C and F major. The goose has a voice, but no words.
"""

from functools import cache

import numpy as np

from synth import (RATE, Song, decay, drive, fade_out, in_turn, into, noise, pitch, reverb, save,
                   seconds, sweep)


# --- the band ----------------------------------------------------------------

def horn(note, length, bright, scoop, wobble=.004, blare=8):
    """Brass: the louder it is, the more high harmonics it has, so they come in late."""
    length += .03
    t = seconds(length)
    f = pitch(note) * (1 - scoop * np.exp(-t * 30)) * (
        1 + wobble * np.clip((t - .15) / .3, 0, 1) * np.sin(2 * np.pi * 5.6 * t))
    phase = 2 * np.pi * np.cumsum(f) / RATE
    swell = np.minimum(t / .035, 1) * (.72 + .28 * np.exp(-t * blare))
    wave = np.zeros(t.size)
    for k in range(1, 22):
        if pitch(note) * k > 7500:
            break
        wave += np.sin(k * phase) * swell ** (1 + .5 * k) * np.exp(-((k - 1) / bright) ** 1.2)
    return wave / np.abs(wave).max() * swell * np.minimum((length - t) / .03, 1)


@cache
def tuba(note, length=.36):
    return horn(note, length, 4.2, .05, 0) * np.exp(-seconds(length + .03) * 1.6)


@cache
def cornet(note, length):
    return horn(note + .07, length, 5.0, .03)


@cache
def squeeze(note, length):
    """One accordion reed beside another a little sharp, and the air that goes past them."""
    length += .04
    t = seconds(length)
    wave = np.zeros(t.size)
    for off, level in ((0, 1), (.13, .8), (-12, .35)):
        # The bellows sag as the note goes on.
        f = pitch(note + off) * (1 - .004 * t / length)
        for k in range(1, 15):
            if f.max() * k < 8000:
                wave += level * np.sin(2 * np.pi * k * np.cumsum(f) / RATE + k) / k ** 1.05 * (1 if k % 2 else .6)
    puff = noise(length, 900, 4200) * .11 * np.exp(-t * 6)
    shape = np.minimum(t / .025, 1) * np.minimum((length - t) / .04, 1)
    return (wave / np.abs(wave).max() + puff) * shape


@cache
def clarinet(note, length):
    length += .03
    t = seconds(length)
    f = pitch(note) * (1 - .02 * np.exp(-t * 40)) * (1 + .004 * np.sin(2 * np.pi * 5.2 * t))
    phase = 2 * np.pi * np.cumsum(f) / RATE
    wave = sum(np.sin(k * phase) / k ** 1.4 for k in (1, 3, 5, 7, 9) if pitch(note) * k < 9000)
    return .7 * wave * np.minimum(t / .02, 1) * np.minimum((length - t) / .04, 1)


@cache
def chime(note, length=.5):
    """A glockenspiel, such as a band carries on a stick."""
    t = seconds(.9)
    f = pitch(note)
    wave = (np.sin(2 * np.pi * f * t) * np.exp(-t * 6) + .35 * np.sin(2 * np.pi * f * 2.76 * t) * np.exp(-t * 14)
            + .15 * np.sin(2 * np.pi * f * 5.4 * t) * np.exp(-t * 28))
    return fade_out(wave * np.minimum(t / .002, 1), .1)


DRUM = fade_out(drive(sweep(.34, 120, 46, .4) * decay(.34, 11) + .2 * noise(.34, 90, 700) * decay(.34, 40), 1.5))
CLASH = fade_out(noise(.5, 3200, 13000, .2) * decay(.5, 9, .003), .1)
SNARE = fade_out(noise(.11, 900, 7000) * decay(.11, 34) + .3 * sweep(.11, 240, 170) * decay(.11, 40))


# --- voices ------------------------------------------------------------------

def voice(points, vowels, length, rough=0., breath=.04):
    """A voice that slides through pitches (Hz), with a mouth that slides through vowels.
    Each vowel is the pair of hollows that makes it."""
    t = seconds(length)
    place = np.linspace(0, 1, t.size)
    f = np.exp(np.interp(place, np.linspace(0, 1, len(points)), np.log(points)))
    f *= 1 + .012 * np.sin(2 * np.pi * 6 * t) + rough * np.sin(2 * np.pi * 37 * t)
    steps = np.linspace(0, 1, len(vowels))
    first = np.interp(place, steps, [v[0] for v in vowels])
    second = np.interp(place, steps, [v[1] for v in vowels])
    phase = 2 * np.pi * np.cumsum(f) / RATE
    wave = np.zeros(t.size)
    for k in range(1, 28):
        at = f * k
        level = (np.exp(-((at - first) / 150) ** 2) + .55 * np.exp(-((at - second) / 230) ** 2)
                 + .12 * np.exp(-((at - 2900) / 450) ** 2) + .03 / k)
        wave += np.where(at < 9000, level, 0) * np.sin(k * phase)
    wave = wave / np.abs(wave).max() + breath * noise(length, 900, 5000)
    ends = np.minimum(t / .015, 1) * np.minimum((length - t) / .05, 1)
    return wave * np.clip(ends, 0, 1)


AH, OH, OO, EE, EH = (850, 1250), (500, 900), (340, 750), (320, 2400), (600, 1900)


def together(*waves):
    mix = np.zeros(max(wave.size for wave in waves))
    for wave in waves:
        mix[:wave.size] += wave
    return mix


def snow(length, rate, low=250, high=2800):
    return noise(length, low, high, -.3) * decay(length, rate, .006)


# --- effects -----------------------------------------------------------------

def knocks():
    save("count", reverb(together(.9 * tuba(48, .22), .5 * SNARE), .25, .1), .5)
    save("go", reverb(in_turn([together(*(cornet(n, .16) for n in (67, 72))),
                               together(*(cornet(n, .55) for n in (72, 76, 79)), 1.4 * DRUM, .7 * CLASH)],
                              .17), .6, .16), .62)
    save("tree", fade_out(in_turn([together(DRUM * .8, .7 * sweep(.2, 300, 130) * decay(.2, 22)),
                                   .8 * snow(.7, 6)], .09), .1), .6)
    ring = sum(np.sin(2 * np.pi * f * seconds(.5)) * np.exp(-seconds(.5) * d)
               for f, d in ((610, 9), (1480, 14), (2390, 20)))
    save("rock", reverb(fade_out(together(.9 * DRUM, .3 * ring)), .25, .1), .6)
    # A tray coming down on a head.
    tin = sum(np.sin(2 * np.pi * f * seconds(.8)) * np.exp(-seconds(.8) * d) * g
              for f, d, g in ((392, 6, 1), (1043, 8, .7), (1710, 11, .45), (2630, 15, .3)))
    save("bonk", reverb(fade_out(together(tin, .6 * sweep(.1, 420, 210) * decay(.1, 30)), .1), .3, .1), .55)
    pan = sum(np.sin(2 * np.pi * f * seconds(.35)) * np.exp(-seconds(.35) * d) * g
              for f, d, g in ((523, 15, 1), (1370, 21, .5), (2210, 30, .25)))
    save("donk", fade_out(together(pan, .6 * sweep(.09, 260, 130) * decay(.09, 32))), .45)
    honks = [voice([330, 450, 340], [AH, EH, AH], .2, .1, .1), voice([360, 500, 320], [AH, EH, AH], .34, .12, .1)]
    save("honk", reverb(drive(in_turn(honks, .24), 2.3), .3, .1), .55)
    save("mew", fade_out(voice([620, 1020, 940, 560], [EE, AH, AH, OO], .5, .01)), .45)


def sliding():
    save("flags", reverb(in_turn([chime(n) for n in (76, 79, 84)], .06), .5, .15), .55)
    save("missed", fade_out(in_turn([horn(55, .12, 3, .04), horn(50, .24, 3, .04)], .15)), .35)
    # A swanee whistle on the way up, and a tuba and a good deal of snow on the way down.
    t = seconds(.72)
    f = 520 * (1700 / 520) ** ((t / .72) ** .8) * (1 + .012 * np.sin(2 * np.pi * 7 * t))
    whistle = np.sin(2 * np.pi * np.cumsum(f) / RATE) + .1 * noise(.72, 1500, 5000)
    save("takeoff", reverb(whistle * np.hanning(t.size) ** .5, .35, .14), .4)
    save("land", fade_out(together(1.1 * DRUM, .7 * tuba(36, .2), .8 * snow(.5, 9))), .62)
    save("flump", fade_out(together(.8 * sweep(.3, 170, 60) * decay(.3, 12), snow(.8, 5, 200, 1700)), .1), .6)
    save("overtook", reverb(in_turn([clarinet(n, .07) for n in (72, 76, 79)] + [clarinet(84, .22)], .075),
                            .35, .12), .45)
    t = seconds(.55)
    flap = np.sign(np.sin(2 * np.pi * np.cumsum(np.linspace(105, 62, t.size)) / RATE))
    buzz = (flap * .6 + noise(.55, 200, 2600)) * (.6 + .4 * flap) * np.minimum(t / .02, 1) * np.exp(-t * 2)
    save("raspberry", fade_out(buzz, .06), .4)
    save("home", reverb(in_turn([cornet(72, .1), cornet(79, .24)], .12), .4, .14), .42)
    hiss = noise(2.0, 500, 5200, -.5)
    save("slide", hiss * (1 + .25 * noise(2.0, 1, 9)), .4)
    glass = noise(2.0, 2600, 7600, .1)
    hum = sum(np.sin(2 * np.pi * f * seconds(2.0)) * g for f, g in ((660, .09), (990, .05)))
    save("ice", glass * (1 + .5 * noise(2.0, 1, 14)) * .5 + hum, .34)
    save("whoosh", noise(2.0, 260, 1500, -.2) * (1 + .4 * noise(2.0, 1, 6)), .5)


def people():
    gen = np.random.default_rng(11)
    crowd = np.zeros(int(2.2 * RATE))
    for _ in range(46):
        low = 210 + 520 * gen.random()
        length = .5 + .6 * gen.random()
        cry = voice([low, low * 1.5, low * 1.25], [EH, AH, AH], length, .02, .12)
        start = int(gen.random() ** 1.6 * .9 * RATE)
        crowd[start:start + cry.size] += cry * (.5 + .5 * gen.random())
    bells = in_turn([.5 * chime(96 + k % 2) for k in range(12)], .11)
    save("cheer", reverb(fade_out(together(crowd / np.abs(crowd).max(), .3 * bells), .2), .6, .2), .5)
    # The commentator, who is a goose and talks like one.
    words = [voice([300 * r, 390 * r, 330 * r], [AH, v, OH], .1, .09, .12)
             for r, v in ((1, EH), (1.15, EE), (.95, AH), (1.25, EH), (1.1, OH))]
    save("gabble", drive(in_turn(words, .105), 2), .4)
    save("ui_move", chime(84)[:int(.16 * RATE)] * np.linspace(1, 0, int(.16 * RATE)), .32)
    save("ui_select", in_turn([squeeze(72, .07), squeeze(79, .16)], .08), .42)


# --- music -------------------------------------------------------------------

# A bass note, its fifth, and the chord that is squeezed out off the beat.
CHORDS = {
    "C": (36, 43, (60, 64, 67)), "G7": (43, 38, (59, 62, 65)), "F": (41, 36, (60, 65, 69)),
    "C7": (36, 43, (58, 64, 67)), "Am": (45, 40, (60, 64, 69)), "Dm": (38, 45, (62, 65, 69)),
    "D7": (38, 45, (60, 66, 69)), "E7": (40, 47, (59, 62, 68)), "Bb": (46, 41, (62, 65, 70)),
}

# Original tunes. Each inner list is one bar of (note, beats).
ROMP = [
    [(79, .5), (76, .5), (72, .5), (76, .5), (79, 1), (81, 1)], [(79, .5), (77, .5), (74, 1), (71, 1), (0, 1)],
    [(77, .5), (74, .5), (71, .5), (74, .5), (77, 1), (79, 1)], [(76, 1), (72, 1), (67, 1), (0, 1)],
    [(79, .5), (76, .5), (72, .5), (76, .5), (82, 1.5), (81, .5)], [(81, 1), (77, .5), (81, .5), (84, 2)],
    [(83, .5), (81, .5), (79, .5), (77, .5), (74, 1), (71, 1)], [(72, 1), (67, .5), (67, .5), (72, 1), (0, 1)],
]
ROMP_CHORDS = ["C", "G7", "G7", "C", "C7", "F", "G7", "C"]
GLIDE = [
    [(69, 1.5), (72, .5), (77, 2)], [(76, 1), (74, 1), (70, 2)],
    [(67, 1.5), (70, .5), (76, 2)], [(74, 1), (72, 1), (69, 2)],
    [(69, 1.5), (72, .5), (81, 2)], [(79, 1), (77, 1), (74, 2)],
    [(72, .5), (74, .5), (76, .5), (77, .5), (79, 1), (76, 1)], [(77, 3), (0, 1)],
]
GLIDE_CHORDS = ["F", "Bb", "C7", "F", "F", "Bb", "C7", "F"]
# The tuba has the tune, and nobody can stop it.
LUMBER = [
    [(45, 1), (48, .5), (47, .5), (45, 1), (40, 1)], [(41, 1), (45, .5), (43, .5), (41, 2)],
    [(38, 1), (41, .5), (40, .5), (38, 1), (45, 1)], [(40, .5), (42, .5), (44, .5), (47, .5), (52, 1), (0, 1)],
    [(45, 1), (48, .5), (47, .5), (45, 1), (40, 1)], [(41, 1), (45, .5), (48, .5), (53, 2)],
    [(52, .5), (50, .5), (48, .5), (47, .5), (45, 1), (40, 1)], [(43, .5), (45, .5), (47, .5), (50, .5), (55, 1), (0, 1)],
]
LUMBER_CHORDS = ["Am", "F", "Dm", "E7", "Am", "F", "E7", "G7"]


def backing(song, names, start, low=True, loud=1.0):
    for bar, name in enumerate(names):
        root, fifth, notes = CHORDS[name]
        at = start + bar * 4
        for off, note in ((0, root), (2, fifth)):
            if low:
                song.add(tuba(note), at + off, .44, -.1)
            song.add(DRUM, at + off, .3 * loud)
        for off in (1, 3):
            for k, note in enumerate(notes):
                song.add(squeeze(note, .17), at + off, .1, .3 - .25 * k)
            song.add(SNARE, at + off, .09 * loud, .2)
        song.add(CLASH, at + (3 if bar % 4 == 3 else 1), .05 * loud, .35)
        if bar % 8 == 7:
            for k in range(4):
                song.add(SNARE, at + 3 + k / 4, (.06 + .025 * k) * loud, .2)


def play_music():
    song = Song(132, 56 * 4)
    parts = [(ROMP_CHORDS, 1), (ROMP_CHORDS, 1), (GLIDE_CHORDS, 1), (LUMBER_CHORDS, 0),
             (ROMP_CHORDS, 1), (GLIDE_CHORDS, 1), (ROMP_CHORDS, 1)]
    for k, (names, low) in enumerate(parts):
        backing(song, names, k * 32, bool(low))
    song.tune(0, ROMP, squeeze, .15, .2, short=.8)
    song.tune(32, ROMP, cornet, .13, -.25, short=.78)
    song.tune(64, GLIDE, clarinet, .15, .2)
    song.tune(96, LUMBER, tuba, .5, -.1, short=.85)
    song.tune(128, ROMP, clarinet, .13, .3, short=.8)
    song.tune(128, ROMP, chime, .09, -.35, 12)
    song.tune(160, GLIDE, cornet, .12, -.25)
    song.tune(160, GLIDE, squeeze, .07, .3, -12)
    song.tune(192, ROMP, cornet, .11, -.25, short=.78)
    song.tune(192, ROMP, squeeze, .1, .25, 12, .8)
    save("music_play", drive(song.echoed(.5, .12), 1.1), .52)


# A waltz for a roundabout that could do with some oil.
WHIRL = [
    [(76, 2), (79, 1)], [(77, 1), (76, 1), (74, 1)], [(72, 2), (76, 1)], [(67, 3)],
    [(69, 2), (72, 1)], [(76, 1), (74, 1), (72, 1)], [(74, 2), (69, 1)], [(74, 2), (0, 1)],
    [(76, 2), (79, 1)], [(84, 1), (83, 1), (81, 1)], [(81, 2), (77, 1)], [(74, 2), (0, 1)],
    [(79, 1), (77, 1), (76, 1)], [(74, 1), (71, 1), (74, 1)], [(72, 3)], [(0, 3)],
]
WHIRL_CHORDS = ["C", "G7", "C", "C", "F", "C", "D7", "G7", "C", "Am", "F", "Dm", "C", "G7", "C", "G7"]


def title_music():
    bars = len(WHIRL_CHORDS) * 3
    song = Song(156, bars * 3)
    for k, name in enumerate(WHIRL_CHORDS * 3):
        root, fifth, notes = CHORDS[name]
        at = k * 3
        song.add(tuba(root if k % 2 == 0 else fifth, .4), at, .46, -.1)
        song.add(DRUM, at, .2)
        for off in (1, 2):
            for n, note in enumerate(notes):
                song.add(squeeze(note, .2), at + off, .1, .3 - .25 * n)
        if k % 4 == 3:
            song.add(CLASH, at + 2, .05, .35)
    song.tune(0, WHIRL, squeeze, .15, .15)
    song.tune(48, WHIRL, clarinet, .15, -.2)
    song.tune(48, WHIRL, chime, .08, .3, 12)
    song.tune(96, WHIRL, cornet, .13, -.15)
    song.tune(96, WHIRL, squeeze, .07, .3, 12)
    save("music_title", drive(song.echoed(1, .16), 1.1), .55)


def stab(song, beat, chord, length, clash=False):
    for i, note in enumerate(chord):
        song.add(cornet(note, length * song.beat), beat, .16, (i - 1) * .4)
        song.add(squeeze(note, length * song.beat), beat, .08, (1 - i) * .4)
    song.add(tuba(chord[0] - 24, length * song.beat), beat, .4)
    song.add(DRUM, beat, .25)
    if clash:
        song.add(CLASH, beat, .14)


def jingle(name, bpm, notes, tail, peak=.6):
    song = Song(bpm, notes[-1][0] + tail)
    for beat, chord, length in notes:
        stab(song, beat, chord, length, length > 1.5)
    save(name, reverb(song.mix.mean(axis=1), .8, .16), peak)


if __name__ == "__main__":
    into("tea-tray-derby")
    knocks()
    sliding()
    people()
    play_music()
    title_music()
    jingle("finished", 150, [(0, (67, 72, 76), .3), (.5, (67, 72, 76), .3), (1, (69, 74, 77), .6),
                             (2, (71, 74, 79), 1.6)], 3)
    # It runs out of puff.
    jingle("short", 120, [(0, (63, 67, 70), .5), (.75, (62, 66, 69), .5), (1.5, (61, 65, 68), .5),
                          (2.25, (60, 64, 67), 1.7)], 3.5)
    jingle("jingle_win", 138, [(0, (67, 72, 76), .3), (.5, (67, 72, 76), .3), (1, (69, 72, 77), .8),
                               (2, (71, 74, 79), .8), (3, (72, 76, 79), .4), (3.5, (74, 77, 81), .4),
                               (4, (76, 79, 84), 1), (5.5, (71, 77, 79), .4), (6, (72, 76, 84), 2.6)], 5)
    jingle("jingle_lose", 104, [(0, (67, 72, 76), .7), (1, (66, 71, 75), .7), (2, (65, 70, 74), .7),
                                (3, (64, 69, 73), .7), (4, (57, 62, 65), .5), (4.5, (59, 62, 67), .5),
                                (5, (60, 64, 67), 2.2)], 5)
