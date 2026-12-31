"""Synthesise every sound in Creature Detective. Needs numpy and ffmpeg.

    python3 tools/creature_detective_audio.py                # everything
    python3 tools/creature_detective_audio.py music_play     # only the sounds named

All sounds and tunes are original: a small jazz band after midnight, in D minor, with a
walking double bass, brushes, a vibraphone, a muted trumpet and a clarinet.
"""

from functools import cache

import numpy as np

from synth import (RATE, Song, decay, fade_out, in_turn, into, noise, pitch, reverb, save, seconds,
                   sweep)


# --- instruments -------------------------------------------------------------

@cache
def bass(note, length=.6):
    """A plucked double bass: a soft thump, then a warm note that slides up into tune."""
    length = min(length, 1.1) + .12
    t = seconds(length)
    phase = 2 * np.pi * np.cumsum(pitch(note) * (1 - .03 * np.exp(-t * 45))) / RATE
    wave = sum(np.sin(k * phase) * np.exp(-t * (1.6 + 1.5 * k)) / k ** 1.15 for k in range(1, 9))
    thump = noise(length, 90, 700) * np.exp(-t * 70)
    return fade_out(np.minimum(t / .006, 1) * wave + .3 * thump, .1)


@cache
def vibes(note, length=.5):
    """A vibraphone: a pure bar, its high ring, and the slow turning of its fans."""
    ring = min(length + .9, 2.6)
    t = seconds(ring)
    f = pitch(note)
    wave = (np.sin(2 * np.pi * f * t) * np.exp(-t * 1.7)
            + .22 * np.sin(2 * np.pi * f * 4 * t) * np.exp(-t * 7)
            + .05 * np.sin(2 * np.pi * f * 9.9 * t) * np.exp(-t * 26))
    fans = 1 + .16 * np.sin(2 * np.pi * 4.6 * t)
    return fade_out(np.minimum(t / .004, 1) * wave * fans, .3)


@cache
def trumpet(note, length, growl=0.0):
    """A trumpet with a mute in it, which scoops up to its note and trembles late."""
    length += .06
    t = seconds(length)
    wobble = 1 + .006 * np.clip((t - .22) / .3, 0, 1) * np.sin(2 * np.pi * 5.4 * t)
    phase = 2 * np.pi * np.cumsum(pitch(note) * wobble * (1 - .035 * np.exp(-t * 22))) / RATE
    wave = np.zeros(t.size)
    for k in range(1, 20):
        f = pitch(note) * k
        if f > 7000:
            break
        # The mute lets through a band in the middle, and little below it.
        band = .16 + np.exp(-(np.log2(f / 1500) / .85) ** 2)
        wave += band * np.sin(k * phase) / k ** .55
    wave *= 1 + growl * np.sin(2 * np.pi * 27 * t)
    shape = np.minimum(t / .03, 1) * (.75 + .25 * np.exp(-t * 5)) * np.minimum((length - t) / .07, 1)
    return wave / np.abs(wave).max() * shape


@cache
def clarinet(note, length):
    """Low and woody: the odd harmonics, and a little breath."""
    length += .06
    t = seconds(length)
    phase = 2 * np.pi * np.cumsum(pitch(note) * (1 + .003 * np.sin(2 * np.pi * 4.8 * t))) / RATE
    wave = sum(np.sin(k * phase) / k ** 1.5 for k in (1, 3, 5, 7, 9) if pitch(note) * k < 6000)
    wave = wave + .06 * np.sin(2 * phase) + .03 * noise(length, 900, 4000)
    shape = np.minimum(t / .05, 1) * np.minimum((length - t) / .08, 1)
    return wave * shape


@cache
def brush(length=.16, bright=1.0):
    """Wire brushes on a snare drum."""
    t = seconds(length)
    return fade_out(noise(length, 1800, 7000 * bright) * np.sin(np.pi * np.minimum(t / length, 1)) ** .7
                    * np.exp(-t * 9), .03)


@cache
def click():
    """Two fingers, snapped."""
    t = seconds(.12)
    return fade_out(noise(.12, 1300, 3800) * np.exp(-t * 75) + .3 * np.sin(2 * np.pi * 1750 * t) * np.exp(-t * 90), .02)


# --- effects -----------------------------------------------------------------

def layer(*waves):
    mix = np.zeros(max(wave.size for wave in waves))
    for wave in waves:
        mix[:wave.size] += wave
    return mix


