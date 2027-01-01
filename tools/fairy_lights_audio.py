"""Synthesise every sound in Fairy Lights. Needs numpy and ffmpeg.

    python3 tools/fairy_lights_audio.py                # everything
    python3 tools/fairy_lights_audio.py music_play     # only the sounds named

All sounds and tunes are original: a midsummer dance in six-eight time, in D major, for plucked
strings, a glockenspiel and a small clarinet. The instruments come from Tile Palace. What the
wires play is on a scale of five notes, which fits whatever the music is doing.
"""

from functools import cache

import numpy as np

from synth import (RATE, Song, decay, drive, fade_out, in_turn, into, noise, pitch, reverb, save,
                   seconds, sweep)
from tile_palace_audio import AH, EE, EH, OH, OO, THUD, block, clarinet, laugh, pluck, voice


# --- instruments -------------------------------------------------------------

@cache
def glock(note, length=.5):
    """A small steel bar, struck with a soft beater."""
    t = seconds(1.5)
    f = pitch(note)
    wave = (np.sin(2 * np.pi * f * t) * np.exp(-t * 3.4)
            + .22 * np.sin(2 * np.pi * f * 2.76 * t) * np.exp(-t * 11)
            + .07 * np.sin(2 * np.pi * f * 5.4 * t) * np.exp(-t * 26))
    return fade_out(np.minimum(t / .003, 1) * wave, .2)


@cache
def string(note, length=.5):
    """A longer string than `pluck`, for the harp-like chords under the tune."""
    t = seconds(1.5)
    f = pitch(note)
    wave = sum(np.sin(2 * np.pi * f * k * t * (1 + .0002 * k * k)) * np.exp(-t * (2.2 + 1.9 * k))
               * abs(np.sin(np.pi * k * .31)) / k ** 1.1 for k in range(1, 10) if f * k < 8000)
    return fade_out(wave * np.minimum(t / .004, 1), .2)


def frame_drum(length=.25, low=92):
    skin = sweep(length, low * 1.5, low, .4) * decay(length, 15)
    return fade_out(skin + .12 * noise(length, 500, 3000) * decay(length, 60), .04)


DRUM, SHAKE = frame_drum(), fade_out(noise(.09, 4000, 9000) * decay(.09, 50, .012), .02)


# --- effects -----------------------------------------------------------------

def effects():
    # One note, which the game plays higher as more wires light.
    chime = in_turn([.8 * pluck(74), .75 * glock(86), .3 * glock(93)], .03)
    save("wake", reverb(chime, .7, .16), .5)
    sigh = .8 * pluck(62) + .16 * voice([420, 300], [OO, OO], .75, breath=.02)[:pluck(62).size]
    save("doze", reverb(fade_out(sigh, .2), .4, .1), .42)

    save("choose", in_turn([block(900, .07), .4 * pluck(81)[:int(.2 * RATE)]], .01), .34)
    whee = voice([620, 980, 900], [OO, EE, EE], .26, .03, .06)
    flutter = noise(.3, 900, 4000) * (.5 + .5 * np.sin(2 * np.pi * 34 * seconds(.3))) * np.hanning(int(.3 * RATE))
    save("whee", reverb(in_turn([.7 * whee, .3 * flutter], .02), .25, .1), .4)
    save("settle", reverb(in_turn([block(430, .14) + .5 * THUD[:int(.14 * RATE)], .5 * pluck(69)], .03), .25, .1), .45)

    # An old gentleman who has been here since before you were born.
    grumble = [voice([190, 250, 170], [OH, AH, OO], .2, .25, .12), voice([150, 205, 140, 120], [EH, OH, OH, OO], .34, .3, .12)]
    save("harrumph", reverb(in_turn([.5 * block(300, .1), *grumble], .16), .25, .08), .46)
    save("hint", reverb(in_turn([glock(81), glock(86), .9 * glock(90)], .1), .7, .2), .42)

    # Lamps rattle out of their box.
    clatter = np.zeros(int(1.3 * RATE))
    dice = np.random.default_rng(11)
    for k in range(16):
        start = int((.3 + .05 * k + .03 * dice.random()) * RATE)
        knock = .7 * block(620 + 500 * dice.random(), .09)
        knock = in_turn([knock, .22 * glock(int(dice.choice([86, 88, 90, 93, 95])))[:int(.12 * RATE)]], .005)
        clatter[start:start + knock.size] += knock * (.5 + .4 * dice.random())
    yelp = voice([480, 860, 520], [OO, AH, OH], .3, .05, .1)
    clatter[:yelp.size] += .45 * yelp
    save("tumble", reverb(fade_out(clatter, .1), .4, .14), .45)

    t = seconds(.5)
    zap = np.sign(np.sin(2 * np.pi * 96 * t)) * noise(.5, 700, 6000) * decay(.5, 7)
    pop = sweep(.5, 420, 50, .35) * decay(.5, 11) + .7 * noise(.5, 120, 2400) * decay(.5, 17)
    fizzle = .3 * noise(.9, 2500, 8000) * np.linspace(1, 0, int(.9 * RATE)) ** 2
    save("bang", reverb(drive(in_turn([.55 * zap + pop, fizzle], .12), 1.5), .6, .16), .62)
    hack = [voice([330, 210], [EH, AH], .13, .3, .5), voice([310, 200], [EH, AH], .12, .3, .5),
            voice([300, 420, 260], [EH, EE, OH], .3, .12, .25)]
    save("cough", reverb(in_turn(hack, .2), .3, .1), .42)

    save("ui_move", block(700, .09), .3)
    save("ui_select", in_turn([pluck(74)[:int(.3 * RATE)], .7 * glock(81)[:int(.5 * RATE)]], .07), .42)


