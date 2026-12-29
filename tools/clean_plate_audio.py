"""Synthesise every sound in Clean Plate. Needs numpy and ffmpeg.

    python3 tools/clean_plate_audio.py                 # everything
    python3 tools/clean_plate_audio.py music_title     # only the sounds named

All sounds and tunes are original. The music is a plucked and tooted kitchen band: a
xylophone, plucked strings, a tuba, a whistle, and pots and pans for drums.
"""

from functools import cache

import numpy as np

from synth import RATE, decay, drive, fade_out, into, noise, reverb, save, seconds, sweep


def pitch(note):
    return 440 * 2 ** ((note - 69) / 12)


def tone(length, freq, harmonics=(1,)):
    t = seconds(length)
    return sum(a * np.sin(2 * np.pi * freq * (k + 1) * t) for k, a in enumerate(harmonics))


# --- instruments -------------------------------------------------------------

@cache
def xylophone(note, _length):
    length = .5
    freq = pitch(note)
    bar = tone(length, freq) * decay(length, 9) + .32 * tone(length, freq * 3.0) * decay(length, 22)
    knock = noise(length, 1200, 5000) * decay(length, 160)
    return fade_out(bar + .16 * knock, .05)


@cache
def pluck(note, length):
    """A plucked string: upper harmonics die away first."""
    length = min(length, .5) + .12
    t = seconds(length)
    wave = sum(np.sin(2 * np.pi * pitch(note) * k * t) / k ** 1.3 * np.exp(-t * (5 + 2.2 * k))
               for k in range(1, 9) if pitch(note) * k < 9000)
    return fade_out(wave * np.minimum(t / .003, 1), .05)


@cache
def tuba(note, length):
    length = max(length, .12)
    t = seconds(length)
    blown = np.minimum(t / .025, 1) * np.exp(-t * 2.4) * np.minimum((length - t) / .05, 1)
    wave = sum(np.sin(2 * np.pi * pitch(note) * k * t) / k ** 1.4 for k in range(1, 9))
    return wave * blown


@cache
def whistle(note, length):
    """Slides up into each note and wobbles, like somebody whistling over the washing up."""
    length += .05
    t = seconds(length)
    slide = -.6 * np.exp(-t * 26) + .16 * np.minimum(t / .3, 1) * np.sin(2 * np.pi * 5.6 * t)
    phase = 2 * np.pi * np.cumsum(pitch(note + slide)) / RATE
    breath = np.minimum(t / .03, 1) * np.minimum((length - t) / .06, 1)
    return (np.sin(phase) + .12 * np.sin(2 * phase) + .02 * noise(length, 1500, 6000)) * breath


@cache
def toot(note, length):
    """A buzzy little horn, for silly answers."""
    length = max(length, .1)
    t = seconds(length)
    wave = sum(np.sin(2 * np.pi * pitch(note) * k * t) / k ** .9 for k in range(1, 12, 2)
               if pitch(note) * k < 7000)
    return wave * np.minimum(t / .015, 1) * np.minimum((length - t) / .04, 1) * np.exp(-t * 1.5)


def kitchen():
    pot = (tone(.22, 420) + .6 * tone(.22, 1130) + .3 * tone(.22, 1790)) * decay(.22, 26)
    lid = noise(.09, 5000, 13000) * decay(.09, 52)
    thud = sweep(.24, 130, 52, .5) * decay(.24, 16)
    block = tone(.08, 940) * decay(.08, 60)
    clap = noise(.12, 900, 5200) * decay(.12, 34)
    return pot, lid, thud, block, clap


# --- music -------------------------------------------------------------------

class Song:
    """Notes placed on a beat grid. Tails wrap to the start, so the song loops."""

    def __init__(self, bpm, bars):
        self.beat = 60 / bpm
        self.mix = np.zeros((int(bars * 4 * self.beat * RATE), 2))

    def add(self, wave, beat, gain=1.0, pan=0.0):
        start = int(beat * self.beat * RATE)
        where = (start + np.arange(wave.size)) % self.mix.shape[0]
        self.mix[where, 0] += wave * gain * (1 - pan) / 2
        self.mix[where, 1] += wave * gain * (1 + pan) / 2

    def tune(self, start, bars, player, gain, pan=0.0, shift=0):
        """Plays bars of (note, beats), one after another. A note of 0 is a rest."""
        for note, beats in (pair for bar in bars for pair in bar):
            if note:
                self.add(player(note + shift, beats * self.beat * .9), start, gain, pan)
            start += beats

    def in_a_kitchen(self, wet=.16):
        """A short echo that wraps round, so that the loop has no seam."""
        n = self.mix.shape[0]
        heard = self.mix.copy()
        for ear in range(2):
            tail = noise(.7, 300, 5000) * np.exp(-seconds(.7) * 9)
            tail /= np.sqrt((tail ** 2).sum())
            echo = np.fft.irfft(np.fft.rfft(self.mix.mean(axis=1)) * np.fft.rfft(tail, n), n)
            heard[:, ear] += wet * echo
        return heard / np.abs(heard).max()


