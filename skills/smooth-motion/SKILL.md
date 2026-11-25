---
name: smooth-motion
description: Design and implement smooth, purposeful animations and transitions with performance-aware motion rules.
---

# Smooth Motion and Animation

## Mission
Use motion to communicate state, hierarchy, continuity, and feedback. Animation must never delay or obscure the user's task.

## Motion principles
- Every animation needs a reason: enter, exit, transform, reveal, confirm, or guide attention.
- Prefer transform and opacity. Avoid animating layout properties such as width, height, top, and left when possible.
- Keep motion consistent across the product.
- Use reduced motion preferences.
- Avoid perpetual animation unless it conveys live or ambient information.

## Timing guide
Treat these as starting points and tune to the product:
- Press feedback: 100–180ms.
- Hover/focus transitions: 140–220ms.
- Small state changes: 160–240ms.
- Menus and popovers: 180–260ms.
- Dialog/sheet entrance: 220–360ms.
- Page-level transitions: 250–450ms.
Use longer durations only for deliberate storytelling or large spatial changes.

## Easing
- General: cubic-bezier(.22,.8,.24,1).
- Enter: ease-out.
- Exit: ease-in.
- Continuous movement: linear only when appropriate.
Avoid arbitrary easing differences between similar components.

## Implementation rules
- Animate only properties that need to change.
- Avoid `transition: all`; name properties explicitly.
- Avoid layout thrashing and expensive filters over large surfaces.
- Use `will-change` only when profiling shows a benefit, and remove it when no longer needed.
- Do not animate large blurred shadows or huge backdrop filters continuously.
- Ensure animations do not cause content shifts or accidental clicks.
- Make transitions robust when users trigger actions rapidly.

## Accessibility
Honor `prefers-reduced-motion: reduce`. Remove nonessential movement and replace spatial transitions with instant or subtle opacity changes. Never communicate state through motion alone.

## Quality gate
Test on lower-powered devices, with reduced motion enabled, and during rapid repeated interactions. Motion should feel responsive, stable, and purposeful.
