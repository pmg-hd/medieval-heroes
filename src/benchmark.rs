use crate::{App, Class, Key, Mode};
use std::time::Instant;

/// Repeat the same camera path and fixed simulation steps with and without
/// generated frames. The warmup excludes map construction and initial uploads.
#[derive(Default)]
pub struct Run {
    frame: u32,
    started: Option<Instant>,
    previous: Option<Instant>,
    samples: Vec<f32>,
    real: u32,
    report: String,
}
const WARMUP: u32 = 36;
const MEASURED: u32 = 240;
const BLOCK: u32 = WARMUP + MEASURED;
impl Run {
    pub fn prepare(&self, a: &mut App) {
        let block = self.frame / BLOCK;
        let n = self.frame % BLOCK;
        if n == 0 {
            a.seed = 4;
            a.s.mode = if block < 2 { Mode::Flags } else { Mode::Bases };
            a.s.class = Class::Mage;
            a.s.resolution = 3;
            a.s.fg = block % 2 == 1;
            a.start();
            a.g.step(a.g.countdown, Default::default());
            a.keys.insert(Key::W);
        }
        let t = n as f32 / 60.;
        a.cam.yaw = std::f32::consts::FRAC_PI_2 + 0.23 * (t * 2.).sin();
        a.cam.pitch = 0.28 + 0.10 * (t * 1.9).sin();
    }
    pub fn sample(&mut self, a: &mut App, rendered: bool, size: (u32, u32)) -> std::io::Result<()> {
        self.frame += 1;
        let now = Instant::now();
        let n = self.frame % BLOCK;
        if n == WARMUP {
            self.started = Some(now);
            self.previous = Some(now);
            self.real = 0;
            self.samples.clear();
        } else if n == 0 || n > WARMUP {
            self.real += rendered as u32;
            self.samples
                .push((now - self.previous.replace(now).unwrap()).as_secs_f32() * 1000.);
        }
        if n == 0 {
            let seconds = (now - self.started.unwrap()).as_secs_f32();
            self.samples.sort_by(f32::total_cmp);
            let p95 = self.samples[(MEASURED * 95 / 100) as usize - 1];
            let line = format!(
                "{} | {}x{} | {:?} | FG {} | {} presented, {} rendered | {:.1} presented FPS | {:.1} rendered FPS | {:.2} ms p95\n",
                a.stats.adapter,
                size.0,
                size.1,
                a.s.mode,
                a.s.fg,
                MEASURED,
                self.real,
                MEASURED as f32 / seconds,
                self.real as f32 / seconds,
                p95
            );
            eprint!("{line}");
            self.report.push_str(&line);
            if self.frame == BLOCK * 4 {
                std::fs::write("qa/benchmark.txt", &self.report)?;
                a.quit = true;
            }
        }
        Ok(())
    }
}
