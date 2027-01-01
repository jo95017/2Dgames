"""Synthesise every sound in Snail Trail. Needs numpy and ffmpeg.

    python3 tools/snail_trail_audio.py                # everything
    python3 tools/snail_trail_audio.py music_play     # only the sounds named

All sounds and tunes are original: a small cafe band in C, with an accordion, a clarinet and a
plucked bass, which takes an artist as seriously as he takes himself. Each order that the snail
carries out is a note on a scale of five, which fits whatever the band is playing. The accordion
comes from The Stamp Mystery; the clarinet, the blocks and the voices from Tile Palace.
"""

from functools import cache

import numpy as np

from stamp_mystery_audio import accordion
from synth import (RATE, Song, decay, drive, fade_out, in_turn, into, noise, pitch, reverb, save,
                   seconds, sweep)
from tile_palace_audio import AH, EE, EH, OH, OO, THUD, block, clarinet, laugh, pluck, voice


# --- instruments -------------------------------------------------------------

@cache
def bass(note, length=.5):
    """A double bass, plucked with a fat finger."""
    t = seconds(.8)
    f = pitch(note)
    wave = sum(np.sin(2 * np.pi * f * k * t) * np.exp(-t * (3.4 + 2.2 * k)) / k ** 1.1 for k in range(1, 9))
    finger = noise(.8, 120, 700) * np.exp(-t * 70) * .4
    return fade_out((wave + finger) * np.minimum(t / .004, 1), .1)


@cache
def brush(length=.13):
    """A wire brush on a small drum."""
    return fade_out(noise(length, 2500, 8000) * decay(length, 32, .008), .02)


def silence(length):
    return np.zeros(int(length * RATE))


def over(*parts):
    """Several sounds at once. Each part is (start in seconds, level, wave)."""
    mix = np.zeros(max(int(start * RATE) + wave.size for start, _, wave in parts))
    for start, level, wave in parts:
        begin = int(start * RATE)
        mix[begin:begin + wave.size] += level * wave
    return mix


# --- effects -----------------------------------------------------------------

def orders():
    """The notes that a list is made of, each of them a C. The game raises and lowers them."""
    save("forward", reverb(over((0, .8, accordion(60, .13)), (0, .5, pluck(72))), .25, .1), .46)
    save("left", reverb(over((0, .8, clarinet(60, .13)), (0, .35, block(420, .1))), .25, .1), .42)
    save("right", reverb(over((0, .8, clarinet(72, .12)), (0, .35, block(700, .1))), .25, .1), .42)
    wheel = in_turn([pluck(60), pluck(67), pluck(72), pluck(67)], .055)
    save("repeat", reverb(wheel, .3, .1), .42)


