mod audio;
mod config;
pub mod dsp;
mod myinstants;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use audio::{AudioConfig, DeviceInfo, Engine};
use config::{Config, Favorite};
use dsp::{VoiceMode, VoiceParams};
use myinstants::Instant as Sfx;

struct AppState {
    engine: Arc<Engine>,
    cfg: Mutex<Config>,
}

type Res<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    format!("{e:#}")
}

// ───────────────────────── DTOs ─────────────────────────

#[derive(Serialize)]
struct Snapshot {
    config: Config,
    inputs: Vec<DeviceInfo>,
    outputs: Vec<DeviceInfo>,
    default_input: Option<DeviceInfo>,
    default_output: Option<DeviceInfo>,
    virtual_output: Option<DeviceInfo>,
    voice_mode: VoiceMode,
    status: Vec<String>,
    os: &'static str,
}

#[derive(Deserialize)]
struct Mix {
    mic_gain: f32,
    sfx_gain: f32,
    monitor_gain: f32,
    monitor_sfx: bool,
    monitor_voice: bool,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum HotkeyTarget {
    Favorite { slug: String },
    Voice { mode: VoiceMode },
    StopAll,
}

#[derive(Serialize, Clone)]
struct Fired {
    label: String,
    accel: String,
}

#[derive(Serialize, Clone)]
struct Meter {
    mic: f32,
    /// (slug, duração em segundos) de cada som tocando
    playing: Vec<(String, f32)>,
    voice_mode: VoiceMode,
}

// ───────────────────────── helpers ─────────────────────────

fn snapshot(st: &AppState) -> Snapshot {
    let outputs = audio::list_outputs();
    Snapshot {
        config: st.cfg.lock().unwrap().clone(),
        inputs: audio::list_inputs(),
        virtual_output: audio::guess_virtual_output(&outputs),
        outputs,
        default_input: audio::default_input(),
        default_output: audio::default_output(),
        voice_mode: st.engine.shared.mode(),
        status: st.engine.status(),
        os: std::env::consts::OS,
    }
}

fn apply_mix(engine: &Engine, c: &Config) {
    let s = &engine.shared;
    s.mic_gain.set(c.mic_gain);
    s.sfx_gain.set(c.sfx_gain);
    s.monitor_gain.set(c.monitor_gain);
    s.monitor_sfx.store(c.monitor_sfx, std::sync::atomic::Ordering::Relaxed);
    s.monitor_voice.store(c.monitor_voice, std::sync::atomic::Ordering::Relaxed);
    *s.params.lock().unwrap() = c.params;
}

fn start_audio(engine: &Engine, c: &Config) {
    engine.start(&AudioConfig { input: c.input.clone(), output: c.output.clone(), monitor: c.monitor.clone() });
}

/// Garante que o som está no cache local e decodificado.
fn ensure_loaded(engine: &Engine, inst: &Sfx) -> anyhow::Result<()> {
    if engine.has_sound(&inst.slug) {
        return Ok(());
    }
    let path = myinstants::download(inst, &config::cache_dir())?;
    engine.load_sound(&inst.slug, &path)
}

fn set_voice_mode(app: &AppHandle, mode: VoiceMode) {
    let st = app.state::<AppState>();
    st.engine.shared.set_mode(mode);
    let _ = app.emit("voice-mode", mode);
}

fn fire(app: &AppHandle, target: &HotkeyTarget, accel: &str) {
    let st = app.state::<AppState>();
    let label = match target {
        HotkeyTarget::Favorite { slug } => {
            let fav = st.cfg.lock().unwrap().favorites.iter().find(|f| &f.instant.slug == slug).cloned();
            let Some(fav) = fav else { return };
            let title = fav.instant.title.clone();
            let engine = st.engine.clone();
            if engine.has_sound(slug) {
                engine.toggle(slug);
            } else {
                std::thread::spawn(move || {
                    if ensure_loaded(&engine, &fav.instant).is_ok() {
                        engine.play(&fav.instant.slug);
                    }
                });
            }
            title
        }
        HotkeyTarget::Voice { mode } => {
            let cur = st.engine.shared.mode();
            let next = if cur == *mode && *mode != VoiceMode::Off { VoiceMode::Off } else { *mode };
            set_voice_mode(app, next);
            match next {
                VoiceMode::Off => "Voz normal".into(),
                VoiceMode::Robot => "Voz de robô".into(),
                VoiceMode::Female => "Voz feminina".into(),
            }
        }
        HotkeyTarget::StopAll => {
            st.engine.stop_all();
            "Parar tudo".into()
        }
    };
    let _ = app.emit("fired", Fired { label, accel: accel.to_string() });
}

/// Registra todos os atalhos globais. Devolve os que falharam (atalho inválido ou já usado pelo sistema).
fn register_hotkeys(app: &AppHandle) -> Vec<String> {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    let cfg = app.state::<AppState>().cfg.lock().unwrap().clone();

    let mut binds: Vec<(String, HotkeyTarget)> = Vec::new();
    for f in &cfg.favorites {
        if let Some(k) = &f.hotkey {
            binds.push((k.clone(), HotkeyTarget::Favorite { slug: f.instant.slug.clone() }));
        }
    }
    for (mode, k) in &cfg.voice_hotkeys {
        let mode = match mode.as_str() {
            "robot" => VoiceMode::Robot,
            "female" => VoiceMode::Female,
            _ => VoiceMode::Off,
        };
        binds.push((k.clone(), HotkeyTarget::Voice { mode }));
    }
    if let Some(k) = &cfg.stop_all_hotkey {
        binds.push((k.clone(), HotkeyTarget::StopAll));
    }

    let mut failed = Vec::new();
    for (accel, target) in binds {
        let a = accel.clone();
        let res = gs.on_shortcut(accel.as_str(), move |app, _sc, ev| {
            if ev.state == ShortcutState::Pressed {
                fire(app, &target, &a);
            }
        });
        if let Err(e) = res {
            failed.push(format!("{accel}: {e}"));
        }
    }
    failed
}

// ───────────────────────── comandos ─────────────────────────

#[tauri::command]
fn get_state(st: State<AppState>) -> Snapshot {
    snapshot(&st)
}

#[tauri::command]
fn set_devices(
    st: State<AppState>,
    input: Option<String>,
    output: Option<String>,
    monitor: Option<String>,
) -> Snapshot {
    {
        let mut c = st.cfg.lock().unwrap();
        c.input = input;
        c.output = output;
        c.monitor = monitor;
        c.setup_done = true;
        c.save();
        start_audio(&st.engine, &c);
    }
    snapshot(&st)
}

#[tauri::command]
fn set_mix(st: State<AppState>, mix: Mix) {
    let mut c = st.cfg.lock().unwrap();
    c.mic_gain = mix.mic_gain.clamp(0.0, 2.0);
    c.sfx_gain = mix.sfx_gain.clamp(0.0, 2.0);
    c.monitor_gain = mix.monitor_gain.clamp(0.0, 2.0);
    c.monitor_sfx = mix.monitor_sfx;
    c.monitor_voice = mix.monitor_voice;
    apply_mix(&st.engine, &c);
    c.save();
}

#[tauri::command]
fn set_voice(app: AppHandle, mode: VoiceMode) {
    set_voice_mode(&app, mode);
}

#[tauri::command]
fn set_voice_params(st: State<AppState>, params: VoiceParams) {
    let mut c = st.cfg.lock().unwrap();
    c.params = params;
    *st.engine.shared.params.lock().unwrap() = params;
    c.save();
}

#[tauri::command]
async fn search(query: String, page: Option<u32>) -> Res<Vec<Sfx>> {
    tauri::async_runtime::spawn_blocking(move || myinstants::search(&query, page.unwrap_or(1)))
        .await
        .map_err(err)?
        .map_err(err)
}

/// Baixa e decodifica; devolve a duração em segundos.
#[tauri::command]
async fn preload(st: State<'_, AppState>, sound: Sfx) -> Res<f32> {
    let engine = st.engine.clone();
    tauri::async_runtime::spawn_blocking(move || -> anyhow::Result<f32> {
        ensure_loaded(&engine, &sound)?;
        Ok(engine.duration(&sound.slug).unwrap_or(0.0))
    })
    .await
    .map_err(err)?
    .map_err(err)
}

#[derive(Serialize)]
struct PlayResult {
    playing: bool,
    duration: f32,
}

/// Clique num botão: toca, ou para se já estiver tocando.
#[tauri::command]
async fn play(st: State<'_, AppState>, sound: Sfx) -> Res<PlayResult> {
    let engine = st.engine.clone();
    tauri::async_runtime::spawn_blocking(move || -> anyhow::Result<PlayResult> {
        ensure_loaded(&engine, &sound)?;
        engine.toggle(&sound.slug);
        Ok(PlayResult { playing: engine.is_playing(&sound.slug), duration: engine.duration(&sound.slug).unwrap_or(0.0) })
    })
    .await
    .map_err(err)?
    .map_err(err)
}

#[tauri::command]
fn stop_all(st: State<AppState>) {
    st.engine.stop_all();
}

#[tauri::command]
fn toggle_favorite(app: AppHandle, st: State<AppState>, sound: Sfx) -> Vec<Favorite> {
    let favs = {
        let mut c = st.cfg.lock().unwrap();
        if let Some(i) = c.favorites.iter().position(|f| f.instant.slug == sound.slug) {
            c.favorites.remove(i);
        } else {
            c.favorites.push(Favorite { instant: sound.clone(), hotkey: None });
            let engine = st.engine.clone();
            std::thread::spawn(move || {
                let _ = ensure_loaded(&engine, &sound);
            });
        }
        c.save();
        c.favorites.clone()
    };
    register_hotkeys(&app);
    favs
}

#[tauri::command]
fn reorder_favorites(st: State<AppState>, slugs: Vec<String>) -> Vec<Favorite> {
    let mut c = st.cfg.lock().unwrap();
    c.favorites.sort_by_key(|f| slugs.iter().position(|s| *s == f.instant.slug).unwrap_or(usize::MAX));
    c.save();
    c.favorites.clone()
}

/// Define (ou remove, com `accel = None`) um atalho. Devolve os atalhos que falharam ao registrar.
#[tauri::command]
fn set_hotkey(app: AppHandle, st: State<AppState>, target: HotkeyTarget, accel: Option<String>) -> Res<Vec<String>> {
    {
        let mut c = st.cfg.lock().unwrap();
        if let Some(a) = &accel {
            // um atalho só pode ter um dono: tira de quem já usava
            for f in c.favorites.iter_mut() {
                if f.hotkey.as_deref() == Some(a) {
                    f.hotkey = None;
                }
            }
            c.voice_hotkeys.retain(|_, v| v != a);
            if c.stop_all_hotkey.as_deref() == Some(a) {
                c.stop_all_hotkey = None;
            }
        }
        match &target {
            HotkeyTarget::Favorite { slug } => {
                let f = c.favorites.iter_mut().find(|f| &f.instant.slug == slug).ok_or("som não está em Meus sons")?;
                f.hotkey = accel;
            }
            HotkeyTarget::Voice { mode } => {
                let key = match mode {
                    VoiceMode::Off => "off",
                    VoiceMode::Robot => "robot",
                    VoiceMode::Female => "female",
                };
                match accel {
                    Some(a) => {
                        c.voice_hotkeys.insert(key.into(), a);
                    }
                    None => {
                        c.voice_hotkeys.remove(key);
                    }
                }
            }
            HotkeyTarget::StopAll => c.stop_all_hotkey = accel,
        }
        c.save();
    }
    Ok(register_hotkeys(&app))
}

/// Pausa os atalhos globais enquanto a interface captura uma tecla nova.
#[tauri::command]
fn pause_hotkeys(app: AppHandle, paused: bool) -> Vec<String> {
    if paused {
        let _ = app.global_shortcut().unregister_all();
        Vec::new()
    } else {
        register_hotkeys(&app)
    }
}

#[tauri::command]
fn create_virtual_mic(st: State<AppState>) -> Res<Snapshot> {
    #[cfg(target_os = "linux")]
    {
        audio::create_linux_virtual_mic().map_err(err)?;
        std::thread::sleep(Duration::from_millis(400));
        let outs = audio::list_outputs();
        if let Some(v) = audio::guess_virtual_output(&outs) {
            let mut c = st.cfg.lock().unwrap();
            c.output = Some(v.id);
            c.save();
            start_audio(&st.engine, &c);
        }
        Ok(snapshot(&st))
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = st;
        Err("No Windows e no macOS o cabo virtual é instalado à parte (VB-Cable / BlackHole).".into())
    }
}

// ───────────────────────── app ─────────────────────────

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let engine = Engine::new();
    let mut cfg = Config::load();

