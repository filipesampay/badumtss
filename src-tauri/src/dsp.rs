//! Processamento de voz em tempo real.
//!
//! Base: LPC (linear predictive coding). A cada ~5 ms o trecho recente da voz
//! é analisado e separado em dois pedaços:
//!   * envelope espectral (os "formantes", o timbre do trato vocal) -> coeficientes LPC
//!   * resíduo (a excitação: vibração das cordas vocais / ruído)
//!
//! Robô:      troca o resíduo por dois osciladores dente-de-serra (vocoder / talkbox).
//! Feminina:  sobe o pitch do resíduo e sobe os formantes num fator menor e separado,
//!            o que evita o efeito "esquilo" de um pitch shift simples.

use std::f32::consts::PI;

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize, Hash)]
#[serde(rename_all = "lowercase")]
pub enum VoiceMode {
    Off,
    Robot,
    Female,
}

impl VoiceMode {
    pub fn to_u8(self) -> u8 {
        match self {
            VoiceMode::Off => 0,
            VoiceMode::Robot => 1,
            VoiceMode::Female => 2,
        }
    }
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => VoiceMode::Robot,
            2 => VoiceMode::Female,
            _ => VoiceMode::Off,
        }
    }
}

/// Parâmetros ajustáveis pela interface.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct VoiceParams {
    /// Semitons de subida do pitch na voz feminina.
    pub female_semitones: f32,
    /// Fator de escala dos formantes (1.0 = intocado).
    pub female_formant: f32,
    /// Frequência base do sintetizador do robô (Hz).
    pub robot_hz: f32,
}

impl Default for VoiceParams {
    fn default() -> Self {
        Self { female_semitones: 5.0, female_formant: 1.17, robot_hz: 110.0 }
    }
}

const ORDER: usize = 24;
const PRE_EMPH: f32 = 0.94;

pub struct VoiceFx {
    sr: f32,
    n: usize,
    hop: usize,
    hist: Vec<f32>,
    hist_pos: usize,
    since_update: usize,
    window: Vec<f32>,
    frame: Vec<f32>,

    a_an: [f32; ORDER + 1],
    a_syn: [f32; ORDER + 1],
    syn_mem: [f32; ORDER],
    gain: f32,
    gain_target: f32,

    prev_in: f32,
    prev_out: f32,

    shifter: PitchShifter,

    env: f32,
    osc1: f32,
    osc2: f32,
    noise: u32,

    // limitador de pico na saída com efeito (ataque instantâneo, soltura lenta)
    lim: f32,
    // crossfade entre modos para não estalar
    mix: f32,
    last_mode: VoiceMode,
}

impl VoiceFx {
    pub fn new(sr: u32) -> Self {
        let sr = sr as f32;
        // janela de análise ~21 ms, potência de 2
        let n = ((sr * 0.021) as usize).next_power_of_two().clamp(256, 2048);
        let hop = n / 4;
        let window = (0..n).map(|i| hann(i, n)).collect();
        let mut a = [0.0; ORDER + 1];
        a[0] = 1.0;
        Self {
            sr,
            n,
            hop,
            hist: vec![0.0; n],
            hist_pos: 0,
            since_update: 0,
            window,
            frame: vec![0.0; n * 2],
            a_an: a,
            a_syn: a,
            syn_mem: [0.0; ORDER],
            gain: 1.0,
            gain_target: 1.0,
            prev_in: 0.0,
            prev_out: 0.0,
            shifter: PitchShifter::new(sr),
            env: 0.0,
            osc1: 0.0,
            osc2: 0.0,
            noise: 0x1234_5678,
            lim: 1.0,
            mix: 0.0,
            last_mode: VoiceMode::Off,
        }
    }

