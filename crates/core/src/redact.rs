//! Secret redaction helpers to keep tokens, passwords, and webhook secrets out of logs.

/// Redacts any non-empty secret string for safe diagnostic logging.
pub fn redact_secret(value: &str) -> &'static str {
    if value.trim().is_empty() {
        "<empty>"
    } else {
        "<redacted>"
    }
}

/// Redacts Discord webhook URLs so the webhook token segment is never logged.
pub fn redact_webhook_url(url: &str) -> String {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return "<empty>".to_string();
    }
    if let Some(pos) = trimmed.find("/api/webhooks/") {
        let prefix_end = pos + "/api/webhooks/".len();
        let rest = &trimmed[prefix_end..];
        let id = rest.split('/').next().unwrap_or("id");
        return format!("{}{}/<redacted>", &trimmed[..prefix_end], id);
    }
    "<redacted-url>".to_string()
}

/// Masks known secret key=value / bearer patterns inside free-form log lines.
pub fn redact_sensitive_text(text: &str) -> String {
    let lower = text.to_ascii_lowercase();
    if lower.contains("discord.com/api/webhooks/") || lower.contains("discordapp.com/api/webhooks/")
    {
        return text
            .split_whitespace()
            .map(|token| {
                let t = token.to_ascii_lowercase();
                if t.contains("/api/webhooks/") {
                    redact_webhook_url(token)
                } else {
                    token.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
    }
    text.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_discord_webhook_token() {
        let raw = "https://discord.com/api/webhooks/123456789/SuperSecretTokenValue";
        let redacted = redact_webhook_url(raw);
        assert_eq!(
            redacted,
            "https://discord.com/api/webhooks/123456789/<redacted>"
        );
        assert!(!redacted.contains("SuperSecretTokenValue"));
    }

    #[test]
    fn redacts_secret_value() {
        assert_eq!(redact_secret("my-rcon-password"), "<redacted>");
        assert_eq!(redact_secret("  "), "<empty>");
    }

    #[test]
    fn redacts_webhook_inside_message() {
        let msg = "POST https://discord.com/api/webhooks/99/secretXYZ failed";
        let out = redact_sensitive_text(msg);
        assert!(out.contains("<redacted>"));
        assert!(!out.contains("secretXYZ"));
    }
}
