"""Synthesise every sound in Museum Night III. Needs numpy and ffmpeg.

    python3 tools/museum_night_3_audio.py                # everything
    python3 tools/museum_night_3_audio.py music_play     # only the sounds named

All sounds and tunes are original: a carnival at midnight, in A minor and C major. Somebody
plays a marimba made of bones, with two trumpets in thirds, a guitar, and a big bass guitar.
Bars of six go in twos and in threes by turns, which gives the dance its lilt.
"""

from functools import cache

import numpy as np

from synth import (RATE, Song, decay, drive, fade_out, in_turn, into, noise, pitch, reverb, save,
                   seconds, sweep)


# --- instruments -------------------------------------------------------------

@cache
def bones(note, length=.5):
    """A marimba with bones for bars: a dry knock, a warm note and a hollow ring above it."""
    t = seconds(.9)
    f = pitch(note)
    wave = (np.sin(2 * np.pi * f * t) * np.exp(-t * (4.5 + f / 160))
            + .34 * np.sin(2 * np.pi * f * 3.93 * t) * np.exp(-t * 20)
            + .14 * np.sin(2 * np.pi * f * 9.4 * t) * np.exp(-t * 48))
    knock = noise(.9, 700, 2600) * np.exp(-t * 170)
    return fade_out(np.minimum(t / .002, 1) * wave + .22 * knock, .1)


@cache
def clack(high=1.0):
    """One bone on another."""
    t = seconds(.09)
    wave = (np.sin(2 * np.pi * 1180 * high * t) * np.exp(-t * 70)
            + .6 * np.sin(2 * np.pi * 2050 * high * t) * np.exp(-t * 95))
    return fade_out(wave + .4 * noise(.09, 900, 4200) * np.exp(-t * 130), .02)


@cache
def trumpet(note, length):
    """Bright and open. It scoops up to its note, and trembles once it is there."""
    length += .05
    t = seconds(length)
    wobble = 1 + .007 * np.clip((t - .16) / .2, 0, 1) * np.sin(2 * np.pi * 5.8 * t)
    phase = 2 * np.pi * np.cumsum(pitch(note) * wobble * (1 - .03 * np.exp(-t * 30))) / RATE
    wave = np.zeros(t.size)
    for k in range(1, 16):
        f = pitch(note) * k
        if f > 6000:
            break
        band = .3 + np.exp(-(np.log2(f / 1150) / 1.05) ** 2)
        # The upper parts speak a moment later than the lower.
        wave += band * np.sin(k * phase) / k ** .85 * (1 - np.exp(-t * 110 / k))
    shape = np.minimum(t / .02, 1) * (.72 + .28 * np.exp(-t * 7)) * np.minimum((length - t) / .06, 1)
    return wave / np.abs(wave).max() * shape


@cache
def guitar(note, length=.5):
    """A nylon string. It is plucked away from its middle, so all its parts are heard."""
    ring = min(length + .5, 1.6)
    t = seconds(ring)
    f = pitch(note)
    wave = sum(np.sin(np.pi * k * .23) * np.sin(2 * np.pi * f * k * (1 + .00012 * k * k) * t)
               * np.exp(-t * (2.2 + .9 * k)) / k ** .9 for k in range(1, 15) if f * k < 7000)
    return fade_out(np.minimum(t / .003, 1) * wave + .05 * noise(ring, 1200, 5000) * np.exp(-t * 90), .15)


@cache
def guitarron(note, length=.5):
    """The big bass guitar: two strings an octave apart, plucked together."""
    t = seconds(min(length + .15, .9))
    f = pitch(note)
    wave = sum(np.sin(2 * np.pi * f * k * t) * np.exp(-t * (3 + 1.1 * k)) * loud
               for k, loud in ((1, .62), (2, 1), (3, .4), (4, .5), (5, .16), (6, .22), (8, .1)))
    return fade_out(np.minimum(t / .005, 1) * wave, .08)


@cache
def shaker(length=.07):
    t = seconds(length)
    return fade_out(noise(length, 3800, 9500) * np.sin(np.pi * t / length) ** .6 * np.exp(-t * 18), .02)


# --- effects -----------------------------------------------------------------

def layer(*waves):
    mix = np.zeros(max(wave.size for wave in waves))
    for wave in waves:
        mix[:wave.size] += wave
    return mix


