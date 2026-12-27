<div align="center">

<img src="site/monstre.svg" alt="" width="190">

# Jargonoth

**Devora la jerga. Por fin te enteras.**

[Français](README.md) | [English](README.en.md) | Español | [Deutsch](README.de.md) | [Português](README.pt-BR.md) | [简体中文](README.zh-CN.md)

[Un proyecto de Grégory Babonaux](https://www.babonaux.com)

</div>

Reuniones, vídeos de YouTube, pódcasts: Jargonoth escucha el sonido de tu ordenador y explica en directo las palabras que se te escapan. En entrevistas de trabajo, te sugiere respuestas. Después, pregunta a Claude o a Codex qué se dijo.

> [!NOTE]
> Por ahora, Jargonoth solo escucha y explica en francés o en inglés, y sus menús están en esos dos idiomas. Se agradece ayuda para enseñarle tu idioma.

<div align="center"><img src="site/media/demo-en.gif" alt="Devora la jerga. Por fin te enteras." width="825"></div>

## Lo que lleva en la barriga

- **Servidor MCP integrado.** Claude y Codex leen tus reuniones, tus vídeos y, si quieres, tus entrevistas. Pide una decisión, un resumen o unos apuntes: buscan en todo lo que ha oído.
- **Explica en directo.** El término, por qué importa y la pregunta que hacer. En unos 2 segundos en nuestras pruebas.
- **Caza por su cuenta.** Detecta la jerga que no conoces, sin un clic.
- **Encuentra el momento.** Un clic, y el vídeo de YouTube se reabre justo antes de la frase.
- **El sonido se queda en casa.** Todo se transcribe en tu ordenador, gratis.
- **Te acompaña en las entrevistas.** Una respuesta o una chuleta sacada de tu CV, en cuanto cae la pregunta.
- **Es gratis, código incluido.** Código abierto, licencia MIT. Funciona con tu suscripción a Claude o ChatGPT.

## Un servidor MCP en la barriga

Jargonoth también es un servidor MCP. Conecta Claude o Codex: buscan, leen y cruzan todas tus sesiones. Incluso con su ventana cerrada.

```bash
claude mcp add --scope user jargonoth -- "…\jargonoth.exe" mcp
```

Una sola línea, una sola vez. La app te da el comando exacto, listo para copiar, para cada aplicación. Probado con Claude Code y Codex. Cualquier aplicación que acepte un servidor MCP local puede conectarse.

> **¿Qué decidimos sobre los clientes a los que cobramos dos veces?**<br>
> El martes, en el minuto 4:12: la idempotencia va después del rediseño del logo. Nadie habló de devolverles el dinero.
>
> **¿En qué vídeo hablaban de sinéresis?**<br>
> «La tortilla, nivel doctorado», en el minuto 12:35. Aquí tienes el enlace a ese momento.
>
> **Hazme unos apuntes del vídeo de Kubernetes.**<br>
> Cinco ideas, cada una con su minuto: pod, ingress, rollout, sidecar, probe. ¿Empezamos por el pod?

*Ejemplos inventados*

### Cinco herramientas, todas de solo lectura

| | |
|---|---|
| `list_listenings` | Tus sesiones, con fechas, títulos y términos explicados |
| `search_listenings` | Todos los pasajes donde se habló de un tema |
| `read_listening` | Una sesión entera: qué se dijo, qué se explicó y en qué minuto |
| `list_interviews` | Tus perfiles, CV y ofertas, si los compartes |
| `read_interview_document` | Uno de esos documentos, completo |

- **Cerrado al principio.** Tú abres tus reuniones y vídeos, o todo, entrevistas incluidas.
- **Lo que leen se envía a sus servidores.** También lo que dijeron los demás participantes. Las reuniones confidenciales nunca se graban, así que quedan fuera de su alcance.

## Sus tres terrenos de caza

- **Tus reuniones.** Revisión técnica, comité, llamada con un cliente: explica el término y te propone una pregunta.
- **Tus vídeos y pódcasts.** YouTube, cursos en línea, conferencias: todo lo que suene en el ordenador. La explicación termina con un ejemplo concreto.
- **Tus entrevistas de trabajo.** Dale tu CV y la oferta. Cuando cae la pregunta, muestra una respuesta para decir o solo una chuleta.

## Agazapado en un rincón de la pantalla

<img src="site/media/overlay.png" alt="La ventanita de Jargonoth, en francés: dos explicaciones, con una pregunta que hacer y una decisión tomada." width="400" align="right">

**Un clic, una explicación.** ¿Algo se te escapa? Explica lo que se acaba de decir, por qué importa y una pregunta que podrías hacer. En unos 2 segundos en nuestras pruebas.

**O caza por su cuenta.** Detecta la jerga mientras se habla, sin que hagas clic.

**Escupe lo que ya sabes.** Dile qué dominas y solo explicará el resto. Un botón «Ya lo conozco» completa la lista en un clic.

**Entiende francés e inglés.** Escucha una reunión en un idioma y lee las explicaciones en el otro.

<br clear="right">

## Después, te lo devuelve todo

Cada sesión queda en el historial: cada explicación a su hora, la frase que la provocó y todo lo que se oyó.

**Volver a ver el momento.** Si era un vídeo de YouTube, un clic lo reabre justo antes de la frase explicada. En Windows, reconoce el vídeo en Chrome y Brave. Si no, pega su enlace.

<img src="site/media/historique.png" alt="La página de historial, en francés: un vídeo releído, con un enlace a cada momento." width="825">

## Adónde van tus palabras

| | |
|---|---|
| **El sonido** | Se queda en tu ordenador, donde se transcribe. También puedes elegir una transcripción en línea, más ligera para el equipo. |
| **El texto** | Va a la IA que elijas: Claude, Codex u OpenRouter. En modo automático, es casi toda la conversación. En entrevistas, va con tu ficha a Claude y, si tienes una clave, también a OpenRouter al mismo tiempo: se muestra la respuesta más rápida. |
| **Las reuniones confidenciales** | No se guarda nada y nada pasa por OpenRouter. El texto sí va a Claude, o a Codex si lo autorizas. |
| **Los demás participantes** | No saben que está escuchando. Avísales: en algunos países es obligatorio. |

## Invocarlo en tres pasos

1. **Instálalo.** No hace falta ser administrador. El instalador no está firmado: Windows mostrará un aviso. [Descargar para Windows](https://github.com/GregoryBabonaux/jargonoth/releases/latest)
2. **Déjalo crecer.** En el primer inicio, un clic instala la transcripción: 1,3 GB con tarjeta NVIDIA, 0,6 GB sin ella.
3. **Dale un cerebro.** Claude Code o Codex, instalado y conectado a tu cuenta, o una clave de OpenRouter. Las entrevistas necesitan Claude Code.

## Sus debilidades

- Solo escucha y explica en francés o en inglés, y sus menús están en esos dos idiomas.
- En Mac compila y sus pruebas pasan, pero nadie lo ha probado todavía.
- Sin tarjeta NVIDIA, la transcripción en el ordenador es lenta.
- Oye el ordenador, no tu micrófono: tus propias frases se le escapan.
- Puede equivocarse, como cualquier IA. Comprueba antes de decidir.
- En entrevistas, algunos reclutadores prohíben este tipo de ayuda: tú decides.

## Ejecutar desde el código

Hacen falta Rust estable y las Build Tools de Visual Studio.

```bash
git clone https://github.com/GregoryBabonaux/jargonoth
cd jargonoth
cargo run --release
```

Ajustes, atajos, línea de comandos y mediciones: [guía, en francés](docs/guide.md).

## Contribuir

La ayuda más útil: probarlo en un Mac y enseñarle otro idioma. Abre una issue antes de un cambio grande.

## MIT

Licencia MIT. Proyecto independiente, sin relación con Anthropic, OpenAI ni OpenRouter. [LICENSE](LICENSE)