def later(wave, wait):
    return np.concatenate([np.zeros(int(wait * RATE)), wave])


def horns(notes, length, growl=0.0):
    return sum(trumpet(note, length, growl) for note in notes) / len(notes)


def paper(length, low=900, high=6500):
    return noise(length, low, high) * np.hanning(int(length * RATE)) ** 1.5


def effects():
    save("point", fade_out(layer(vibes(74)[:int(.09 * RATE)] * .5, .5 * click()[:int(.05 * RATE)]), .05), .3)
    # A drawing pin goes in, and the band looks up.
    save("mystery", reverb(layer(.6 * paper(.2), later(.8 * sweep(.07, 240, 110) * decay(.07, 45), .14),
                                 later(in_turn([.45 * vibes(n) for n in (62, 65, 69, 73, 76)], .1), .24),
                                 later(.5 * bass(38, .9), .24)), .9, .16), .5)
    scratch = in_turn([paper(.07, 1600, 6000) * k for k in (.7, 1, .8)], .055)
    save("ask", scratch, .3)
    # Both wait a moment, until the word lands.
    thud = sweep(.22, 170, 62, .5) * decay(.22, 16)
    save("yes", reverb(later(layer(.7 * thud, .5 * horns((65, 69, 74), .12),
                                   later(.6 * horns((69, 74, 77), .34), .15),
                                   later(.3 * vibes(86), .15)), .12), .5, .14), .6)
    save("no", reverb(later(layer(.8 * thud, .5 * horns((58, 61, 64), .16),
                                  later(.6 * horns((53, 56, 59), .42, .3), .18)), .12), .5, .14), .56)
    # It is played faster for each portrait of a row, so it is one short note and a flick.
    save("turn", fade_out(layer(.5 * paper(.08), .55 * vibes(57)[:int(.24 * RATE)]), .12), .4)
    save("hand", layer(.9 * paper(.12), later(.7 * sweep(.05, 300, 160) * decay(.05, 50), .07)), .42)
    save("refused", fade_out(layer(bass(41, .1), later(bass(40, .14), .11))[:int(.36 * RATE)], .08), .42)
    # A lamp is pulled down, and somebody has a great deal of explaining to do.
    save("suspect", reverb(layer(.6 * click(), later(.4 * clarinet(50, .28), .06), later(.4 * clarinet(53, .28), .36),
                                 later(.45 * clarinet(56, .7), .66), later(.6 * bass(38, .9), .66)), .8, .18), .5)
    # "Well! Really!"
    save("wrong", reverb(layer(.55 * trumpet(65, .13, .5), later(.6 * trumpet(68, .13, .5), .17),
                               later(.65 * trumpet(61, .55, .6), .36), later(.7 * thud, .36)), .5, .12), .55)
    cheer = in_turn([.5 * horns(chord, d) for chord, d in
                     (((62, 65, 69), .12), ((64, 67, 70), .12), ((65, 69, 72), .12), ((66, 69, 74), .8))], .15)
    save("solved", reverb(layer(cheer, later(in_turn([.3 * vibes(n) for n in (74, 78, 81, 86)], .08), .45),
                                later(.7 * bass(38, 1), .45), later(.5 * brush(.4), .45)), .9, .18), .62)
    # Tiptoe, tiptoe, tiptoe, and a rustle.
    sneak = in_turn([.7 * bass(n, .12) for n in (50, 49, 48, 47, 46, 45)], .19)
    save("missed", reverb(layer(.7 * paper(.35), sneak, later(.35 * clarinet(57, .5), 1.16)), .7, .16), .5)
    crack = noise(.09, 2500, 11000) * decay(.09, 45)
    bits = in_turn([vibes(n)[:int(.12 * RATE)] * g for n, g in ((98, .4), (103, .35), (96, .3), (101, .2), (94, .15))], .06)
    save("glass", reverb(layer(.8 * crack, fade_out(bits)), .5, .16), .45)
    # The hat changes heads.
    save("swap", reverb(layer(in_turn([.4 * vibes(n) for n in (62, 66, 70, 74, 78, 82)], .07),
                              .5 * paper(.4, 300, 2500), later(.5 * horns((66, 70, 74), .5), .5),
                              later(.7 * bass(34, .9), .5)), .8, .18), .55)
    save("think", reverb(in_turn([.6 * bass(n, .2) for n in (45, 46, 45)] + [.4 * vibes(69)], .2), .5, .12), .42)
    roll = in_turn([brush(.09) * (.25 + .07 * k) for k in range(9)], .055)
    save("named", reverb(layer(roll, later(.6 * horns((61, 64, 67, 70), .5), .52), later(.8 * bass(45, .8), .52)),
                         .7, .16), .58)
    save("stumped", reverb(in_turn([.5 * trumpet(n, d, .15) for n, d in ((65, .26), (64, .26), (63, .26), (62, .9))], .32),
                           .7, .16), .5)
    save("told", reverb(layer(in_turn([.45 * vibes(n) for n in (65, 69, 72, 76)], .12), .4 * clarinet(53, .8),
                              .6 * bass(41, .9)), .8, .16), .5)
    save("ui_move", fade_out(vibes(69)[:int(.2 * RATE)], .12), .32)
    save("ui_select", reverb(in_turn([.6 * vibes(69)[:int(.3 * RATE)], .6 * vibes(74)[:int(.5 * RATE)]], .08), .3, .1), .42)


