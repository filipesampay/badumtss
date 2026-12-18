"use strict";

// ───────────────────────── ponte com o Rust ─────────────────────────
const T = window.__TAURI__;
const api = T
  ? {
      invoke: (cmd, args) => T.core.invoke(cmd, args),
      listen: (ev, cb) => T.event.listen(ev, (e) => cb(e.payload)),
      open: (url) => T.opener.openUrl(url),
    }
  : mockApi();

const $ = (s) => document.querySelector(s);
const esc = (s) =>
  String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
const icon = (id, cls = "") => `<svg class="i ${cls}"><use href="#i-${id}"/></svg>`;
const isMac = /Mac/.test(navigator.platform);

const S = {
  snap: null,
  view: "board",
  query: "",
  page: 1,
  results: [],
  hasMore: false,
  searching: false,
  gen: 0,
  durations: {},
  playing: new Map(), // slug -> { start, dur }
  loading: new Set(),
  failed: new Set(),
  capture: null, // HotkeyTarget em captura
  lastMode: "robot",
};

// ───────────────────────── atalhos: texto ─────────────────────────
const KEY_NAMES = {
  Space: "Espaço", Enter: "Enter", Escape: "Esc", Backquote: "`", Minus: "-", Equal: "=",
  BracketLeft: "[", BracketRight: "]", Backslash: "\\", Semicolon: "ç", Quote: "~", Comma: ",", Period: ".", Slash: ";",
  ArrowUp: "↑", ArrowDown: "↓", ArrowLeft: "←", ArrowRight: "→", PageUp: "PgUp", PageDown: "PgDn",
  Insert: "Ins", Delete: "Del", Home: "Home", End: "End", Backspace: "⌫", Tab: "Tab",
};
function prettyKey(accel) {
  if (!accel) return "";
  return accel
    .split("+")
    .map((t) => {
      if (t === "Control" || t === "Ctrl" || t === "CmdOrCtrl") return isMac ? "⌃" : "Ctrl";
      if (t === "Alt" || t === "Option") return isMac ? "⌥" : "Alt";
      if (t === "Shift") return isMac ? "⇧" : "Shift";
      if (t === "Super" || t === "Cmd" || t === "Meta") return isMac ? "⌘" : "Win";
      if (/^Key[A-Z]$/.test(t)) return t.slice(3);
      if (/^Digit\d$/.test(t)) return t.slice(5);
      if (/^Numpad/.test(t)) return "Num " + t.slice(6);
      return KEY_NAMES[t] || t;
    })
    .join(isMac ? "" : "+");
}
function kbd(accel) {
  return accel ? `<kbd>${esc(prettyKey(accel))}</kbd>` : "";
}

const MODIFIER_CODES = /^(Control|Shift|Alt|Meta|OS)(Left|Right)?$/;
function accelFromEvent(e) {
  if (MODIFIER_CODES.test(e.code) || !e.code) return null;
  const mods = [];
  if (e.ctrlKey) mods.push("Control");
  if (e.altKey) mods.push("Alt");
  if (e.shiftKey) mods.push("Shift");
  if (e.metaKey) mods.push("Super");
  return [...mods, e.code].join("+");
}

// ───────────────────────── toast ─────────────────────────
let toastTimer;
function toast(msg, err = false) {
  const t = $("#toast");
  t.textContent = msg;
  t.classList.toggle("err", err);
  t.classList.add("show");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => t.classList.remove("show"), err ? 5000 : 2600);
}
const fail = (e) => toast(typeof e === "string" ? e : e?.message || "Algo deu errado", true);

// ───────────────────────── estado vindo do Rust ─────────────────────────
async function refresh() {
  S.snap = await api.invoke("get_state");
  if (S.snap.voice_mode !== "off") S.lastMode = S.snap.voice_mode;
  renderAll();
}

function cfg() {
  return S.snap.config;
}
function favBySlug(slug) {
  return cfg().favorites.find((f) => f.slug === slug);
}
function deviceName(list, id) {
  return (list.find((d) => d.id === id) || {}).name || id;
}

// ───────────────────────── render ─────────────────────────
function renderAll() {
  renderRoute();
  renderFavs();
  renderGrid();
  renderVoice();
  renderMix();
  renderKeys();
  renderSettings();
  $("#stop-kbd").textContent = prettyKey(cfg().stop_all_hotkey);
  $("#stop-kbd").hidden = !cfg().stop_all_hotkey;
}

