"""Makes every sound and tune of Moon Guard.

    python3 tools/moon_guard_audio.py            # all of them
    python3 tools/moon_guard_audio.py shoot      # only some

Needs numpy, and ffmpeg on the PATH. The tunes are original.
"""

from functools import cache

import numpy as np

from synth import RATE, decay, drive, fade_out, into, noise, reverb, rng, save, seconds, sweep


def pitch(note):
    return 440 * 2 ** ((note - 69) / 12)


# --- players -------------------------------------------------------------------

def pulse(freq, t, width=.5, top=7000):
    """A square wave with nothing above `top`, so that it does not grate.

    For a note that bends, `freq` is 1, `t` counts its cycles, and `top` its harmonics.
    """
    return sum(np.sin(np.pi * k * width) * np.cos(2 * np.pi * freq * k * t) / k
               * np.exp(-(freq * k / top) ** 2)
               for k in range(1, int(1.6 * top / freq) + 1))


@cache
def chip(note, length):
    """A short plucked pulse, for the running figures."""
    t = seconds(length + .1)
    return fade_out(pulse(pitch(note), t, .3, 3800) * np.minimum(t / .004, 1) * np.exp(-t * 11), .05)


@cache
def lead(note, length):
    t = seconds(length + .12)
    f = pitch(note)
    shake = 1 + .15 * np.minimum(t / .3, 1) * np.sin(2 * np.pi * 5.4 * t)
    wave = pulse(f, t, .5, 3600) + pulse(f * 1.0035, t, .28, 3000) * shake
    return wave * np.minimum(t / .012, 1) * np.minimum((length + .12 - t) / .1, 1) * (.6 + .4 * np.exp(-t * 3))


@cache
def bass(note, length):
    t = seconds(length + .06)
    f = pitch(note)
    wave = pulse(f, t, .5, 700) + .7 * np.sin(2 * np.pi * f * t)
    return fade_out(wave * np.minimum(t / .006, 1) * np.exp(-t * 4), .05)


@cache
def pad(note, length):
    t = seconds(length + 1)
    f = pitch(note)
    swell = np.minimum(t / .6, 1) * np.minimum((length + 1 - t), 1)
    return swell * sum(np.sin(2 * np.pi * f * k * tune * t + k) / k ** 1.5
                       for k in range(1, 7) for tune in (.997, 1.003)) / 2


class Song:
    """Notes placed on a beat grid. Tails wrap to the start, so the song loops."""

    def __init__(self, bpm, beats):
        self.beat = 60 / bpm
        self.mix = np.zeros((int(beats * self.beat * RATE), 2))

    def add(self, wave, beat, gain=1.0, pan=0.0):
        where = (int(beat * self.beat * RATE) + np.arange(wave.size)) % self.mix.shape[0]
        self.mix[where, 0] += wave * gain * (1 - pan) / 2
        self.mix[where, 1] += wave * gain * (1 + pan) / 2

    def tune(self, start, bars, player, gain, pan=0.0, shift=0):
        """Plays bars of (note, beats) pairs one after another. A note of 0 is a rest."""
        for note, beats in (note for bar in bars for note in bar):
            if note:
                self.add(player(note + shift, beats * self.beat * .92), start, gain, pan)
            start += beats

    def in_space(self, length=1.6, wet=.28):
        """Adds an echo that wraps round, so the loop has no seam."""
        n = self.mix.shape[0]
        heard = self.mix.copy()
        for ear in range(2):
            tail = noise(length, 200, 4500) * np.exp(-seconds(length) * 5 / length)
            tail /= np.sqrt((tail ** 2).sum())
            echo = np.fft.irfft(np.fft.rfft(self.mix.mean(axis=1)) * np.fft.rfft(tail, n), n)
            heard[:, ear] += wet * echo
        return heard / np.abs(heard).max()


