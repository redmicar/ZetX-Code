---
name: night-rose-numbers
description: Design system for a romantic black-and-pink keepsake page or vertical video built around numbers, with a procedural 3D rose (three.js), falling petals, flip-clock tiles, 3D extruded numerals and a generated music box. Use when building an anniversary, 11/11, birthday or love-letter page or video that should feel handmade, not AI-generated.
---

# Night Rose Numbers

A short film of numbers for one person. Each number is a small truth about them ("1 heart", "365 days", "0 regrets"), shown one at a time over a dark night, with a single 3D rose as the visual. The chrome stays quiet; the rose and the numerals carry all the colour and craft.

This file records every style, font, motion and effect used in the Tasnim 11/11 page and video, with exact values.

---

## 1. Principles

- **One bright element.** The rose is the only rich-coloured object. Everything else uses the ink background, three text tones and one pink.
- **Numbers are the structure.** Every scene is one number, one word and one sentence. The order is real (small to infinite), so the numbering means something.
- **Quiet chrome.** No glow on buttons, no gradient text, no emoji, no badges, no uppercase shouting except one small tracked eyebrow style.
- **Motion explains.** Things enter once (fade and rise, flip, bloom, count, draw) and then rest. The only looping motions are the rose's slow turn, the drifting petals and the specks. Each one is ambient and tied to the subject.
- **Plain, specific copy.** Short sentences, no hype words, no exclamation marks, no trailing periods on labels.

---

## 2. Colour tokens

Single dark theme (`color-scheme: dark`), committed on purpose.

| Token | Value | Use |
| --- | --- | --- |
| `--ink` | `#0a0608` | Page background, a black with a wine tint |
| `--night` | `#150b11` | Raised surfaces (tiles, reveal box) |
| `--rose` | `#f3a6c2` | The one accent: numerals, eyebrow, final name, strokes |
| `--rose-deep` | `#e0578c` | Petal sprite gradient end, rare |
| `--text` | `#f7ebf0` | Primary text, warm off-white |
| `--soft` | `#e2cfd7` | Body lines |
| `--muted` | `#a9909b` | Meta, units, signature, separators |
| `--hair` | `rgba(247,235,240,.09)` | Hairline borders |

**Gate/lock background:** `radial-gradient(120% 80% at 50% 40%, #1b0d15 0%, var(--ink) 70%)`, a barely visible vignette, not a colour wash.

**Numeral extrusion ramp** (text-shadow, light to deep):
`#d4588b → #bf4b7b → #a7406b → #8f355c → #772b4d → #60223f → #4b1a31`

**Rose petal vertex colours** (base → middle → tip): `#2a0311 → #a8245a → #f59bbd`

**Stem and leaves:** stem `#24402b`; leaf/sepal ramp `#0e2214 → #2f5a39 → #5d8a5e`

**Petal sprites (2D falling petals),** gradient top → bottom:
`#ffd0df→#e0578c`, `#f7a9c4→#b8325f`, `#ffe3ec→#f08ab0`, `#d9487e→#6e1235`

**Specks:** `#ffb8d1` at 0.75 opacity.

**Lights (three.js):** ambient `#ffd9e6` 0.55 · key directional `#ffffff` 1.05 at (2.5, 5, 4) · rim point `#ff5c93` 2.2 at (−3, 1.5, −1.5) · fill point `#ffb3cc` 0.9 at (2.5, −1, 3).

---

## 3. Typography

Loaded from Google Fonts:

```html
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Bodoni+Moda:opsz,wght@6..96,400..600&family=Cormorant+Garamond:wght@400;500;600&family=Pinyon+Script&display=swap">
```

| Role | Family | Fallback stack | Weight |
| --- | --- | --- | --- |
| Numerals, name, eyebrow, clock tiles | **Bodoni Moda** | `"Didot","Bodoni 72",Georgia,serif` | 400 (name), 500 (numerals) |
| Body sentences | **Cormorant Garamond** | `"Garamond","Times New Roman",serif` | 500 |
| Script words ("heart", "for Tasnim", signature) | **Pinyon Script** | `"Snell Roundhand","Apple Chancery",cursive` | 400 |

