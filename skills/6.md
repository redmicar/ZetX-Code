---
name: micro-interactions
description: Create polished interaction details for buttons, forms, menus, toggles, feedback, and component states.
---

# Micro-Interactions

## Mission
Make every interaction understandable, responsive, and satisfying without distracting from the task.

## Core states
For each control, define relevant states:
- Resting
- Hover
- Focus-visible
- Pressed/active
- Disabled
- Loading
- Success
- Error

Do not implement meaningless states for noninteractive elements.

## Feedback rules
- A button press should respond immediately.
- A submitted form should show progress and a clear outcome.
- Validation should explain what needs fixing and how.
- Toggles should reflect their actual saved state.
- Destructive actions should be clearly labeled and confirmed when appropriate.
- Toasts should be concise and should not hide important controls.

## Forms
- Associate labels with inputs.
- Explain required fields.
- Preserve valid user input after errors.
- Use appropriate input types and autocomplete.
- Place error messages close to the relevant field.
- Never rely on placeholder text as the only label.

## Menus and dialogs
- Support keyboard operation and focus management.
- Close on Escape when appropriate.
- Return focus to the triggering element.
- Prevent accidental background interaction for modal dialogs.
- Ensure menus do not open offscreen.

## Quality gate
Test keyboard-only use, touch, rapid clicks, slow networks, validation failures, and screen-reader semantics.
