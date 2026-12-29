"""Makes every sound and tune of Word Rocket.

    python3 tools/word_rocket_audio.py            # all of them
    python3 tools/word_rocket_audio.py right      # only some

Needs numpy, and ffmpeg on the PATH. The tunes are original.
"""

from functools import cache

import numpy as np

from synth import RATE, decay, drive, fade_out, into, noise, reverb, save, seconds, sweep


def pitch(note):
    return 440 * 2 ** ((note - 69) / 12)


# --- players -------------------------------------------------------------------

@cache
def bell(note, length):
    """A toy glockenspiel."""
    t = seconds(max(length, .2) + .9)
    f = pitch(note)
    wave = (np.sin(2 * np.pi * f * t) * np.exp(-t * 3.4)
            + .35 * np.sin(2 * np.pi * f * 2.76 * t) * np.exp(-t * 8)
            + .12 * np.sin(2 * np.pi * f * 5.4 * t) * np.exp(-t * 16))
    return fade_out(wave * np.minimum(t / .003, 1), .1)


@cache
def pluck(note, length):
    t = seconds(max(length, .1) + .25)
    f = pitch(note)
    wave = sum(np.sin(2 * np.pi * f * k * t) * np.exp(-t * (4 + 2.6 * k)) / k ** 1.3
               for k in range(1, 9))
    return fade_out(wave * np.minimum(t / .004, 1), .08)


@cache
def warble(note, length):
    """A soft whistling voice with a slow vibrato, like an old space film's."""
    t = seconds(length + .14)
    wobble = .0055 * np.minimum(t / .35, 1) * np.sin(2 * np.pi * 5.2 * t)
    phase = 2 * np.pi * np.cumsum(pitch(note) * (1 + wobble)) / RATE
    blown = np.minimum(t / .05, 1) * np.minimum((length + .14 - t) / .13, 1)
    return blown * (np.sin(phase) + .16 * np.sin(2 * phase) + .07 * np.sin(3 * phase))


@cache
def pad(note, length):
    t = seconds(length + .8)
    f = pitch(note)
    swell = np.minimum(t / .5, 1) * np.minimum((length + .8 - t) / .8, 1)
    return swell * sum(np.sin(2 * np.pi * f * k * tune * t + k) / k ** 1.8
                       for k in range(1, 6) for tune in (.9975, 1.0025)) / 2


@cache
def bass(note, length):
    t = seconds(length + .1)
    f = pitch(note)
    wave = np.sin(2 * np.pi * f * t) + .4 * np.sin(4 * np.pi * f * t) * np.exp(-t * 5)
    return fade_out(wave * np.minimum(t / .008, 1) * np.exp(-t * 2.4), .08)


class Song:
    """Notes placed on a beat grid. Tails wrap to the start, so the song loops."""

    def __init__(self, bpm, beats):
        self.beat = 60 / bpm
        self.mix = np.zeros((int(beats * self.beat * RATE), 2))

    def add(self, wave, beat, gain=1.0, pan=0.0):
        where = (int(beat * self.beat * RATE) + np.arange(wave.size)) % self.mix.shape[0]
        self.mix[where, 0] += wave * gain * (1 - pan) / 2
        self.mix[where, 1] += wave * gain * (1 + pan) / 2

    def tune(self, start, notes, player, gain, pan=0.0, shift=0):
        """Plays (note, beats) pairs one after another. A note of 0 is a rest."""
        for note, beats in notes:
            if note:
                self.add(player(note + shift, beats * self.beat * .94), start, gain, pan)
            start += beats

    def in_a_dome(self, length=1.8, wet=.35):
        """Adds an echo that wraps round, so the loop has no seam."""
        n = self.mix.shape[0]
        heard = self.mix.copy()
        for ear in range(2):
            tail = noise(length, 200, 5000) * np.exp(-seconds(length) * 5 / length)
            tail /= np.sqrt((tail ** 2).sum())
            echo = np.fft.irfft(np.fft.rfft(self.mix.mean(axis=1)) * np.fft.rfft(tail, n), n)
            heard[:, ear] += wet * echo
        return heard / np.abs(heard).max()


