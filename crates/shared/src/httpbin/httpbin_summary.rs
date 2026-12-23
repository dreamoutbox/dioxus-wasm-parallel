use std::fmt::Write;

use serde_json::Value;

use crate::httpbin::HttpbinResult;

const FNV_OFFSET_BASIS: u64 = 0xCBF2_9CE4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01B3;
const MAX_PREVIEW_CHARS: usize = 400;
const HEX_PREVIEW_BYTES: usize = 32;

/// Computes the deterministic 64-bit FNV-1a checksum over `bytes`.
#[must_use]
pub fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash = FNV_OFFSET_BASIS;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

/// Builds an [`HttpbinResult`] from raw response bytes without mutating or dropping non-UTF-8 data.
#[must_use]
pub fn build_httpbin_result(url: String, status: u16, body: &[u8]) -> HttpbinResult {
    let fnv1a_checksum = fnv1a_64(body);
    let origin = extract_origin(body);
    let preview = format_preview(body);

    HttpbinResult {
        url,
        status,
        body_bytes: body.len(),
        fnv1a_checksum,
        origin,
        preview,
    }
}

fn extract_origin(body: &[u8]) -> Option<String> {
    let parsed: Value = serde_json::from_slice(body).ok()?;
    parsed.get("origin")?.as_str().map(str::to_owned)
}

fn format_preview(body: &[u8]) -> String {
    if let Ok(text) = std::str::from_utf8(body) {
        return truncate_chars(text, MAX_PREVIEW_CHARS);
    }

    let shown = body.len().min(HEX_PREVIEW_BYTES);
    let mut output = String::with_capacity(shown * 3 + 32);
    // Writing into a String is infallible.
    let _ = write!(output, "binary payload ({} bytes): ", body.len());
    for (index, byte) in body.iter().take(shown).enumerate() {
        if index > 0 {
            output.push(' ');
        }
        // Writing into a String is infallible.
        let _ = write!(output, "{byte:02x}");
    }
    if body.len() > shown {
        output.push_str(" ...");
    }
    output
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    let mut chars = text.chars();
    let prefix: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{prefix}...")
    } else {
        prefix
    }
}