function routeState() {
  const s = S.snap;
  const outErr = s.status.find((m) => m.startsWith("Saída virtual"));
  if (!s.config.output) return { cls: "warn", text: "Sem microfone virtual · Configurar" };
  if (outErr) return { cls: "bad", text: "Saída com erro · Ver detalhes" };
  return { cls: "", text: `<span class="route-lbl">Saída:</span> <b>${esc(deviceName(s.outputs, s.config.output))}</b>` };
}
function renderRoute() {
  const r = routeState();
  $("#route-dot").className = "dot " + r.cls;
  $("#route-text").innerHTML = r.text;
  $("#setup-banner").hidden = !!S.snap.config.output;
}

function renderFavs() {
  const favs = cfg().favorites;
  const el = $("#favs");
  if (!favs.length) {
    el.innerHTML = `<div class="favs-empty">Clique na ${icon("star")} de um som para guardar aqui e dar um atalho a ele.</div>`;
  } else {
    el.innerHTML = favs
      .map((f) => {
        const p = S.playing.get(f.slug);
        const cap = S.capture?.kind === "favorite" && S.capture.slug === f.slug;
        const key = cap
          ? `<span class="kbd capturing">Pressione…</span>`
          : f.hotkey
            ? `<kbd data-bind="${esc(f.slug)}" title="Trocar atalho">${esc(prettyKey(f.hotkey))}</kbd>`
            : `<button class="kbd-add" data-bind="${esc(f.slug)}" aria-label="Definir atalho para ${esc(f.title)}" title="Definir atalho">${icon("plus")}</button>`;
        return `<div class="fav ${p ? "playing" : ""}" data-fav="${esc(f.slug)}" role="button" tabindex="0" title="${esc(f.title)}">
          <span class="t">${p ? icon("voice") : ""}<span>${esc(f.title)}</span></span>${key}
          <button class="rm" data-unfav="${esc(f.slug)}" aria-label="Remover ${esc(f.title)}">${icon("x")}</button>
          ${p ? `<div class="prog"><div class="bar"><i data-bar="${esc(f.slug)}"></i></div><span data-time="${esc(f.slug)}"></span></div>` : ""}
        </div>`;
      })
      .join("");
  }
  const n = favs.filter((f) => f.hotkey).length + Object.keys(cfg().voice_hotkeys).length + (cfg().stop_all_hotkey ? 1 : 0);
  $("#keys-count").textContent = n || "";
}

function tileHtml(s) {
  const p = S.playing.get(s.slug);
  const isFav = !!favBySlug(s.slug);
  const loading = S.loading.has(s.slug);
  const failed = S.failed.has(s.slug);
  const d = S.durations[s.slug];
  let pb, meta;
  if (loading) {
    pb = `<span class="pb"><span class="spin"></span></span>`;
    meta = "carregando…";
  } else if (failed) {
    pb = `<span class="pb">${icon("play", "fill")}</span>`;
    meta = "falhou · tentar de novo";
  } else if (p) {
    pb = `<span class="pb">${icon("pause")}</span>`;
    meta = `<span data-time="${esc(s.slug)}"></span>`;
  } else {
    pb = `<span class="pb">${icon("play", "fill")}</span>`;
    meta = d ? fmt(d) : "";
  }
  const cls = ["tile", p && "playing", loading && "loading", failed && "failed"].filter(Boolean).join(" ");
  const c = tintColor(s.color);
  const tint = c ? ` style="--c:${c}"` : "";
  return `<div class="${cls}"${tint} data-slug="${esc(s.slug)}" role="button" tabindex="0" title="${esc(s.title)}" aria-label="Tocar ${esc(s.title)}">
    <h3>${esc(s.title)}</h3>
    <button class="star" data-star="${esc(s.slug)}" aria-pressed="${isFav}" aria-label="${isFav ? "Remover de" : "Adicionar a"} Meus sons">${icon("star")}</button>
    <div class="row">${pb}<span>${meta}</span></div>
    ${p ? `<span class="line" data-line="${esc(s.slug)}"></span>` : ""}
  </div>`;
}

// Cor do botão no MyInstants. Tons de roxo (o violeta é reservado para "tocando") viram quase cinza.
function tintColor(rgb) {
  if (!Array.isArray(rgb)) return null;
  const [r, g, b] = rgb.map((n) => (n | 0) / 255);
  const max = Math.max(r, g, b), min = Math.min(r, g, b), d = max - min;
  let h = 0;
  if (d) h = max === r ? ((g - b) / d) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  h = (h * 60 + 360) % 360;
  let l = (max + min) / 2;
  let sat = d ? d / (1 - Math.abs(2 * l - 1)) : 0;
  if (h >= 240 && h <= 310) sat *= 0.15;
  return `hsl(${Math.round(h)} ${Math.round(sat * 100)}% ${Math.round(l * 100)}%)`;
}

