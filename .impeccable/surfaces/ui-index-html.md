---
version: 1
slug: "ui-index-html"
primary_target: "ui/index.html"
related_targets: []
---

# Surface: main window (ui/index.html)

Scope: the whole desktop window of SFX Board. Mode: Operate.
Audience/job: people in voice calls who fire meme sounds and voice effects; mixed use (global hotkeys while hidden, window open to hunt sounds). Must handle first-run setup of the virtual cable.
Constraints: dark only, minimalist line icons, Tauri webview (no remote fonts/CSP self only), window from 960x640 up.
Quality bar: Discord, Voicemod, Spotify desktop.

## Direction contract

THESIS: The category standard, played straight: left nav with "Meus sons", central live-search grid, persistent right voice panel. Refuses themed costumes and the neon-gamer glow the category drifts to; polish comes from alignment, states and keyboard flow.

OWN-WORLD: Zinc-dark grounds (#16161a ground, #1c1c21 rails, #232329 tiles, #2e2e36 rules), single violet accent #8b5cf6 for selection/playing/primary, green ok, red only for stop/errors. Inter, 14px base, tabular numbers, 8-10px radii, 1.5px line icons, kbd chips for every hotkey.

STORY: The visitor sees at once whether audio is routed to the virtual mic, finds a sound by typing, hears it land in the call, stars it, binds a key, and switches voice without leaving the screen.

FIRST VIEWPORT: 240px sidebar (brand, nav Soundboard/Atalhos/Configurações, Meus sons with hotkeys and playing progress). Main: 56px top bar (routing status, segmented mic meter, Parar tudo with hotkey, settings), heading, search with Ctrl+K and live count, auto-fill grid of sound tiles. Right 320px Voz panel: three mode cards with hotkeys, parameters of the active mode, volumes, retorno toggles, último disparo.

FORM: canon (standing exit chosen by the user); position n/a; seed:8a1bb63cdf817025.

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance

Signature interaction: a hotkey fired while the window is hidden lights the matching favorite with live progress and updates "último disparo"; motion is a single ease-out progress sweep, nothing else animates.