def later(wave, wait):
    return np.concatenate([np.zeros(int(wait * RATE)), wave])


def throat(pitches, length, mouth, rough=0.0, breath=.05):
    """An animal. `pitches` are spread over its length, in Hz, and `mouth` is (Hz, width in
    octaves, loudness) for each of the places where the sound rings."""
    t = seconds(length)
    f = np.interp(t / length, np.linspace(0, 1, len(pitches)), pitches)
    if rough:
        when = np.arange(0, length + .02, .012)
        f = f * (1 + rough * np.interp(t, when, np.random.default_rng(3).normal(size=when.size)))
    phase = 2 * np.pi * np.cumsum(f) / RATE
    wave = np.zeros(t.size)
    for k in range(1, 40):
        part = f * k
        band = sum(loud * np.exp(-(np.log2(part / at) / wide) ** 2) for at, wide, loud in mouth)
        wave += np.where(part < 7000, band, 0) * np.sin(k * phase) / k ** .35
    wave = wave / np.abs(wave).max() + breath * noise(length, 400, 3500)
    return wave * np.minimum(t / .025, 1) * np.minimum((length - t) / .07, 1)


GOOSE = ((950, .42, 1), (2100, .35, .75), (3300, .3, .25))


def honk(low, length):
    """It breaks upwards in the middle, as if it were itself surprised."""
    return drive(throat((low, low * 1.1, low * 1.62, low * 1.55, low * 1.2), length, GOOSE, .012, .08), 1.8)


def rattle(count, length, seed):
    """Small bones, coming to rest."""
    chance = np.random.default_rng(seed)
    mix = np.zeros(int((length + .1) * RATE))
    for k in range(count):
        start = int(length * (k / count) ** 1.5 * RATE)
        wave = clack(round(.75 + .7 * chance.random(), 1))
        mix[start:start + wave.size] += wave * (1 - .7 * k / count)
    return mix


def crowd(length, vowels, start, end, seed, voices=14):
    """Everybody on the walls at once. They glide from one pitch to another."""
    chance = np.random.default_rng(seed)
    mix = np.zeros(int((length + .12) * RATE))
    for _ in range(voices):
        high = 2 ** chance.uniform(-.65, .75)
        wave = throat((start * high, end * high), length, vowels, .008, .1)
        at = int(chance.uniform(0, .11) * RATE)
        mix[at:at + wave.size] += wave
    return mix * np.hanning(mix.size) ** .4


def thud(low, length=.25):
    return sweep(length, low * 2.4, low, .4) * decay(length, 15)


