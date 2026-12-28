<div align="center">

<img src="site/monstre.svg" alt="" width="190">

# Jargonoth

**Ele devora o jargão. Você finalmente acompanha.**

[Français](README.md) | [English](README.en.md) | [Español](README.es.md) | [Deutsch](README.de.md) | Português | [简体中文](README.zh-CN.md)

[www.jargonoth.com](https://www.jargonoth.com/?lang=pt) | [Um projeto de Grégory Babonaux](https://www.babonaux.com)

</div>

Aulas, reuniões, vídeos do YouTube, podcasts: o Jargonoth escuta o som do seu computador e explica ao vivo as palavras que escapam a você. Vai dar uma aula ou uma palestra? Ele as explica para a sala inteira. Em entrevistas de emprego, ele sugere respostas. Depois, pergunte ao Claude ou ao Codex o que foi dito.

> [!NOTE]
> Por enquanto, o Jargonoth só escuta e explica em francês ou inglês, e os menus estão nesses dois idiomas. Ajuda para ensinar o seu idioma é bem-vinda.

<div align="center"><img src="site/media/demo-en.gif" alt="Ele devora o jargão. Você finalmente acompanha." width="825"></div>

<div align="center">

**[▶ O monstro em 75 segundos](https://www.jargonoth.com/?lang=pt#film)**<br>Vídeo com música e sem voz: as explicações, em inglês, estão na tela.

</div>

## O que ele tem na barriga

- **Servidor MCP integrado.** O Claude e o Codex leem suas reuniões, seus vídeos e, se você quiser, suas entrevistas. Peça uma decisão, um resumo ou notas de estudo: eles procuram em tudo o que ele ouviu.
- **Ele explica para a sala inteira.** Você apresenta ou conduz uma reunião: uma faixa explica o jargão na tela, à vista de todos.
- **Ele ajuda a turma a acompanhar.** Ele explica as palavras que sua turma ainda não conhece e deixa com você o tema do dia.
- **Ele explica ao vivo.** O termo, por que importa e a pergunta a fazer. Em cerca de 2 segundos nos nossos testes.
- **Ele caça sozinho.** Ele identifica o jargão que você não conhece, sem nenhum clique.
- **Ele reencontra o trecho.** Um clique, e o vídeo do YouTube reabre logo antes da frase.
- **O som fica em casa.** Tudo é transcrito no seu computador, de graça.
- **Ele encara as entrevistas com você.** Uma resposta ou uma cola tirada do seu currículo, assim que a pergunta aparece.
- **Ele é gratuito, com código e tudo.** Código aberto, licença MIT. Funciona com a sua assinatura do Claude ou do ChatGPT.

## Um servidor MCP na barriga

O Jargonoth também é um servidor MCP. Conecte o Claude ou o Codex: eles pesquisam, leem e cruzam todas as suas sessões. Mesmo com a janela dele fechada.

```bash
claude mcp add --scope user jargonoth -- "…\jargonoth.exe" mcp
```

Uma única linha, uma única vez. O app dá o comando exato, pronto para copiar, para cada aplicativo. Testado com Claude Code e Codex. Qualquer aplicativo que aceite um servidor MCP local pode se conectar.

> **O que decidimos sobre os clientes cobrados duas vezes?**<br>
> Na terça, aos 4min12: a idempotência fica para depois do novo logo. Ninguém falou em devolver o dinheiro.
>
> **Em qual vídeo falavam de sinérese?**<br>
> “Omelete, nível doutorado”, aos 12min35. Aqui está o link para o trecho.
>
> **Faça notas de estudo sobre o vídeo de Kubernetes.**<br>
> Cinco conceitos, cada um com seu minuto: pod, ingress, rollout, sidecar, probe. Começamos pelo pod?

*Exemplos inventados*

### Cinco ferramentas, todas somente leitura

| | |
|---|---|
| `list_listenings` | Suas sessões, com datas, títulos e termos explicados |
| `search_listenings` | Todos os trechos em que um assunto apareceu |
| `read_listening` | Uma sessão inteira: o que foi dito, o que foi explicado e em que minuto |
| `list_interviews` | Seus perfis, currículos e vagas, se você os compartilhar |
| `read_interview_document` | Um desses documentos, completo |

- **Fechado no início.** Você libera suas reuniões e vídeos, ou tudo, inclusive entrevistas.
- **O que eles leem é enviado a eles.** Inclusive o que os outros participantes disseram. Reuniões confidenciais nunca são gravadas, então ficam fora de alcance.

## A sala inteira entende

Alguém fala, passa uma palavra difícil e a explicação aparece na parte de baixo da tela. Ninguém precisou levantar a mão.

<div align="center"><img src="site/media/salle-en.gif" alt="A sala inteira entende" width="825"></div>

- **Por cima da sua tela.** A faixa é transparente, e seus cliques passam por ela.
- **Um cartão por vez.** Ele some depois de 20 segundos. Em aula, as três últimas palavras continuam visíveis embaixo. Uma explicação ruim sai com um clique.
- **Na sala ou em chamada.** Diga onde está seu público: ele escuta o microfone, o computador ou os dois. Em chamada, compartilhe a tela inteira.
- **Um glossário no final.** Todas as palavras explicadas, prontas para copiar e enviar ao seu público.

## Na aula, ninguém fica para trás

Basta uma palavra desconhecida para perder o fio, e nem sempre é fácil levantar a mão. O Jargonoth explica na tela enquanto você continua a aula.

> **Para calcular, partimos da alíquota.**<br>
> Alíquota: A porcentagem cobrada sobre o valor.
>
> **E por que vocês acham que um livro não paga?**<br>
> Ele fica quieto. A pergunta é para a turma.
>
> **Então é para isso que serve o ICMS.**<br>
> Ele deixa com você. É o seu tema do dia.

*Exemplos inventados*

- **Antes.** Diga o que a turma já conhece e o conceito que você mesmo vai explicar.
- **Durante.** As três últimas palavras ficam na tela por dez minutos, para quem perdeu o fio.
- **Depois.** Marque o que foi aprendido. Na próxima aula, ele não explica mais essas palavras à turma.

**E se quem aprende é você?** Curso on-line, vídeo ou podcast: ele explica só para você as palavras que escapam. Depois, peça ao Claude ou ao Codex notas de estudo, com o minuto de cada conceito.

Testado com gravações de aulas reais, ainda não com uma turma ao vivo. Às vezes ele pode deixar escapar uma dica. Avise seus alunos e consulte as regras da sua escola se eles puderem ser ouvidos.

## Seus cinco territórios de caça

- **Suas reuniões.** Reunião técnica, diretoria, chamada com cliente: ele explica o termo e sugere uma pergunta.
- **Seus vídeos e podcasts.** YouTube, cursos on-line, palestras: tudo o que o computador toca. A explicação termina com um exemplo concreto.
- **Suas apresentações.** Palestra, treinamento, reunião de equipe: o público lê a explicação enquanto você continua.
- **Suas aulas.** Diga o que sua turma já conhece e o conceito que você mesmo vai explicar. Ele cuida das outras palavras. Quando você faz uma pergunta à turma, ele evita entregar a resposta.
- **Suas entrevistas de emprego.** Dê a ele seu currículo e a vaga. Quando a pergunta vem, ele mostra uma resposta para dizer ou só uma cola.

<img src="site/media/accueil-en.png" alt="O início do Jargonoth, em inglês, pergunta quem precisa entender: só você ou a sala inteira." width="825">

## À espreita em um canto da tela

<img src="site/media/overlay-en.png" alt="A janelinha do Jargonoth, em inglês: duas explicações, com uma pergunta a fazer e uma decisão tomada." width="400" align="right">

**Um clique, uma explicação.** Algo escapou? Ele explica o que acabou de ser dito, por que importa e uma pergunta que você poderia fazer. Em cerca de 2 segundos nos nossos testes.

**Ou ele caça sozinho.** Ele percebe o jargão durante a conversa, sem você clicar em nada.

**Ele cospe o que você já sabe.** Diga o que você domina e ele só explica o resto. Um botão “Já conheço” completa a lista com um clique.

**Ele entende francês e inglês.** Escute uma reunião em um idioma e leia as explicações no outro.

<br clear="right">

## Depois, ele devolve tudo

Cada sessão fica no histórico: cada explicação no seu horário, a frase que a provocou e tudo o que foi ouvido.

**Rever o trecho.** Se era um vídeo do YouTube, um clique o reabre logo antes da frase explicada. Ele reconhece o vídeo no Chrome e no Brave. Senão, cole o link.

<img src="site/media/historique-en.png" alt="A página de histórico, em inglês: um vídeo relido, com um link para cada trecho." width="825">

## Para onde vão suas palavras

| | |
|---|---|
| **O som** | Fica no seu computador, onde é transcrito. Você também pode escolher uma transcrição on-line, mais leve para a máquina. |
| **O texto** | Vai para a IA que você escolher: Claude, Codex ou OpenRouter. No modo automático, é quase toda a conversa. Em entrevistas, vai com o seu perfil para o Claude e, se você tiver uma chave, para o OpenRouter ao mesmo tempo: aparece a resposta mais rápida. |
| **Reuniões confidenciais** | Nada é salvo e nada passa pelo OpenRouter. O texto ainda vai para o Claude, ou para o Codex se você permitir. |
| **Os outros participantes** | Eles não sabem que ele está ouvindo. Avise: em alguns países, é obrigatório. |

## Invoque em três passos

1. **Instale.** Não precisa ser administrador. O instalador não é assinado: o Windows vai mostrar um aviso. [Baixar](https://github.com/GregoryBabonaux/jargonoth/releases/latest)
2. **Dê ouvidos a ele.** Um clique instala a transcrição: 1,3 GB com placa NVIDIA, 0,6 GB sem ela. Siga em frente enquanto eles crescem.
3. **Dê um cérebro a ele.** Uma assinatura do Claude, uma conta do ChatGPT (até gratuita, para um teste limitado) ou uma chave do OpenRouter. Nas duas primeiras, o app executa o instalador oficial e depois o navegador se abre para você entrar. As entrevistas precisam do Claude.

<img src="site/media/depart-en.png" alt="A configuração em três etapas, em inglês: ouvidos, um cérebro, uma primeira palavra." width="825">

## Suas fraquezas

- O modo “Sala inteira” é novíssimo: medido com gravações, inclusive de aulas reais, ainda não ao vivo diante de um público ou de uma turma, nem no Teams, Zoom ou Meet.
- Quando explica só para você, ele ouve o computador, não o seu microfone: suas próprias frases escapam a ele. Para a sala inteira, ele pode ouvir os dois.
- Sem placa NVIDIA, a transcrição no computador é lenta. Você pode passá-la ao OpenRouter, on-line.
- No Mac, ele abre e os testes passam em uma máquina de teste, mas ninguém o usou de verdade ainda. É preciso compilar você mesmo.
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