    // primeira execução: escolhe mic padrão, cabo virtual (se achar) e alto-falante padrão como monitor
    if !cfg.setup_done {
        cfg.input = cfg.input.or_else(|| audio::default_input().map(|d| d.id));
        let outs = audio::list_outputs();
        cfg.output = cfg.output.or_else(|| audio::guess_virtual_output(&outs).map(|d| d.id));
        cfg.monitor = cfg.monitor.or_else(|| audio::default_output().map(|d| d.id));
    }
    apply_mix(&engine, &cfg);
    start_audio(&engine, &cfg);

    // pré-carrega os favoritos em segundo plano
    {
        let engine = engine.clone();
        let favs = cfg.favorites.clone();
        std::thread::spawn(move || {
            for f in favs {
                let _ = ensure_loaded(&engine, &f.instant);
            }
        });
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .manage(AppState { engine: engine.clone(), cfg: Mutex::new(cfg) })
        .setup(move |app| {
            let failed = register_hotkeys(app.handle());
            if !failed.is_empty() {
                eprintln!("atalhos não registrados: {failed:?}");
            }
            // medidor do mic + sons tocando, ~20 fps
            let handle = app.handle().clone();
            let engine = engine.clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_millis(50));
                let m = Meter {
                    mic: engine.shared.mic_level.get(),
                    playing: engine
                        .playing_keys()
                        .into_iter()
                        .map(|k| {
                            let d = engine.duration(&k).unwrap_or(0.0);
                            (k, d)
                        })
                        .collect(),
                    voice_mode: engine.shared.mode(),
                };
                if handle.emit("meter", m).is_err() {
                    break;
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_state,
            set_devices,
            set_mix,
            set_voice,
            set_voice_params,
            search,
            preload,
            play,
            stop_all,
            toggle_favorite,
            reorder_favorites,
            set_hotkey,
            pause_hotkeys,
            create_virtual_mic,
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o app");
}