def effects():
    # Her feet are bones too, but small ones, on a wooden floor.
    save("step", fade_out(layer(.5 * clack(.6), .6 * thud(150, .07)), .03), .3)
    save("rung", fade_out(bones(64)[:int(.13 * RATE)], .08), .3)
    save("jump", fade_out(layer(.7 * sweep(.17, 240, 560, .8) * decay(.17, 13),
                                .5 * bones(67)[:int(.17 * RATE)]), .05), .42)
    save("land", layer(.8 * thud(95, .16), .3 * rattle(3, .06, 2)), .5)
    # It is played faster for each bone of a hall, so that seven of them climb a scale of C.
    save("bone", reverb(layer(bones(72), .5 * bones(84), later(.55 * bones(79), .07), later(.5 * bones(84), .14)),
                        .5, .13), .55)
    save("cheer", reverb(crowd(.62, ((640, .5, 1), (1150, .4, .7), (2600, .4, .2)), 215, 330, 5), .6, .16), .45)
    save("gasp", reverb(crowd(.42, ((420, .45, 1), (850, .4, .55), (2500, .4, .15)), 330, 215, 8), .5, .14), .42)

    # A suit of armour: plates of many sizes, and none of them in tune.
    t = seconds(.8)
    plates = sum(np.sin(2 * np.pi * f * t) * np.exp(-t * fall) * loud for f, fall, loud in
                 ((317, 7, .8), (523, 8, 1), (811, 10, .8), (1190, 13, .5), (1873, 18, .35), (2710, 25, .2)))
    save("clank", reverb(layer(fade_out(plates) / 3, .5 * noise(.12, 1200, 6000) * decay(.12, 40), .5 * thud(80)),
                         .5, .13), .7)
    save("crash", reverb(layer(1.1 * thud(58, .4), .5 * noise(.3, 200, 2400) * decay(.3, 16),
                               later(.5 * rattle(6, .3, 9), .05)), .5, .13), .75)
    save("rattle", reverb(rattle(15, .75, 4), .3, .09), .5)
    save("wake", reverb(layer(in_turn([.6 * bones(n) for n in (60, 64, 67, 72, 76)], .055), .3 * rattle(5, .22, 6)),
                        .5, .13), .5)
    # "Look out!", and then a goose who has done exactly what it meant to.
    save("honk", reverb(in_turn([honk(255, .27), 1.05 * honk(285, .42)], .33), .35, .09), .75)
    save("honk_hit", reverb(in_turn([honk(300, .16), honk(330, .14), honk(275, .5)], .18), .3, .08), .75)

    bell = seconds(1.8)
    bong = sum(np.sin(2 * np.pi * f * bell) * np.exp(-bell * fall) * loud for f, fall, loud in
               ((196, 2.2, .7), (392, 2.6, 1), (466, 3, .6), (587, 3.6, .5), (784, 5, .4), (1181, 8, .2)))
    save("chime", reverb(fade_out(np.minimum(bell / .003, 1) * bong, .3), .9, .16), .7)
    save("hurry", reverb(in_turn([.6 * bones(n) for n in (81, 80, 81, 80, 81, 80, 81, 88)], .11), .4, .1), .5)
    save("lift", fade_out(layer(.6 * thud(120, .12), .4 * clack(1.3)), .03), .4)
    # A breath through a visor, in and then out.
    snore = throat((92, 104, 90), .55, ((380, .5, 1), (900, .4, .4)), .03, .25) * np.hanning(int(.55 * RATE)) ** .7
    whistle = sweep(.34, 700, 520) * np.hanning(int(.34 * RATE)) ** 1.5
    save("snore", layer(.8 * snore, later(.16 * whistle, .5)), .3)

    fanfare = [((64, 67, 72), .12), ((64, 67, 72), .12), ((67, 72, 76), .5)]
    save("hall", reverb(layer(in_turn([sum(trumpet(n, d) for n in c) / 3 for c, d in fanfare], .15),
                              later(.5 * guitarron(48), .3)), .7, .15), .5)
    save("click", reverb(layer(clack(.8), .7 * bones(60), .4 * thud(110, .12)), .3, .08), .5)
    glide = in_turn([.4 * bones(n) for n in (57, 60, 64, 69, 72, 76, 81, 84, 88)], .035)
    save("built", reverb(layer(later(glide, .7), .6 * in_turn([clack(1 + .06 * k) for k in range(7)], .13),
                               later(.5 * trumpet(76, .4), 1.0), later(.4 * trumpet(72, .4), 1.0),
                               later(.6 * guitarron(48, .6), 1.0)), .8, .15), .6)
    save("alive", reverb(layer(.8 * sweep(.5, 170, 680, 1.6) * np.hanning(int(.5 * RATE)),
                               later(.5 * bones(84), .36), later(.4 * bones(91), .43)), .8, .2), .45)
    voices()
    save("ui_move", fade_out(bones(76)[:int(.16 * RATE)], .09), .34)
    save("ui_select", reverb(in_turn([.6 * bones(72), .7 * bones(79)], .07), .3, .1), .42)


