# Design tokens

Both clients read one token layer. Two complete designs sit behind it, and a design is data: nothing in the components knows which design is active.

- **Ink** (default): strict monochrome, Space Grotesk for UI, IBM Plex Mono for labels and numerals, tight radii, hairline rules.
- **Trove** (Design B): ink-and-paper monochrome from his reference screens, Alata for headings, Instrument Sans for UI, Source Code Pro for paths and sizes, softer radii, tonal surfaces.

## Token names

Every design defines the same keys. On web they become CSS custom properties on `<html>`; in Compose they become `KFilesTheme` fields with the same names.

| Token | Meaning |
| --- | --- |
| `bg` | Page background |
| `fg` | Primary text |
| `muted` | Secondary text, metadata |
| `line` | Hairline borders and dividers |
| `surface`, `surface2`, `surface3` | Tonal steps for cards, rows and wells |
| `accent`, `accent_fg` | Selection, focus and active indicators only |
| `focus` | Focus ring |
| `danger`, `success`, `warning` | Status only, never decoration |
| `typography.display`, `.ui`, `.mono` | Font stacks |
| `typography.scale` | `display`, `headline`, `title`, `body`, `small`, `label` |
| `radius.sm`, `.base`, `.lg`, `.full` | Corner radii |
| `motion.fast`, `.base`, `.slow`, `.ease` | Durations and the one easing curve |
| `density.row` | Row height |

Two independent choices sit on top: **theme** (light, dark, follow system) and **neutral scale** (zinc, stone, neutral, slate). The scale overrides only the neutral tokens, so either design can wear any scale.

## On the web

The client reads `GET /api/design.json` before it paints and sets every `--kf-*` custom property from the design you picked: the colours for the active theme, the three font stacks, `--kf-radius-sm/-base/-lg`, `--kf-dur-fast`, `--kf-ease`, `--kf-row-height` and `--kf-row-pad`. The values in `web/src/app.css` are only the fallback for the moment before that payload lands.

```css
/* what applyDesignTokens() writes on <html> for the design in use */
--kf-bg: #FAFAFA;
--kf-fg: #111113;
--kf-line: #E4E4E7;
--kf-accent: #18181B;
--kf-font-ui: "Instrument Sans", "Helvetica Neue", Arial, sans-serif;
--kf-radius: 6px;
--kf-dur-fast: 100ms;
--kf-ease: cubic-bezier(0.2, 0, 0, 1);
```

`data-design` on `<html>` carries the id for anything that wants to know which design is on; `data-theme` is `light`/`dark` with `system` resolved in JS; `data-scale` is the neutral scale.

### Structure a token cannot express

Most of a design is tokens. The rest — whether an eyebrow label exists, a card radius that differs from the radius token, a nav bar's height, a table head, a settings row that stacks at 360 — lives in a stylesheet the design names for itself:

```json
{ "id": "trove", "name": "Trove", "sheet": "trove", ... }
```

`applyDesignTokens()` sets `data-sheet` to that value, and the structural rules in `app.css` are keyed to `[data-sheet="trove"]`. A design that names no sheet gets no structural rules and is drawn with the base structure, which is the correct result for a design made of tokens alone.

### Fonts on the phone

The web client uses whatever family the stack names, because the browser fetches the webfont. The Android app cannot: it ships four families and uses those.

| In the stack | On the phone |
| --- | --- |
| Space Grotesk | bundled |
| Instrument Sans | bundled |
| Alata | bundled |
| IBM Plex Mono | bundled |
| Source Code Pro | the bundled mono (IBM Plex Mono) |
| anything else serif | the platform serif |
| anything else monospace | the bundled mono |
| anything else | the platform sans |

`fontFor()` in `android/app/src/main/java/com/kokofiles/app/ui/theme/DesignSource.kt` reads the first family in the stack and falls back by the stack's generic tail, so a design naming a font the app does not bundle gets the nearest face it has rather than a blank or a crash. The app does not download fonts from the server: chrome that depends on a network fetch is a failure mode, not a feature. A design that wants its exact face on the phone needs that family added to `android/app/src/main/res/font/` and to the table above.

### Adding a design

1. Add an entry to `DESIGNS` in `server/src/design.ts`. That is the only place a design id appears: the settings endpoint validates against those keys and `/api/design.json` serves them, so nothing else needs editing.
2. If it needs structure the tokens cannot express, add `"sheet": "<name>"` and write `[data-sheet="<name>"]` rules in `app.css`.

There is no step three on the web, and none at all for a token-only design. A third design made only of tokens was loaded and captured on Files during development to prove that: serif display face, zero radii, its own palette, no sheet, and no code in either client that had heard of it.

## `design.json`

A design ships as a token file in this shape:

```json
{
  "version": 1,
  "id": "trove",
  "name": "Trove",
  "colors": {
    "light": { "bg": "#FAFAFA", "fg": "#111113", "muted": "#52525B", "line": "#E4E4E7",
               "surface": "#FFFFFF", "surface2": "#F4F4F5", "surface3": "#E4E4E7",
               "accent": "#18181B", "accent_fg": "#FFFFFF", "focus": "#18181B",
               "danger": "#BA1A1A", "success": "#146C2E", "warning": "#8A5300" },
    "dark": { "bg": "#0F0F10", "fg": "#F4F4F5", "muted": "#A1A1AA", "line": "#27272A",
              "surface": "#18181B", "surface2": "#222225", "surface3": "#27272A",
              "accent": "#F4F4F5", "accent_fg": "#111113", "focus": "#F4F4F5",
              "danger": "#FFB4AB", "success": "#7DD99A", "warning": "#E8B45C" }
  },
  "typography": {
    "display": "\"Alata\", \"Helvetica Neue\", Arial, sans-serif",
    "ui": "\"Instrument Sans\", \"Helvetica Neue\", Arial, sans-serif",
    "mono": "\"Source Code Pro\", ui-monospace, Menlo, monospace",
    "scale": { "display": "2.25rem", "headline": "1.75rem", "title": "1rem",
               "body": "0.875rem", "small": "0.75rem", "label": "0.6875rem" }
  },
  "radius": { "sm": "4px", "base": "6px", "lg": "10px", "full": "9999px" },
  "motion": { "fast": "100ms", "base": "180ms", "slow": "180ms", "ease": "cubic-bezier(0.2, 0, 0, 1)" },
  "density": { "row": "48px" }
}
```

`GET /api/design.json` returns both designs in exactly this shape.

To add a third design: drop a `design.json` in `server/src/design.ts`'s registry, run `bun run build`, and it appears in Settings. No component changes.

## Rules the token layer enforces

- One monochrome scale is the whole palette. The accent is for selection, focus and active indicators, never decoration. Never two accents.
- No gradients, no drop shadows, no blur. Depth is tonal surfaces plus 1px hairlines.
- Type: display face for headings, UI face for copy, mono with tabular numerals for sizes, dates, paths and hashes.
- Motion: 100-250 ms, one easing family, transform and opacity only, and everything collapses under `prefers-reduced-motion` or the app's own Reduce setting.
- Sizes are right-aligned and tabular; dates are relative with the absolute value on hover.