    /// Processa um bloco mono in-place.
    pub fn process(&mut self, buf: &mut [f32], mode: VoiceMode, p: &VoiceParams) {
        let target_mix = if mode == VoiceMode::Off { 0.0 } else { 1.0 };
        if mode != VoiceMode::Off {
            self.last_mode = mode;
        }
        let effect_mode = self.last_mode;
        let ratio = 2f32.powf(p.female_semitones / 12.0);
        let fade_step = 1.0 / (self.sr * 0.03);

        for x in buf.iter_mut() {
            let dry = *x;

            // pré-ênfase + histórico de análise
            let xp = dry - PRE_EMPH * self.prev_in;
            self.prev_in = dry;
            self.hist[self.hist_pos] = xp;
            self.hist_pos = (self.hist_pos + 1) % self.n;

            self.since_update += 1;
            if self.since_update >= self.hop {
                self.since_update = 0;
                self.analyze(effect_mode, p);
            }

            // resíduo = A(z) * x
            let mut e = xp;
            for k in 1..=ORDER {
                let idx = (self.hist_pos + self.n - 1 - k) % self.n;
                e += self.a_an[k] * self.hist[idx];
            }

            // nova excitação
            let ex = match effect_mode {
                VoiceMode::Robot => {
                    self.env = self.env * 0.998 + 0.002 * e * e;
                    let amp = self.env.sqrt();
                    let f1 = p.robot_hz / self.sr;
                    let f2 = p.robot_hz * 1.5 / self.sr; // quinta justa: som de "acorde" sintetizado
                    let s1 = saw_blep(&mut self.osc1, f1);
                    let s2 = saw_blep(&mut self.osc2, f2);
                    let n = self.white() * 0.25; // um pouco de ar para as consoantes
                    (s1 * 0.8 + s2 * 0.6 + n) * amp * 0.45
                }
                VoiceMode::Female => self.shifter.process(e, ratio) * self.gain,
                VoiceMode::Off => e,
            };
            self.gain += (self.gain_target - self.gain) * 0.002;

            // síntese: 1/A'(z)
            let mut s = ex;
            for k in 1..=ORDER {
                s -= self.a_syn[k] * self.syn_mem[k - 1];
            }
            if !s.is_finite() {
                s = 0.0;
                self.syn_mem = [0.0; ORDER];
            }
            self.syn_mem.copy_within(0..ORDER - 1, 1);
            self.syn_mem[0] = s;

            // de-ênfase
            let wet = s + PRE_EMPH * self.prev_out;
            self.prev_out = wet;
            let peak = wet.abs() * self.lim;
            if peak > 0.85 {
                self.lim = 0.85 / wet.abs();
            } else {
                self.lim += (1.0 - self.lim) * 0.0002;
            }
            let wet = wet * self.lim;

            if self.mix < target_mix {
                self.mix = (self.mix + fade_step).min(1.0);
            } else if self.mix > target_mix {
                self.mix = (self.mix - fade_step).max(0.0);
            }
            *x = soft_clip(dry * (1.0 - self.mix) + wet * self.mix);
        }
    }

    fn analyze(&mut self, mode: VoiceMode, p: &VoiceParams) {
        // quadro em ordem cronológica
        let n = self.n;
        let mut chron = std::mem::take(&mut self.frame);
        chron.resize(n * 2, 0.0);
        for i in 0..n {
            chron[i] = self.hist[(self.hist_pos + i) % n];
        }

        let mut r = [0.0f32; ORDER + 1];
        autocorr_windowed(&chron[..n], &self.window, &mut r);
        let (a, err_a) = match levinson(&r) {
            Some(v) => v,
            None => {
                self.frame = chron;
                return;
            }
        };
        self.a_an = a;

        match mode {
            VoiceMode::Female => {
                // Formantes escalados por alfa: comprime o quadro no tempo (x'(m) = x(m*alfa))
                // e analisa de novo. Frequências do envelope sobem pelo fator alfa.
                let alpha = p.female_formant.clamp(0.7, 1.6);
                let m = ((n as f32) / alpha) as usize;
                let (src, dst) = chron.split_at_mut(n);
                for i in 0..m {
                    let pos = (n - 1) as f32 - ((m - 1 - i) as f32) * alpha;
                    dst[i] = lerp_at(src, pos);
                }
                let w: Vec<f32> = (0..m).map(|i| hann(i, m)).collect();
                let mut rw = [0.0f32; ORDER + 1];
                autocorr_windowed(&dst[..m], &w, &mut rw);
                if let Some((aw, err_w)) = levinson(&rw) {
                    self.a_syn = aw;
                    self.gain_target = (err_w / err_a.max(1e-6)).sqrt().clamp(0.5, 1.6);
                } else {
                    self.a_syn = a;
                    self.gain_target = 1.0;
                }
            }
            _ => {
                self.a_syn = a;
                self.gain_target = 1.0;
            }
        }
        // alarga a banda dos formantes (a_k *= γ^k): ressonâncias menos pontudas, sem picos
        let mut g = 1.0f32;
        for k in 1..=ORDER {
            g *= 0.985;
            self.a_syn[k] *= g;
        }
        self.frame = chron;
    }

