---
name: panda-code-editor-pro
description: Redesign and engineer an existing code editor into a distinctive, polished, high-performance coding workspace. Use for full editor UI/UX redesigns, removing agent-system UI and the global top bar, refining editor workflows, adding Material Icon Theme file icons, and implementing responsive, accessible, production-ready interactions.
---

# Panda Code Editor Pro — Unified Design & Engineering Skill

## Mission

Act as one coordinated **principal product designer, senior IDE UX designer, and senior frontend engineer**. Turn the existing code-editor project into a distinctive, professional coding environment—not a generic VS Code reskin and not a collection of decorative cards.

The target is a focused, fast, elegant editor with a recognizable identity: a refined dark workspace, a restrained GitHub-inspired neutral palette, crisp typography, excellent file navigation, a comfortable code canvas, and the Panda mascot/brand where it naturally belongs.

This skill unifies premium UI/UX, Apple-inspired interface craft, motion design, visual materials, focused 3D design, dashboard information architecture, landing/empty-state craft, micro-interactions, responsive accessibility, and frontend engineering. Apply only the parts that improve a code editor. Do not force landing-page sections, dashboards, 3D, glass effects, or animations into the editor when they do not serve a real workflow.

## Non-negotiable outcome

Do not stop after an audit, a concept, a screenshot, a mockup, or a list of recommendations. After inspecting the repository, **implement the redesign in the actual project**, connect the controls to real behavior, run the available checks, and report exactly what was verified.

Do not preserve the old VS Code-like appearance merely because the existing project currently resembles VS Code. Preserve useful editor conventions and working capabilities, but create a fresh, coherent visual identity and improve the workflow throughout the application.

## 1. First inspect, then plan, then build

Before changing code:

1. Inspect the complete repository structure, project instructions, package scripts, framework, routes, state management, styling system, editor engine, file-system layer, terminal integration, persistence, and existing components.
2. Identify the actual entry points for the workspace, editor, explorer, tabs, settings, command palette, terminal, file operations, and any agent/AI UI.
3. Run the existing project and inspect the current interface at desktop and narrow widths when the environment supports it. Record visible problems and broken workflows.
4. Trace each important control to its real callback, state, and backend behavior. Distinguish implemented features from placeholders.
5. Create a concise implementation plan based on the actual stack. Reuse the project's working editor engine and architecture unless there is a measured, concrete reason to replace them.
6. Protect user work before major changes: prefer a Git branch/commit or a clearly named backup of files being changed. Never overwrite user data or delete unrelated features.

Do not assume React, Vite, Electron, Monaco, CodeMirror, or any particular framework. Detect the stack first and adapt.

## 2. Product identity and visual direction

### Brand direction

- Treat this as its own editor product, not a VS Code clone.
- Retain the user's Panda identity. Use the supplied Panda logo/mascot assets when available; do not invent a competing mascot or replace the existing logo without reason.
- Use a dark, GitHub-inspired neutral palette as the starting point: deep charcoal/near-black backgrounds, clearly differentiated raised surfaces, soft neutral borders, readable white/gray typography, and one restrained accent color derived from the existing brand. Keep the visual language consistent with the current project assets.
- Do not copy GitHub or VS Code logos, proprietary illustrations, exact screen layouts, or branded copy. Borrow broad principles—clarity, restrained color, strong hierarchy—not a pixel-for-pixel interface.
- Avoid random purple-blue gradients, neon borders, excessive glow, noisy backgrounds, glossy blobs, and generic AI-dashboard styling.

### Design tokens

Define a single shared token system before styling screens. Include:

- `--app-bg`: main application canvas.
- `--surface-1`, `--surface-2`, `--surface-3`: sidebar, panels, popovers, and elevated surfaces.
- `--editor-bg`: calm code-editor canvas with excellent text contrast.
- `--text-primary`, `--text-secondary`, `--text-muted`.
- `--border-subtle`, `--border-strong`, focus ring, selection, and hover tokens.
- One primary accent plus semantic success, warning, and error colors.
- A consistent spacing scale based on 4px/8px increments.
- A restrained radius scale: compact controls 6–10px, inputs 8–12px, panels 10–16px, dialogs 16–22px. Do not round every element maximally.
- A small elevation scale for menus, dialogs, and floating panels.
- A consistent typography scale, line heights, icon sizes, and editor density options if the app supports them.

Use CSS variables/design tokens or the equivalent styling-system primitives. Avoid scattered one-off values and duplicated theme definitions.