# Chords in and around C, as a bass note and three notes above it.
CHORDS = {
    "C": (48, (60, 64, 67)), "F": (41, (60, 65, 69)), "G": (43, (59, 62, 67)),
    "G7": (43, (59, 65, 67)), "Am": (45, (60, 64, 69)), "Dm": (50, (62, 65, 69)),
    "D7": (50, (60, 66, 69)), "E7": (40, (59, 62, 68)), "Em": (40, (59, 64, 67)),
    "Bb": (46, (58, 62, 65)), "A7": (45, (61, 64, 67)), "C7": (48, (58, 64, 67)),
}

# Each inner list is one bar of (note, beats).
SKIP = [
    [(67, .5), (72, .5), (76, .5), (72, .5), (79, 1), (76, 1)],
    [(77, .5), (76, .5), (74, .5), (72, .5), (69, 1), (0, 1)],
    [(67, .5), (71, .5), (74, .5), (71, .5), (77, 1), (74, 1)],
    [(76, .5), (77, .5), (76, .5), (74, .5), (72, 1), (0, 1)],
    [(67, .5), (72, .5), (76, .5), (72, .5), (79, 1), (81, 1)],
    [(82, .5), (81, .5), (79, .5), (77, .5), (81, 1), (77, 1)],
    [(76, .5), (79, .5), (76, .5), (72, .5), (77, .5), (74, .5), (71, .5), (74, .5)],
    [(72, 1), (79, .5), (79, .5), (84, 1), (0, 1)],
]
SKIP_CHORDS = ["C", "F", "G7", "C", "C C7", "F", "C G7", "C"]

STROLL = [
    [(81, 1.5), (79, .5), (76, 1), (72, 1)], [(74, 1.5), (76, .5), (77, 2)],
    [(79, 1.5), (77, .5), (74, 1), (71, 1)], [(72, 1.5), (74, .5), (76, 2)],
    [(81, 1.5), (79, .5), (76, 1), (81, 1)], [(83, 1), (80, 1), (76, 2)],
    [(77, 1), (81, 1), (78, 1), (81, 1)], [(79, 3), (0, 1)],
]
STROLL_CHORDS = ["Am", "Dm", "G", "C", "Am", "E7", "F D7", "G7"]

# The horn's cheeky answers sit in the gaps that the other tunes leave.
ANSWER = [
    [(0, 3), (55, .5), (57, .5)], [(0, 3), (60, .5), (57, .5)],
    [(0, 3), (59, .5), (62, .5)], [(0, 3), (60, .5), (55, .5)],
]

TIPTOE = [
    [(64, .5), (0, .5), (67, .5), (0, .5), (72, 1), (71, .5), (72, .5)],
    [(69, .5), (0, .5), (72, .5), (0, .5), (65, 1), (0, 1)],
    [(62, .5), (0, .5), (65, .5), (0, .5), (71, 1), (69, .5), (71, .5)],
    [(67, .5), (0, .5), (64, .5), (0, .5), (60, 1), (0, 1)],
    [(64, .5), (0, .5), (67, .5), (0, .5), (72, 1), (74, .5), (76, .5)],
    [(77, .5), (76, .5), (74, .5), (72, .5), (69, 1), (72, 1)],
    [(67, 1), (76, .5), (72, .5), (74, 1), (71, 1)],
    [(72, 1), (67, .5), (67, .5), (60, 1), (0, 1)],
]
TIPTOE_CHORDS = ["C", "F", "G7", "C", "C", "F", "C G7", "C"]


