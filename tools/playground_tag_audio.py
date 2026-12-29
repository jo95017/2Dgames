"""Synthesise every sound in Playground Tag. Needs numpy and ffmpeg.

    python3 tools/playground_tag_audio.py                 # everything
    python3 tools/playground_tag_audio.py music_title     # only the sounds named

All tunes are original. Notes that ring past the end of a tune are wrapped round to its
start, so the music loops without a seam.
"""

from functools import cache

import numpy as np

from synth import RATE, decay, drive, fade_out, into, noise, reverb, save, seconds, sweep


def pitch(note):
    return 440 * 2 ** ((note - 69) / 12)


# --- instruments, as a classroom might have ----------------------------------

@cache
def xylophone(note, length):
    size = min(length + .25, .8)
    t = seconds(size)
    f = pitch(note)
    bar = np.sin(2 * np.pi * f * t) * np.exp(-t * 7)
    bar += .35 * np.sin(2 * np.pi * f * 3 * t) * np.exp(-t * 16)
    bar += .12 * np.sin(2 * np.pi * f * 6.2 * t) * np.exp(-t * 40)
    knock = noise(size, 800, 4000) * np.exp(-t * 180)
    return fade_out((bar + .15 * knock) * np.minimum(t / .002, 1), .05)


@cache
def recorder(note, length):
    t = seconds(length + .08)
    f = pitch(note)
    wobble = .004 * np.minimum(t / .3, 1) * np.sin(2 * np.pi * 5.2 * t)
    phase = 2 * np.pi * np.cumsum(f * (1 + wobble)) / RATE
    tone = np.sin(phase) + .22 * np.sin(2 * phase) + .12 * np.sin(3 * phase)
    breath = noise(length + .08, f * .9, f * 2.5) * .05
    shape = np.minimum(t / .03, 1) * np.minimum((t[-1] - t) / .08, 1) * (.8 + .2 * np.exp(-t * 5))
    return (tone + breath) * shape * .7


@cache
def plucked(note, length):
    """A string plucked with a finger."""
    size = max(length, .3) + .3
    t = seconds(size)
    f = pitch(note)
    wave = sum(np.sin(2 * np.pi * f * k * t) / k ** 1.3 * np.exp(-t * (3.5 + 2.2 * k))
               for k in range(1, 9) if f * k < 9000)
    return fade_out(wave * np.minimum(t / .003, 1), .1)


@cache
def tuba(note, length):
    t = seconds(length + .06)
    f = pitch(note)
    wave = sum(np.sin(2 * np.pi * f * k * t) / k ** 1.6 for k in range(1, 7))
    return wave * np.minimum(t / .02, 1) * np.exp(-t * 3) * np.minimum((t[-1] - t) / .06, 1)


def clap():
    t = seconds(.18)
    hands = sum(np.exp(-np.maximum(t - d, 0) * 90) * (t >= d) for d in (0, .011, .021))
    return fade_out(noise(.18, 900, 5200) * hands)


def shaker():
    return fade_out(noise(.07, 5000, 12000) * decay(.07, 55, .012))


def block():
    return fade_out(sweep(.09, 1150, 980) * decay(.09, 60))


def skip():
    """A skipping rope brushing the ground."""
    return fade_out(noise(.2, 600, 3200, -.3) * np.exp(-((seconds(.2) - .07) / .035) ** 2))


