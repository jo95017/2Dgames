"""Synthesise every sound in Picnic Chess. Needs numpy and ffmpeg.

    python3 tools/picnic_chess_audio.py                # everything
    python3 tools/picnic_chess_audio.py music_play     # only the sounds named

All sounds and tunes are original: a village band in B flat, with a bassoon that has eaten too
much, a tuba, a cornet and a wooden block. Each kind of piece has a voice of its own but no words.
The game lowers the voices a little for the barbarians. The bassoon, the blocks and the voices come
from Tile Palace, and the brass from Tea Tray Derby.
"""

from functools import cache

import numpy as np

from synth import (RATE, Song, decay, drive, fade_out, in_turn, into, noise, pitch, reverb, save,
                   seconds, sweep)
from tea_tray_derby_audio import cornet, tuba
from tile_palace_audio import AH, EE, EH, OH, OO, THUD, bassoon, block, laugh, pluck, voice


def over(*parts):
    """Several sounds at once. Each part is (start in seconds, level, wave)."""
    mix = np.zeros(max(int(start * RATE) + wave.size for start, _, wave in parts))
    for start, level, wave in parts:
        begin = int(start * RATE)
        mix[begin:begin + wave.size] += level * wave
    return mix


@cache
def brush(length=.12):
    return fade_out(noise(length, 2500, 8000) * decay(length, 34, .008), .02)


def rasp(low, high, length, flutter=32):
    """Air through loose lips."""
    t = seconds(length)
    buzz = drive(sweep(length, low, high) * (1 + .7 * np.sin(2 * np.pi * flutter * t)), 2.4)
    return buzz * np.minimum(t / .01, 1) * np.minimum((length - t) / .05, 1)


# --- the pieces --------------------------------------------------------------

def voices():
    """What each says when it is picked up."""
    save("pawn", reverb(voice([620, 940], [OO, EE], .15, 0, .05), .15, .06), .42)
    # The rider, and then the horse, who disagrees.
    neigh = voice([760, 1020, 900, 640, 520], [EE, EH, EE, EH, AH], .5, .5, .12)
    save("knight", reverb(neigh, .2, .08), .42)
    save("bishop", reverb(voice([190, 185, 250], [OH, OO, OO], .46, .02, .02), .9, .3), .46)
    save("rook", reverb(drive(voice([105, 88], [OH, OH], .3, .3, .05), 1.5), .25, .1), .5)
    save("queen", reverb(voice([520, 660, 600, 780], [OO, OO, AH, AH], .4, .01, .02), .4, .14), .42)
    save("king", reverb(in_turn([voice([165, 130], [AH, OH], .13, .2, .06), voice([150, 180, 140], [EH, AH, OH], .28, .1, .04)], .17),
                        .3, .1), .48)


def going():
    """How each of them goes. Each takes as long as a move does, which is .4 s."""
    save("go_pawn", over((.02, .7, bassoon(58, .1)), (.2, .9, bassoon(62, .12)), (.18, .3, block(700)), (.38, .4, block(560))), .44)
    gallop = [(.0, .5, block(420)), (.07, .6, block(520)), (.34, 1, block(300, .16)), (.35, .8, THUD)]
    save("go_knight", over(*gallop, (.05, .35, sweep(.3, 300, 900) * np.hanning(int(.3 * RATE)))), .5)
    glide = bassoon(53, .36) * np.hanning(bassoon(53, .36).size) ** .4
    save("go_bishop", reverb(over((0, .8, glide), (.06, .5, cornet(65, .28))), .4, .14), .4)
    grind = noise(.36, 120, 900, -.3) * np.linspace(.2, 1, int(.36 * RATE)) ** 1.5
    save("go_rook", over((0, .5, grind), (.36, 1, THUD), (.36, .7, block(190, .18))), .52)
    save("go_queen", reverb(in_turn([pluck(n) for n in (65, 70, 74, 77, 82)], .07), .35, .12), .42)
    save("go_king", over((.0, .7, tuba(41, .12)), (.14, .7, tuba(46, .12)), (.28, .9, tuba(41, .16)), (.13, .2, brush()), (.27, .2, brush())), .5)


# --- effects -----------------------------------------------------------------

