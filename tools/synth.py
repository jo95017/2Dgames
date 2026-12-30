"""Building blocks for synthesised sound, shared by every game's sound script.

A script calls `into(game)` once, then `save(name, wave)` for each sound. Names given on
its command line limit it to those sounds.
"""

import subprocess
import sys
from pathlib import Path

import numpy as np

RATE = 44100
ASSETS = Path(__file__).resolve().parent.parent / "assets"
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


def into(game):
    """Chooses the game that `save` writes sounds for."""
    global OUT
    OUT = ASSETS / game / "audio"
    OUT.mkdir(parents=True, exist_ok=True)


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


# --- tunes -------------------------------------------------------------------

def pitch(note):
    return 440 * 2 ** ((note - 69) / 12)


def in_turn(waves, gap):
    """Starts each wave `gap` seconds after the one before."""
    size = max(int(i * gap * RATE) + wave.size for i, wave in enumerate(waves))
    mix = np.zeros(size)
    for i, wave in enumerate(waves):
        start = int(i * gap * RATE)
        mix[start:start + wave.size] += wave
    return mix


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

    def tune(self, start, bars, player, gain, pan=0.0, shift=0, short=.92):
        """Plays bars of (note, beats) one after another. A note of 0 is a rest."""
        for note, beats in (note for bar in bars for note in bar):
            if note:
                self.add(player(note + shift, beats * self.beat * short), start, gain, pan)
            start += beats

    def echoed(self, beats=.75, fall=.3):
        """Repeats that bounce from ear to ear and wrap round, so the loop has no seam."""
        step = int(beats * self.beat * RATE)
        heard = self.mix.copy()
        for k in range(1, 4):
            heard += fall ** k * np.roll(self.mix[:, ::-1] if k % 2 else self.mix, step * k, 0)
        return heard / np.abs(heard).max()
