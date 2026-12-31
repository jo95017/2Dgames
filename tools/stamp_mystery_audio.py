"""Synthesise every sound in The Stamp Mystery. Needs numpy and ffmpeg.

    python3 tools/stamp_mystery_audio.py                # everything
    python3 tools/stamp_mystery_audio.py music_play     # only the sounds named

All sounds and tunes are original: a waltz for an old post office, in G, with an accordion, a
postman who whistles on his round, plucked strings, a toy glockenspiel and a small tuba. The
effects are paper, rubber stamps and wooden counters.
"""

from functools import cache

import numpy as np

from synth import (RATE, Song, decay, fade_out, in_turn, into, noise, pitch, reverb, save, seconds,
                   sweep)


# --- instruments -------------------------------------------------------------

@cache
def accordion(note, length):
    """Two reeds for each note, a little out of tune with each other, and a push of the bellows."""
    length += .07
    t = seconds(length)
    wave = np.zeros(t.size)
    for cents in (-7, 7):
        f = pitch(note + cents / 100)
        for k in range(1, 16):
            if f * k < 7000:
                # The reeds are rich up to the middle, and soon fall away above it.
                wave += np.sin(2 * np.pi * f * k * t + k) / k ** .9 / (1 + (f * k / 2600) ** 2)
    push = np.minimum(t / .035, 1) * (.8 + .2 * np.sin(np.pi * t / length)) * np.minimum((length - t) / .07, 1)
    return wave / np.abs(wave).max() * push


@cache
def whistle(note, length):
    """A postman, whistling: nearly a pure note, which slides up to its place and has some breath."""
    length += .05
    t = seconds(length)
    wobble = 1 + .007 * np.clip((t - .18) / .3, 0, 1) * np.sin(2 * np.pi * 5.8 * t) - .03 * np.exp(-t * 30)
    phase = 2 * np.pi * np.cumsum(pitch(note) * wobble) / RATE
    breath = noise(length, pitch(note) * .8, pitch(note) * 1.5)
    wave = np.sin(phase) + .06 * np.sin(2 * phase) + .07 * breath
    return wave * np.minimum(t / .04, 1) * np.minimum((length - t) / .07, 1)


@cache
def pluck(note, length=.4):
    """A plucked string."""
    length = min(length, .8) + .25
    t = seconds(length)
    wave = sum(np.sin(2 * np.pi * pitch(note) * k * t) * np.exp(-t * (4 + 2.5 * k)) / k ** 1.2
               for k in range(1, 9) if pitch(note) * k < 8000)
    return fade_out(np.minimum(t / .003, 1) * wave, .1)


@cache
def bells(note, length=.5):
    """A toy glockenspiel."""
    t = seconds(min(length + .7, 1.8))
    f = pitch(note)
    wave = (np.sin(2 * np.pi * f * t) * np.exp(-t * 3.2) + .25 * np.sin(2 * np.pi * f * 2.76 * t) * np.exp(-t * 9)
            + .1 * np.sin(2 * np.pi * f * 5.4 * t) * np.exp(-t * 28))
    return fade_out(np.minimum(t / .002, 1) * wave, .2)


@cache
def tuba(note, length=.6):
    """A small tuba, which says "oom"."""
    length += .08
    t = seconds(length)
    phase = 2 * np.pi * pitch(note) * t
    wave = sum(np.sin(k * phase) * np.exp(-t * .8 * k) / k ** 1.3 for k in range(1, 9))
    return wave * np.minimum(t / .025, 1) * np.exp(-t * 1.6) * np.minimum((length - t) / .08, 1)


@cache
def shaker(length=.09):
    """Letters, shaken in a sack."""
    return fade_out(noise(length, 2500, 8000) * decay(length, 38, .012), .02)


# --- effects -----------------------------------------------------------------

def layer(*waves):
    mix = np.zeros(max(wave.size for wave in waves))
    for wave in waves:
        mix[:wave.size] += wave
    return mix


