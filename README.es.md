<div align="center">

<img src="site/monstre.svg" alt="" width="190">

# Jargonoth

**Devora la jerga. Por fin te enteras.**

[Français](README.md) | [English](README.en.md) | Español | [Deutsch](README.de.md) | [Português](README.pt-BR.md) | [简体中文](README.zh-CN.md)

[www.jargonoth.com](https://www.jargonoth.com/?lang=es) | [Un proyecto de Grégory Babonaux](https://www.babonaux.com)

</div>

Clases, reuniones, vídeos de YouTube, pódcasts: Jargonoth escucha el sonido de tu ordenador y explica en directo las palabras que se te escapan. ¿Das una clase o una charla? Se las explica a toda la sala. En entrevistas de trabajo, te sugiere respuestas. Después, pregunta a Claude o a Codex qué se dijo.

> [!NOTE]
> Por ahora, Jargonoth solo escucha y explica en francés o en inglés, y sus menús están en esos dos idiomas. Se agradece ayuda para enseñarle tu idioma.

<div align="center"><img src="site/media/demo-en.gif" alt="Devora la jerga. Por fin te enteras." width="825"></div>

<div align="center">

**[▶ El monstruo en 75 segundos](https://www.jargonoth.com/?lang=es#film)**<br>Vídeo con música y sin voz: las explicaciones, en inglés, están en pantalla.

</div>

## Lo que lleva en la barriga

- **Servidor MCP integrado.** Claude y Codex leen tus reuniones, tus vídeos y, si quieres, tus entrevistas. Pide una decisión, un resumen o unos apuntes: buscan en todo lo que ha oído.
- **Explica a toda la sala.** Presentas o diriges una reunión: una banda explica la jerga en pantalla, a la vista de todos.
- **Ayuda a la clase a seguir.** Explica las palabras que tu grupo aún no conoce y te deja a ti la lección del día.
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

## Toda la sala lo entiende

Alguien habla, pasa una palabra difícil y la explicación aparece al pie de la pantalla. Nadie ha tenido que levantar la mano.

<div align="center"><img src="site/media/salle-en.gif" alt="Toda la sala lo entiende" width="825"></div>

- **Encima de tu pantalla.** La banda es transparente y tus clics la atraviesan.
- **Una tarjeta a la vez.** Desaparece a los 20 segundos. En clase, las tres últimas palabras siguen visibles debajo. Una mala explicación se retira con un clic.
- **En la sala o por videollamada.** Indica dónde está tu público: escucha el micrófono, el ordenador o ambos. En videollamada, comparte la pantalla completa.
- **Un glosario al final.** Todas las palabras explicadas, listas para copiar y enviar a tu público.

## En clase, nadie se queda atrás

Basta una palabra desconocida para perder el hilo, y no siempre es fácil levantar la mano. Jargonoth la explica en pantalla mientras tú sigues con la clase.

> **Para calcularlo, partimos de la base imponible.**<br>
> Base imponible: El importe sobre el que se calcula el impuesto.
>
> **¿Y por qué creéis que un médico no lo cobra?**<br>
> Se calla. La pregunta es para la clase.
>
> **Para eso sirve, pues, el IVA.**<br>
> Te lo deja a ti. Es tu concepto del día.

*Ejemplos inventados*

- **Antes.** Indica lo que el grupo ya sabe y el concepto que explicas tú.
- **Durante.** Las tres últimas palabras siguen en pantalla diez minutos, para quien haya perdido el hilo.
- **Después.** Marca lo aprendido. En la próxima clase, ya no explicará esas palabras al grupo.

**¿Y si quien aprende eres tú?** Curso en línea, vídeo o pódcast: te explica solo a ti las palabras que se te escapan. Después, pide a Claude o a Codex unos apuntes, con el minuto de cada idea.

Probado con grabaciones de clases reales, aún no con una clase en directo. Puede que alguna vez dé una pista. Avisa a tus alumnos y consulta las normas de tu centro si se les puede oír.

## Sus cinco terrenos de caza

- **Tus reuniones.** Revisión técnica, comité, llamada con un cliente: explica el término y te propone una pregunta.
- **Tus vídeos y pódcasts.** YouTube, cursos en línea, conferencias: todo lo que suene en el ordenador. La explicación termina con un ejemplo concreto.
- **Tus presentaciones.** Conferencia, formación, reunión de equipo: el público lee la explicación mientras tú sigues.
- **Tus clases.** Indica lo que tu grupo ya sabe y el concepto que explicas tú. Él se encarga de las demás palabras. Cuando preguntas a la clase, evita soplar la respuesta.
- **Tus entrevistas de trabajo.** Dale tu CV y la oferta. Cuando cae la pregunta, muestra una respuesta para decir o solo una chuleta.

<img src="site/media/accueil-en.png" alt="El inicio de Jargonoth, en inglés, pregunta quién tiene que entender: solo tú o toda la sala." width="825">

## Agazapado en un rincón de la pantalla

<img src="site/media/overlay-en.png" alt="La ventanita de Jargonoth, en inglés: dos explicaciones, con una pregunta que hacer y una decisión tomada." width="400" align="right">

**Un clic, una explicación.** ¿Algo se te escapa? Explica lo que se acaba de decir, por qué importa y una pregunta que podrías hacer. En unos 2 segundos en nuestras pruebas.

**O caza por su cuenta.** Detecta la jerga mientras se habla, sin que hagas clic.

**Escupe lo que ya sabes.** Dile qué dominas y solo explicará el resto. Un botón «Ya lo conozco» completa la lista en un clic.

**Entiende francés e inglés.** Escucha una reunión en un idioma y lee las explicaciones en el otro.

<br clear="right">

## Después, te lo devuelve todo

Cada sesión queda en el historial: cada explicación a su hora, la frase que la provocó y todo lo que se oyó.

**Volver a ver el momento.** Si era un vídeo de YouTube, un clic lo reabre justo antes de la frase explicada. Reconoce el vídeo en Chrome y Brave. Si no, pega su enlace.

<img src="site/media/historique-en.png" alt="La página de historial, en inglés: un vídeo releído, con un enlace a cada momento." width="825">

## Adónde van tus palabras

| | |
|---|---|
| **El sonido** | Se queda en tu ordenador, donde se transcribe. También puedes elegir una transcripción en línea, más ligera para el equipo. |
| **El texto** | Va a la IA que elijas: Claude, Codex u OpenRouter. En modo automático, es casi toda la conversación. En entrevistas, va con tu ficha a Claude y, si tienes una clave, también a OpenRouter al mismo tiempo: se muestra la respuesta más rápida. |
| **Las reuniones confidenciales** | No se guarda nada y nada pasa por OpenRouter. El texto sí va a Claude, o a Codex si lo autorizas. |
| **Los demás participantes** | No saben que está escuchando. Avísales: en algunos países es obligatorio. |

## Invocarlo en tres pasos

1. **Instálalo.** No hace falta ser administrador. El instalador no está firmado: Windows mostrará un aviso. [Descargar](https://github.com/GregoryBabonaux/jargonoth/releases/latest)
2. **Dale oídos.** Un clic instala la transcripción: 1,3 GB con tarjeta NVIDIA, 0,6 GB sin ella. Sigue mientras le crecen.
3. **Dale un cerebro.** Una suscripción a Claude, una cuenta de ChatGPT (incluso gratuita, para una prueba limitada) o una clave de OpenRouter. Con las dos primeras, la app ejecuta el instalador oficial y luego se abre tu navegador para iniciar sesión. Las entrevistas necesitan Claude.

<img src="site/media/depart-en.png" alt="La puesta en marcha en tres pasos, en inglés: oídos, un cerebro, una primera palabra." width="825">

## Sus debilidades

- El modo «Toda la sala» es muy nuevo: medido con grabaciones, entre ellas clases reales, aún no ante un público o una clase en directo, ni en Teams, Zoom o Meet.
- Cuando explica solo para ti, oye el ordenador, no tu micrófono: tus propias frases se le escapan. Para toda la sala, puede escuchar ambos.
- Sin tarjeta NVIDIA, la transcripción en el ordenador es lenta. Puedes dejársela a OpenRouter, en línea.
- En Mac arranca y sus pruebas pasan en una máquina de ensayo, pero nadie lo ha usado de verdad todavía. Hay que compilarlo uno mismo.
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
