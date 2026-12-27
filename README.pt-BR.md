<div align="center">

<img src="site/monstre.svg" alt="" width="190">

# Jargonoth

**Ele devora o jargão. Você finalmente acompanha.**

[Français](README.md) | [English](README.en.md) | [Español](README.es.md) | [Deutsch](README.de.md) | Português | [简体中文](README.zh-CN.md)

[Um projeto de Grégory Babonaux](https://www.babonaux.com)

</div>

Reuniões, vídeos do YouTube, podcasts: o Jargonoth escuta o som do seu computador e explica ao vivo as palavras que escapam a você. Em entrevistas de emprego, ele sugere respostas. Depois, pergunte ao Claude ou ao Codex o que foi dito.

> [!NOTE]
> Por enquanto, o Jargonoth só escuta e explica em francês ou inglês, e os menus estão nesses dois idiomas. Ajuda para ensinar o seu idioma é bem-vinda.

<div align="center"><img src="site/media/demo-en.gif" alt="Ele devora o jargão. Você finalmente acompanha." width="825"></div>

## Seus três territórios de caça

- **Suas reuniões.** Reunião técnica, diretoria, chamada com cliente: ele explica o termo e sugere uma pergunta.
- **Seus vídeos e podcasts.** YouTube, cursos on-line, palestras: tudo o que o computador toca. A explicação termina com um exemplo concreto.
- **Suas entrevistas de emprego.** Dê a ele seu currículo e a vaga. Quando a pergunta vem, ele mostra uma resposta para dizer ou só uma cola.

## À espreita em um canto da tela

<img src="site/media/overlay.png" alt="A janelinha do Jargonoth, em francês: duas explicações, com uma pergunta a fazer e uma decisão tomada." width="400" align="right">

**Um clique, uma explicação.** Algo escapou? Ele explica o que acabou de ser dito, por que importa e uma pergunta que você poderia fazer. Em cerca de 2 segundos nos nossos testes.

**Ou ele caça sozinho.** Ele percebe o jargão durante a conversa, sem você clicar em nada.

**Ele cospe o que você já sabe.** Diga o que você domina e ele só explica o resto. Um botão “Já conheço” completa a lista com um clique.

**Ele entende francês e inglês.** Escute uma reunião em um idioma e leia as explicações no outro.

<br clear="right">

## Interrogue a memória dele

Conecte o Claude ou o Codex às suas sessões por MCP: um comando para copiar, uma única vez. Depois, pergunte como de costume.

> **O que decidimos sobre os clientes cobrados duas vezes?**<br>
> Na terça, aos 4min12: a idempotência fica para depois do novo logo. Ninguém falou em devolver o dinheiro.
>
> **Em qual vídeo falavam de sinérese?**<br>
> “Omelete, nível doutorado”, aos 12min35. Aqui está o link para o trecho.

*Exemplos inventados*

- **Fechado no início.** Você libera suas reuniões e vídeos, ou tudo, inclusive entrevistas.
- **O que eles leem é enviado a eles.** Inclusive o que os outros participantes disseram. Reuniões confidenciais nunca são gravadas, então ficam fora de alcance.

## Depois, ele devolve tudo

Cada sessão fica no histórico: cada explicação no seu horário, a frase que a provocou e tudo o que foi ouvido.

**Rever o trecho.** Se era um vídeo do YouTube, um clique o reabre logo antes da frase explicada. No Windows, ele reconhece o vídeo no Chrome e no Brave. Senão, cole o link.

<img src="site/media/historique.png" alt="A página de histórico, em francês: um vídeo relido, com um link para cada trecho." width="825">

## Para onde vão suas palavras

| | |
|---|---|
| **O som** | Fica no seu computador, onde é transcrito. Você também pode escolher uma transcrição on-line, mais leve para a máquina. |
| **O texto** | Vai para a IA que você escolher: Claude, Codex ou OpenRouter. No modo automático, é quase toda a conversa. Em entrevistas, vai com o seu perfil para o Claude e, se você tiver uma chave, para o OpenRouter ao mesmo tempo: aparece a resposta mais rápida. |
| **Reuniões confidenciais** | Nada é salvo e nada passa pelo OpenRouter. O texto ainda vai para o Claude, ou para o Codex se você permitir. |
| **Os outros participantes** | Eles não sabem que ele está ouvindo. Avise: em alguns países, é obrigatório. |

## Invoque em três passos

1. **Instale.** Não precisa ser administrador. O instalador não é assinado: o Windows vai mostrar um aviso. [Baixar para Windows](https://github.com/GregoryBabonaux/jargonoth/releases/latest)
2. **Deixe crescer.** Na primeira abertura, um clique instala a transcrição: 1,3 GB com placa NVIDIA, 0,6 GB sem ela.
3. **Dê um cérebro a ele.** Claude Code ou Codex, instalado e conectado à sua conta, ou uma chave do OpenRouter. As entrevistas precisam do Claude Code.

## Suas fraquezas

- Ele só escuta e explica em francês ou inglês, e os menus estão nesses dois idiomas.
- No Mac, ele compila e os testes passam, mas ninguém o experimentou ainda.
- Sem placa NVIDIA, a transcrição no computador é lenta.
- Ele ouve o computador, não o seu microfone: suas próprias frases escapam a ele.
- Ele pode errar, como toda IA. Confira antes de decidir.
- Em entrevistas, alguns recrutadores proíbem esse tipo de ajuda: a decisão é sua.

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
