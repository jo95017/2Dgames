"""Synthesise every sound in Moon Cheese. Needs numpy and ffmpeg.

    python3 tools/moon_cheese_audio.py                # everything
    python3 tools/moon_cheese_audio.py music_play     # only the sounds named

All sounds and tunes are original: a space opera for a small brass section, strings, harp
and timpani, in D, with a theremin for the cat.
"""

from functools import cache

import numpy as np

from synth import (RATE, Song, decay, drive, fade_out, in_turn, into, noise, pitch, reverb, save,
                   seconds, sweep)


# --- instruments -------------------------------------------------------------

@cache
def brass(note, length, bite=1.0):
    """A horn that brightens as it is blown, and scoops up to its note."""
    length += .05
    t = seconds(length)
    f = pitch(note)
    wobble = 1 + .004 * np.clip((t - .25) / .3, 0, 1) * np.sin(2 * np.pi * 5.2 * t)
    phase = 2 * np.pi * np.cumsum(f * wobble * (1 - .02 * np.exp(-t * 40))) / RATE
    blow = np.minimum(t / .035, 1) * (.72 + .28 * np.exp(-t * 7))
    wave = np.zeros(t.size)
    for k in range(1, 22):
        if f * k > 7500:
            break
        # Higher harmonics arrive only when it is blown hard.
        wave += blow ** (1 + .3 * k) * np.sin(k * phase) / k ** (1.55 - .4 * bite)
    shape = np.minimum((length - t) / .06, 1)
    return wave / np.abs(wave).max() * shape


@cache
def strings(note, length):
    """Several bows on one note, none quite in tune with the rest."""
    length += .18
    t = seconds(length)
    f = pitch(note)
    wave = np.zeros(t.size)
    for off, late in ((-.0035, 0), (.0011, 1.3), (.0042, 2.9)):
        phase = 2 * np.pi * np.cumsum(f * (1 + off + .003 * np.sin(2 * np.pi * 5 * t + late))) / RATE
        for k in range(1, 12):
            if f * k < 5200:
                wave += np.sin(k * phase + late * k) / k ** 1.45
    shape = np.minimum(t / .11, 1) * np.minimum((length - t) / .2, 1)
    return wave / np.abs(wave).max() * shape


@cache
def harp(note, length=.5):
    t = seconds(1.2)
    f = pitch(note)
    wave = sum(np.sin(2 * np.pi * f * k * t) * np.exp(-t * (2.6 + 2.4 * k)) / k ** 1.3
               for k in range(1, 9) if f * k < 9000)
    return fade_out(wave * np.minimum(t / .003, 1), .15)


@cache
def bell(note, length=.5):
    t = seconds(1.2)
    f = pitch(note)
    wave = (np.sin(2 * np.pi * f * t) * np.exp(-t * 4) + .35 * np.sin(2 * np.pi * f * 2.76 * t) * np.exp(-t * 10)
            + .12 * np.sin(2 * np.pi * f * 5.4 * t) * np.exp(-t * 22))
    return fade_out(np.minimum(t / .002, 1) * wave, .1)


@cache
def drum(note, length=.9):
    """A kettle drum, which sinks a little as it rings."""
    t = seconds(length)
    f = pitch(note) * (1 + .05 * np.exp(-t * 26))
    phase = 2 * np.pi * np.cumsum(f) / RATE
    wave = (np.sin(phase) * np.exp(-t * 4.5) + .5 * np.sin(1.5 * phase) * np.exp(-t * 7)
            + .3 * np.sin(1.98 * phase) * np.exp(-t * 9))
    return fade_out(wave + .35 * noise(length, 80, 900) * np.exp(-t * 60), .1)


@cache
def snare(length=.13):
    t = seconds(length)
    return fade_out((noise(length, 1200, 7000) + .4 * np.sin(2 * np.pi * 190 * t)) * np.exp(-t * 34), .02)


def theremin(notes, each, wide=.022):
    """A voice from nobody's throat: it slides through every note, and trembles."""
    length = each * len(notes)
    t = seconds(length)
    place = np.clip(t / each - .25, 0, len(notes) - 1)
    at = np.floor(place).astype(int)
    # It holds each note for a while, and then swoops to the next.
    part = np.clip((place - at - .45) / .55, 0, 1)
    part = part * part * (3 - 2 * part)
    line = np.array([*notes, notes[-1]], dtype=float)
    f = pitch(line[at] + (line[at + 1] - line[at]) * part)
    f = f * (1 + wide * np.sin(2 * np.pi * 6.3 * t) * np.minimum(t / .3, 1))
    phase = 2 * np.pi * np.cumsum(f) / RATE
    wave = np.sin(phase) + .22 * np.sin(2 * phase) + .07 * np.sin(3 * phase)
    return wave * np.clip(np.minimum(t / .08, (length - t) / .16), 0, 1)


