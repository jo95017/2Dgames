"""Synthesise every sound in Storm Petrel. Needs numpy and ffmpeg.

    python3 tools/gen_audio.py                 # everything
    python3 tools/gen_audio.py music_title     # only the sounds named

All sounds are original. Loops are built from whole cycles, or from noise shaped in
the frequency domain, so that they repeat without a click.
"""

import subprocess
import sys
from functools import cache
from pathlib import Path

import numpy as np

RATE = 44100
OUT = Path(__file__).resolve().parent.parent / "assets" / "storm-petrel" / "audio"
rng = np.random.default_rng(7)


# --- building blocks ---------------------------------------------------------

def seconds(length):
    return np.arange(int(length * RATE)) / RATE


def noise(length, low, high, slope=0.0):
    """Band-limited noise that loops exactly. `slope` tilts it, in powers of f."""
    n = int(length * RATE)
    freq = np.fft.rfftfreq(n, 1 / RATE)
    spectrum = rng.normal(size=freq.size) + 1j * rng.normal(size=freq.size)
    f = np.maximum(freq, 1.0)
    gain = 1 / (1 + (low / f) ** 4) / (1 + (f / high) ** 4) * (f / 1000) ** slope
    gain[0] = 0
    wave = np.fft.irfft(spectrum * gain, n)
    return wave / np.abs(wave).max()


def sweep(length, start, end, shape=1.0):
    """Sine gliding from one frequency to another."""
    t = np.linspace(0, 1, int(length * RATE))
    freq = start * (end / start) ** (t ** shape)
    return np.sin(2 * np.pi * np.cumsum(freq) / RATE)


def decay(length, rate, attack=0.002):
    t = seconds(length)
    return np.minimum(t / attack, 1) * np.exp(-t * rate)


def fade_out(wave, length=0.03):
    n = min(int(length * RATE), wave.size)
    wave = wave.copy()
    wave[-n:] *= np.linspace(1, 0, n)
    return wave


def drive(wave, amount):
    return np.tanh(wave * amount) / np.tanh(amount)


def reverb(wave, length=1.2, wet=0.25, bright=4000):
    """Convolve with a decaying noise tail, one per ear."""
    tail_env = np.exp(-seconds(length) * 5 / length)
    n = wave.size + tail_env.size
    dry = np.pad(wave, (0, tail_env.size))
    ears = []
    for _ in range(2):
        tail = noise(length, 150, bright) * tail_env
        tail /= np.sqrt((tail ** 2).sum())
        echo = np.fft.irfft(np.fft.rfft(dry, 2 * n) * np.fft.rfft(tail, 2 * n))[:n]
        ears.append(dry + wet * echo)
    return np.stack(ears, axis=1)


def save(name, wave, peak=0.85):
    if len(sys.argv) > 1 and name not in sys.argv[1:]:
        return
    wave = np.asarray(wave, dtype=np.float64)
    if wave.ndim == 1:
        wave = np.stack([wave, wave], axis=1)
    wave = wave / np.abs(wave).max() * peak
    subprocess.run(
        ["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(RATE), "-ac", "2",
         "-i", "-", "-c:a", "vorbis", "-strict", "-2", "-q:a", "6",
         str(OUT / f"{name}.ogg")],
        input=wave.astype("<f4").tobytes(), check=True)
    print(f"{name:16} {wave.shape[0] / RATE:6.2f} s  rms {np.sqrt((wave ** 2).mean()):.3f}")


# --- effects -----------------------------------------------------------------

def explosion(length, thump, body, crackle):
    boom = sweep(length, thump * 2.4, thump * 0.45, 0.4) * decay(length, 4.5 / length)
    rumble = noise(length, 30, 420, -0.6) * decay(length, 4 / length)
    blast = noise(length, 200, body) * decay(length, 11 / length)
    debris = noise(length, 1500, 9000) * (rng.random(int(length * RATE)) > 0.9985)
    debris = np.convolve(debris, np.exp(-np.arange(400) / 60), "same")
    debris *= np.exp(-seconds(length) * 3 / length)
    mix = 1.2 * boom + 1.1 * rumble + blast + crackle * debris
    return fade_out(drive(mix, 1.8), 0.1)


