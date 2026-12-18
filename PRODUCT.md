# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

(Desktop app for Windows, macOS and Linux. The interface is HTML/CSS rendered inside a Tauri webview, so it follows its own design language rather than native OS controls.)

## Stack

Tauri: Rust backend (audio engine, voice DSP, MyInstants client, global hotkeys) + HTML/CSS/JS interface. Chosen by the user over egui so the chosen sketch becomes the real UI.

## Users

People in voice calls with friends (Discord, in-game voice chat) who want to throw meme sound effects and change their voice live. Mixed usage: favorite sounds and voice effects fired by global hotkeys while the window is hidden or behind a game, and the window opened to hunt for new sounds on the fly. Public release on GitHub: anyone can download it, so first-run setup must guide the virtual audio cable install.

## Product Purpose

A free, open, deliberately "useless and fun" soundboard + voice changer. It mixes the microphone, a voice effect and sound effects into a virtual microphone that any voice app can select. Success: a sound lands in the call within a keypress, and voice effects are recognizable and funny.

## Positioning

Live, real-time search of the whole MyInstants catalogue (meme sounds, strong Brazilian catalogue) inside the app, no manual downloading; plus voice effects in the same tool, free and open source.

## Operating Context

- Used during calls and games; often fullscreen game in front, so global hotkeys are the primary trigger.
- Requires a virtual audio device: VB-Cable (Windows), BlackHole (macOS), app-created PulseAudio/PipeWire device (Linux). The user selects it as the microphone in Discord or the game.
- Discord noise suppression (Krisp) can eat sound effects; setup should mention it.

## Capabilities and Constraints

- Voice effects: Off, Robot (synth vocoder), Female (pitch up with separate formant shift). Each has adjustable parameters and a toggle hotkey.
- Sound effects: live search of MyInstants (no public API; HTML scraping of search/index pages), click to play, favorites ("Meus sons") with per-sound global hotkey toggling play/stop. Stop-all action with hotkey.
- Devices: microphone, virtual output, monitor (own headphones); volumes for mic, effects, monitor; option to hear own voice; mic level meter.
- Global hotkeys do not work on Linux Wayland (X11 only).
- Product name: BadumTss (ba-dum-tss, the rimshot after a bad joke).

## Brand Commitments

- Dark mode is the default theme.
- Minimalist icons.
- Clean interface.
- Visual direction: the category standard, executed without irony (chosen on 2026-12-18 over themed directions). Quality bar: should sit on the same shelf as Discord, Voicemod and Spotify desktop.

## Evidence on Hand

No logo, name, screenshots or testimonials exist. MyInstants sound titles and button colors are real content pulled live; nothing else should be invented as fact.

## Product Principles

1. A sound reaches the call in one keypress; anything slower is friction.
2. Setup is the hardest part (virtual cable): make it obvious, never assumed.
3. Fun content, serious reliability: the audio never glitches or leaks to the wrong device.
4. Search is live and forgiving; results appear while typing.
