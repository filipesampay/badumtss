//! Motor de áudio.
//!
//!   microfone ──► ring ──► [reamostra] ──► efeito de voz ──► + SFX ──► saída "microfone virtual"
//!                                                   │                     (VB-Cable / BlackHole / BadumTss_Sink)
//!                                                   └──► ring ──► + SFX ──► monitor (seus fones)
//!
//! Discord / jogo escutam o dispositivo virtual como se fosse um microfone.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, SampleFormat, Stream, SupportedStreamConfig};
use crossbeam_channel::{Receiver, Sender, unbounded};
use ringbuf::HeapRb;
use ringbuf::traits::{Consumer, Observer, Producer, Split};

use crate::dsp::{VoiceFx, VoiceMode, VoiceParams, resample};

// ───────────────────────── dispositivos ─────────────────────────

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
}

pub fn host() -> cpal::Host {
    // No Linux preferimos o PulseAudio (funciona também sobre PipeWire): os "sinks"
    // aparecem pelo nome, inclusive o BadumTss_Sink criado pelo app.
    #[cfg(target_os = "linux")]
    {
        if let Ok(h) = cpal::host_from_id(cpal::HostId::PulseAudio) {
            return h;
        }
    }
    cpal::default_host()
}

fn describe(d: &Device) -> Option<DeviceInfo> {
    let id = d.id().ok()?.to_string();
    let name = d.description().map(|x| x.name().to_string()).unwrap_or_else(|_| id.clone());
    Some(DeviceInfo { id, name })
}

pub fn list_inputs() -> Vec<DeviceInfo> {
    host().input_devices().map(|it| it.filter_map(|d| describe(&d)).collect()).unwrap_or_default()
}

pub fn list_outputs() -> Vec<DeviceInfo> {
    host().output_devices().map(|it| it.filter_map(|d| describe(&d)).collect()).unwrap_or_default()
}

pub fn default_input() -> Option<DeviceInfo> {
    host().default_input_device().and_then(|d| describe(&d))
}

pub fn default_output() -> Option<DeviceInfo> {
    host().default_output_device().and_then(|d| describe(&d))
}

const VIRTUAL_HINTS: &[&str] = &["cable input", "vb-audio", "voicemeeter input", "blackhole", "badumtss", "loopback"];

pub fn is_virtual(name: &str) -> bool {
    let n = name.to_lowercase();
    VIRTUAL_HINTS.iter().any(|h| n.contains(h))
}

pub fn guess_virtual_output(outs: &[DeviceInfo]) -> Option<DeviceInfo> {
    outs.iter().find(|d| is_virtual(&d.name) || is_virtual(&d.id)).cloned()
}

fn find_device(id: &str, input: bool) -> Option<Device> {
    let h = host();
    if let Ok(parsed) = id.parse() {
        if let Some(d) = h.device_by_id(&parsed) {
            return Some(d);
        }
    }
    let devs = if input { h.input_devices().ok()?.collect::<Vec<_>>() } else { h.output_devices().ok()?.collect() };
    devs.into_iter().find(|d| d.id().map(|i| i.to_string() == id).unwrap_or(false))
}

/// Linux: cria um sink nulo + uma fonte remapeada (aparece como microfone "BadumTss_Mic").
#[cfg(target_os = "linux")]
pub fn create_linux_virtual_mic() -> Result<String> {
    use std::process::Command;
    let run = |args: &[&str]| -> Result<String> {
        let o = Command::new("pactl").args(args).output().context("pactl não encontrado (instale pulseaudio-utils)")?;
        if !o.status.success() {
            bail!("pactl {:?}: {}", args, String::from_utf8_lossy(&o.stderr));
        }
        Ok(String::from_utf8_lossy(&o.stdout).to_string())
    };
    let sinks = run(&["list", "short", "sinks"])?;
    if !sinks.contains("badumtss_sink") {
        run(&[
            "load-module",
            "module-null-sink",
            "sink_name=badumtss_sink",
            "sink_properties=device.description=BadumTss_Sink",
        ])?;
    }
    let sources = run(&["list", "short", "sources"])?;
    if !sources.contains("badumtss_mic") {
        run(&[
            "load-module",
            "module-remap-source",
            "master=badumtss_sink.monitor",
            "source_name=badumtss_mic",
            "source_properties=device.description=BadumTss_Mic",
        ])?;
    }
    Ok("Pronto: o app toca em \"BadumTss_Sink\" e no Discord você escolhe \"BadumTss_Mic\" como microfone.".into())
}

