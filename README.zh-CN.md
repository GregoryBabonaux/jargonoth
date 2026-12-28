<div align="center">

<img src="site/monstre.svg" alt="" width="190">

# Jargonoth

**它吞下行话，你终于跟得上了。**

[Français](README.md) | [English](README.en.md) | [Español](README.es.md) | [Deutsch](README.de.md) | [Português](README.pt-BR.md) | 简体中文

[www.jargonoth.com](https://www.jargonoth.com/?lang=zh) | [Grégory Babonaux 的项目](https://www.babonaux.com)

</div>

会议、YouTube 视频、播客：Jargonoth 会听取电脑播放的声音，并实时解释你没听懂的词。轮到你发言？它会解释给全场听众看。求职面试时，它会提示你怎么回答。之后，你还可以问 Claude 或 Codex 当时说了什么。

> [!NOTE]
> 目前 Jargonoth 只能听懂法语和英语，并用这两种语言解释；菜单也只有这两种语言。欢迎帮助它学会你的语言。

<div align="center"><img src="site/media/demo-en.gif" alt="它吞下行话，你终于跟得上了。" width="825"></div>

<div align="center">

**[▶ 75 秒认识这只怪物](https://www.jargonoth.com/?lang=zh#film)**<br>视频配有音乐，没有旁白：说明文字（英语）都在画面上。

</div>

## 它肚子里有什么

- **内置 MCP 服务器**：Claude 和 Codex 可以读取你的会议、视频，你愿意的话还有面试。想找一项决定、要一份总结或复习笔记？它们会在它听过的所有内容里查找。
- **解释给全场看**：你在演讲或主持会议：屏幕上的横幅会解释术语，所有人都看得到。
- **实时解释**：这个词是什么、为什么重要、可以问什么。我们测试时大约 2 秒。
- **自动捕猎**：无需点击，它自己找出你不懂的术语。
- **找回那一段**：点击一下，YouTube 视频就从那句话之前重新播放。
- **声音留在本地**：全部在你的电脑上转写，免费。
- **陪你一起面试**：问题一出，它就根据你的简历给出回答或小抄。
- **免费，代码也公开**：开源，MIT 许可证。可使用你的 Claude 或 ChatGPT 订阅。

## 肚子里有个 MCP 服务器

Jargonoth 同时也是一个 MCP 服务器。接上 Claude 或 Codex，它们就能搜索、阅读并对照你的所有记录，即使它的窗口已关闭。

```bash
claude mcp add --scope user jargonoth -- "…\jargonoth.exe" mcp
```

只需一行命令，只需一次。应用会为每个程序给出可直接复制的准确命令。 已在 Claude Code 和 Codex 上测试。任何支持本地 MCP 服务器的程序都可以接入。

> **被重复扣款的客户，我们最后怎么决定的？**<br>
> 周二，第 4 分 12 秒：幂等性排在换新标志之后。没有人提到退款。
>
> **哪个视频讲过脱水收缩？**<br>
> 《博士级煎蛋卷》，第 12 分 35 秒。这是该片段的链接。
>
> **根据那个 Kubernetes 视频给我做份复习笔记。**<br>
> 五个概念，都标了时间：pod、ingress、rollout、sidecar、probe。先从 pod 开始？

*虚构示例*

### 五个工具，全部只读

| | |
|---|---|
| `list_listenings` | 你的所有记录：日期、标题和解释过的术语 |
| `search_listenings` | 某个话题出现过的所有片段 |
| `read_listening` | 完整的一次记录：说了什么、解释了什么、在第几分钟 |
| `list_interviews` | 你的个人资料、简历和招聘启事（如果你愿意共享） |
| `read_interview_document` | 其中一份文档的全文 |

- **默认关闭**：由你决定开放会议和视频，还是全部开放（包括面试）。
- **它们读取的内容会发送给它们**：其他与会者说的话也包括在内。机密会议从不记录，因此它们读不到。

## 全场都能听懂

有人在讲话，冒出一个难懂的词，解释就出现在屏幕下方。谁也不用举手提问。

<div align="center"><img src="site/media/salle-en.gif" alt="全场都能听懂" width="825"></div>

- **浮在你的屏幕上**：横幅是半透明的，鼠标点击会直接穿过它。
- **一次只显示一张卡片**：20 秒后自动消失。解释得不好，点一下就能撤掉。
- **现场或视频会议**：告诉它听众在哪里：它会听麦克风、电脑，或两者都听。视频会议时，请共享整个屏幕。
- **结束时附上词汇表**：所有解释过的词，可直接复制发给听众。

## 它的四片猎场

- **你的会议**：技术会、高管会、客户电话：它解释术语，并建议一个可以提的问题。
- **你的视频和播客**：YouTube、网课、讲座：电脑播放的都行。解释最后会给一个具体例子。
- **你的演讲**：会议演讲、培训、团队会议：你继续讲，听众自己看解释。
- **你的求职面试**：把简历和招聘启事交给它。面试官一提问，它就显示一段可以直接说的回答，或者只给要点。

<img src="site/media/accueil-en.png" alt="Jargonoth 的首页（英语界面）询问谁需要听懂：只有你，还是全场。" width="825">

## 潜伏在屏幕一角

<img src="site/media/overlay-en.png" alt="Jargonoth 的小窗口（英语界面）：两条解释，附有可以提的问题和已做的决定。" width="400" align="right">

**点一下，就有解释**：没听懂？它会解释刚才说的内容、为什么重要，以及你可以提的问题。在我们的测试中约需 2 秒。

**也可以让它自己捕猎**：它会在对话中自动发现行话，不用你点击。

**你懂的，它会吐出来**：告诉它你熟悉什么，它只解释其余的。点一下“我已经知道”，就能加入清单。

**它懂法语和英语**：用一种语言听会议，用另一种语言看解释。

<br clear="right">

## 会后，它全部还给你

每次记录都保存在历史中：每条解释的时间、触发它的那句话，以及听到的全部内容。

**重看这一段**：如果是 YouTube 视频，点击一下，就会从被解释的那句话之前重新播放。在 Windows 上，它能识别 Chrome 和 Brave 中的视频；否则请粘贴视频链接。

<img src="site/media/historique-en.png" alt="历史页面（英语界面）：回看一段视频，每个片段都有链接。" width="825">

## 你的话去了哪里

| | |
|---|---|
| **声音** | 留在你的电脑上，并在本机转成文字。你也可以选择在线转写，对电脑的负担更小。 |
| **文字** | 发送给你选择的 AI：Claude、Codex 或 OpenRouter。自动模式下，几乎是整段对话。面试时，文字和你的个人资料会发送给 Claude；如果你有 OpenRouter 密钥，也会同时发送给 OpenRouter，显示最先返回的回答。 |
| **保密会议** | 不保存任何内容，也不经过 OpenRouter。文字仍会发送给 Claude；经你允许，也可以发送给 Codex。 |
| **其他与会者** | 他们不知道它在听。请告诉他们：在一些国家，这是法律要求。 |

## 三步召唤它

1. **安装**：无需管理员权限。安装程序没有数字签名，Windows 会显示警告。 [下载 Windows 版](https://github.com/GregoryBabonaux/jargonoth/releases/latest)
2. **给它一双耳朵**：点一下即可安装转写组件：有 NVIDIA 显卡需 1.3 GB，没有则需 0.6 GB。耳朵生长期间，你可以继续下一步。
3. **给它一个大脑**：Claude 订阅、ChatGPT 账号（免费账号也行，但只能有限试用），或者一个 OpenRouter 密钥。前两种情况，应用会运行官方安装程序，然后打开浏览器让你登录。面试功能需要 Claude。

<img src="site/media/depart-en.png" alt="三步完成设置（英语界面）：耳朵、大脑、第一个词。" width="825">

## 它的弱点

- “全场”模式刚刚推出：只用录音测量过，还没有面对真实听众，也没有在 Teams、Zoom 或 Meet 中试过。
- 只为你解释时，它听的是电脑的声音，不是你的麦克风：你自己说的话它听不到。面向全场时，它可以两者都听。
- 没有 NVIDIA 显卡时，本机转写会很慢。你可以改用 OpenRouter 在线转写。
- 在 Mac 上，它能启动，测试也在一台测试机上通过，但还没有人真正用过。需要自己编译。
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