def rewards():
    """A village lights: a run up the strings, and then eight bars of a dance in four seconds."""
    song = Song(360, 24)
    for k, note in enumerate((50, 57, 62, 66, 69, 74, 78, 81, 86)):
        song.add(string(note), k * .33, .4, (k % 3 - 1) * .3)
    for beat, chord in ((3, (62, 66, 69)), (6, (62, 66, 69)), (9, (64, 69, 73)), (12, (62, 66, 71)),
                        (15, (62, 66, 69)), (18, (62, 66, 69, 74))):
        song.add(string(chord[0] - 12), beat, .5)
        song.add(DRUM, beat, .4)
        for k, note in enumerate(chord):
            song.add(pluck(note + 12), beat + .06 * k, .28, .4 - .3 * k)
            song.add(pluck(note), beat + 2, .18, .3 * k - .4)
        song.add(SHAKE, beat + 2, .14, .3)
    for beat, note in ((3, 78), (5, 81), (6, 86), (8, 83), (9, 81), (11, 78), (12, 78), (13, 81), (14, 83),
                       (15, 81), (17, 88), (18, 90), (18.15, 86)):
        song.add(glock(note), beat, .36, .15)
        song.add(clarinet(note - 12, .3), beat, .13, -.15)
    save("alight", reverb(song.mix.mean(axis=1), 1.1, .2), .74)

    creak = [fade_out(sweep(.11, 300 + 60 * k, 520 + 70 * k) * decay(.11, 14, .02)) for k in range(3)]
    knocks = [block(360 + 70 * k, .12) for k in range(4)]
    save("doors", reverb(in_turn([x for pair in zip(knocks, creak) for x in pair] + [knocks[3]], .075), .3, .12), .42)

    crowd = np.zeros(int(2.0 * RATE))
    dice = np.random.default_rng(4)
    for k in range(13):
        low = 430 + 520 * dice.random()
        cry = voice([low, low * 1.5, low * 1.25], [EE, AH, AH], .38 + .25 * dice.random(), .02, .08)
        start = int(.55 * dice.random() * RATE)
        crowd[start:start + cry.size] += cry * (.3 + .4 * dice.random())
    giggle = laugh(900, .96, 6, EE, .1, .08)
    start = int(.9 * RATE)
    crowd[start:start + giggle.size] += .5 * giggle
    save("cheer", reverb(fade_out(crowd, .1), .6, .2), .42)


# --- music -------------------------------------------------------------------

# A bass note and its chord. A beat here is a quaver, and there are six to a bar.
CHORDS = {
    "D": (50, (62, 66, 69)), "G": (43, (62, 67, 71)), "A": (45, (61, 64, 69)), "Bm": (47, (62, 66, 71)),
    "Em": (52, (64, 67, 71)), "F#m": (42, (61, 66, 69)), "E7": (40, (62, 64, 68)), "C": (48, (60, 64, 67)),
}