def voices():
    """What each finished dinosaur does, in time with its turn on the page."""
    chest = ((210, .8, 1), (520, .5, .7), (1300, .5, .2))
    snort = noise(.16, 250, 1800) * decay(.16, 16, .02)
    # Two snorts, a scrape of the foot, and a low call.
    scrape = noise(.24, 300, 1500) * np.hanning(int(.24 * RATE)) ** 1.5
    save("styracosaurus", reverb(layer(in_turn([snort, snort], .24), later(in_turn([.4 * scrape] * 3, .4), .6),
                                       later(.9 * throat((96, 132, 118, 84), .85, chest, .015, .1), .5)), .5, .12), .6)
    # Feet that go very fast, and a peep like that of a large and surprised hen.
    patter = in_turn([.7 * thud(130, .07) * (1 if k % 2 else .8) for k in range(17)], .185 * .92)
    beak = ((1250, .5, 1), (2600, .4, .5))
    save("gallimimus", reverb(layer(patter, later(.5 * throat((420, 640, 520), .16, beak, .01), .3),
                                    later(.6 * throat((440, 760, 900, 620), .34, beak, .01), .56)), .3, .08), .5)
    # A gobble, and then the great claw taps the floor while it thinks.
    gobble = in_turn([throat((430, 620, 390), .09, ((900, .5, 1), (2000, .4, .6)), .012) for _ in range(8)], .09)
    save("deinonychus", reverb(layer(gobble, later(throat((600, 1050, 880), .22, ((1300, .6, 1),)), .86),
                                     later(in_turn([.45 * clack(.8)] * 3, .3), 1.9)), .4, .1), .5)
    # "Hel-lo."
    hoot = ((420, .6, 1), (950, .5, .55))
    save("plateosaurus", reverb(in_turn([throat((205, 236, 228), .3, hoot, .008),
                                         throat((172, 180, 150), .6, hoot, .008)], .36), .5, .13), .55)
    # It charges, meets nothing, and shakes its little arms.
    huff = throat((150, 205, 120), .5, ((300, .7, 1), (800, .5, .8), (1700, .5, .3)), .05, .3)
    save("carnotaurus", reverb(layer(snort, later(drive(huff, 1.6), .2), later(.7 * thud(70, .3), .6),
                                     later(in_turn([.22 * clack(1.5)] * 16, .12), 1.75)), .4, .1), .62)
    # Three long blades, and somebody humming as they work.
    snip = layer(noise(.2, 2200, 8000) * np.hanning(int(.2 * RATE)) ** 2, later(.5 * clack(1.9), .13))
    hum = ((260, .7, 1), (620, .5, .5))
    save("therizinosaurus", reverb(layer(in_turn([.7 * snip] * 3, .84),
                                         later(in_turn([.6 * throat((n, n * 1.02), .36, hum, .003) for n in
                                                        (165, 196, 220, 196)], .4), .3)), .5, .12), .5)
    # Longer and rougher than any other noise in the museum.
    roar = drive(throat((112, 178, 196, 150, 70), 1.5, ((290, .8, 1), (680, .6, .95), (1700, .6, .5)), .08, .38), 2.2)
    save("giganotosaurus", reverb(layer(roar, .4 * thud(55, .7), later(.35 * huff, 1.9)), .9, .17), .75)
    # A foot like a tree trunk comes down .98 seconds into the turn. Then a question, from far above.
    boom = layer(1.3 * thud(46, .6), .5 * noise(.35, 120, 1200) * decay(.35, 12))
    far = ((180, .7, 1), (400, .5, .8), (860, .4, .2))
    save("argentinosaurus", reverb(layer(later(boom, .98), later(.8 * throat((84, 88, 104, 132), 1.7, far, .004), 1.7)),
                                   1.0, .2), .7)


# --- music -------------------------------------------------------------------

# Two notes for the bass, and four for the guitar.
CHORDS = {
    "Am": (45, 52, (57, 60, 64, 69)), "E7": (52, 47, (56, 59, 62, 64)), "Dm": (50, 45, (57, 62, 65, 69)),
    "C": (48, 55, (55, 60, 64, 67)), "G7": (43, 50, (55, 59, 62, 65)), "F": (53, 48, (57, 60, 65, 69)),
    "Em": (52, 47, (55, 59, 64, 67)),
}

