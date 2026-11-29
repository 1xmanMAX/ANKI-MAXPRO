# ANKI-MAXPRO: hoja de ruta

Objetivo: una app de estudio basada en Anki, centrada en dos frentes:

1. **Idiomas**: hablar, escucharse, corregirse y oír la pronunciación nativa.
2. **Memoria**: recordar cualquier cosa con repetición espaciada (FSRS).

Debe funcionar igual en Android, iOS, macOS, Windows y Linux, y consumir
menos recursos que el Anki actual.

## Punto de partida: qué es Rust hoy y qué no

| Capa | Hoy | Plataformas |
|---|---|---|
| Núcleo (`rslib/`): base de datos, planificador FSRS, sincronización, búsqueda, media | **Rust** | Todas: AnkiDroid ya usa este mismo núcleo |
| Pantallas web (`ts/`): editor, opciones de mazo, estadísticas, revisor | Svelte/TypeScript | Todas: se muestran en un WebView |
| Ventanas de escritorio (`qt/aqt/`) | Python + PyQt | Solo escritorio |

Así que «pasar todo a Rust» significa sobre todo **sustituir la capa Python/Qt**.
El núcleo ya es Rust y las pantallas web ya son multiplataforma.

## Arquitectura recomendada

```
┌──────────────── Interfaz única (Svelte, ts/) ────────────────┐
│  revisor · editor · mazos · estadísticas · modo idiomas      │
└───────────────▲─────────────────────────────────────────────┘
                │ protobuf (igual que hoy)
┌───────────────┴──────── Shell Tauri 2 (Rust) ───────────────┐
│ ventanas, menús, audio, micrófono, ficheros, notificaciones  │
│ escritorio: macOS / Windows / Linux · móvil: Android / iOS   │
└───────────────▲─────────────────────────────────────────────┘
                │ llamada directa en Rust (sin Python)
┌───────────────┴──────────── rslib (Rust) ───────────────────┐
│ colección · FSRS · sync · media · pronunciación (nuevo)      │
└──────────────────────────────────────────────────────────────┘
```

Por qué Tauri 2 y no una interfaz nativa en Rust (egui, Dioxus, Slint):

- Reaprovecha todo `ts/`, que ya funciona y está probado.
- Usa el WebView del sistema en lugar de empaquetar Qt + Chromium + Python,
  así que el instalador pasa de ~150 MB a ~15–25 MB y usa mucha menos RAM.
- Un solo código para escritorio y móvil.
- El backend se llama en el mismo proceso, sin el intérprete de Python.

Riesgo principal: los complementos (add-ons) de Anki son Python y dejarían de
funcionar en la nueva shell. Mientras tanto, la app Qt actual sigue existiendo.

## Fases

### Fase 0: núcleo de idiomas en Rust ✅ (esta rama)
- Nueva RPC `MediaService.FetchPronunciations` (`proto/anki/media.proto`),
  implementada en `rslib/src/pronunciation/`.
- Fuentes públicas y gratuitas, sin clave de API: Wiktionary (audio + IPA),
  Wikimedia Commons (URL, licencia y autor) y Lingua Libre como respaldo.
- Descarga opcional a la carpeta de media, con conversión a MP3 para que se
  reproduzca en iOS, y devuelve `[sound:…]` listo para insertar en un campo.
- Devuelve licencia y autor: casi todas las grabaciones son CC BY / CC BY-SA
  y **hay que mostrar la atribución**.
- Ya disponible desde Python: `col._backend.fetch_pronunciations(word="hola", lang="es", add_to_media=True, prefer_mp3=True)`.

### Fase 1: idiomas en la interfaz actual ✅
- **Botón «Pronunciación» en el editor** (icono de persona hablando, `F6`):
  toma la palabra seleccionada o la del campo, busca grabaciones nativas e
  IPA, permite escucharlas y las inserta como `[sound:…]` donde estaba el
  cursor. Muestra autor y licencia de cada grabación y recuerda el último
  idioma usado (`ts/routes/editor/editor-toolbar/PronunciationButton.svelte`).
