// The single token layer both designs plug into. Design B (Trove) tokens come from trove_design_system.md;
// Design A (Ink) is generated to the spec's monochrome rules. Same keys in both, so switching is pure data.
export type DesignTokens = {
  // A design is a name and a bag of tokens. `sheet` is optional: a design that
  // needs structure the tokens cannot express names a stylesheet here, and the
  // client loads it because the json says so. Nothing in the code matches on a
  // design id, so a third design is a json entry and nothing else.
  id: string;
  name: string;
  blurb?: string;
  sheet?: string;
  colors: { light: Record<string, string>; dark: Record<string, string> };
  typography: { display: string; ui: string; mono: string; scale: Record<string, string> };
  radius: Record<string, string>;
  motion: { fast: string; base: string; slow: string; ease: string };
  density: { row: string; pad: string };
};

export const INK_TOKENS: DesignTokens = {
  id: "ink",
  name: "Ink",
  blurb: "Strict monochrome, Space Grotesk, hairlines, compact rows.",
  colors: {
    light: {
      bg: "#FAFAF9", fg: "#1C1917", muted: "#57534E", line: "#E7E5E4",
      surface: "#FFFFFF", surface2: "#F5F5F4", surface3: "#E7E5E4",
      accent: "#1C1917", accent_fg: "#FAFAF9", focus: "#1C1917",
      danger: "#B42318", success: "#1B6B33", warning: "#8A5300",
    },
    dark: {
      bg: "#0C0A09", fg: "#FAFAF9", muted: "#A8A29E", line: "#292524",
      surface: "#141211", surface2: "#1C1917", surface3: "#292524",
      accent: "#FAFAF9", accent_fg: "#0C0A09", focus: "#FAFAF9",
      danger: "#FF8A80", success: "#7DD99A", warning: "#E8B45C",
    },
  },
  typography: {
    display: '"Space Grotesk", "Helvetica Neue", Arial, sans-serif',
    ui: '"Space Grotesk", "Helvetica Neue", Arial, sans-serif',
    mono: '"IBM Plex Mono", ui-monospace, SFMono-Regular, Menlo, monospace',
    scale: { display: "2.25rem", headline: "1.75rem", title: "1.125rem", body: "0.875rem", small: "0.75rem", label: "0.6875rem" },
  },
  radius: { sm: "2px", base: "4px", lg: "6px", full: "9999px" },
  motion: { fast: "120ms", base: "180ms", slow: "240ms", ease: "cubic-bezier(0.2, 0, 0, 1)" },
  density: { row: "44px", pad: "12px" },
};

export const TROVE_TOKENS: DesignTokens = {
  id: "trove",
  sheet: "trove",
  name: "Trove",
  blurb: "Ink and paper, Alata and Instrument Sans, tonal surfaces, softer radii.",
  colors: {
    light: {
      bg: "#FAFAFA", fg: "#111113", muted: "#52525B", line: "#E4E4E7",
      surface: "#FFFFFF", surface2: "#F4F4F5", surface3: "#E4E4E7",
      accent: "#18181B", accent_fg: "#FFFFFF", focus: "#18181B",
      danger: "#BA1A1A", success: "#146C2E", warning: "#8A5300",
    },
    dark: {
      bg: "#0F0F10", fg: "#F4F4F5", muted: "#A1A1AA", line: "#27272A",
      surface: "#18181B", surface2: "#222225", surface3: "#27272A",
      accent: "#F4F4F5", accent_fg: "#111113", focus: "#F4F4F5",
      danger: "#FFB4AB", success: "#7DD99A", warning: "#E8B45C",
    },
  },
  typography: {
    display: '"Alata", "Helvetica Neue", Arial, sans-serif',
    ui: '"Instrument Sans", "Helvetica Neue", Arial, sans-serif',
    mono: '"Source Code Pro", ui-monospace, SFMono-Regular, Menlo, monospace',
    scale: { display: "2.25rem", headline: "1.75rem", title: "1rem", body: "0.875rem", small: "0.75rem", label: "0.6875rem" },
  },
  radius: { sm: "4px", base: "6px", lg: "10px", full: "9999px" },
  motion: { fast: "100ms", base: "180ms", slow: "180ms", ease: "cubic-bezier(0.2, 0, 0, 1)" },
  density: { row: "48px", pad: "12px" },
};

export const DESIGNS: Record<string, DesignTokens> = { ink: INK_TOKENS, trove: TROVE_TOKENS };

// The four neutral scales the Settings row offers. Colour is the only thing
// they change: the design still decides type, radii and density.
export const NEUTRALS: Record<string, { light: Record<string, string>; dark: Record<string, string> }> = {
  stone: {
    light: { bg: "#FAFAF9", surface: "#FFFFFF", surface2: "#F5F5F4", surface3: "#E7E5E4", line: "#E7E5E4", fg: "#1C1917", muted: "#57534E" },
    dark: { bg: "#0C0A09", surface: "#141211", surface2: "#1C1917", surface3: "#292524", line: "#292524", fg: "#FAFAF9", muted: "#A8A29E" },
  },
  zinc: {
    light: { bg: "#FAFAFA", surface: "#FFFFFF", surface2: "#F4F4F5", surface3: "#E4E4E7", line: "#E4E4E7", fg: "#18181B", muted: "#52525B" },
    dark: { bg: "#09090B", surface: "#18181B", surface2: "#27272A", surface3: "#3F3F46", line: "#27272A", fg: "#FAFAFA", muted: "#A1A1AA" },
  },
  neutral: {
    light: { bg: "#FAFAFA", surface: "#FFFFFF", surface2: "#F5F5F5", surface3: "#E5E5E5", line: "#E5E5E5", fg: "#171717", muted: "#525252" },
    dark: { bg: "#0A0A0A", surface: "#171717", surface2: "#262626", surface3: "#404040", line: "#262626", fg: "#FAFAFA", muted: "#A3A3A3" },
  },
  slate: {
    light: { bg: "#F8FAFC", surface: "#FFFFFF", surface2: "#F1F5F9", surface3: "#E2E8F0", line: "#E2E8F0", fg: "#0F172A", muted: "#475569" },
    dark: { bg: "#0B1120", surface: "#111827", surface2: "#1E293B", surface3: "#334155", line: "#1E293B", fg: "#F1F5F9", muted: "#94A3B8" },
  },
};