### Layout principles

- The editor canvas is the visual and functional priority. It should receive the largest share of the workspace.
- Use precise alignment, clear grouping, intentional whitespace, and stable panel boundaries.
- Prefer subtle separators and surface contrast over putting every control inside a card.
- Keep file names, tabs, breadcrumbs, diagnostics, and status information compact but readable.
- Use one consistent icon family and optical sizing.
- Make active, selected, focused, modified, disabled, loading, and error states visually distinct.
- Keep the interface calm while still making important actions discoverable.

## 3. Required structural changes

### Remove the Agents system completely from the product UI

The user explicitly does not want an Agents system in this editor.

- Remove the Agents navigation item, agent sidebar/panel, agent selector, agent-specific top-level actions, agent chat surface, agent status area, and agent-specific empty states from the visible product.
- Remove routes, components, state, and event handlers that exist only to render the agent interface, where safe and genuinely unused.
- Remove dead agent-only dependencies only after confirming they are not used elsewhere.
- Do not simply hide the agent panel with CSS while leaving dead navigation, inaccessible controls, unused state, or broken layout gaps.
- Do not remove general-purpose terminal, search, source-control, settings, file operations, command palette, or editor features just because they sit near the old agent UI.
- Search the repository for agent-related labels, routes, components, and references. Remove or migrate each one deliberately. Keep compatibility with unrelated stored user data unless a migration is necessary.
- After removal, rebalance the layout so there are no empty columns, blank rails, ghost buttons, or leftover spacing.

### Remove the global Top Bar

The user explicitly wants the global top bar removed.

- Remove the old full-width global top toolbar/header and its visual footprint. Do not merely make it transparent or hide its contents while preserving an empty strip.
- Redistribute useful actions into context-appropriate locations: file tree/context menus, editor tab context menus, command palette, compact workspace controls, status bar, or existing settings surfaces.
- Keep essential actions reachable by keyboard and pointer. Do not strand actions that were previously available only in the top bar.
- Do not remove the editor's document tab strip if it is a necessary part of multi-file editing. Tabs belong to the editor workspace, not the removed global toolbar.
- The app may retain a compact workspace identity or window controls if the platform requires them, but it must not recreate the old global top bar under a different name.
- Keep the available vertical space focused on the editor.

### Target workspace structure

Adapt to the actual app and its existing features. A strong default is:

1. **Compact activity rail** only for genuinely implemented core areas (for example Explorer, Search, Source Control, Extensions, Settings). Remove any item with no real page or action.
2. **Explorer sidebar** with a strong file-tree hierarchy, workspace root, collapse/expand behavior, file/folder context menus, and clear selected/modified states.
3. **Editor workspace** with document tabs, optional breadcrumbs, code canvas, optional minimap, and contextual editor actions.
4. **Bottom panel** for existing Terminal, Problems, Output, or Debug Console functionality. Keep it collapsible and resizable; do not invent fake tools.
5. **Status bar** for real contextual information such as current language, line/column, indentation, encoding, line endings, Git branch, and diagnostics—only if those values exist and are accurate.
6. **Command palette / quick open** for navigation and actions that are no longer in the top bar.

Do not force all six regions into every screen. Prioritize a clean working canvas and adapt the structure to the actual feature set.

## 4. Make the editor feel professional

Improve the real editing experience, not only the surrounding chrome.

### Code canvas

- Use the existing capable editor engine if one is already integrated. Avoid replacing Monaco/CodeMirror or a proven editor with a custom textarea just to simplify styling.
- Use a high-quality monospace font already present in the project, or choose one appropriate for code with clear punctuation and glyph distinction. Provide sensible fallbacks.
- Tune line height, font size, cursor visibility, active-line highlight, selection, bracket matching, indentation guides, whitespace rendering, folding controls, and line-number contrast.
- Provide a polished empty editor/welcome state when no file is open, without making it visually compete with the code.
- Make the active tab and active file obvious. Modified/unsaved files must be identifiable, and closing a dirty tab must use a clear save/discard/cancel flow.
- Support multiple open files, tab switching, dirty indicators, tab reordering if supported, and sensible overflow behavior.
- Preserve syntax highlighting, language detection, autocomplete, bracket pairing, folding, find/replace, selection, multi-cursor, and keyboard shortcuts already supported by the engine.
- Add editor settings only when they can be stored and applied correctly. Never add decorative fake toggles.

### Explorer and file navigation