# Original tunes. Each inner list is one bar of six: (note, how many sixths of a bar).
DANCE = [
    [(76, 1), (75, 1), (76, 1), (72, 2), (69, 1)], [(69, 1), (72, 1), (76, 1), (81, 3)],
    [(80, 2), (76, 1), (74, 2), (71, 1)], [(68, 1), (71, 1), (74, 1), (76, 3)],
    [(77, 2), (76, 1), (74, 2), (69, 1)], [(76, 2), (74, 1), (72, 2), (69, 1)],
    [(71, 2), (72, 2), (74, 2)], [(69, 4), (0, 2)],
]
DANCE_CHORDS = ["Am", "Am", "E7", "E7", "Dm", "Am", "E7", "Am"]
PARADE = [
    [(67, 1), (72, 1), (74, 1), (76, 3)], [(77, 2), (74, 1), (71, 3)],
    [(67, 1), (71, 1), (74, 1), (77, 2), (76, 1)], [(76, 2), (72, 2), (67, 2)],
    [(81, 2), (79, 1), (77, 2), (72, 1)], [(79, 2), (76, 1), (72, 3)],
    [(71, 2), (74, 2), (80, 2)], [(81, 4), (0, 2)],
]
PARADE_CHORDS = ["C", "G7", "G7", "C", "F", "C", "E7", "Am"]
LANTERN = [
    [(72, 3), (69, 3)], [(71, 3), (67, 3)], [(71, 2), (67, 1), (64, 3)], [(69, 6)],
    [(72, 2), (74, 1), (72, 3)], [(74, 2), (76, 1), (74, 3)], [(76, 2), (74, 2), (71, 2)], [(68, 4), (0, 2)],
]
LANTERN_CHORDS = ["F", "G7", "Em", "Am", "F", "G7", "E7", "E7"]
RATTLE = [
    [(69, 1), (76, 1), (72, 1), (76, 1), (69, 1), (0, 1)], [(65, 1), (72, 1), (69, 1), (72, 1), (77, 1), (0, 1)],
    [(62, 1), (69, 1), (65, 1), (69, 1), (74, 1), (0, 1)], [(64, 1), (71, 1), (68, 1), (71, 1), (74, 1), (0, 1)],
    [(81, 1), (76, 1), (72, 1), (69, 3)], [(77, 1), (72, 1), (69, 1), (65, 3)],
    [(74, 2), (77, 2), (74, 2)], [(76, 1), (74, 1), (71, 1), (68, 2), (0, 1)],
]
RATTLE_CHORDS = ["Am", "F", "Dm", "E7", "Am", "F", "Dm", "E7"]
PART = 48


def under(tune, names):
    """The second trumpet: the next note of the chord that is at least a third below."""
    def below(note, chord):
        inside = {n % 12 for n in CHORDS[chord][2]}
        return next(n for n in range(note - 3, 0, -1) if n % 12 in inside) if note else 0

    return [[(below(note, name), beats) for note, beats in bar] for bar, name in zip(tune, names)]


def band(song, names, start=0, loud=1.0, strums=True, drums=1.0):
    for bar, name in enumerate(names):
        root, fifth, notes = CHORDS[name]
        at = start + bar * 6
        # Two beats of three, and then three beats of two.
        threes = bar % 2 == 1
        for k, beat in enumerate((0, 2, 4) if threes else (0, 3)):
            song.add(guitarron(fifth if k % 2 else root, 1.6 * song.beat), at + beat, .24 * loud, -.05)
        if strums:
            for beat, gain in ((1, .8), (3, 1), (5, .8)) if threes else ((1, .6), (2, 1), (4, .6), (5, 1)):
                for i, note in enumerate(notes if gain == 1 else notes[::-1]):
                    # A thumb takes a moment to cross the strings.
                    song.add(guitar(note, .5 * song.beat), at + beat + i * .05, .062 * gain * loud, .35)
        else:
            for k in range(6):
                song.add(guitar((*notes, notes[2], notes[1])[k], 1.5 * song.beat), at + k, .13 * loud, .3)
        for k in range(6):
            accent = k in ((0, 2, 4) if threes else (0, 3))
            song.add(shaker(), at + k, (.05 if accent else .028) * drums, -.4)
        for beat in (4, 5) if bar % 4 == 3 else (4,):
            song.add(clack(.8 if beat == 4 else 1.1), at + beat, .05 * drums, -.55)


def trumpets(song, start, tune, names, gain):
    song.tune(start, tune, trumpet, gain, -.3, short=.8)
    song.tune(start, under(tune, names), trumpet, gain * .7, .3, short=.8)


def title_music():
    song = Song(318, PART * 6)
    for k, names in enumerate((DANCE_CHORDS, PARADE_CHORDS, RATTLE_CHORDS, DANCE_CHORDS, LANTERN_CHORDS, PARADE_CHORDS)):
        band(song, names, k * PART, strums=k != 4)
    trumpets(song, 0, DANCE, DANCE_CHORDS, .16)
    trumpets(song, PART, PARADE, PARADE_CHORDS, .16)
    song.tune(PART * 2, RATTLE, bones, .3, -.1)
    song.tune(PART * 3, DANCE, bones, .3, .1)
    song.tune(PART * 4, LANTERN, trumpet, .11, -.2, short=.95)
    trumpets(song, PART * 5, PARADE, PARADE_CHORDS, .15)
    song.tune(PART * 5, PARADE, bones, .16, .2, 12)
    save("music_title", song.echoed(1, .1), .56)