// ───────────────────────── sons ─────────────────────────

#[derive(Clone)]
pub struct Sound {
    pub samples: Arc<Vec<f32>>, // mono
    pub rate: u32,
}

pub fn decode_file(path: &Path) -> Result<Sound> {
    use symphonia::core::codecs::audio::AudioDecoderOptions;
    use symphonia::core::errors::Error as SErr;
    use symphonia::core::formats::probe::Hint;
    use symphonia::core::formats::{FormatOptions, TrackType};
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;

    let file = std::fs::File::open(path)?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let mut format = symphonia::default::get_probe()
        .probe(&hint, mss, FormatOptions::default(), MetadataOptions::default())
        .context("formato de áudio não reconhecido")?;
    let track = format.default_track(TrackType::Audio).ok_or_else(|| anyhow!("sem trilha de áudio"))?;
    let track_id = track.id;
    let params = track.codec_params.as_ref().and_then(|p| p.audio()).ok_or_else(|| anyhow!("sem codec"))?;
    let mut decoder =
        symphonia::default::get_codecs().make_audio_decoder(params, &AudioDecoderOptions::default())?;

    let mut mono = Vec::new();
    let mut rate = 0u32;
    let mut inter: Vec<f32> = Vec::new();
    loop {
        let packet = match format.next_packet() {
            Ok(Some(p)) => p,
            Ok(None) => break,
            Err(SErr::IoError(_)) => break,
            Err(e) => return Err(e.into()),
        };
        if packet.track_id != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(buf) => {
                let ch = buf.spec().channels().count().max(1);
                rate = buf.spec().rate();
                inter.resize(buf.samples_interleaved(), 0.0);
                buf.copy_to_slice_interleaved(&mut inter);
                for frame in inter.chunks(ch) {
                    mono.push(frame.iter().sum::<f32>() / ch as f32);
                }
            }
            Err(SErr::DecodeError(_)) => continue,
            Err(_) => break,
        }
    }
    if mono.is_empty() || rate == 0 {
        bail!("arquivo vazio");
    }
    Ok(Sound { samples: Arc::new(mono), rate })
}

// ───────────────────────── estado compartilhado ─────────────────────────

pub struct AtomicF32(AtomicU32);
impl AtomicF32 {
    pub fn new(v: f32) -> Self {
        Self(AtomicU32::new(v.to_bits()))
    }
    pub fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }
    pub fn set(&self, v: f32) {
        self.0.store(v.to_bits(), Ordering::Relaxed)
    }
}

pub struct Shared {
    pub mic_gain: AtomicF32,
    pub sfx_gain: AtomicF32,
    pub monitor_gain: AtomicF32,
    pub mic_on: AtomicBool,
    pub monitor_sfx: AtomicBool,
    pub monitor_voice: AtomicBool,
    pub voice_mode: AtomicU8,
    pub params: Mutex<VoiceParams>,
    pub mic_level: AtomicF32,
}

impl Shared {
    pub fn mode(&self) -> VoiceMode {
        VoiceMode::from_u8(self.voice_mode.load(Ordering::Relaxed))
    }
    pub fn set_mode(&self, m: VoiceMode) {
        self.voice_mode.store(m.to_u8(), Ordering::Relaxed)
    }
}

enum Cmd {
    Play { key: String, data: Arc<Vec<f32>> },
    Stop(String),
    StopAll,
}

struct Mixer {
    rx: Receiver<Cmd>,
    voices: Vec<(String, Arc<Vec<f32>>, usize)>,
}