The first Arabic version used **Aref Ruqaa** (script), **Noto Naskh Arabic** (body) and Bodoni Moda (digits).

### Scale (phone, CSS px)

| Element | Size | Line height | Notes |
| --- | --- | --- | --- |
| Hero name "Tasnim" | `clamp(76px, 24vw, 150px)` | 1 | Bodoni 400, letters animated one by one |
| Numeral | `clamp(130px, 40vw, 240px)` | 1 | Bodoni 500, `tabular-nums lining-nums` |
| Numeral, 3 digits (365) | `clamp(110px, 31vw, 200px)` | 1 | |
| Script word | `clamp(46px, 13vw, 64px)` | 1.1 | Pinyon Script |
| Final name | `clamp(64px, 20vw, 110px)` | 1 | Bodoni, `--rose` |
| Countdown 3·2·1 | `clamp(90px, 26vw, 150px)` | 1 | Bodoni, `--rose` |
| Flip tile digits | `clamp(40px, 12vw, 62px)` | 1 | Bodoni |
| Body line | `clamp(21px, 5.6vw, 25px)` | 1.55 | Cormorant 500, `max-width: 22ch`, `text-wrap: balance` |
| Eyebrow | 13px | — | Bodoni, uppercase, `letter-spacing: .3em`, `--rose` |
| Units (hours/minutes/seconds) | 11px | — | Bodoni, uppercase, `letter-spacing: .22em`, `--muted` |
| Signature | `clamp(28px, 8vw, 34px)` | — | Pinyon Script, `--muted` |

Video version (fixed 540×960 CSS at 2× = 1080×1920): name 136px, numeral 230px (180px for 365), word 66px, line 27px, final name 104px, countdown 140px, tile 70px, signature 28px with `white-space: nowrap`.

### Rules

- `font-variant-numeric: lining-nums` on body, or Cormorant's old-style figures make "11:11" look like "ıı:ıı".
- `-webkit-font-smoothing: antialiased`.
- Only the eyebrow and units are uppercase. Everything else is sentence case.
- No italics, no bold above 600, no gradient text.

---

## 4. Layout

- **Stage:** one fixed full-screen stage; scenes are stacked absolutely (`position:absolute; inset:0`). Only one is active at a time.
- **Scene:** flex column, centred, `gap: 12px`, `text-align: center`, `perspective: 900px`, `isolation: isolate` (needed so the dark fade sits above the rose canvas).
- **Padding:** `64px + safe-area` top, `40px + safe-area` bottom, `max(24px, env(safe-area-inset-*))` sides.
- **`.low` scenes (hero, final):** content pinned to the bottom (`justify-content: flex-end`, 64px bottom padding) with a fade behind the text:
  `linear-gradient(to bottom, transparent, rgba(10,6,8,.95) 40%, var(--ink))` covering the bottom 60–62%.
- **`.count` scenes:** `padding-top: 30vh` (26vh on desktop) so the numeral sits under the small rose at the top.
- **Layers (z-index):** rose canvas 0 · stage 2 · petals canvas 3 · lock/intro 5 · progress and sound button 6.
- **No scrolling:** `body{overflow:hidden; touch-action:none; overscroll-behavior:none}` and `touchmove`/`wheel` prevented with `{passive:false}`.

### Components

**Flip tile**
```css
.tile{width:clamp(60px,18vw,92px);aspect-ratio:3/4;border-radius:12px;
  background:linear-gradient(#1e1017 0 50%,#180c12 50% 100%);
  border:1px solid var(--hair);box-shadow:0 18px 30px -12px rgba(0,0,0,.8)}
.tile::after{content:"";position:absolute;inset:50% 0 auto;height:1px;background:rgba(0,0,0,.65)} /* split-flap seam */
```

