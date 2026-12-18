---
name: SFX Board
description: Dark desktop soundboard and voice changer whose polish comes from alignment, states and keyboard flow.
colors:
  bg: "#16161a"
  rail: "#1c1c21"
  card: "#232329"
  hover: "#29292f"
  line: "#2e2e36"
  line-strong: "#3d3d47"
  control-off: "#4a4a55"
  accent: "#8b5cf6"
  accent-hover: "#7c4ff0"
  accent-soft: "rgba(139, 92, 246, 0.14)"
  accent-line: "rgba(139, 92, 246, 0.42)"
  accent-text: "#c4b5fd"
  text: "#f4f4f5"
  white: "#ffffff"
  muted: "#a1a1aa"
  faint: "#8b8b95"
  ok: "#22c55e"
  warn: "#eab308"
  warn-text: "#fde68a"
  bad: "#ef4444"
  bad-soft: "rgba(239, 68, 68, 0.1)"
  bad-text: "#fca5a5"
typography:
  headline:
    fontFamily: "Inter, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "20px"
    fontWeight: 600
    lineHeight: "28px"
    letterSpacing: "-0.01em"
  title:
    fontFamily: "Inter, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "16px"
    fontWeight: 600
    lineHeight: "24px"
  body:
    fontFamily: "Inter, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "14px"
    fontWeight: 400
    lineHeight: "20px"
    fontFeature: "\"tnum\" 1, \"cv11\" 1"
  body-sm:
    fontFamily: "Inter, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "13px"
    fontWeight: 400
    lineHeight: "18px"
  tile-title:
    fontFamily: "Inter, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "13px"
    fontWeight: 600
    lineHeight: "18px"
  label:
    fontFamily: "Inter, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "11px"
    fontWeight: 600
    lineHeight: "16px"
    letterSpacing: "0.06em"
  kbd:
    fontFamily: "Inter, sans-serif"
    fontSize: "11px"
    fontWeight: 500
    lineHeight: "16px"
    fontFeature: "\"tnum\" 1"
rounded:
  xs: "4px"
  chip: "6px"
  sm: "8px"
  md: "10px"
  pill: "999px"
spacing:
  "4": "4px"
  "8": "8px"
  "12": "12px"
  "16": "16px"
  "20": "20px"
  "24": "24px"
  "48": "48px"
components:
  button:
    backgroundColor: "{colors.card}"
    textColor: "{colors.text}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.sm}"
    padding: "0 12px"
    height: "32px"
  button-hover:
    backgroundColor: "{colors.hover}"
  button-primary:
    backgroundColor: "{colors.accent}"
    textColor: "{colors.white}"
    rounded: "{rounded.sm}"
    padding: "0 12px"
    height: "32px"
  button-primary-hover:
    backgroundColor: "{colors.accent-hover}"
  button-stop:
    backgroundColor: "{colors.bad-soft}"
    textColor: "{colors.bad-text}"
    rounded: "{rounded.sm}"
    padding: "0 12px"
    height: "32px"
  input-search:
    backgroundColor: "{colors.card}"
    textColor: "{colors.text}"
    rounded: "{rounded.sm}"
    padding: "0 12px"
    height: "40px"
  select:
    backgroundColor: "{colors.bg}"
    textColor: "{colors.text}"
    rounded: "{rounded.sm}"
    padding: "0 32px 0 12px"
    height: "36px"
  sound-tile:
    backgroundColor: "{colors.card}"
    textColor: "{colors.text}"
    typography: "{typography.tile-title}"
    rounded: "{rounded.md}"
    padding: "12px"
    height: "116px"
  sound-tile-hover:
    backgroundColor: "{colors.hover}"
  sound-tile-playing:
    backgroundColor: "{colors.accent-soft}"
    textColor: "{colors.accent-text}"
  mode-card:
    backgroundColor: "{colors.card}"
    textColor: "{colors.muted}"
    rounded: "{rounded.md}"
    padding: "10px"
    height: "88px"
  mode-card-active:
    backgroundColor: "{colors.accent-soft}"
    textColor: "{colors.accent}"
  nav-item:
    textColor: "{colors.muted}"
    rounded: "{rounded.sm}"
    padding: "0 10px"
    height: "36px"
  nav-item-active:
    backgroundColor: "{colors.card}"
    textColor: "{colors.text}"
  kbd-chip:
    backgroundColor: "{colors.bg}"
    textColor: "{colors.muted}"
    typography: "{typography.kbd}"
    rounded: "{rounded.chip}"
    padding: "1px 6px"
  switch-off:
    backgroundColor: "{colors.control-off}"
    rounded: "9px"
    width: "32px"
    height: "18px"
  switch-on:
    backgroundColor: "{colors.accent}"
  card:
    backgroundColor: "{colors.card}"
    rounded: "{rounded.md}"
    padding: "20px"
