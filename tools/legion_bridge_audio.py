"""Synthesise every sound in Legion Bridge. Needs numpy and ffmpeg.

    python3 tools/legion_bridge_audio.py                # everything
    python3 tools/legion_bridge_audio.py music_play     # only the sounds named

All sounds and tunes are original: a lyre, reed pipes, horns and a marching drum, in the
Dorian mode on D, which sounds old. The stones' chime climbs the
notes D E G A B with it. The soldiers' voices are synthesised too.
"""

from functools import cache

import numpy as np

from synth import (RATE, Song, decay, drive, fade_out, in_turn, into, noise, pitch, reverb, save,
                   seconds, sweep)


# --- instruments -------------------------------------------------------------

@cache
def lyre(note, length):
    """A plucked gut string, whose high partials die first."""
    length = max(length, .5) + .5
    t = seconds(length)
    wave = sum(np.sin(2 * np.pi * pitch(note) * k * (1 + .0002 * k * k) * t) / k ** 1.2
               * abs(np.sin(k * .7)) * np.exp(-t * (2.4 + 1.1 * k))
               for k in range(1, 14) if pitch(note) * k < 10000)
    return fade_out(np.minimum(t / .002, 1) * wave, .1)


@cache
def pipe(note, length):
    """Two reed pipes a hair apart."""
    length += .06
    t = seconds(length)
    wobble = 1 + .004 * np.minimum(t / .4, 1) * np.sin(2 * np.pi * 5 * t)
    phase = 2 * np.pi * np.cumsum(pitch(note) * wobble) / RATE
    wave = sum(np.sin(k * phase * detune) / k ** 1.3
               for detune in (1, 1.004) for k in (1, 3, 5, 7, 9) if pitch(note) * k < 9000)
    return .5 * wave * np.minimum(t / .03, 1) * np.minimum((length - t) / .06, 1)


@cache
def horn(note, length):
    length += .08
    t = seconds(length)
    swell = np.minimum(t / .06, 1)
    wave = sum(np.sin(2 * np.pi * pitch(note) * k * t) / k * swell ** (k * .7)
               for k in range(1, 10))
    return .6 * drive(wave, 1.2) * np.minimum((length - t) / .08, 1)


DRUM = fade_out(sweep(.35, 110, 62, .5) * decay(.35, 11) + .2 * noise(.35, 150, 900) * decay(.35, 40))
STICK = fade_out(noise(.07, 1200, 5000) * decay(.07, 60) + .4 * sweep(.07, 700, 500) * decay(.07, 70))
JINGLE = fade_out(noise(.16, 5000, 13000) * decay(.16, 26, .004))


# How many different footfalls there are, so that a march does not repeat itself.
TRAMPS = 6


def sandal(chance):
    """A leather sole with nails in it: the heel, then the slap of the toes."""
    def part(low, high, length, rate):
        return noise(length, low, high) * decay(length, rate, .0015)
    tone = chance.uniform(.8, 1.25)
    heel = part(180 * tone, 900 * tone, .07, 60) + .35 * part(2500 * tone, 6500, .07, 95)
    toes = .75 * part(500 * tone, 2600 * tone, .08, 55) + .3 * part(3000, 8000, .08, 80)
    return in_turn([heel, toes], chance.uniform(.022, .045))


def tramp(chance):
    """One step of a column. They keep time as people do: near enough, and never as one."""
    size = int(.42 * RATE)
    mix = np.zeros((size, 2))
    # Evenly spread, then each a little early or late, so that no two feet fall together.
    for slot in np.linspace(0, .15, 9):
        foot = sandal(chance)
        start = int(max(0, slot + chance.uniform(-.009, .009)) * RATE)
        gain, pan = chance.uniform(.45, 1), chance.uniform(-.6, .6)
        mix[start:start + foot.size, 0] += foot * gain * (1 - pan) / 2
        mix[start:start + foot.size, 1] += foot * gain * (1 + pan) / 2
    straps = .1 * JINGLE * chance.uniform(.5, 1)
    at = int(.05 * RATE)
    mix[at:at + straps.size] += straps[:, None] / 2
    return mix


# How many different shouts there are of each word.
SHOUTS = 3

# What a mouth does to say a word: at each moment (seconds), three resonances in hertz, how
# loud the voice is, and how loud the hiss. "Sin" is the left foot and "dex" the right.
WORDS = {
    "sin": ([(.00, 400, 1900, 2600, 0, 0), (.02, 400, 1900, 2600, 0, 1), (.07, 400, 1900, 2600, 0, 1),
             (.085, 420, 2000, 2650, 1, .1), (.18, 440, 2000, 2650, 1, 0), (.2, 290, 1500, 2400, .5, 0),
             (.27, 270, 1400, 2300, .42, 0), (.31, 270, 1400, 2300, 0, 0)], []),
    "dex": ([(.00, 280, 1750, 2650, .15, 0), (.02, 330, 1780, 2650, .3, 0), (.035, 560, 1800, 2600, 1, 0),
             (.15, 610, 1780, 2550, 1, 0), (.168, 480, 1950, 2400, 0, 0), (.21, 480, 1950, 2400, 0, 0),
             (.225, 480, 1950, 2400, 0, .9), (.28, 480, 1950, 2400, 0, .8), (.33, 480, 1950, 2400, 0, 0)],
            # The tongue lets go of the D, and the back of the mouth of the X.
            [(.018, 2600, 5200, .5), (.205, 1500, 3000, .8)]),
}


