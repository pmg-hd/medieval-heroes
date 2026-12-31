//! Four independent output buses. Live SDL playback and offline capture use
//! the same mixer, including channel gains, attenuation and headroom.
mod bank;
mod events;
mod spatial;
#[cfg(test)]
mod tests;
mod voices;
use crate::Settings;
use bank::*;
use glam::{Vec2, vec2};
use medieval_heroes::sim::*;
use sdl3::audio::{AudioFormat, AudioSpec, AudioStreamOwner};
use spatial::{Ears, Path};
use voices::{Source, Sustain, Voice};

const RATE: f32 = 24000.;
const BLOCK: usize = 1024;

#[derive(Default)]
pub struct Mixer {
    stream: Option<AudioStreamOwner>,
    export: Option<std::fs::File>,
    world: Vec<Voice>,
    ui: Vec<Voice>,
    loops: Vec<Sustain>,
    cursor: usize,
    submitted: usize,
    duck: usize,
    duck_gain: f32,
    preview: usize,
    random: u32,
    clock: f32,
    error: Option<Fail>,
    selected: Option<usize>,
    retry: f32,
    reminder: f32,
    heartbeat: f32,
    jumping: bool,
    steps: Vec<bool>,
    water: Vec2,
    river: Vec2,
    environment: f32,
}
impl Mixer {
    pub fn open(sdl: &sdl3::Sdl) -> Result<Self, sdl3::Error> {
        let spec = AudioSpec {
            freq: Some(RATE as i32),
            channels: Some(2),
            format: Some(AudioFormat::F32LE),
        };
        let stream = sdl
            .audio()?
            .open_playback_device(&spec)?
            .open_device_stream(Some(&spec))?;
        stream.resume()?;
        Ok(Self {
            stream: Some(stream),
            ..Self::default()
        })
    }
    pub fn recorder(path: &str) -> std::io::Result<Self> {
        Ok(Self {
            export: Some(std::fs::File::create(path)?),
            ..Self::default()
        })
    }
    fn reset_match(&mut self) {
        let (stream, export, cursor) = (self.stream.take(), self.export.take(), self.cursor);
        *self = Self {
            stream,
            export,
            cursor,
            submitted: self.submitted,
            ..Self::default()
        };
    }
    fn rand(&mut self) -> u32 {
        self.random = self.random.wrapping_mul(1664525).wrapping_add(1013904223);
        self.random
    }

    fn mix(&mut self, out: &mut [f32], s: &Settings, in_world: bool) {
        let n = out.len() / 2;
        let mut world = [Vec2::ZERO; BLOCK];
        let mut ui = [Vec2::ZERO; BLOCK];
        self.world.retain_mut(|v| v.render(&mut world[..n]));
        self.loops.retain_mut(|v| {
            v.active &= in_world;
            v.render(&mut world[..n])
        });
        self.ui.retain_mut(|v| v.render(&mut ui[..n]));
        self.preview = self.preview.saturating_sub(n);
        for (i, frame) in out.chunks_exact_mut(2).enumerate() {
            let stereo = |data: Clip| {
                let j = (self.cursor % (data.len() / 4)) * 2;
                vec2(read(data, j), read(data, j + 1))
            };
            // Lift the quiet opening of the theme without changing the loud
            // battle section. The edit is already faded at both ends.
            let sec = (self.cursor % (MUSIC.len() / 4)) as f32 / RATE;
            let intro = ((15. - sec) / 2.5).clamp(0., 1.);
            let music = stereo(MUSIC) * s.music * (1. + 1.08 * intro);
            self.river += (self.water - self.river) * 0.00045;
            self.environment += (if in_world { 1. } else { 0. } - self.environment) * 0.00075;
            let brook = read(BROOK, self.cursor % (BROOK.len() / 2));
            let air =
                (stereo(VALE) * 0.285 + self.river * (brook * 0.52)) * self.environment * s.ambient;
            let duck = if self.duck > 0 { s.alerts * 0.54 } else { 0. };
            self.duck = self.duck.saturating_sub(1);
            self.duck_gain += (duck - self.duck_gain) * if duck > 0. { 0.012 } else { 0.00024 };
            let scene = world[i] * s.sfx + music + air;
            let mix = scene * (1. - self.duck_gain) + ui[i] * s.alerts;
            // Leave ordinary levels untouched. Round off only the loudest
            // coincidences, for example several area attacks on the listener.
            let limit = |x: f32| {
                let excess = (x.abs() - 0.76).max(0.);
                x.signum() * (x.abs().min(0.76) + excess / (1. + excess / 0.24))
            };
            frame.copy_from_slice(&[limit(mix.x), limit(mix.y)]);
            self.cursor = self.cursor.wrapping_add(1);
        }
    }
    pub fn submitted(&self) -> usize {
        self.submitted
    }
    pub fn pump(&mut self, s: &Settings, in_world: bool, muted: bool) -> Result<(), sdl3::Error> {
        let queued = self
            .stream
            .as_ref()
            .map(|s| s.queued_bytes())
            .transpose()?
            .unwrap_or(0) as usize
            / 8;
        let frames = if self.export.is_some() {
            400
        } else {
            BLOCK.saturating_sub(queued)
        };
        if frames < 64 {
            return Ok(());
        }
        let mut pcm = [0.; BLOCK * 2];
        let output = &mut pcm[..frames * 2];
        self.mix(output, s, in_world);
        if muted {
            output.fill(0.);
        }
        if let Some(stream) = &self.stream {
            stream.put_data_f32(output)?;
            self.submitted += frames;
        }
        if let Some(file) = &mut self.export {
            use std::io::Write;
            file.write_all(bytemuck::cast_slice(output))
                .expect("Cannot write audio capture");
        }
        Ok(())
    }
}
