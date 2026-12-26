<div align="center">

<img src="site/monstre.svg" alt="" width="190">

# Jargonoth

**Ele devora o jargão. Você entende a reunião.**

[Français](README.md) | [English](README.en.md) | [Español](README.es.md) | [Deutsch](README.de.md) | Português | [简体中文](README.zh-CN.md)

</div>

O Jargonoth escuta o som do seu computador durante uma chamada ou um vídeo e explica ao vivo as palavras que escapam a você.

> [!NOTE]
> Por enquanto, o Jargonoth só escuta e explica em francês. Ajuda para ensinar o seu idioma é bem-vinda.

<div align="center"><img src="site/media/demo-en.gif" alt="“O SteerCo despriorizou a idempotência, então cobramos os clientes duas vezes, mas o EBITDA está lindo.”" width="825"></div>

## Durante a chamada, à espreita em um canto

<img src="site/media/overlay.png" alt="A janelinha do Jargonoth, em francês: duas explicações, com uma pergunta a fazer e uma decisão tomada." width="400" align="right">

**Um clique, uma explicação.** Algo escapou? Ele explica o que acabou de ser dito, por que importa e uma pergunta que você poderia fazer. Em cerca de 2 segundos nos nossos testes.

**Ou ele caça sozinho.** Ele percebe o jargão durante a conversa, sem você clicar em nada.

**Ele cospe o que você já sabe.** Diga o que você domina e ele só explica o resto. Um botão “Já conheço” completa a lista com um clique.

<br clear="right">

## Depois, ele devolve tudo

Cada sessão fica no histórico: cada explicação no seu horário, a frase que a provocou e tudo o que foi ouvido.

<img src="site/media/historique.png" alt="A página de histórico, em francês: uma sessão relida, explicação por explicação." width="825">

## Para onde vão suas palavras

| | |
|---|---|
| **O som** | Fica no seu computador, onde é transcrito. Você também pode escolher uma transcrição on-line, mais leve para a máquina. |
| **O texto** | Vai para a IA que você escolher: Claude, Codex ou OpenRouter. No modo automático, é quase toda a conversa. |
| **Reuniões confidenciais** | Nada é salvo e nada passa pelo OpenRouter. O texto ainda vai para o Claude, ou para o Codex se você permitir. |
| **Os outros participantes** | Eles não sabem que ele está ouvindo. Avise: em alguns países, é obrigatório. |

## Invoque em três passos

1. **Instale.** Não precisa ser administrador. O instalador não é assinado: o Windows vai mostrar um aviso. [Baixar para Windows](https://github.com/GregoryBabonaux/jargonoth/releases/latest)
2. **Deixe crescer.** Na primeira abertura, um clique instala a transcrição: 1,3 GB com placa NVIDIA, 0,6 GB sem ela.
3. **Dê um cérebro a ele.** Claude Code ou Codex, instalado e conectado à sua conta, ou uma chave do OpenRouter.

## Suas fraquezas

- Ele só escuta, explica e aparece em francês.
- No Mac, ele compila e os testes passam, mas ninguém o experimentou ainda.
- Sem placa NVIDIA, a transcrição no computador é lenta.
- Ele ouve o computador, não o seu microfone: suas próprias frases escapam a ele.
- Ele pode errar, como toda IA. Confira antes de decidir.
- Ele também pode sugerir respostas em entrevistas de emprego. Alguns recrutadores proíbem: a decisão é sua.

## Rodar a partir do código

É preciso ter Rust estável e as Build Tools do Visual Studio.

```bash
git clone https://github.com/GregoryBabonaux/jargonoth
cd jargonoth
cargo run --release
```

Ajustes, atalhos, linha de comando e medições: [guia, em francês](docs/guide.md).

## Contribuir

A ajuda mais útil: testar em um Mac e ensinar outro idioma a ele. Abra uma issue antes de uma mudança grande.

## MIT

Licença MIT. Projeto independente, sem vínculo com Anthropic, OpenAI ou OpenRouter. [LICENSE](LICENSE)
