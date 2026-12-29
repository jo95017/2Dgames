"""Synthesise every sound in Brick Bounce. Needs numpy and ffmpeg.

    python3 tools/brick_bounce_audio.py                # everything
    python3 tools/brick_bounce_audio.py music_play     # only the sounds named

All sounds and tunes are original. The music stays in C major and A minor, so the bricks,
which ring up the five notes C D E G A, fit whatever is playing.
"""

from functools import cache

import numpy as np

from synth import RATE, decay, drive, fade_out, into, noise, reverb, save, seconds, sweep


def pitch(note):
    return 440 * 2 ** ((note - 69) / 12)


# --- effects -----------------------------------------------------------------

def bell(note, length=.5, rate=9, bright=1.0):
    """Struck glass: a pure note, with partials that die away faster than it does."""
    t = seconds(length)
    wave = np.zeros(t.size)
    for ratio, loud, quick in ((1, 1, 1), (2, .35, 1.6), (3.01, .22, 2.4), (5.42, .16, 4.5)):
        wave += bright ** (ratio - 1) * loud * np.sin(2 * np.pi * pitch(note) * ratio * t) \
            * np.exp(-t * rate * quick)
    tick = noise(length, 3000, 11000) * decay(length, 130, .0005)
    return fade_out(np.minimum(t / .0015, 1) * wave + .25 * tick, .05)


def in_turn(waves, gap):
    """Starts each wave `gap` seconds after the one before."""
    size = max(int(i * gap * RATE) + wave.size for i, wave in enumerate(waves))
    mix = np.zeros(size)
    for i, wave in enumerate(waves):
        start = int(i * gap * RATE)
        mix[start:start + wave.size] += wave
    return mix


def effects():
    save("glass_low", bell(72, .42, 10), .6)
    save("glass_high", bell(84, .36, 12, .8), .5)
    save("crack", fade_out(noise(.16, 1800, 9000) * decay(.16, 42)
         + .6 * sweep(.16, 900, 500) * decay(.16, 50)), .5)
    ring = sum(np.sin(2 * np.pi * f * seconds(.3)) for f in (880, 1397, 2217, 3520))
    save("clang", fade_out(.3 * ring * decay(.3, 22) + noise(.3, 1500, 7000) * decay(.3, 70)), .4)

    save("bat", fade_out(sweep(.14, 330, 196, .5) * decay(.14, 26)
         + .25 * noise(.14, 300, 2400) * decay(.14, 90)), .6)
    save("edge", fade_out(sweep(.07, 523, 440) * decay(.07, 60)), .4)
    save("launch", fade_out(sweep(.24, 262, 784, .7) * decay(.24, 12, .01)), .5)
    save("stick", fade_out(sweep(.16, 520, 180) * decay(.16, 20)
         + .3 * noise(.16, 200, 1600) * decay(.16, 50)), .5)
    save("net", fade_out(sweep(.42, 196, 392, .5) * decay(.42, 8)
         * (1 + .5 * np.sin(2 * np.pi * 17 * seconds(.42)))), .55)

    thump = sweep(.55, 150, 48, .4) * decay(.55, 9)
    blast = noise(.55, 200, 3400) * decay(.55, 16)
    glint = noise(.55, 4000, 12000) * decay(.55, 9, .02)
    save("burst", reverb(fade_out(drive(thump + .8 * blast + .25 * glint, 1.7), .1), .5, .2), .7)
    zap = np.sign(sweep(.3, 1400, 240)) * .3 + noise(.3, 1000, 8000)
    save("zap", fade_out(zap * decay(.3, 13)), .4)

    save("gift", fade_out(in_turn([bell(n, .3, 14) for n in (88, 84)], .07)), .35)
    save("take", reverb(in_turn([bell(n, .4, 9) for n in (76, 79, 84, 88)], .06), .5, .2), .55)
    save("life", reverb(in_turn([bell(n, .5, 7) for n in (72, 79, 84)], .1), .6, .2), .5)
    save("lost", reverb(fade_out(sweep(.6, 392, 131, .8) * decay(.6, 5, .01), .15), .5, .2), .5)
    save("clear", reverb(in_turn([bell(n, .8, 5) for n in (72, 76, 79, 84, 88, 91)], .09),
                         .9, .25), .6)

    # Great bolts drawn back, and a chord behind them.
    bolts = [sweep(.4, 120, 55) * decay(.4, 12) + .5 * noise(.4, 300, 2600) * decay(.4, 26)] * 3
    chord = sum(bell(n, 1.4, 3) for n in (60, 67, 72, 76))
    mix = in_turn([*bolts, .5 * chord], .13)
    save("unlock", reverb(drive(mix, 1.3), 1.0, .3), .75)

    save("ui_move", fade_out(bell(81, .12, 40)), .3)
    save("ui_select", fade_out(in_turn([bell(n, .25, 16) for n in (76, 84)], .06)), .4)


# --- instruments -------------------------------------------------------------

