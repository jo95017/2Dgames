"""Synthesise every sound in Gem Drop. Needs numpy and ffmpeg.

    python3 tools/gem_drop_audio.py                 # everything
    python3 tools/gem_drop_audio.py music_play      # only the sounds named

All of it is original, and in D major, so that chimes set off by the player are always
in tune with the music. Notes wrap round the end of a song, so it loops without a seam.
"""

from functools import cache

import numpy as np

from synth import RATE, decay, fade_out, into, noise, reverb, save, seconds, sweep


def pitch(note):
    return 440 * 2 ** ((note - 69) / 12)


# --- instruments -------------------------------------------------------------

@cache
def chime(note, length=2.6, bright=1.0):
    """A small glass bell: partials that are not quite harmonics, the high ones brief."""
    t = seconds(length)
    wave = np.zeros(t.size)
    for ratio, loud, fade in ((1, 1, 1.7), (2.0, .32, 2.6), (2.76, .26 * bright, 4.2),
                              (5.4, .13 * bright, 8), (8.93, .05 * bright, 14)):
        if pitch(note) * ratio < 14000:
            wave += loud * np.sin(2 * np.pi * pitch(note) * ratio * t) * np.exp(-t * fade)
    return fade_out(wave * np.minimum(t / .003, 1), .3)


@cache
def harp(note, length=1.8):
    """A plucked string: every harmonic at once, the high ones dying first."""
    t = seconds(length)
    wave = sum(np.sin(2 * np.pi * pitch(note) * k * t + k) / k ** 1.5 * np.exp(-t * (1.6 + .9 * k))
               for k in range(1, 11) if pitch(note) * k < 10000)
    return fade_out(wave * np.minimum(t / .004, 1), .3)


@cache
def pad(note, length):
    """Soft held voices, a little out of tune with each other."""
    length += 1.4
    t = seconds(length)
    swell = np.minimum(t / 1.1, 1) * np.minimum((length - t) / 1.4, 1)
    wave = np.zeros(t.size)
    for voice, tune in enumerate((.9978, 1, 1.0023)):
        for k in range(1, 6):
            wave += np.sin(2 * np.pi * pitch(note) * tune * k * t + voice * 2 + k) / k ** 2
    return wave * swell / 3


@cache
def bass(note, length):
    t = seconds(length)
    wave = np.sin(2 * np.pi * pitch(note) * t) + .25 * np.sin(4 * np.pi * pitch(note) * t)
    return fade_out(wave * np.minimum(t / .03, 1) * np.exp(-t * .9), .2)


# --- music -------------------------------------------------------------------

class Song:
    """Notes placed on a beat grid. Tails wrap to the start, so the song loops."""

    def __init__(self, bpm, beats):
        self.beat = 60 / bpm
        self.mix = np.zeros((int(beats * self.beat * RATE), 2))

    def add(self, wave, beat, gain=1.0, pan=0.0):
        start = int(beat * self.beat * RATE)
        where = (start + np.arange(wave.size)) % self.mix.shape[0]
        self.mix[where, 0] += wave * gain * (1 - pan) / 2
        self.mix[where, 1] += wave * gain * (1 + pan) / 2

    def tune(self, start, bars, player, gain, pan=0.0, shift=0):
        """Plays (note, beats) pairs one after another. A note of 0 is a rest."""
        for bar in bars:
            for note, beats in bar:
                if note:
                    self.add(player(note + shift), start, gain, pan)
                start += beats

    def in_a_cave(self, length=3.0, wet=.5):
        """Adds an echo that wraps round, so the loop has no seam."""
        n = self.mix.shape[0]
        heard = self.mix.copy()
        for ear in range(2):
            tail = noise(length, 200, 3800) * np.exp(-seconds(length) * 5 / length)
            tail /= np.sqrt((tail ** 2).sum())
            echo = np.fft.irfft(np.fft.rfft(self.mix.mean(axis=1)) * np.fft.rfft(tail, n), n)
            heard[:, ear] += wet * echo
        return heard


# Chords, as a bass note and four notes for the harp to climb.
CHORDS = {
    "D": (38, (62, 66, 69, 74)), "Bm": (35, (59, 62, 66, 71)), "G": (43, (59, 62, 67, 71)),
    "A": (45, (57, 61, 64, 69)), "F#m": (42, (57, 61, 66, 69)), "Em": (40, (59, 64, 67, 71)),
    "Gmaj": (43, (62, 66, 67, 71)), "Asus": (45, (57, 62, 64, 69)),
}