# Chords, as a bass note and three notes above it. Everything is in A minor.
CHORDS = {
    "Am": (45, (57, 60, 64)), "F": (41, (57, 60, 65)), "G": (43, (55, 59, 62)),
    "Em": (40, (55, 59, 64)), "Dm": (38, (57, 62, 65)), "C": (36, (55, 60, 64)),
    "E": (40, (56, 59, 64)),
}

WATCH = [
    [(76, 1.5), (72, .5), (69, 2)], [(77, 1.5), (76, .5), (72, 2)],
    [(74, 1), (71, 1), (74, 1), (79, 1)], [(76, 3), (0, 1)],
    [(81, 1.5), (76, .5), (72, 2)], [(77, 1), (76, 1), (74, 1), (72, 1)],
    [(71, 1.5), (72, .5), (74, 1), (71, 1)], [(69, 3), (0, 1)],
]
WATCH_CHORDS = ["Am", "F", "G", "Em", "Am", "Dm", "E", "Am"]

CHARGE = [
    [(69, .5), (72, .5), (76, 1), (74, .5), (72, .5), (74, 1)], [(72, .5), (69, .5), (65, 1), (69, 2)],
    [(67, .5), (71, .5), (74, 1), (72, .5), (71, .5), (72, 1)], [(76, 2), (71, 1), (0, 1)],
    [(81, .5), (79, .5), (76, 1), (79, .5), (76, .5), (74, 1)], [(77, .5), (76, .5), (74, 1), (69, 2)],
    [(71, .5), (72, .5), (74, .5), (76, .5), (77, 1), (74, 1)], [(76, 2), (68, 1), (0, 1)],
]
CHARGE_CHORDS = ["Am", "F", "G", "C", "Am", "Dm", "G", "E"]

ORBIT = [
    [(0, 1), (81, 1), (79, 1), (76, 1)], [(77, 3), (0, 1)],
    [(0, 1), (79, 1), (77, 1), (74, 1)], [(76, 3), (0, 1)],
    [(0, 1), (77, 1), (76, 1), (74, 1)], [(72, 2), (69, 2)],
    [(71, 1), (74, 1), (77, 1), (76, 1)], [(74, 2), (71, 2)],
]
ORBIT_CHORDS = ["F", "Dm", "G", "C", "Dm", "F", "E", "E"]


def drums():
    kick = sweep(.22, 130, 44, .5) * decay(.22, 16)
    hat = noise(.05, 6000, 13000) * decay(.05, 80)
    clap = noise(.16, 900, 6000) * decay(.16, 26)
    return kick, hat, clap


def run_figure(song, bar, chord, gain, step=.5):
    """Notes that run up and down a chord, from ear to ear."""
    order = [0, 1, 2, 1, 0, 2, 1, 2]
    for i in range(int(4 / step)):
        note = chord[order[i % 8]] + (12 if i % 4 == 3 else 0)
        song.add(chip(note + 12, step * song.beat), bar * 4 + i * step, gain, .5 * (-1) ** i)