def accompany(song, start, names, strum=1.0, busy=True):
    """Oom-pah: the tuba on the beat, and plucked chords off it."""
    pot, lid, thud, block, clap = kitchen()
    for bar, name in enumerate(names):
        halves = name.split() * (2 // len(name.split()))
        for half, chord in enumerate(halves):
            beat = start + bar * 4 + half * 2
            root, notes = CHORDS[chord]
            low = root - 12 if root > 47 else root
            song.add(tuba(low if half == 0 else low + 7, .75 * song.beat), beat, .62)
            for i, note in enumerate(notes):
                song.add(pluck(note, .4 * song.beat), beat + 1, .26 * strum, (i - 1) * .5)
                if busy:
                    song.add(pluck(note, .3 * song.beat), beat + 1.5, .12 * strum, (i - 1) * .5)
            song.add(thud, beat, .5)
            song.add(clap, beat + 1, .16, -.2)
            if busy:
                for off in (.5, 1.5):
                    song.add(lid, beat + off, .10, .35)
        song.add(block, start + bar * 4 + 3.5, .16, .4)
        if busy and bar % 4 == 3:
            for step, gain in ((2.5, .12), (3, .18), (3.25, .14), (3.5, .2)):
                song.add(pot, start + bar * 4 + step, gain, -.4)


def play_music():
    """132 bpm in C: a skipping tune, a stroll in A minor, then the skip again, fuller."""
    song = Song(132, 32)
    song.tune(0, SKIP, xylophone, .5, -.2)
    accompany(song, 0, SKIP_CHORDS)
    song.tune(0, ANSWER * 2, toot, .13, .4)

    song.tune(32, SKIP, xylophone, .42, -.2)
    song.tune(32, SKIP, whistle, .15, .25, 12)
    accompany(song, 32, SKIP_CHORDS)

    song.tune(64, STROLL, whistle, .30, .2)
    song.tune(64, STROLL, pluck, .30, -.3, -12)
    accompany(song, 64, STROLL_CHORDS, .9)

    song.tune(96, SKIP, xylophone, .46, -.25)
    song.tune(96, SKIP, pluck, .34, .25, -12)
    song.tune(96, ANSWER * 2, toot, .15, .4)
    accompany(song, 96, SKIP_CHORDS)
    save("music_play", drive(song.in_a_kitchen(), 1.2), .62)


def title_music():
    """104 bpm in C: tiptoeing about the kitchen before dinner."""
    song = Song(104, 16)
    song.tune(0, TIPTOE, pluck, .62, -.2, 12)
    song.tune(0, TIPTOE, pluck, .34, .2)
    accompany(song, 0, TIPTOE_CHORDS, .8, busy=False)
    song.tune(32, TIPTOE, xylophone, .42, -.2, 12)
    song.tune(32, TIPTOE, toot, .11, .3)
    accompany(song, 32, TIPTOE_CHORDS, .9)
    save("music_title", drive(song.in_a_kitchen(.22), 1.1), .58)


def jingle(name, player, notes, length):
    song = Song(150, length)
    for beat, chord, beats in notes:
        for note in chord:
            song.add(player(note, beats * song.beat), beat, .4)
            song.add(xylophone(note + 12, 0), beat, .22)
        song.add(tuba(chord[0] - 24, beats * song.beat), beat, .4)
    save(name, reverb(song.mix.mean(axis=1), .8, .22), .62)


# --- effects -----------------------------------------------------------------

def notes(pitches, step, length, player=xylophone):
    """A few notes one after another."""
    wave = np.zeros(int((step * len(pitches) + length + .5) * RATE))
    for i, note in enumerate(pitches):
        sound = player(note, length)
        start = int(i * step * RATE)
        wave[start:start + sound.size] += sound
    return fade_out(wave, .1)


def joined(*parts):
    """Sounds laid over each other, each with the time it starts."""
    end = max(at + wave.size / RATE for at, wave in parts)
    mix = np.zeros(int(end * RATE) + 1)
    for at, wave in parts:
        start = int(at * RATE)
        mix[start:start + wave.size] += wave
    return fade_out(mix)


def effects():
    snap = noise(.05, 1500, 9000) * decay(.05, 90)
    ping = (tone(.3, 1240) + .5 * tone(.3, 2010) + .25 * tone(.3, 3320)) * decay(.3, 20)
    gulp = sweep(.11, 190, 420) * decay(.11, 14, .01)
    save("lid_snap", joined((0, .7 * gulp), (.07, snap), (.07, .42 * ping), (.10, .5 * snap)), .7)

    save("fire", fade_out(sweep(.12, 260, 720, .6) * decay(.12, 26, .004)
                          + .12 * noise(.12, 800, 5000) * decay(.12, 50)), .5)
    save("catch", fade_out(xylophone(76, 0)[:int(.32 * RATE)]
                           + .5 * sweep(.32, 420, 900, .5) * decay(.32, 30)), .55)
    boing = np.sin(2 * np.pi * np.cumsum(230 + 60 * np.sin(2 * np.pi * 11 * seconds(.5))
                                         - 170 * seconds(.5)) / RATE) * decay(.5, 6)
    save("waste", fade_out(boing + .3 * snap.max() * np.pad(snap, (0, boing.size - snap.size))), .6)
    wobble = np.sin(2 * np.pi * np.cumsum(300 + 120 * np.sin(2 * np.pi * 17 * seconds(.35)))
                    / RATE) * decay(.35, 9)
    save("wobble", fade_out(wobble), .55)

    clink = sum(a * tone(.7, f) * decay(.7, d) for f, a, d in
                [(2150, .5, 12), (3420, .4, 16), (5210, .25, 22), (1310, .3, 10)])
    chips = [(at, g * tone(.2, f) * decay(.2, 34)) for at, f, g in
             [(.09, 2900, .4), (.15, 3700, .3), (.24, 2500, .3), (.33, 4100, .2), (.45, 3100, .15)]]
    burst = noise(.2, 1200, 9000) * decay(.2, 32)
    save("crack", reverb(joined((0, clink), (0, burst), *chips), .5, .12), .72)

    tumbling = [(.07 * i, (.8 - .08 * i) * sweep(.12, 520 - 42 * i, 260 - 18 * i) * decay(.12, 26))
                for i in range(8)]
    save("topple", joined((0, .5 * sweep(.5, 900, 260) * decay(.5, 5, .02)), *tumbling), .6)

    latch = joined((0, snap), (.06, .6 * ping), (.05, .8 * snap))
    chord = notes((72, 76, 79, 84, 88), .055, .3)
    save("bank", reverb(joined((0, chord), (.34, latch)), .4, .12), .66)
    save("run_up", notes((79, 84, 91), .06, .3), .5)

    pops = [(.05 * i, sweep(.09, 380 + 130 * i, 900 + 200 * i) * decay(.09, 34)) for i in range(3)]
    save("pod", joined(*pops), .55)
    save("melt", fade_out(sweep(.4, 520, 170) * decay(.4, 7, .03)
                          * (1 + .5 * np.sin(2 * np.pi * 19 * seconds(.4)))), .4)
    save("slip", fade_out(sweep(.42, 480, 1250, .7) * decay(.42, 5, .04)
                          + .10 * noise(.42, 2000, 7000) * decay(.42, 7)), .45)

    def squeak(start, top):
        return joined((0, sweep(.09, start, top) * decay(.09, 12, .01)),
                      (.1, sweep(.1, start * 1.1, top * .8) * decay(.1, 14, .01)))
    save("mouse", squeak(1700, 2600), .4)
    save("mouse_drop", joined((0, squeak(2300, 1500)), (.14, notes((79, 84), .06, .2))), .5)
    save("mend", notes((76, 79, 83, 88), .07, .3), .5)

    fanfare = joined((0, notes((67, 72, 76, 79), .1, .2, toot)), (0, notes((67, 72, 76, 79), .1, .3)))
    save("course", reverb(fanfare, .5, .15), .56)
    stomp = [(.32 * i, 1.2 * sweep(.35, 110, 45) * decay(.35, 9)) for i in range(4)]
    low = notes((48, 51, 47, 48), .32, .34, tuba)
    save("cake", reverb(joined((0, low), *stomp), .7, .2), .72)
    save("splat", fade_out(noise(.18, 200, 2600) * decay(.18, 26, .004)
                           + .7 * sweep(.18, 300, 90) * decay(.18, 24)), .5)
    slump = noise(.9, 90, 1500, -.4) * decay(.9, 6, .01) + sweep(.9, 160, 45) * decay(.9, 6)
    save("tier", reverb(joined((0, slump), (.12, .5 * notes((60, 64, 67, 72, 76), .07, .3))),
                        .6, .18), .75)

    save("ui_move", fade_out(sweep(.06, 700, 820) * decay(.06, 48)), .3)
    save("ui_select", fade_out(notes((79, 86), .06, .2)[:int(.4 * RATE)]), .36)


if __name__ == "__main__":
    into("clean-plate")
    effects()
    play_music()
    title_music()
    jingle("jingle_win", toot, [(0, (60, 64, 67), .4), (.5, (60, 64, 67), .4), (1, (60, 64, 67), .4),
                                (1.5, (65, 69, 72), .9), (2.5, (62, 67, 71), .9),
                                (3.5, (64, 67, 72), .4), (4, (67, 72, 76), 2.6)], 2)
    jingle("jingle_lose", whistle, [(0, (67, 72), .9), (1, (65, 69), .9), (2, (62, 65), .9),
                                    (3, (59, 62), .9), (4, (60, 64), 2.4)], 2)