# --- music -------------------------------------------------------------------

# The bass note, its third and its fifth, and four notes for the vibraphone.
CHORDS = {
    "Dm": (38, 41, 45, (53, 57, 60, 64)), "Gm": (43, 46, 50, (53, 58, 62, 69)), "A7": (45, 49, 40, (55, 58, 61, 65)),
    "Bb": (46, 50, 41, (57, 62, 65, 69)), "E0": (40, 43, 46, (55, 58, 62, 67)), "F": (41, 45, 48, (57, 60, 64, 67)),
    "C7": (36, 40, 43, (52, 58, 62, 69)), "D7": (38, 42, 45, (54, 60, 64, 69)), "Eb7": (39, 43, 46, (55, 58, 61, 65)),
}
LONG, SHORT = 2 / 3, 1 / 3    # the two halves of a swung beat

# Original tunes. Each inner list is one bar of (note, beats).
SLINK = [
    [(0, 1), (69, LONG), (68, SHORT), (69, 1), (74, 1)], [(72, 1 + LONG), (69, SHORT), (65, 2)],
    [(67, LONG), (66, SHORT), (67, 1), (70, 1), (69, 1)], [(67, LONG), (64, SHORT), (61, 1), (0, 2)],
    [(0, 1), (69, LONG), (68, SHORT), (69, 1), (77, 1)], [(74, 1 + LONG), (70, SHORT), (69, 2)],
    [(70, LONG), (69, SHORT), (67, 1), (64, 1), (61, 1)], [(64, LONG), (61, SHORT), (62, 3)],
]
SLINK_CHORDS = ["Dm", "Dm", "Gm", "A7", "Dm", "Bb", "E0", "Dm"]
MOON = [
    [(72, 2), (69, 1), (65, 1)], [(74, 1 + LONG), (72, SHORT), (69, 2)],
    [(70, 1), (74, 1), (77, 1 + LONG), (74, SHORT)], [(76, 3), (0, 1)],
    [(72, 2), (69, 1), (72, 1)], [(78, 1 + LONG), (74, SHORT), (72, 2)],
    [(74, 1), (70, 1), (67, 1 + LONG), (70, SHORT)], [(69, 2), (61, 1), (64, 1)],
]
MOON_CHORDS = ["F", "Dm", "Gm", "C7", "F", "D7", "Gm", "A7"]
ALLEY = [
    [(62, LONG), (64, SHORT), (65, 1), (0, 2)], [(0, 1), (67, LONG), (65, SHORT), (61, 2)],
    [(62, LONG), (64, SHORT), (69, 1), (0, 2)], [(0, 1), (70, LONG), (67, SHORT), (63, 2)],
    [(0, 2), (70, 1), (69, 1)], [(67, 1 + LONG), (62, SHORT), (64, 2)],
    [(0, 1), (65, LONG), (64, SHORT), (61, 1), (58, 1)], [(57, 3), (0, 1)],
]
ALLEY_CHORDS = ["Dm", "Eb7", "Dm", "Eb7", "Gm", "C7", "A7", "Dm"]