- **«Hablar y comparar» en el revisor** (`Shift+C`; `C` para repetir la
  comparación, también en el menú «Más»):
  1. Graba tu voz.
  2. Reproduce nativo → tú → nativo.
  3. Muestra las dos formas de onda lado a lado, sin los silencios del
     principio y del final, y cuánto tardaste respecto al nativo.
  4. Te autoevalúas con los botones de siempre, que alimentan FSRS.
  (`qt/aqt/reviewer.py`, `qt/aqt/pronunciation.py`,
  `ts/reviewer/pronunciation_compare.ts`)
- Textos en inglés en `ftl/core` y traducción al español en
  `ftl/maxpro-i18n/`, la carpeta de traducciones propia del fork.

- **Ajustes por tipo de nota** (en el panel de Pronunciación): campo de la
  palabra, campo del audio, idioma y **relleno automático**. Con el relleno
  activado, al salir del campo de la palabra se busca la grabación y se añade
  al campo del audio si estaba vacío.
- **Referencia para comparar**, en este orden: la grabación del campo del
  audio, el primer audio de la cara visible, las etiquetas `{{tts}}` de la
  tarjeta o, si no hay nada, **una voz del sistema** (las de Microsoft en
  Windows, las de Apple en Mac) que lee la palabra. Así siempre hay algo
  con lo que compararse, también con frases que no están en Wiktionary.
- **Explorador → Notas → Añadir pronunciaciones…**: rellena de una vez el
  audio de las notas que ya tienes (deshacer con `Ctrl+Z`).

### Fase 2: practicar escuchándote (tú juzgas, no una IA)
La app no te pone nota: los reconocedores de voz no saben decir qué sonido
fallas, y quien mejor lo nota eres tú si escuchas bien. La app te da buenas
referencias y te pone fácil comparar:
- Voces de referencia de más calidad: voces neuronales (Microsoft Edge/Azure
  o Piper sin conexión) como alternativa cuando no hay grabación nativa.
- Repetición en bucle de un trozo, a velocidad reducida, y alternar
  nativo/tú con una tecla.
- Historial de tus grabaciones por tarjeta, para oír cómo mejoras.
- Opcional: «dilo y te lo repito»: dices una frase libre, se transcribe en tu
  aparato y una voz nativa la vuelve a decir, para comparar.

### Fase 2b: integración con PinDesk (pendiente de decidir)
PinDesk ya tiene «Enviar a Anki» (AnkiDroid), voz a texto en el aparato
(Vosk, Whisper), lectura en voz alta y grabación de clases. Ideas:
- **PinDesk → ANKI-MAXPRO en el ordenador**: una vía local para que «Enviar a
  Anki» también funcione en Windows/Mac, con imágenes y audio.
- **La voz del profesor como referencia**: de una clase grabada en PinDesk,
  crear tarjetas con el fragmento de audio donde se dice la palabra.
- **Lecciones aprendidas y capturas → tarjetas** con un clic.
- **Repasar flotando**: una tarjeta de Anki como pin siempre visible.
- **Compartir las voces y modelos** que PinDesk ya descarga.

### Fase 3: shell Tauri
- Crate `maxpro-app/` con Tauri 2, que enlaza `rslib` directamente.
- Portar primero el revisor y la lista de mazos, que es lo mínimo para
  estudiar, y después el navegador, el editor y las opciones.
- Compilaciones para Android e iOS desde el mismo código.

### Fase 4: más métodos de aprendizaje
- Shadowing: repetir frases a la vez que el audio nativo.
- Oraciones de ejemplo (Tatoeba, CC BY) para cada palabra.
- Repaso por contexto: cloze automático a partir de las oraciones.
- Técnicas de memoria: palacio de la memoria, imágenes mnemotécnicas y
  recuperación intercalada.

## Licencias de los datos
- Wiktionary / Commons / Lingua Libre: CC BY-SA, CC BY o dominio público
  según la grabación. Se respeta citando autor y licencia, que la RPC ya
  devuelve.
- Forvo tiene más cobertura, pero exige clave de API y su licencia no permite
  redistribuir. Por eso no se usa por defecto.
- Wikimedia limita las peticiones en ráfaga (HTTP 429). El cliente reintenta
  con espera, pero conviene guardar en caché lo ya descargado.