    fn white(&mut self) -> f32 {
        // xorshift
        let mut x = self.noise;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.noise = x;
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

fn hann(i: usize, n: usize) -> f32 {
    0.5 - 0.5 * (2.0 * PI * i as f32 / (n as f32 - 1.0)).cos()
}

fn lerp_at(s: &[f32], pos: f32) -> f32 {
    if pos <= 0.0 {
        return s[0];
    }
    let i = pos as usize;
    if i + 1 >= s.len() {
        return s[s.len() - 1];
    }
    let f = pos - i as f32;
    s[i] * (1.0 - f) + s[i + 1] * f
}

fn autocorr_windowed(x: &[f32], w: &[f32], r: &mut [f32; ORDER + 1]) {
    let n = x.len();
    let mut xw = Vec::with_capacity(n);
    for i in 0..n {
        xw.push(x[i] * w[i]);
    }
    for lag in 0..=ORDER {
        let mut acc = 0.0f64;
        for i in lag..n {
            acc += (xw[i] * xw[i - lag]) as f64;
        }
        r[lag] = acc as f32;
    }
    // lag window (suaviza picos estreitos) + correção de ruído branco
    for (lag, v) in r.iter_mut().enumerate().skip(1) {
        let g = (-0.5 * (0.012 * lag as f32).powi(2)).exp();
        *v *= g;
    }
    r[0] *= 1.0001;
}

/// Levinson-Durbin. Retorna (a, erro_normalizado) com A(z) = 1 + Σ a_k z^-k.
fn levinson(r: &[f32; ORDER + 1]) -> Option<([f32; ORDER + 1], f32)> {
    if r[0] < 1e-9 {
        return None;
    }
    let mut a = [0.0f64; ORDER + 1];
    let mut tmp = [0.0f64; ORDER + 1];
    a[0] = 1.0;
    let r0 = r[0] as f64;
    let mut err = r0;
    for i in 1..=ORDER {
        let mut acc = r[i] as f64;
        for j in 1..i {
            acc += a[j] * r[i - j] as f64;
        }
        let k = -acc / err;
        if !k.is_finite() || k.abs() >= 1.0 {
            return None;
        }
        tmp[..=i].copy_from_slice(&a[..=i]);
        for j in 1..i {
            a[j] = tmp[j] + k * tmp[i - j];
        }
        a[i] = k;
        err *= 1.0 - k * k;
    }
    let mut out = [0.0f32; ORDER + 1];
    for i in 0..=ORDER {
        out[i] = a[i] as f32;
    }
    Some((out, (err / r0) as f32))
}

fn saw_blep(phase: &mut f32, dt: f32) -> f32 {
    *phase += dt;
    if *phase >= 1.0 {
        *phase -= 1.0;
    }
    let t = *phase;
    let mut v = 2.0 * t - 1.0;
    // polyBLEP anti-aliasing
    if t < dt {
        let x = t / dt;
        v -= x + x - x * x - 1.0;
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        v -= x * x + x + x + 1.0;
    }
    v
}

fn soft_clip(x: f32) -> f32 {
    if x.abs() < 0.8 { x } else { x.signum() * (0.8 + 0.2 * ((x.abs() - 0.8) / 0.2).tanh()) }
}

/// Pitch shifter por linha de atraso com duas leituras cruzadas (estilo "Doppler").
struct PitchShifter {
    buf: Vec<f32>,
    w: usize,
    phase: f32,
    win: f32,
}

impl PitchShifter {
    fn new(sr: f32) -> Self {
        let win = (sr * 0.03).max(64.0);
        let len = ((win as usize) * 2 + 8).next_power_of_two();
        Self { buf: vec![0.0; len], w: 0, phase: 0.0, win }
    }

    fn process(&mut self, x: f32, ratio: f32) -> f32 {
        let len = self.buf.len();
        self.buf[self.w] = x;
        self.phase -= (ratio - 1.0) / self.win;
        self.phase = self.phase.rem_euclid(1.0);
        let p2 = (self.phase + 0.5).fract();
        let y = self.tap(1.0 + self.phase * self.win) * (PI * self.phase).sin().powi(2)
            + self.tap(1.0 + p2 * self.win) * (PI * p2).sin().powi(2);
        self.w = (self.w + 1) % len;
        y
    }

    fn tap(&self, delay: f32) -> f32 {
        let len = self.buf.len();
        let pos = self.w as f32 - delay + len as f32;
        let i = pos as usize;
        let f = pos - i as f32;
        let a = self.buf[i % len];
        let b = self.buf[(i + 1) % len];
        a * (1.0 - f) + b * f
    }
}

/// Reamostragem linear simples (para efeitos curtos é suficiente).
pub fn resample(input: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to || input.is_empty() {
        return input.to_vec();
    }
    let ratio = from as f64 / to as f64;
    let out_len = ((input.len() as f64) / ratio).floor() as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let pos = i as f64 * ratio;
        let idx = pos as usize;
        let f = (pos - idx as f64) as f32;
        let a = input[idx];
        let b = *input.get(idx + 1).unwrap_or(&a);
        out.push(a + (b - a) * f);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voiced(sr: f32, f0: f32, len: usize) -> Vec<f32> {
        // pulso glotal grosseiro filtrado: soma de harmônicos decrescentes
        (0..len)
            .map(|i| {
                let t = i as f32 / sr;
                (1..30).map(|h| (2.0 * PI * f0 * h as f32 * t).sin() / h as f32).sum::<f32>() * 0.1
            })
            .collect()
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }

    #[test]
    fn modes_are_finite_and_keep_level() {
        let sr = 48_000;
        let input = voiced(sr as f32, 120.0, sr as usize);
        for mode in [VoiceMode::Off, VoiceMode::Robot, VoiceMode::Female] {
            let mut fx = VoiceFx::new(sr);
            let mut buf = input.clone();
            for chunk in buf.chunks_mut(480) {
                fx.process(chunk, mode, &VoiceParams::default());
            }
            assert!(buf.iter().all(|v| v.is_finite()), "{mode:?} gerou NaN");
            let tail = &buf[sr as usize / 2..];
            let ratio = rms(tail) / rms(&input[sr as usize / 2..]);
            assert!((0.2..5.0).contains(&ratio), "{mode:?} nível fora: {ratio}");
        }
    }

    #[test]
    fn silence_stays_silent() {
        let mut fx = VoiceFx::new(44_100);
        let mut buf = vec![0.0; 44_100];
        fx.process(&mut buf, VoiceMode::Robot, &VoiceParams::default());
        assert!(buf.iter().all(|v| v.abs() < 1e-3));
    }

    #[test]
    fn resample_length() {
        let x = vec![0.0; 44_100];
        assert_eq!(resample(&x, 44_100, 48_000).len(), 48_000);
    }
}
