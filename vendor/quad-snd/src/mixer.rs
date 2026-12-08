use crate::{AudioContext, PlaySoundParams};

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc;

enum AudioMessage {
    AddSound(u32, Vec<f32>),
    Play(u32, u32, bool, f32),
    Stop(u32),
    StopAll(u32),
    SetVolume(u32, f32),
    SetVolumeAll(u32, f32),
    Delete(u32),
}

#[derive(Debug)]
pub struct SoundState {
    sound_id: u32,
    play_id: u32,
    sample: usize,
    data: Arc<[f32]>,
    looped: bool,
    volume: f32,
    /// Bouchon ! : volume demandé ; `volume` le rejoint en une rampe, sur le tampon suivant.
    target: f32,
}

impl SoundState {
    fn get_samples(&mut self, n: usize) -> &[f32] {
        let data = &self.data[self.sample..];

        self.sample += n;

        match data.get(..n) {
            Some(data) => data,
            None => data,
        }
    }

    fn rewind(&mut self) {
        self.sample = 0;
    }
}

/// Bouchon ! : durée d'une rampe du volume général (fondu de pause et de reprise), en trames.
const MASTER_RAMP_FRAMES: f32 = 2048.0;

pub struct Mixer {
    rx: mpsc::Receiver<AudioMessage>,
    sounds: HashMap<u32, Arc<[f32]>>,
    mixer_state: Vec<SoundState>,
    /// Bouchon ! : trames mélangées depuis le début. Une boucle démarre à la position que lui donne cette
    /// horloge (modulo sa longueur) : deux boucles de même longueur restent calées, quel que soit le tampon
    /// où leur lecture commence.
    clock: u64,
    /// Bouchon ! : l'heure de l'horloge où la première boucle a commencé. Les boucles se calent sur
    /// `clock - loop_origin` : la première part de son début (le thème des menus commence au début du morceau),
    /// les suivantes restent calées sur elle. Elle est reprise chaque fois qu'une boucle part alors qu'aucune
    /// ne joue.
    loop_origin: u64,
    /// Bouchon ! : volume général, et celui vers lequel il glisse.
    master: f32,
    master_target: f32,
}

pub struct MixerBuilder {
    rx: mpsc::Receiver<AudioMessage>,
}

pub struct MixerControl {
    tx: mpsc::Sender<AudioMessage>,
    sound_id: Cell<u32>,
    play_id: Cell<u32>,
}

pub struct Playback {
    play_id: u32,
}

impl Playback {
    pub fn stop(self, ctx: &AudioContext) {
        ctx.mixer_ctrl.send(AudioMessage::Stop(self.play_id));
    }

    pub fn set_volume(&self, ctx: &AudioContext, volume: f32) {
        ctx.mixer_ctrl
            .send(AudioMessage::SetVolume(self.play_id, volume));
    }
}

impl MixerControl {
    pub fn load(&self, data: &[u8]) -> u32 {
        let sound_id = self.sound_id.get();

        let samples = load_samples_from_file(data).unwrap();

        self.tx
            .send(crate::mixer::AudioMessage::AddSound(sound_id, samples))
            .unwrap_or_else(|_| println!("Audio thread died"));
        self.sound_id.set(sound_id + 1);

        sound_id
    }

    pub fn play(&self, sound_id: u32, params: PlaySoundParams) -> Playback {
        let play_id = self.play_id.get();

        self.send(AudioMessage::Play(
            sound_id,
            play_id,
            params.looped,
            params.volume,
        ));

        self.play_id.set(play_id + 1);

        Playback { play_id }
    }

    pub fn stop(&self, play_id: u32) {
        self.send(AudioMessage::Stop(play_id));
    }

    pub fn stop_all(&self, sound_id: u32) {
        self.send(AudioMessage::StopAll(sound_id));
    }

    pub fn set_volume_all(&self, sound_id: u32, volume: f32) {
        self.send(AudioMessage::SetVolumeAll(sound_id, volume));
    }

    pub fn delete(&self, sound_id: u32) {
        self.send(AudioMessage::Delete(sound_id));
    }

    fn send(&self, message: AudioMessage) {
        self.tx
            .send(message)
            .unwrap_or_else(|_| println!("Audio thread died"))
    }
}

impl MixerBuilder {
    pub fn build(self) -> Mixer {
        Mixer {
            rx: self.rx,
            sounds: HashMap::new(),
            mixer_state: vec![],
            clock: 0,
            loop_origin: 0,
            master: 1.0,
            master_target: 1.0,
        }
    }
}

impl Mixer {
    pub fn new() -> (MixerBuilder, MixerControl) {
        let (tx, rx) = mpsc::channel();

        (
            MixerBuilder { rx },
            MixerControl {
                tx,
                sound_id: Cell::new(0),
                play_id: Cell::new(0),
            },
        )
    }