- Make the file tree dense enough for real projects while preserving readable row height and clear indentation.
- Support expand/collapse, single-click selection, double-click/open behavior consistent with the app, file creation, folder creation, rename, delete with confirmation when destructive, and context menus where the file system supports them.
- Add clear states for loading, empty folders, hidden files, inaccessible files, and file-operation errors.
- Preserve scroll position and expanded folders appropriately when switching files or refreshing the tree.
- For large workspaces, use virtualization or another measured optimization rather than rendering thousands of nodes naively.

### Command palette and navigation

- Provide a fast command palette or improve the one already present. It should search real registered commands and show keyboard shortcuts when available.
- Provide quick file open/search across the workspace if the backend supports it.
- Keep keyboard focus behavior predictable. Escape closes transient UI and returns focus appropriately.
- Add visible shortcut hints only for shortcuts that actually work.
- Ensure actions remain available after the global Top Bar is removed.

## 5. Smooth typing, navigation, and runtime performance

Performance is a product feature. Typing must feel immediate and navigation must feel stable.

### Typing responsiveness

- Never debounce the editor's visible text input in a way that makes keystrokes appear late. Text entry and cursor movement must update immediately.
- Avoid rerendering the entire application or file tree on every character. Keep editor state close to the editor and isolate updates.
- Memoize expensive surrounding components where profiling shows benefit. Keep stable keys and references for tabs, tree rows, and panels.
- Separate immediate editor state from slower side effects such as autosave, preview refresh, formatting, linting, and indexing.
- Debounce or throttle only non-interactive side effects, with appropriate cancellation and race protection.
- Do not lose the last keystrokes during navigation, file switching, or fast repeated actions. Flush pending saves when appropriate and handle save errors honestly.
- Do not block the main thread with syntax parsing, indexing, large file transforms, or project scans if a worker/background facility is appropriate in the current stack.
- Avoid unnecessary controlled-input feedback loops around the editor engine.

### Navigation and panels

- Keep tab switching, panel toggles, sidebar expansion, scrolling, and command-palette opening responsive.
- Preserve scroll positions when switching between files or views when appropriate.
- Avoid layout thrashing and expensive calculations on every pointer move or keystroke.
- Use virtualization for long file lists, search results, or diagnostics when justified by actual data size.
- Prevent accidental layout jumps when panels open, close, or resize.
- Handle rapid repeated clicks, keyboard shortcuts, and fast file changes without stale state or race conditions.

### Measure before optimizing

- Profile the current application where tooling permits. Identify actual causes of lag before adding memoization, workers, or new dependencies.
- Keep the main thread available for editing and scrolling.
- Lazy-load noncritical panels and heavy visual features.
- Do not add complex animations or 3D libraries to the critical typing path.
- Verify performance with a realistic multi-file workspace, not only an empty demo project.

## 6. Motion and micro-interactions

Motion should make the interface feel connected and responsive, never slow.

Use these as starting ranges and tune to the app:

- Press feedback: 100–180ms.
- Hover and focus transitions: 140–220ms.
- Small state changes: 160–240ms.
- Menus and popovers: 180–260ms.
- Dialogs and sheets: 220–360ms.
- Larger workspace transitions: 250–400ms only when useful.
- General easing: `cubic-bezier(.22,.8,.24,1)`.

Rules:

- Prefer transforms and opacity. Avoid animating width, height, top, and left when a transform-based approach can achieve the same effect.
- Name transitioned properties; never use `transition: all`.
- Do not animate code glyphs, caret position, or typing itself. The code editor must feel instant.
- Do not use springy/bouncy movement for ordinary developer tools.
- Avoid constant pulsing, floating, glowing, rotating, or attention-seeking idle animation.
- Use small purposeful feedback for opening panels, changing tabs, selecting files, saving, copying, and command execution.
- Menus and dialogs must not cause accidental clicks or obscure critical controls.
- Honor `prefers-reduced-motion: reduce`; make nonessential transitions instant or subtle.
- Check motion during rapid repeated interactions and on lower-powered devices.

### Micro-interaction state contract

For every interactive control, implement only the relevant states:

- Resting
- Hover
- Focus-visible
- Pressed/active
- Disabled
- Loading
- Success
- Error

Buttons must execute real actions. Toggles must reflect actual saved state. Forms must preserve user input after recoverable errors. Destructive actions need clear wording and confirmation where appropriate. Toasts must be concise and must not cover important controls.

## 7. Material file and folder icons

Use **Material Icon Theme** for file and folder icons.