class Song:
    """Notes placed on a beat grid. Tails wrap to the start, so the song loops."""

    def __init__(self, bpm, beats):
        self.beat = 60 / bpm
        self.mix = np.zeros((int(round(beats * self.beat * RATE)), 2))

    def add(self, wave, beat, gain=1.0, pan=0.0):
        start = int(beat * self.beat * RATE)
        where = (start + np.arange(wave.size)) % self.mix.shape[0]
        self.mix[where, 0] += wave * gain * (1 - pan) / 2
        self.mix[where, 1] += wave * gain * (1 + pan) / 2

    def tune(self, start, notes, player, gain, pan=0.0, shift=0):
        """Plays (note, beats) pairs one after another. A note of 0 is a rest."""
        for note, beats in notes:
            if note:
                self.add(player(note + shift, beats * self.beat * .92), start, gain, pan)
            start += beats

    def in_a_hall(self, length=1.0, wet=.2):
        """Adds an echo that wraps round, so the loop has no seam."""
        n = self.mix.shape[0]
        heard = self.mix.copy()
        for ear in range(2):
            tail = noise(length, 200, 5000) * np.exp(-seconds(length) * 5 / length)
            tail /= np.sqrt((tail ** 2).sum())
            echo = np.fft.irfft(np.fft.rfft(self.mix.mean(axis=1)) * np.fft.rfft(tail, n), n)
            heard[:, ear] += wet * echo
        return heard / np.abs(heard).max()


# --- the tunes ----------------------------------------------------------------
# In a skipping six-eight: a bar is two beats, and a beat is three quavers of a third.

Q = 1 / 3
L = 2 / 3

CHORDS = {
    "G": (43, (59, 62, 67)), "C": (48, (60, 64, 67)), "D": (50, (57, 62, 66)),
    "D7": (50, (60, 62, 66)), "Em": (40, (59, 64, 67)), "Am": (45, (60, 64, 69)),
    "Bm": (47, (59, 62, 66)), "A7": (45, (61, 64, 67)),
}

SKIPPING = [
    [(74, L), (71, Q), (74, L), (76, Q)], [(74, Q), (71, Q), (69, Q), (67, 1)],
    [(72, L), (71, Q), (72, L), (76, Q)], [(74, 1), (71, L), (0, Q)],
    [(74, L), (71, Q), (74, L), (79, Q)], [(78, Q), (76, Q), (74, Q), (76, 1)],
    [(74, L), (72, Q), (71, L), (69, Q)], [(67, 1), (67, L), (0, Q)],
]
SKIPPING_CHORDS = ["G", "G", "C", "G", "G", "Em", "D7", "G"]

CHASING = [
    [(76, Q), (76, Q), (76, Q), (76, L), (79, Q)], [(78, L), (74, Q), (71, 1)],
    [(72, Q), (72, Q), (72, Q), (72, L), (76, Q)], [(74, 1), (0, Q), (71, Q), (74, Q)],
    [(76, Q), (76, Q), (76, Q), (76, L), (79, Q)], [(81, L), (78, Q), (74, 1)],
    [(79, L), (76, Q), (73, L), (76, Q)], [(74, 1), (74, Q), (76, Q), (78, Q)],
]
CHASING_CHORDS = ["Em", "Bm", "C", "G", "Em", "D", "A7", "D7"]

HOME = [
    [(79, L), (74, Q), (71, L), (74, Q)], [(76, Q), (74, Q), (72, Q), (71, 1)],
    [(72, L), (76, Q), (79, L), (76, Q)], [(74, L), (71, Q), (74, 1)],
    [(79, L), (74, Q), (71, L), (74, Q)], [(76, L), (79, Q), (78, L), (76, Q)],
    [(74, Q), (76, Q), (74, Q), (72, Q), (71, Q), (69, Q)], [(67, 1), (67, Q), (0, L)],
]
HOME_CHORDS = ["G", "C", "C", "G", "G", "Em", "D7", "G"]


def flat(bars):
    return [note for bar in bars for note in bar]


def accompany(song, start, chords, bounce):
    for bar, name in enumerate(chords):
        root, chord = CHORDS[name]
        beat = start + bar * 2
        fifth = root + 7 if root < 45 else root - 5
        song.add(tuba(root, .5 * song.beat), beat, .55)
        song.add(tuba(fifth, .5 * song.beat), beat + 1, .42)
        for half in (0, 1):
            for i, note in enumerate(chord):
                song.add(plucked(note, .2), beat + half + L, .13 * bounce, (i - 1) * .5)
                if half and bounce > 1:
                    song.add(plucked(note, .2), beat + half + Q, .06, (i - 1) * -.5)


