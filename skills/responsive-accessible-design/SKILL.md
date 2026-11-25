---
name: responsive-accessible-design
description: Make interfaces responsive, accessible, and robust across screen sizes, input methods, and user needs.
---

# Responsive and Accessible Design

## Mission
Deliver an interface that works across devices, viewport sizes, input methods, and accessibility settings.

## Responsive strategy
- Start with content and task priorities, not device labels.
- Use fluid widths and sensible max-widths.
- Choose breakpoints when the layout stops working, not from habit.
- Reflow columns and navigation intentionally.
- Avoid fixed heights for content-heavy regions.
- Test at narrow widths and intermediate widths, not only common device presets.

## Accessibility baseline
- Use semantic landmarks and heading order.
- Provide visible keyboard focus.
- Ensure all functionality is keyboard accessible.
- Associate labels, instructions, and errors with form controls.
- Supply meaningful alt text; use empty alt for decorative images.
- Maintain sufficient text and control contrast.
- Do not use color as the only signal.
- Respect zoom and text resizing.
- Support reduced motion.
- Use accessible names for icon-only buttons.

## Touch and pointer
- Make touch targets comfortably sized and spaced.
- Do not make hover the only way to reveal essential actions.
- Avoid gestures without an alternative.

## Robustness
Test long translations, large text, empty states, slow loading, missing images, and content overflow.

## Quality gate
Run available accessibility checks, inspect keyboard flow, verify contrast, and test multiple viewport sizes. Automated checks supplement, not replace, manual review.
