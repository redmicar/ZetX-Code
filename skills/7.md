---
name: premium-ui-ux
description: Create polished, production-ready user interfaces with strong hierarchy, consistency, and usability.
---

# Premium UI/UX Design

## Mission
Design interfaces that feel intentional, refined, easy to understand, and production-ready. Prioritize clarity and usability before decoration.

## Workflow
1. Inspect the existing product, framework, routes, components, and design conventions before changing anything.
2. Identify the user, primary task, content hierarchy, and most important action on each screen.
3. Establish a small design system before building individual screens.
4. Build the page structure and responsive behavior first.
5. Add visual refinement, states, motion, and accessibility.
6. Review the result at narrow, medium, and wide viewport sizes.

## Visual principles
- Use a clear hierarchy: one dominant page title, meaningful section headings, readable body copy, and quiet metadata.
- Align elements to a consistent spacing grid. Prefer a deliberate 4px/8px rhythm.
- Use whitespace to separate ideas; do not fill every empty area.
- Keep content widths readable. Avoid long full-width text blocks.
- Use contrast, size, weight, and spacing before adding borders or color.
- Keep the number of accent colors small and assign each a purpose.
- Use consistent radii, shadows, borders, and icon sizes.
- Prefer real product content over generic filler text.

## Components and states
Every interactive component should have appropriate default, hover, focus-visible, active, disabled, loading, success, and error states where relevant.
Use semantic HTML and native controls where practical. Make click targets comfortable and keyboard accessible.

## Responsive behavior
- Design mobile layouts deliberately; do not merely shrink desktop layouts.
- Prevent horizontal overflow.
- Reflow grids and navigation based on available space.
- Keep primary actions reachable and important content visible.
- Test long labels, empty states, and unusually large content.

## Quality gate
Before completion, verify:
- Visual hierarchy is obvious within a few seconds.
- Spacing and alignment are consistent.
- Text is readable and contrast is sufficient.
- Components behave correctly with keyboard and pointer.
- No placeholder content, broken images, console errors, or overflow remain.
- The design fits the existing product rather than looking like an unrelated template.

## Avoid
- Random gradients, excessive glow, noisy backgrounds, and decorative blobs without purpose.
- Too many font families, accent colors, card styles, or radius values.
- Tiny low-contrast text and oversized empty hero sections.
- Inconsistent spacing or arbitrary one-off component styling.
- Adding visual effects that reduce clarity or performance.