# Original tunes. Each inner list is one bar of (note, beats).
RING = [
    [(74, 2), (76, 1), (78, 2), (74, 1)], [(81, 3), (78, 2), (76, 1)],
    [(74, 2), (71, 1), (74, 2), (76, 1)], [(73, 3), (69, 3)],
    [(71, 2), (74, 1), (79, 2), (78, 1)], [(76, 2), (74, 1), (73, 2), (71, 1)],
    [(69, 1), (71, 1), (73, 1), (76, 2), (73, 1)], [(74, 4), (0, 2)],
]
RING_CHORDS = ["D", "D", "G", "A", "G", "Em", "A", "D"]
MOTHS = [
    [(78, 3), (77, 3)], [(78, 1), (81, 2), (83, 3)], [(81, 3), (79, 3)], [(78, 5), (0, 1)],
    [(76, 3), (75, 3)], [(76, 1), (79, 2), (83, 3)], [(81, 2), (79, 1), (76, 2), (73, 1)], [(74, 5), (0, 1)],
]
MOTHS_CHORDS = ["Bm", "G", "Em", "D", "Em", "G", "A", "D"]
DEW = [
    [(86, 1), (0, 2), (81, 1), (0, 2)], [(83, 1), (0, 2), (78, 1), (0, 2)], [(79, 1), (0, 1), (78, 1), (76, 1), (0, 2)], [(81, 2), (0, 4)],
    [(84, 1), (0, 2), (79, 1), (0, 2)], [(83, 1), (0, 2), (79, 1), (0, 2)], [(78, 1), (76, 1), (74, 1), (73, 1), (0, 2)], [(74, 2), (0, 4)],
]
DEW_CHORDS = ["D", "Bm", "Em", "A", "C", "G", "A", "D"]


def backing(song, names, start, lively=1.0, drum=True):
    for bar, name in enumerate(names):
        low, notes = CHORDS[name]
        at = start + bar * 6
        song.add(string(low), at, .5, -.1)
        song.add(string(low + (12 if bar % 2 else 7)), at + 3, .3, -.1)
        # The harp goes up and comes down again.
        for k, note in enumerate((notes[0], notes[1], notes[2], notes[0] + 12, notes[2], notes[1])):
            song.add(string(note), at + k, .15 * lively if k % 3 else .2 * lively, .45 - .15 * k)
        if drum:
            song.add(DRUM, at, .17 * lively)
            song.add(DRUM, at + 3, .09 * lively)
            for k in (2, 5):
                song.add(SHAKE, at + k, .05 * lively, .4)


def play_music():
    # Forty-eight bars go by before anything is heard twice, and the tune often rests.
    song = Song(176, 48 * 6)
    parts = [RING_CHORDS, DEW_CHORDS, MOTHS_CHORDS, RING_CHORDS, DEW_CHORDS, MOTHS_CHORDS]
    for k, names in enumerate(parts):
        backing(song, names, k * 48, .8, k % 3 != 1)
    song.tune(0, RING, pluck, .26, -.15)
    song.tune(48, DEW, glock, .09, .25)
    song.tune(96, MOTHS, clarinet, .11, .12, -12)
    song.tune(144, RING, clarinet, .11, -.12)
    song.tune(192, DEW, pluck, .2, .2)
    song.tune(240, MOTHS, pluck, .22, -.2, -12)
    song.tune(240, MOTHS, glock, .05, .3)
    save("music_play", song.echoed(1, .16), .5)


def title_music():
    song = Song(232, 32 * 6)
    for k, names in enumerate((RING_CHORDS, MOTHS_CHORDS, RING_CHORDS, DEW_CHORDS)):
        backing(song, names, k * 48, 1.25)
    song.tune(0, RING, pluck, .28, -.15)
    song.tune(0, RING, glock, .07, .25)
    song.tune(48, MOTHS, clarinet, .15, .1)
    song.tune(96, RING, clarinet, .14, -.1)
    song.tune(96, RING, pluck, .2, .2, 12)
    song.tune(144, DEW, glock, .11, .2)
    song.tune(144, DEW, pluck, .2, -.2, -12)
    save("music_title", song.echoed(1, .17), .56)


def jingle(name, bpm, notes, tail):
    song = Song(bpm, notes[-1][0] + tail)
    for beat, chord, length in notes:
        for i, note in enumerate(chord):
            song.add(clarinet(note, length * song.beat), beat, .11, (i - 1) * .4)
            song.add(pluck(note + 12), beat + .04 * i, .22, (1 - i) * .4)
        song.add(glock(chord[-1] + 12), beat, .15)
        song.add(string(chord[0] - 12), beat, .4)
    save(name, reverb(song.mix.mean(axis=1), 1.0, .18), .6)


if __name__ == "__main__":
    into("fairy-lights")
    effects()
    rewards()
    play_music()
    title_music()
    jingle("jingle_win", 250, [(0, (62, 66, 69), 1.6), (2, (64, 69, 73), .8), (3, (66, 69, 74), 1.6),
                               (5, (67, 71, 76), .8), (6, (69, 74, 78), 1.6), (8, (67, 73, 76), .8),
                               (9, (66, 74, 81), 5)], 9)
    # The dance runs down, like a toy that wants winding.
    jingle("jingle_lose", 210, [(0, (66, 69, 74), 1.5), (2, (64, 69, 73), .8), (3.2, (62, 66, 71), 1.6),
                                (5.6, (59, 64, 67), 1.8), (8.2, (57, 61, 64), 2), (11.4, (50, 57, 66), 4)], 8)
