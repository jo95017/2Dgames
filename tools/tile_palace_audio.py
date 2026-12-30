"""Synthesise every sound in Tile Palace. Needs numpy and ffmpeg.

    python3 tools/tile_palace_audio.py                # everything
    python3 tools/tile_palace_audio.py music_play     # only the sounds named

All sounds and tunes are original: a cheeky bassoon, plucked strings, a little clarinet and
wooden blocks, in F major. The people and animals have voices, but no words.
"""

from functools import cache

import numpy as np

from synth import (RATE, Song, decay, drive, fade_out, in_turn, into, noise, pitch, reverb, save,
                   seconds, sweep)


# --- instruments -------------------------------------------------------------

def reed(note, length, formants, breath, fall=.5):
    """Harmonics shaped by the hollows of a wooden pipe, with a tongued start."""
    length += .03
    t = seconds(length)
    f = pitch(note)
    wobble = 1 + .0045 * np.clip((t - .18) / .3, 0, 1) * np.sin(2 * np.pi * 5.4 * t)
    # Each note is scooped up to from a little below.
    glide = 1 - .022 * np.exp(-t * 45)
    phase = 2 * np.pi * np.cumsum(f * wobble * glide) / RATE
    wave = np.zeros(t.size)
    for k in range(1, 26):
        if f * k > 7000:
            break
        level = sum(g * np.exp(-((f * k - at) / wide) ** 2) for at, wide, g in formants)
        wave += (level + .05 / k) * np.sin(k * phase + .6 * k)
    puff = noise(length, 700, 3500) * np.exp(-t * 60) * breath
    shape = np.minimum(t / .014, 1) * np.minimum((length - t) / .035, 1) * np.exp(-t * fall)
    return (wave / np.abs(wave).max() + puff) * shape


@cache
def bassoon(note, length):
    return reed(note, length, ((480, 260, 1), (1150, 380, .42), (2300, 600, .12)), .12)


@cache
def clarinet(note, length):
    return .8 * reed(note, length, ((700, 420, 1), (1500, 500, .3)), .05, .3)


@cache
def pluck(note, length=.5):
    """A string plucked with a finger: a round start that is soon gone."""
    t = seconds(.75)
    f = pitch(note)
    wave = sum(np.sin(2 * np.pi * f * k * t * (1 + .0003 * k * k)) * np.exp(-t * (5 + 3.6 * k))
               * abs(np.sin(np.pi * k * .23)) / k ** .8 for k in range(1, 12) if f * k < 9000)
    thumb = noise(.75, 150, 900) * np.exp(-t * 90) * .5
    return fade_out((wave + thumb) * np.minimum(t / .003, 1), .1)


@cache
def bell(note, length=.5):
    t = seconds(1.3)
    f = pitch(note)
    wave = (np.sin(2 * np.pi * f * t) * np.exp(-t * 4)
            + .4 * np.sin(2 * np.pi * f * 2.76 * t) * np.exp(-t * 9)
            + .16 * np.sin(2 * np.pi * f * 5.4 * t) * np.exp(-t * 20))
    return fade_out(np.minimum(t / .002, 1) * wave, .1)


def block(f, length=.12):
    """A hollow piece of wood, struck."""
    t = seconds(length)
    wave = np.sin(2 * np.pi * f * t) * np.exp(-t * 42) + .5 * np.sin(2 * np.pi * f * 2.7 * t) * np.exp(-t * 75)
    return fade_out(wave + .3 * noise(length, 1000, 6000) * np.exp(-t * 190), .02)


TOCK, TICK = block(620), block(930, .09)
THUD = fade_out(sweep(.16, 105, 55, .5) * decay(.16, 20))


# --- voices ------------------------------------------------------------------

def voice(points, vowels, length, rough=0., breath=.04):
    """A voice that slides through pitches (Hz), with a mouth that slides through vowels.
    Each vowel is the pair of hollows that makes it."""
    t = seconds(length)
    place = np.linspace(0, 1, t.size)
    f = np.exp(np.interp(place, np.linspace(0, 1, len(points)), np.log(points)))
    f *= 1 + .012 * np.sin(2 * np.pi * 6 * t) + rough * np.sin(2 * np.pi * 34 * t)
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


def laugh(high, fall, count, vowel, gap, length):
    return in_turn([voice([high * fall ** k * 1.12, high * fall ** k * .86], [vowel, vowel], length,
                          breath=.2) * (1 - .07 * k) for k in range(count)], gap)


# --- effects -----------------------------------------------------------------

