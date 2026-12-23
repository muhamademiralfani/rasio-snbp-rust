pub mod admin;
pub mod alumni;
pub mod bandingkan;
pub mod home;
pub mod ptn;
pub mod rasionalisasi;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActiveTab {
    Home,
    Rasionalisasi,
    Ptn,
    Bandingkan,
    Alumni,
    Admin,
}

/// Sanitizes keyboard input so only digits (0-9) and at most one decimal dot are allowed.
/// Converts Indonesian comma (`,`) to `.`, limits to 2 decimal places, and clamps to `max_val`.
pub fn sanitize_decimal_input(raw: &str, max_val: f64) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut has_dot = false;
    let mut decimals = 0usize;

    for ch in raw.chars() {
        if ch.is_ascii_digit() {
            if has_dot {
                if decimals < 2 {
                    out.push(ch);
                    decimals += 1;
                }
            } else {
                // Avoid redundant leading zeros like "00"
                if out == "0" {
                    out.clear();
                }
                out.push(ch);
            }
        } else if (ch == '.' || ch == ',') && !has_dot {
            if out.is_empty() {
                out.push('0');
            }
            out.push('.');
            has_dot = true;
        }
    }

    if out.is_empty() {
        return out;
    }

    // Clamp if numeric value exceeds max_val
    let parse_str = out.trim_end_matches('.');
    if let Ok(val) = parse_str.parse::<f64>() {
        if val > max_val {
            return format_clean_float(max_val);
        }
    }

    out
}

/// Sanitizes keyboard input so only ASCII digits (0-9) are allowed, up to `max_len` characters.
pub fn sanitize_int_input(raw: &str, max_len: usize) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_digit())
        .take(max_len)
        .collect()
}

/// Parses a sanitized decimal string into an f64 clamped to [0.0, max_val].
pub fn parse_decimal_clamped(raw: &str, max_val: f64) -> Option<f64> {
    let cleaned = raw.trim().trim_end_matches('.');
    if cleaned.is_empty() {
        return None;
    }
    cleaned.parse::<f64>().ok().map(|v| v.clamp(0.0, max_val))
}

/// Formats a float cleanly (e.g. 90.0 -> "90", 90.5 -> "90.5", 91.25 -> "91.25").
pub fn format_clean_float(v: f64) -> String {
    let rounded = (v * 100.0).round() / 100.0;
    if (rounded - rounded.round()).abs() < 1e-9 {
        format!("{}", rounded.round() as i64)
    } else if ((rounded * 10.0) - (rounded * 10.0).round()).abs() < 1e-9 {
        format!("{rounded:.1}")
    } else {
        format!("{rounded:.2}")
    }
}
