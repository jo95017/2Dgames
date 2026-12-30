"""Synthesise every sound in Robot Orders. Needs numpy and ffmpeg.

    python3 tools/robot_orders_audio.py                # everything
    python3 tools/robot_orders_audio.py music_play     # only the sounds named

All sounds and tunes are original: a soft pulse wave, a music box and a round bass, in C
major. The music is quiet and even, as this is a game to think in.
"""

from functools import cache

import numpy as np

from synth import (RATE, Song, decay, drive, fade_out, in_turn, into, noise, pitch, reverb, save,
                   seconds, sweep)


# --- instruments -------------------------------------------------------------

@cache
def box(note, length=.4):
    """A music box: a clear note with a metal edge to its start."""
    t = seconds(1.1)
    f = pitch(note)
    wave = (np.sin(2 * np.pi * f * t) * np.exp(-t * 4.5)
            + .35 * np.sin(2 * np.pi * f * 2.01 * t) * np.exp(-t * 8)
            + .14 * np.sin(2 * np.pi * f * 5.4 * t) * np.exp(-t * 26))
    return fade_out(np.minimum(t / .002, 1) * wave, .1)


@cache
def pulse(note, length):
    """A soft pulse wave, as an old computer would sing it."""
    length += .04
    t = seconds(length)
    wobble = 1 + .004 * np.minimum(t / .5, 1) * np.sin(2 * np.pi * 5.2 * t)
    phase = 2 * np.pi * np.cumsum(pitch(note) * wobble) / RATE
    wave = sum(np.sin(np.pi * k * .3) * np.sin(k * phase) / k ** 1.25
               for k in range(1, 12) if pitch(note) * k < 8000)
    return .7 * wave * np.minimum(t / .012, 1) * np.minimum((length - t) / .04, 1) * np.exp(-t * .9)


@cache
def bass(note, length):
    length += .05
    t = seconds(length)
    wave = np.sin(2 * np.pi * pitch(note) * t) + .3 * np.sin(4 * np.pi * pitch(note) * t)
    return wave * np.minimum(t / .008, 1) * np.minimum((length - t) / .05, 1) * np.exp(-t * 1.6)


TICK = fade_out(noise(.045, 4000, 11000) * decay(.045, 90))
KICK = fade_out(sweep(.2, 120, 48, .5) * decay(.2, 16))


def beep(start, end, length, bright=.35):
    wave = sweep(length, start, end)
    return fade_out((wave + bright * np.sign(wave)) * np.hanning(int(length * RATE)) ** .35, .015)


# --- effects -----------------------------------------------------------------

def effects():
    save("write", fade_out(box(79)[:int(.16 * RATE)] + .4 * np.pad(TICK, (0, int(.16 * RATE) - TICK.size))), .42)
    save("rub", fade_out(noise(.13, 700, 4000) * decay(.13, 26, .01)), .35)
    save("refuse", in_turn([beep(196, 190, .09), beep(165, 160, .12)], .1), .36)
    save("go", in_turn([beep(523, 523, .08), beep(784, 790, .16)], .085), .45)
    t = seconds(.3)
    motor = np.sin(2 * np.pi * np.cumsum(150 + 70 * np.sin(np.pi * t / .3)) / RATE)
    motor = (motor + .4 * np.sign(motor)) * np.hanning(t.size) ** .5
    save("move", fade_out(motor + .25 * noise(.3, 800, 3000) * np.hanning(t.size)), .32)
    save("turn", in_turn([.8 * beep(410, 560, .1), .5 * beep(620, 640, .06)], .11), .34)
    save("bump", reverb(fade_out(drive(sweep(.32, 230, 70, .5) * decay(.32, 13)
         + .5 * noise(.32, 400, 3500) * decay(.32, 36), 1.8)), .3, .12), .62)
    save("bolt", reverb(in_turn([box(n) for n in (84, 91)], .07), .5, .18), .5)
    slide = noise(.55, 250, 1600) * np.linspace(.4, 1, int(.55 * RATE))
    slide += .5 * sweep(.55, 90, 210)
    clunk = sweep(.14, 160, 70) * decay(.14, 24)
    save("door", fade_out(in_turn([slide * np.hanning(slide.size) ** .4, 1.6 * clunk], .5)), .5)
    save("sit", in_turn([beep(440, 392, .16), beep(349, 320, .16), beep(262, 175, .4)], .17), .42)
    save("battery", in_turn([beep(330, 247, .22), beep(247, 185, .22), beep(185, 92, .5)], .23), .45)
    rise = sweep(.6, 180, 1100, 1.4) * np.linspace(.2, 1, int(.6 * RATE))
    chord = sum(np.pad(box(n), (int(.03 * i * RATE), int(.03 * (3 - i) * RATE)))
                for i, n in enumerate((72, 76, 79, 84)))
    save("charge", reverb(in_turn([fade_out(.6 * rise, .05), chord], .56), .8, .2), .65)
    save("ui_move", fade_out(box(76)[:int(.12 * RATE)]), .34)
    save("ui_select", fade_out(in_turn([box(n)[:int(.3 * RATE)] for n in (76, 84)], .06)), .44)


