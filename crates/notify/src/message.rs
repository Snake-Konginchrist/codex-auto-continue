//! 通知的文案。
//!
//! 界面可能没有打开，因此由后台服务自己提供各语言的文案，语言取自用户设置。

use std::collections::HashMap;
use std::sync::LazyLock;

use cac_domain::NoticeKind;
use serde::Deserialize;

const DEFAULT_LANGUAGE: &str = "en";

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Messages {
    recovered: String,
    needs_attention: String,
    gave_up: String,
    test: String,
}

/// 文件随程序一起编译，格式由测试保证。
static MESSAGES: LazyLock<HashMap<String, Messages>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../messages.json")).unwrap_or_default());

/// 取得对应语言的文案。`kind` 为空表示测试通知；不支持的语言使用英文。
pub(crate) fn text(language: &str, kind: Option<NoticeKind>) -> &'static str {
    let Some(messages) = MESSAGES.get(language).or_else(|| MESSAGES.get(DEFAULT_LANGUAGE)) else {
        return "Codex Auto Continue";
    };
    match kind {
        Some(NoticeKind::Recovered) => &messages.recovered,
        Some(NoticeKind::NeedsAttention) => &messages.needs_attention,
        Some(NoticeKind::GaveUp) => &messages.gave_up,
        None => &messages.test,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_is_complete_and_others_fall_back_to_english() {
        assert_eq!(MESSAGES.len(), 8);
        for language in MESSAGES.keys() {
            assert!(!text(language, None).is_empty());
        }
        assert_ne!(text("zh-CN", None), text("en", None));
        assert_eq!(text("xx", None), text("en", None));
    }
}