@cache
def lead(note, length):
    """A soft pulse with a little vibrato, as from an old games machine."""
    length += .1
    t = seconds(length)
    bend = 1 + .004 * np.minimum(t / .3, 1) * np.sin(2 * np.pi * 5.4 * t)
    phase = 2 * np.pi * np.cumsum(pitch(note) * bend) / RATE
    wave = np.zeros(t.size)
    for k in range(1, 16):
        if pitch(note) * k < 9000:
            wave += np.sin(k * np.pi * .3) / k ** 1.25 * np.sin(k * phase)
    shape = np.minimum(t / .008, 1) * (.55 + .45 * np.exp(-t * 6))
    return wave * shape * np.minimum((length - t) / .1, 1)


@cache
def pluck(note, length):
    """The short notes of the broken chords."""
    length = min(length + .12, .5)
    t = seconds(length)
    wave = sum(np.sin(2 * np.pi * pitch(note) * k * t) / k * np.exp(-t * (7 + 3 * k))
               for k in range(1, 8) if pitch(note) * k < 10000)
    return fade_out(np.minimum(t / .003, 1) * wave, .04)


@cache
def bass(note, length):
    length += .03
    t = seconds(length)
    wave = sum(np.sin(2 * np.pi * pitch(note) * k * t) / k * np.exp(-t * k * 1.6)
               for k in range(1, 12))
    return np.minimum(t / .005, 1) * wave * np.minimum((length - t) / .03, 1)


@cache
def pad(note, length):
    length += .5
    t = seconds(length)
    wave = np.zeros(t.size)
    for detune in (.997, 1, 1.003):
        for k in range(1, 7):
            wave += np.sin(2 * np.pi * pitch(note) * detune * k * t + k * detune) / k ** 1.8
    return .33 * wave * np.minimum(t / .25, 1) * np.minimum((length - t) / .5, 1)


KICK = fade_out(sweep(.26, 160, 46, .35) * decay(.26, 13))
SNARE = fade_out(noise(.18, 1200, 9000) * decay(.18, 24) + .5 * sweep(.18, 260, 170) * decay(.18, 30))
HAT = fade_out(noise(.06, 7000, 15000) * decay(.06, 80))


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
        """Plays bars of (note, beats) one after another. A note of 0 is a rest."""
        for note, beats in (note for bar in bars for note in bar):
            if note:
                self.add(player(note + shift, beats * self.beat * .92), start, gain, pan)
            start += beats

    def echoed(self, beats=.75, fall=.3):
        """Repeats that bounce from ear to ear and wrap round, so the loop has no seam."""
        step = int(beats * self.beat * RATE)
        heard = self.mix.copy()
        for k in range(1, 4):
            heard += fall ** k * np.roll(self.mix[:, ::-1] if k % 2 else self.mix, step * k, 0)
        return heard / np.abs(heard).max()


# Chords, as a bass note and the notes of the broken chord.
CHORDS = {
    "Am": (45, (57, 60, 64, 69)), "F": (41, (57, 60, 65, 69)), "C": (48, (55, 60, 64, 67)),
    "G": (43, (55, 59, 62, 67)), "Dm": (50, (57, 62, 65, 69)), "Em": (40, (55, 59, 64, 67)),
}

# The tunes are original. Each inner list is one bar of (note, beats).
VERSE = [
    [(76, .75), (74, .75), (72, .5), (69, 1), (72, 1)], [(74, 1.5), (72, .5), (69, 2)],
    [(72, .75), (74, .75), (76, .5), (79, 1), (76, 1)], [(74, 3), (0, 1)],
    [(76, .75), (74, .75), (72, .5), (69, 1), (76, 1)], [(77, 1.5), (76, .5), (72, 2)],
    [(74, .75), (76, .75), (74, .5), (71, 1), (67, 1)], [(69, 3), (0, 1)],
]
VERSE_CHORDS = ["Am", "F", "C", "G", "Am", "F", "G", "Am"]
CHORUS = [
    [(79, 1), (76, .5), (79, .5), (81, 1), (79, 1)], [(76, 1.5), (74, .5), (72, 2)],
    [(77, 1), (76, .5), (77, .5), (81, 1), (77, 1)], [(79, 3), (76, 1)],
    [(79, 1), (76, .5), (79, .5), (84, 1), (81, 1)], [(79, 1.5), (76, .5), (74, 2)],
    [(77, .75), (76, .75), (74, .5), (72, 1), (71, 1)], [(72, 3), (0, 1)],
]
CHORUS_CHORDS = ["C", "Am", "F", "G", "C", "Em", "F G", "C"]
BRIDGE = [
    [(69, 2), (74, 2)], [(77, 3), (76, 1)], [(76, 2), (72, 2)], [(71, 4)],
    [(69, 2), (74, 2)], [(77, 2), (81, 2)], [(79, 2), (77, 1), (74, 1)], [(76, 3), (0, 1)],
]
BRIDGE_CHORDS = ["Dm", "Dm", "Am", "Em", "Dm", "F", "G", "Em"]


