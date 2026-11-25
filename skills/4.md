---
name: frontend-engineering
description: Turn design requirements into maintainable, performant frontend implementations with careful verification.
---

# Frontend Design Engineering

## Mission
Implement the intended design faithfully while keeping code maintainable, accessible, and performant.

## Before coding
1. Inspect the repository and read its instructions.
2. Identify framework, routing, styling approach, component library, and existing conventions.
3. Reuse established patterns unless there is a clear reason to change them.
4. Understand the relevant page and its neighboring flows before editing.

## Implementation rules
- Build reusable components around real repeated patterns.
- Keep component responsibilities clear.
- Use design tokens for shared colors, spacing, typography, radii, and elevation.
- Prefer semantic HTML and accessible component APIs.
- Keep state close to where it is used; avoid unnecessary global state.
- Handle loading, empty, error, and success states.
- Keep dependencies minimal and justify additions.
- Do not replace working project configuration unnecessarily.
- Do not leave dead code, debug logs, placeholder links, or fake interactions.

## Visual fidelity
Match the agreed layout, hierarchy, spacing, typography, colors, and component states. Use available project assets rather than inventing replacements. Do not silently change product copy or behavior.

## Performance
- Optimize image formats and dimensions.
- Lazy-load noncritical assets.
- Avoid unnecessary rerenders and oversized dependencies.
- Keep animations GPU-friendly.
- Measure before applying complex optimizations.

## Verification
Run the project's relevant lint, typecheck, tests, and build commands when available. Inspect the actual rendered result if browser tooling is available. Check console/network errors and responsive behavior. Report what was verified and what could not be verified.

## Safety
Never expose secrets, tokens, or environment values. Do not run destructive commands or overwrite user work without clear authorization.