# --- effects -----------------------------------------------------------------

def layer(*waves):
    mix = np.zeros(max(wave.size for wave in waves))
    for wave in waves:
        mix[:wave.size] += wave
    return mix


def crumble(length, low, seed, grains):
    """Bits of rind falling on other bits."""
    chance = np.random.default_rng(seed)
    mix = np.zeros(int(length * RATE))
    for _ in range(grains):
        start = int(chance.random() ** 1.7 * (length - .06) * RATE)
        size = int((.012 + .03 * chance.random()) * RATE)
        t = np.arange(size) / RATE
        tick = np.sin(2 * np.pi * low * (1 + 3 * chance.random()) * t) * np.exp(-t * 130)
        mix[start:start + size] += tick * (1 - start / mix.size) * (.4 + .6 * chance.random())
    return mix


def snap(name, low, length, seed, grains, peak):
    thud = sweep(length, low * 2.1, low, .45) * decay(length, 13)
    crack = noise(length, 500, 3800, -.3) * decay(length, 32)
    save(name, reverb(fade_out(layer(thud, .75 * crack, .8 * crumble(length, low * 5, seed, grains))), .3, .09), peak)


def effects():
    # Soft low air. It has no pitch of its own, so that it can be held for minutes.
    air = noise(2.0, 60, 420, -.7)
    t = seconds(2.0)
    flutter = 1 + .14 * np.sin(2 * np.pi * 9 * t) + .08 * np.sin(2 * np.pi * 13.5 * t)
    save("thrust", air * flutter, .55)

    for k, low in enumerate((760, 860, 690)):
        zip_up = sweep(.13, low, low * 2.3, .7) * decay(.13, 26)
        fizz = noise(.13, 2200, 8000) * decay(.13, 38)
        save(f"fire{k + 1}", fade_out(layer(zip_up, .4 * fizz, .5 * sweep(.07, 260, 120) * decay(.07, 40))), .42)
    snap("break_big", 62, .62, 3, 34, .8)
    snap("break_middling", 98, .44, 4, 22, .72)
    snap("break_small", 165, .3, 5, 14, .64)

    nibble = noise(.05, 900, 5000) * decay(.05, 70)
    save("scoop", reverb(in_turn([.35 * nibble, layer(bell(74), .5 * harp(86))], .012), .3, .1), .5)

    # It all comes to bits: a clang, a spring, and a lid that rolls round and round.
    t = seconds(1.1)
    clang = sum(np.sin(2 * np.pi * f * t) * np.exp(-t * r) for f, r in ((311, 6), (467, 8), (733, 11), (1210, 16)))
    twang = np.sin(2 * np.pi * np.cumsum(210 + 120 * np.exp(-t * 3) * np.sin(2 * np.pi * 11 * t) + 160 * t) / RATE)
    lid = in_turn([bell(76 + (k % 2) * 3)[:int(.2 * RATE)] * .9 ** k * .4 for k in range(12)], .062)
    boom = sweep(.5, 150, 45, .5) * decay(.5, 9)
    save("bump", reverb(fade_out(layer(.45 * clang, .9 * boom, .6 * noise(.4, 200, 3000) * decay(.4, 14),
                                       in_turn([0 * nibble, .4 * twang * np.exp(-t * 3)], .16),
                                       in_turn([0 * nibble, .4 * fade_out(lid)], .5))), .4, .12), .72)
    # A slide whistle on its way down, and the flap of a tablecloth.
    t = seconds(1.7)
    fall = np.sin(2 * np.pi * np.cumsum(1050 * (.42 ** (t / 1.7)) * (1 + .012 * np.sin(2 * np.pi * 6 * t))) / RATE)
    flap = noise(.22, 150, 1300) * np.hanning(int(.22 * RATE))
    save("parachute", reverb(in_turn([0 * nibble, flap, .32 * fall * np.hanning(t.size) ** .5], .3), .5, .14), .42)
    save("ready", reverb(in_turn([.5 * brass(n, .12) for n in (62, 66, 69)] + [.6 * brass(74, .4)], .1), .5, .16), .5)

    save("cat_comes", reverb(layer(theremin((62, 69, 68, 65, 61, 62), .33), .5 * drum(38), .22 * brass(50, 1.6, .5)),
                             .9, .2), .5)
    save("cat_leaves", reverb(theremin((69, 65, 61, 57), .24), .8, .2), .4)
    whoop = theremin((58, 74), .16, .01)
    save("throw", layer(.8 * whoop, .4 * noise(.3, 400, 2600) * np.hanning(int(.3 * RATE)) ** 2), .45)
    save("wool", fade_out(layer(sweep(.16, 330, 880, .6) * np.hanning(int(.16 * RATE)),
                                .7 * noise(.16, 300, 1800) * decay(.16, 26))), .5)
    yowl = theremin((67, 79, 75, 60, 48), .19, .05)
    save("cat_hit", reverb(layer(drive(yowl, 1.8), .8 * noise(.5, 200, 3000) * decay(.5, 12),
                                 in_turn([0 * nibble, .4 * fade_out(lid)], .45)), .5, .14), .6)

    fanfare = in_turn([layer(.5 * brass(a, d), .4 * brass(b, d)) for a, b, d in
                       ((62, 57, .12), (62, 57, .12), (62, 57, .12), (66, 62, .34))], .14)
    ending = in_turn([0 * nibble, layer(.5 * brass(69, .8), .45 * brass(66, .8), .4 * brass(62, .8), .7 * drum(38),
                                        .3 * bell(86))], .72)
    save("cleared", reverb(layer(fanfare, ending), .8, .18), .65)
    t = seconds(.95)
    rush = noise(.95, 300, 3500) * np.hanning(t.size) ** 2
    save("warp", reverb(layer(.5 * rush, .3 * in_turn([harp(n) for n in (62, 66, 69, 74, 78, 81, 86)], .055)), .6, .2), .5)
    save("ui_move", harp(74)[:int(.3 * RATE)] * np.linspace(1, 0, int(.3 * RATE)), .34)
    save("ui_select", reverb(in_turn([.5 * brass(69, .09), .55 * brass(74, .2)], .09), .3, .12), .45)