impl Mixer {
    fn mix_into(&mut self, out: &mut [f32], gain: f32) {
        while let Ok(c) = self.rx.try_recv() {
            match c {
                Cmd::Play { key, data } => {
                    if self.voices.len() < 32 {
                        self.voices.push((key, data, 0));
                    }
                }
                Cmd::Stop(k) => self.voices.retain(|v| v.0 != k),
                Cmd::StopAll => self.voices.clear(),
            }
        }
        for (_, data, pos) in self.voices.iter_mut() {
            let n = out.len().min(data.len() - *pos);
            for (o, s) in out[..n].iter_mut().zip(&data[*pos..*pos + n]) {
                *o += s * gain;
            }
            *pos += n;
        }
        self.voices.retain(|v| v.2 < v.1.len());
    }
}

/// Ponte entre dois relógios de áudio diferentes (ex.: mic a 44.1 kHz, cabo a 48 kHz):
/// reamostra linearmente e corrige o desvio de relógio ajustando a razão de leve.
struct Bridge {
    cons: ringbuf::HeapCons<f32>,
    base_step: f64,
    step: f64,
    pos: f64,
    prev: f32,
    cur: f32,
    target: usize,
    primed: bool,
}

impl Bridge {
    fn new(cons: ringbuf::HeapCons<f32>, in_rate: u32, out_rate: u32, target: usize) -> Self {
        let s = in_rate as f64 / out_rate as f64;
        Self { cons, base_step: s, step: s, pos: 0.0, prev: 0.0, cur: 0.0, target, primed: false }
    }

    fn begin_block(&mut self) {
        let fill = self.cons.occupied_len();
        if !self.primed {
            if fill >= self.target {
                self.primed = true;
            } else {
                return;
            }
        }
        if fill > self.target * 4 {
            // atrasou demais: descarta o excesso para não acumular latência
            let drop = fill - self.target;
            for _ in 0..drop {
                self.cons.try_pop();
            }
        }
        let err = (fill as f64 - self.target as f64) / self.target as f64;
        self.step = self.base_step * (1.0 + 0.003 * err.clamp(-1.0, 1.0));
    }

    #[inline]
    fn next(&mut self) -> f32 {
        if !self.primed {
            return 0.0;
        }
        self.pos += self.step;
        while self.pos >= 1.0 {
            self.pos -= 1.0;
            self.prev = self.cur;
            match self.cons.try_pop() {
                Some(v) => self.cur = v,
                None => {
                    self.primed = false;
                    self.cur *= 0.5;
                }
            }
        }
        self.prev + (self.cur - self.prev) * self.pos as f32
    }

    fn drain(&mut self) {
        while self.cons.try_pop().is_some() {}
    }
}

// ───────────────────────── engine ─────────────────────────

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AudioConfig {
    pub input: Option<String>,
    pub output: Option<String>,
    pub monitor: Option<String>,
}

struct Running {
    _streams: Vec<Stream>,
    main_tx: Option<(Sender<Cmd>, u32)>,
    mon_tx: Option<(Sender<Cmd>, u32)>,
}

pub struct Engine {
    pub shared: Arc<Shared>,
    running: Mutex<Option<Running>>,
    sounds: Mutex<HashMap<String, Sound>>,
    resampled: Mutex<HashMap<(String, u32), Arc<Vec<f32>>>>,
    playing: Mutex<HashMap<String, Instant>>,
    pub status: Mutex<Vec<String>>,
}

