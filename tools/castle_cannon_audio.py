"""Synthesise every sound in Castle Cannon. Needs numpy and ffmpeg.

    python3 tools/castle_cannon_audio.py                # everything
    python3 tools/castle_cannon_audio.py music_play     # only the sounds named

All sounds and tunes are original: a village band of whistle, squeezebox, tuba and drum.
"""

from functools import cache

import numpy as np

from synth import (RATE, Song, decay, drive, fade_out, in_turn, into, noise, pitch, reverb, save,
                   seconds, sweep)


# --- the band ----------------------------------------------------------------

@cache
def whistle(note, length):
    """A tin whistle: nearly a pure tone, a little breath, and a wobble on long notes."""
    length += .06
    t = seconds(length)
    bend = 1 + .006 * np.minimum(t / .35, 1) * np.sin(2 * np.pi * 5.6 * t)
    phase = 2 * np.pi * np.cumsum(pitch(note) * bend) / RATE
    wave = np.sin(phase) + .22 * np.sin(2 * phase) + .07 * np.sin(3 * phase)
    breath = .05 * noise(length, 2500, 8000)
    return (wave + breath) * np.minimum(t / .018, 1) * np.minimum((length - t) / .06, 1)


@cache
def reed(note, length):
    """One reed of a squeezebox, with a second slightly out of tune."""
    length += .05
    t = seconds(length)
    wave = sum(np.sin(2 * np.pi * pitch(note) * detune * k * t) / k ** 1.1
               for detune in (1, 1.006) for k in range(1, 12) if pitch(note) * k < 9000)
    return .5 * wave * np.minimum(t / .02, 1) * np.minimum((length - t) / .05, 1)


@cache
def tuba(note, length):
    length += .05
    t = seconds(length)
    wave = sum(np.sin(2 * np.pi * pitch(note) * k * t) / k ** 1.5 * np.exp(-t * k * .8)
               for k in range(1, 9))
    return drive(wave, 1.3) * np.minimum(t / .015, 1) * np.minimum((length - t) / .05, 1)


DRUM = fade_out(sweep(.3, 130, 58, .4) * decay(.3, 13) + .15 * noise(.3, 200, 1500) * decay(.3, 50))
SNARE = fade_out(noise(.13, 1500, 8000) * decay(.13, 32) + .3 * sweep(.13, 240, 180) * decay(.13, 40))


# --- effects -----------------------------------------------------------------

def thud(length, start, end, rate, grit, low=200, high=2500):
    return fade_out(sweep(length, start, end, .5) * decay(length, rate)
                    + grit * noise(length, low, high) * decay(length, rate * 2))


def effects():
    save("tick", fade_out(noise(.03, 1800, 6000) * decay(.03, 160)
         + .5 * sweep(.03, 900, 700) * decay(.03, 130)), .35)
    boom = sweep(.9, 120, 36, .4) * decay(.9, 6)
    blast = noise(.9, 80, 2600) * decay(.9, 13)
    save("fire", reverb(fade_out(drive(boom + .9 * blast, 2.0), .2), .7, .18), .85)
    save("special", fade_out(in_turn([whistle(n, .09) for n in (79, 83, 86)], .06)), .4)
    pop = fade_out(sweep(.12, 300, 900) * decay(.12, 26))
    save("split", reverb(in_turn([pop, pop, pop], .06), .3, .15), .55)
    save("bounce", fade_out(sweep(.26, 170, 520, .6) * decay(.26, 12, .004)), .55)
    save("box", fade_out(thud(.3, 210, 110, 20, 1.0, 300, 3500)
         + .4 * noise(.3, 900, 5000) * decay(.3, 14, .03)), .7)
    save("wall", thud(.22, 420, 240, 34, .9, 900, 6000), .55)
    wet = noise(.45, 250, 2600) * decay(.45, 13, .006)
    save("splat", fade_out(drive(wet + .7 * sweep(.45, 190, 70) * decay(.45, 17), 1.5)), .6)
    drops = in_turn([sweep(.12, f, f * 1.7) * decay(.12, 26) for f in (420, 640, 520, 780)], .07)
    water = noise(.8, 500, 5000) * decay(.8, 7, .02)
    water[:drops.size] += .5 * drops
    save("splash", reverb(fade_out(water, .2), .5, .2), .55)
    save("gone", fade_out(sweep(.8, 1500, 420) * decay(.8, 3, .04), .2), .35)

    # Boxes tumbling, one after another.
    tumble = in_turn([thud(.3, 200 - 9 * k, 100, 20, 1.0, 300, 3500) * (1 - .06 * k)
                      for k in range(10)], .085)
    save("down", reverb(drive(tumble, 1.4), .6, .2), .8)
    fanfare = [sum(reed(n, .16) for n in chord) for chord in
               ((67, 71, 74), (67, 71, 74), (71, 74, 79))]
    end = sum(reed(n, .81) for n in (74, 79, 83))
    end[:whistle(91, .8).size] += .8 * whistle(91, .8)[:end.size]
    save("cheer", reverb(in_turn([*fanfare, end], .15), .6, .2), .55)
    creak = [sweep(.14, f, f * 1.25) * decay(.14, 12, .03) for f in (330, 280, 350, 290, 340)]
    roll = noise(1.0, 90, 500) * np.hanning(int(1.0 * RATE))
    creaks = in_turn(creak, .17)
    roll[:creaks.size] += .35 * creaks
    save("cart", roll, .5)

    save("ui_move", fade_out(whistle(81, .04)), .28)
    save("ui_select", fade_out(in_turn([whistle(n, .07) for n in (79, 86)], .06)), .38)