def shout(word, chance):
    """One man's voice: a buzz with a mouth's resonances, and hiss for the consonants."""
    mouth, bursts = WORDS[word]
    t = seconds(mouth[-1][0] + .03)
    at = [row[0] for row in mouth]
    first, second, third, voice, hiss = (np.interp(t, at, [row[k] for row in mouth])
                                         for k in range(1, 6))
    size = chance.uniform(.92, 1.1)
    high = chance.uniform(125, 205)
    glide = high * np.interp(t, [0, .1, t[-1]], [.92, 1.08, .86])
    glide *= 1 + .012 * np.sin(2 * np.pi * chance.uniform(20, 34) * t)
    phase = 2 * np.pi * np.cumsum(glide) / RATE
    wave = np.zeros(t.size)
    for k in range(1, 34):
        f = glide * k
        ring = sum(gain / (1 + ((f - middle * size) / wide) ** 2)
                   for middle, wide, gain in ((first, 95, 1), (second, 130, .75), (third, 190, .5)))
        # A shout is bright: its overtones fade slowly.
        wave += ring / k ** .35 * np.sin(k * phase + k * k * .3)
    wave = 1.1 * voice * wave / np.abs(wave).max()
    wave += .38 * hiss * noise(t.size / RATE, 4300 * size, 9500)[:t.size]
    for start, low, top, gain in bursts:
        pop = gain * noise(.022, low, top) * decay(.022, 170)
        i = int(start * RATE)
        wave[i:i + pop.size] += pop
    return fade_out(wave, .015)


def shouted(word, chance):
    """The column shouts together, some a little late."""
    mix = np.zeros((int(.46 * RATE), 2))
    for _ in range(8):
        voice = shout(word, chance)
        start = int(chance.uniform(0, .03) * RATE)
        gain, pan = chance.uniform(.5, 1), chance.uniform(-.7, .7)
        mix[start:start + voice.size, 0] += voice * gain * (1 - pan) / 2
        mix[start:start + voice.size, 1] += voice * gain * (1 + pan) / 2
    return mix


# --- effects -----------------------------------------------------------------

def effects():
    save("key", fade_out(noise(.05, 900, 4500) * decay(.05, 90)
         + .7 * sweep(.05, 520, 380) * decay(.05, 80)), .4)
    grind = noise(.5, 200, 1800) * decay(.5, 14, .004)
    save("stone", reverb(fade_out(drive(1.0 * sweep(.5, 140, 62, .4) * decay(.5, 15)
         + .7 * grind, 1.7)), .4, .15), .75)
    save("chime", fade_out(lyre(62, .5) + .5 * lyre(74, .5)), .55)
    t = seconds(.7)
    voice = np.sign(np.sin(2 * np.pi * np.cumsum(92 - 24 * t + 7 * np.sin(2 * np.pi * 9 * t)) / RATE))
    growl = voice * (1 + .5 * np.sin(2 * np.pi * 28 * t))
    growl = np.convolve(growl, np.hanning(60) / 30, "same")
    save("growl", fade_out(growl * np.hanning(t.size) ** .5, .1), .4)
    fan = [sum(horn(n, .15) for n in chord) for chord in ((62, 69), (62, 69), (67, 74))]
    end = sum(horn(n, .9) for n in (62, 69, 74, 78))
    save("built", reverb(in_turn([*fan, end], .16), .9, .22), .65)
    for take in range(1, TRAMPS + 1):
        save(f"tramp_{take}", tramp(np.random.default_rng(take)), .7)
    for word in WORDS:
        for take in range(1, SHOUTS + 1):
            chance = np.random.default_rng(100 + take)
            save(f"{word}_{take}", shouted(word, chance), .7)
    save("scroll", fade_out(noise(.4, 900, 6000) * np.hanning(int(.4 * RATE)) ** .7), .3)
    save("read", reverb(in_turn([lyre(n, .4) for n in (69, 74, 78, 81)], .07), .6, .2), .55)
    save("hush", fade_out(in_turn([lyre(n, .3) for n in (65, 62)], .13)), .4)
    shouts = in_turn([voice[:int(.3 * RATE)] * np.hanning(int(.3 * RATE)) for _ in range(5)], .13)
    shouts = np.convolve(shouts, np.hanning(50) / 25, "same")
    drums = in_turn([DRUM] * 8, .11)
    size = max(shouts.size, drums.size)
    mix = np.zeros(size)
    mix[:shouts.size] += .5 * shouts
    mix[:drums.size] += drums
    save("raid", reverb(drive(mix, 1.5), .5, .18), .7)
    save("ui_move", fade_out(lyre(81, .05)[:int(.12 * RATE)]), .32)
    save("ui_select", fade_out(in_turn([lyre(n, .1)[:int(.25 * RATE)] for n in (74, 81)], .06)), .42)


