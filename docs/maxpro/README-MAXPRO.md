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

| Función                                                                                                                                                                                                                | Dónde                                                           | Datos                                                                                |
| ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| Creación rápida masiva: pegar texto (`pregunta :: respuesta`, tabuladores, `término — definición`, huecos `{{…}}`, bloques `P:`/`R:` o `Q:`/`A:`, listas), vista previa editable y creación en un solo paso deshacible | _Herramientas > MaxPro > Creación rápida masiva_ (Ctrl+Mayús+B) | Notas normales de Anki                                                               |
| Calibración de confianza: antes de ver la respuesta se elige Adivino/Dudo/Bastante seguro/Seguro (25/50/75/95 %), con clic o con las teclas 1-4; curva de calibración en Estadísticas                                  | Revisor y pantalla de Estadísticas                              | Base de datos lateral                                                                |
| «¿Por qué?» (elaboración): botón (o tecla `w`) tras la respuesta para escribir la explicación propia, que se muestra bajo la respuesta en repasos siguientes                                                           | Revisor                                                         | Campo de la nota si su tipo tiene el campo configurado; si no, base de datos lateral |
| Pausas inteligentes: aviso tipo Pomodoro configurable y aviso de fatiga si el acierto reciente cae respecto al inicio de la sesión                                                                                     | Revisor                                                         | Calculado a partir del registro de repasos                                           |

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
  - No se sincroniza con AnkiWeb ni entra en las copias de seguridad de Anki.
    Para conservarla hay que copiar ese archivo (ver ideas futuras).
- **Explicaciones en un campo:** si en los ajustes se indica un nombre de campo
  (por ejemplo `PorQue`) y el tipo de nota lo tiene, la explicación se guarda
  ahí, en HTML, y se sincroniza a todos los dispositivos. Añadir el campo a un
  tipo de nota es decisión del usuario, porque obliga a una sincronización
  completa en un sentido.

¿Por qué no una tabla nueva dentro de `collection.anki2`? Porque AnkiWeb y los
clientes móviles validan y reescriben ese archivo (subida y bajada completas,
comprobación de la base de datos, cambios de esquema), y una tabla
desconocida podría perderse o provocar errores. El archivo aparte no tiene
ese riesgo.

## Organización del código

Código propio del fork (archivos nuevos, sin conflictos con Anki):

| Capa                       | Ruta                                                                                                                  |
| -------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| Protobuf (API del backend) | `proto/anki/maxpro.proto` (servicio `MaxproService`, todos los métodos con prefijo `Maxpro`)                          |
| Rust                       | `rslib/src/maxpro/` (`bulk.rs`, `confidence.rs`, `explain.rs`, `session.rs`, `settings.rs`, `store.rs`, `service.rs`) |
| Python (pylib)             | `pylib/anki/maxpro.py` (`MaxPro(col)`)                                                                                |
| Qt                         | `qt/aqt/maxpro/` (menú, revisor, diálogos, marca, lista de páginas web)                                               |
| Svelte/TS                  | `ts/routes/maxpro/` (páginas `bulk-add` y `settings`, gráfico de calibración, lógica en `lib/`)                       |
| Textos                     | `ftl/maxpro/templates/maxpro.ftl` (inglés) y `ftl/maxpro/<idioma>/maxpro.ftl` (por ahora `es`)                        |
| Pruebas                    | junto al código Rust, `pylib/tests/test_maxpro.py`, `qt/tests/test_maxpro.py`, `ts/routes/maxpro/lib/*.test.ts`       |

Enganches en archivos de Anki (cada uno marcado con un comentario
`Anki MaxPro`). Son los únicos sitios donde pueden aparecer conflictos al
traer cambios de Anki:

| Archivo                              | Cambio                                                                 |
| ------------------------------------ | ---------------------------------------------------------------------- |
| `rslib/src/lib.rs`                   | `pub mod maxpro;`                                                      |
| `rslib/proto/src/lib.rs`             | `protobuf!(maxpro, "maxpro");`                                         |
| `rslib/proto/python.rs`              | `import anki.maxpro_pb2` en la cabecera generada                       |
| `rslib/i18n/gather.rs`               | leer `ftl/maxpro` además de `ftl/core`                                 |
| `build/configure/src/rust.rs`        | añadir `maxpro` al glob de entradas de `ftl`                           |
| `qt/aqt/main.py`                     | llamar a `aqt.maxpro.setup(self)` y usar `branding` en el título       |
| `qt/aqt/mediasrv.py`                 | añadir las rutas y métodos de `aqt/maxpro/web.py`                      |
| `qt/aqt/webview.py`                  | tipo de vista `MAXPRO` con acceso a la API                             |
| `ts/routes/graphs/+page.svelte`      | añadir `CalibrationGraph` a la lista                                   |
| `ts/routes/graphs/GraphsPage.svelte` | `setContext("graphsQuery", …)` para que el gráfico conozca la búsqueda |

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

## Pruebas y comprobaciones

```sh
just check        # todo: formato, compilación, lint y pruebas
just test-rust    # incluye rslib/src/maxpro
just test-py      # incluye pylib/tests/test_maxpro.py y qt/tests/test_maxpro.py
just test-ts      # incluye ts/routes/maxpro/lib/*.test.ts
just run          # arrancar la versión de desarrollo
```