impl Engine {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            shared: Arc::new(Shared {
                mic_gain: AtomicF32::new(1.0),
                sfx_gain: AtomicF32::new(0.6),
                monitor_gain: AtomicF32::new(0.6),
                mic_on: AtomicBool::new(true),
                monitor_sfx: AtomicBool::new(true),
                monitor_voice: AtomicBool::new(false),
                voice_mode: AtomicU8::new(0),
                params: Mutex::new(VoiceParams::default()),
                mic_level: AtomicF32::new(0.0),
            }),
            running: Mutex::new(None),
            sounds: Mutex::new(HashMap::new()),
            resampled: Mutex::new(HashMap::new()),
            playing: Mutex::new(HashMap::new()),
            status: Mutex::new(Vec::new()),
        })
    }

    pub fn stop(&self) {
        *self.running.lock().unwrap() = None;
    }

    /// (Re)inicia os streams. Erros de um dispositivo não derrubam os outros; vão para `status`.
    pub fn start(&self, cfg: &AudioConfig) {
        self.stop();
        self.resampled.lock().unwrap().clear();
        let mut status = Vec::new();
        let mut streams = Vec::new();

        // ring do microfone e do retorno de voz
        let mut mic_bridge_parts = None;
        if let Some(id) = &cfg.input {
            match self.open_input(id) {
                Ok((stream, cons, rate)) => {
                    streams.push(stream);
                    mic_bridge_parts = Some((cons, rate));
                }
                Err(e) => status.push(format!("Microfone: {e:#}")),
            }
        }

        let mut main_tx = None;
        let mut voice_ring_parts: Option<(ringbuf::HeapCons<f32>, u32)> = None;
        match &cfg.output {
            Some(id) => match self.open_main(id, mic_bridge_parts) {
                Ok((stream, tx, rate, vcons)) => {
                    streams.push(stream);
                    main_tx = Some((tx, rate));
                    voice_ring_parts = Some((vcons, rate));
                }
                Err(e) => status.push(format!("Saída virtual: {e:#}")),
            },
            None => status.push("Nenhum microfone virtual escolhido: os sons só tocam pra você.".into()),
        }

        let mut mon_tx = None;
        if let Some(id) = &cfg.monitor {
            if Some(id) == cfg.output.as_ref() {
                status.push("Monitor e saída virtual são o mesmo dispositivo; monitor desligado.".into());
            } else {
                match self.open_monitor(id, voice_ring_parts) {
                    Ok((stream, tx, rate)) => {
                        streams.push(stream);
                        mon_tx = Some((tx, rate));
                    }
                    Err(e) => status.push(format!("Monitor: {e:#}")),
                }
            }
        }

        for s in &streams {
            if let Err(e) = s.play() {
                status.push(format!("play: {e}"));
            }
        }
        *self.status.lock().unwrap() = status;
        *self.running.lock().unwrap() = Some(Running { _streams: streams, main_tx, mon_tx });
    }

    fn open_input(&self, id: &str) -> Result<(Stream, ringbuf::HeapCons<f32>, u32)> {
        let dev = find_device(id, true).ok_or_else(|| anyhow!("dispositivo não encontrado"))?;
        let sc = dev.default_input_config()?;
        let rate = sc.sample_rate();
        let (mut prod, cons) = HeapRb::<f32>::new(rate as usize).split();
        let shared = self.shared.clone();
        let mut peak = 0.0f32;
        let stream = build_input(&dev, &sc, move |mono| {
            let _ = prod.push_slice(mono);
            let p = mono.iter().fold(0.0f32, |a, v| a.max(v.abs()));
            peak = (peak * 0.9).max(p);
            shared.mic_level.set(peak);
        })?;
        Ok((stream, cons, rate))
    }

    fn open_main(
        &self,
        id: &str,
        mic: Option<(ringbuf::HeapCons<f32>, u32)>,
    ) -> Result<(Stream, Sender<Cmd>, u32, ringbuf::HeapCons<f32>)> {
        let dev = find_device(id, false).ok_or_else(|| anyhow!("dispositivo não encontrado"))?;
        let sc = dev.default_output_config()?;
        let rate = sc.sample_rate();
        let (tx, rx) = unbounded();
        let mut mixer = Mixer { rx, voices: Vec::new() };
        let mut bridge = mic.map(|(cons, in_rate)| {
            let target = (in_rate as usize * 30 / 1000).max(256);
            Bridge::new(cons, in_rate, rate, target)
        });
        let (mut vprod, vcons) = HeapRb::<f32>::new(rate as usize).split();
        let mut fx = VoiceFx::new(rate);
        let shared = self.shared.clone();
        let mut params = VoiceParams::default();

        let stream = build_output(&dev, &sc, move |buf| {
            buf.fill(0.0);
            if let Some(b) = bridge.as_mut() {
                b.begin_block();
                let g = shared.mic_gain.get();
                let on = shared.mic_on.load(Ordering::Relaxed);
                for s in buf.iter_mut() {
                    let v = b.next();
                    *s = if on { v * g } else { 0.0 };
                }
            }
            if let Ok(p) = shared.params.try_lock() {
                params = *p;
            }
            fx.process(buf, shared.mode(), &params);
            if shared.monitor_voice.load(Ordering::Relaxed) {
                let _ = vprod.push_slice(buf);
            }
            mixer.mix_into(buf, shared.sfx_gain.get());
            for s in buf.iter_mut() {
                *s = s.clamp(-1.0, 1.0);
            }
        })?;
        Ok((stream, tx, rate, vcons))
    }

    fn open_monitor(
        &self,
        id: &str,
        voice: Option<(ringbuf::HeapCons<f32>, u32)>,
    ) -> Result<(Stream, Sender<Cmd>, u32)> {
        let dev = find_device(id, false).ok_or_else(|| anyhow!("dispositivo não encontrado"))?;
        let sc = dev.default_output_config()?;
        let rate = sc.sample_rate();
        let (tx, rx) = unbounded();
        let mut mixer = Mixer { rx, voices: Vec::new() };
        let mut bridge = voice.map(|(cons, in_rate)| {
            let target = (in_rate as usize * 40 / 1000).max(256);
            Bridge::new(cons, in_rate, rate, target)
        });
        let shared = self.shared.clone();
        let stream = build_output(&dev, &sc, move |buf| {
            buf.fill(0.0);
            let g = shared.monitor_gain.get();
            if let Some(b) = bridge.as_mut() {
                if shared.monitor_voice.load(Ordering::Relaxed) {
                    b.begin_block();
                    for s in buf.iter_mut() {
                        *s = b.next() * g;
                    }
                } else {
                    b.drain();
                }
            }
            if shared.monitor_sfx.load(Ordering::Relaxed) {
                mixer.mix_into(buf, shared.sfx_gain.get() * g);
            } else {
                mixer.mix_into(buf, 0.0); // continua consumindo comandos
            }
            for s in buf.iter_mut() {
                *s = s.clamp(-1.0, 1.0);
            }
        })?;
        Ok((stream, tx, rate))
    }

    // ── sons ──

    pub fn has_sound(&self, key: &str) -> bool {
        self.sounds.lock().unwrap().contains_key(key)
    }

    pub fn load_sound(&self, key: &str, path: &Path) -> Result<()> {
        if self.has_sound(key) {
            return Ok(());
        }
        let s = decode_file(path)?;
        self.sounds.lock().unwrap().insert(key.to_string(), s);
        Ok(())
    }

    fn data_for(&self, key: &str, rate: u32) -> Option<Arc<Vec<f32>>> {
        let k = (key.to_string(), rate);
        if let Some(d) = self.resampled.lock().unwrap().get(&k) {
            return Some(d.clone());
        }
        let s = self.sounds.lock().unwrap().get(key)?.clone();
        let d = Arc::new(resample(&s.samples, s.rate, rate));
        self.resampled.lock().unwrap().insert(k, d.clone());
        Some(d)
    }

    pub fn play(&self, key: &str) {
        let Some(snd) = self.sounds.lock().unwrap().get(key).cloned() else { return };
        let targets: Vec<(Sender<Cmd>, u32)> = {
            let r = self.running.lock().unwrap();
            match r.as_ref() {
                Some(r) => r.main_tx.iter().chain(r.mon_tx.iter()).cloned().collect(),
                None => Vec::new(),
            }
        };
        for (tx, rate) in targets {
            if let Some(data) = self.data_for(key, rate) {
                let _ = tx.send(Cmd::Play { key: key.to_string(), data });
            }
        }
        let dur = Duration::from_secs_f64(snd.samples.len() as f64 / snd.rate as f64);
        self.playing.lock().unwrap().insert(key.to_string(), Instant::now() + dur);
    }

    pub fn stop_sound(&self, key: &str) {
        self.broadcast(|| Cmd::Stop(key.to_string()));
        self.playing.lock().unwrap().remove(key);
    }

    pub fn stop_all(&self) {
        self.broadcast(|| Cmd::StopAll);
        self.playing.lock().unwrap().clear();
    }

    /// Atalho: se está tocando, para; senão, toca.
    pub fn toggle(&self, key: &str) {
        if self.is_playing(key) { self.stop_sound(key) } else { self.play(key) }
    }

    pub fn is_playing(&self, key: &str) -> bool {
        self.playing.lock().unwrap().get(key).is_some_and(|t| *t > Instant::now())
    }

    pub fn playing_keys(&self) -> Vec<String> {
        let now = Instant::now();
        self.playing.lock().unwrap().iter().filter(|(_, t)| **t > now).map(|(k, _)| k.clone()).collect()
    }

    pub fn status(&self) -> Vec<String> {
        self.status.lock().unwrap().clone()
    }

    pub fn duration(&self, key: &str) -> Option<f32> {
        self.sounds.lock().unwrap().get(key).map(|s| s.samples.len() as f32 / s.rate as f32)
    }

    fn broadcast(&self, mk: impl Fn() -> Cmd) {
        if let Some(r) = self.running.lock().unwrap().as_ref() {
            for (tx, _) in r.main_tx.iter().chain(r.mon_tx.iter()) {
                let _ = tx.send(mk());
            }
        }
    }
}