def effects():
    t = seconds(4)
    whine = sum(a * np.sin(2 * np.pi * f * t + p) for f, a, p in
                [(820, .5, 0), (1640, .25, 1), (2465, .12, 2), (827, .3, 3)])
    save("engine_loop", 0.8 * noise(4, 60, 900, -0.5) + 0.35 * noise(4, 900, 5000)
         + 0.10 * whine, 0.7)
    save("hover_loop", noise(4, 40, 2600, -0.35)
         * (1 + 0.25 * np.sin(2 * np.pi * 11 * t)), 0.7)
    save("wind_loop", noise(4, 300, 1800) * (1 + 0.4 * np.sin(2 * np.pi * 0.5 * t)), 0.5)

    shot = noise(.16, 300, 6000) * decay(.16, 38) + sweep(.16, 260, 70) * decay(.16, 26)
    save("cannon", fade_out(drive(shot, 2.5)), 0.6)

    rocket = noise(1.1, 250, 5200) * decay(1.1, 3.4, .03)
    rocket += .5 * noise(1.1, 60, 300) * decay(1.1, 5)
    save("rocket", reverb(fade_out(rocket, .2), .6, .15), 0.7)

    clunk = sweep(.22, 190, 90) * decay(.22, 28) + .4 * noise(.22, 900, 4000) * decay(.22, 60)
    save("bomb_release", fade_out(clunk), 0.6)
    save("bomb_whistle", fade_out(sweep(1.3, 1500, 520) * decay(1.3, .8, .25), .15), 0.35)

    save("explosion_small", reverb(explosion(.9, 75, 3200, .5), .8, .2))
    save("explosion_large", reverb(explosion(2.2, 48, 2400, .9), 1.6, .3), 0.95)
    save("flak", reverb(explosion(.45, 110, 2600, .2), .7, .3), 0.6)

    splash = noise(1.2, 500, 7000) * decay(1.2, 4.5, .04) + .7 * sweep(1.2, 130, 45) * decay(1.2, 9)
    save("splash", reverb(fade_out(splash, .2), .7, .2), 0.7)

    ring = sum(np.sin(2 * np.pi * f * seconds(.3)) for f in (523, 1187, 1761, 2930))
    save("hit", fade_out(.3 * ring * decay(.3, 26) + noise(.3, 700, 6000) * decay(.3, 45)), 0.6)

    tone = seconds(.5)
    gate = (tone % .125 < .07).astype(float)
    gate = np.convolve(gate, np.ones(90) / 90, "same")
    save("missile_warning", np.sin(2 * np.pi * 1320 * tone) * gate, 0.35)
    chime = np.concatenate([np.sin(2 * np.pi * f * seconds(.2)) * decay(.2, 9) for f in (740, 554)])
    save("low_fuel", fade_out(chime), 0.4)

    flyby = noise(2, 120, 3200, -.2) * np.exp(-((seconds(2) - .8) / .38) ** 2)
    pan = 1 / (1 + np.exp(-(seconds(2) - .8) * 6))
    save("flyby", np.stack([flyby * (1 - pan * .8), flyby * (.2 + pan * .8)], 1), 0.6)

    save("eject", reverb(fade_out(drive(noise(.8, 200, 4000) * decay(.8, 7) * 2, 2)), .8, .3), 0.7)
    save("touchdown", reverb(fade_out(sweep(.5, 100, 40) * decay(.5, 9)
         + .35 * noise(.5, 700, 3500) * decay(.5, 14)), .4, .2), 0.7)
    save("ui_move", fade_out(sweep(.07, 620, 700) * decay(.07, 45)), 0.3)
    pair = np.concatenate([np.sin(2 * np.pi * f * seconds(.1)) * decay(.1, 22) for f in (660, 990)])
    save("ui_select", fade_out(pair), 0.35)

    save("rotor_loop", rotor(), 0.7)