def play_music():
    """A skipping game in G, at a brisk run."""
    song = Song(126, 96)
    parts = [(SKIPPING, SKIPPING_CHORDS), (SKIPPING, SKIPPING_CHORDS), (CHASING, CHASING_CHORDS),
             (HOME, HOME_CHORDS), (CHASING, CHASING_CHORDS), (HOME, HOME_CHORDS)]
    for i, (bars, chords) in enumerate(parts):
        start = i * 16
        lead, other = (recorder, xylophone) if i in (1, 3) else (xylophone, recorder)
        song.tune(start, flat(bars), lead, .5 if lead is xylophone else .32, -.2)
        if i in (3, 5):
            song.tune(start, flat(bars), other, .2, .35, 12 if other is xylophone else -12)
        accompany(song, start, chords, 1.0 if i < 2 else 1.25)

    claps, shake, wood, rope = clap(), shaker(), block(), skip()
    for beat in range(96):
        song.add(rope, beat, .12, .3 if beat % 2 else -.3)
        for k in range(3):
            song.add(shake, beat + k * Q, .07 if k else .11, .4)
        if beat % 2 and beat >= 16:
            song.add(claps, beat, .16, -.1)
        if beat % 8 == 7:
            for k in range(3):
                song.add(wood, beat + k * Q, .12, .5)
    save("music_play", drive(song.in_a_hall(), 1.2), .62)


def title_music():
    """The same playground before the bell: slower, on plucked strings and a recorder."""
    song = Song(96, 64)
    for i, (bars, chords, lead) in enumerate([
            (HOME, HOME_CHORDS, xylophone), (SKIPPING, SKIPPING_CHORDS, recorder),
            (CHASING, CHASING_CHORDS, recorder), (HOME, HOME_CHORDS, xylophone)]):
        start = i * 16
        song.tune(start, flat(bars), lead, .46 if lead is xylophone else .3, -.15)
        if i == 3:
            song.tune(start, flat(bars), recorder, .15, .3, -12)
        accompany(song, start, chords, 1.0)
        for bar, name in enumerate(chords):
            for k, note in enumerate(CHORDS[name][1]):
                song.add(plucked(note + 12, .4), start + bar * 2 + k * Q, .09, .5)
    shake = shaker()
    for beat in range(64):
        song.add(shake, beat + L, .06, .4)
    save("music_title", drive(song.in_a_hall(1.5, .28), 1.1), .58)


def jingles():
    win = Song(132, 9)
    win.tune(0, [(67, Q), (71, Q), (74, Q), (79, L), (74, Q), (79, L), (83, Q), (86, 2)], xylophone, .5)
    win.tune(0, [(67, Q), (71, Q), (74, Q), (79, L), (74, Q), (79, L), (83, Q), (86, 2)], recorder, .22, .2, -12)
    for beat, name in ((1, "G"), (2, "C"), (3, "G")):
        for note in CHORDS[name][1]:
            win.add(plucked(note, .8), beat, .2)
        win.add(tuba(CHORDS[name][0], .8), beat, .5)
    win.add(clap(), 3, .3)
    save("jingle_win", reverb(fade_out(win.mix.mean(axis=1), .3), .9, .2), .6)

    lose = Song(100, 8)
    lose.tune(0, [(74, L), (71, Q), (72, L), (69, Q), (67, 2)], recorder, .32)
    lose.tune(0, [(74, L), (71, Q), (72, L), (69, Q), (67, 2)], xylophone, .3, .2, -12)
    for beat, name in ((0, "Em"), (1, "Am"), (2, "G")):
        for note in CHORDS[name][1]:
            lose.add(plucked(note, 1), beat, .2)
    save("jingle_lose", reverb(fade_out(lose.mix.mean(axis=1), .3), .9, .2), .5)


# --- effects -------------------------------------------------------------------

def chime(notes, step, player=xylophone, length=.3):
    """Notes one after another, each ringing over the next."""
    out = np.zeros(int((step * len(notes) + 1.0) * RATE))
    for i, note in enumerate(notes):
        wave = player(note, length)
        start = int(i * step * RATE)
        out[start:start + wave.size] += wave
    end = np.nonzero(np.abs(out) > 1e-4)[0][-1] + 1
    return fade_out(out[:end], .04)