# --- music -------------------------------------------------------------------

# A bass note, and the notes that the music box picks over it.
CHORDS = {
    "C": (36, (60, 64, 67, 72)), "F": (41, (60, 65, 69, 72)), "G": (43, (59, 62, 67, 71)),
    "A": (45, (60, 64, 69, 72)), "D": (38, (62, 65, 69, 74)), "E": (40, (59, 64, 67, 71)),
}

# Original tunes. Each inner list is one bar of (note, beats).
THINK = [
    [(76, 1), (79, 1), (84, 1.5), (83, .5)], [(79, 2), (0, 2)],
    [(77, 1), (81, 1), (79, 1), (76, 1)], [(74, 3), (0, 1)],
    [(76, 1), (79, 1), (84, 1.5), (86, .5)], [(88, 2), (84, 1), (0, 1)],
    [(81, 1), (84, .5), (81, .5), (79, 1), (74, 1)], [(72, 3), (0, 1)],
]
THINK_CHORDS = ["C", "E", "F", "G", "A", "F", "D", "C"]
WHIRR = [
    [(81, .5), (0, .5), (81, .5), (84, .5), (81, 1), (79, 1)], [(76, 2), (0, 2)],
    [(77, .5), (0, .5), (77, .5), (81, .5), (77, 1), (76, 1)], [(74, 2), (0, 2)],
    [(81, .5), (0, .5), (81, .5), (84, .5), (86, 1), (84, 1)], [(83, 1), (79, 1), (76, 2)],
    [(77, 1), (76, 1), (74, 1), (71, 1)], [(72, 3), (0, 1)],
]
WHIRR_CHORDS = ["F", "C", "D", "G", "F", "E", "G", "C"]


def backing(song, names, beat=1.0):
    for bar, name in enumerate(names):
        low, notes = CHORDS[name]
        start = bar * 4
        for off, length in ((0, 1.4), (1.5, .4), (2, 1.6)):
            song.add(bass(low, length * song.beat), start + off, .34)
        for k, note in enumerate((0, 1, 2, 3, 2, 1, 2, 1)):
            song.add(box(notes[note]), start + k / 2, .13, .45 * (-1) ** k)
        song.add(KICK, start, .3 * beat)
        song.add(KICK, start + 2.5, .2 * beat)
        for half in range(1, 8, 2):
            song.add(TICK, start + half / 2, .1 * beat, .3)


def play_music():
    names = THINK_CHORDS + WHIRR_CHORDS + THINK_CHORDS + WHIRR_CHORDS
    song = Song(96, len(names) * 4)
    backing(song, names)
    song.tune(0, THINK, box, .3, -.1)
    song.tune(32, WHIRR, pulse, .16, .15)
    song.tune(64, THINK, pulse, .15, -.15)
    song.tune(96, WHIRR, box, .28, .1)
    save("music_play", song.echoed(.75, .22), .5)


def title_music():
    names = WHIRR_CHORDS + THINK_CHORDS
    song = Song(108, len(names) * 4)
    backing(song, names, 1.2)
    song.tune(0, WHIRR, pulse, .18, -.1)
    song.tune(32, THINK, pulse, .15, .1)
    song.tune(32, THINK, box, .2, -.2, 12)
    save("music_title", song.echoed(.5, .22), .56)


def jingle(name, notes, tail):
    song = Song(126, notes[-1][0] + tail)
    for beat, chord, length in notes:
        for i, note in enumerate(chord):
            song.add(pulse(note, length * song.beat), beat, .17, (i - 1) * .4)
            song.add(box(note + 12), beat, .22, (1 - i) * .4)
        song.add(bass(chord[0] - 24, length * song.beat), beat, .35)
    save(name, reverb(song.mix.mean(axis=1), 1.0, .2), .6)


if __name__ == "__main__":
    into("robot-orders")
    effects()
    play_music()
    title_music()
    jingle("jingle_win", [(0, (60, 64, 67), .5), (.5, (60, 64, 67), .5), (1, (65, 69, 72), 1),
                          (2, (67, 71, 74), 1), (3, (60, 67, 76), 3)], 5)
    jingle("jingle_lose", [(0, (65, 69, 72), 1), (1, (64, 67, 72), 1), (2, (62, 65, 69), 1),
                           (3, (60, 64, 67), 3)], 5)