def effects():
    save("point", block(820, .07), .26)
    save("settle", over((0, .6, block(360, .1)), (.03, .5, THUD)), .34)
    save("nobody", in_turn([block(300, .1), .8 * block(250, .1)], .09), .34)
    # Uh-uh.
    save("refuse", reverb(in_turn([bassoon(50, .11), bassoon(46, .24)], .15), .2, .08), .46)
    gasp = voice([380, 700, 660], [OO, AH, AH], .3, .03, .16)
    save("warn", reverb(over((0, .8, gasp), (.3, .5, cornet(66, .12)), (.46, .6, cornet(65, .34)), (.3, .4, bassoon(48, .5))), .35, .12), .5)
    whistle = sweep(.5, 620, 1500, .7) * np.hanning(int(.5 * RATE)) ** .6
    whee = voice([520, 900, 1250, 1100], [OO, EE, EE, EE], .55, .02, .05)
    save("whee", reverb(over((.2, .35, whistle), (.24, .8, whee), (.22, .5, block(480))), .3, .1), .46)
    crunches = [noise(.08, 900, 6000) * decay(.08, 34, .004) for _ in range(3)]
    hum = voice([180, 230, 190], [OO, OO, OO], .24, .08, .02)
    save("munch", reverb(over((0, .7, in_turn(crunches, .11)), (.36, .6, hum)), .2, .06), .42)
    save("castle", reverb(over((.05, .5, tuba(34, .2)), (.25, .6, tuba(41, .2)), (.4, .5, cornet(70, .3)), (.4, .5, block(260, .2)), (.4, .7, THUD)), .3, .1), .5)
    save("choosing", reverb(in_turn([pluck(65), pluck(69), pluck(72), pluck(75)], .11), .4, .14), .42)
    fanfare = in_turn([cornet(n, .1) for n in (65, 70, 74)] + [cornet(77, .5)], .1)
    save("promote", reverb(over((0, .8, fanfare), (.3, .7, tuba(46, .5)), (.3, .4, cornet(74, .5))), .5, .14), .5)
    save("check", reverb(over((0, .7, cornet(62, .1)), (.12, .7, cornet(62, .1)), (.24, .9, cornet(67, .36)), (.24, .7, tuba(43, .4)),
                              (.24, .5, cornet(70, .36))), .4, .12), .52)
    save("rewind", reverb(in_turn([.8 * bassoon(n, .06) for n in (62, 60, 58, 57, 55, 53)], .055), .2, .08), .42)
    save("no_more", reverb(rasp(150, 92, .36), .2, .06), .2)
    save("gather", reverb(in_turn([.5 * block(f, .1) for f in (420, 500, 460, 560, 520, 640, 600, 760)], .085), .3, .1), .36)
    save("stage", reverb(over((0, .8, in_turn([cornet(n, .12) for n in (70, 74, 77)] + [cornet(82, .5)], .12)), (.36, .7, tuba(46, .5)),
                              (.5, .35, laugh(760, .97, 4, EH, .1, .08))), .5, .14), .5)
    save("again", reverb(in_turn([bassoon(58, .16), bassoon(57, .16), bassoon(53, .36)], .18), .3, .1), .44)
    thump = over((0, 1, THUD), (0, .7, block(130, .3)))
    save("mate", reverb(over((0, .7, in_turn([cornet(n, .1) for n in (65, 65, 65)] + [cornet(70, .8)], .13)), (.39, .6, cornet(74, .8)),
                             (.39, .8, tuba(34, .9)), (.95, .8, thump)), .6, .16), .58)
    save("drawn", reverb(over((0, .7, bassoon(58, .3)), (.34, .7, bassoon(61, .3)), (.68, .7, bassoon(58, .3)), (1.02, .8, bassoon(57, .7)),
                              (1.02, .5, tuba(41, .7)), (1.3, .5, voice([260, 300, 220], [OH, OH, OO], .5, 0, .06))), .5, .14), .5)
    save("ui_move", block(700, .09), .3)
    save("ui_select", in_turn([bassoon(58, .07), .9 * bassoon(65, .14)], .08), .4)


# --- music -------------------------------------------------------------------

# A bass note, the one it swings to, and a chord.
CHORDS = {
    "Bb": (34, 41, (58, 62, 65)), "Gm": (43, 38, (58, 62, 67)), "Eb": (39, 34, (58, 63, 67)),
    "F7": (41, 36, (57, 60, 63)), "Cm": (36, 43, (60, 63, 67)), "D7": (38, 45, (57, 60, 66)),
    "G7": (43, 38, (59, 62, 65)), "C7": (36, 43, (58, 60, 64)),
}

# Original tunes, in four-four. Each inner list is one bar of (note, beats).
# Somebody very full, going back for more.
WADDLE = [
    [(46, 1), (50, .5), (53, .5), (58, 1), (53, 1)], [(55, .5), (53, .5), (51, .5), (50, .5), (48, 1), (0, 1)],
    [(48, 1), (51, .5), (55, .5), (60, 1), (55, 1)], [(57, .5), (55, .5), (53, .5), (51, .5), (53, 1), (0, 1)],
    [(58, 1), (57, .5), (58, .5), (62, 1), (58, 1)], [(55, .5), (57, .5), (58, 1), (55, 1), (0, 1)],
    [(53, .5), (55, .5), (53, .5), (51, .5), (48, 1), (45, 1)], [(46, 1), (0, .5), (41, .5), (46, 1), (0, 1)],
]
WADDLE_CHORDS = ["Bb", "Cm", "Cm", "F7", "Bb", "Eb", "F7", "Bb"]
# Nobody is looking at the last slice.
CREEP = [
    [(55, .5), (0, .5), (58, .5), (0, .5), (57, .5), (0, .5), (54, .5), (0, .5)], [(55, 1), (0, 1), (50, 1), (0, 1)],
    [(51, .5), (0, .5), (55, .5), (0, .5), (53, .5), (0, .5), (50, .5), (0, .5)], [(51, 1), (0, 1), (46, 1), (0, 1)],
    [(48, .5), (50, .5), (51, 1), (55, 1), (51, 1)], [(50, .5), (51, .5), (53, 1), (58, 1), (0, 1)],
    [(57, 1), (55, .5), (54, .5), (57, 1), (60, 1)], [(55, 1), (0, 1), (43, 1), (0, 1)],
]
CREEP_CHORDS = ["Gm", "Gm", "Eb", "Eb", "Cm", "Bb", "D7", "Gm"]
# The speech before the pudding.
SPEECH = [
    [(65, 1.5), (67, .5), (65, 1), (62, 1)], [(63, 1.5), (65, .5), (67, 2)], [(69, 1), (67, .5), (65, .5), (63, 1), (60, 1)], [(62, 3), (0, 1)],
    [(70, 1.5), (69, .5), (67, 1), (65, 1)], [(67, 1), (64, 1), (67, 1), (70, 1)], [(69, 1), (67, .5), (65, .5), (63, .5), (60, .5), (57, 1)], [(58, 3), (0, 1)],
]
SPEECH_CHORDS = ["Bb", "Eb", "F7", "Bb", "Gm", "C7", "F7", "Bb"]