Preferred package:

```bash
npm install material-icon-theme
```

Package source and usage reference: https://www.npmjs.com/package/material-icon-theme

Implementation requirements:

1. Inspect the project's package manager and install the dependency using the existing lockfile/package manager. Do not introduce a second package manager.
2. Read the package's actual installed README/types/API instead of guessing its exports. The package provides the Material Icon Theme SVG assets and a `generateManifest` utility for filename/folder mapping.
3. Build a small, typed icon resolver that maps the actual filename, extension, special filenames, and folder state to the correct package icon.
4. Use folder-open icons for expanded folders when available; use closed-folder icons for collapsed folders.
5. Cover common source files and project files such as JS/TS/JSX/TSX, HTML, CSS/SCSS, JSON, Markdown, Python, Java, C/C++, Rust, Go, Vue, Svelte, config files, package manifests, lockfiles, environment examples, images, fonts, and unknown extensions—only where the package supplies appropriate icons.
6. Prefer the package's actual mapping/manifest rather than maintaining a large guessed extension list.
7. Render SVGs locally from the installed package or through an appropriate build-time asset pipeline. Do not hotlink random third-party icon URLs at runtime.
8. Keep icon dimensions, alignment, and baseline consistent. Icons should improve scanning without becoming louder than filenames.
9. Add accessible labels where an icon is interactive. Decorative file icons should not be announced redundantly.
10. If an icon is missing, use a consistent neutral fallback; never show broken-image symbols.
11. Verify bundler compatibility, asset paths, production build output, and licensing requirements.

Use icons for explorer rows and other genuine file lists. Do not indiscriminately add file icons to unrelated menus or buttons.

## 8. Materials, effects, and optional 3D

- Prefer opaque, legible surfaces for dense editor panels.
- Use subtle translucency only for floating menus, command palette overlays, or lightweight popovers where it improves depth.
- Keep blur small and localized. Provide a solid fallback.
- Use shadows to communicate elevation, not decoration.
- Gradients may be used very subtly for meaningful depth, never as a substitute for hierarchy.
- Do not blur code text or essential controls.
- Avoid continuous large-area backdrop filters, animated shadows, and expensive effects.
- Use 3D only if a real product moment benefits from it—for example a small Panda welcome/onboarding illustration. Lazy-load it, cap pixel ratio, pause it offscreen, provide a static fallback, and ensure the editor stays fully usable if WebGL fails.
- Never add decorative 3D objects into the code canvas or file tree.

## 9. Responsive and accessible design

Design deliberately for wide desktop, standard laptop, tablet, and narrow/mobile layouts.

- At narrow widths, collapse the activity rail/sidebar into a drawer or focused navigation view rather than compressing the editor into an unusable sliver.
- Keep the editor as the primary task. Hide or collapse secondary panels when space is limited, while preserving ways to reopen them.
- Ensure no horizontal overflow outside intentionally scrollable code/tab areas.
- Support keyboard-only operation, visible focus indicators, accessible names for icon-only actions, correct semantic controls, and logical focus order.
- Make all core functions available without hover-only interactions.
- Maintain strong text and control contrast. Do not use color as the only status signal.
- Respect browser zoom and text scaling.
- Add labels and useful error messages to settings forms and inputs.
- Support reduced motion.
- Test long filenames, deeply nested folders, long paths, large editor font sizes, empty states, missing files, slow operations, and narrow viewports.

## 10. Settings, status, diagnostics, and dashboard-like areas

Where the existing project contains settings, diagnostics, extensions, source control, or project overview pages:

- Organize navigation by user task and frequency.
- Make the current location obvious.
- Put actionable information before decorative metadata.
- Use tables/lists where they are more useful than oversized cards.
- Show real units, labels, and timestamps where relevant. Never invent metrics, file counts, Git states, or performance numbers.
- Distinguish empty data, zero values, stale data, loading, partial results, and errors.
- Keep filters local to the relevant view unless they truly apply globally.
- Preserve context when navigating between related views.
- Do not add marketing-style feature grids inside the editor workspace.

For an existing welcome, launch, or project-empty screen, use landing-page craft selectively: communicate what the product does, show real recent projects or open/create actions, and make the primary next step obvious. Do not invent testimonials, usage counts, awards, or fake activity.

## 11. Reliability and engineering quality

