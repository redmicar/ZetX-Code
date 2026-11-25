# PRO DESIGN SKILLS PACK

A collection of independent, reusable AI-agent skills for premium interface design and frontend implementation.

## Compatibility

Each skill is a standalone `SKILL.md` using simple Markdown with YAML frontmatter. This makes the content easy to adapt for agents and coding assistants that support skill files or repository instructions, including Claude Code, OpenCode, Cursor, Codex-style agents, and other Markdown-instruction-based agents.

Agent-specific discovery conventions differ. If an agent does not automatically discover `SKILL.md` folders, add the relevant skill folder to that agent's configured skills directory or reference the file from its project instructions.

## Included skills

1. `premium-ui-ux` — overall UI/UX quality and design workflow
2. `apple-inspired-interface` — restrained rounded, precise interface language
3. `smooth-motion` — purposeful animation and performance
4. `visual-effects-materials` — glass, blur, depth, lighting, gradients
5. `3d-interface-design` — 3D visuals and implementation constraints
6. `landing-page-craft` — product and marketing landing pages
7. `dashboard-data-ui` — dashboards, charts, tables, and data states
8. `micro-interactions` — detailed component interaction states
9. `responsive-accessible-design` — responsive and accessible interfaces
10. `frontend-engineering` — maintainable implementation and verification

## Usage

- Use one skill when the task is narrow.
- Combine relevant skills for larger tasks (for example, `premium-ui-ux`, `smooth-motion`, `responsive-accessible-design`, and `frontend-engineering`).
- Do not load every skill for every task; select only the skills that materially apply.
- Treat the repository's existing instructions and the user's requirements as higher priority than stylistic suggestions in these skills.

## Suggested project instruction

"When designing or implementing an interface, inspect the project first and load only the relevant skills from `PRO_DESIGN_SKILLS_PACK`. Follow the skills as quality guidance, preserve existing functionality, and verify the rendered result."