def rotor():
    """Two seconds of blades: a thump and a swish each time one comes round."""
    blades = 22
    t = seconds(2)
    since = t * blades / 2 % 1
    thump = np.sin(2 * np.pi * 66 * t) * np.exp(-since * 7)
    swish = noise(2, 250, 1900, -.3) * np.exp(-((since - .16) / .13) ** 2)
    # Every other blade is a little louder, as real ones are.
    uneven = 1 + .18 * np.cos(np.pi * np.floor(t * blades / 2))
    turbine = .05 * np.sin(2 * np.pi * 940 * t) + .03 * np.sin(2 * np.pi * 1410 * t)
    soft = np.minimum(since / .04, 1)
    return drive((thump + .9 * swish) * uneven * soft, 1.6) + turbine + .12 * noise(2, 80, 700)


# --- music -------------------------------------------------------------------

def pitch(note):
    return 440 * 2 ** ((note - 69) / 12)


def players(note, length, strengths, count, vibrato, spread):
    """Several players on one note. `strengths(k, t)` is the k-th harmonic's loudness."""
    t = seconds(length)
    wave = np.zeros(t.size)
    for player in range(count):
        tune = 1 + spread * (player - (count - 1) / 2)
        wobble = vibrato * np.minimum(t / .5, 1) * np.sin(2 * np.pi * (5.1 + .35 * player) * t + player)
        phase = 2 * np.pi * np.cumsum(pitch(note) * tune * (1 + wobble)) / RATE
        for k in range(1, 19):
            if pitch(note) * k < 12000:
                wave += strengths(k, t) * np.sin(k * phase + player * k)
    return wave / count


@cache
def brass(note, length, bright=1.0):
    """The louder a brass note grows, the more its upper harmonics ring."""
    length += .12
    t = seconds(length)
    blown = np.minimum(t / .045, 1) * (.78 + .22 * np.exp(-t * 7)) * np.minimum((length - t) / .12, 1)

    def strengths(k, _):
        shape = np.exp(-((pitch(note) * k - 900) / 1700) ** 2) + .12
        return shape * blown ** (1 + k * .45 / bright) * np.exp(-k * .10 / bright)
    return players(note, length, strengths, 3, .0025, .0022)


@cache
def strings(note, length):
    length += .35
    t = seconds(length)
    bowed = np.minimum(t / .16, 1) * np.minimum((length - t) / .35, 1)
    return .55 * players(note, length, lambda k, _: bowed / k ** 1.15, 5, .004, .0024)


@cache
def tuba(note, length):
    t = seconds(length)
    blown = np.minimum(t / .03, 1) * np.exp(-t * 2.2) * np.minimum((length - t) / .06, 1)
    return players(note, length, lambda k, _: blown / k ** 1.5, 2, 0, .002)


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

    def tune(self, start, notes, player, gain, pan=0.0, shift=0):
        """Plays (note, beats) pairs one after another. A note of 0 is a rest."""
        for note, beats in notes:
            if note:
                self.add(player(note + shift, beats * self.beat * .94), start, gain, pan)
            start += beats

    def in_a_hall(self, length=1.9, wet=.32):
        """Adds an echo that wraps round, so the loop has no seam."""
        n = self.mix.shape[0]
        heard = self.mix.copy()
        for ear in range(2):
            tail = noise(length, 120, 3600) * np.exp(-seconds(length) * 5 / length)
            tail /= np.sqrt((tail ** 2).sum())
            echo = np.fft.irfft(np.fft.rfft(self.mix.mean(axis=1)) * np.fft.rfft(tail, n), n)
            heard[:, ear] += wet * echo
        return heard / np.abs(heard).max()