    /// Bouchon ! : fait glisser le volume général vers `volume` (0 avant une pause, 1 à la reprise), en
    /// `MASTER_RAMP_FRAMES` trames.
    #[allow(dead_code)]
    pub fn set_master(&mut self, volume: f32) {
        self.master_target = volume.clamp(0.0, 1.0);
    }

    /// Bouchon ! : sans sortie audio, traite les messages en attente sans rien jouer. Les sons chargés
    /// sont gardés (pour le jour où la sortie s'ouvre), et les boucles aussi : la musique reprend quand la
    /// sortie s'ouvre. Les sons joués une fois sont oubliés.
    #[allow(dead_code)]
    pub fn discard_pending(&mut self) {
        self.handle_messages();
        self.mixer_state.retain(|s| s.looped);
    }

    fn handle_messages(&mut self) {
        while let Ok(message) = self.rx.try_recv() {
            match message {
                AudioMessage::AddSound(id, data) => {
                    self.sounds.insert(id, data.into());
                }
                AudioMessage::Play(sound_id, play_id, looped, volume) => {
                    if let Some(data) = self.sounds.get(&sound_id) {
                        // Bouchon ! : une boucle se cale sur l'horloge du mixeur (voir `clock` et `loop_origin`).
                        if looped && !self.mixer_state.iter().any(|s| s.looped) {
                            self.loop_origin = self.clock;
                        }
                        let frames = data.len() / 2;
                        let sample = if looped && frames > 0 {
                            ((self.clock - self.loop_origin) % frames as u64) as usize * 2
                        } else {
                            0
                        };
                        self.mixer_state.push(SoundState {
                            sound_id,
                            play_id,
                            sample,
                            data: data.clone(),
                            looped,
                            volume,
                            target: volume,
                        });
                    }
                }
                AudioMessage::Stop(play_id) => {
                    if let Some(i) = self.mixer_state.iter().position(|s| s.play_id == play_id) {
                        self.mixer_state.swap_remove(i);
                    }
                }
                AudioMessage::StopAll(sound_id) => {
                    for i in (0..self.mixer_state.len()).rev() {
                        if self.mixer_state[i].sound_id == sound_id {
                            self.mixer_state.swap_remove(i);
                        }
                    }
                }
                AudioMessage::SetVolume(play_id, volume) => {
                    if let Some(sound) = self.mixer_state.iter_mut().find(|s| s.play_id == play_id)
                    {
                        sound.target = volume;
                    }
                }
                AudioMessage::SetVolumeAll(sound_id, volume) => {
                    for sound in self
                        .mixer_state
                        .iter_mut()
                        .filter(|s| s.sound_id == sound_id)
                    {
                        sound.target = volume;
                    }
                }
                AudioMessage::Delete(sound_id) => {
                    for i in (0..self.mixer_state.len()).rev() {
                        if self.mixer_state[i].sound_id == sound_id {
                            self.mixer_state.swap_remove(i);
                        }
                    }
                    self.sounds.remove(&sound_id);
                }
            }
        }
    }

    pub fn fill_audio_buffer(&mut self, buffer: &mut [f32], frames: usize) {
        self.handle_messages();

        // zeroize the buffer
        buffer.fill(0.0);

        // Bouchon ! : le tampon est entrelacé (deux canaux). Un changement de volume se fait en rampe sur tout
        // le tampon, pour ne pas claquer ; une voix muette avance sans être mélangée.
        let total = buffer.len() / 2;

        // Note: Doing manual iteration so we can remove sounds that finished playing
        let mut i = 0;

        while let Some(sound) = self.mixer_state.get_mut(i) {
            let len = sound.data.len() & !1;
            if len == 0 {
                self.mixer_state.swap_remove(i);
                continue;
            }
            let (v0, v1) = (sound.volume, sound.target);
            sound.volume = v1;
            if v0 == 0.0 && v1 == 0.0 {
                let ended = if sound.looped {
                    sound.sample = (sound.sample + 2 * total) % len;
                    false
                } else {
                    sound.sample += 2 * total;
                    sound.sample >= len
                };
                if ended {
                    self.mixer_state.swap_remove(i);
                } else {
                    i += 1;
                }
                continue;
            }
            let dv = (v1 - v0) / total.max(1) as f32;
            let mut done = 0;

            loop {
                let samples = sound.get_samples(2 * (total - done));

                for (k, pair) in samples.chunks_exact(2).enumerate() {
                    let f = done + k;
                    let g = v0 + dv * (f + 1) as f32;
                    buffer[2 * f] += pair[0] * g;
                    buffer[2 * f + 1] += pair[1] * g;
                }

                done += samples.len() / 2;

                if done < total && sound.looped {
                    sound.rewind();
                    continue;
                }

                break;
            }

            if done < total {
                self.mixer_state.swap_remove(i);
            } else {
                i += 1;
            }
        }

        // Bouchon ! : volume général, en rampe (fondus de pause et de reprise).
        if self.master != 1.0 || self.master_target != 1.0 {
            let step = 1.0 / MASTER_RAMP_FRAMES;
            for frame in buffer.chunks_exact_mut(2) {
                if self.master < self.master_target {
                    self.master = (self.master + step).min(self.master_target);
                } else if self.master > self.master_target {
                    self.master = (self.master - step).max(self.master_target);
                }
                frame[0] *= self.master;
                frame[1] *= self.master;
            }
        }

        self.clock += total as u64;
    }
}