def later(wave, wait):
    return np.concatenate([np.zeros(int(wait * RATE)), wave])


def chord(notes, length):
    return sum(accordion(note, length) for note in notes) / len(notes)


def paper(length, low=900, high=6500):
    return noise(length, low, high) * np.hanning(int(length * RATE)) ** 1.5


def crackle(length, count, low, high):
    """A large sheet of paper: a long rustle with creases in it."""
    creases = in_turn([paper(.05, low * 1.6, high) * g for g in np.linspace(.6, 1, count)], length / (count + 1))
    return layer(.45 * paper(length, low, high), creases)


def knock(pitch_from, pitch_to, length=.09):
    return fade_out(sweep(length, pitch_from, pitch_to) * decay(length, 45)
                    + .25 * noise(length, 500, 2500) * decay(length, 90), .02)


def effects():
    save("point", fade_out(layer(.6 * pluck(79)[:int(.09 * RATE)], .3 * paper(.05, 2500, 8000)), .05), .3)
    # An envelope slides over the counter, and the desk bell is touched once.
    save("letter", reverb(layer(.8 * paper(.3, 700, 5000), later(.6 * knock(260, 150), .24),
                                later(in_turn([.4 * bells(n) for n in (79, 86)], .09), .3)), .6, .14), .48)
    # A stamp drops flat on the paper. The game plays it a half tone higher for each clue.
    save("clue", reverb(layer(.7 * knock(330, 190), .35 * paper(.08, 1500, 7000),
                              later(.6 * bells(74), .03), later(.35 * pluck(62), .03)), .4, .12), .5)
    save("refused", in_turn([knock(210, 160), .8 * knock(170, 125)], .12), .75)
    # RETURN TO SENDER: a thud, and the accordion loses its breath.
    thud = sweep(.24, 165, 58, .5) * decay(.24, 15) + .3 * noise(.24, 150, 1200) * decay(.24, 55)
    save("wrong", reverb(layer(.9 * thud, later(.45 * chord((63, 67), .2), .13),
                               later(.5 * chord((61, 64), .5), .37)), .5, .12), .55)
    # The rubber stamp squeaks on a dry pad.
    squeak = sweep(.13, 620, 980) * np.hanning(int(.13 * RATE))
    save("pad", reverb(layer(.5 * squeak, later(.5 * squeak[::-1], .17), later(.8 * knock(190, 90, .14), .34),
                             later(.4 * pluck(50), .34)), .4, .12), .48)
    run = in_turn([.5 * chord(notes, d) for notes, d in
                   (((62, 67, 71), .11), ((64, 67, 72), .11), ((66, 69, 74), .11), ((67, 71, 79), .85))], .13)
    save("solved", reverb(layer(run, later(in_turn([.3 * bells(n) for n in (79, 83, 86, 91)], .08), .4),
                                later(.8 * tuba(43, .8), .39)), .9, .17), .62)
    # Wood, rubber and ink on a solid counter.
    save("thump", reverb(layer(thud, .5 * knock(420, 200), later(.18 * paper(.12, 400, 2200), .12)), .35, .12), .7)
    save("new_stamp", reverb(layer(.4 * paper(.14, 1500, 7000),
                                   later(in_turn([.5 * bells(n) for n in (74, 79, 83, 86, 91, 95)], .085), .08),
                                   later(.45 * chord((67, 71, 74), .7), .5)), .9, .18), .55)
    # The letter goes to the lost letters. The postman whistles it away.
    save("missed", reverb(layer(in_turn([.5 * whistle(n, d) for n, d in ((79, .2), (78, .2), (77, .2), (76, .75))], .25),
                                later(.7 * paper(.5, 500, 3500), .75), later(.5 * tuba(40, .7), .75)), .7, .16), .5)
    save("unfold", crackle(.42, 4, 700, 5500), .72)
    save("fold", crackle(.3, 3, 600, 4500)[::-1], .72)
    save("page", layer(.9 * paper(.26, 600, 5500), later(.35 * knock(200, 120), .2)), .42)
    save("ui_move", fade_out(layer(pluck(71)[:int(.2 * RATE)], .3 * paper(.05, 2500, 8000)), .1), .32)
    save("ui_select", reverb(layer(.5 * knock(300, 170), in_turn([.5 * bells(74), .6 * bells(79)], .08)), .3, .1), .42)