def harmony(names):
    """Each half bar's chord, as (beat, bass, notes)."""
    for bar, name in enumerate(names):
        halves = name.split() * (2 // len(name.split()))
        for half, chord in enumerate(halves):
            yield (bar * 4 + half * 2, *CHORDS[chord])


def play_music():
    """Verse, chorus, bridge and chorus at 126 bpm: about 76 s with the verse again."""
    names = VERSE_CHORDS + CHORUS_CHORDS + BRIDGE_CHORDS + VERSE_CHORDS + CHORUS_CHORDS
    song = Song(126, len(names) * 4)
    song.tune(0, VERSE, lead, .42, -.1)
    song.tune(32, CHORUS, lead, .44, .1)
    song.tune(32, CHORUS, lead, .12, -.5, -12)
    song.tune(64, BRIDGE, lead, .38, 0)
    song.tune(96, VERSE, lead, .38, -.2)
    song.tune(96, VERSE, pluck, .22, .5, 12)
    song.tune(128, CHORUS, lead, .44, .1)
    song.tune(128, CHORUS, pluck, .2, -.5, 12)

    for beat, root, chord in harmony(names):
        calm = 64 <= beat < 96
        for half in range(4):
            note = root - 12 if half % 2 == 0 else root
            if not calm or half in (0, 3):
                song.add(bass(note, .42 * song.beat), beat + half / 2, .3)
        for step in range(8):
            note = chord[(0, 2, 1, 3, 2, 1, 3, 2)[step]]
            song.add(pluck(note, .25 * song.beat), beat + step / 4, .17, .6 * (-1) ** step)
        for i, note in enumerate(chord[:3]):
            song.add(pad(note, 2 * song.beat), beat, .16 if calm else .08, (i - 1) * .6)

    for bar in range(len(names)):
        calm = 16 <= bar < 24
        start = bar * 4
        for beat in ((0, 2) if calm else (0, 1, 2, 3)):
            song.add(KICK, start + beat, .62)
        if not calm:
            song.add(SNARE, start + 1, .3, .1)
            song.add(SNARE, start + 3, .3, .1)
        for eighth in range(8):
            song.add(HAT, start + eighth / 2, .16 if eighth % 2 else .07, .3)
        if bar % 8 == 7:
            for k in range(4):
                song.add(SNARE, start + 3 + k / 4, .12 + .05 * k, .1)
    save("music_play", drive(song.echoed(), 1.25), .7)


def title_music():
    """The chorus's tune at an easy 96 bpm, over the verse's chords first."""
    names = ["Am", "F", "C", "G"] * 2 + CHORUS_CHORDS
    song = Song(96, len(names) * 4)
    answer = [[(0, 2), (76, .5), (79, .5), (81, 1)], [(79, 1.5), (76, .5), (72, 2)],
              [(0, 2), (72, .5), (76, .5), (79, 1)], [(74, 4)]]
    song.tune(0, answer + answer, pluck, .5, .2)
    song.tune(32, CHORUS, lead, .38, 0)
    song.tune(32, CHORUS, pluck, .24, .4, 12)
    for beat, root, chord in harmony(names):
        song.add(bass(root - 12, 1.4 * song.beat), beat, .3)
        song.add(bass(root, .4 * song.beat), beat + 1.5, .19)
        for step in range(4):
            note = chord[(0, 2, 3, 1)[step]]
            song.add(pluck(note, .5 * song.beat), beat + step / 2, .2, .5 * (-1) ** step)
        for i, note in enumerate(chord[:3]):
            song.add(pad(note, 2 * song.beat), beat, .16, (i - 1) * .7)
    for bar in range(len(names)):
        song.add(KICK, bar * 4, .4)
        song.add(KICK, bar * 4 + 2, .32)
        for beat in (1, 3):
            song.add(SNARE, bar * 4 + beat, .11 if bar < 8 else .17, .1)
        for eighth in range(1, 8, 2):
            song.add(HAT, bar * 4 + eighth / 2, .1, .3)
    save("music_title", drive(song.echoed(.75, .36), 1.15), .65)


def jingle(name, notes, tail):
    song = Song(132, notes[-1][0] + tail)
    for beat, chord, length in notes:
        for i, note in enumerate(chord):
            song.add(lead(note, length * song.beat), beat, .3, (i - 1) * .3)
            song.add(pluck(note + 12, length * song.beat), beat, .2, (1 - i) * .3)
        song.add(bass(chord[0] - 24, length * song.beat), beat, .3)
    save(name, reverb(song.mix.mean(axis=1), 1.2, .25), .6)


if __name__ == "__main__":
    into("brick-bounce")
    effects()
    play_music()
    title_music()
    jingle("jingle_win", [(0, (72, 76, 79), .5), (.5, (72, 76, 79), .5), (1, (74, 77, 81), 1),
                          (2, (76, 79, 84), .5), (2.5, (77, 81, 86), .5),
                          (3, (79, 84, 88), 3)], 5)
    jingle("jingle_lose", [(0, (69, 72, 76), 1), (1, (67, 71, 74), 1), (2, (65, 69, 72), 1),
                           (3, (60, 64, 67), 3)], 5)