# --- music -------------------------------------------------------------------

# A bass note, its fifth, and three notes for the strings.
CHORDS = {
    "D": (38, 45, (62, 66, 69)), "G": (43, 38, (62, 67, 71)), "A": (45, 40, (61, 64, 69)),
    "Bm": (47, 42, (62, 66, 71)), "Em": (40, 47, (59, 64, 67)), "F#m": (42, 49, (61, 66, 69)),
    "Bb": (46, 41, (62, 65, 70)), "C": (48, 43, (60, 64, 67)), "Gm": (43, 38, (62, 67, 70)),
    "A7": (45, 40, (61, 67, 69)), "F": (41, 48, (60, 65, 69)),
}

# Original tunes. Each inner list is one bar of (note, beats).
HERO = [
    [(57, 1), (62, 1.5), (64, .5), (66, 1)], [(69, 3), (0, .5), (66, .5)],
    [(67, 1.5), (66, .5), (64, 1), (62, 1)], [(64, 3), (57, 1)],
    [(62, 1.5), (64, .5), (66, 1), (69, 1)], [(74, 2), (71, 1), (69, 1)],
    [(67, .75), (66, .25), (64, 1), (61, 1), (64, 1)], [(62, 3), (0, 1)],
]
HERO_CHORDS = ["D", "D", "G", "A", "Bm", "G", "A7", "D"]
SWAGGER = [
    [(70, 1), (0, .5), (69, .5), (70, 1), (74, 1)], [(72, 1.5), (70, .5), (69, 2)],
    [(67, 1), (0, .5), (66, .5), (67, 1), (70, 1)], [(69, 3), (0, 1)],
    [(70, 1), (0, .5), (69, .5), (70, 1), (74, 1)], [(76, 1.5), (74, .5), (72, 2)],
    [(71, 1), (69, 1), (67, 1), (64, 1)], [(69, 2), (61, 1), (64, 1)],
]
SWAGGER_CHORDS = ["Bb", "F", "Gm", "D", "Bb", "C", "Em", "A7"]
DRIFT = [
    [(78, 2), (76, 1), (74, 1)], [(73, 3), (0, 1)], [(74, 2), (71, 1), (69, 1)], [(66, 3), (0, 1)],
    [(67, 1), (69, 1), (71, 1), (74, 1)], [(76, 2), (73, 2)], [(74, 1), (76, .5), (74, .5), (73, 1), (69, 1)],
    [(74, 3), (0, 1)],
]
DRIFT_CHORDS = ["D", "F#m", "G", "D", "Em", "A", "A7", "D"]