def bell():
    """A hand bell, rung hard."""
    out = np.zeros(int(2.2 * RATE))
    for i in range(9):
        t = seconds(.7)
        ring = sum(a * np.sin(2 * np.pi * f * t) * np.exp(-t * r) for f, a, r in
                   ((1180, 1, 7), (2390, .6, 9), (3110, .4, 12), (4720, .25, 18)))
        ring += .4 * noise(.7, 2500, 8000) * np.exp(-t * 90)
        start = int(i * .155 * RATE)
        out[start:start + ring.size] += ring * (1 if i % 2 else .8)
    return fade_out(out * np.minimum(1, (2.2 - seconds(2.2)) / .6), .2)


def cheer():
    """A few children, as short wobbling vowels."""
    out = np.zeros(int(1.3 * RATE))
    for i, base in enumerate((392, 440, 494, 523, 587, 659)):
        t = seconds(1.0)
        glide = base * (1 + .16 * np.sin(np.pi * t / 1.0)) * (1 + .012 * np.sin(2 * np.pi * (6 + i * .4) * t))
        phase = 2 * np.pi * np.cumsum(glide) / RATE
        voice = sum(np.sin(k * phase) * np.exp(-((base * k - 900) / 700) ** 2) for k in range(1, 7))
        voice *= np.minimum(t / .08, 1) * np.minimum((1.0 - t) / .35, 1)
        start = int(i * .035 * RATE)
        out[start:start + voice.size] += voice
    return reverb(fade_out(out, .1), .5, .25)


def effects():
    save("marble", fade_out(xylophone(79, .12)[:int(.3 * RATE)], .08), .5)
    save("treat_arrives", chime((83, 86, 91), .08), .45)
    save("treat", chime((67, 71, 74, 79, 83, 86), .055), .6)

    pat = noise(.12, 300, 2600) * decay(.12, 45)
    save("tag", fade_out(pat + .5 * sweep(.12, 520, 700) * decay(.12, 30)), .5)
    slap = np.zeros(int(.7 * RATE))
    slap[:pat.size] += pat
    for i, note in enumerate((74, 79, 83)):
        wave = xylophone(note, .2)
        start = int((.04 + i * .07) * RATE)
        size = min(wave.size, slap.size - start)
        slap[start:start + size] += .7 * wave[:size]
    save("tagged_them", fade_out(slap, .1), .65)
    slap = np.zeros(int(.7 * RATE))
    slap[:pat.size] += pat
    for i, note in enumerate((74, 70, 65)):
        wave = recorder(note, .13)
        start = int((.04 + i * .12) * RATE)
        slap[start:start + wave.size] += .7 * wave
    save("tagged_me", fade_out(slap, .1), .6)

    save("count", fade_out(xylophone(67, .15) + .5 * plucked(55, .1)[:xylophone(67, .15).size], .05), .5)
    save("chase", chime((79, 84), .09, recorder, .12), .5)
    rush = noise(.4, 500, 4200) * np.exp(-((seconds(.4) - .12) / .09) ** 2)
    save("dash", fade_out(rush + .3 * sweep(.4, 280, 620) * decay(.4, 9, .03)), .45)
    save("star_lost", chime((76, 71, 67), .1, xylophone, .15), .5)
    save("star_won", chime((79, 83, 86, 91), .07), .55)
    save("tick", fade_out(block() + .3 * sweep(.09, 2300, 2100) * decay(.09, 90)), .45)
    save("bump", fade_out(sweep(.22, 210, 110) * decay(.22, 16)), .5)
    save("bell", reverb(bell(), .5, .15), .6)
    save("cheer", cheer(), .5)
    save("ui_move", fade_out(xylophone(74, .05)[:int(.12 * RATE)], .06), .35)
    save("ui_select", chime((74, 79), .06, xylophone, .1), .4)


if __name__ == "__main__":
    into("playground-tag")
    effects()
    play_music()
    title_music()
    jingles()