function renderGrid() {
  const grid = $("#grid");
  if (S.searching && !S.results.length) {
    grid.innerHTML = Array.from({ length: 12 }, () => `<div class="tile skeleton"><h3>.</h3><div class="row"><span class="pb"></span><span>0:00</span></div></div>`).join("");
  } else if (!S.results.length) {
    grid.innerHTML = `<div class="empty" style="grid-column:1/-1"><b>Nada encontrado para “${esc(S.query)}”</b>Tente outra palavra, ou menos palavras.</div>`;
  } else {
    grid.innerHTML = S.results.map(tileHtml).join("");
  }
  $("#more").hidden = !S.hasMore || !S.results.length;
  $("#more-btn").disabled = S.searching;
  $("#more-btn").textContent = S.searching ? "Carregando…" : "Carregar mais";
  const hint = S.query.trim()
    ? `<b>${S.results.length}${S.hasMore ? "+" : ""}</b> resultados · MyInstants`
    : `Em alta no Brasil · MyInstants`;
  $("#hint").innerHTML = S.searching && !S.results.length ? "Buscando…" : hint;
  $("#q-clear").hidden = !S.query;
}

const MODES = [
  { id: "off", name: "Normal", icon: "sine" },
  { id: "robot", name: "Robô", icon: "bot" },
  { id: "female", name: "Feminina", icon: "voice" },
];
function renderVoice() {
  const mode = S.snap.voice_mode;
  $("#voice-on").setAttribute("aria-checked", String(mode !== "off"));
  $("#modes").innerHTML = MODES.map((m) => {
    const on = m.id === mode;
    const cap = S.capture?.kind === "voice" && S.capture.mode === m.id;
    const hk = cfg().voice_hotkeys[m.id];
    const chip = cap ? `<span class="kbd capturing">…</span>` : hk ? kbd(hk) : `<span></span>`;
    return `<button class="mode" data-mode="${m.id}" aria-pressed="${on}">
      ${icon(m.icon)}<span class="n">${m.name}</span>
      <span class="r">${chip}${on ? `<span class="check">${icon("check")}</span>` : ""}</span>
    </button>`;
  }).join("");

  const p = cfg().params;
  let html = "";
  if (mode === "robot") {
    html = `<span class="label">Parâmetros · Robô</span>${slider("robot_hz", "Tom do sintetizador", p.robot_hz, 50, 300, 1, (v) => `${Math.round(v)} Hz`, "50 Hz", "300 Hz")}`;
  } else if (mode === "female") {
    html = `<span class="label">Parâmetros · Feminina</span>
      ${slider("female_semitones", "Tom", p.female_semitones, 0, 12, 0.5, (v) => `+${(+v).toLocaleString("pt-BR")} st`, "0", "+12")}
      ${slider("female_formant", "Formante", p.female_formant, 1, 1.4, 0.01, (v) => (+v).toFixed(2).replace(".", ","), "1,00", "1,40")}`;
  } else {
    html = `<span class="label">Parâmetros</span><p class="note">Sua voz passa sem efeito. Escolha Robô ou Feminina acima, ou use os atalhos.</p>`;
  }
  $("#params").innerHTML = html;
  $("#params").querySelectorAll("input[type=range]").forEach(paintRange);
}
function slider(key, label, value, min, max, step, fmtv, lo, hi) {
  return `<div class="slider"><div class="k"><span>${label}</span><b data-out="${key}">${fmtv(value)}</b></div>
    <input type="range" data-param="${key}" min="${min}" max="${max}" step="${step}" value="${value}" aria-label="${label}">
    <div class="scale"><span>${lo}</span><span>${hi}</span></div></div>`;
}
const PARAM_FMT = {
  robot_hz: (v) => `${Math.round(v)} Hz`,
  female_semitones: (v) => `+${(+v).toLocaleString("pt-BR")} st`,
  female_formant: (v) => (+v).toFixed(2).replace(".", ","),
};

function paintRange(r) {
  const p = ((r.value - r.min) / (r.max - r.min)) * 100;
  r.style.setProperty("--p", p + "%");
}

function renderMix() {
  const c = cfg();
  for (const [id, v] of [["v-mic", c.mic_gain], ["v-sfx", c.sfx_gain], ["v-mon", c.monitor_gain]]) {
    const r = $("#" + id);
    r.value = Math.round(v * 100);
    paintRange(r);
    $("#" + id + "-o").textContent = `${r.value}%`;
  }
  $("#t-msfx").setAttribute("aria-checked", String(c.monitor_sfx));
  $("#t-mvoice").setAttribute("aria-checked", String(c.monitor_voice));
}