def march(song, names, start=0, loud=1.0):
    for bar, name in enumerate(names):
        low, fifth, notes = CHORDS[name]
        at = start + bar * 4
        for off, note, gain in ((0, low, .4), (2, fifth, .3), (3.5, fifth, .16)):
            song.add(drum(note), at + off, gain * loud)
        for k, note in enumerate(notes):
            song.add(strings(note, 3.8 * song.beat), at, .085 * loud, .5 - .5 * k)
        for off in (1, 3, 3.5):
            song.add(brass(low + 12, .22, .6), at + off, .1 * loud, -.3)
        for off in (1, 2, 2.5, 2.75, 3) if bar % 2 else (1, 3):
            song.add(snare(), at + off, .06 * loud, .2)


def cruise(song, names, start=0, pulse=True):
    """The engine room on a quiet watch: a harp that climbs, and strings a long way off."""
    for bar, name in enumerate(names):
        low, fifth, notes = CHORDS[name]
        at = start + bar * 4
        song.add(strings(low, 3.9 * song.beat), at, .13)
        for k, note in enumerate(notes):
            song.add(strings(note, 3.9 * song.beat), at, .05, .5 - .5 * k)
        climb = (low + 12, fifth + 12 if fifth > low else fifth + 24, *notes)
        for k, step in enumerate((0, 1, 2, 3, 4, 3, 2, 1)):
            song.add(harp(climb[step]), at + k * .5, .13 if k % 4 else .17, -.45 + .11 * k)
        if pulse:
            song.add(drum(low, .6), at, .16)
            song.add(drum(fifth, .6), at + 2.5, .09)


def title_music():
    song = Song(116, 32 * 4)
    for k, names in enumerate((HERO_CHORDS, SWAGGER_CHORDS, HERO_CHORDS, DRIFT_CHORDS)):
        march(song, names, k * 32, .7 if k == 3 else 1)
    song.tune(0, HERO, brass, .24, -.1)
    song.tune(32, SWAGGER, strings, .17, .2)
    song.tune(32, SWAGGER, brass, .1, -.3, -12)
    song.tune(64, HERO, brass, .22, -.15)
    song.tune(64, HERO, brass, .11, .3, 12)
    song.tune(64, HERO, bell, .07, .4, 24)
    song.tune(96, DRIFT, strings, .17, .1)
    # Somebody else is on this ship.
    song.add(theremin((74, 73, 70, 69), song.beat * 1.9), 60, .07, .5)
    save("music_title", song.echoed(.75, .13), .58)


def play_music():
    # Two minutes and more go by before anything is heard twice, and the tunes often rest.
    song = Song(88, 48 * 4)
    parts = [DRIFT_CHORDS, HERO_CHORDS, SWAGGER_CHORDS, DRIFT_CHORDS, HERO_CHORDS, SWAGGER_CHORDS]
    for k, names in enumerate(parts):
        cruise(song, names, k * 32, k % 3 != 0)
    soft = cache(lambda note, length: brass(note, length, 0.1))
    song.tune(0, DRIFT, bell, .1, .25)
    song.tune(32, HERO, soft, .15, -.2)
    song.tune(64, SWAGGER, harp, .17, .2)
    song.tune(96, DRIFT, strings, .11, .1, -12)
    song.tune(128, HERO, harp, .18, -.2, 12)
    song.tune(160, SWAGGER, soft, .13, -.1, -12)
    save("music_play", song.echoed(.75, .16), .5)


def jingle(name, bpm, notes, tail):
    song = Song(bpm, notes[-1][0] + tail)
    for beat, chord, length in notes:
        for k, note in enumerate(chord):
            song.add(brass(note, length * song.beat), beat, .16, (k - 1) * .4)
            song.add(strings(note + 12, length * song.beat), beat, .06, (1 - k) * .4)
        song.add(drum(chord[0] - 24), beat, .4)
    save(name, reverb(song.mix.mean(axis=1), 1.1, .2), .62)


if __name__ == "__main__":
    into("moon-cheese")
    effects()
    title_music()
    play_music()
    jingle("jingle_win", 126, [(0, (57, 62, 66), .3), (.33, (57, 62, 66), .3), (.66, (57, 62, 66), .3),
                               (1, (59, 62, 67), 1), (2, (61, 64, 69), .9), (3, (62, 67, 71), .45),
                               (3.5, (64, 69, 73), .45), (4, (62, 69, 74), 3)], 6)
    # A grand descent, with a wrong turning, and home in time for tea.
    jingle("jingle_lose", 108, [(0, (62, 65, 69), .8), (1, (60, 64, 67), .8), (2, (58, 62, 65), .8),
                                (3, (57, 61, 64), 1.4), (5, (57, 61, 67), .4), (5.5, (57, 62, 66), 2)], 5)
