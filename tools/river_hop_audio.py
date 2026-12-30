"""Synthesise every sound in River Hop. Needs numpy and ffmpeg.

    python3 tools/river_hop_audio.py                # everything
    python3 tools/river_hop_audio.py music_play     # only the sounds named

All sounds and tunes are original: a wooden marimba, a clarinet and a plucked bass, in G
major. A hop's note is the first of the five-note scale that the tunes are made from.
"""

from functools import cache

import numpy as np

from synth import (RATE, Song, decay, drive, fade_out, in_turn, into, noise, pitch, reverb, save,
                   seconds, sweep)


# --- instruments -------------------------------------------------------------

@cache
def marimba(note, length=.3):
    """A wooden bar: its note, two octaves above it, and the tap of the beater."""
    t = seconds(.55)
    f = pitch(note)
    wave = (np.sin(2 * np.pi * f * t) * np.exp(-t * 8)
            + .32 * np.sin(2 * np.pi * f * 3.98 * t) * np.exp(-t * 22)
            + .1 * np.sin(2 * np.pi * f * 9.1 * t) * np.exp(-t * 50))
    return fade_out(np.minimum(t / .002, 1) * wave, .05)


@cache
def clarinet(note, length):
    length += .05
    t = seconds(length)
    wobble = 1 + .003 * np.minimum(t / .5, 1) * np.sin(2 * np.pi * 4.8 * t)
    phase = 2 * np.pi * np.cumsum(pitch(note) * wobble) / RATE
    wave = sum(np.sin(k * phase) / k ** 1.5 for k in (1, 3, 5, 7, 9) if pitch(note) * k < 9000)
    return .6 * wave * np.minimum(t / .035, 1) * np.minimum((length - t) / .05, 1)


@cache
def bass(note, length=.4):
    t = seconds(.6)
    wave = sum(np.sin(2 * np.pi * pitch(note) * k * t) / k ** 1.4 * np.exp(-t * (3.5 + 2 * k))
               for k in range(1, 7))
    return fade_out(np.minimum(t / .004, 1) * wave, .08)


SHAKER = fade_out(noise(.07, 5000, 12000) * decay(.07, 48, .006))
BLOCK = fade_out(sweep(.08, 1150, 900) * decay(.08, 55))


def vowel(length, start, top, end, rough=0.0):
    """A small voice that rises and falls."""
    t = seconds(length)
    share = t / length
    glide = np.interp(share, [0, .3, 1], [start, top, end])
    phase = 2 * np.pi * np.cumsum(glide) / RATE
    open_ = np.interp(share, [0, .35, 1], [.3, 1, .25])
    wave = sum(np.sin(k * phase) * open_ ** (k * .5) / k for k in range(1, 9))
    wave *= 1 + rough * np.sin(2 * np.pi * 31 * t)
    return wave * np.hanning(t.size) ** .6


# --- effects -----------------------------------------------------------------

def effects():
    tap = fade_out(sweep(.13, 330, 520, .6) * decay(.13, 18))
    note = marimba(67)
    hop = note * .8
    hop[:tap.size] += .5 * tap
    save("hop", hop, .5)
    save("blocked", fade_out(sweep(.14, 190, 130) * decay(.14, 22)
         + .3 * noise(.14, 200, 1500) * decay(.14, 45)), .4)
    save("board", fade_out(sweep(.2, 240, 420, .5) * decay(.2, 16)
         + .35 * noise(.2, 500, 3000) * decay(.2, 22, .01)), .4)
    save("bump", reverb(fade_out(drive(sweep(.3, 260, 90, .5) * decay(.3, 14)
         + .4 * noise(.3, 300, 2500) * decay(.3, 32), 1.5)), .3, .12), .6)
    save("mew", fade_out(vowel(.42, 620, 900, 560)), .4)
    bark = vowel(.17, 260, 380, 190, .6)
    save("woof", fade_out(drive(in_turn([bark, bark], .22), 2.2)), .5)
    drops = [sweep(.09, 700 + 260 * k, 1300 + 300 * k) * decay(.09, 30) for k in range(4)]
    wet = noise(.75, 400, 5000, -.4) * decay(.75, 7, .008)
    late = in_turn([np.zeros(int(.2 * RATE)), *drops], .1)
    size = max(wet.size, late.size)
    splash = np.zeros(size)
    splash[:wet.size] += wet
    splash[:late.size] += .3 * late
    save("splash", fade_out(splash, .1), .6)
    save("yawn", fade_out(vowel(1.1, 330, 520, 230), .1), .4)
    save("home", reverb(in_turn([marimba(n) for n in (67, 71, 74, 79)], .085), .6, .18), .6)
    t = seconds(1.1)
    pulse = np.maximum(np.sin(2 * np.pi * 24 * t), 0) ** 2
    purr = noise(1.1, 70, 420) * pulse * np.hanning(t.size) ** .5
    save("purr", fade_out(purr, .1), .45)
    save("farm", reverb(in_turn([marimba(n) + .5 * marimba(n + 4)
         for n in (67, 71, 74, 79, 74, 79, 83)], .12), .9, .22), .65)
    save("ui_move", fade_out(marimba(79)[:int(.14 * RATE)]), .35)
    save("ui_select", fade_out(in_turn([marimba(n)[:int(.25 * RATE)] for n in (74, 79)], .06)), .45)