# --- music -------------------------------------------------------------------

# The tuba's two notes, then the three that are plucked after them.
CHORDS = {
    "G": (43, 38, (59, 62, 67)), "G7": (43, 38, (59, 62, 65)), "D7": (38, 45, (60, 62, 66)), "C": (36, 43, (60, 64, 67)),
    "Cm": (36, 43, (60, 63, 67)), "Em": (40, 47, (59, 64, 67)), "Am": (45, 40, (60, 64, 69)), "B7": (47, 42, (57, 63, 66)),
    "Dm": (38, 45, (57, 62, 65)), "F": (41, 48, (57, 60, 65)),
}

# Original tunes, in three-four time. Each inner list is one bar of (note, beats).
ROUND = [
    [(74, 2), (71, 1)], [(74, 1), (76, 1), (74, 1)], [(72, 2), (69, 1)], [(72, 3)],
    [(72, 2), (66, 1)], [(69, 1), (71, 1), (72, 1)], [(71, 2), (67, 1)], [(71, 3)],
    [(74, 2), (71, 1)], [(74, 1), (77, 1), (74, 1)], [(76, 2), (72, 1)], [(79, 3)],
    [(75, 2), (72, 1)], [(74, 2), (71, 1)], [(72, 1), (69, 1), (66, 1)], [(67, 2), (0, 1)],
]
ROUND_CHORDS = ["G", "G", "D7", "D7", "D7", "D7", "G", "G", "G", "G7", "C", "C", "Cm", "G", "D7", "G"]
HILLS = [
    [(76, 2), (71, 1)], [(79, 2), (76, 1)], [(72, 1), (76, 1), (81, 1)], [(76, 3)],
    [(75, 2), (71, 1)], [(78, 1), (76, 1), (75, 1)], [(76, 2), (79, 1)], [(71, 3)],
    [(72, 2), (76, 1)], [(74, 1), (78, 1), (81, 1)], [(79, 2), (74, 1)], [(76, 3)],
    [(72, 2), (69, 1)], [(71, 1), (75, 1), (78, 1)], [(76, 3)], [(74, 2), (0, 1)],
]
HILLS_CHORDS = ["Em", "Em", "Am", "Am", "B7", "B7", "Em", "Em", "Am", "D7", "G", "C", "Am", "B7", "Em", "D7"]
HARBOUR = [
    [(76, 2), (79, 1)], [(81, 1), (79, 1), (76, 1)], [(77, 2), (74, 1)], [(71, 2), (74, 1)],
    [(72, 1), (77, 1), (81, 1)], [(79, 2), (76, 1)], [(77, 1), (74, 1), (71, 1)], [(72, 3)],
]
HARBOUR_CHORDS = ["C", "Am", "Dm", "G7", "F", "C", "G7", "C"]
WINDOW = [
    [(0, 1), (79, 1), (83, 1)], [(79, 3)], [(0, 1), (76, 1), (79, 1)], [(78, 3)],
    [(0, 1), (83, 1), (86, 1)], [(83, 3)], [(0, 1), (81, 1), (84, 1)], [(78, 2), (0, 1)],
]
WINDOW_CHORDS = ["G", "Em", "C", "D7", "G", "Em", "Am", "D7"]


