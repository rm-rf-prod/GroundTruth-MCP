//! `src/services/content-guards.ts`: quality gates for fetched content. They live in gt-net (the fetch layer
//! needs them too, proven there against 624 cases of the original); this module is the same surface.

pub use gt_net::content_guards::{
    Garbage, is_cloudflare_challenge, is_empty_spa_shell, is_error_page, is_garbage_content,
    is_html_blob, is_login_wall, is_marketing_page, is_rate_limit_page,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_barrel_reaches_every_guard() {
        assert_eq!(is_garbage_content("").reason, "empty SPA shell");
        assert!(is_error_page("# 404\n\nPage not found"));
        assert!(is_login_wall("Sign in to continue"));
        assert!(is_cloudflare_challenge("Just a moment..."));
        assert!(is_rate_limit_page("Too many requests"));
        assert!(!is_marketing_page("short"));
        assert!(!is_html_blob("short"));
        assert!(is_empty_spa_shell("<div id=\"root\"></div>"));
        assert!(
            !is_garbage_content(&format!("# Docs\n{}\n```js\nx\n```", "text ".repeat(100))).garbage
        );
    }
}