**Button (primary)**
```css
.btn{border:1px solid rgba(243,166,194,.45);background:rgba(243,166,194,.08);
  padding:10px 30px;border-radius:999px;font-size:20px;
  transition:background-color .3s var(--ease),border-color .3s var(--ease),transform .2s var(--ease)}
.btn:hover{background:rgba(243,166,194,.16);border-color:var(--rose)}
.btn:active{transform:scale(.97)}
```
Quiet variant: transparent, `--hair` border, `--muted` text; `aria-pressed="true"` turns it pink.

**Reveal box** ("I love you"): `--night` at .75 opacity, hairline border, radius 14px, text in Bodoni `--rose`, starts at `blur(10px)` and 0.5 opacity.

**Round icon button** (sound): 40×40, radius 50%, `rgba(21,11,17,.8)`, hairline border; lucide-style line icons at 17–18px, stroke 1.5.

**Progress bar** (website only): one segment per scene, 2px tall, track `rgba(247,235,240,.14)`, fill `--rose` with `transform: scaleX()` and a linear transition for the scene's length.

**Radii:** tiles 12–14px, reveal 14px, buttons pill, icon button circle.

---

## 5. Motion and smoothness

### Easing

| Name | Value | Use |
| --- | --- | --- |
| `--ease` | `cubic-bezier(.22,.8,.24,1)` | Every CSS transition and entrance |
| ease-out cubic | `1 − (1 − x)³` | Text rise, bloom, scene fades (video) |
| ease-out quint | `1 − (1 − x)⁵` | Numeral 3D entry, tile flips, letters (video) |
| ease-out quart | `1 − (1 − x)⁴` | Number count-ups |
| ease-in-out cubic | standard | Infinity stroke draw (video) |
| Infinity (web) | `cubic-bezier(.6,.05,.2,1)` | Stroke draw |

### Durations

- Feedback (hover, press): 0.2–0.3s
- Text entrance: 1s, staggered 0.45s starting 0.9s after the scene starts
- Scene crossfade: out 0.8–1.1s; the next scene fades in over 1.1s starting 0.35s later
- Numeral 3D entry: 1.6s (opacity 1.2s), 0.3s delay
- Name letters: 1.2s each, 0.09–0.1s stagger
- Rose bloom: 3.6s
- Count-up: 2s, starting 0.5s into the scene
- Infinity draw: 3s, 0.7s delay
- Reveal unblur: 1.2s, 3.6s into the scene
- Scene lengths: hero 8.5s, numbers 6.5–7.5s, finale open-ended

### Smoothness rules

- Animate only `transform`, `opacity`, `filter` (one small blur) and `stroke-dashoffset`. Never width, height, top or left.
- Name each transitioned property; never use `transition: all`.
- Canvas pixel ratio capped at 2: `Math.min(devicePixelRatio, 2)`.
- Petals are pre-rendered to sprite canvases once, then drawn with `drawImage`, so no gradients are created per frame.
- Frame-rate independence: `dt = min(3, elapsed / 16.67)`; easing toward targets uses `1 − 0.95^dt`.
- `prefers-reduced-motion: reduce` sets every animation and transition to 0.01ms, opens the rose instantly and turns off petals.

---

## 6. Animations, scene by scene

### Lock screen (website)
- Countdown to `Date.UTC(2026,10,11,22,11,0)`, which is 23:11 Tunis (UTC+1, no DST), so it's correct on any device timezone.
- Updates every 250ms; a tile only flips when its value changes:
  ```css
  @keyframes tflip{0%{transform:rotateX(0)}50%{transform:rotateX(-90deg)}100%{transform:rotateX(0)}} /* .55s */
  ```
- At zero: tiles flip to `11 : 11 : 00`, and the film starts by itself 2.6s later, with no reload.
- "Tap to turn on sound" unlocks Web Audio ahead of time (browsers block sound without a tap).
- `#preview` in the URL skips the lock.

### Intro tiles
`rotateX(-100deg) → 0` with opacity, staggered 0.15s per tile (CSS: `flipIn .9s`).