# Chords, as a bass note and three notes above it. The tunes are in F, with a raised
# fourth now and then, which gives them their curious lift.
CHORDS = {
    "F": (41, (60, 65, 69)), "G": (43, (59, 62, 67)), "Bb": (46, (58, 62, 65)),
    "C": (48, (60, 64, 67)), "Dm": (50, (57, 62, 65)), "Am": (45, (57, 60, 64)),
    "Gm": (43, (58, 62, 67)),
}

# Each inner list is one bar of (note, beats).
WONDER = [
    [(72, 1.5), (77, .5), (76, 1), (72, 1)], [(74, 1), (71, 1), (67, 2)],
    [(70, 1.5), (74, .5), (77, 1), (74, 1)], [(72, 3), (0, 1)],
    [(69, 1.5), (72, .5), (77, 1), (81, 1)], [(79, 1), (76, 1), (72, 2)],
    [(70, 1), (72, 1), (74, 1), (76, 1)], [(77, 3), (0, 1)],
]
WONDER_CHORDS = ["F", "G", "Bb", "F", "Dm", "C", "Bb", "F"]

DRIFT = [
    [(81, 2), (79, 1), (77, 1)], [(76, 2), (72, 2)],
    [(77, 2), (74, 1), (70, 1)], [(72, 4)],
    [(74, 2), (77, 1), (81, 1)], [(79, 2), (74, 2)],
    [(77, 1), (74, 1), (70, 1), (74, 1)], [(76, 3), (0, 1)],
]
DRIFT_CHORDS = ["Dm", "Am", "Bb", "F", "Dm", "Gm", "Bb", "C"]


def flat(bars):
    return [note for bar in bars for note in bar]


def play_music():
    """Unhurried, for thinking to: 92 bpm, in three parts of eight bars."""
    song = Song(92, 24 * 4)
    chords = WONDER_CHORDS + DRIFT_CHORDS + WONDER_CHORDS
    song.tune(0, flat(WONDER), warble, .30, -.15)
    song.tune(32, flat(DRIFT), bell, .34, .2)
    song.tune(64, flat(WONDER), bell, .26, .25, 12)
    song.tune(64, flat(WONDER), warble, .20, -.2)

    tick = noise(.05, 5000, 12000) * decay(.05, 90)
    for bar, name in enumerate(chords):
        root, notes = CHORDS[name]
        at = bar * 4
        for step, length in ((0, 1.4), (2.5, .5), (3, .9)):
            song.add(bass(root, length * song.beat), at + step, .42)
        for i, note in enumerate(notes):
            song.add(pad(note, 4 * song.beat), at, .085, (i - 1) * .6)
        # A pattern of plucked notes turns over underneath, like something orbiting.
        for step, i in enumerate((0, 1, 2, 1, 0, 2, 1, 2)):
            song.add(pluck(notes[i], .4 * song.beat), at + step / 2, .15, .5 - step / 7)
        for step in (1, 3):
            song.add(tick, at + step, .10, .3)
        song.add(tick, at + 3.5, .05, -.3)
    save("music_play", drive(song.in_a_dome(), 1.1), .55)


def title_music():
    """The same tune, grander and slower."""
    song = Song(84, 64)
    song.tune(0, flat(WONDER), warble, .30, -.1)
    song.tune(0, flat(WONDER), bell, .14, .3, 12)
    song.tune(32, flat(DRIFT), warble, .28, .1)
    song.tune(32, flat(DRIFT), bell, .16, -.3)
    for bar, name in enumerate(WONDER_CHORDS + DRIFT_CHORDS):
        root, notes = CHORDS[name]
        for step in (0, 2):
            song.add(bass(root, 1.7 * song.beat), bar * 4 + step, .42)
        for i, note in enumerate(notes):
            song.add(pad(note, 4 * song.beat), bar * 4, .13, (i - 1) * .7)
            song.add(pluck(note + 12, .5 * song.beat), bar * 4 + 1 + i * .5, .13, (i - 1) * .6)
    save("music_title", drive(song.in_a_dome(2.4, .45), 1.15), .6)


def jingle(name, notes, beats, player):
    song = Song(120, beats)
    for beat, chord, length in notes:
        for note in chord:
            song.add(player(note, length * song.beat), beat, .35)
    save(name, reverb(song.mix.mean(axis=1), 1.4, .3), .6)