function keyCell(target, accel) {
  const t = JSON.stringify(target).replace(/"/g, "&quot;");
  const cap = S.capture && JSON.stringify(S.capture) === JSON.stringify(target);
  let chip;
  if (cap) chip = `<span class="kbd capturing">Pressione as teclas…</span>`;
  else if (accel)
    chip = `<button class="kbd kbd-btn" data-capture="${t}" title="Trocar atalho">${esc(prettyKey(accel))}</button>
      <button class="icon-btn" data-clear="${t}" aria-label="Remover atalho" title="Remover atalho">${icon("x")}</button>`;
  else chip = `<button class="btn" data-capture="${t}">Definir</button>`;
  return `<td>${chip}</td><td class="actions">${cap ? `<button class="btn" data-cancel>Cancelar</button>` : ""}</td>`;
}
function renderKeys() {
  const c = cfg();
  let rows = `<thead><tr><th>Ação</th><th>Atalho</th><th></th></tr></thead><tbody>`;
  rows += `<tr><td>Parar todos os sons</td>${keyCell({ kind: "stop_all" }, c.stop_all_hotkey)}</tr>`;
  rows += `<tr class="group-row"><td colspan="3">Voz (aperte de novo para voltar ao normal)</td></tr>`;
  for (const m of MODES) rows += `<tr><td>Voz ${m.name.toLowerCase()}</td>${keyCell({ kind: "voice", mode: m.id }, c.voice_hotkeys[m.id])}</tr>`;
  rows += `<tr class="group-row"><td colspan="3">Meus sons (aperte de novo para parar)</td></tr>`;
  if (!c.favorites.length) rows += `<tr><td colspan="3" style="color:var(--faint)">Nenhum som em Meus sons ainda.</td></tr>`;
  for (const f of c.favorites) rows += `<tr><td>${esc(f.title)}</td>${keyCell({ kind: "favorite", slug: f.slug }, f.hotkey)}</tr>`;
  $("#keys-table").innerHTML = rows + "</tbody>";
}

const SETUP = {
  windows: {
    title: "Microfone virtual: VB-CABLE",
    steps: [
      "Instale o <b>VB-CABLE</b> (gratuito) e reinicie o BadumTss.",
      "Abaixo, em <b>Saída para a chamada</b>, escolha <b>CABLE Input</b>.",
      "No Discord: Configurações › Voz e vídeo › Dispositivo de entrada: <b>CABLE Output</b>. Nos jogos, a mesma coisa no microfone.",
      "Desligue a <b>supressão de ruído</b> do Discord (Krisp), senão ela apaga os efeitos.",
    ],
    link: ["Baixar VB-CABLE", "https://vb-audio.com/Cable/"],
    fine: "VB-CABLE é donationware da VB-Audio Software (vb-cable.com).",
  },
  macos: {
    title: "Microfone virtual: BlackHole",
    steps: [
      "Instale o <b>BlackHole 2ch</b> (gratuito) e reinicie o BadumTss.",
      "Abaixo, em <b>Saída para a chamada</b>, escolha <b>BlackHole 2ch</b>.",
      "No Discord: Configurações › Voz e vídeo › Dispositivo de entrada: <b>BlackHole 2ch</b>.",
      "Desligue a <b>supressão de ruído</b> do Discord (Krisp), senão ela apaga os efeitos.",
    ],
    link: ["Baixar BlackHole", "https://existential.audio/blackhole/"],
    fine: "BlackHole é um driver de código aberto da Existential Audio.",
  },
  linux: {
    title: "Microfone virtual (PulseAudio / PipeWire)",
    steps: [
      "Clique em <b>Criar microfone virtual</b>: o app cria a saída <b>BadumTss_Sink</b> e o microfone <b>BadumTss_Mic</b>.",
      "No Discord: Configurações › Voz e vídeo › Dispositivo de entrada: <b>BadumTss_Mic</b>.",
      "Desligue a <b>supressão de ruído</b> do Discord (Krisp), senão ela apaga os efeitos.",
    ],
    action: "Criar microfone virtual",
    fine: "Precisa do pactl (pacote pulseaudio-utils). O dispositivo some ao reiniciar o computador; é só criar de novo.",
  },
};
function renderSettings() {
  const s = S.snap;
  const g = SETUP[s.os] || SETUP.windows;
  const ok = !!s.config.output;
  $("#setup-card").innerHTML = `
    <div class="head"><h2>${g.title}</h2>${ok ? `<span class="hint"><span class="dot" style="display:inline-block;margin-right:8px"></span>Configurado</span>` : ""}</div>
    <ol class="steps">${g.steps.map((x) => `<li>${x}</li>`).join("")}</ol>
    <div class="actions-row" style="justify-content:flex-start">
      ${g.link ? `<button class="btn" data-open="${g.link[1]}">${icon("ext")}${g.link[0]}</button>` : ""}
      ${g.action ? `<button class="btn primary" id="mk-virtual">${g.action}</button>` : ""}
    </div>
    <p class="fine">${g.fine}</p>`;

  const opt = (list, sel, none) =>
    (none ? `<option value="">${none}</option>` : "") +
    list.map((d) => `<option value="${esc(d.id)}" ${d.id === sel ? "selected" : ""}>${esc(d.name)}</option>`).join("");
  $("#sel-in").innerHTML = opt(s.inputs, s.config.input, "Nenhum");
  $("#sel-out").innerHTML = opt(s.outputs, s.config.output, "Nenhuma (só eu ouço)");
  $("#sel-mon").innerHTML = opt(s.outputs, s.config.monitor, "Nenhum");
  $("#status-list").innerHTML = s.status.map((m) => `<li>${icon("alert")}${esc(m)}</li>`).join("");
}

// ───────────────────────── progresso (rAF) ─────────────────────────
function fmt(sec) {
  sec = Math.max(0, sec);
  return `${Math.floor(sec / 60)}:${String(Math.floor(sec % 60)).padStart(2, "0")}`;
}
function tick() {
  const now = performance.now();
  for (const [slug, p] of S.playing) {
    const el = Math.min((now - p.start) / 1000, p.dur || Infinity);
    const pct = p.dur ? Math.min(100, (el / p.dur) * 100) : 0;
    const sel = CSS.escape(slug);
    document.querySelectorAll(`[data-bar="${sel}"],[data-line="${sel}"]`).forEach((b) => (b.style.width = pct + "%"));
    document.querySelectorAll(`[data-time="${sel}"]`).forEach((t) => (t.textContent = `${fmt(el)} / ${fmt(p.dur)}`));
  }
  requestAnimationFrame(tick);
}

// ───────────────────────── busca ─────────────────────────
let searchTimer;
function onQuery(v) {
  S.query = v;
  clearTimeout(searchTimer);
  searchTimer = setTimeout(() => runSearch(true), 250);
  $("#q-clear").hidden = !v;
}
async function runSearch(reset) {
  const gen = ++S.gen;
  if (reset) {
    S.page = 1;
    S.results = [];
  } else S.page += 1;
  S.searching = true;
  renderGrid();
  try {
    const r = await api.invoke("search", { query: S.query, page: S.page });
    if (gen !== S.gen) return; // chegou resposta velha
    const seen = new Set(S.results.map((x) => x.slug));
    S.results.push(...r.filter((x) => !seen.has(x.slug)));
    S.hasMore = r.length >= 20;
  } catch (e) {
    if (gen === S.gen) fail("Não deu pra falar com o MyInstants. Confira a internet.");
  } finally {
    if (gen === S.gen) {
      S.searching = false;
      renderGrid();
    }
  }
}

// ───────────────────────── tocar ─────────────────────────
function findSound(slug) {
  return S.results.find((x) => x.slug === slug) || favBySlug(slug);
}
function soundArg(s) {
  return { slug: s.slug, title: s.title, mp3: s.mp3, color: s.color ?? null };
}
async function play(slug) {
  const s = findSound(slug);
  if (!s) return;
  S.failed.delete(slug);
  if (!S.durations[slug]) {
    S.loading.add(slug);
    renderGrid();
  }
  try {
    const r = await api.invoke("play", { sound: soundArg(s) });
    S.durations[slug] = r.duration;
    if (r.playing) S.playing.set(slug, { start: performance.now(), dur: r.duration });
    else S.playing.delete(slug);
  } catch (e) {
    S.failed.add(slug);
    fail("Não consegui baixar esse som.");
  } finally {
    S.loading.delete(slug);
    renderGrid();
    renderFavs();
  }
}
const preloaded = new Set();
function preload(slug) {
  if (preloaded.has(slug) || S.durations[slug]) return;
  const s = findSound(slug);
  if (!s) return;
  preloaded.add(slug);
  api.invoke("preload", { sound: soundArg(s) }).then((d) => (S.durations[slug] = d), () => preloaded.delete(slug));
}
async function toggleFav(slug) {
  const s = findSound(slug);
  if (!s) return;
  const favs = await api.invoke("toggle_favorite", { sound: soundArg(s) });
  S.snap.config.favorites = favs;
  const added = favs.some((f) => f.slug === slug);
  if (added) toast(`“${s.title}” está em Meus sons. Defina um atalho na barra lateral.`);
  renderFavs();
  renderGrid();
  renderKeys();
}

// ───────────────────────── captura de atalho ─────────────────────────
async function startCapture(target) {
  if (S.capture) await cancelCapture();
  S.capture = target;
  await api.invoke("pause_hotkeys", { paused: true });
  renderFavs();
  renderKeys();
  renderVoice();
}
async function cancelCapture() {
  S.capture = null;
  await api.invoke("pause_hotkeys", { paused: false });
  renderFavs();
  renderKeys();
  renderVoice();
}
async function saveHotkey(target, accel) {
  try {
    const failed = await api.invoke("set_hotkey", { target, accel });
    S.capture = null;
    await refresh();
    if (failed.length) fail(`Atalho não registrado (já usado pelo sistema?): ${failed.map((f) => prettyKey(f.split(":")[0])).join(", ")}`);
    else if (accel) toast(`Atalho ${prettyKey(accel)} salvo.`);
  } catch (e) {
    S.capture = null;
    fail(e);
    await refresh();
  }
}

document.addEventListener(
  "keydown",
  (e) => {
    if (!S.capture) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") return void cancelCapture();
    const accel = accelFromEvent(e);
    if (!accel) return;
    const hasMod = /\+/.test(accel);
    const fkey = /^F\d+$|^Numpad/.test(e.code);
    if (!hasMod && !fkey) toast("Dica: sem Ctrl/Alt/Shift a tecla fica presa só para o BadumTss.", false);
    saveHotkey(S.capture, accel);
  },
  true
);

// ───────────────────────── eventos de UI ─────────────────────────
function setView(v) {
  S.view = v;
  for (const id of ["board", "keys", "settings"]) $("#view-" + id).hidden = id !== v;
  document.querySelectorAll(".nav-item").forEach((b) => b.toggleAttribute("aria-current", b.dataset.view === v));
  document.querySelectorAll(".nav-item[aria-current]").forEach((b) => b.setAttribute("aria-current", "page"));
  if (v === "settings") refresh();
}

document.addEventListener("click", async (e) => {
  const t = e.target.closest("button, [data-bind], [data-slug], [data-fav]");
  if (!t) return;
  const d = t.dataset;
  try {
    if (d.view) return setView(d.view);
    if (d.star) return void (e.stopPropagation(), toggleFav(d.star));
    if (d.unfav) return void (e.stopPropagation(), toggleFav(d.unfav));
    if (d.bind) return void (e.stopPropagation(), startCapture({ kind: "favorite", slug: d.bind }));
    if (d.capture) return startCapture(JSON.parse(d.capture));
    if (d.clear) return saveHotkey(JSON.parse(d.clear), null);
    if (t.hasAttribute("data-cancel")) return cancelCapture();
    if (d.open) return api.open(d.open);
    if (d.mode) {
      await api.invoke("set_voice", { mode: d.mode });
      S.snap.voice_mode = d.mode;
      if (d.mode !== "off") S.lastMode = d.mode;
      return renderVoice();
    }
    if (d.slug && !t.classList.contains("skeleton")) return play(d.slug);
    if (d.fav) return play(d.fav);
  } catch (err) {
    fail(err);
  }
});

document.addEventListener("keydown", (e) => {
  if (S.capture) return;
  const t = e.target;
  if ((e.key === "Enter" || e.key === " ") && t.matches?.("[data-slug], [data-fav]")) {
    e.preventDefault();
    play(t.dataset.slug || t.dataset.fav);
  }
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
    e.preventDefault();
    setView("board");
    $("#q").focus();
    $("#q").select();
  }
});