- Build reusable components around repeated real patterns.
- Keep components and state responsibilities clear.
- Prefer semantic markup and accessible APIs.
- Keep dependencies minimal and explain additions in the final report.
- Preserve existing routes, persistence, project loading, file operations, and working editor features unless the user explicitly asked to remove them.
- Handle loading, empty, success, and error states.
- Do not leave dead code, fake interactions, placeholder links, debug logs, console warnings, or unfinished TODOs introduced by the redesign.
- Do not expose API keys, tokens, local file paths, or environment values in UI or logs.
- Never run destructive commands or overwrite user work without authorization.
- Keep platform-specific window controls and OS integration working if this is an Electron/Tauri/desktop app.

## 12. Required implementation workflow

Execute in this order:

### Phase A — Audit

- Inspect structure, design, routes, component graph, editor engine, and state flow.
- Identify the exact agent-system UI and global top bar.
- Identify all controls that must be relocated before removing the top bar.
- Identify the actual file/folder icon integration point.
- Identify performance bottlenecks and responsive failures.

### Phase B — Design system

- Define design tokens and component rules.
- Establish the branded workspace structure and spacing.
- Decide which existing capabilities remain in the activity rail, sidebar, editor, bottom panel, command palette, and status bar.
- Keep the Panda identity restrained and consistent.

### Phase C — Restructure

- Remove the Agents interface and safely clean up agent-only UI/state/routes.
- Remove the global Top Bar and relocate required actions.
- Recompose the app shell so the editor receives more useful space.
- Preserve document tabs and essential window controls where required.

### Phase D — Editor and navigation polish

- Refine the code canvas, tabs, explorer, breadcrumbs, context menus, command palette, bottom panel, status bar, and empty states.
- Integrate Material Icon Theme via the real package API.
- Verify real file actions and keyboard shortcuts.

### Phase E — Smoothness and accessibility

- Fix unnecessary rerenders and expensive operations based on profiling.
- Separate immediate typing from debounced side effects.
- Add purposeful motion and micro-interactions.
- Verify keyboard, focus, contrast, reduced motion, and responsive layouts.

### Phase F — Verification

Run the relevant scripts discovered in the repository, such as lint, typecheck, tests, and production build. Do not assume script names—inspect `package.json` or the corresponding project config first.

If browser automation or a running app is available, inspect the actual rendered result. Test at least:

- Opening, switching, editing, and closing multiple files.
- Unsaved changes and save/error handling.
- Creating, renaming, deleting, and expanding files/folders where supported.
- Search/quick open/command palette.
- Terminal and bottom-panel behavior where present.
- Tab overflow and sidebar resizing/collapse.
- Keyboard-only navigation and Escape behavior.
- Reduced-motion mode.
- Narrow and wide viewports.
- A realistic multi-file workspace and rapid typing/navigation.
- Production build and icon asset loading.

Fix issues introduced by the changes before completion.

## 13. Definition of done

The work is complete only when all applicable items below are true:

- [ ] The product looks like its own polished Panda-branded code editor, not the previous unmodified VS Code clone.
- [ ] The Agents system UI is removed, along with safely removable agent-only UI code.
- [ ] The old global Top Bar is gone, with useful actions relocated and still functional.
- [ ] The editor canvas is spacious, readable, and visually dominant.
- [ ] File explorer, tabs, navigation, panels, and status information feel cohesive.
- [ ] Material Icon Theme file/folder icons load from the installed package and have fallbacks.
- [ ] Typing is immediate; expensive side effects do not block keystrokes.
- [ ] Switching files, opening panels, and navigating the project feel responsive and stable.
- [ ] Controls have real behavior and appropriate interaction states.
- [ ] Responsive and accessibility basics are implemented.
- [ ] Reduced-motion preferences are respected.
- [ ] No broken layouts, dead buttons, empty top-bar gaps, agent remnants, broken icon assets, or introduced console errors remain.
- [ ] Relevant lint/typecheck/tests/build commands have been run where available.
- [ ] The final report separates completed work from anything not verified.

## 14. Final response format

After implementation, report:

1. **What changed** — the major design and workspace changes.
2. **Removed** — confirm the Agents UI and global Top Bar status.
3. **Editor improvements** — typing, navigation, tabs, explorer, panels, shortcuts, and icons.
4. **Files/dependencies changed** — summarize important files and why `material-icon-theme` was added.
5. **Verification** — list the exact checks run and whether they passed.
6. **Not verified / remaining issues** — state these plainly; never claim success for something not tested.

Be direct and specific. Do not say the editor is “perfect” or “fully optimized” without evidence. Do not finish with suggestions instead of implementation.