# Chords, as a bass note and three notes above it.
CHORDS = {
    "Bb": (46, (58, 62, 65)), "Gm": (43, (58, 62, 67)), "Eb": (51, (58, 63, 67)),
    "F": (41, (57, 60, 65)), "F7": (41, (57, 63, 65)), "Cm": (48, (60, 63, 67)),
    "D": (50, (57, 62, 66)), "C7": (48, (58, 64, 67)), "Ab": (44, (60, 63, 68)),
    "Bb7": (46, (56, 62, 65)), "G7": (43, (59, 62, 65)), "Fm": (41, (56, 60, 65)),
}

# The tunes are original. Each inner list is one bar of (note, beats).
FANFARE = [
    [(77, .75), (77, .25), (77, 1), (82, 2)],
    [(79, .75), (79, .25), (79, 1), (82, 2)],
    [(77, .75), (77, .25), (77, 1), (74, .75), (74, .25), (77, 1)],
    [(72, 1), (77, 1), (81, 2)],
]
FANFARE_CHORDS = ["Bb", "Eb", "Bb", "F7"]

MARCH = [
    [(74, 1.5), (75, .5), (77, 1), (74, 1)], [(70, 1.5), (72, .5), (74, 2)],
    [(79, 1.5), (77, .5), (75, 1), (70, 1)], [(72, 1), (69, 1), (72, 2)],
    [(74, 1.5), (75, .5), (77, 1), (82, 1)], [(79, 2), (75, 1), (79, 1)],
    [(75, 1), (72, 1), (69, 1), (72, 1)], [(70, 3), (0, 1)],
    [(79, 1.5), (81, .5), (82, 1), (79, 1)], [(81, 2), (78, 2)],
    [(79, 1.5), (81, .5), (82, 1), (74, 1)], [(76, 1), (79, 1), (77, 2)],
    [(74, 1.5), (75, .5), (77, 1), (82, 1)], [(84, 1.5), (82, .5), (79, 2)],
    [(77, 1), (75, 1), (72, 1), (69, 1)], [(70, 3), (0, 1)],
]
MARCH_CHORDS = ["Bb", "Gm", "Eb", "F", "Bb", "Eb", "Cm F", "Bb",
                "Gm", "D", "Gm", "C7 F", "Bb", "Eb", "F7", "Bb"]

THEME = [
    [(67, 3), (68, 1)], [(70, 2), (75, 2)], [(72, 3), (74, 1)], [(75, 2), (67, 2)],
    [(68, 3), (72, 1)], [(70, 2), (65, 2)], [(67, 4)], [(65, 1), (67, 1), (68, 1), (70, 1)],
    [(75, 3), (74, 1)], [(74, 2), (79, 2)], [(72, 1), (75, 1), (80, 2)], [(80, 1), (79, 1), (77, 2)],
    [(79, 3), (77, 1)], [(74, 2), (77, 2)], [(75, 4)], [(75, 2), (0, 2)],
]
THEME_CHORDS = ["Eb", "Eb", "Cm", "Cm", "Ab", "Bb7", "Eb", "Bb7",
                "Eb", "G7", "Ab", "Fm", "Eb", "Bb7", "Eb", "F7"]


def flat(bars):
    return [note for bar in bars for note in bar]