document.addEventListener("mouseover", (e) => {
  const t = e.target.closest("[data-slug]");
  if (t && !t.classList.contains("skeleton")) preload(t.dataset.slug);
});

$("#q").addEventListener("input", (e) => onQuery(e.target.value));
$("#q").addEventListener("keydown", (e) => {
  if (e.key === "Escape") {
    e.target.value = "";
    onQuery("");
  }
});
$("#q-clear").addEventListener("click", (e) => {
  e.preventDefault();
  $("#q").value = "";
  onQuery("");
  $("#q").focus();
});
$("#more-btn").addEventListener("click", () => runSearch(false));
$("#stop-all").addEventListener("click", () => {
  api.invoke("stop_all");
  S.playing.clear();
  renderGrid();
  renderFavs();
});
$("#route").addEventListener("click", () => setView("settings"));
$("#voice-on").addEventListener("click", async () => {
  const next = S.snap.voice_mode === "off" ? S.lastMode : "off";
  await api.invoke("set_voice", { mode: next });
  S.snap.voice_mode = next;
  renderVoice();
});

// parâmetros de voz
let paramTimer;
$("#params").addEventListener("input", (e) => {
  const r = e.target;
  if (!r.dataset.param) return;
  paintRange(r);
  cfg().params[r.dataset.param] = +r.value;
  $(`[data-out="${r.dataset.param}"]`).textContent = PARAM_FMT[r.dataset.param](r.value);
  clearTimeout(paramTimer);
  paramTimer = setTimeout(() => api.invoke("set_voice_params", { params: cfg().params }), 60);
});