/// Parse ogg/wav/etc and get  resampled to 44100, 2 channel data
pub fn load_samples_from_file(bytes: &[u8]) -> Result<Vec<f32>, ()> {
    let mut audio_stream = {
        let file = std::io::Cursor::new(bytes);
        audrey::Reader::new(file).unwrap()
    };

    let description = audio_stream.description();
    let channels_count = description.channel_count();
    assert!(channels_count == 1 || channels_count == 2);

    let mut frames: Vec<f32> = Vec::with_capacity(4096);
    let mut samples_iterator = audio_stream
        .samples::<f32>()
        .map(std::result::Result::unwrap);

    // audrey's frame docs: "TODO: Should consider changing this behaviour to check the audio file's actual number of channels and automatically convert to F's number of channels while reading".
    // lets fix this TODO here
    if channels_count == 1 {
        frames.extend(samples_iterator.flat_map(|sample| [sample, sample]));
    } else if channels_count == 2 {
        frames.extend(samples_iterator);
    }

    let sample_rate = description.sample_rate();

    // stupid nearest-neighbor resampler
    if sample_rate != 44100 {
        let mut new_length = ((44100 as f32 / sample_rate as f32) * frames.len() as f32) as usize;

        // `new_length` must be an even number
        new_length -= new_length % 2;

        let mut resampled = vec![0.0; new_length];

        for (n, sample) in resampled.chunks_exact_mut(2).enumerate() {
            let ix = 2 * ((n as f32 / new_length as f32) * frames.len() as f32) as usize;
            sample[0] = frames[ix];
            sample[1] = frames[ix + 1];
        }
        return Ok(resampled);
    }

    Ok(frames)
}

/// Bouchon ! : tests des changements du mixeur (`cargo test -p quad-snd --release`).
#[cfg(test)]
mod tests {
    use super::*;

