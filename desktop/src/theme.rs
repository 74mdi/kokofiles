// Turning the server's tokens into the window's tokens.
//
// `/api/design.json` is the single source: the same payload the web client writes
// into CSS custom properties (web/src/state.ts) is written here into the Slint
// Theme global. Nothing in the UI matches on a design id, so a third design is a
// json entry and no code.

use serde_json::Value;
use slint::{Brush, Color, ComponentHandle, SharedString};

use crate::api::Settings;
use crate::slint_generatedAppWindow::{AppWindow, Theme};

fn color(section: &Value, key: &str, fallback: &str) -> Brush {
    let raw = section
        .get(key)
        .and_then(|v| v.as_str())
        .unwrap_or(fallback);
    parse_color(raw)
        .or_else(|| parse_color(fallback))
        .unwrap_or(Color::from_rgb_u8(0, 0, 0))
        .into()
}

/// `#RRGGBB` or `#RRGGBBAA`, which is the only shape the token layer emits.
fn parse_color(raw: &str) -> Option<Color> {
    let hex = raw.trim().strip_prefix('#')?;
    let byte = |i: usize| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok();
    let (r, g, b) = (byte(0)?, byte(2)?, byte(4)?);
    let a = if hex.len() >= 8 { byte(6)? } else { 255 };
    Some(Color::from_argb_u8(a, r, g, b))
}

fn length(section: &Value, key: &str, fallback: f32) -> f32 {
    match section.get(key).and_then(|v| v.as_str()) {
        Some(raw) => parse_length(raw).unwrap_or(fallback),
        None => fallback,
    }
}

/// CSS lengths, in the two units the token layer uses: px, and rem at the 16 px
/// root the web client has.
fn parse_length(raw: &str) -> Option<f32> {
    let raw = raw.trim();
    if let Some(px) = raw.strip_suffix("px") {
        px.trim().parse::<f32>().ok()
    } else if let Some(rem) = raw.strip_suffix("rem") {
        rem.trim().parse::<f32>().ok().map(|v| v * 16.0)
    } else {
        None
    }
}

/// The Android app's rule, kept identical here: a family the client bundles is
/// used as named, Source Code Pro is served by the bundled mono, and anything else
/// falls back by the stack's generic tail. No font is ever fetched from the server.
fn family(stack: &str) -> &'static str {
    let lower = stack.to_ascii_lowercase();
    if lower.contains("space grotesk") {
        "Space Grotesk"
    } else if lower.contains("instrument sans") {
        "Instrument Sans"
    } else if lower.contains("alata") {
        "Alata"
    } else if lower.contains("ibm plex mono")
        || lower.contains("source code pro")
        || lower.contains("monospace")
    {
        "IBM Plex Mono"
    } else if lower.contains("sans-serif") {
        // Before the serif test, because "sans-serif" contains "serif" and a face
        // nobody bundled would otherwise be drawn in the serif.
        "Space Grotesk"
    } else if lower.contains("serif") {
        "Alata"
    } else {
        "Space Grotesk"
    }
}

fn designs_map(payload: &Value) -> Option<&serde_json::Map<String, Value>> {
    payload
        .get("designs")
        .and_then(|v| v.as_object())
        .or_else(|| payload.as_object())
}