// ───────────────────────── streams genéricos ─────────────────────────

fn err_fn(e: cpal::Error) {
    eprintln!("erro de áudio: {e}");
}

fn build_output(
    dev: &Device,
    sc: &SupportedStreamConfig,
    mut render: impl FnMut(&mut [f32]) + Send + 'static,
) -> Result<Stream> {
    let cfg = sc.config();
    let ch = cfg.channels as usize;
    macro_rules! go {
        ($t:ty) => {{
            let mut mono: Vec<f32> = vec![0.0; 4096];
            dev.build_output_stream::<$t, _, _>(
                cfg,
                move |data: &mut [$t], _| {
                    let frames = data.len() / ch;
                    if mono.len() < frames {
                        mono.resize(frames, 0.0);
                    }
                    let m = &mut mono[..frames];
                    render(m);
                    for (fr, v) in data.chunks_mut(ch).zip(m.iter()) {
                        let s = <$t as cpal::Sample>::from_sample(*v);
                        fr.fill(s);
                    }
                },
                err_fn,
                None,
            )?
        }};
    }
    Ok(match sc.sample_format() {
        SampleFormat::F32 => go!(f32),
        SampleFormat::F64 => go!(f64),
        SampleFormat::I16 => go!(i16),
        SampleFormat::I32 => go!(i32),
        SampleFormat::U16 => go!(u16),
        SampleFormat::U8 => go!(u8),
        SampleFormat::I8 => go!(i8),
        f => bail!("formato de amostra não suportado: {f:?}"),
    })
}

fn build_input(
    dev: &Device,
    sc: &SupportedStreamConfig,
    mut sink: impl FnMut(&[f32]) + Send + 'static,
) -> Result<Stream> {
    let cfg = sc.config();
    let ch = cfg.channels as usize;
    macro_rules! go {
        ($t:ty) => {{
            let mut mono: Vec<f32> = Vec::with_capacity(4096);
            dev.build_input_stream::<$t, _, _>(
                cfg,
                move |data: &[$t], _| {
                    mono.clear();
                    for fr in data.chunks(ch) {
                        let s: f32 = fr.iter().map(|v| cpal::Sample::to_sample::<f32>(*v)).sum();
                        mono.push(s / ch as f32);
                    }
                    sink(&mono);
                },
                err_fn,
                None,
            )?
        }};
    }
    Ok(match sc.sample_format() {
        SampleFormat::F32 => go!(f32),
        SampleFormat::F64 => go!(f64),
        SampleFormat::I16 => go!(i16),
        SampleFormat::I32 => go!(i32),
        SampleFormat::U16 => go!(u16),
        SampleFormat::U8 => go!(u8),
        SampleFormat::I8 => go!(i8),
        f => bail!("formato de amostra não suportado: {f:?}"),
    })
}