def harmony(names):
    """Each half bar's chord, as (beat, bass, notes)."""
    for bar, name in enumerate(names):
        halves = name.split() * (2 // len(name.split()))
        for half, chord in enumerate(halves):
            yield (bar * 4 + half * 2, *CHORDS[chord])


def drum_kit():
    snare = noise(.16, 900, 9000) * decay(.16, 30) + .5 * sweep(.16, 240, 170) * decay(.16, 40)
    drum = sweep(.5, 95, 46, .5) * decay(.5, 9) + .15 * noise(.5, 60, 400) * decay(.5, 22)
    cymbal = noise(1.6, 3500, 14000) * decay(1.6, 3.2)
    return snare, drum, cymbal


def mission_music():
    """A quick march in B flat, 114 bpm: fanfare, march, then the theme in E flat."""
    song = Song(114, 36 * 4)
    snare, drum, cymbal = drum_kit()

    song.tune(0, flat(FANFARE), brass, .5, -.15)
    song.tune(0, flat(FANFARE), brass, .3, .3, -12)
    song.tune(16, flat(MARCH), brass, .5, -.2)
    song.tune(16, flat(MARCH), brass, .24, .35, -12)
    song.tune(16 + 32, flat(MARCH[8:]), strings, .4, .3)
    song.tune(80, flat(THEME), strings, .75, -.3)
    song.tune(80, flat(THEME), brass, .36, .2, -12)
    # The theme's second half opens out an octave higher.
    song.tune(80 + 32, flat(THEME[8:]), strings, .4, .3, 12)

    for beat, root, chord in harmony(FANFARE_CHORDS + MARCH_CHORDS + THEME_CHORDS):
        broad = beat >= 80
        song.add(tuba(root - 12, .9 * song.beat), beat, 1.0)
        song.add(tuba(root, .5 * song.beat), beat, .5)
        for i, note in enumerate(chord):
            pan = (i - 1) * .5
            song.add(brass(note, .3 * song.beat, .6), beat + 1, .2, pan)
            if broad:
                song.add(strings(note, 2 * song.beat), beat, .15, -pan)

    for bar in range(36):
        for step in (0, 2):
            song.add(drum, bar * 4 + step, .8)
        broad = bar >= 20
        for step, gain in ((0, .5), (1, .8), (1.5, .35), (1.75, .4), (2, .5), (3, .8),
                           (3.25, .3), (3.5, .4), (3.75, .35)):
            song.add(snare, bar * 4 + step, gain * (.22 if broad else .36), .15)
        if bar in (0, 4, 12, 20, 28):
            song.add(cymbal, bar * 4, .3, -.2)
    # A roll leads back into the fanfare.
    for step in range(16):
        song.add(snare, 35 * 4 + 2 + step / 8, .08 + .02 * step, .15)
    save("music_mission", drive(song.in_a_hall(), 1.5), 0.7)


def title_music():
    """The theme, slow and quiet, at 74 bpm: a horn first, then the full strings."""
    song = Song(74, 64)
    _, drum, cymbal = drum_kit()
    song.tune(0, flat(THEME[:8]), lambda n, d: brass(n, d, .7), .55, .2, -12)
    song.tune(0, flat(THEME[:8]), strings, .22, -.3)
    song.tune(32, flat(THEME[8:]), strings, .7, -.3)
    song.tune(32, flat(THEME[8:]), strings, .35, .3, 12)
    song.tune(32, flat(THEME[8:]), brass, .34, .2, -12)

    # It ends on B flat seventh, not F, to lead back to its own beginning.
    for beat, root, chord in harmony(THEME_CHORDS[:15] + ["Bb7"]):
        song.add(strings(root - 12, 2 * song.beat), beat, .5)
        for i, note in enumerate(chord):
            song.add(strings(note, 2 * song.beat), beat, .24, (i - 1) * .6)
        if beat % 4 == 0:
            song.add(drum, beat, .35 if beat < 32 else .6)
    song.add(cymbal, 32, .14)
    save("music_title", drive(song.in_a_hall(2.6, .45), 1.2), 0.65)


def jingle(name, notes, tail):
    song = Song(120, notes[-1][0] + tail)
    for beat, chord, length in notes:
        for note in chord:
            song.add(brass(note, length * song.beat), beat, .4)
    save(name, reverb(song.mix.mean(axis=1), 1.5, .3), 0.6)


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    effects()
    mission_music()
    title_music()
    jingle("jingle_win", [(0, (65, 70, 74), .7), (.75, (65, 70, 74), .2), (1, (67, 70, 75), 1),
                          (2, (65, 69, 77), 1), (3, (62, 65, 70, 82), 3)], 4)
    jingle("jingle_lose", [(0, (62, 67, 70), 1), (1, (60, 63, 67), 1), (2, (57, 62, 66), 1),
                           (3, (43, 55, 58, 62), 3)], 4)