pub fn apply(ui: &AppWindow, payload: &Value, settings: &Settings) {
    let theme = ui.global::<Theme>();
    let Some(designs) = designs_map(payload) else {
        return;
    };
    // A saved design the server no longer serves falls back to the first one it
    // does serve, rather than leaving the window with no tokens at all.
    let design = designs
        .get(&settings.design)
        .or_else(|| designs.values().next());
    let Some(design) = design else { return };

    let dark = match settings.theme.as_str() {
        "dark" => true,
        "light" => false,
        _ => theme.get_system_dark(),
    };
    let colors = design
        .get("colors")
        .and_then(|c| c.get(if dark { "dark" } else { "light" }))
        .cloned()
        .unwrap_or(Value::Null);

    theme.set_dark(dark);
    theme.set_design_id(SharedString::from(
        design
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or(&settings.design),
    ));
    theme.set_trove(design.get("sheet").and_then(|v| v.as_str()) == Some("trove"));

    theme.set_bg(color(&colors, "bg", "#FAFAF9"));
    theme.set_fg(color(&colors, "fg", "#1C1917"));
    // The fallback matches the web's ink token (web/src/tokens.css, --kf-muted). It used
    // to be #78716C, which is 4.40:1 on surface2 - under AA - so a payload without a
    // muted colour would have drawn labels a shade too light. #57534E is 6.99:1 there.
    theme.set_muted(color(&colors, "muted", "#57534E"));
    theme.set_line(color(&colors, "line", "#E7E5E4"));
    theme.set_surface(color(&colors, "surface", "#FFFFFF"));
    theme.set_surface2(color(&colors, "surface2", "#F5F5F4"));
    theme.set_surface3(color(&colors, "surface3", "#E7E5E4"));
    let accent: Brush = if settings.accent.is_empty() {
        color(&colors, "accent", "#1C1917")
    } else {
        parse_color(&settings.accent)
            .map(Brush::from)
            .unwrap_or_else(|| color(&colors, "accent", "#1C1917"))
    };
    theme.set_accent(accent.clone());
    theme.set_focus(if settings.accent.is_empty() {
        color(&colors, "focus", "#1C1917")
    } else {
        accent
    });
    theme.set_accent_fg(color(&colors, "accent_fg", "#FAFAF9"));
    theme.set_danger(color(&colors, "danger", "#B42318"));
    theme.set_success(color(&colors, "success", "#1B6B33"));
    theme.set_warning(color(&colors, "warning", "#8A5300"));

    if let Some(typography) = design.get("typography") {
        let stack = |key: &str| typography.get(key).and_then(|v| v.as_str()).unwrap_or("");
        theme.set_font_ui(SharedString::from(family(stack("ui"))));
        theme.set_font_display(SharedString::from(family(stack("display"))));
        theme.set_font_mono(SharedString::from(family(stack("mono"))));
        if let Some(scale) = typography.get("scale") {
            theme.set_fs_display(length(scale, "display", 36.0));
            theme.set_fs_headline(length(scale, "headline", 28.0));
            theme.set_fs_title(length(scale, "title", 18.0));
            theme.set_fs_body(length(scale, "body", 14.0));
            theme.set_fs_small(length(scale, "small", 12.0));
            theme.set_fs_label(length(scale, "label", 11.0));
        }
    }

    if let Some(radius) = design.get("radius") {
        theme.set_radius(length(radius, "base", 4.0));
        theme.set_radius_sm(length(radius, "sm", 2.0));
        theme.set_radius_lg(length(radius, "lg", 6.0));
    }
    if let Some(motion) = design.get("motion") {
        theme.set_dur_fast(length(motion, "fast", 120.0) as i32);
        theme.set_dur(length(motion, "base", 180.0) as i32);
    }
    if let Some(density) = design.get("density") {
        theme.set_row_height(length(density, "row", 44.0));
        theme.set_row_pad(length(density, "pad", 12.0));
    }
    // Compact density is the web's `[data-density="compact"]`: two tokens, not a
    // second layout.
    let compact = settings.density == "compact";
    theme.set_compact(compact);
    if compact {
        theme.set_row_height(36.0);
        theme.set_row_pad(8.0);
    }
    theme.set_reduce_motion(settings.reduced_motion == "reduce");
    theme.set_btn_height(if theme.get_trove() { 36.0 } else { 34.0 });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_lengths_parse_the_two_units_the_tokens_use() {
        assert_eq!(parse_length("44px"), Some(44.0));
        assert_eq!(parse_length("2.25rem"), Some(36.0));
        assert_eq!(parse_length("0.6875rem"), Some(11.0));
        assert_eq!(parse_length("4"), None);
    }

    #[test]
    fn colours_parse_from_the_hex_the_tokens_use() {
        assert_eq!(
            parse_color("#FAFAF9"),
            Some(Color::from_rgb_u8(0xFA, 0xFA, 0xF9))
        );
        assert_eq!(
            parse_color("#0C0A09"),
            Some(Color::from_rgb_u8(0x0C, 0x0A, 0x09))
        );
        assert_eq!(parse_color("nonsense"), None);
        assert_eq!(parse_color("#FFF"), None);
    }

    #[test]
    fn font_stacks_resolve_to_a_bundled_family() {
        assert_eq!(
            family("\"Alata\", \"Helvetica Neue\", Arial, sans-serif"),
            "Alata"
        );
        assert_eq!(
            family("\"Instrument Sans\", Arial, sans-serif"),
            "Instrument Sans"
        );
        assert_eq!(
            family("\"Source Code Pro\", ui-monospace, Menlo, monospace"),
            "IBM Plex Mono"
        );
        assert_eq!(family("ui-monospace, Menlo, monospace"), "IBM Plex Mono");
        assert_eq!(family("Georgia, serif"), "Alata");
        assert_eq!(family("Some New Face, sans-serif"), "Space Grotesk");
    }
}
