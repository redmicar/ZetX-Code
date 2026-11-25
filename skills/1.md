---
name: 3d-interface-design
description: Integrate 3D objects, perspective, lighting, and depth into interfaces without compromising usability.
---

# 3D Interface Design

## Mission
Use 3D as a focused visual feature, not as a substitute for good interface design.

## Planning
Before implementing 3D, define:
- The object or concept being represented.
- Why 3D adds value over a static image.
- Camera angle, scale, focal point, and background.
- Lighting direction, material response, and animation behavior.
- Mobile fallback and loading behavior.

## Visual rules
- Keep the main subject readable at the intended display size.
- Use a coherent lighting setup and restrained material palette.
- Preserve enough negative space for interface content.
- Avoid excessive reflections, bloom, particles, and camera movement.
- Ensure the 3D scene supports, rather than competes with, the primary action.

## Motion
Use slow, subtle idle motion only when appropriate. Interaction-driven movement should respond predictably and settle quickly. Pause or reduce animation when the scene is offscreen or the user requests reduced motion.

## Engineering
- Lazy-load heavy 3D libraries and assets.
- Cap device pixel ratio when appropriate.
- Use compressed, optimized models and textures.
- Dispose of GPU resources when components unmount.
- Provide a poster/static fallback and handle loading or WebGL failure.
- Avoid blocking the main thread.

## Quality gate
Test on mobile, low-power hardware, keyboard navigation, reduced motion, and with WebGL unavailable. The interface must remain usable without the 3D scene.