# Each inner list is one bar of (note, beats).
PLAY_A = [
    [(78, 2), (81, 1), (78, 1)], [(76, 1), (74, 3)],
    [(79, 2), (78, 1), (76, 1)], [(76, 1), (73, 1), (69, 2)],
    [(74, 1), (78, 1), (81, 2)], [(81, 1), (78, 1), (73, 2)],
    [(74, 1), (76, 1), (78, 1), (79, 1)], [(76, 4)],
]
PLAY_A_CHORDS = ["D", "Bm", "G", "A", "D", "F#m", "Gmaj", "Asus"]
PLAY_B = [
    [(83, 2), (79, 2)], [(81, 1), (76, 1), (73, 2)],
    [(78, 1), (81, 1), (85, 2)], [(83, 1), (78, 3)],
    [(79, 1), (83, 1), (86, 2)], [(85, 1), (81, 1), (76, 2)],
    [(78, 1), (76, 1), (74, 2)], [(0, 4)],
]
PLAY_B_CHORDS = ["Em", "A", "F#m", "Bm", "G", "A", "D", "D"]
PLAY_C_CHORDS = ["Gmaj", "D", "Em", "Bm", "Gmaj", "D", "Asus", "A"]
PLAY_C = [
    [(0, 2), (83, 1), (81, 1)], [(78, 4)], [(0, 2), (79, 1), (78, 1)], [(74, 4)],
    [(0, 2), (78, 1), (79, 1)], [(81, 3), (86, 1)], [(85, 2), (83, 2)], [(81, 4)],
]

TITLE = [
    [(74, 1.5), (76, .5), (78, 2)], [(81, 3), (78, 1)],
    [(79, 1.5), (78, .5), (76, 1), (74, 1)], [(76, 4)],
    [(78, 1.5), (79, .5), (81, 2)], [(83, 3), (78, 1)],
    [(79, 1), (81, 1), (83, 1), (86, 1)], [(85, 2), (81, 2)],
    [(86, 2), (85, 1), (83, 1)], [(81, 2), (78, 2)],
    [(79, 2), (78, 1), (76, 1)], [(78, 1), (73, 3)],
    [(74, 1), (76, 1), (79, 2)], [(78, 1), (76, 1), (73, 2)],
    [(74, 4)], [(0, 4)],
]
TITLE_CHORDS = ["D", "Bm", "G", "A", "D", "Bm", "G", "A",
                "Gmaj", "D", "Em", "F#m", "G", "A", "D", "Asus"]