---

# Design System: SFX Board

## Overview

**Creative North Star: "The Straight-Played Console"**

SFX Board is the category standard for a soundboard and voice changer, played without irony: a left rail of navigation and favourites, a central grid you search live, a persistent right panel for the voice. It sits on the same shelf as Discord, Voicemod and Spotify desktop. It does that through neutrality rather than theatre: four close zinc greys stacked by tone, 1px rules, one violet that always means "this is selected / this is playing / this is the action", and a keyboard chip next to every hotkey-bound action.

Density is that of a working desktop app at 14px: 36px nav rows, 32px buttons, 116px sound tiles in an auto-fill grid, 8 to 12px gaps. Polish comes from alignment, complete states (hover, playing, loading, failed, capturing, empty, skeleton) and keyboard flow, not from ornament. The window is dark only and starts at 960×640.

The direction refuses themed costumes (no "DJ booth", no "retro radio") and the neon-gamer glow the category drifts to. Those refusals are user-confirmed: the user chose this direction on 2026-12-18 over the themed alternatives.

**Key Characteristics:**
- Dark only; tonal layering of zinc greys, no resting shadows.
- One violet accent (#8b5cf6) reserved for selection, playback and the primary action.
- Inter at 14px with tabular figures everywhere.
- 1.5px stroke line icons at 16px, drawn from one inline sprite.
- A visible kbd chip for every hotkey; a dashed "+" chip where none is bound yet.
- A single linear progress sweep is the only content motion.

## Colors

A cool zinc ladder with a single violet voice; green, amber and red appear only as status.

### Primary
- **Session Violet** (`accent`): the one accent. Active nav icon, selected voice mode, the playing tile's border, its play disc and progress line, the playing favourite's wash, switch-on tracks, slider fill, text caret, focus ring, primary buttons. **Violet Wash** (`accent-soft`) fills selected and playing surfaces. **Violet Rule** (`accent-line`) outlines kbd chips inside a violet surface. **Lavender Text** (`accent-text`) carries text and numbers that sit on a violet wash (progress time, links). **Pressed Violet** (`accent-hover`) is the primary button's hover.

### Neutral
- **Ground** (`bg`): the window floor and main column; also the fill of kbd chips and selects, so they read as recessed.
- **Rail** (`rail`): the sidebar and voice panel, one step up from the ground; table group rows.
- **Tile Grey** (`card`): sound tiles, mode cards, settings cards, default buttons, the search field, the active nav item.
- **Hover Grey** (`hover`): hover fill for rows, tiles and buttons; the neutral play disc; skeleton bars.
- **Hairline** (`line`): every 1px border and divider; empty meter segments.
- **Strong Hairline** (`line-strong`): hover borders, dashed "set hotkey" chips, scrollbar thumbs.
- **Off Track** (`control-off`): switch and slider tracks in the off/unfilled state.
- **Zinc White** (`text`): primary text. **Pure White** (`white`): only on solid violet (primary button, playing disc, check), the slider thumb and the on-switch knob. **Zinc Mid** (`muted`): secondary text, labels of controls, kbd text. **Zinc Low** (`faint`): tertiary text, group labels, counts, placeholders, idle icons.

### Status
- **Signal Green** (`ok`): routing dot when the virtual mic is connected; lower meter segments.
- **Amber** (`warn`) with **Amber Text** (`warn-text`): the missing-cable banner, upper meter segments, the "hotkeys inactive" footer.
- **Stop Red** (`bad`) with **Red Wash** (`bad-soft`) and **Pink Text** (`bad-text`): the "Parar tudo" button, clipping meter segments, failed tiles, device errors, error toasts.

### Content colour
MyInstants assigns every sound a button colour. It is passed into a tile as `--c` and only ever tints the tile's play disc, mixed at 28% into Hover Grey with a 40% border mix. It is real content, not a palette token.

### Named Rules
**The One Violet Rule.** Violet means exactly one of: selected, playing, primary action, focus. Never use it for decoration, for headings or for an idle state.

**The Red Means Stop Rule.** Red appears only on the stop-all action, clipping and errors. A destructive-looking colour on anything else teaches the user to fear the wrong button.

**The Content Tint Rule.** Colour from MyInstants touches only the play disc, and only as a 28% mix. The tile itself stays Tile Grey so the grid reads as one surface.

## Typography

**Display Font:** none (the app has no display tier)
**Body Font:** Inter, self-hosted variable woff2 at weights 400–700 (fallback system-ui, -apple-system, Segoe UI, sans-serif)
**Label/Mono Font:** Inter with tabular figures; there is no separate mono face.

**Character:** One neutral grotesque doing all the work, with `tnum` and `cv11` (single-storey a) turned on globally so numbers, timers and dB values never jitter.

### Hierarchy
- **Headline** (600, 20px/28px, -0.01em): the one view heading per screen (Soundboard, Atalhos, Configurações).
- **Title** (600, 16px/24px): the voice panel heading and settings card headings.
- **Body** (400, 14px/20px): the base; nav items at 500.
- **Body small** (400–500, 13px/18–20px): buttons, tile titles (600, clamped to three lines), form rows, toggles, table cells, helper text. 12px is used for counts, the progress row of meters, fine print and the last-fired strip.
- **Label** (600, 11px/16px, 0.06em, uppercase): group labels for control clusters in the rails (Meus sons, Parâmetros, Volumes, Retorno) and table column headers.
- **Kbd** (500, 11px/16px, tabular): hotkey chips.

### Named Rules
**The Tabular Rule.** Every number in the UI uses tabular figures and sits in a fixed-width slot (dB readout 48px, volume value 44px). Live values must never shift their neighbours.

**The Label-Is-For-Clusters Rule.** The uppercase tracked label names a group of controls inside a rail or a table column. It never sits above a view headline as a kicker.

## Layout

A three-column grid fills the window: sidebar 240px, main `minmax(0, 1fr)`, voice panel 320px. Each column scrolls on its own and the body never scrolls. The main column has a fixed 56px top bar (routing status, mic meter, stop-all, settings) over a scrolling view with 24px padding and 16px vertical gaps. The sidebar uses 16px/12px padding, and the voice panel 16px/20px with 20px gaps between groups.

The sound grid is `repeat(auto-fill, minmax(156px, 1fr))` with 12px gaps. Settings content caps at 760px. Form rows are a 180px label column plus the field.

Spacing runs on a 4px base, mostly 8, 12, 16, 24, with 48px reserved for empty states.

Responsive steps (window, not device):
- **≤1180px:** sidebar 216px, panel 288px. Top bar and view padding drop to 16px. Tiles go down to 128px minimum with 8px gaps. The dB readout, the route label and the view subtitle hide.
- **≤1040px:** the search hint wraps under the field, the stop-all kbd chip hides, and the mic meter label hides.
- The minimum supported window is 960×640.

Wide content (the hotkey table, min-width 560px) sits in a card that is also the horizontal scroller, with the always-visible `scroll-x` scrollbar.

## Elevation & Depth

The system is flat and tonal. Depth comes from the grey ladder (ground → rail → tile → hover) and 1px hairlines, never from shadows on resting surfaces. Inputs and kbd chips go one step *down* to the ground colour to read as recessed. Shadows exist in only three places, each tied to state or to a floating object.

### Shadow Vocabulary
- **Toast lift** (`box-shadow: 0 8px 24px rgba(0, 0, 0, 0.45)`): the only floating layer, the bottom-centred toast.
- **Thumb lift** (`box-shadow: 0 1px 3px rgba(0, 0, 0, 0.5)`): the white slider thumb.
- **Focus halo** (`box-shadow: 0 0 0 3px rgba(139, 92, 246, 0.18)`): focused search field and selects (0.5 alpha on a focused slider thumb). Everything else gets a `2px solid` violet outline at 2px offset.

### Named Rules
**The Flat-At-Rest Rule.** No resting surface casts a shadow. If something needs to separate, step it one grey up and give it a hairline.

## Shapes

Gently rounded rectangles. Large containers (tiles, mode cards, settings cards, banner) use 10px (`md`). Interactive controls (buttons, fields, selects, nav rows, favourite rows) use 8px (`sm`). Kbd chips and small icon buttons use 6px (`chip`), and tiny inline affordances use 4px (`xs`). Fully round forms are reserved for things that are round by function: the 32px play disc, the status dot, the slider thumb, the switch knob, scrollbar thumbs. Meter segments are 5×14px bars at 1.5px radius. Borders are always 1px solid, except the dashed 1px border that marks an unbound hotkey.

Icons are 24-unit line glyphs at a 1.5px stroke with round caps and joins, rendered at 16px (14px inside tiles and favourites, 20px at 2px stroke for the brand mark). Play, stop and bolt are the only filled glyphs.

## Components

### Buttons
Quiet, grey and exact; colour is earned by role.
- **Shape:** 8px radius, 32px tall, 12px horizontal padding, 13px/500 text, 8px icon gap.
- **Default:** Tile Grey fill with a hairline. Hover steps to Hover Grey with a strong hairline. Disabled is 50% opacity.
- **Primary:** solid Session Violet with white text. Hover is Pressed Violet. Used once per form (Aplicar).
- **Stop:** Red Wash with a 35% red border and Pink Text, and its kbd chip recoloured to match. Pushed to the far right of the top bar.
- **Icon:** a 32px square in muted colour (top-bar settings).
- **Compact:** a 28px tall, 12px text variant inside table rows.

### Kbd chips
The visible contract that the app is keyboard-first.
- **Bound:** 11px/500 tabular text, muted colour, ground fill, hairline, 6px radius, 1px/6px padding.
- **Unbound:** a dashed strong hairline with no fill, showing "+" (22×20px) or the action name.
- **Capturing:** violet text on Violet Wash with a violet border that pulses (1.2s) while waiting for a keypress.
- **On violet or red surfaces:** transparent fill, border and text taken from that surface's accent.

### Sound tile (signature)
- **Shape:** 116px tall, 12px padding, 10px radius, Tile Grey fill and hairline. The title is 13px/600, clamped to three lines, with a star toggle top-right.
- **Bottom row:** a 32px round play disc tinted by the MyInstants colour (see The Content Tint Rule) and a muted time or status readout.
- **Hover:** Hover Grey with a strong hairline (120ms colour transition).
- **Playing:** violet border over a Violet Wash, a solid violet disc with a white pause glyph, a Lavender readout, and a 3px violet line sweeping along the bottom edge in step with playback.
- **Loading / failed / skeleton:** 80% opacity with a spinner; red border at 40% with Pink Text; grey placeholder bars.
- **Favourite star:** faint at rest, violet and filled when pressed.

### Favourite row (sidebar)
A 36px row with 13px text, a kbd chip or dashed "+", and a remove button that appears on hover. While playing it takes the Violet Wash, a semibold title, a violet icon, and a second line with a 4px progress bar and a tabular time. A hotkey fired while the window is hidden flashes a 1px inset violet ring for 0.9s.

### Voice mode cards
Three equal 88px cards in a grid. The name is 13px/600, with an icon top-left and a kbd chip bottom-left. The active card takes a violet border, the Violet Wash, and a 16px violet check disc.

### Inputs / Fields
- **Search field:** 40px tall, Tile Grey fill, hairline, 8px radius, a search icon, a clear button and a Ctrl+K chip. On focus the border turns violet and the 3px focus halo appears.
- **Select:** 36px tall, ground fill, a custom 16px chevron, the same focus treatment.
- **Slider:** a 4px track, violet fill up to the value over Off Track, and a 14px white thumb with the thumb lift. Value and min/max scale sit in tabular text.
- **Switch:** a 32×18px track and a 14px knob. Off Track with a pale knob when off; violet with a white knob when on. 150ms slide.

### Navigation
36px rows with 12px icon gap, muted 14px/500 text and an 8px radius. Hover is Hover Grey. The current page is Tile Grey with Zinc White text and a violet icon. Counts are right-aligned in faint 12px.

### Status bar (top)
A routing button with a status dot and the output device name in Zinc White. Then a 1px vertical divider and the mic meter, built from discrete segments (green, then amber, then red) plus a dB readout. Then stop-all and settings.

### Cards, banner, toast, table
- **Card:** Tile Grey, hairline, 10px radius, 20px padding, 16px internal gap.
- **Banner:** amber hairline at 35% on an 8% amber wash, Amber Text, and an action button pushed right.
- **Toast:** bottom-centre, Tile Grey with a strong hairline and the toast lift. It rises 8px with `cubic-bezier(0.16, 1, 0.3, 1)` over 200ms. The error variant takes a red border and Pink Text.
- **Table:** uppercase label headers, 10px/16px cells, hairline rows, and Rail-coloured group rows. Row actions appear on hover or focus.

### Motion
One signature motion: playback progress drawn as a linear sweep, with width driven per frame from real playback position. Everything else is a state change: colour and border transitions of 120–150ms, the 0.9s fired-flash, the capture pulse, a spinner and the toast rise. All of it collapses under `prefers-reduced-motion`.

## Do's and Don'ts

### Do:
- **Do** keep violet (#8b5cf6) to selection, playback, the primary action and focus (The One Violet Rule).
- **Do** separate surfaces by stepping the grey ladder (#16161a → #1c1c21 → #232329 → #29292f) and adding a 1px #2e2e36 hairline.
- **Do** show a kbd chip next to every action that has a hotkey, and a dashed "+" chip where one can be bound.
- **Do** give every live number tabular figures and a fixed-width slot.
- **Do** draw icons as 1.5px-stroke line glyphs at 16px from the inline sprite; fill only play, stop and bolt.
- **Do** design every state of a tile or row: hover, playing, loading, failed, empty, skeleton, capturing.
- **Do** wrap wide tables in a `scroll-x` scroller so the horizontal scrollbar stays visible.
- **Do** self-host fonts and assets; the Tauri webview allows only local sources.

### Don't:
- **Don't** add themed costumes (DJ booth, cassette, retro radio) or neon-gamer glow, bloom or gradients on accent elements.
- **Don't** use red for anything but stop-all, clipping and errors.
- **Don't** cast shadows on resting surfaces. Only the toast, the slider thumb and focus halos carry shadows.
- **Don't** let MyInstants colours spread beyond the play disc.
- **Don't** add a light theme or a second accent hue.
- **Don't** animate anything for its own sake. Progress is the one sweep; everything else is a 150ms-or-less state change.
- **Don't** put an uppercase tracked label above a view headline as a kicker.
