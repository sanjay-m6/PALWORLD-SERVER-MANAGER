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

/// Masks known secret key=value / bearer / webhook patterns inside free-form log lines.
pub fn redact_sensitive_text(text: &str) -> String {
    let mut out = Vec::new();
    let mut redact_next = false;

    for token in text.split_whitespace() {
        let lower = token.to_ascii_lowercase();

        if redact_next {
            out.push("<redacted>".to_string());
            redact_next = false;
            continue;
        }

        if lower.contains("discord.com/api/webhooks/")
            || lower.contains("discordapp.com/api/webhooks/")
        {
            out.push(redact_webhook_url(token));
            continue;
        }

        if lower == "bearer" {
            out.push(token.to_string());
            redact_next = true;
            continue;
        }

        if let Some(masked) = redact_key_value_token(token) {
            out.push(masked);
        } else {
            out.push(token.to_string());
        }
    }

    out.join(" ")
}

fn redact_key_value_token(token: &str) -> Option<String> {
    let sep_idx = token.find('=').or_else(|| token.find(':'))?;
    let (key, rest) = token.split_at(sep_idx);
    let sep = &rest[..1];
    let val = &rest[1..];
    if val.is_empty() {
        return None;
    }
    let key_lower = key
        .trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '-')
        .to_ascii_lowercase();
    let sensitive = matches!(
        key_lower.as_str(),
        "password"
            | "admin_password"
            | "server_password"
            | "rcon_password"
            | "token"
            | "bot_token"
            | "discord_bot_token"
            | "api_key"
            | "nexus_api_key"
            | "curseforge_api_key"
            | "secret"
            | "webhook_url"
            | "discord_webhook_url"
    );
    if !sensitive {
        return None;
    }
    let trailing = if val.ends_with(',') {
        ","
    } else if val.ends_with(';') {
        ";"
    } else if val.ends_with(')') {
        ")"
    } else {
        ""
    };
    Some(format!("{key}{sep}<redacted>{trailing}"))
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

    #[test]
    fn redacts_bearer_and_secret_assignments() {
        let msg = "Authorization: Bearer abc123def admin_password=hunter2 api_key:xyz987, db=/safe/palworld_manager.db";
        let out = redact_sensitive_text(msg);
        assert!(!out.contains("abc123def"));
        assert!(!out.contains("hunter2"));
        assert!(!out.contains("xyz987"));
        assert!(out.contains("db=/safe/palworld_manager.db"));
    }
}