def accompany(song, start, names, climb, gain):
    """Pads, a low note, and a harp that climbs each chord in the order given."""
    for bar, name in enumerate(names):
        beat = start + bar * 4
        root, notes = CHORDS[name]
        song.add(bass(root, 4 * song.beat), beat, .5 * gain)
        for i, note in enumerate(notes[:3]):
            song.add(pad(note, 4 * song.beat), beat, .13 * gain, (i - 1) * .7)
        for step, i in enumerate(climb):
            if i is not None:
                note = notes[i % 4] + 12 * (i // 4)
                song.add(harp(note), beat + step / 2, (.34 if step else .42) * gain,
                         .45 * np.sin(step * 1.3))


def play_music():
    """Unhurried, 82 bpm: three eight-bar tunes for chimes over a harp."""
    song = Song(82, 24 * 4)
    accompany(song, 0, PLAY_A_CHORDS, (0, 1, 2, 3, 4, 3, 2, 1), .9)
    accompany(song, 32, PLAY_B_CHORDS, (0, 2, 1, 3, 2, 4, 3, 2), .95)
    accompany(song, 64, PLAY_C_CHORDS, (0, None, 2, None, 3, None, 4, None), .85)
    song.tune(0, PLAY_A, chime, .4, -.2)
    song.tune(32, PLAY_B, chime, .38, .2)
    song.tune(32, PLAY_B, harp, .25, -.3, -12)
    song.tune(64, PLAY_C, chime, .36, 0)
    # Drops of water, in tune, where the melody rests.
    for beat, note in ((29.5, 93), (30.5, 90), (60, 86), (61, 90), (62, 93), (63, 98),
                       (68, 93), (76, 90), (94, 88), (95, 93)):
        song.add(chime(note, 1.6), beat, .1, .6 if note % 2 else -.6)
    save("music_play", song.in_a_cave(), .6)


def title_music():
    """Broader, 72 bpm: one sixteen-bar tune, with a second bell below it."""
    song = Song(72, 16 * 4)
    accompany(song, 0, TITLE_CHORDS, (0, 1, 2, 3, 4, 5, 4, 3), 1)
    song.tune(0, TITLE, chime, .42, -.15)
    song.tune(32, TITLE[8:], chime, .22, .4, -12)
    song.tune(0, TITLE[:8], harp, .22, .3, -12)
    for beat, note in ((60, 86), (60.5, 90), (61, 93), (61.5, 98), (62, 100), (62.5, 97)):
        song.add(chime(note, 1.8), beat, .1, .4)
    save("music_title", song.in_a_cave(3.4, .55), .6)


def jingle(name, notes, length):
    """Notes as (seconds, note, loudness)."""
    mix = np.zeros(int(length * RATE))
    for start, note, gain in notes:
        for player, share in ((chime, 1), (harp, .6)):
            wave = player(note) * gain * share
            at = int(start * RATE)
            wave = wave[:mix.size - at]
            mix[at:at + wave.size] += wave
    save(name, reverb(fade_out(mix, .4), 1.6, .35), .6)


# --- effects -----------------------------------------------------------------

def ring(notes, gap, length, bright=1.0):
    """Chimes a moment apart."""
    mix = np.zeros(int((length + gap * len(notes)) * RATE))
    for i, note in enumerate(notes):
        wave = chime(note, length, bright)
        at = int(i * gap * RATE)
        mix[at:at + wave.size] += wave
    return mix


def grit(length, low, high, fade):
    return noise(length, low, high) * decay(length, fade)


def effects():
    save("ui_move", fade_out(chime(86, .25, .5) * decay(.25, 14)), .3)
    save("ui_select", fade_out(ring((81, 86), .07, .5) * decay(.64, 3)), .4)

    save("pick", fade_out(chime(81, .3) * decay(.3, 9)), .4)
    save("swap", fade_out(.6 * sweep(.2, 420, 760) * decay(.2, 18, .02)
                          + .5 * grit(.2, 1200, 6000, 22)), .4)
    knock = sweep(.12, 300, 190) * decay(.12, 26)
    save("slide_back", fade_out(np.concatenate([knock, .7 * knock])), .4)
    save("land", fade_out(sweep(.1, 900, 640) * decay(.1, 55) + .3 * grit(.1, 2500, 8000, 70)), .35)

    shatter = np.pad(grit(.5, 4000, 12000, 11), (0, int(.9 * RATE)))
    clear = ring((74, 78, 81), .035, 1.1)
    size = min(shatter.size, clear.size)
    save("clear", reverb(fade_out(clear[:size] + .3 * shatter[:size], .3), .9, .2), .6)

    save("made", reverb(ring((81, 86, 90, 93), .06, .9), .8, .25), .5)
    rush = sweep(.6, 380, 1900, .7) * decay(.6, 5, .02) + .8 * grit(.6, 900, 9000, 6)
    save("beam", reverb(fade_out(rush, .1), .7, .25), .5)
    thump = sweep(.7, 170, 55, .5) * decay(.7, 7)
    save("burst", reverb(fade_out(thump + .5 * grit(.7, 500, 7000, 9), .1), .8, .25), .65)
    save("prism", reverb(ring((74, 78, 81, 86, 90, 93, 98), .055, 1.2), 1.4, .4), .55)

    crack = .2 * chime(98, .34)
    for at, gain in ((0, 1), (.045, .6), (.09, .4)):
        start = int(at * RATE)
        chip = grit(.12, 2500, 11000, 45) * gain
        crack[start:start + chip.size] += chip
    save("ice", fade_out(crack), .45)

    save("key", reverb(ring((74, 81, 86, 90), .1, 1.4), 1.2, .3), .55)
    save("goal", reverb(ring((78, 81, 86), .09, 1.2), 1.0, .3), .5)
    whirl = noise(.9, 500, 4500) * np.sin(np.pi * np.linspace(0, 1, int(.9 * RATE))) ** 2
    flutter = 1 + .6 * np.sin(2 * np.pi * 13 * seconds(.9))
    save("shuffle", fade_out(whirl * flutter), .4)


if __name__ == "__main__":
    into("gem-drop")
    effects()
    play_music()
    title_music()
    jingle("level_won", [(0, 74, 1), (.14, 78, 1), (.28, 81, 1), (.42, 86, 1),
                         (.7, 83, .8), (.84, 86, 1), (.84, 78, .7)], 2.6)
    jingle("no_moves", [(0, 78, 1), (.28, 76, .9), (.56, 73, .8), (.84, 74, .9), (.84, 66, .7)], 2.6)
    jingle("jingle_win", [(0, 74, 1), (.18, 78, 1), (.36, 81, 1), (.54, 86, 1), (.54, 74, .7),
                          (.9, 83, .9), (1.08, 85, .9), (1.26, 86, 1), (1.26, 81, .8),
                          (1.62, 90, 1), (1.62, 86, .8), (1.62, 62, .9), (1.8, 93, .7),
                          (1.98, 98, .6)], 4.8)
    jingle("jingle_lose", [(0, 81, .9), (.36, 78, .9), (.72, 76, .8), (1.08, 71, .8),
                           (1.44, 74, 1), (1.44, 66, .8), (1.44, 62, .8)], 4.2)