def band(song, names, start=0, loud=1.0, still=False):
    """Oom-pah-pah. When it is `still`, a chord is only picked, one string after another."""
    for bar, name in enumerate(names):
        low, high, notes = CHORDS[name]
        at = start + bar * 3
        song.add(tuba(low if bar % 2 == 0 else high, (2.4 if still else .9) * song.beat), at, .34 * loud)
        for k in (1, 2):
            for i, note in enumerate(notes):
                if still:
                    continue
                song.add(pluck(note, .4), at + k + .02 * i, .13 * loud, -.3 + .2 * i)
            song.add(shaker(), at + k, (.05 if k == 1 else .035) * loud, .35)
        if still:
            for i, note in enumerate((*notes, notes[1] + 12, notes[2], notes[1])):
                song.add(pluck(note, .7), at + i / 2, .16 * loud, -.3 + .12 * i)


def title_music():
    song = Song(150, 56 * 3)
    for start, names in ((0, ROUND_CHORDS), (48, HILLS_CHORDS), (96, ROUND_CHORDS), (144, HARBOUR_CHORDS)):
        band(song, names, start)
    song.tune(0, ROUND, accordion, .22, -.15)
    song.tune(48, HILLS, whistle, .17, .2)
    song.tune(48, HILLS, accordion, .09, -.3, -12)
    song.tune(96, ROUND, accordion, .19, -.2)
    song.tune(96, ROUND, bells, .13, .3, 12)
    song.tune(144, HARBOUR, accordion, .19, -.1)
    song.tune(144, HARBOUR, whistle, .1, .3)
    save("music_title", song.echoed(1, .12), .56)


def play_music():
    # Nearly three minutes go by before anything comes again, and it leaves room to think.
    song = Song(100, 96 * 3)
    parts = [(WINDOW_CHORDS, True), (ROUND_CHORDS, False), (HARBOUR_CHORDS, False), (HILLS_CHORDS, True),
             (WINDOW_CHORDS, True), (ROUND_CHORDS, True), (HARBOUR_CHORDS, False), (HILLS_CHORDS, False)]
    at, starts = 0, []
    for names, still in parts:
        band(song, names, at, .9, still)
        starts.append(at)
        at += len(names) * 3
    song.tune(starts[0], WINDOW, bells, .12, .25)
    song.tune(starts[1], ROUND, whistle, .12, -.2)
    song.tune(starts[2], HARBOUR, accordion, .12, .2)
    song.tune(starts[3], HILLS, pluck, .22, .15)
    song.tune(starts[4], WINDOW, bells, .12, -.25)
    song.tune(starts[5], ROUND, accordion, .11, .2, -12)
    song.tune(starts[6], HARBOUR, whistle, .11, -.2)
    # The last part leaves its first half to the band.
    song.tune(starts[7] + 24, HILLS[8:], accordion, .12, .15)
    save("music_play", song.echoed(1, .14), .5)


def jingle(name, bpm, notes, tail):
    song = Song(bpm, notes[-1][0] + tail)
    for beat, tones, length in notes:
        for k, note in enumerate(tones):
            song.add(accordion(note, length * song.beat), beat, .15, (k - 1) * .4)
            song.add(bells(note + 12, length * song.beat), beat, .07, (1 - k) * .4)
        song.add(tuba(tones[0] - 24, length * song.beat), beat, .35)
        song.add(shaker(), beat, .1)
    save(name, reverb(song.mix.mean(axis=1), 1.1, .18), .6)


if __name__ == "__main__":
    into("stamp-mystery")
    effects()
    title_music()
    play_music()
    # The post arrives, on time and with a flourish.
    jingle("jingle_win", 150, [(0, (62, 67, 71), .8), (1, (62, 67, 71), .4), (1.5, (64, 69, 72), .4), (2, (66, 69, 74), .8),
                               (3, (67, 71, 76), .8), (4, (66, 72, 74), .8), (5, (67, 71, 79), 3)], 7)
    # The last post of the day has gone.
    jingle("jingle_lose", 100, [(0, (67, 71, 74), .9), (1, (66, 69, 74), .9), (2, (64, 67, 72), .9),
                                (3, (63, 67, 72), 1.6), (5, (60, 66, 69), .5), (5.5, (62, 67, 71), 2)], 5)
