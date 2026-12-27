//! Official MirageLink Privacy Plugin: `clipboard_guard`
//!
//! Zero-dependency real-time clipboard sanitizer for MirageLink cross-device sync:
//! Automatically detects and redacts sensitive secrets before text crosses devices
//! or appears during screen-sharing / AI Agent demos:
//! - API tokens & secrets (`sk-...`, `ghp_...`, `github_pat_...`, `AKIA...`, `Bearer <token>`)
//! - PEM private key blocks (`-----BEGIN ... PRIVATE KEY-----`)
//! - Mainland China mobile numbers (`1[3-9]xxxxxxxxx` -> `138****1234`)
//! - 18-digit Resident ID numbers (`110101********123X`)
//!
//! Emits a concise audit entry via `mirage:host/v1::ml_log` whenever redaction occurs.

pub use mlplug_sdk::{ml_alloc, ml_dealloc};

use mlplug_sdk::{decode_event, encode_event, host_log, return_bytes, slice_from_raw};

pub fn sanitize_clipboard(text: &str) -> (String, usize) {
    let mut redactions = 0usize;

    // 1. Redact entire PEM private key block if present
    if text.contains("PRIVATE KEY-----") {
        redactions += 1;
        return ("[已拦截私钥片段 · Clipboard Guard]".to_owned(), redactions);
    }

    // 2. Token-level scan preserving whitespace & punctuation
    let mut out = String::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        // Detect "Bearer <token>"
        if bytes[i..].starts_with(b"Bearer ") || bytes[i..].starts_with(b"bearer ") {
            out.push_str(&text[i..i + 7]);
            i += 7;
            let start = i;
            while i < bytes.len() && is_token_char(bytes[i]) {
                i += 1;
            }
            if i - start >= 12 {
                out.push_str(&text[start..start + 4]);
                out.push_str("****");
                redactions += 1;
            } else {
                out.push_str(&text[start..i]);
            }
            continue;
        }

        if is_token_char(bytes[i]) {
            let start = i;
            while i < bytes.len() && is_token_char(bytes[i]) {
                i += 1;
            }
            let tok = &text[start..i];
            if let Some(masked) = redact_token(tok) {
                out.push_str(&masked);
                redactions += 1;
            } else {
                out.push_str(tok);
            }
        } else {
            let ch = text[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }

    (out, redactions)
}

fn is_token_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.')
}

fn redact_token(tok: &str) -> Option<String> {
    // Cloud / LLM / GitHub API keys
    let secret_prefixes = [
        "sk-",
        "sk_",
        "ghp_",
        "gho_",
        "github_pat_",
        "AKIA",
        "AIza",
        "xoxb-",
        "xoxp-",
    ];
    for prefix in secret_prefixes {
        if tok.starts_with(prefix) && tok.len() >= prefix.len() + 12 {
            let tail = &tok[tok.len() - 4..];
            return Some(format!("{prefix}****{tail}"));
        }
    }

    // JWT (3 dot-separated base64url segments, >= 48 chars)
    if tok.len() >= 48 && tok.starts_with("eyJ") && tok.matches('.').count() == 2 {
        return Some("eyJ****.****.****".to_owned());
    }

    // Mainland China 11-digit mobile number
    if tok.len() == 11 && tok.as_bytes()[0] == b'1'
        && (b'3'..=b'9').contains(&tok.as_bytes()[1])
        && tok.bytes().all(|b| b.is_ascii_digit())
    {
        return Some(format!("{}****{}", &tok[0..3], &tok[7..11]));
    }

    // 18-digit Mainland China ID number
    if tok.len() == 18
        && tok.bytes().take(17).all(|b| b.is_ascii_digit())
        && matches!(tok.as_bytes()[17], b'0'..=b'9' | b'X' | b'x')
    {
        return Some(format!("{}********{}", &tok[0..6], &tok[14..18]));
    }

    None
}

#[no_mangle]
pub extern "C" fn ml_on_event(ptr: i32, len: i32) -> i64 {
    let input = unsafe { slice_from_raw(ptr, len) };
    let Some((channel, pts_us, body)) = decode_event(input) else {
        return 0;
    };
    if channel != "clipboard" {
        return 0;
    }
    let Ok(text) = core::str::from_utf8(body) else {
        return 0;
    };
    let (sanitized, count) = sanitize_clipboard(text);
    if count == 0 {
        return 0; // Fast pass-through when nothing sensitive matched
    }
    host_log(&format!("clipboard_guard: redacted {count} sensitive token(s)"));
    let encoded = encode_event(channel, pts_us, sanitized.as_bytes());
    return_bytes(&encoded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_api_keys_phones_ids_and_private_keys() {
        let (out, n) = sanitize_clipboard("联系 13812345678，token=sk-proj1234567890abcd");
        assert_eq!(n, 2);
        assert_eq!(out, "联系 138****5678，token=sk-****abcd");

        let (out2, n2) = sanitize_clipboard("Authorization: Bearer eyJhbGciOiJIUzI1NiJ9.payload.sig");
        assert_eq!(n2, 1);
        assert!(out2.contains("Bearer eyJh****"));

        let (out3, n3) = sanitize_clipboard("-----BEGIN OPENSSH PRIVATE KEY-----\nabc");
        assert_eq!(n3, 1);
        assert!(out3.contains("已拦截私钥片段"));

        let (plain, n4) = sanitize_clipboard("普通聊天文本：今晚八点开会");
        assert_eq!(n4, 0);
        assert_eq!(plain, "普通聊天文本：今晚八点开会");
    }
}