# --- music -------------------------------------------------------------------

# A drone's bass note, and the notes the lyre picks over it.
CHORDS = {
    "D": (38, (62, 69, 74, 77)), "C": (36, (60, 67, 72, 76)), "G": (43, (62, 67, 71, 79)),
    "A": (45, (64, 69, 72, 76)), "F": (41, (60, 65, 69, 77)), "E": (40, (64, 67, 71, 76)),
}

# Original tunes. Each inner list is one bar of (note, beats).
ROAD = [
    [(74, 1), (69, .5), (72, .5), (74, 1), (77, 1)], [(76, 1), (72, .5), (74, .5), (76, 2)],
    [(74, .5), (76, .5), (77, 1), (76, .5), (74, .5), (72, 1)], [(69, 3), (0, 1)],
    [(74, 1), (69, .5), (72, .5), (74, 1), (77, 1)], [(79, 1), (77, .5), (76, .5), (79, 2)],
    [(77, .5), (76, .5), (74, 1), (72, .5), (69, .5), (72, 1)], [(74, 3), (0, 1)],
]
ROAD_CHORDS = ["D", "C", "F", "A", "D", "G", "C", "D"]
HILL = [
    [(81, 1.5), (79, .5), (77, 1), (76, 1)], [(79, 1.5), (77, .5), (76, 2)],
    [(77, 1), (74, 1), (72, .5), (74, .5), (77, 1)], [(76, 3), (0, 1)],
    [(81, 1.5), (83, .5), (84, 1), (81, 1)], [(83, 1), (79, 1), (76, 2)],
    [(77, .5), (76, .5), (74, 1), (76, 1), (72, 1)], [(74, 3), (0, 1)],
]
HILL_CHORDS = ["F", "C", "D", "A", "F", "G", "C", "D"]


def backing(song, names, drum=1.0):
    for bar, name in enumerate(names):
        low, notes = CHORDS[name]
        start = bar * 4
        song.add(horn(low, 3.6 * song.beat), start, .1)
        for k, pick in enumerate((0, 2, 1, 3, 2, 1, 3, 2)):
            song.add(lyre(notes[pick] - 12, .5 * song.beat), start + k / 2, .2, .3 * (-1) ** k)
        for beat in range(4):
            song.add(DRUM, start + beat, (.42 if beat % 2 == 0 else .26) * drum)
            song.add(JINGLE, start + beat + .5, .07 * drum, .3)
        song.add(STICK, start + 3.5, .14 * drum, .2)
        song.add(STICK, start + 3.75, .1 * drum, .2)


def play_music():
    names = ROAD_CHORDS + HILL_CHORDS + ROAD_CHORDS + HILL_CHORDS
    song = Song(104, len(names) * 4)
    backing(song, names)
    song.tune(0, ROAD, pipe, .2, -.15)
    song.tune(32, HILL, lyre, .42, .15)
    song.tune(64, ROAD, lyre, .4, -.2)
    song.tune(64, ROAD, pipe, .1, .4, -12)
    song.tune(96, HILL, pipe, .19, .1)
    save("music_play", drive(song.echoed(.5, .2), 1.15), .55)


def title_music():
    names = HILL_CHORDS + ROAD_CHORDS
    song = Song(84, len(names) * 4)
    backing(song, names, .6)
    song.tune(0, HILL, lyre, .42, -.1)
    song.tune(32, ROAD, pipe, .19, .1)
    save("music_title", drive(song.echoed(.75, .28), 1.1), .58)


def jingle(name, notes, tail):
    song = Song(120, notes[-1][0] + tail)
    for beat, chord, length in notes:
        for i, note in enumerate(chord):
            song.add(horn(note, length * song.beat), beat, .22, (i - 1) * .4)
            song.add(lyre(note + 12, length * song.beat), beat, .2, (1 - i) * .4)
        song.add(DRUM, beat, .5)
    save(name, reverb(song.mix.mean(axis=1), 1.2, .22), .6)


if __name__ == "__main__":
    into("legion-bridge")
    effects()
    play_music()
    title_music()
    jingle("jingle_win", [(0, (62, 69, 74), .5), (.5, (62, 69, 74), .5), (1, (67, 71, 74), 1),
                          (2, (69, 72, 76), 1), (3, (62, 69, 78), 3)], 5)
    jingle("jingle_lose", [(0, (69, 72, 77), 1), (1, (67, 71, 76), 1), (2, (65, 69, 74), 1),
                           (3, (62, 65, 69), 3)], 5)
