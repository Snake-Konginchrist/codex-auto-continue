# 通知

[English](notifications.md)

只通知结果，不会每一步都打扰你：

- 恢复的会话已执行完毕；
- 有会话需要你处理，例如登录失效；
- 多次尝试后仍然失败，不再继续尝试。

## 在电脑上

**系统通知**默认开启，首次使用时系统可能会请求授权。通知中会显示会话标题，这些内容不会离开你的电脑。

## 在手机或聊天软件中

在设置中把地址粘贴到**推送地址**，然后点击测试通知旁的**发送**。命令行的写法是：

```bash
codex-auto-continue config push_url "https://api.day.app/你的密钥"
codex-auto-continue test-notification
```

程序会根据地址识别服务，并按其官方文档规定的格式发送。**目前还没有用真实账号试过任何一种**，请先发送测试通知；
如有问题，欢迎[反馈](../../CONTRIBUTING.zh-CN.md)。

| 服务                      | 需要粘贴的地址                                                                            | 官方文档                                                                                                                                                 |
| ------------------------- | ----------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Bark                      | `https://api.day.app/<密钥>`                                                              | [API V2](https://github.com/Finb/bark-server/blob/master/docs/API_V2.md)                                                                                 |
| 飞书、Lark                | `https://open.feishu.cn/open-apis/bot/v2/hook/…`，或 `open.larksuite.com`                 | [飞书](https://open.feishu.cn/document/client-docs/bot-v3/add-custom-bot)、[Lark](https://open.larksuite.com/document/client-docs/bot-v3/add-custom-bot) |
| 企业微信                  | `https://qyapi.weixin.qq.com/cgi-bin/webhook/send?key=…`                                  | [消息推送](https://developer.work.weixin.qq.com/document/path/99110)                                                                                     |
| 钉钉                      | `https://oapi.dingtalk.com/robot/send?access_token=…`                                     | [自定义机器人](https://open.dingtalk.com/document/orgapp/custom-robots-send-group-messages)                                                              |
| Telegram                  | `https://api.telegram.org/bot<令牌>/sendMessage?chat_id=<编号>`                           | [Bot API](https://core.telegram.org/bots/api)                                                                                                            |
| Slack                     | `https://hooks.slack.com/services/…`                                                      | [Incoming webhooks](https://docs.slack.dev/messaging/sending-messages-using-incoming-webhooks/)                                                          |
| Discord                   | `https://discord.com/api/webhooks/…`                                                      | [Webhooks](https://docs.discord.com/developers/resources/webhook)                                                                                        |
| Google Chat               | `https://chat.googleapis.com/v1/spaces/…`                                                 | [Webhooks](https://developers.google.com/workspace/chat/quickstart/webhooks)                                                                             |
| Microsoft Teams           | 在 **Workflows（工作流）** 应用中创建的 Webhook 地址                                      | [发送卡片](https://learn.microsoft.com/en-us/microsoftteams/platform/webhooks-and-connectors/how-to/connectors-using)                                    |
| Webex                     | `https://webexapis.com/v1/webhooks/incoming/…`                                            | [Incoming webhooks](https://apphub.webex.com/applications/incoming-webhooks-cisco-systems-38054-23307-75252)                                             |
| Mattermost                | `https://<你的服务器>/hooks/…`                                                            | [Incoming webhooks](https://developers.mattermost.com/integrate/webhooks/incoming/)                                                                      |
| ntfy                      | `https://ntfy.sh/<主题>`，无法识别自行部署的服务器                                        | [Publishing](https://docs.ntfy.sh/publish/)                                                                                                              |
| Gotify                    | `https://<你的服务器>/message?token=<应用令牌>`                                           | [Push messages](https://gotify.net/docs/pushmsg)                                                                                                         |
| Pushover                  | `https://api.pushover.net/1/messages.json?token=<应用>&user=<用户>`                       | [API](https://pushover.net/api)                                                                                                                          |
| PushPlus                  | `https://www.pushplus.plus/send?token=<令牌>`                                             | [发送消息接口](https://www.pushplus.plus/doc/guide/api.html)                                                                                             |
| PushDeer                  | `https://api2.pushdeer.com/message/push?pushkey=<密钥>`                                   | [说明](https://github.com/easychen/pushdeer)                                                                                                             |
| Server酱 Turbo、Server酱³ | `https://sctapi.ftqq.com/<密钥>.send`、`https://<uid>.push.ft07.com/send/<密钥>.send`     | [Turbo](https://sct.ftqq.com/)、[Server酱³](https://doc.sc3.ft07.com/serverchan3/server/api)                                                             |
| WxPusher                  | 从它的应用中复制的 SPT 链接：`https://wxpusher.zjiecode.com/api/send/message/SPT_…/Hello` | [SPT](https://wxpusher.zjiecode.com/docs/spt.html)                                                                                                       |
| 其他服务                  | 你自己的地址                                                                              | 以 `POST` 接收 JSON：`{"title": "…", "body": "…"}`                                                                                                       |

- 飞书、Lark 和钉钉的机器人可以要求消息包含关键词，请设为 `Codex`，每条消息都包含它。
- 不支持这些机器人的签名校验（加签），请改用关键词。

## 会发送什么

推送只包含结果和项目文件夹的名称，例如“Codex 会话已恢复并执行完毕”和“storefront”。会话的标题和内容绝不会发送，
因为标题往往就是你第一条消息的开头。

地址中通常含有密钥，任何得到它的人都能给你发消息。它保存在只有你的系统账户可以读取的 `config.toml` 中，也不会写入日志。
清空该设置即可停止推送。