def band(song, names, start=0, loud=1.0, walking=True, comping=0):
    """Bass, brushes and soft chords. `comping` chooses where in a bar the chords fall."""
    for bar, name in enumerate(names):
        root, third, fifth, notes = CHORDS[name]
        at = start + bar * 4
        after = CHORDS[names[(bar + 1) % len(names)]][0]
        # It walks through the chord, and arrives at the next one from a half tone away.
        steps = (root, third, fifth, after + (1 if bar % 2 else -1)) if walking else (root, 0, fifth, 0)
        for k, note in enumerate(steps):
            if note:
                long = .92 if walking else 1.8
                song.add(bass(note, long * song.beat), at + k, (.36 if k % 2 == 0 else .3) * loud)
        for k in range(4):
            song.add(brush(.2, .8), at + k, .05 * loud, .25)
            if k % 2:
                song.add(brush(.1, 1.2), at + k, .07 * loud, .2)
                song.add(brush(.07, 1.2), at + k + LONG, .045 * loud, .3)
                song.add(click(), at + k, .035 * loud, -.35)
        places = ((LONG, 2 + LONG), (1, 3 + LONG), (LONG, 3), (0,))[(bar + comping) % 4]
        for k, off in enumerate(places):
            for i, note in enumerate(notes):
                song.add(vibes(note, .8 if k else 1.4), at + off, .055 * loud, -.45 + .2 * i)


def title_music():
    song = Song(108, 32 * 4)
    for k, names in enumerate((SLINK_CHORDS, MOON_CHORDS, SLINK_CHORDS, ALLEY_CHORDS)):
        band(song, names, k * 32, 1, comping=k)
    song.tune(0, SLINK, trumpet, .2, -.15)
    song.tune(32, MOON, clarinet, .17, .2)
    song.tune(64, SLINK, trumpet, .17, -.2)
    song.tune(64, SLINK, clarinet, .11, .3, -12)
    song.tune(96, ALLEY, vibes, .24, .15, 12)
    song.tune(96, ALLEY, clarinet, .1, -.2)
    save("music_title", song.echoed(LONG, .12), .56)


def play_music():
    # Three minutes go by before anything comes again, and the band often leaves room to think.
    song = Song(84, 64 * 4)
    parts = [ALLEY_CHORDS, SLINK_CHORDS, MOON_CHORDS, ALLEY_CHORDS, SLINK_CHORDS, ALLEY_CHORDS, MOON_CHORDS, SLINK_CHORDS]
    for k, names in enumerate(parts):
        band(song, names, k * 32, .9, walking=k % 4 != 3, comping=k)
    song.tune(0, ALLEY, clarinet, .13, -.2)
    song.tune(32, SLINK, vibes, .19, .2)
    song.tune(64, MOON, clarinet, .12, .15)
    # The fourth part, and the first half of the sixth, are for the bass alone.
    song.tune(128, SLINK, trumpet, .09, -.3)
    song.tune(176, ALLEY[4:], vibes, .17, .25, 12)
    song.tune(192, MOON, vibes, .17, -.15)
    song.tune(224, SLINK, clarinet, .13, .2, -12)
    save("music_play", song.echoed(LONG, .14), .5)


def jingle(name, bpm, notes, tail, growl=0.0):
    song = Song(bpm, notes[-1][0] + tail)
    for beat, chord, length in notes:
        for k, note in enumerate(chord):
            song.add(trumpet(note, length * song.beat, growl), beat, .15, (k - 1) * .4)
            song.add(vibes(note + 12, length * song.beat), beat, .07, (1 - k) * .4)
        song.add(bass(chord[0] - 24 if chord[0] > 60 else chord[0] - 12, length * song.beat), beat, .4)
        song.add(brush(.2), beat, .1)
    save(name, reverb(song.mix.mean(axis=1), 1.1, .18), .6)


if __name__ == "__main__":
    into("creature-detective")
    effects()
    title_music()
    play_music()
    jingle("jingle_win", 120, [(0, (62, 65, 69), .5), (LONG, (62, 65, 69), .3), (1, (64, 67, 70), .6),
                               (1 + LONG, (65, 69, 72), .3), (2, (66, 69, 74), 1), (3 + LONG, (67, 70, 76), .3),
                               (4, (66, 69, 74), 3)], 6)
    # Down the stairs, and one more stair than anybody expected.
    jingle("jingle_lose", 92, [(0, (62, 65, 69), .8), (1, (61, 64, 68), .8), (2, (60, 63, 67), .8),
                               (3, (59, 62, 66), 1.5), (5, (57, 61, 64), .4), (5 + LONG, (50, 57, 65), 2)], 5, .2)