// volumes / retorno
let mixTimer;
function pushMix() {
  clearTimeout(mixTimer);
  mixTimer = setTimeout(() => {
    const c = cfg();
    api.invoke("set_mix", {
      mix: {
        mic_gain: c.mic_gain,
        sfx_gain: c.sfx_gain,
        monitor_gain: c.monitor_gain,
        monitor_sfx: c.monitor_sfx,
        monitor_voice: c.monitor_voice,
      },
    });
  }, 60);
}
for (const [id, key] of [["v-mic", "mic_gain"], ["v-sfx", "sfx_gain"], ["v-mon", "monitor_gain"]]) {
  $("#" + id).addEventListener("input", (e) => {
    paintRange(e.target);
    cfg()[key] = e.target.value / 100;
    $("#" + id + "-o").textContent = `${e.target.value}%`;
    pushMix();
  });
}
for (const [id, key] of [["t-msfx", "monitor_sfx"], ["t-mvoice", "monitor_voice"]]) {
  $("#" + id).addEventListener("click", (e) => {
    cfg()[key] = !cfg()[key];
    e.currentTarget.setAttribute("aria-checked", String(cfg()[key]));
    pushMix();
  });
}

// dispositivos
$("#apply-dev").addEventListener("click", async () => {
  const v = (id) => $(id).value || null;
  S.snap = await api.invoke("set_devices", { input: v("#sel-in"), output: v("#sel-out"), monitor: v("#sel-mon") });
  renderAll();
  toast(S.snap.status.length ? "Aplicado, com avisos." : "Áudio reiniciado.", !!S.snap.status.length);
});
$("#refresh-dev").addEventListener("click", () => refresh().then(() => toast("Lista atualizada.")));
document.addEventListener("click", async (e) => {
  if (e.target.closest("#mk-virtual")) {
    try {
      S.snap = await api.invoke("create_virtual_mic");
      renderAll();
      toast("Microfone virtual criado: escolha BadumTss_Mic no Discord.");
    } catch (err) {
      fail(err);
    }
  }
});

