# Anki MaxPro

Anki MaxPro es un fork de [Anki](https://github.com/ankitects/anki) escritorio
que añade funciones de estudio basadas en evidencia (calibración de la
confianza, elaboración, pausas, creación rápida de tarjetas) sin romper la
compatibilidad con las colecciones, AnkiWeb, AnkiDroid y AnkiMobile.

Este documento explica la visión, cómo está organizado el código del fork,
cómo traer actualizaciones de Anki y los temas de licencia y marca.

## Visión

- **Mejor aprendizaje, no más pantallas.** Cada función debe tener respaldo en
  la investigación sobre aprendizaje (práctica de recuperación, repetición
  espaciada con FSRS, metacognición, elaboración, gestión de la fatiga). La
  fuente de ideas es el estudio de técnicas de Memora
  (`docs/estudio-tecnicas.md` de ese proyecto).
- **Compatibilidad total.** El archivo de colección no cambia de formato: se
  puede seguir sincronizando con AnkiWeb y abriendo en otros clientes.
- **Fácil de mantener.** El fork debe poder traer cada versión nueva de Anki
  con pocos conflictos. Por eso el código propio vive en módulos aparte y los
  archivos de Anki solo reciben enganches de una o dos líneas.
- **Todo opcional.** Cada función se puede desactivar en _Herramientas >
  MaxPro > Ajustes de MaxPro_.

## Funciones actuales

| Función                                                                                                                                                                                                                                                                                                                                 | Dónde                                                                           | Datos                                                                                                    |
| --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| Creación rápida masiva: pegar texto (`pregunta :: respuesta`, tabuladores, `término — definición`, huecos `{{…}}`, bloques `P:`/`R:` o `Q:`/`A:`, listas), vista previa editable y creación en un solo paso deshacible                                                                                                                  | _Herramientas > MaxPro > Creación rápida masiva_ (Ctrl+Mayús+B)                 | Notas normales de Anki                                                                                   |
| Calibración de confianza: antes de ver la respuesta se elige Adivino/Dudo/Bastante seguro/Seguro (25/50/75/95 %), con clic o con las teclas 1-4; curva de calibración en Estadísticas                                                                                                                                                   | Revisor y pantalla de Estadísticas                                              | Base de datos lateral                                                                                    |
| «¿Por qué?» (elaboración): botón (o tecla `w`) tras la respuesta para escribir la explicación propia, que se muestra bajo la respuesta en repasos siguientes                                                                                                                                                                            | Revisor                                                                         | Campo de la nota si su tipo tiene el campo configurado; si no, base de datos lateral                     |
| Pausas inteligentes: aviso tipo Pomodoro configurable y aviso de fatiga si el acierto reciente cae respecto al inicio de la sesión                                                                                                                                                                                                      | Revisor                                                                         | Calculado a partir del registro de repasos                                                               |
| Sugerencia de botón: tras mostrar la respuesta se resalta el botón que encaja con la confianza indicada y el resultado (acierto con poca confianza → _Difícil_; seguro y rápido → _Fácil_; respuesta escrita incorrecta → _Otra vez_)                                                                                                   | Revisor                                                                         | Ninguno (cálculo al vuelo)                                                                               |
| Revisión de calidad de tarjetas («20 reglas»): preguntas o respuestas largas, enumeraciones sin huecos, respuestas sí/no, preguntas ambiguas, casi duplicados y sanguijuelas, con acciones de editar, etiquetar (`maxpro::review`) y suspender                                                                                          | _Herramientas > MaxPro > Revisión de calidad de tarjetas_                       | Ninguno (solo lee; las acciones son operaciones normales de Anki, deshacibles)                           |
| Modo examen: fecha por mazo; la retención deseada (FSRS) sube progresivamente desde la habitual hasta el máximo configurado (de 45 a 3 días antes), el límite de nuevas de hoy sube si hace falta para verlas todas, previsión diaria de carga, recuerdo previsto y botón para estudiar las débiles (mazo filtrado por recuperabilidad) | _Herramientas > MaxPro > Modo examen_ y aviso en la pantalla de mazos           | Fechas en `maxproSettings`; ajustes en campos estándar del mazo (retención por mazo y límite «solo hoy») |
| Meta diaria y racha con días de gracia (N días sin cumplir por cada 7 no rompen la racha; hoy nunca la rompe mientras está en curso)                                                                                                                                                                                                    | Pantalla principal de mazos                                                     | Calculado del registro de repasos                                                                        |
| Generar tarjetas con IA desde texto pegado o un PDF/Markdown, con proveedor configurable (Anthropic, OpenAI o servidor compatible, simulado); el resultado entra en la vista previa de la creación rápida                                                                                                                               | Creación rápida masiva y _Herramientas > MaxPro > Ajustes de generación con IA_ | Clave solo en el perfil local (`prefs21.db`)                                                             |
| Copias de seguridad y `.colpkg` con la base de datos lateral, restaurada al importar                                                                                                                                                                                                                                                    | Automático                                                                      | Entrada extra `maxpro.sqlite.zst` en el zip                                                              |
| Sincronización de confianza y explicaciones entre dispositivos                                                                                                                                                                                                                                                                          | Automático al sincronizar                                                       | Archivos `_maxpro_<dispositivo>_<AAAA-MM>.json` en la carpeta de multimedia                              |

La confianza se puede ocultar por mazo desde el menú _Más_ del revisor.

## Dónde guarda los datos el fork

- **Ajustes:** en la configuración de la colección, clave `maxproSettings`.
  Se sincroniza con AnkiWeb como cualquier otra clave de configuración; los
  demás clientes la ignoran.
- **Base de datos lateral:** `collection.maxpro.sqlite`, junto a
  `collection.anki2` en la carpeta del perfil. Se _adjunta_ (SQLite `ATTACH`)
  a la conexión de la colección como esquema `maxpro`, de modo que las
  escrituras del fork dentro de una transacción de Anki se confirman o
  deshacen junto con ella, pero el archivo de la colección no se toca.
  Contiene las valoraciones de confianza (enlazadas al id del registro de
  repasos, así que si se deshace un repaso su valoración deja de contar) y las
  explicaciones que no están en un campo.
  - Entra en las copias de seguridad automáticas y en las exportaciones
    `.colpkg` como una entrada más del zip (`maxpro.sqlite.zst`, comprimida
    con zstd). Los importadores de Anki, AnkiDroid y AnkiMobile solo leen las
    entradas que conocen, así que esos paquetes se siguen importando en
    cualquier cliente; solo este fork restaura la entrada. Al restaurar se
    borra el id de dispositivo para que la copia no se haga pasar por el
    dispositivo original. Si un paquete no trae la entrada (por ejemplo, uno
    de Anki oficial), la base de datos lateral existente se conserva.
  - Se comparte entre dispositivos mediante la carpeta de multimedia, que
    AnkiWeb sí sincroniza (ver «Sincronización de los datos MaxPro»).
- **Explicaciones en un campo:** si en los ajustes se indica un nombre de campo
  (por ejemplo `PorQue`) y el tipo de nota lo tiene, la explicación se guarda
  ahí, en HTML, y se sincroniza a todos los dispositivos. Añadir el campo a un
  tipo de nota es decisión del usuario, porque obliga a una sincronización
  completa en un sentido.

### Sincronización de los datos MaxPro

- Cada instalación tiene un id aleatorio (en la base de datos lateral) y
  escribe **solo sus propias filas** en archivos
  `_maxpro_<id>_<AAAA-MM>.json` de la carpeta de multimedia: las
  valoraciones de confianza agrupadas por el mes del repaso y las
  explicaciones por el mes de su última edición.
- Cada archivo tiene un único autor, así que la sincronización de multimedia
  nunca tiene que elegir entre dos versiones. Al dividir por meses, cada
  sincronización solo reescribe (y sube) los archivos que han cambiado,
  normalmente el del mes actual. Solo se escriben si el contenido cambia.
- Al leer los archivos de los demás dispositivos la fusión es idempotente:
  la confianza se identifica por el id del repaso (el mismo en todos los
  dispositivos tras sincronizar la colección) y las explicaciones por id de
  nota, gana la edición más reciente (empate: id de dispositivo). Borrar una
  explicación deja una fila vacía con fecha, para que el borrado también se
  propague.
- Momentos: antes de cada sincronización se escriben los archivos propios
  (`sync_will_start`); al terminar la de multimedia y al abrir el perfil se
  leen los de los demás.
- Los nombres empiezan por `_`, que «Comprobar multimedia» trata como en uso
  (igual que las fuentes `_fuente.ttf` de las plantillas): nunca aparecen
  como no usados ni se borran. Los demás clientes de Anki los sincronizan
  como cualquier archivo.
- Se puede desactivar en los ajustes (_Compartir entre dispositivos_).
- Los **ajustes** del fork (incluidas las fechas de examen y la meta diaria)
  ya viajan en la configuración de la colección. La **clave de la IA** no
  viaja nunca: está en el perfil local.

¿Por qué no una tabla nueva dentro de `collection.anki2`? Porque AnkiWeb y los
clientes móviles validan y reescriben ese archivo (subida y bajada completas,
comprobación de la base de datos, cambios de esquema), y una tabla
desconocida podría perderse o provocar errores. El archivo aparte no tiene
ese riesgo.

## Organización del código

Código propio del fork (archivos nuevos, sin conflictos con Anki):

| Capa                       | Ruta                                                                                                                                                                                |
| -------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Protobuf (API del backend) | `proto/anki/maxpro.proto` (servicio `MaxproService`, todos los métodos con prefijo `Maxpro`)                                                                                        |
| Rust                       | `rslib/src/maxpro/` (`bulk.rs`, `confidence.rs`, `exam.rs`, `explain.rs`, `goals.rs`, `package.rs`, `quality.rs`, `session.rs`, `settings.rs`, `store.rs`, `sync.rs`, `service.rs`) |
| Python (pylib)             | `pylib/anki/maxpro.py` (`MaxPro(col)`)                                                                                                                                              |
| Qt                         | `qt/aqt/maxpro/` (menú, revisor, sugerencia de botón, pantalla principal, IA, texto de PDF/Markdown, diálogos, marca, lista de páginas web)                                         |
| Svelte/TS                  | `ts/routes/maxpro/` (páginas `bulk-add`, `settings`, `quality` y `exam`, gráfico de calibración, lógica en `lib/`)                                                                  |
| Textos                     | `ftl/maxpro/templates/maxpro.ftl` (inglés) y `ftl/maxpro/<idioma>/maxpro.ftl` (por ahora `es`)                                                                                      |
| Pruebas                    | junto al código Rust, `pylib/tests/test_maxpro.py`, `qt/tests/test_maxpro*.py`, `ts/routes/maxpro/lib/*.test.ts`                                                                    |
| CI                         | `.github/workflows/maxpro.yml`                                                                                                                                                      |

Enganches en archivos de Anki (cada uno marcado con un comentario
`Anki MaxPro`). Son los únicos sitios donde pueden aparecer conflictos al
traer cambios de Anki:

| Archivo                                            | Cambio                                                                                              |
| -------------------------------------------------- | --------------------------------------------------------------------------------------------------- |
| `rslib/src/lib.rs`                                 | `pub mod maxpro;`                                                                                   |
| `rslib/proto/src/lib.rs`                           | `protobuf!(maxpro, "maxpro");`                                                                      |
| `rslib/proto/python.rs`                            | `import anki.maxpro_pb2` en la cabecera generada                                                    |
| `rslib/i18n/gather.rs`                             | leer `ftl/maxpro` además de `ftl/core`                                                              |
| `build/configure/src/rust.rs`                      | añadir `maxpro` al glob de entradas de `ftl`                                                        |
| `qt/aqt/main.py`                                   | llamar a `aqt.maxpro.setup(self)` y usar `branding` en el título                                    |
| `qt/aqt/mediasrv.py`                               | añadir las rutas y métodos de `aqt/maxpro/web.py`                                                   |
| `qt/aqt/webview.py`                                | tipo de vista `MAXPRO` con acceso a la API                                                          |
| `ts/routes/graphs/+page.svelte`                    | añadir `CalibrationGraph` a la lista                                                                |
| `ts/routes/graphs/GraphsPage.svelte`               | `setContext("graphsQuery", …)` para que el gráfico conozca la búsqueda                              |
| `rslib/src/import_export/package/colpkg/export.rs` | añadir la base de datos lateral al `.colpkg` exportado                                              |
| `rslib/src/import_export/package/colpkg/import.rs` | restaurarla al importar un `.colpkg`                                                                |
| `rslib/src/collection/backup.rs`                   | leerla al hacer la copia y añadirla al archivo de copia (cambia la firma de dos funciones privadas) |

Reglas para añadir funciones nuevas:

1. Lógica en Rust dentro de `rslib/src/maxpro/`, con pruebas junto al código.
2. API nueva en `proto/anki/maxpro.proto`, con prefijo `Maxpro`. No tocar los
   `.proto` de Anki.
3. Textos nuevos en `ftl/maxpro/templates/maxpro.ftl` (claves `maxpro-…`) y su
   traducción al menos en `ftl/maxpro/es/maxpro.ftl`. Los demás idiomas usan el
   inglés como respaldo (mecanismo normal de Anki).
4. GUI mediante `gui_hooks` desde `qt/aqt/maxpro/`; evitar editar
   `reviewer.py`, `editor.py`, etc.
5. Si hay que tocar un archivo de Anki, que sea una línea, con comentario
   `Anki MaxPro`, y anotarlo en la tabla de arriba.
6. Nada que cambie el formato de la colección o del protocolo de
   sincronización.

## Cómo traer actualizaciones de Anki (upstream)

Una vez:

```sh
git remote add upstream https://github.com/ankitects/anki.git
```

Cada vez que salga una versión de Anki:

```sh
git fetch upstream --tags
git checkout maxpro-base
git checkout -b sync/anki-<versión>
git merge <etiqueta-de-anki>          # p. ej. 26.10; merge, no rebase, para conservar el historial
# resolver conflictos: solo deberían aparecer en los archivos de la tabla de enganches
just check                             # compilar, formatear, lint y todas las pruebas
```

Consejos:

- Usar `merge` (no `rebase`) para que el historial del fork y el de Anki sigan
  enlazados y las fusiones siguientes sean más fáciles.
- `git config rerere.enabled true` hace que git recuerde cómo se resolvió cada
  conflicto repetido.
- Si Anki cambia un hook que usamos (`gui_hooks`), las pruebas de
  `qt/tests/test_maxpro.py` y el arranque con `just run` lo detectan.
- Si Anki añade a `mediasrv.py` o `webview.py` entradas junto a las nuestras,
  el conflicto es trivial: conservar ambas.
- Los submódulos de traducciones (`ftl/core-repo`, `ftl/qt-repo`) son los de
  Anki; nuestras traducciones están en `ftl/maxpro`, así que nunca chocan.

## CI

`.github/workflows/maxpro.yml` tiene dos trabajos:

- **check**: `just check` en Ubuntu 24.04 en cada push a `main` o
  `maxpro-*`, en cada PR a `main` y a mano. Reutiliza la acción
  `.github/actions/setup-anki` de Anki y cachea `out/`.
- **upstream-sync**: cada lunes (y a mano desde `main`) busca la última
  etiqueta estable de `ankitects/anki` (`AA.MM` o `AA.MM.P`, sin betas), y si
  no está ya fusionada crea la rama `sync/anki-<etiqueta>`, hace `git merge`
  (con `rerere`), la sube y abre un PR contra `main`. Si hay conflictos los
  confirma con sus marcas y abre el PR como borrador con la lista de
  archivos, para resolverlos en local. Después lanza `check` en la rama.

Permisos necesarios:

1. _Settings > Actions > General_: «Read and write permissions» y «Allow
   GitHub Actions to create and approve pull requests». El trabajo declara
   `contents: write`, `pull-requests: write` y `actions: write`.
2. El `GITHUB_TOKEN` por defecto **no puede subir cambios en
   `.github/workflows/`**, y las versiones de Anki suelen tocarlos. Para esos
   casos hay que crear un token de grano fino con permisos de escritura en
   _Contents_, _Pull requests_ y _Workflows_ sobre este repositorio y
   guardarlo como secreto `MAXPRO_SYNC_TOKEN`; el trabajo lo usa si existe.
3. Los PR abiertos con `GITHUB_TOKEN` no disparan otros flujos de trabajo;
   por eso el propio trabajo lanza `check` con `workflow_dispatch`, que sí
   está permitido.

`just check` incluye la comprobación de Anki de que el autor del último
commit figura en `CONTRIBUTORS` (añadirse a ese archivo implica aceptar la
licencia BSD para contribuciones a Anki oficial, así que el fork no lo
toca). En la CI se usa en su lugar la variable `CONTRIBUTORS_BYPASS_EMAILS`
que ya admite Anki: `noreply@anthropic.com` y las direcciones de la
variable de repositorio `MAXPRO_AUTHOR_EMAILS` (separadas por comas). En
local: `CONTRIBUTORS_BYPASS_EMAILS=tu@correo just check`.

El `ci.yml` de Anki se mantiene sin cambios (para no crear conflictos);
si no interesa que se ejecute en el fork se puede desactivar desde la
pestaña _Actions_.

## Licencias

- Anki se distribuye bajo **GNU AGPL v3 o posterior** (ver `LICENSE`); algunas
  partes tienen licencias compatibles indicadas en `LICENSE` y en
  `cargo/licenses.json` y `ts/licenses.json`. El fork mantiene `LICENSE`, los avisos de
  copyright y la atribución a Anki Software LLC y sus colaboradores.
- El código nuevo del fork (incluido el que procede de Memora, que es nuestro)
  se publica también bajo AGPL v3 o posterior, con la misma cabecera que el
  resto del repositorio.
- AGPL obliga a ofrecer el código fuente completo a quien reciba el programa, y
  también a quien lo use a través de una red si se ofrece como servicio (por
  ejemplo, un servidor de sincronización propio basado en este código).
- No se debe copiar código AGPL/GPL de este repositorio a proyectos con otra
  licencia (por ejemplo, PinDesk, que es propietario). La integración con
  programas propietarios debe hacerse entre programas separados mediante
  formatos de archivo abiertos (`.apkg`, `.colpkg`, CSV, JSON) o intents/URL,
  sin enlazar código AGPL dentro de ellos.

## Marca

- «Anki» es una marca de Anki Software LLC. La licencia AGPL cubre el código,
  no la marca: un fork puede usar el código, pero no debe presentarse como el
  Anki oficial ni dar a entender que tiene su respaldo.
- Por ahora la interfaz sigue mostrando «Anki» (lo decide el propietario del
  fork). El nombre visible está centralizado en
  `qt/aqt/maxpro/branding.py` (`PRODUCT_NAME`), que ya usa el título de la
  ventana principal.
- Para publicar el fork con otro nombre habría que, además:
  1. cambiar `PRODUCT_NAME`;
  2. revisar los textos de `ftl/core` y `ftl/qt` que dicen «Anki» refiriéndose
     al programa (no a AnkiWeb, AnkiDroid ni a los formatos `.apkg`), lo mejor
     con traducciones de sustitución en `ftl/maxpro` en lugar de editar las de
     Anki;
  3. cambiar iconos, nombre del instalador (`qt/installer`), la pantalla
     _Acerca de_ y la URL de actualizaciones (`rslib/src/backend/github.rs`
     consulta las versiones de `ankitects/anki`; un fork publicado debería
     apuntar a sus propias versiones o desactivar el aviso);
  4. **no** cambiar identificadores técnicos (carpeta de datos `Anki2`, nombre
     de aplicación Qt, esquema de la colección), para no romper perfiles
     existentes.
- Mientras el nombre no cambie, conviene dejar claro en la página del proyecto
  que es un fork no oficial.

## Riesgos al traer cambios de Anki

- **Formato `.colpkg`/copias**: si Anki cambia `export_collection_file`,
  `import_colpkg` o las funciones de `backup.rs`, el conflicto estará en esas
  líneas marcadas. Si Anki empezara a rechazar entradas desconocidas en el
  zip (hoy no lo hace) habría que mover la base lateral a otra ubicación.
- **Comprobar multimedia**: la regla de que los archivos con `_` se
  conservan es de Anki (`rslib/src/media/check.rs`); la prueba
  `sync_files_are_kept_by_check_media_and_queued_for_upload` avisa si cambia.
- **Modo examen**: usa los campos `desired_retention` y `new_limit_today`
  de `decks.proto`. Si Anki los renombra o cambia su significado, fallan las
  pruebas de `exam.rs`.
- **Ganchos de la GUI** (`deck_browser_will_render_content`,
  `reviewer_did_show_answer`, `sync_will_start`,
  `media_sync_did_start_or_stop`, `profile_did_open`): si desaparecen, el
  arranque con `just run` falla al registrarlos.
- **Botones de respuesta**: la sugerencia busca `button[data-ease=N]` en la
  barra inferior; si Anki cambia ese HTML la sugerencia deja de verse (no
  rompe nada).

## Pruebas y comprobaciones

```sh
just check        # todo: formato, compilación, lint y pruebas
just test-rust    # incluye rslib/src/maxpro
just test-py      # incluye pylib/tests/test_maxpro.py y qt/tests/test_maxpro.py
just test-ts      # incluye ts/routes/maxpro/lib/*.test.ts
just run          # arrancar la versión de desarrollo
```