### Hero
- Rose fades in and blooms: each petal's `rotation.x` goes from a closed angle to an open angle, outer layers first (delay `(5 − layer) × 0.07` of the bloom progress).
- Letters of the name: `rotateX(-80deg) translateY(10px)`, opacity 0 → rest, `transform-origin: 50% 100%`.
- Eyebrow and line fade and rise 16px.

### Number scenes
- Wrapper `.fig-in`: from `rotateX(55deg) rotateY(-40deg) translateZ(-260px)`, opacity 0, to rest.
- Inner `.figure`: slow turn over the whole scene:
  ```css
  @keyframes turn{from{transform:rotateY(-16deg) rotateX(6deg)}to{transform:rotateY(16deg) rotateX(-4deg)}} /* 7s linear */
  ```
- Extruded look with seven 1px text-shadows plus `0 18px 30px rgba(0,0,0,.7)`.
- 24 and 365 count up from 0; 0 counts down from 99.
- 3: "I love you" goes from `blur(10px)` to sharp, with a burst of 30–34 petals from the box and a two-note chime.
- ∞: a lemniscate path, `x = 100·cosθ/(1+sin²θ)`, `y = 115·sinθ·cosθ/(1+sin²θ)`, 240 points, drawn with `stroke-dasharray`/`stroke-dashoffset`. Two strokes: back `#5a1d37` 7px offset 5px down for depth, front `--rose` 6px, round caps.

### Finale
- Rose comes back to full size at the centre.
- "Close your eyes and make a wish", then 3 · 2 · 1, each popping from `scale(1.4)` and opacity 0 over 0.9s, 1.1s apart.
- Burst of 90–140 petals from the rose, the rose spins fast and slows down (extra speed 0.16 rad/frame, decays ×0.97 per frame), and a four-note chime plays.
- Name, line and signature rise in at 0.4s intervals over 1.4s.
- Website only: "Watch again" button after 5s.

---

## 7. Effects

### Procedural 3D rose (three.js r128)
- Loaded from `https://cdnjs.cloudflare.com/ajax/libs/three.js/r128/three.min.js`.
- Camera: perspective 35°, z = 7. Renderer: antialias, alpha, `sRGBEncoding` (and `preserveDrawingBuffer: true` for video capture).
- Group nesting: `root` (position, scale, parallax) → `tilt` (`rotation.x = 0.55`, shows the top of the bloom) → `spin` (turns around the stem, 0.27 rad/s).
- **Petal geometry:** a `PlaneGeometry(1,1,12,16)` reshaped per vertex, with `u,v ∈ [0,1]` and `e = |2u − 1|`:
  - width profile `0.32 + 0.68·sin(π·v·0.72)`
  - rounded top `y = v·h − e²·0.22·h·v³`
  - cup and curl `z = −cup·e²·(0.3 + 0.7v)·w·0.45 + curl·v^2.6·h·0.38·(0.55 + 0.45e)`
  - vertex colours from base to tip, edges lightened by `e × 0.03`
- **Material:** `MeshStandardMaterial({vertexColors, side: DoubleSide, roughness: .5, metalness: .02})`.
- **Six layers** of 3, 4, 5, 5, 6 and 7 petals. Sizes go from 0.40 to 1.08, radii from 0.015 to 0.20, closed angles from −0.18 to 0.12 and open angles from 0.02 to 1.18 rad. Cup goes from 1.1 down to 0.5 and curl from 0 up to 0.85. Each layer's angle is offset by `layer × 0.72` rad, and each petal gets ±0.04 of random jitter.
- Five sepals (`rotation.x = 2.05`), a `TubeGeometry` stem along a CatmullRom curve (radius 0.045) and one leaf.
- 180 specks (`PointsMaterial` size 0.03) on a ring of radius 1.4–3.2, turning slowly the other way.
- **Placement by scene:**

  | Mode | y (× half-height) | scale (× base) | opacity |
  | --- | --- | --- | --- |
  | hero | 0.36 | 1.0 | 1 |
  | side (numbers) | 0.66 | 0.42 | 0.5–0.6 |
  | final | 0.30–0.40 | 1.0 | 1 |

  `base = min(1.05, halfWidth·0.8/1.3, halfHeight·0.5/1.2)`, so the rose always fits the phone width.