def effects():
    scratch = noise(.07, 1800, 7000) * decay(.07, 40, .006)
    save("write", in_turn([scratch, .8 * scratch, .7 * block(900, .07)], .045), .3)
    rubs = [noise(.11, 700, 3800) * np.hanning(int(.11 * RATE)) for _ in range(3)]
    save("rub", in_turn(rubs, .085), .34)
    # Non.
    save("refuse", reverb(over((0, .8, voice([210, 250, 150], [EE, OH, OO], .24, .2, .05)),
                               (0, .5, clarinet(46, .16))), .2, .08), .46)
    clack = in_turn([block(330, .13), block(260, .14) + .6 * THUD[:int(.14 * RATE)]], .1)
    save("easel", reverb(over((0, .8, clack), (.24, .3, pluck(67)), (.33, .3, pluck(72))), .3, .1), .42)
    flourish = in_turn([accordion(n, .09) for n in (67, 71, 72, 76)] + [accordion(79, .3)], .075)
    save("setoff", reverb(over((0, .8, flourish), (.3, .6, bass(48))), .4, .12), .46)

    gasp = voice([420, 760, 380], [OH, AH, OO], .36, .05, .12)
    slip = sweep(.5, 880, 260, .7) * np.hanning(int(.5 * RATE)) ** .5
    save("strayed", reverb(over((0, .7, gasp), (.12, .35, slip)), .3, .12), .46)
    # The band loses heart, one note at a time.
    sad = in_turn([clarinet(64, .26), clarinet(63, .26), clarinet(62, .26), clarinet(61, .8)], .3)
    wilt = 1 - .2 * np.linspace(0, 1, sad.size) + .1 * np.sin(2 * np.pi * 5 * seconds(sad.size / RATE)[:sad.size])
    save("wrong", reverb(over((0, .8, sad * wilt), (.9, .6, bass(37)), (.9, .3, accordion(49, .7))), .4, .14), .5)
    save("unfinished", reverb(over((0, .7, accordion(67, .16)), (.2, .7, accordion(69, .16)),
                                   (.4, .8, accordion(71, .5)), (.75, .5, voice([260, 250, 420], [OO, OO, EE], .3))),
                              .4, .12), .46)

    nail = block(1_250, .08) + .5 * block(620, .08)
    save("hang", reverb(in_turn([.6 * nail, .7 * nail, nail], .11), .25, .1), .42)
    bite = noise(.16, 900, 6500) * np.repeat(np.random.default_rng(5).random(int(.16 * RATE) // 180 + 1), 180)[:int(.16 * RATE)]
    bite *= decay(.16, 12, .004)
    hum = voice([180, 215, 190], [OO, OO, OO], .24, .1, .02)
    save("munch", reverb(over((0, .9, bite), (.11, .6, bite[::-1]), (.2, .5, hum)), .2, .06), .5)
    rumble = voice([105, 128, 92, 82], [OH, AH, OH, OO], .46, .55, .1)
    pardon = voice([330, 440], [OH, EE], .16, 0, .05)
    save("burp", reverb(in_turn([drive(rumble, 1.6), .5 * pardon], .56), .3, .1), .5)
    squeaks = [(0, .6, voice([700, 1150, 900], [OO, AH, AH], .4, .04, .1)),
               (.05, .5, voice([820, 1300, 1000], [EE, EE, AH], .42, .04, .1)),
               (.1, .4, voice([610, 980, 700], [OH, AH, OH], .4, .04, .1))]
    save("gasp", reverb(over(*squeaks), .35, .14), .46)

    save("ui_move", block(700, .09), .3)
    save("ui_select", in_turn([accordion(67, .07), .9 * accordion(72, .14)], .08), .4)


def rewards():
    """Ta-da, from the whole band, and then the garden applauds."""
    song = Song(200, 12)
    for beat, chord, length in ((0, (60, 64, 67), .4), (.67, (60, 64, 67), .25), (1, (65, 69, 72), .9),
                                (2, (67, 71, 74), .9), (3, (67, 72, 76), 3.6)):
        for k, note in enumerate(chord):
            song.add(accordion(note, length * song.beat), beat, .2, .3 * (k - 1))
        song.add(clarinet(chord[-1] + 12, length * song.beat), beat, .26, -.2)
        song.add(bass(chord[0] - 24 if beat else 48), beat, .7)
        song.add(brush(), beat, .25)
    for k, note in enumerate((72, 76, 79, 84, 88)):
        song.add(pluck(note), 3.2 + .22 * k, .3, .2)
    save("tada", reverb(song.mix.mean(axis=1), .6, .16), .7)

    dice = np.random.default_rng(3)
    crowd = silence(1.9)
    for k in range(90):
        start = int(1.6 * dice.random() ** .8 * RATE)
        clap = noise(.05, 900 + 900 * dice.random(), 5200) * decay(.05, 75, .001)
        crowd[start:start + clap.size] += clap * (.2 + .4 * dice.random())
    for k in range(5):
        low = 480 + 420 * dice.random()
        cry = voice([low, low * 1.5, low * 1.2], [EE, AH, AH], .4, .02, .08)
        start = int(.6 * dice.random() * RATE)
        crowd[start:start + cry.size] += .4 * cry
    giggle = laugh(880, .96, 5, EH, .1, .08)
    crowd[int(.9 * RATE):int(.9 * RATE) + giggle.size] += .4 * giggle
    save("cheer", reverb(fade_out(crowd, .15), .4, .14), .42)


# --- music -------------------------------------------------------------------

# A bass note, the one it swings to, and a chord for the accordion.
CHORDS = {
    "C": (36, 43, (60, 64, 67)), "Am": (45, 40, (60, 64, 69)), "Dm": (38, 45, (62, 65, 69)),
    "G7": (43, 38, (59, 62, 65)), "F": (41, 36, (60, 65, 69)), "E7": (40, 47, (59, 62, 68)),
    "A7": (45, 40, (61, 64, 67)), "Em": (40, 47, (59, 64, 67)), "D7": (38, 45, (60, 62, 66)),
}

# Original tunes, in four-four. Each inner list is one bar of (note, beats).
STROLL = [
    [(67, 1), (69, .5), (67, .5), (64, 1), (0, 1)], [(67, 1), (69, .5), (72, .5), (71, 1), (69, 1)],
    [(65, 1), (67, .5), (65, .5), (62, 1), (0, 1)], [(65, .5), (67, .5), (69, .5), (71, .5), (74, 1), (71, 1)],
    [(72, 1), (71, .5), (69, .5), (67, 1), (64, 1)], [(61, .5), (64, .5), (67, 1), (69, 1), (67, 1)],
    [(65, .5), (64, .5), (62, 1), (71, .5), (69, .5), (67, 1)], [(72, 1.5), (67, .5), (72, 1), (0, 1)],
]
STROLL_CHORDS = ["C", "C", "Dm", "G7", "C", "A7", "G7", "C"]
# He holds his brush to his forehead.
SUFFER = [
    [(76, 2), (75, .5), (76, .5), (72, 1)], [(69, 3), (0, 1)], [(74, 2), (73, .5), (74, .5), (69, 1)], [(65, 3), (0, 1)],
    [(71, 1), (72, .5), (74, .5), (76, 1), (71, 1)], [(72, 1.5), (71, .5), (69, 2)], [(66, 1), (69, 1), (72, 1), (74, 1)], [(71, 2), (67, 1), (0, 1)],
]
SUFFER_CHORDS = ["Am", "Am", "Dm", "Dm", "E7", "Am", "D7", "G7"]
# On tiptoe past the lettuces.
TIPTOE = [
    [(60, .5), (0, .5), (64, .5), (0, .5), (67, .5), (0, .5), (64, .5), (0, .5)], [(69, .5), (0, .5), (67, .5), (0, .5), (64, 1), (0, 1)],
    [(62, .5), (0, .5), (65, .5), (0, .5), (69, .5), (0, .5), (65, .5), (0, .5)], [(71, .5), (0, .5), (69, .5), (0, .5), (67, 1), (0, 1)],
    [(65, .5), (0, .5), (69, .5), (0, .5), (72, 1), (69, 1)], [(64, .5), (0, .5), (67, .5), (0, .5), (72, 1), (67, 1)],
    [(62, .5), (64, .5), (65, .5), (66, .5), (67, 1), (71, 1)], [(72, .5), (0, 1.5), (60, .5), (0, 1.5)],
]
TIPTOE_CHORDS = ["C", "Am", "Dm", "G7", "F", "C", "G7", "C"]


def band(song, names, start, lively=1.0, chords=True):
    """Bass on one and three, and the accordion's short chords between."""
    for bar, name in enumerate(names):
        low, other, notes = CHORDS[name]
        at = start + bar * 4
        song.add(bass(low), at, .62 * lively, -.1)
        song.add(bass(other), at + 2, .5 * lively, -.1)
        for beat in (1, 3):
            song.add(brush(), at + beat, .07 * lively, .35)
            if chords:
                for k, note in enumerate(notes):
                    song.add(accordion(note, .13), at + beat, .05 * lively, .3 + .15 * k)
        song.add(brush(.07), at + 3.66, .04 * lively, .35)


def play_music():
    # Forty-eight bars before anything comes round, and room left for the snail's own notes.
    song = Song(104, 48 * 4)
    parts = [STROLL_CHORDS, TIPTOE_CHORDS, SUFFER_CHORDS, STROLL_CHORDS, TIPTOE_CHORDS, SUFFER_CHORDS]
    for k, names in enumerate(parts):
        band(song, names, k * 32, .85, k % 3 != 1)
    song.tune(0, STROLL, clarinet, .13, -.2)
    song.tune(32, TIPTOE, pluck, .24, .2)
    song.tune(64, SUFFER, accordion, .09, .15, -12)
    song.tune(96, STROLL, pluck, .24, .2)
    song.tune(128, TIPTOE, clarinet, .12, -.2, -12, .5)
    song.tune(160, SUFFER, clarinet, .12, -.15, -12)
    save("music_play", song.echoed(.5, .12), .48)


def title_music():
    song = Song(138, 32 * 4)
    for k, names in enumerate((STROLL_CHORDS, SUFFER_CHORDS, STROLL_CHORDS, TIPTOE_CHORDS)):
        band(song, names, k * 32, 1.15)
    song.tune(0, STROLL, accordion, .13, .15)
    song.tune(32, SUFFER, clarinet, .17, -.15)
    song.tune(64, STROLL, accordion, .12, .15)
    song.tune(64, STROLL, clarinet, .11, -.25, 12)
    song.tune(96, TIPTOE, pluck, .28, .2)
    song.tune(96, TIPTOE, clarinet, .12, -.2, 0, .5)
    save("music_title", song.echoed(.5, .13), .56)


def jingle(name, bpm, notes, tail):
    song = Song(bpm, notes[-1][0] + tail)
    for beat, chord, length in notes:
        for k, note in enumerate(chord):
            song.add(accordion(note, length * song.beat), beat, .15, (k - 1) * .35)
        song.add(clarinet(chord[-1] + 12, length * song.beat), beat, .18, -.2)
        song.add(bass(chord[0] - 24), beat, .6)
    save(name, reverb(song.mix.mean(axis=1), .8, .16), .6)


if __name__ == "__main__":
    into("snail-trail")
    orders()
    effects()
    rewards()
    play_music()
    title_music()
    jingle("jingle_win", 190, [(0, (60, 64, 67), .8), (1, (60, 64, 67), .4), (1.5, (62, 65, 69), .4),
                               (2, (64, 67, 72), .9), (3, (65, 69, 74), .9), (4, (67, 72, 76), 1.4),
                               (5.5, (67, 71, 74), .4), (6, (67, 72, 79), 4)], 8)
    # Too full to hold the last note up.
    jingle("jingle_lose", 130, [(0, (64, 67, 72), .8), (1, (63, 66, 71), .8), (2, (62, 65, 69), .8),
                                (3, (59, 62, 67), 1.2), (4.5, (55, 59, 65), .8), (5.5, (48, 55, 64), 2.6)], 6)