# --- music -------------------------------------------------------------------

# A bass note, the fifth below it, and the chord.
CHORDS = {
    "G": (43, 38, (59, 62, 67)), "C": (48, 43, (60, 64, 67)), "D": (50, 45, (57, 62, 66)),
    "Em": (40, 47, (59, 64, 67)), "Am": (45, 40, (57, 60, 64)), "Bm": (47, 42, (59, 62, 66)),
}

# Original tunes in G. Each inner list is one bar of (note, beats).
MARCH = [
    [(74, .5), (76, .5), (74, .5), (71, .5), (67, 1), (71, 1)],
    [(72, .5), (74, .5), (72, .5), (69, .5), (66, 1), (69, 1)],
    [(71, .5), (72, .5), (74, .5), (76, .5), (79, 1), (76, 1)], [(74, 3), (0, 1)],
    [(74, .5), (76, .5), (74, .5), (71, .5), (67, 1), (71, 1)],
    [(76, .5), (78, .5), (79, .5), (76, .5), (72, 1), (76, 1)],
    [(74, 1), (71, .5), (74, .5), (72, 1), (69, 1)], [(67, 2), (0, 2)],
]
MARCH_CHORDS = ["G", "D", "G C", "G D", "G", "C", "G D", "G"]
SKIP = [
    [(79, 1.5), (78, .5), (76, 1), (74, 1)], [(76, 1.5), (74, .5), (71, 2)],
    [(72, 1), (76, .5), (79, .5), (78, 1), (76, 1)], [(74, 3), (74, .5), (76, .5)],
    [(79, 1.5), (81, .5), (83, 1), (79, 1)], [(81, 1), (79, .5), (76, .5), (78, 2)],
    [(79, .5), (78, .5), (76, .5), (74, .5), (72, 1), (69, 1)], [(67, 3), (0, 1)],
]
SKIP_CHORDS = ["Em", "Bm", "C", "D", "Em", "Am D", "C D", "G"]


def oompah(song, names, start, soft=1.0):
    for bar, name in enumerate(names):
        halves = name.split() * (2 // len(name.split()))
        for half, chord in enumerate(halves):
            low, fifth, notes = CHORDS[chord]
            beat = start + bar * 4 + half * 2
            song.add(tuba(low if half == 0 or len(name.split()) > 1 else fifth, .5 * song.beat),
                     beat, .42 * soft)
            for i, note in enumerate(notes):
                song.add(reed(note, .28 * song.beat), beat + 1, .085 * soft, (i - 1) * .4)
                song.add(reed(note, .2 * song.beat), beat + 1.5, .05 * soft, (i - 1) * .4)


def play_music():
    names = MARCH_CHORDS + SKIP_CHORDS + MARCH_CHORDS + SKIP_CHORDS
    song = Song(116, len(names) * 4)
    oompah(song, names, 0)
    song.tune(0, MARCH, whistle, .3, -.15)
    song.tune(32, SKIP, whistle, .3, .15)
    song.tune(64, MARCH, reed, .17, .2)
    song.tune(64, MARCH, whistle, .12, -.4, 12)
    song.tune(96, SKIP, whistle, .27, -.1)
    song.tune(96, SKIP, reed, .1, .4, -12)
    for bar in range(len(names)):
        start = bar * 4
        song.add(DRUM, start, .5)
        song.add(DRUM, start + 2, .4)
        for beat, loud in ((1, .2), (2.5, .1), (2.75, .1), (3, .22)):
            song.add(SNARE, start + beat, loud, .2)
        if bar % 8 == 7:
            for k in range(6):
                song.add(SNARE, start + 2.5 + k / 4, .08 + .03 * k, .2)
    save("music_play", drive(song.echoed(.5, .2), 1.2), .62)


def title_music():
    names = SKIP_CHORDS + MARCH_CHORDS
    song = Song(92, len(names) * 4)
    oompah(song, names, 0, .8)
    song.tune(0, SKIP, reed, .16, -.2)
    song.tune(32, MARCH, whistle, .26, .1)
    for bar in range(len(names)):
        song.add(DRUM, bar * 4, .35)
        song.add(SNARE, bar * 4 + 1, .08, .2)
        song.add(SNARE, bar * 4 + 3, .1, .2)
    save("music_title", drive(song.echoed(.75, .28), 1.1), .6)


def jingle(name, notes, tail):
    song = Song(126, notes[-1][0] + tail)
    for beat, chord, length in notes:
        for i, note in enumerate(chord):
            song.add(reed(note, length * song.beat), beat, .2, (i - 1) * .4)
        song.add(whistle(chord[-1] + 12, length * song.beat), beat, .28)
        song.add(tuba(chord[0] - 24, length * song.beat), beat, .42)
        song.add(DRUM, beat, .4)
    save(name, reverb(song.mix.mean(axis=1), 1.0, .2), .6)


if __name__ == "__main__":
    into("castle-cannon")
    effects()
    play_music()
    title_music()
    jingle("jingle_win", [(0, (67, 71, 74), .5), (.5, (67, 71, 74), .5), (1, (72, 76, 79), 1),
                          (2, (71, 74, 79), .5), (2.5, (74, 78, 81), .5), (3, (74, 79, 83), 3)], 5)
    jingle("jingle_lose", [(0, (71, 74, 79), 1), (1, (69, 72, 76), 1), (2, (66, 69, 74), 1),
                           (3, (62, 67, 71), 3)], 5)
