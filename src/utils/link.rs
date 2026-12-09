use std::str::FromStr;

use http_link::parse_link_header;
use reqwest::Url;

use crate::error;

pub fn parse_link(link: &str, base: &str) -> String {
    // Some registries (e.g. Gitea) don't wrap the URL in angle brackets
    let link = match link.split_once(';') {
        Some((url, params)) if !url.starts_with('<') => format!("<{}>;{}", url, params),
        _ => link.to_string(),
    };
    match parse_link_header(&link, &Url::from_str(base).unwrap()) {
        Ok(l) => l[0].target.to_string(),
        Err(e) => error!("Failed to parse link! {}", e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link() {
        let base = "https://registry.example.com/v2/library/alpine/tags/list";
        assert_eq!(
            parse_link(
                "</v2/library/alpine/tags/list?n=50&last=3.7>; rel=\"next\"",
                base
            ),
            "https://registry.example.com/v2/library/alpine/tags/list?n=50&last=3.7"
        );
        assert_eq!(
            parse_link(
                "https://docker.gitea.com/v2/gitea/tags/list?n=50&last=1.11.0; rel=next",
                base
            ),
            "https://docker.gitea.com/v2/gitea/tags/list?n=50&last=1.11.0"
        );
    }
}