    fn wav(samples: &[f32]) -> Vec<u8> {
        let data_len = (samples.len() * 2) as u32;
        let mut out = Vec::new();
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + data_len).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&44100u32.to_le_bytes());
        out.extend_from_slice(&88200u32.to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data_len.to_le_bytes());
        for &s in samples {
            out.extend_from_slice(&((s * 32768.0) as i16).to_le_bytes());
        }
        out
    }

    fn setup(samples: &[f32]) -> (Mixer, MixerControl, u32) {
        let (builder, ctrl) = Mixer::new();
        let mut mixer = builder.build();
        let id = ctrl.load(&wav(samples));
        mixer.handle_messages();
        (mixer, ctrl, id)
    }

    fn fill(mixer: &mut Mixer, frames: usize) -> Vec<f32> {
        let mut buf = vec![0.0; frames * 2];
        mixer.fill_audio_buffer(&mut buf, frames);
        buf
    }

    fn max_step(buf: &[f32]) -> f32 {
        buf.chunks_exact(2).collect::<Vec<_>>().windows(2).fold(0.0, |m, w| m.max((w[1][0] - w[0][0]).abs()))
    }

    /// Un changement de volume devient une rampe sur le tampon suivant, sans saut.
    #[test]
    fn volume_changes_are_ramped() {
        let (mut mixer, ctrl, id) = setup(&vec![0.5; 1000]);
        ctrl.play(id, PlaySoundParams { looped: true, volume: 0.0 });
        assert!(fill(&mut mixer, 512).iter().all(|&x| x == 0.0));
        ctrl.set_volume_all(id, 1.0);
        let b = fill(&mut mixer, 512);
        assert!(b[0] > 0.0 && b[0] < 0.01, "début de rampe {}", b[0]);
        assert!((b[b.len() - 1] - 0.5).abs() < 1e-3);
        assert!(max_step(&b) < 0.5 / 512.0 + 1e-4);
        ctrl.set_volume_all(id, 0.0);
        let b = fill(&mut mixer, 512);
        assert!(max_step(&b) < 0.5 / 512.0 + 1e-4 && b[b.len() - 1].abs() < 1e-6);
        // Muette, la boucle avance quand même, au rythme de l'horloge.
        fill(&mut mixer, 300);
        assert_eq!(mixer.mixer_state[0].sample / 2, (mixer.clock % 1000) as usize);
    }

    /// Deux boucles de même longueur restent calées, même lancées à des tampons différents.
    #[test]
    fn loops_lock_to_the_clock() {
        let ramp: Vec<f32> = (0..700).map(|i| i as f32 / 1400.0).collect();
        let (mut mixer, ctrl, id) = setup(&ramp);
        ctrl.play(id, PlaySoundParams { looped: true, volume: 1.0 });
        fill(&mut mixer, 512);
        fill(&mut mixer, 333);
        ctrl.play(id, PlaySoundParams { looped: true, volume: 1.0 });
        fill(&mut mixer, 100);
        let (a, b) = (&mixer.mixer_state[0], &mixer.mixer_state[1]);
        assert_eq!(a.sample, b.sample);
        // Un son joué une fois commence toujours au début.
        let (mut mixer, ctrl, id) = setup(&ramp);
        fill(&mut mixer, 250);
        ctrl.play(id, PlaySoundParams { looped: false, volume: 1.0 });
        let b = fill(&mut mixer, 4);
        assert_eq!(b[0], 0.0);
    }

    /// La première boucle part de son début, même lancée longtemps après l'ouverture de la sortie audio ; les
    /// suivantes se calent sur elle.
    #[test]
    fn first_loop_starts_at_its_beginning() {
        let ramp: Vec<f32> = (0..700).map(|i| i as f32 / 1400.0).collect();
        let (mut mixer, ctrl, id) = setup(&ramp);
        // Une seconde et quelque de silence (la musique se charge), et un son joué une fois entre-temps.
        ctrl.play(id, PlaySoundParams { looped: false, volume: 1.0 });
        for _ in 0..100 {
            fill(&mut mixer, 512);
        }
        assert!(mixer.clock % 700 != 0 && mixer.mixer_state.is_empty());
        ctrl.play(id, PlaySoundParams { looped: true, volume: 1.0 });
        let b = fill(&mut mixer, 4);
        assert_eq!(b[0], 0.0, "la boucle commence au début");
        assert!((b[2] - 1.0 / 1400.0).abs() < 1e-4, "puis avance d'une trame : {}", b[2]);
        fill(&mut mixer, 333);
        ctrl.play(id, PlaySoundParams { looped: true, volume: 1.0 });
        fill(&mut mixer, 100);
        let (a, b) = (&mixer.mixer_state[0], &mixer.mixer_state[1]);
        assert_eq!(a.sample, b.sample, "la seconde boucle se cale sur la première");
        // Plus aucune boucle : la suivante repart de son début.
        ctrl.stop_all(id);
        fill(&mut mixer, 77);
        ctrl.play(id, PlaySoundParams { looped: true, volume: 1.0 });
        assert_eq!(fill(&mut mixer, 1)[0], 0.0);
    }

    /// Le volume général glisse vers zéro (pause) puis remonte (reprise), sans saut.
    #[test]
    fn master_fades() {
        let (mut mixer, ctrl, id) = setup(&vec![0.5; 1000]);
        ctrl.play(id, PlaySoundParams { looped: true, volume: 1.0 });
        fill(&mut mixer, 256);
        mixer.set_master(0.0);
        let b = fill(&mut mixer, 4096);
        assert!(max_step(&b) <= 0.5 / MASTER_RAMP_FRAMES + 1e-4);
        assert_eq!(b[b.len() - 1], 0.0);
        mixer.set_master(1.0);
        let b = fill(&mut mixer, 4096);
        assert!(max_step(&b) <= 0.5 / MASTER_RAMP_FRAMES + 1e-4);
        assert!((b[b.len() - 1] - 0.5).abs() < 1e-3);
    }

    /// Sans sortie audio, les boucles sont gardées (elles reprendront), les sons d'un coup oubliés.
    #[test]
    fn no_output_keeps_loops() {
        let (mut mixer, ctrl, id) = setup(&vec![0.5; 1000]);
        ctrl.play(id, PlaySoundParams { looped: true, volume: 0.0 });
        ctrl.play(id, PlaySoundParams { looped: false, volume: 1.0 });
        ctrl.set_volume_all(id, 0.7);
        mixer.discard_pending();
        assert_eq!(mixer.mixer_state.len(), 1);
        assert!(mixer.mixer_state[0].looped && mixer.mixer_state[0].target == 0.7);
        assert!(fill(&mut mixer, 512).iter().any(|&x| x != 0.0));
    }
}