def band(song, names, start, lively=1.0, chords=True):
    """The tuba on one and three, and short chords between."""
    for bar, name in enumerate(names):
        low, other, notes = CHORDS[name]
        at = start + bar * 4
        song.add(tuba(low, .3), at, .42 * lively, -.15)
        song.add(tuba(other, .3), at + 2, .34 * lively, -.15)
        for beat in (1, 3):
            song.add(block(520, .08), at + beat, .05 * lively, .35)
            song.add(brush(), at + beat, .05 * lively, .3)
            if chords:
                for k, note in enumerate(notes):
                    song.add(pluck(note), at + beat, .09 * lively, .2 + .15 * k)


def play_music():
    # Slow and quiet, with rests to think in, and forty-eight bars before it comes round.
    song = Song(88, 48 * 4)
    parts = [WADDLE_CHORDS, CREEP_CHORDS, SPEECH_CHORDS, WADDLE_CHORDS, CREEP_CHORDS, SPEECH_CHORDS]
    for k, names in enumerate(parts):
        band(song, names, k * 32, .62, k % 2 == 0)
    song.tune(0, WADDLE, bassoon, .19, -.1, 0, .6)
    song.tune(32, CREEP, pluck, .24, .2, 12)
    song.tune(64, SPEECH, bassoon, .15, .1, -12, .85)
    song.tune(96, WADDLE, pluck, .24, .2, 12)
    song.tune(128, CREEP, bassoon, .18, -.1, 0, .6)
    song.tune(160, SPEECH, cornet, .05, .15, -12, .85)
    save("music_play", song.echoed(.5, .12), .46)


def title_music():
    song = Song(132, 32 * 4)
    for k, names in enumerate((WADDLE_CHORDS, SPEECH_CHORDS, CREEP_CHORDS, SPEECH_CHORDS)):
        band(song, names, k * 32, 1.1)
    song.tune(0, WADDLE, bassoon, .3, -.1, 0, .6)
    song.tune(32, SPEECH, cornet, .15, .2)
    song.tune(64, CREEP, bassoon, .3, -.1, 0, .6)
    song.tune(64, CREEP, pluck, .22, .25, 12)
    song.tune(96, SPEECH, cornet, .14, .2)
    song.tune(96, SPEECH, bassoon, .17, -.2, -12)
    save("music_title", song.echoed(.5, .12), .56)


def jingle(name, bpm, notes, tail, extra=()):
    song = Song(bpm, notes[-1][0] + tail)
    for beat, chord, length in notes:
        for k, note in enumerate(chord):
            song.add(cornet(note, length * song.beat), beat, .2, (k - 1) * .3)
        song.add(tuba(chord[0] - 24, length * song.beat), beat, .5)
        song.add(brush(), beat, .2)
    for beat, wave, level in extra:
        song.add(wave, beat, level)
    save(name, reverb(song.mix.mean(axis=1), .8, .15), .6)


if __name__ == "__main__":
    into("picnic-chess")
    voices()
    going()
    effects()
    play_music()
    title_music()
    jingle("jingle_win", 176, [(0, (58, 62, 65), .5), (.67, (58, 62, 65), .3), (1, (62, 65, 70), .9), (2, (63, 67, 72), .9),
                               (3, (65, 69, 75), .9), (4, (65, 70, 74), 1.3), (5.5, (65, 69, 72), .4), (6, (65, 70, 77), 3.5)], 8,
           [(7.5, laugh(700, .97, 6, AH, .11, .09), .35)])
    # The chief has the pie, and the bassoon has the last word.
    jingle("jingle_lose", 120, [(0, (62, 65, 70), .8), (1, (61, 64, 69), .8), (2, (60, 63, 68), .8), (3, (57, 60, 65), 1.6)], 7,
           [(5, bassoon(41, .16), .5), (5.5, bassoon(34, .7), .6), (4.9, laugh(230, .95, 5, OH, .14, .12), .3)])
