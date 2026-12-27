<div align="center">

<img src="site/monstre.svg" alt="" width="190">

# Jargonoth

**它吞下行话，你终于跟得上了。**

[Français](README.md) | [English](README.en.md) | [Español](README.es.md) | [Deutsch](README.de.md) | [Português](README.pt-BR.md) | 简体中文

[Grégory Babonaux 的项目](https://www.babonaux.com)

</div>

会议、YouTube 视频、播客：Jargonoth 会听取电脑播放的声音，并实时解释你没听懂的词。求职面试时，它会提示你怎么回答。

> [!NOTE]
> 目前 Jargonoth 只能听懂法语和英语，并用这两种语言解释；菜单也只有这两种语言。欢迎帮助它学会你的语言。

<div align="center"><img src="site/media/demo-en.gif" alt="它吞下行话，你终于跟得上了。" width="825"></div>

## 它的三片猎场

- **你的会议**：技术会、高管会、客户电话：它解释术语，并建议一个可以提的问题。
- **你的视频和播客**：YouTube、网课、讲座：电脑播放的都行。解释最后会给一个具体例子。
- **你的求职面试**：把简历和招聘启事交给它。面试官一提问，它就显示一段可以直接说的回答，或者只给要点。

## 潜伏在屏幕一角

<img src="site/media/overlay.png" alt="Jargonoth 的小窗口（法语界面）：两条解释，附有可以提的问题和已做的决定。" width="400" align="right">

**点一下，就有解释**：没听懂？它会解释刚才说的内容、为什么重要，以及你可以提的问题。在我们的测试中约需 2 秒。

**也可以让它自己捕猎**：它会在对话中自动发现行话，不用你点击。

**你懂的，它会吐出来**：告诉它你熟悉什么，它只解释其余的。点一下“我已经知道”，就能加入清单。

<br clear="right">

## 会后，它全部还给你

每次记录都保存在历史中：每条解释的时间、触发它的那句话，以及听到的全部内容。如果是 YouTube 视频，点击一下即可回到对应片段。通过 MCP 连接 Claude 或 Codex，即可让它们总结会议或找出某项决定。此功能默认关闭：它们读取的内容会发送给它们。

<img src="site/media/historique.png" alt="历史页面（法语界面）：逐条回看一次记录中的解释。" width="825">

## 你的话去了哪里

| | |
|---|---|
| **声音** | 留在你的电脑上，并在本机转成文字。你也可以选择在线转写，对电脑的负担更小。 |
| **文字** | 发送给你选择的 AI：Claude、Codex 或 OpenRouter。自动模式下，几乎是整段对话。面试时，文字和你的个人资料会发送给 Claude；如果你有 OpenRouter 密钥，也会同时发送给 OpenRouter，显示最先返回的回答。 |
| **保密会议** | 不保存任何内容，也不经过 OpenRouter。文字仍会发送给 Claude；经你允许，也可以发送给 Codex。 |
| **其他与会者** | 他们不知道它在听。请告诉他们：在一些国家，这是法律要求。 |

## 三步召唤它

1. **安装**：无需管理员权限。安装程序没有数字签名，Windows 会显示警告。 [下载 Windows 版](https://github.com/GregoryBabonaux/jargonoth/releases/latest)
2. **让它长大**：首次启动时，点一下即可安装转写组件：有 NVIDIA 显卡需 1.3 GB，没有则需 0.6 GB。
3. **给它一个大脑**：已安装并登录你账号的 Claude Code 或 Codex，或者一个 OpenRouter 密钥。面试功能需要 Claude Code。

## 它的弱点

- 目前只能听法语和英语，并用这两种语言解释；菜单也只有这两种语言。
- 在 Mac 上可以编译，测试也能通过，但还没有人实际试用过。
- 没有 NVIDIA 显卡时，本机转写会很慢。
- 它听的是电脑的声音，不是你的麦克风：你自己说的话它听不到。
- 和所有 AI 一样，它可能出错。做决定前请先核实。
- 有些招聘方禁止在面试中使用这类帮助，请自行判断。

## 从源码运行

需要稳定版 Rust 和 Visual Studio Build Tools。

```bash
git clone https://github.com/GregoryBabonaux/jargonoth
cd jargonoth
cargo run --release
```

设置、快捷键、命令行和测量数据见[指南（法语）](docs/guide.md)。

## 参与贡献

最需要的帮助：在 Mac 上试用，以及教它学会另一种语言。较大的改动请先提 issue。

## MIT

MIT 许可证。独立项目，与 Anthropic、OpenAI、OpenRouter 均无关联。 [LICENSE](LICENSE)
