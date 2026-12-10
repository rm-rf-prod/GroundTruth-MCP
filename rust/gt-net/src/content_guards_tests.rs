use crate::content_guards::{
    is_cloudflare_challenge, is_empty_spa_shell, is_error_page, is_garbage_content, is_html_blob,
    is_login_wall, is_marketing_page, is_rate_limit_page,
};
use gt_core::s16;
use serde_json::Value;

fn parse(text: &str) -> Vec<Value> {
    serde_json::from_str(text).unwrap_or_default()
}

#[test]
fn every_guard_matches_the_original_on_the_corpus() {
    let cache = parse(include_str!("../tests/data/gt-cache-expected.json"));
    let cases = parse(include_str!("../tests/data/guards-expected.json"));
    assert!(cases.len() > 600);
    let mut trues = [0usize; 8];
    for (index, case) in cases.iter().enumerate() {
        let text = match case["text"].as_str() {
            Some(text) => text.to_string(),
            None => {
                let data = cache[case["src"].as_u64().unwrap_or(0) as usize]["data"]
                    .as_str()
                    .unwrap_or("");
                match case["n"].as_u64() {
                    Some(n) => s16::string(s16::head(&s16::u(data), n as usize)),
                    None => data.to_string(),
                }
            }
        };
        let garbage = is_garbage_content(&text);
        let got = [
            is_html_blob(&text),
            is_error_page(&text),
            is_login_wall(&text),
            is_cloudflare_challenge(&text),
            is_rate_limit_page(&text),
            is_marketing_page(&text),
            is_empty_spa_shell(&text),
            garbage.garbage,
        ];
        let want = case["r"].as_array().map(Vec::as_slice).unwrap_or_default();
        for (i, flag) in got.iter().enumerate() {
            assert_eq!(
                Some(*flag),
                want[i].as_bool(),
                "case {index} guard {i}: {:?}",
                text.chars().take(80).collect::<String>()
            );
            trues[i] += usize::from(*flag);
        }
        assert_eq!(
            Some(garbage.reason),
            want[7 + 1].as_str(),
            "case {index} reason"
        );
    }
    assert!(
        trues.iter().all(|n| *n > 0),
        "every guard fires somewhere in the corpus: {trues:?}"
    );
}

#[test]
fn clean_documentation_is_not_garbage() {
    let docs = format!(
        "# Guide\n\n{}\n```js\nconst a = 1;\n```\n",
        "A real paragraph about the thing. ".repeat(60)
    );
    assert!(!is_garbage_content(&docs).garbage);
    assert_eq!(is_garbage_content("").reason, "empty SPA shell");
}