// ───────────────────────── eventos do Rust ─────────────────────────
const SEGS = 16;
$("#seg").innerHTML = "<i></i>".repeat(SEGS);
const segEls = [...$("#seg").children];
function onMeter(m) {
  const db = m.mic > 0 ? 20 * Math.log10(m.mic) : -Infinity;
  const lit = Math.max(0, Math.min(SEGS, Math.round(((db + 48) / 48) * SEGS)));
  segEls.forEach((el, i) => (el.className = i < lit ? (i >= SEGS - 2 ? "h" : i >= SEGS - 5 ? "w" : "l") : ""));
  $("#db").textContent = isFinite(db) ? `${Math.round(db)} dB` : "—";

  // sons tocando (inclusive os disparados por atalho com a janela escondida)
  const now = new Set(m.playing.map(([k]) => k));
  let changed = false;
  for (const [k, dur] of m.playing) {
    if (!S.playing.has(k)) {
      S.playing.set(k, { start: performance.now(), dur });
      S.durations[k] = dur;
      changed = true;
    }
  }
  for (const k of [...S.playing.keys()]) {
    if (!now.has(k)) {
      S.playing.delete(k);
      changed = true;
    }
  }
  if (changed) {
    renderFavs();
    renderGrid();
  }
  if (m.voice_mode !== S.snap.voice_mode) {
    S.snap.voice_mode = m.voice_mode;
    if (m.voice_mode !== "off") S.lastMode = m.voice_mode;
    renderVoice();
  }
}
function onFired(f) {
  $("#last-text").innerHTML = `último disparo: <b>${esc(f.label)}</b> via ${kbd(f.accel)} · agora`;
  const fav = cfg().favorites.find((x) => x.hotkey === f.accel);
  if (fav) {
    const el = document.querySelector(`[data-fav="${CSS.escape(fav.slug)}"]`);
    el?.classList.remove("flash");
    void el?.offsetWidth;
    el?.classList.add("flash");
  }
  lastFiredAt = Date.now();
}
let lastFiredAt = 0;
setInterval(() => {
  if (!lastFiredAt) return;
  const s = Math.round((Date.now() - lastFiredAt) / 1000);
  const span = $("#last-text");
  const txt = s < 5 ? "agora" : s < 60 ? `há ${s} s` : `há ${Math.round(s / 60)} min`;
  span.innerHTML = span.innerHTML.replace(/ · .*$/, ` · ${txt}`);
}, 5000);

