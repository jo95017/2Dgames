//! Sound effects, loops and music. A machine with no sound device plays silently.

use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle};
use kira::{AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Tween};

/// Time over which a loop's volume and pitch follow a change.
const GLIDE: Duration = Duration::from_millis(80);

const MUSIC_FADE: Duration = Duration::from_millis(900);

pub struct Audio {
    manager: Option<AudioManager<DefaultBackend>>,
    sounds: HashMap<String, StaticSoundData>,
    loops: HashMap<String, StaticSoundHandle>,
    music: Option<(String, StaticSoundHandle)>,
}

impl Audio {
    /// Plays nothing.
    pub fn silent() -> Self {
        Self {
            manager: None,
            sounds: HashMap::new(),
            loops: HashMap::new(),
            music: None,
        }
    }

    /// Loads every `.ogg` file in `dir`. A sound's name is its file name without the
    /// extension.
    pub fn load(dir: &Path, mute: bool) -> Self {
        let manager = if mute {
            None
        } else {
            AudioManager::new(AudioManagerSettings::default())
                .inspect_err(|error| eprintln!("no sound: {error}"))
                .ok()
        };

        let sounds = if manager.is_some() {
            load_sounds(dir)
        } else {
            HashMap::new()
        };

        Self {
            manager,
            sounds,
            loops: HashMap::new(),
            music: None,
        }
    }

    /// Plays a sound once. `volume` runs from 0 to 1, `pan` from -1 (left) to 1
    /// (right), and `rate` changes speed and pitch together.
    pub fn play(&mut self, name: &str, volume: f32, pan: f32, rate: f32) {
        let Some(sound) = self.sounds.get(name) else {
            return;
        };

        if volume <= 0.0 {
            return;
        }

        let sound = sound
            .volume(decibels(volume))
            .panning(pan.clamp(-1.0, 1.0))
            .playback_rate(f64::from(rate));
        self.start(sound);
    }

    /// Keeps a loop running at the given volume, pan and rate. Call it every frame; a
    /// volume of 0 leaves the loop running silently.
    pub fn set_loop(&mut self, name: &str, volume: f32, pan: f32, rate: f32) {
        if !self.loops.contains_key(name) {
            let Some(sound) = self.sounds.get(name) else {
                return;
            };
            let sound = sound.loop_region(..).volume(Decibels::SILENCE);
            let Some(handle) = self.start(sound) else {
                return;
            };
            self.loops.insert(name.to_owned(), handle);
        }

        if let Some(handle) = self.loops.get_mut(name) {
            handle.set_volume(decibels(volume), tween(GLIDE));
            handle.set_panning(pan.clamp(-1.0, 1.0), tween(GLIDE));
            handle.set_playback_rate(f64::from(rate), tween(GLIDE));
        }
    }

    /// Silences or restores everything, without stopping it.
    pub fn set_muted(&mut self, muted: bool) {
        if let Some(manager) = &mut self.manager {
            let volume = if muted {
                Decibels::SILENCE
            } else {
                Decibels::IDENTITY
            };
            manager.main_track().set_volume(volume, tween(GLIDE));
        }
    }

    pub fn stop_loops(&mut self) {
        for (_, mut handle) in self.loops.drain() {
            handle.stop(tween(GLIDE));
        }
    }

    /// Cross-fades to a looping track. Does nothing if it is already playing.
    pub fn play_music(&mut self, name: &str, volume: f32) {
        if self
            .music
            .as_ref()
            .is_some_and(|(playing, _)| playing == name)
        {
            return;
        }

        self.stop_music();

        let Some(track) = self.sounds.get(name) else {
            return;
        };
        let track = track
            .loop_region(..)
            .volume(decibels(volume))
            .fade_in_tween(tween(MUSIC_FADE));
        self.music = self.start(track).map(|handle| (name.to_owned(), handle));
    }

    pub fn stop_music(&mut self) {
        if let Some((_, mut handle)) = self.music.take() {
            handle.stop(tween(MUSIC_FADE));
        }
    }

    /// Starts a sound. When too many are already playing the new one is dropped,
    /// which nobody hears.
    fn start(&mut self, sound: StaticSoundData) -> Option<StaticSoundHandle> {
        self.manager.as_mut()?.play(sound).ok()
    }
}

fn load_sounds(dir: &Path) -> HashMap<String, StaticSoundData> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) => {
            eprintln!("no sounds in {}: {error}", dir.display());
            return HashMap::new();
        }
    };

    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|kind| kind == "ogg"))
        .filter_map(|path| {
            let name = path.file_stem()?.to_str()?.to_owned();
            StaticSoundData::from_file(&path)
                .inspect_err(|error| eprintln!("{}: {error}", path.display()))
                .ok()
                .map(|sound| (name, sound))
        })
        .collect()
}

fn decibels(volume: f32) -> Decibels {
    if volume <= 0.001 {
        Decibels::SILENCE
    } else {
        Decibels(20.0 * volume.log10())
    }
}

fn tween(duration: Duration) -> Tween {
    Tween {
        duration,
        ..Default::default()
    }
}