- Parallax: pointer position eased at 0.05 per frame (website); a gentle `sin` sway in the video.

### Falling petals (2D canvas)
- 16 on phones, 26 on desktop, 22 in the video.
- Sprite shape: two bezier lobes with a notch at the top, a linear gradient and a faint white midrib stroke at 0.18.
- Each petal: falls at 0.35–0.95, drifts sideways, spins at ±0.015/frame, and flips in 3D by scaling x with `cos(f)·0.85 + 0.15`. Opacity 0.55–0.95.
- Bursts: radial speed 3–10, upward kick −3, drag ×0.985 (×0.97 in the video), gravity +0.06 (+0.12).

### Music box (Web Audio, no audio files)
- Each note: a sine wave plus a quiet 4.007× partial at gain 0.07. Envelope: 10ms attack, exponential decay to 0.0001 over 1.9s (2.8s for bass).
- Melody in A major (MIDI): `76 73 69 73 76 78 76 – 74 71 68 71 74 76 73 – 76 73 69 73 81 80 78 76 74 73 71 73 69 – – –`, one step every 0.4s.
- Bass every 8 steps: `45 52 45 50`.
- Echo: 0.34s delay (0.37s on the right channel in the video), feedback 0.3, low-pass at 2200Hz, wet 0.35.
- Master fades in over 2s; chimes: `81 85` (reveal) and `81 85 88 93` (finale), 0.09s apart.
- The video renders the same synth offline to a 48kHz stereo WAV, normalised to −1 dBFS, with a 3s fade-out.

---

## 8. Copy

| Number | Word | Line |
| --- | --- | --- |
| — | November 11 | Today every number looks the same, 11 and 11. So I counted some other things for you. |
| 1 | heart | Since the day I met you, it hasn't listened to anyone else. |
| 2 | eyes | Every time I look into them, I forget what I was about to say. |
| 3 | words | I still get nervous every time I say them. → *I love you* |
| 11 | wish | They say make a wish when the clock shows 11:11. Mine already came true. |
| 24 | hours | And not one of them goes by without you on my mind. |
| 365 | days | I want every one of them with you. Especially the ordinary ones. |
| 0 | regrets | That's how many times I've wished I never met you. |
| ∞ | and after | Some things can't be counted. You are the first of them. |
| final | Tasnim | Happy 11/11. You are my favourite number, and every wish I make. · *from the one counting the days to see you* |

Voice: first person, short, specific, warm. No exclamation marks, no clichés like "my everything", no emoji.

---

## 9. Video export

- The same scenes rebuilt as a deterministic page: `renderFrame(f)` sets every style from `t = f / 30`, with a seeded random (LCG, seed 1111) so every render is identical.
- 540×960 CSS at `deviceScaleFactor: 2` → **1080×1920**, 30 fps, 82s.
- Captured with playwright-core driving Edge (`channel: 'msedge'`), JPEG quality 96 piped to ffmpeg.
- Master: `libx264 -preset slow -crf 14 -pix_fmt yuv420p -profile:v high`, AAC 256k (≈39 MB).
- Under 25 MB: two-pass `-b:v 2050k -preset slower`, AAC 160k (≈21.6 MB).

---

## 10. Avoid

- Purple-to-blue gradients, neon glows, gradient text, glossy blobs
- Emoji as icons or decoration
- Several accents; pink is the only one
- Uppercase tracked labels everywhere (eyebrow and units only)
- Bouncy springs, `hover:scale` on cards, `transition: all`
- Generic love clichés and hype words
- Stock rose photos; the rose is built in code so it can bloom, turn and burst