def play_music():
    # Nearly three minutes. The marimba leads, the trumpets come by now and then, and there is
    # room between the tunes.
    song = Song(276, PART * 16)
    parts = (RATTLE_CHORDS, DANCE_CHORDS, LANTERN_CHORDS, PARADE_CHORDS, RATTLE_CHORDS, DANCE_CHORDS, PARADE_CHORDS,
             LANTERN_CHORDS, RATTLE_CHORDS, DANCE_CHORDS, LANTERN_CHORDS, PARADE_CHORDS, RATTLE_CHORDS, DANCE_CHORDS,
             PARADE_CHORDS, LANTERN_CHORDS)
    for k, names in enumerate(parts):
        quiet = names is LANTERN_CHORDS
        band(song, names, k * PART, .85, strums=not quiet, drums=.6 if quiet else .9)
    # The fifth part, and the thirteenth, are for the guitars alone.
    song.tune(0, RATTLE, bones, .26, -.15)
    song.tune(PART, DANCE, bones, .26, .1)
    song.tune(PART * 2, LANTERN, guitar, .34, -.25)
    song.tune(PART * 3, PARADE, bones, .22, .1)
    trumpets(song, PART * 5, DANCE, DANCE_CHORDS, .075)
    song.tune(PART * 6, PARADE, guitar, .32, -.2)
    song.tune(PART * 7, LANTERN, trumpet, .07, -.3, short=.95)
    song.tune(PART * 8, RATTLE, bones, .25, .15, -12)
    song.tune(PART * 8, RATTLE, bones, .1, -.2, 12)
    song.tune(PART * 9, DANCE, guitar, .32, -.2)
    song.tune(PART * 10, LANTERN, bones, .24, .1)
    trumpets(song, PART * 11, PARADE, PARADE_CHORDS, .07)
    song.tune(PART * 13, DANCE, bones, .25, -.1)
    song.tune(PART * 14, PARADE, bones, .22, .2)
    song.tune(PART * 15, LANTERN, guitar, .34, -.2)
    save("music_play", song.echoed(1, .12), .5)


def jingle(name, bpm, notes, tail, extra):
    """`notes` are (beat, chord, beats long); `extra` is (beat, wave, gain)."""
    song = Song(bpm, notes[-1][0] + tail)
    for beat, chord, length in notes:
        for k, note in enumerate(chord):
            song.add(trumpet(note, length * song.beat), beat, .15, (k - 1) * .4)
            song.add(bones(note + 12), beat, .12, (1 - k) * .4)
        song.add(guitarron(chord[0] - 12, length * song.beat), beat, .22)
    for beat, wave, gain in extra:
        song.add(wave, beat, gain)
    save(name, reverb(song.mix.mean(axis=1), 1.0, .15), .6)


if __name__ == "__main__":
    into("museum-night-3")
    effects()
    title_music()
    play_music()
    up = in_turn([bones(n) for n in (60, 64, 67, 72, 76, 79, 84)], .05)
    jingle("jingle_win", 330, [(0, (60, 64, 67), 1), (1, (60, 64, 67), 1), (2, (60, 64, 67), 1), (3, (64, 67, 72), 2),
                               (5, (62, 65, 71), 1), (6, (65, 69, 72), 2), (8, (67, 71, 74), 2), (10, (67, 71, 77), 2),
                               (12, (67, 72, 76), 8)], 14, [(12, up, .3), (14, up, .16)])
    # She comes apart, one bone at a time, and the last of them takes a while to stop.
    jingle("jingle_lose", 220, [(0, (64, 69, 72), 2), (2, (63, 68, 71), 2), (4, (62, 67, 70), 2), (6, (61, 66, 69), 3),
                                (10, (52, 59, 68), 1), (12, (57, 60, 64), 4)], 9,
           [(6, rattle(12, 1.0, 7), .2), (15, clack(.7), .3), (16.4, clack(.6), .2)])