def play_music():
    """Tense and quick, with room left for the marching beat: 124 bpm, 32 bars."""
    song = Song(124, 32 * 4)
    _, hat, _ = drums()
    chords = CHARGE_CHORDS + WATCH_CHORDS + ORBIT_CHORDS + CHARGE_CHORDS
    for bar, name in enumerate(chords):
        root, chord = CHORDS[name]
        run_figure(song, bar, chord, .16 if bar // 8 == 2 else .22)
        for beat in (0, .75, 1.5, 2.5, 3.25):
            song.add(bass(root, .4 * song.beat), bar * 4 + beat, .42)
        for i in range(8):
            song.add(hat, bar * 4 + i / 2, .10 if i % 2 else .05, .3)
        if bar >= 8:
            for i, note in enumerate(chord):
                song.add(pad(note, 4 * song.beat), bar * 4, .055, (i - 1) * .6)
    song.tune(32, WATCH, lead, .15, -.15)
    song.tune(64, ORBIT, lead, .13, .2)
    song.tune(96, CHARGE, lead, .15, -.1)
    save("music_play", song.in_space(1.2, .22), .75)


def title_music():
    """The watch over the base: 100 bpm, 24 bars."""
    song = Song(100, 24 * 4)
    kick, hat, clap = drums()
    chords = WATCH_CHORDS + ORBIT_CHORDS + WATCH_CHORDS
    for bar, name in enumerate(chords):
        root, chord = CHORDS[name]
        run_figure(song, bar, chord, .16)
        for i, note in enumerate(chord):
            song.add(pad(note, 4 * song.beat), bar * 4, .10, (i - 1) * .6)
        for beat, length in ((0, 1.4), (1.5, .5), (2, 1.4), (3.5, .5)):
            song.add(bass(root, length * song.beat), bar * 4 + beat, .42)
        if bar >= 8:
            for beat in range(4):
                song.add(kick, bar * 4 + beat, .5 if beat % 2 == 0 else .3)
                song.add(hat, bar * 4 + beat + .5, .12, .3)
            song.add(clap, bar * 4 + 1, .12, -.1)
            song.add(clap, bar * 4 + 3, .12, .1)
    song.tune(0, WATCH, lead, .16, -.1)
    song.tune(32, ORBIT, lead, .15, .15)
    song.tune(64, WATCH, lead, .15, -.15)
    song.tune(64, WATCH, chip, .16, .4, 12)
    save("music_title", song.in_space(1.9, .32), .8)


def jingles():
    song = Song(132, 14)
    for beat, chord in ((0, (69, 73, 76)), (1.5, (71, 74, 78)), (3, (73, 76, 81)), (4, (76, 81, 85))):
        for i, note in enumerate(chord):
            song.add(lead(note, (4 if beat == 4 else .8) * song.beat), beat, .3, (i - 1) * .5)
        song.add(bass(45 if beat != 1.5 else 47, .8 * song.beat), beat, .5)
    for i, note in enumerate((81, 85, 88, 93, 88, 93, 97)):
        song.add(chip(note, .4 * song.beat), 4 + i * .5, .3, .4 * (-1) ** i)
    save("jingle_win", song.in_space(1.4, .3), .8)

    song = Song(84, 9)
    for beat, note, length in ((0, 72, .9), (1, 71, .9), (2, 67, .9), (3, 69, 3)):
        song.add(lead(note, length * song.beat), beat, .3)
        song.add(pad(note - 12, length * song.beat), beat, .3)
    song.add(bass(45, 2 * song.beat), 3, .5)
    save("jingle_lose", song.in_space(1.6, .35), .7)


# --- effects -------------------------------------------------------------------

def boom(length, thump, body, crackle):
    """A chunky blast: a falling thump, and noise held in steps like an old machine's."""
    deep = sweep(length, thump * 2.6, thump * .5, .4) * decay(length, 5 / length)
    grit = np.repeat(rng.uniform(-1, 1, int(length * RATE) // 14 + 1), 14)[:int(length * RATE)]
    grit = grit * decay(length, 8 / length) * crackle
    blast = noise(length, 120, body) * decay(length, 9 / length)
    return fade_out(drive(deep + .8 * blast + grit, 1.7), .08)


def march():
    """Four low notes that go round and round. The game sets their speed."""
    for number, note in enumerate((45, 48, 45, 43)):
        t = seconds(.2)
        bent = pitch(note) * (1 + .5 * np.exp(-t * 60))
        tone = pulse(1, np.cumsum(bent) / RATE, .5, 8)
        thump = sweep(.2, 150, 50, .4) * decay(.2, 24)
        save(f"beat_{number + 1}", fade_out(drive(tone * decay(.2, 17) + thump, 1.5)), .7)


def notes(sequence, each, player=chip, last=.3):
    song = np.zeros(int((len(sequence) * each + last + .3) * RATE))
    for i, note in enumerate(sequence):
        wave = player(note, last if i == len(sequence) - 1 else each)
        start = int(i * each * RATE)
        song[start:start + wave.size] += wave[:song.size - start]
    return fade_out(song)


def effects():
    march()
    zap = sweep(.15, 1500, 260, .5) * decay(.15, 20) + .25 * noise(.15, 2000, 9000) * decay(.15, 60)
    save("shoot", fade_out(drive(zap, 1.6)), .5)
    t = seconds(.24)
    fall = pulse(1, np.cumsum(620 * np.exp(-t * 5) + 90) / RATE, .5, 6)
    save("bomb", fade_out(fall * decay(.24, 11)), .4)
    save("pop", boom(.32, 120, 3200, .5), .7)
    save("shard", boom(.2, 190, 4200, .4), .55)
    split = np.pad(boom(.2, 150, 3800, .4), (0, int(.12 * RATE)))
    split[int(.09 * RATE):int(.09 * RATE) + int(.2 * RATE)] += boom(.2, 210, 3800, .4)
    save("split", split, .7)
    ring = sum(np.sin(2 * np.pi * f * seconds(.26)) for f in (620, 1490, 2310, 3170))
    save("clang", fade_out(ring * decay(.26, 20) + noise(.26, 900, 7000) * decay(.26, 60)), .5)
    save("crumble", fade_out(noise(.18, 200, 2600) * decay(.18, 24)
         + .6 * sweep(.18, 160, 70) * decay(.18, 26)), .5)
    save("fizz", fade_out(noise(.16, 2500, 9000) * decay(.16, 26) + sweep(.16, 900, 1800) * decay(.16, 30)), .4)

    save("cannon_lost", reverb(boom(1.3, 62, 2400, .7), .9, .22), .95)
    save("mothership_lost", reverb(boom(2.8, 44, 2000, .8), 1.6, .3), .95)
    save("pod_lost", reverb(boom(.7, 80, 2800, .6), .6, .2), .85)
    thud = sweep(.14, 330, 120) * decay(.14, 26) + .5 * noise(.14, 700, 5000) * decay(.14, 50)
    save("dent", fade_out(drive(thud, 1.6)), .55)

    t = seconds(2)
    # Whole cycles of the warble fit the loop, so it has no seam.
    phase = 2 * np.pi * 330 * t + 9 * np.sin(2 * np.pi * 3 * t)
    save("ship_loop", (np.sin(phase) + .35 * np.sin(2 * phase)) * (1 + .3 * np.cos(2 * np.pi * 6 * t)), .4)
    save("bonus", notes((76, 81, 85, 88), .07, last=.35), .6)
    save("power", notes((69, 73, 76, 81, 85), .06, lead, .3), .55)
    save("ready", notes((64, 69), .1, last=.25), .5)
    save("wave", notes((57, 57, 64), .13, lead, .35), .5)
    save("cleared", notes((69, 72, 76, 81), .1, lead, .45), .55)

    t = seconds(.7)
    warn = pulse(1, np.cumsum(500 + 180 * np.sign(np.sin(2 * np.pi * 6 * t))) / RATE, .5, 5)
    save("dive_warning", fade_out(warn * np.minimum(t / .01, 1), .1), .35)
    save("dive", fade_out(sweep(1.1, 1250, 260) * decay(1.1, 1.6, .08), .2), .4)
    t = seconds(1.2)
    siren = pulse(1, np.cumsum(330 + 130 * np.sin(2 * np.pi * 2.5 * t - np.pi / 2)) / RATE, .5, 5)
    save("alarm", fade_out(siren * np.minimum(t / .02, 1), .2), .4)

    save("ui_move", fade_out(sweep(.06, 520, 620) * decay(.06, 45)), .3)
    save("ui_select", notes((69, 76), .06, last=.12), .4)


if __name__ == "__main__":
    into("moon-guard")
    effects()
    jingles()
    title_music()
    play_music()
