# Notifications

[简体中文](notifications.zh-CN.md)

You are told about results, not about every step:

- a resumed session finished,
- a session needs your attention, for example because the sign-in expired,
- several attempts failed and no more will be made.

## On your computer

**System notifications** are on by default. Your system may ask for permission the first time. They show the
title of the session and never leave the computer.

## On your phone or in a chat

Paste an address into **Push address** in Settings, then choose **Send** next to the test notification. On
the command line:

```bash
codex-auto-continue config push_url "https://api.day.app/your-key"
codex-auto-continue test-notification
```

The service is recognized from the address, and the message is sent in the format of its official
documentation. **None of them has been tried with a real account yet**, so use the test and
[report](../../CONTRIBUTING.md) what does not work.

| Service                       | Address to paste                                                                               | Official documentation                                                                                                                                     |
| ----------------------------- | ---------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Bark                          | `https://api.day.app/<key>`                                                                    | [API V2](https://github.com/Finb/bark-server/blob/master/docs/API_V2.md)                                                                                   |
| Feishu, Lark                  | `https://open.feishu.cn/open-apis/bot/v2/hook/…`, `open.larksuite.com`                         | [Feishu](https://open.feishu.cn/document/client-docs/bot-v3/add-custom-bot), [Lark](https://open.larksuite.com/document/client-docs/bot-v3/add-custom-bot) |
| WeCom                         | `https://qyapi.weixin.qq.com/cgi-bin/webhook/send?key=…`                                       | [Message push](https://developer.work.weixin.qq.com/document/path/99110)                                                                                   |
| DingTalk                      | `https://oapi.dingtalk.com/robot/send?access_token=…`                                          | [Custom robot](https://open.dingtalk.com/document/orgapp/custom-robots-send-group-messages)                                                                |
| Telegram                      | `https://api.telegram.org/bot<token>/sendMessage?chat_id=<id>`                                 | [Bot API](https://core.telegram.org/bots/api)                                                                                                              |
| Slack                         | `https://hooks.slack.com/services/…`                                                           | [Incoming webhooks](https://docs.slack.dev/messaging/sending-messages-using-incoming-webhooks/)                                                            |
| Discord                       | `https://discord.com/api/webhooks/…`                                                           | [Webhooks](https://docs.discord.com/developers/resources/webhook)                                                                                          |
| Google Chat                   | `https://chat.googleapis.com/v1/spaces/…`                                                      | [Webhooks](https://developers.google.com/workspace/chat/quickstart/webhooks)                                                                               |
| Microsoft Teams               | The address of a webhook made in the **Workflows** app                                         | [Sending cards](https://learn.microsoft.com/en-us/microsoftteams/platform/webhooks-and-connectors/how-to/connectors-using)                                 |
| Webex                         | `https://webexapis.com/v1/webhooks/incoming/…`                                                 | [Incoming webhooks](https://apphub.webex.com/applications/incoming-webhooks-cisco-systems-38054-23307-75252)                                               |
| Mattermost                    | `https://<your server>/hooks/…`                                                                | [Incoming webhooks](https://developers.mattermost.com/integrate/webhooks/incoming/)                                                                        |
| ntfy                          | `https://ntfy.sh/<topic>`; other servers are not recognized                                    | [Publishing](https://docs.ntfy.sh/publish/)                                                                                                                |
| Gotify                        | `https://<your server>/message?token=<app token>`                                              | [Push messages](https://gotify.net/docs/pushmsg)                                                                                                           |
| Pushover                      | `https://api.pushover.net/1/messages.json?token=<app>&user=<user>`                             | [API](https://pushover.net/api)                                                                                                                            |
| PushPlus                      | `https://www.pushplus.plus/send?token=<token>`                                                 | [API](https://www.pushplus.plus/doc/guide/api.html)                                                                                                        |
| PushDeer                      | `https://api2.pushdeer.com/message/push?pushkey=<key>`                                         | [Readme](https://github.com/easychen/pushdeer)                                                                                                             |
| ServerChan Turbo, ServerChan³ | `https://sctapi.ftqq.com/<key>.send`, `https://<uid>.push.ft07.com/send/<key>.send`            | [Turbo](https://sct.ftqq.com/), [ServerChan³](https://doc.sc3.ft07.com/serverchan3/server/api)                                                             |
| WxPusher                      | The SPT link copied from its app: `https://wxpusher.zjiecode.com/api/send/message/SPT_…/Hello` | [SPT](https://wxpusher.zjiecode.com/docs/spt.html)                                                                                                         |
| Anything else                 | Your own address                                                                               | Receives a `POST` with JSON: `{"title": "…", "body": "…"}`                                                                                                 |

- Bots of Feishu, Lark and DingTalk can require a keyword. Use `Codex`: every message contains it.
- Signed requests, an option of the same bots, are not supported. Choose the keyword instead.

## What is sent

A push contains the result and the name of the project folder, such as "Codex finished the resumed session"
and "storefront". The title and the contents of a session are never sent, because a title is often the
beginning of your first message.

The address usually contains a secret: anyone who has it can send you messages. It is kept in `config.toml`,
which only your user account can read, and it is never written to the log. Clear the setting to stop
sending.