# --- effects -------------------------------------------------------------------

def phrase(length, notes):
    """Sounds laid over each other, each from its own moment in seconds."""
    whole = np.zeros(int(length * RATE))
    for start, wave in notes:
        at = int(start * RATE)
        wave = wave[:whole.size - at]
        whole[at:at + wave.size] += wave
    return fade_out(whole, length * .25)


def effects():
    save("right", phrase(.55, [(0, bell(77, .1)), (.07, bell(84, .1))]), .6)
    # Two soft falling notes: a shrug, not a scolding.
    save("wrong", phrase(.55, [(0, warble(62, .08)), (.15, warble(57, .24))]), .4)
    save("again", sweep(.07, 520, 430) * decay(.07, 45), .35)
    save("ui_move", sweep(.05, 700, 820) * decay(.05, 60), .35)
    save("ui_select", phrase(.5, [(0, pluck(72, .05)), (.07, pluck(79, .2))]), .5)

    clunk = (sweep(.22, 210, 95) * decay(.22, 20)
             + .4 * noise(.22, 600, 3500) * decay(.22, 55)
             + .15 * sweep(.22, 1350, 1330) * decay(.22, 30))
    save("part", fade_out(clunk), .6)

    save("hint", phrase(1.1, [(i * .075, bell(note, .1))
                              for i, note in enumerate((89, 86, 84, 81, 79, 77))]), .45)
    save("count", fade_out(warble(72, .13), .05), .45)

    # The engine: it catches, roars, and fades as the ship leaves the air behind.
    t = seconds(6.0)
    build = np.minimum(t / .8, 1) ** 1.6 * np.exp(-np.maximum(t - 1.4, 0) * .85)
    roar = noise(6.0, 40, 420, -.5) + .5 * noise(6.0, 300, 2200) * np.exp(-t * .5)
    flutter = 1 + .25 * np.sin(2 * np.pi * 17 * t) * np.exp(-t * .4)
    rise = .10 * sweep(6.0, 130, 700, .8) * np.exp(-np.maximum(t - 2, 0) * 1.2)
    save("launch", fade_out(drive((roar * flutter + rise) * build, 1.6), .8), .75)

    t = seconds(5.4)
    fall = np.minimum(t / 1.4, 1) * np.minimum((5.4 - t) / 1.2, 1)
    save("rain", noise(5.4, 900, 7000, -.2) * fall * (1 + .15 * np.sin(2 * np.pi * .7 * t)), .3)

    # A voice that opens, climbs and sinks away.
    t = seconds(1.3)
    glide = 250 * 2 ** (.55 * np.sin(np.pi * np.minimum(t / .7, 1) * .5) - 1.1 * np.maximum(t - .5, 0))
    phase = 2 * np.pi * np.cumsum(glide) / RATE
    open_up = np.sin(np.pi * np.minimum(t / 1.3, 1)) ** 1.2
    voice = sum(np.sin(k * phase) * np.exp(-((glide * k - 650) / 420) ** 2) for k in range(1, 9))
    save("yawn", fade_out((voice + .05 * noise(1.3, 500, 3000)) * open_up, .1), .45)

    arrival = Song(150, 6)
    for i, note in enumerate((72, 77, 81, 84)):
        arrival.add(bell(note, .4), i * .5, .4)
        arrival.add(pluck(note - 12, .4), i * .5, .3)
    save("arrive", reverb(arrival.mix.mean(axis=1), 1.0, .25), .55)


if __name__ == "__main__":
    into("word-rocket")
    effects()
    play_music()
    title_music()
    jingle("jingle_win", [(0, (65, 69, 72), .5), (.5, (65, 69, 72), .4), (1, (67, 71, 74), .9),
                          (2, (69, 72, 77), .9), (3, (70, 74, 79), .9),
                          (4, (65, 72, 77, 81), 3)], 8, bell)
    jingle("jingle_lose", [(0, (69, 77), 1), (1, (67, 76), 1), (2, (65, 74), 1),
                           (3, (62, 70), 1), (4, (53, 60, 65, 69), 3)], 8, bell)
