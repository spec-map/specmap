---
name: explainer-video
description: Make a narrated explainer video or animated GIF (for README-style docs) that explains how a specmap flow works, from a Markdown script and a scenes file using the explainroo CLI. Voice, word timing, drawing and assembly all run locally. Use when someone wants an explainer video, an animated illustration, a walkthrough of the tracer, map or selection flow, or a demo clip. Triggers on "explainer video", "animated illustration", "make a demo video", "explainroo", "narrated walkthrough", "animate this flow".
---

# Explainer Video (explainroo)

Make a narrated explainer or an animated GIF with [explainroo](https://github.com/vincentsch/explainroo) (MIT, Node CLI). You write a `script.md` (narration) and a `scenes.js` (one function per scene). explainroo generates the voice (Kokoro, local), aligns word timing (Whisper, local), draws the scenes in Chrome (Playwright), and assembles the output with ffmpeg. No account or API key is needed for the free path.

## Usage

```
/explainer-video [flow or feature to explain]
```

## Ground rules

- **Always call it as `npx --yes explainroo ...`.** `npx` does not put `explainroo` on the PATH. Do not add it as a dependency of this repo.
- **The tool is the source of truth for syntax.** Before writing `script.md` or `scenes.js`, run `npx --yes explainroo docs` and follow what it prints (`docs writing`, `docs scene-api`, `docs settings`). Do not guess scene API calls from memory.
- **No code comments in `scenes.js`.** `AGENTS.md` rule 1 applies to every file in this repo, including scene files. Use clear function and variable names instead.
- **Keep work files out of git.** Create projects under `tmp/videos/<name>`, which is git-ignored. Rendered MP4s are large. Only move an artifact into `docs/` when the user asks. Prefer GIF or SVG-sized output for READMEs, and keep each file small.
- **Explain what the code does.** Read `README.md`, `docs/references/architecture.md`, `docs/references/features.md` and the relevant modules in `specmap-core/src/` and `specmap-engine/src/` first. Narration and on-screen labels must match real behavior, command names, flags and `SelectionReason` values. If a detail is uncertain, check the code or leave it out.
- **Show the failure-safe rule where it applies.** The tool fails toward running more specs. A flow video must never imply that uncertainty narrows the selection.
- **No paid services unless asked.** ElevenLabs, Cartesia, OpenRouter, paid `clip`/`image`, and publishing are optional and cost money. Stay on the local free path.
- **Never run `publish`.** Nothing here needs YouTube, Buffer or Blotato.
- **Use demo data only.** Use the Rails example app in `examples/rails_app` or invented file names. No private repos, secrets or customer data.

## Steps

### 1. Prerequisites (first time only)

Needs Node.js 20.11+, ffmpeg, and Chrome/Chromium. Check and fetch models (about 400 MB, one time):

```bash
npx --yes explainroo doctor --fetch
```

If `ffmpeg` is missing: `brew install ffmpeg`.

### 2. Plan the video with the user

Pin down in a few lines (ask only what you cannot infer):

- **Flow**: which flow, such as map recording, tracing a spec, resolving constants, selecting specs, or the CI signoff.
- **Audience and goal**: contributor onboarding, README overview, or PR explanation.
- **Length**: 30-60s by default.
- **Output**: MP4 with narration, or a silent-friendly GIF for embedding in docs.

Write the narration outline (one sentence per scene) and show it to the user before building scenes.

### 3. Create the project

```bash
npx --yes explainroo init tmp/videos/<name> --format narrated-explainer --title "<title>"
```

Optionally set a length target: `npx --yes explainroo set tmp/videos/<name> targetSeconds 40`.

### 4. Write `script.md` and `scenes.js`

Read `npx --yes explainroo docs writing` and `docs scene-api` first. Tie each visual to a spoken word or a `[#marker]` so pictures land when the words do. Draw the real pipeline: inputs (changed files, map), steps, and outputs (selected specs with reasons).

### 5. Voice, then check

```bash
npx --yes explainroo voice tmp/videos/<name>
npx --yes explainroo words tmp/videos/<name>
npx --yes explainroo check tmp/videos/<name>
```

Fix all errors and warnings.

### 6. Inspect frames before the full render

```bash
npx --yes explainroo still tmp/videos/<name>
npx --yes explainroo shelf tmp/videos/<name>
```

Open the stills and contact shelf with the Read tool and fix overlap, clipped text, and timing problems. Iterate on steps 4-6.

### 7. Render and verify

```bash
npx --yes explainroo render tmp/videos/<name> --draft
npx --yes explainroo render tmp/videos/<name>
npx --yes explainroo render tmp/videos/<name> --format gif
npx --yes explainroo verify tmp/videos/<name>
```

The last line of `verify` says pass or fail. If it fails, fix and re-render.

### 8. Hand off

Report the absolute path of the output, its duration and size, the `verify` result, and anything you left out or could not verify. Do not claim the video looks good unless you inspected the stills or shelf.

If the user wants it in the docs, ask where it should live, copy the GIF there, reference it from the Markdown with a short description, and mention that it was generated with explainroo. Do not commit unless asked.

## Gotchas

- First `doctor --fetch` downloads about 400 MB.
- `video.json` keys: `language`, `watermark`, `captions`, `pace` (0.7-1.6), `targetSeconds`, `clipBudget`, `sizes`, `defaults`.
- The default watermark is "explainroo.com" in a corner. The explainroo README asks users to keep it. Confirm with the user before setting `"watermark": false`.
- On GitHub, a GIF in an `<img>` or Markdown image embeds reliably. MP4s need to be uploaded through GitHub's UI, and relative MP4 paths do not play inline.
- Network calls only happen for `connect`, paid `voice`, `image`, `clip`, `publish`, `share`, `capture`, and `formats add`. The default local flow sends nothing off the machine.