// ───────────────────────── início ─────────────────────────
(async function init() {
  try {
    $("#k-search").textContent = isMac ? "⌘K" : "Ctrl+K";
    await refresh();
    await api.listen("meter", onMeter);
    await api.listen("fired", onFired);
    await api.listen("voice-mode", (m) => onMeter({ mic: 0, playing: [...S.playing].map(([k, p]) => [k, p.dur]), voice_mode: m }));
    requestAnimationFrame(tick);
    runSearch(true);
    if (["keys", "settings"].includes(location.hash.slice(1))) setView(location.hash.slice(1));
  } catch (e) {
    fail(e);
  }
})();

// ───────────────────────── modo navegador (prévia sem o Rust) ─────────────────────────
function mockApi() {
  const titles = ["FAAAH", "Ovo do Leão (Estourado+Eco)", "Jogo do botão", "POU ESTOURADO", "HUSS HUSS HUSS Phonk", "Ogro Não Ciclope Meme", "E o pix? Nada ainda?", "O Mente Lisa", "1000 bits troll", "ILARI ILARI ILARIÊ TROLL", "Maldito Traidor", "voce nao tem aura", "A risada do kiko", "Dexter meme", "HELLO MOTO ESTOURADO", "Mentalista", "Escreve e apaga", "peppa pig BOOSTED", "BRUH", "Song aura"];
  const palette = [[255, 255, 51], [255, 0, 0], [0, 128, 255], [0, 200, 83], [255, 102, 0], [153, 51, 255], null];
  const mk = (t, i = 0) => ({ slug: t.toLowerCase().replace(/[^a-z0-9]+/g, "-"), title: t, mp3: "/media/sounds/x.mp3", color: palette[i % palette.length] });
  const fav = (t, hotkey) => ({ ...mk(t), hotkey });
  const snap = {
    config: {
      input: "mic", output: "cable", monitor: "spk", mic_gain: 1, sfx_gain: 0.6, monitor_gain: 0.6, monitor_sfx: true, monitor_voice: false,
      params: { female_semitones: 5, female_formant: 1.17, robot_hz: 110 },
      favorites: [fav("BRUH", "Alt+Digit1"), fav("FAAAH", "Alt+Digit2"), fav("E o pix? Nada ainda?", "Alt+Digit3"), fav("Ovo do Leão", "Alt+Digit4"), fav("HELLO MOTO ESTOURADO", "Alt+Digit5"), fav("Mentalista", null)],
      voice_hotkeys: { off: "Alt+F1", robot: "Alt+F2", female: "Alt+F3" }, stop_all_hotkey: "Control+Shift+Space", setup_done: true,
    },
    inputs: [{ id: "mic", name: "Microfone (Realtek Audio)" }],
    outputs: [{ id: "cable", name: "CABLE Input (VB-Audio Virtual Cable)" }, { id: "spk", name: "Alto-falantes (Realtek Audio)" }],
    voice_mode: "robot", status: [], os: "windows",
  };
  const listeners = {};
  setInterval(() => listeners.meter?.({ mic: 0.05 + Math.random() * 0.15, playing: [["faaah", 2.1]], voice_mode: snap.voice_mode }), 50);
  setTimeout(() => listeners.fired?.({ label: "FAAAH", accel: "Alt+Digit2" }), 300);
  return {
    invoke: async (cmd, a = {}) => {
      switch (cmd) {
        case "get_state": return JSON.parse(JSON.stringify(snap));
        case "search": return a.page > 1 ? [] : titles.filter((t) => !a.query || t.toLowerCase().includes(a.query.toLowerCase().slice(0, 2))).map((t, i) => mk(t, i));
        case "play": return { playing: true, duration: 2.5 };
        case "preload": return 2.5;
        case "toggle_favorite": return snap.config.favorites;
        case "set_voice": snap.voice_mode = a.mode; return null;
        case "set_hotkey": case "pause_hotkeys": return [];
        case "set_devices": return snap;
        default: return null;
      }
    },
    listen: async (ev, cb) => (listeners[ev] = cb),
    open: (u) => window.open(u),
  };
}
