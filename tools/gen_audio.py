"""Synthesise every sound in Storm Petrel. Needs numpy and ffmpeg.

    python3 tools/gen_audio.py

All sounds are original. Loops are built from whole cycles, or from noise shaped in
the frequency domain, so that they repeat without a click.
"""

import subprocess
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


# --- music -------------------------------------------------------------------

def pitch(note):
    return 440 * 2 ** ((note - 69) / 12)


def pluck(note, length, bright=6):
    """Bright synth note: harmonics that fade faster the higher they are."""
    t = seconds(length)
    wave = sum(np.sin(2 * np.pi * pitch(note) * k * t) / k * np.exp(-t * k * 9 / bright)
               for k in range(1, 9))
    return fade_out(wave * np.minimum(t / .004, 1) * np.exp(-t * 2.2), .02)


def pad(note, length):
    t = seconds(length)
    f = pitch(note)
    wave = sum(np.sin(2 * np.pi * f * d * k * t + k) / k ** 1.7
               for k in range(1, 7) for d in (.997, 1, 1.004))
    env = np.minimum(t / .35, 1) * np.minimum((length - t) / .35, 1)
    return wave * env * .3


def bass(note, length):
    t = seconds(length)
    wave = sum(np.sin(2 * np.pi * pitch(note) * k * t) / k for k in range(1, 6))
    return fade_out(drive(wave * np.exp(-t * 5) * np.minimum(t / .004, 1), 1.5), .02)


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


def drums(song, bar, fill):
    kick = sweep(.3, 150, 42, .4) * decay(.3, 13)
    snare = noise(.22, 700, 7500) * decay(.22, 20) + .5 * sweep(.22, 230, 150) * decay(.22, 26)
    hat = noise(.06, 6500, 15000) * decay(.06, 70)
    for step in (0, 1.5, 2):
        song.add(kick, bar * 4 + step, 1.1)
    for step in (1, 3):
        song.add(snare, bar * 4 + step, .55)
    for step in range(8):
        song.add(hat, bar * 4 + step / 2, .22 if step % 2 else .13, .3)
    if fill:
        for step in range(4):
            song.add(snare, bar * 4 + 3 + step / 4, .3 + .08 * step)


def mission_music():
    """D dorian, 126 bpm, 16 bars: a driving bass under a climbing lead."""
    song = Song(126, 64)
    chords = [(38, (62, 65, 69)), (36, (60, 64, 67)), (43, (62, 67, 71)), (38, (62, 65, 69)),
              (41, (60, 65, 69)), (36, (60, 64, 67)), (43, (59, 62, 67)), (45, (60, 64, 69))]
    lead = [(0, 74, 1.5), (1.5, 77, .5), (2, 76, 1), (3, 72, 1), (4, 79, 2), (6, 76, 1), (7, 74, 1),
            (8, 74, 1), (9, 71, 1), (10, 79, 1.5), (11.5, 77, .5), (12, 74, 3),
            (16, 81, 1.5), (17.5, 79, .5), (18, 77, 1), (19, 76, 1), (20, 79, 2), (22, 76, 2),
            (24, 74, 1), (25, 76, 1), (26, 79, 1), (27, 83, 1), (28, 81, 3)]
    for bar in range(16):
        root, chord = chords[bar % 8]
        for step in range(8):
            song.add(bass(root + (12 if step in (3, 6) else 0), .24), bar * 4 + step / 2, .5)
        for i, note in enumerate(chord):
            song.add(pad(note, 4 * song.beat), bar * 4, .16, (i - 1) * .6)
        for step in range(16):
            song.add(pluck(chord[step % 3] + 12, .22, 4), bar * 4 + step / 4, .09, .5 - step % 2)
        drums(song, bar, bar % 8 == 7)
    for beat, note, length in lead:
        song.add(pluck(note, length * song.beat + .3, 9), 32 + beat, .34, -.1)
        song.add(pluck(note, length * song.beat + .3, 9), 32 + beat + .75, .1, .6)
    save("music_mission", drive(song.mix / np.abs(song.mix).max(), 1.6), 0.7)


def title_music():
    """Slower and wider: pads, a sparse bell line and a low pulse."""
    song = Song(84, 32)
    chords = [(38, (57, 62, 65, 69)), (34, (58, 62, 65, 70)),
              (41, (57, 60, 65, 72)), (36, (55, 60, 64, 67))]
    line = [(0, 81), (1.5, 77), (3, 76), (4, 74), (8, 77), (9.5, 76), (11, 72), (12, 74),
            (16, 81), (17.5, 84), (19, 83), (20, 79), (24, 77), (25.5, 76), (27, 74), (28, 69)]
    for bar in range(8):
        root, chord = chords[bar % 4]
        for i, note in enumerate(chord):
            song.add(pad(note, 4 * song.beat + .5), bar * 4, .3, (i - 1.5) * .5)
        for step in (0, 1.5, 2.5):
            song.add(bass(root, .6), bar * 4 + step, .4)
    for beat, note in line:
        for echo in range(3):
            song.add(pluck(note, 1.6, 7), beat + echo * .75, .4 * .4 ** echo, (-.5, .5, -.3)[echo])
    save("music_title", drive(song.mix / np.abs(song.mix).max(), 1.3), 0.65)


def jingle(name, notes, tail):
    song = Song(120, notes[-1][0] + tail)
    for beat, chord in notes:
        for note in chord:
            song.add(pluck(note, 1.1, 9), beat, .4)
    save(name, reverb(song.mix.mean(axis=1), 1.5, .3), 0.6)


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    effects()
    mission_music()
    title_music()
    jingle("jingle_win", [(0, (62, 69)), (.5, (66, 74)), (1, (69, 78)), (2, (62, 74, 81))], 3)
    jingle("jingle_lose", [(0, (69, 62)), (1, (65, 58)), (2, (62, 57)), (3, (50, 57, 62))], 3)
