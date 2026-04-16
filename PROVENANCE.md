# Provenance — Land of Neex

**Purpose:** Document where every World of Xeen format implementation in this
repository came from. This is the counsel-ready paper trail that proves Land
of Neex is a clean-room reimplementation, not a line-by-line port of any
GPL-3 codebase.

**Authoritative:** If this document and implementation disagree, this document
wins — the implementation is the defect.

**Updated:** 2026-04-16 (Phase 1 established; per-crate rows populated as later
phases land)

---

## Two-Tier Source Policy

All format-level knowledge used to implement Land of Neex comes from one of
two tiers. Implementers must track which tier informed each module and cite
sources per-crate in the table below.

### Spec tier — safe to read, safe to cite

Sources in this tier describe WoX's data formats as factual information
about a shipped binary product. They are the canonical references this
project was written from.

- **Xeen Wiki** — https://xeen.fandom.com/ (CC file format, MAZE*.DAT
  format, Sprite File Format, Environment Set, Event Scripting, etc.)
- **OpenXeen (Java)** — https://github.com/busyDuckman/OpenXeen — read as a
  format reference; license verified permissive at Phase 0 (confirm when
  first cited). Do not translate Java code; consult as format documentation.
- **XeenTools** — https://github.com/HiPhish/XeenTools — another open-source
  toolset that corroborates format details.
- **woxar** — https://github.com/FrostyHitoshura/woxar — CC archive tooling
  useful for building golden-file fixtures and cross-checking TOC
  algorithms.
- **Direct hex-editor inspection** of the developer's own `XEEN.CC` / other
  files. First-hand observation of a commercial binary product is research,
  not derivation.
- **DOSBox behavioral observation** — running the original game in DOSBox
  and documenting what it does on screen. Observation is spec-tier.
- **ScummVM C++ header files (`.h` only)** under
  `engines/mm/xeen/` — structural declarations (struct layouts, constant
  names like slot-list names) are spec-tier because they describe format
  facts. **`.cpp` / `.inl` files are NOT spec-tier — see below.**
- **Community writeups, disassembly notes, mailing lists** — cite the URL
  and accessed-date.

### Tainted tier — DO NOT READ while implementing

Sources in this tier are GPL-3 licensed executable code. Reading them in
service of writing equivalent Rust creates derivative-work exposure.

- **ScummVM `.cpp` and `.inl` files** under `engines/mm/xeen/`.
  Specifically includes `interface_scene.cpp` (ordering of the 132/170-slot
  draw lists), all engine-level gameplay logic, and any C++ file expressing
  algorithm or behavior rather than structure. If you have read these
  files recently, you may still contribute to unrelated modules; you must
  not author new code for format decoders whose implementation you read.
- **Any other GPL-3 or copyleft-licensed WoX reimplementation** source.

If a question cannot be answered from spec-tier sources, the answer is:
observe DOSBox running the original, or leave the question open and
document the gap. Reading ScummVM `.cpp` to "just check one detail" is the
exact pattern the policy exists to prevent.

---

## Per-Crate Citation Table

Every crate that decodes a WoX format logs its spec-tier sources here.
Phase 1 populates the table with placeholder rows; subsequent phases add
real citations as modules ship.

| Crate | Phase | Primary spec sources | Status |
|-------|-------|-----------------------|--------|
| wox-install | Phase 2 | XDG Base Directory spec; GOG Linux install path conventions; ScummVM detection heuristics (header-level, `.h` only) | Stub — Phase 1 placeholder. Populated in Phase 2. |
| wox-archive | Phase 2 | Xeen Wiki `CC_File_Format`; `woxar` README/CLI docs (cross-check for TOC+hash); direct hex inspection of developer's `XEEN.CC` | Stub — Phase 1 placeholder. Populated in Phase 2. |
| wox-map | Phase 3 | Xeen Wiki `MAZExxxx.DAT_File_Format`, `.MOB`, `.EVT`, `.HED`, `Event_Scripting`, `Environment_Set`; OpenXeen Java format readers (as reference, no translation) | Stub — Phase 1 placeholder. Populated in Phase 3. |
| wox-sprite | Phase 3 | Xeen Wiki `Sprite_File_Format`, `Environment_Set`; VGA Mode 13h documentation (Wikipedia, VOGONS) | Stub — Phase 1 placeholder. Populated in Phase 3. |
| wox-text | Phase 3+ | Xeen Wiki text-table reference pages; hex inspection of text archive entries | Stub — Phase 1 placeholder. Populated when text features land. |
| neex-assets | Phase 4 | Bevy 0.18 `AssetLoader` / `LoadContext` official docs; Bevy GLTF loader pattern (reference implementation); Bevy Cheat Book asset chapters | N/A — Bevy integration, not a WoX format decoder. |
| neex-world | Phase 6 | ECS schema derived from `wox-map` types; Bevy `Component`/`Event`/`State` official docs | N/A — engine wiring, consumes spec-tier format crates. |
| neex-render | Phase 5 | Bevy 0.18 `Camera2d`, `Camera.target`, `RenderLayers`, `ImagePlugin::default_nearest()` official docs; VGA Mode 13h 1.2 PAR references (Wikipedia, VOGONS) | N/A — engine wiring. |
| neex-input | Phase 8 | Bevy 0.18 `ButtonInput` / `.just_pressed()` docs; Bevy Cheat Book keyboard chapter | N/A — engine wiring. |
| neex-engine | Phase 6+ | Bevy `PluginGroup` / `PluginGroupBuilder` docs | N/A — aggregator, no format code. |
| neex-app | Phase 1+ | Bevy 0.18 `DefaultPlugins`, `WindowPlugin` docs | N/A — binary entry point, no format code. |

**Note on "N/A" rows:** Rows marked N/A are engine-integration crates that
consume format-crate output but do not themselves decode WoX formats. They
are not subject to the tainted-tier policy the way format crates are —
though the general "no ScummVM `.cpp` reading" rule still applies to all
contributors.

---

## PR Citation Requirement

Every pull request that touches a format-crate (`wox-*`) must include, in
its description:

1. **What format concern it addresses** — e.g., "adds `.EVT` event opcode
   decoding" or "fixes rolling-XOR drift in TOC entry 0-2".
2. **Which spec-tier sources informed the change** — list URLs or local
   paths (e.g., `xeen.fandom.com/wiki/Event_Scripting`,
   `OpenXeen: src/formats/Event.java:45`).
3. **Explicit statement** that the author did not consult any tainted-tier
   source while writing this change. A boilerplate sentence like
   *"Implementation derived from spec-tier sources listed above; no
   ScummVM `.cpp` or `.inl` files consulted."* satisfies this requirement.

PRs without this disclosure are rejected until amended.

---

## Incident Response

If tainted-tier source consultation is discovered retroactively (self-
reported by a contributor, or inferred from a code review), the project
response is:

1. Document the incident in a new `INCIDENTS.md` entry — which contributor,
   which file, approximate reading depth.
2. Revert the affected module(s) and rewrite from spec-tier sources only,
   with a fresh contributor if available.
3. Update this file's per-crate citation table to reflect the rewrite.

The goal is a paper trail that shows corrective action, not a perfect
record of never having made the mistake.

---

## Updates to This Policy

This document evolves when:

- A new spec-tier source is adopted (add to the list above)
- A new tainted-tier source is identified (add to the list above)
- A crate ships real format-decoding code (update its row in the table)
- The legal posture changes (rare; would require a milestone-boundary
  decision by the project owner)

Last updated: Phase 1 / 2026-04-16
