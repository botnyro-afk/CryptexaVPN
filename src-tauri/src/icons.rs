// Fetches site icons (favicons) for the domains the user added, directly
// from the site itself - never from a third-party icon service - and keeps
// them in a small on-disk cache managed by the caller.

use std::time::Duration;

use base64::Engine;

const MAX_BYTES: usize = 512 * 1024;

/// Recognises the image formats a favicon can come in from its first bytes.
pub fn mime(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        Some("image/png")
    } else if bytes.starts_with(&[0x00, 0x00, 0x01, 0x00]) {
        Some("image/x-icon")
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        Some("image/jpeg")
    } else if bytes.starts_with(b"GIF8") {
        Some("image/gif")
    } else if bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        let head = String::from_utf8_lossy(&bytes[..bytes.len().min(256)]);
        head.contains("<svg").then_some("image/svg+xml")
    }
}

pub fn data_url(bytes: &[u8]) -> Option<String> {
    let mime = mime(bytes)?;
    Some(format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let index = lower.find(&format!("{name}="))?;
    let rest = &tag[index + name.len() + 1..];
    let quote = rest.chars().next()?;
    if quote == '"' || quote == '\'' {
        let end = rest[1..].find(quote)?;
        Some(rest[1..1 + end].to_string())
    } else {
        let end = rest.find(|c: char| c.is_whitespace() || c == '>').unwrap_or(rest.len());
        Some(rest[..end].to_string())
    }
}

/// `<link>` tags of an HTML page that point at an icon, in page order.
pub fn icon_links(html: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for tag in html.split('<') {
        let lower = tag.to_ascii_lowercase();
        if !lower.starts_with("link") || !lower.contains("icon") {
            continue;
        }
        if let Some(href) = attr(tag, "href") {
            if !href.is_empty() && !out.contains(&href) {
                out.push(href);
            }
        }
    }
    out.truncate(4);
    out
}

/// Turns the href of a link tag into an absolute https URL.
pub fn absolute(domain: &str, href: &str) -> Option<String> {
    let url = if href.starts_with("https://") || href.starts_with("http://") {
        href.to_string()
    } else if let Some(rest) = href.strip_prefix("//") {
        format!("https://{rest}")
    } else if href.starts_with('/') {
        format!("https://{domain}{href}")
    } else {
        format!("https://{domain}/{href}")
    };
    let parsed = reqwest::Url::parse(&url).ok()?;
    (parsed.scheme() == "https").then_some(url)
}

async fn get(client: &reqwest::Client, url: &str) -> Option<Vec<u8>> {
    let response = client.get(url).send().await.ok()?;
    if !response.status().is_success() {
        return None;
    }
    if response.content_length().is_some_and(|len| len as usize > MAX_BYTES) {
        return None;
    }
    let bytes = response.bytes().await.ok()?;
    if bytes.len() > MAX_BYTES || mime(&bytes).is_none() {
        return None;
    }
    Some(bytes.to_vec())
}

/// Best icon for a domain: the icon declared by its home page, then the
/// conventional paths.
pub async fn fetch(domain: &str) -> Option<Vec<u8>> {
    let client = reqwest::Client::builder().timeout(Duration::from_secs(8)).build().ok()?;
    let mut candidates = Vec::new();
    if let Ok(response) = client.get(format!("https://{domain}")).send().await {
        if response.status().is_success() {
            if let Ok(html) = response.text().await {
                for href in icon_links(&html) {
                    if let Some(url) = absolute(domain, &href) {
                        candidates.push(url);
                    }
                }
            }
        }
    }
    candidates.push(format!("https://{domain}/favicon.ico"));
    candidates.push(format!("https://{domain}/apple-touch-icon.png"));
    for url in candidates {
        if let Some(bytes) = get(&client, &url).await {
            return Some(bytes);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_image_types() {
        assert_eq!(mime(&[0x89, b'P', b'N', b'G', 0, 0]), Some("image/png"));
        assert_eq!(mime(&[0x00, 0x00, 0x01, 0x00, 0]), Some("image/x-icon"));
        assert_eq!(mime(b"<html>nope</html>"), None);
        assert_eq!(mime(b"<?xml version=\"1.0\"?><svg xmlns=\"http://www.w3.org/2000/svg\"/>"), Some("image/svg+xml"));
    }

    #[test]
    fn finds_icon_links() {
        let html = r#"<html><head><link rel="icon" href="/icon.png"><link rel="apple-touch-icon" href="https://cdn.example.com/a.png"><link rel="stylesheet" href="x.css"></head></html>"#;
        assert_eq!(icon_links(html), vec!["/icon.png".to_string(), "https://cdn.example.com/a.png".to_string()]);
    }

    #[test]
    fn resolves_relative_links() {
        assert_eq!(absolute("example.com", "/icon.png").as_deref(), Some("https://example.com/icon.png"));
        assert_eq!(absolute("example.com", "//cdn.example.com/i.ico").as_deref(), Some("https://cdn.example.com/i.ico"));
        assert_eq!(absolute("example.com", "http://plain.example.com/i.ico"), None);
    }
}