# --- music -------------------------------------------------------------------

# A bass note, its fifth, and the notes of the chord above.
CHORDS = {
    "G": (43, 38, (59, 62, 67)), "C": (36, 43, (60, 64, 67)), "D": (38, 45, (57, 62, 66)),
    "E": (40, 47, (59, 64, 67)), "A": (45, 40, (57, 60, 64)),
}

# Original tunes. Each inner list is one bar of (note, beats).
SKIP = [
    [(67, .5), (71, .5), (74, 1), (71, .5), (74, .5), (76, 1)], [(74, .5), (71, .5), (67, 1), (0, 2)],
    [(72, .5), (76, .5), (79, 1), (76, .5), (72, .5), (76, 1)], [(74, 2), (0, 2)],
    [(67, .5), (71, .5), (74, 1), (71, .5), (74, .5), (79, 1)], [(76, .5), (74, .5), (71, 1), (0, 2)],
    [(69, .5), (72, .5), (76, 1), (74, .5), (72, .5), (69, 1)], [(67, 2), (0, 2)],
]
SKIP_CHORDS = ["G", "G", "C", "D", "G", "E", "D", "G"]
DRIFT = [
    [(76, 1.5), (79, .5), (76, 1), (74, 1)], [(71, 3), (0, 1)],
    [(72, 1.5), (76, .5), (74, 1), (72, 1)], [(74, 3), (0, 1)],
    [(76, 1.5), (79, .5), (81, 1), (79, 1)], [(76, 1), (74, 1), (71, 2)],
    [(72, 1), (71, 1), (69, 1), (66, 1)], [(67, 3), (0, 1)],
]
DRIFT_CHORDS = ["C", "G", "A", "D", "C", "E", "D", "G"]


def backing(song, names, beat=1.0):
    for bar, name in enumerate(names):
        low, fifth, notes = CHORDS[name]
        start = bar * 4
        song.add(bass(low), start, .5)
        song.add(bass(fifth), start + 2, .42)
        for off in (1, 3):
            for k, note in enumerate(notes):
                song.add(marimba(note), start + off, .15, (k - 1) * .5)
        for half in range(8):
            song.add(SHAKER, start + half / 2, (.05 if half % 2 else .1) * beat, .35)
        song.add(BLOCK, start + 1.5, .1 * beat, -.4)
        song.add(BLOCK, start + 3.5, .13 * beat, -.4)


def play_music():
    names = SKIP_CHORDS + DRIFT_CHORDS + SKIP_CHORDS + DRIFT_CHORDS
    song = Song(116, len(names) * 4)
    backing(song, names)
    song.tune(0, SKIP, marimba, .42, -.1)
    song.tune(32, DRIFT, clarinet, .24, .15)
    song.tune(64, SKIP, clarinet, .2, -.2)
    song.tune(64, SKIP, marimba, .2, .3, 12)
    song.tune(96, DRIFT, clarinet, .22, .1)
    song.tune(96, DRIFT, marimba, .16, -.3, 12)
    save("music_play", drive(song.echoed(.5, .16), 1.1), .55)


def title_music():
    names = DRIFT_CHORDS + SKIP_CHORDS
    song = Song(88, len(names) * 4)
    backing(song, names, .6)
    song.tune(0, DRIFT, clarinet, .24, -.1)
    song.tune(32, SKIP, marimba, .42, .1)
    save("music_title", drive(song.echoed(.75, .24), 1.1), .58)


def jingle(name, notes, tail):
    song = Song(126, notes[-1][0] + tail)
    for beat, chord, length in notes:
        for i, note in enumerate(chord):
            song.add(clarinet(note, length * song.beat), beat, .2, (i - 1) * .4)
            song.add(marimba(note + 12), beat, .25, (1 - i) * .4)
        song.add(bass(chord[0] - 24), beat, .4)
    save(name, reverb(song.mix.mean(axis=1), 1.0, .2), .6)


if __name__ == "__main__":
    into("river-hop")
    effects()
    play_music()
    title_music()
    jingle("jingle_win", [(0, (67, 71, 74), .5), (.5, (67, 71, 74), .5), (1, (72, 76, 79), 1),
                          (2, (74, 78, 81), 1), (3, (67, 74, 83), 3)], 5)
    jingle("jingle_lose", [(0, (72, 76, 79), 1), (1, (71, 74, 79), 1), (2, (69, 72, 76), 1),
                           (3, (67, 71, 74), 3)], 5)
