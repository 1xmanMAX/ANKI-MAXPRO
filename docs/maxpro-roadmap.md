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

### Fase 1: idiomas en la interfaz actual (Svelte, sirve en todas las plataformas)
- Botón «🔊 Pronunciación» en el editor: busca la palabra del campo y añade
  audio e IPA a los campos elegidos, con la atribución.
- Opción al añadir notas: rellenar el audio automáticamente.
- **Modo «Hablar y corregirme»** en el revisor:
  1. Reproduce el audio nativo.
  2. Graba al usuario (`getUserMedia`; ya existe «grabar mi voz»).
  3. Reproduce los dos uno tras otro y muestra sus formas de onda o
     espectrogramas lado a lado.
  4. Autoevaluación con los botones de siempre (Otra vez / Difícil / Bien /
     Fácil), que alimentan FSRS.

### Fase 2: corrección automática de pronunciación
- Reconocimiento de voz **local** en Rust con Whisper (`whisper-rs`, modelos
  tiny/base de 40–150 MB descargables bajo demanda), sin enviar la voz a la
  nube.
- Puntuación: comparar la transcripción con la palabra objetivo (distancia
  de edición sobre fonemas/IPA) y resaltar los sonidos fallados.
- Tipo de tarjeta «Pronunciación» cuya nota sugerida sale de la puntuación.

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