def slide(name, length, low, end):
    """A heavy tile over stone, then home against its neighbour with a clack."""
    grind = noise(length, low, low * 5, -.3) * np.hanning(int(length * RATE)) ** .45
    grit = noise(length, 2500, 7000) * (rough_steps(length) * .16)
    knock = np.zeros(int(.17 * RATE))
    for wave, level in ((block(end, .13), .95), (block(end * .52, .16), .8), (THUD, .8)):
        n = min(knock.size, wave.size)
        knock[:n] += wave[:n] * level
    save(name, reverb(fade_out(in_turn([.5 * grind + grit, knock], length * .86)), .22, .1), .6)


def rough_steps(length):
    n = int(length * RATE)
    grains = np.repeat(np.random.default_rng(int(length * 1e5)).random(n // 260 + 1), 260)[:n]
    return grains * np.hanning(n) ** .5


def effects():
    for k, (length, low, end) in enumerate(((.105, 210, 470), (.115, 240, 520),
                                            (.1, 190, 430), (.11, 260, 565))):
        slide(f"slide{k + 1}", length, low, end)
    save("stuck", fade_out(in_turn([block(240, .14) + .7 * THUD[:int(.14 * RATE)],
                                    .7 * block(215, .14)], .075)), .5)
    save("hint", reverb(in_turn([pluck(77), pluck(81), .8 * bell(89)], .085), .5, .16), .5)
    fanfare = in_turn([in_turn([.7 * bell(n), .8 * pluck(n)], 0) for n in (65, 69, 72, 77, 81, 84)], .062)
    drop = in_turn([1.6 * block(300, .2), .9 * THUD, .5 * block(420, .1)], .05)
    save("mended", reverb(in_turn([drop, fanfare], .26), 1.0, .22), .7)
    rng = np.random.default_rng(5)
    clatter = np.zeros(int(1.5 * RATE))
    for k in range(15):
        start = int((.55 + .055 * k + .03 * rng.random()) * RATE)
        knock = block(380 + 260 * rng.random(), .13) * (.45 + .4 * rng.random())
        clatter[start:start + knock.size] += knock
    save("tumble", reverb(fade_out(clatter), .3, .14), .5)

    # The trowel bends, and lets go of its plaster.
    t = seconds(.85)
    twang = np.sin(2 * np.pi * np.cumsum(150 + 75 * np.exp(-t * 3) * np.sin(2 * np.pi * 9 * t)
                                         + 90 * t) / RATE)
    save("boing", fade_out(drive(twang + .4 * np.sign(twang) * np.exp(-t * 6), 1.6)
                           * np.exp(-t * 3.6) * np.minimum(t / .004, 1), .1), .5)
    wet = noise(.4, 250, 2600) * decay(.4, 13) + .8 * sweep(.4, 260, 70, .5) * decay(.4, 15)
    plops = in_turn([fade_out(sweep(.07, 260 + 90 * k, 620 + 60 * k) * np.hanning(int(.07 * RATE)))
                     for k in range(3)], .11)
    save("splat", fade_out(in_turn([wet, .35 * plops], .2)), .62)
    save("tick", .8 * TICK, .3)
    save("ui_move", block(520), .32)
    save("ui_select", in_turn([pluck(72)[:int(.3 * RATE)], pluck(77)[:int(.35 * RATE)]], .07), .45)


def people():
    save("queen_gasp", reverb(voice([520, 930, 880], [OO, OH, OH], .42, breath=.25), .3, .1), .42)
    save("queen_glad", reverb(in_turn([voice([560, 700], [OO, OH], .16),
                                       voice([760, 980, 700], [OH, AH, OH], .5)], .17), .4, .14), .42)
    save("queen_laugh", reverb(in_turn([laugh(880, .93, 6, AH, .125, .1),
                                        laugh(980, .92, 5, AH, .12, .1)], .82), .4, .12), .42)
    save("mole_laugh", reverb(in_turn([laugh(270, .97, 5, EH, .14, .09),
                                       voice([180, 420], [EE, EE], .16, .06, .3),
                                       laugh(300, .95, 5, EH, .13, .09)], .6), .3, .08), .42)


def lives():
    """What each picture says as it comes to life."""
    t = seconds(1.15)
    neigh = voice([700, 1250, 1050, 800, 480], [EE, EH, EH, AH, OH], 1.15, .05, .12)
    neigh *= .62 + .38 * np.sin(2 * np.pi * 11.5 * t + 1)
    trot = in_turn([block(330, .11), block(270, .11), 0 * TICK, block(330, .11), block(270, .11)], .13)
    save("whinny", reverb(in_turn([neigh, .55 * trot], .95), .5, .14), .5)

    t = seconds(1.3)
    jelly = np.sin(2 * np.pi * np.cumsum(190 + 60 * np.sin(2 * np.pi * 5.5 * t) * np.exp(-t * 1.6)) / RATE)
    save("wobble", fade_out(in_turn([jelly * np.exp(-t * 2.4), .5 * bell(89), .4 * bell(93)], .5), .1), .45)

    t = seconds(1.9)
    gust = noise(1.9, 300, 1300) * np.hanning(t.size) + .3 * noise(1.9, 900, 3000) * np.hanning(t.size) ** 3
    gulls = in_turn([voice([1100, 1500, 1050], [EH, AH, EH], .24, .03) for _ in range(3)], .3)
    save("breeze", in_turn([gust, .26 * gulls], .5), .42)

    honk = [voice([330, 440, 350], [AH, EH, AH], .22, .1, .1), voice([350, 470, 330], [AH, EH, AH], .3, .1, .1)]
    save("honk", reverb(drive(in_turn(honk, .3), 2.2), .35, .12), .5)

    rng = np.random.default_rng(3)
    bath = np.zeros(int(1.9 * RATE))
    for k in range(22):
        length = .05 + .06 * rng.random()
        low = 320 + 700 * rng.random()
        pop = sweep(length, low, low * 1.9) * np.hanning(int(length * RATE)) * (.4 + .5 * rng.random())
        start = int(1.6 * rng.random() * RATE)
        bath[start:start + pop.size] += pop
    squeak = voice([900, 1500, 1000], [EE, EH, EE], .16, .08)
    save("bubbles", fade_out(in_turn([bath, .35 * squeak, .35 * squeak], .55), .1), .45)

    choir = [voice([low, low * 1.35, low * .92], [EE, AH, OO], .6, .015) for low in (520, 640, 430)]
    save("miaow", reverb(in_turn(choir, .36), .4, .14), .45)


# --- music -------------------------------------------------------------------

# A bass note, its fifth, and the notes that the strings pluck off the beat.
CHORDS = {
    "F": (41, 36, (60, 65, 69)), "Bb": (46, 41, (62, 65, 70)), "C": (36, 43, (60, 64, 70)),
    "Dm": (38, 45, (62, 65, 69)), "Gm": (43, 38, (62, 67, 70)), "Am": (45, 40, (60, 64, 69)),
    "G7": (43, 38, (59, 65, 67)), "D7": (38, 45, (60, 66, 69)), "Eb": (39, 46, (63, 67, 70)),
}

# Original tunes. Each inner list is one bar of (note, beats).
STRUT = [
    [(53, .5), (0, .5), (57, .5), (0, .5), (60, .75), (58, .25), (57, 1)],
    [(55, .5), (57, .5), (58, .5), (55, .5), (53, 1), (0, 1)],
    [(50, .5), (0, .5), (53, .5), (0, .5), (58, .75), (57, .25), (55, 1)],
    [(52, .5), (53, .5), (55, .5), (52, .5), (48, 1), (0, 1)],
    [(53, .5), (0, .5), (57, .5), (0, .5), (60, .75), (62, .25), (60, 1)],
    [(62, .5), (60, .5), (58, .5), (57, .5), (55, 1), (50, 1)],
    [(52, .5), (55, .5), (58, .5), (57, .5), (55, .5), (52, .5), (48, .5), (52, .5)],
    [(53, 1), (48, .5), (0, .5), (41, 1), (0, 1)],
]
STRUT_CHORDS = ["F", "F", "Bb", "C", "F", "Gm", "C", "F"]
PREEN = [
    [(77, 1.5), (76, .5), (74, 1), (69, 1)], [(72, 1.5), (70, .5), (69, 2)],
    [(70, 1), (74, 1), (79, 1.5), (77, .5)], [(76, 2), (72, 1), (0, 1)],
    [(77, 1.5), (76, .5), (74, 1), (81, 1)], [(79, 1), (77, .5), (76, .5), (74, 2)],
    [(70, .5), (72, .5), (74, .5), (76, .5), (79, 1), (76, 1)], [(77, 2), (0, 2)],
]
PREEN_CHORDS = ["Dm", "F", "Gm", "C", "Dm", "G7", "C", "F"]
PONDER = [
    [(69, 1), (0, .5), (67, .5), (65, 1), (0, 1)], [(67, 1), (0, .5), (65, .5), (63, 1), (0, 1)],
    [(65, 1), (0, .5), (63, .5), (62, 1), (65, 1)], [(64, 2), (0, 2)],
    [(69, 1), (0, .5), (70, .5), (72, 1), (0, 1)], [(70, 1), (0, .5), (69, .5), (67, 1), (0, 1)],
    [(65, .5), (67, .5), (69, .5), (70, .5), (67, 1), (64, 1)], [(65, 2), (0, 2)],
]
PONDER_CHORDS = ["F", "Eb", "Bb", "C", "Am", "Gm", "C", "F"]


def backing(song, names, start=0, knock=1.0, busy=True):
    for bar, name in enumerate(names):
        low, fifth, notes = CHORDS[name]
        at = start + bar * 4
        for off, note in ((0, low), (2, fifth)):
            song.add(pluck(note), at + off, .42, -.05)
        for off in (1, 3):
            for k, note in enumerate(notes):
                song.add(pluck(note), at + off + .012 * k, .15, .35 - .2 * k)
        if busy:
            # One string wanders about on its own.
            for k, off in enumerate((1.5, 2.5, 3.5)):
                song.add(pluck(notes[(bar + k) % 3] + 12), at + off, .09, -.45)
        song.add(TOCK, at + 1, .12 * knock, .3)
        song.add(TOCK, at + 3, .12 * knock, .3)
        if bar % 2:
            song.add(TICK, at + 3.5, .1 * knock, -.3)


def play_music():
    # Forty-eight bars go by before anything is heard twice, and the tune often rests.
    song = Song(92, 48 * 4)
    parts = [STRUT_CHORDS, PONDER_CHORDS, PREEN_CHORDS, STRUT_CHORDS, PONDER_CHORDS, PREEN_CHORDS]
    for k, names in enumerate(parts):
        backing(song, names, k * 32, .7, k % 3 != 1)
    song.tune(0, STRUT, bassoon, .2, -.12, short=.8)
    song.tune(32, PONDER, pluck, .22, .2)
    song.tune(64, PREEN, clarinet, .12, .15)
    song.tune(96, STRUT, pluck, .22, -.2, 12)
    song.tune(128, PONDER, bassoon, .17, -.12, -12, .8)
    song.tune(160, PREEN, bell, .1, .25)
    save("music_play", song.echoed(.5, .14), .5)


def title_music():
    song = Song(112, 32 * 4)
    for k, names in enumerate((STRUT_CHORDS, PREEN_CHORDS, STRUT_CHORDS, PONDER_CHORDS)):
        backing(song, names, k * 32, 1.2)
    song.tune(0, STRUT, bassoon, .24, -.12, short=.8)
    song.tune(32, PREEN, clarinet, .14, .15)
    song.tune(64, STRUT, bassoon, .22, -.12, short=.8)
    song.tune(64, STRUT, pluck, .18, .25, 24)
    song.tune(96, PONDER, clarinet, .13, .15)
    song.tune(96, PONDER, pluck, .15, -.2, 12)
    save("music_title", song.echoed(.5, .16), .56)


def jingle(name, bpm, notes, tail):
    song = Song(bpm, notes[-1][0] + tail)
    for beat, chord, length in notes:
        for i, note in enumerate(chord):
            song.add(clarinet(note, length * song.beat), beat, .13, (i - 1) * .4)
            song.add(pluck(note + 12), beat, .2, (1 - i) * .4)
        song.add(bassoon(chord[0] - 12, length * song.beat), beat, .24)
    save(name, reverb(song.mix.mean(axis=1), 1.0, .18), .6)


if __name__ == "__main__":
    into("tile-palace")
    effects()
    people()
    lives()
    play_music()
    title_music()
    jingle("jingle_win", 132, [(0, (65, 69, 72), .4), (.5, (65, 69, 72), .4), (1, (70, 74, 77), .8),
                               (2, (72, 76, 79), .8), (3, (70, 74, 77), .4), (3.5, (72, 76, 79), .4),
                               (4, (69, 72, 77), 3)], 6)
    # It trips down the stairs, and lands on its feet.
    jingle("jingle_lose", 116, [(0, (65, 69, 72), .5), (.75, (64, 68, 71), .5), (1.5, (63, 67, 70), .5),
                                (2.25, (62, 66, 69), 1.2), (4, (58, 62, 67), .4), (4.5, (60, 64, 70), .4),
                                (5, (53, 60, 65), 2)], 5)
