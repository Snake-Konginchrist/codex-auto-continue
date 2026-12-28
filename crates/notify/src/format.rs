//! 各推送服务的请求格式，根据地址自动判断。
//!
//! 每种格式都以该服务的官方文档为准，文档地址见 `docs/guides/notifications.md`。

use reqwest::Url;
use serde_json::{Map, Value, json};

/// 需要发送的请求。
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Push {
    pub url: String,
    pub body: Body,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Body {
    Json(Value),
    Form(Vec<(String, String)>),
    Text(String),
}

/// 根据地址选择格式。无法识别的服务使用 `title` 与 `body` 两个字段，Bark 也采用该格式。
pub(crate) fn push(address: &str, title: &str, detail: &str) -> Push {
    let line = if detail.is_empty() { title.to_owned() } else { format!("{title}\n{detail}") };
    // 标题与正文都是必填项的服务，在没有正文时重复标题。
    let content = if detail.is_empty() { title } else { detail };
    let plain = |body| Push { url: address.to_owned(), body };
    let Ok(url) = Url::parse(address) else {
        return plain(Body::Json(json!({ "title": title, "body": detail })));
    };
    let path = url.path();
    plain(match url.host_str().unwrap_or_default() {
        "open.feishu.cn" | "open.larksuite.com" => {
            Body::Json(json!({ "msg_type": "text", "content": { "text": line } }))
        }
        "qyapi.weixin.qq.com" | "oapi.dingtalk.com" => {
            Body::Json(json!({ "msgtype": "text", "text": { "content": line } }))
        }
        "hooks.slack.com" | "chat.googleapis.com" | "webexapis.com" => {
            Body::Json(json!({ "text": line }))
        }
        "discord.com" | "discordapp.com" => Body::Json(json!({ "content": line })),
        "api.telegram.org" => with_query(&url, &[("text", &line)]),
        "api.pushover.net" => with_query(&url, &[("title", title), ("message", content)]),
        "www.pushplus.plus" => with_query(&url, &[("title", title), ("content", content)]),
        "ntfy.sh" => Body::Text(line),
        "api2.pushdeer.com" => form(&[("text", title), ("desp", detail)]),
        "sctapi.ftqq.com" => form(&[("title", title), ("desp", detail)]),
        host if host.ends_with(".push.ft07.com") => form(&[("title", title), ("desp", detail)]),
        host if host.ends_with(".logic.azure.com") || host.ends_with(".api.powerplatform.com") => {
            teams_card(title, detail)
        }
        "wxpusher.zjiecode.com" => return wxpusher(&url, &line),
        // 以下两种服务由用户自行部署，只能根据路径判断。
        _ if path.contains("/hooks/") => Body::Json(json!({ "text": line })),
        _ if path.ends_with("/message") && url.query_pairs().any(|(key, _)| key == "token") => {
            Body::Json(json!({ "title": title, "message": content, "priority": 5 }))
        }
        _ => Body::Json(json!({ "title": title, "body": detail })),
    })
}

/// 把地址中的参数一并放入正文，例如 Telegram 的 `chat_id` 与 Pushover 的 `token`。
fn with_query(url: &Url, fields: &[(&str, &str)]) -> Body {
    let mut values: Map<String, Value> =
        url.query_pairs().map(|(key, value)| (key.into_owned(), value.into())).collect();
    values.extend(fields.iter().map(|(key, value)| ((*key).to_owned(), (*value).into())));
    Body::Json(Value::Object(values))
}

fn form(fields: &[(&str, &str)]) -> Body {
    Body::Form(fields.iter().map(|(key, value)| ((*key).into(), (*value).into())).collect())
}

/// Teams 的旧式 Webhook 已停用，现在由“工作流”应用接收自适应卡片。
fn teams_card(title: &str, detail: &str) -> Body {
    let mut blocks =
        vec![json!({ "type": "TextBlock", "text": title, "weight": "Bolder", "wrap": true })];
    if !detail.is_empty() {
        blocks.push(json!({ "type": "TextBlock", "text": detail, "wrap": true }));
    }
    Body::Json(json!({
        "type": "message",
        "attachments": [{
            "contentType": "application/vnd.microsoft.card.adaptive",
            "content": {
                "$schema": "http://adaptivecards.io/schemas/adaptive-card.json",
                "type": "AdaptiveCard",
                "version": "1.2",
                "body": blocks,
            },
        }],
    }))
}

/// 用户从手机复制的是带有令牌的示例链接，实际发送需要使用另一个接口。
fn wxpusher(url: &Url, line: &str) -> Push {
    let token = url
        .path_segments()
        .and_then(|mut parts| parts.find(|part| part.starts_with("SPT_")))
        .unwrap_or_default();
    Push {
        url: "https://wxpusher.zjiecode.com/api/send/message/simple-push".to_owned(),
        body: Body::Json(json!({ "spt": token, "content": line })),
    }
}

/// 部分服务出错时仍返回 200，只在内容中给出错误码。
pub(crate) fn rejection(response: &str) -> Option<String> {
    let value: Value = serde_json::from_str(response).ok()?;
    let number = |key: &str| value.get(key).and_then(Value::as_i64);
    let refused = value.get("ok") == Some(&Value::Bool(false))
        || number("errcode").is_some_and(|code| code != 0)
        // 表示成功的取值：飞书与 Server酱为 0，Bark 与 PushPlus 为 200，WxPusher 为 1000。
        || number("code").is_some_and(|code| !matches!(code, 0 | 200 | 1000));
    if !refused {
        return None;
    }
    let reason = ["errmsg", "msg", "message", "description"]
        .iter()
        .find_map(|key| value.get(*key).and_then(Value::as_str));
    Some(reason.unwrap_or("the service refused the message").to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn json_for(url: &str) -> Value {
        match push(url, "T", "D").body {
            Body::Json(value) => value,
            other => panic!("{url}: {other:?}"),
        }
    }

    #[test]
    fn chooses_the_format_from_the_address() {
        let text = json!({ "text": "T\nD" });
        for url in [
            "https://hooks.slack.com/services/T/B/X",
            "https://chat.googleapis.com/v1/spaces/A/messages?key=k&token=t",
            "https://webexapis.com/v1/webhooks/incoming/x",
            "https://mattermost.example.com/hooks/x",
        ] {
            assert_eq!(json_for(url), text, "{url}");
        }
        let feishu = json_for("https://open.feishu.cn/open-apis/bot/v2/hook/x");
        assert_eq!(feishu["content"]["text"], "T\nD");
        let dingtalk = json_for("https://oapi.dingtalk.com/robot/send?access_token=x");
        assert_eq!(dingtalk["text"]["content"], "T\nD");
        let teams = json_for("https://prod-1.westeurope.logic.azure.com:443/workflows/x");
        assert_eq!(teams["attachments"][0]["content"]["body"][1]["text"], "D");
        assert_eq!(json_for("https://api.day.app/key"), json!({ "title": "T", "body": "D" }));
        let gotify = json_for("https://push.example.com/message?token=x");
        assert_eq!(gotify, json!({ "title": "T", "message": "D", "priority": 5 }));
        // 不能只看地址中是否出现服务名称。
        assert_eq!(json_for("https://example.com/hooks.slack.com")["title"], "T");

        let ntfy = push("https://ntfy.sh/topic", "T", "D").body;
        assert_eq!(ntfy, Body::Text("T\nD".into()));
        let server = push("https://sctapi.ftqq.com/key.send", "T", "D").body;
        assert_eq!(server, form(&[("title", "T"), ("desp", "D")]));
    }

    #[test]
    fn moves_parameters_from_the_address_into_the_body() {
        let telegram = json_for("https://api.telegram.org/bot1:a/sendMessage?chat_id=%40news");
        assert_eq!(telegram, json!({ "chat_id": "@news", "text": "T\nD" }));
        let pushover = json_for("https://api.pushover.net/1/messages.json?token=a&user=b");
        assert_eq!(pushover, json!({ "token": "a", "user": "b", "title": "T", "message": "D" }));
        let wxpusher = push("https://wxpusher.zjiecode.com/api/send/message/SPT_x/Hello", "T", "");
        assert!(wxpusher.url.ends_with("/simple-push"));
        assert_eq!(wxpusher.body, Body::Json(json!({ "spt": "SPT_x", "content": "T" })));
    }

    #[test]
    fn finds_errors_hidden_in_successful_responses() {
        for accepted in [
            r#"{"code":0,"msg":"success"}"#,
            r#"{"code":200,"message":"success"}"#,
            r#"{"code":1000,"msg":"处理成功"}"#,
            r#"{"errcode":0,"errmsg":"ok"}"#,
            "ok",
        ] {
            assert_eq!(rejection(accepted), None, "{accepted}");
        }
        assert_eq!(rejection(r#"{"code":19024,"msg":"Key Words"}"#).unwrap(), "Key Words");
        assert_eq!(rejection(r#"{"errcode":310000,"errmsg":"keywords"}"#).unwrap(), "keywords");
    }
}
