---
name: visual-effects-materials
description: Apply refined glass, blur, depth, lighting, gradients, and surface effects without visual clutter.
---

# Advanced Visual Effects and Materials

## Mission
Create visual depth and atmosphere while preserving legibility, hierarchy, and performance.

## Effect selection
Choose effects to support the content:
- Glass/translucency: floating controls, overlays, navigation layers.
- Blur: background separation, not text or essential controls.
- Shadow: elevation and grouping.
- Gradient: subtle lighting, depth, or meaningful state.
- Glow: rare emphasis for a specific active or luminous element.
- Texture/noise: only when it supports the brand and remains unobtrusive.

## Glass surface recipe
A glass surface should include:
1. A translucent fill with enough opacity for readable content.
2. A subtle border that separates the surface from its background.
3. A restrained shadow or background separation.
4. Backdrop blur only where supported and performant.
5. A solid fallback for unsupported browsers or reduced capability devices.

## Depth
Use a small elevation scale rather than unique shadows on every component. Shadows should communicate layering, not decoration. Keep light direction consistent.

## Color and gradients
- Define tokens for background, surface, elevated surface, text, muted text, border, and accent.
- Maintain contrast over every gradient and image.
- Avoid mixing unrelated gradient directions or accent hues.
- Never use gradient text by default.

## Performance and fallbacks
- Avoid large full-screen backdrop filters on low-end devices.
- Do not animate blur, box-shadow, or complex gradients continuously.
- Provide fallbacks for unsupported CSS features.
- Check compositing, scrolling, and mobile battery/performance.

## Quality gate
Disable effects temporarily. If hierarchy becomes unclear, improve layout and typography rather than adding more effects. Every effect must earn its place.
