// The single token layer both designs plug into. Design B (Trove) tokens come from trove_design_system.md;
// Design A (Ink) is generated to the spec's monochrome rules. Same keys in both, so switching is pure data.
export type DesignTokens = {
  id: "ink" | "trove";
  name: string;
  colors: { light: Record<string, string>; dark: Record<string, string> };
  typography: { display: string; ui: string; mono: string; scale: Record<string, string> };
  radius: Record<string, string>;
  motion: { fast: string; base: string; slow: string; ease: string };
  density: { row: string; pad: string };
};

export const INK_TOKENS: DesignTokens = {
  id: "ink",
  name: "Ink",
  colors: {
    light: {
      bg: "#FAFAF9", fg: "#1C1917", muted: "#78716C", line: "#E7E5E4",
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
  name: "Trove",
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
