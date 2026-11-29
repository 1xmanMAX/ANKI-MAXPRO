## Anki MaxPro: cadenas del fork en español.

## Menu

maxpro-menu = MaxPro
maxpro-menu-bulk-add = Creación rápida masiva...
maxpro-menu-settings = Ajustes de MaxPro...
maxpro-menu-calibration = Calibración de confianza

## Quick bulk add

maxpro-bulk-add-title = Creación rápida masiva
maxpro-bulk-add-undo = Creación masiva
maxpro-bulk-add-hint = Pega una tarjeta por línea: «pregunta :: respuesta», «pregunta<tab>respuesta», «término — definición», huecos con {"{{"}texto{"}}"}, bloques P:/R: o un título seguido de una lista.
maxpro-bulk-add-text = Texto
maxpro-bulk-add-deck = Mazo
maxpro-bulk-add-notetype = Tipo de nota
maxpro-bulk-add-cloze-notetype = Tipo de nota para huecos
maxpro-bulk-add-tags = Etiquetas
maxpro-bulk-add-cloze-auto = Automático
maxpro-bulk-add-placeholder = ¿Cuál es la capital de Francia? :: París
maxpro-bulk-add-keep-html = El texto pegado es HTML
maxpro-bulk-add-front = Anverso
maxpro-bulk-add-back = Reverso
maxpro-bulk-add-kind = Tipo
maxpro-bulk-add-kind-basic = Básica
maxpro-bulk-add-kind-cloze = Huecos
maxpro-bulk-add-kind-invalid = Hay que corregirla
maxpro-bulk-add-line = Línea { $line }
maxpro-bulk-add-remove = Quitar
maxpro-bulk-add-preview =
    { $count ->
        [one] Vista previa: { $count } tarjeta
       *[other] Vista previa: { $count } tarjetas
    }
maxpro-bulk-add-skipped =
    { $count ->
        [one] { $count } línea hay que corregirla; se omitirá.
       *[other] { $count } líneas hay que corregirlas; se omitirán.
    }
maxpro-bulk-add-button =
    { $count ->
        [one] Añadir { $count } nota
       *[other] Añadir { $count } notas
    }
maxpro-bulk-add-added =
    { $count ->
        [one] Se añadió { $count } nota.
       *[other] Se añadieron { $count } notas.
    }
maxpro-bulk-add-empty = Pega o escribe texto para ver la vista previa.

## Confidence

maxpro-confidence-prompt = Confianza
maxpro-confidence-guess = Adivino
maxpro-confidence-unsure = Dudo
maxpro-confidence-fairly-sure = Bastante seguro
maxpro-confidence-sure = Seguro
maxpro-confidence-tooltip = ¿Qué probabilidad hay de que aciertes? Elige un nivel (teclas 1-4) para ver la respuesta.
maxpro-confidence-hide-in-deck = Ocultar la confianza en este mazo
maxpro-confidence-show-in-deck = Mostrar la confianza en este mazo

## Calibration graph

maxpro-calibration-title = Calibración de confianza
maxpro-calibration-subtitle = Con qué frecuencia acertaste en cada nivel de confianza elegido. Los puntos sobre la diagonal indican una calibración perfecta.
maxpro-calibration-no-data = Aún no hay valoraciones de confianza. Elige un nivel de confianza antes de ver la respuesta.
maxpro-calibration-confidence-axis = Confianza indicada
maxpro-calibration-accuracy-axis = Acierto real
maxpro-calibration-answers = { $count } respuestas valoradas
maxpro-calibration-brier = Puntuación de Brier: { $score } (0 es perfecto; cuanto menor, mejor)
maxpro-calibration-overconfident = De media tienes un exceso de confianza de { $points } puntos.
maxpro-calibration-underconfident = De media te infravaloras { $points } puntos.
maxpro-calibration-well-calibrated = Tu confianza coincide con tus resultados.
maxpro-calibration-point = { $confidence } % de confianza: { $correct } de { $total } correctas ({ $accuracy } %)

## Why? (elaboration)

maxpro-why-button = ¿Por qué?
maxpro-why-heading = Por qué
maxpro-why-dialog-title = ¿Por qué es esta la respuesta?
maxpro-why-dialog-hint = Explica la respuesta con tus propias palabras. Tu explicación aparecerá bajo la respuesta en los próximos repasos.
maxpro-why-stored-in-field = Se guarda en el campo «{ $field }» de la nota (se sincroniza en todos los dispositivos).
maxpro-why-stored-locally = Se guarda solo en este ordenador.

## Smart breaks

maxpro-break-title = Hora de descansar
maxpro-break-message = Llevas { $minutes } minutos estudiando. Un descanso de { $length } minutos te ayuda a recordar más.
maxpro-break-take = Descansar
maxpro-break-continue = Seguir estudiando
maxpro-break-started = Descanso iniciado. Vuelve dentro de { $minutes } minutos.
maxpro-fatigue-message = Tu acierto bajó del { $baseline } % al { $recent } % en las últimas respuestas. Puede que estés cansado: plantéate un descanso corto.

## Settings

maxpro-settings-title = Ajustes de MaxPro
maxpro-settings-confidence = Calibración de confianza
maxpro-settings-confidence-enabled = Preguntar mi confianza antes de mostrar la respuesta
maxpro-settings-why = Explicaciones «¿Por qué?»
maxpro-settings-why-enabled = Mostrar el botón «¿Por qué?» tras la respuesta
maxpro-settings-why-field = Guardar las explicaciones en este campo si el tipo de nota lo tiene
maxpro-settings-why-field-hint = Déjalo vacío para guardar las explicaciones solo en este ordenador. Con un nombre de campo (por ejemplo «PorQue»), las notas cuyo tipo tenga ese campo guardan ahí la explicación y se sincroniza en todos los dispositivos.
maxpro-settings-breaks = Pausas inteligentes
maxpro-settings-break-enabled = Recordarme que descanse
maxpro-settings-break-interval = Minutos de estudio antes de un descanso
maxpro-settings-break-length = Duración del descanso en minutos
maxpro-settings-fatigue-enabled = Avisarme si baja mi porcentaje de acierto
maxpro-settings-fatigue-window = Respuestas en cada grupo comparado
maxpro-settings-fatigue-drop = Caída de acierto que activa el aviso (puntos porcentuales)
maxpro-settings-save = Guardar
maxpro-settings-saved = Ajustes guardados.

## Fase 3: menú

maxpro-menu-quality = Revisión de calidad de tarjetas...
maxpro-menu-exam = Modo examen...
maxpro-menu-ai-settings = Ajustes de generación con IA...

## Sugerencia de botón

maxpro-hint-wrong = Sugerencia: { $button } (la respuesta escrita no coincide)
maxpro-hint-lucky = Sugerencia: { $button } (acertaste, pero con poca confianza)
maxpro-hint-if-correct-low = Si acertaste: { $button } (no estabas seguro)
maxpro-hint-confident = Si acertaste: { $button }
maxpro-hint-fast-and-sure = Si acertaste: { $button } (seguro y rápido)

## Pantalla principal

maxpro-home-today = Hoy: { $done } / { $goal } respuestas
maxpro-home-streak =
    { $days ->
        [one] Racha: { $days } día
       *[other] Racha: { $days } días
    }
maxpro-home-grace = días de gracia usados esta semana: { $used } de { $total }
maxpro-home-exam =
    { $days ->
        [0] Examen: { $deck } es hoy
        [one] Examen: { $deck } en { $days } día
       *[other] Examen: { $deck } en { $days } días
    }

## Ajustes

maxpro-settings-suggestion = Sugerencia de botón
maxpro-settings-suggestion-enabled = Resaltar el botón que corresponde a tu confianza y al resultado (por ejemplo, Difícil tras acertar adivinando)
maxpro-settings-sync = Compartir entre dispositivos
maxpro-settings-sync-enabled = Compartir las valoraciones de confianza y las explicaciones mediante la carpeta de multimedia
maxpro-settings-sync-hint = Cada dispositivo escribe archivos _maxpro_… en la carpeta de multimedia, que AnkiWeb sincroniza como multimedia. «Comprobar multimedia» los conserva. Los demás clientes de Anki simplemente los transportan.
maxpro-settings-goal = Meta diaria y racha
maxpro-settings-goal-enabled = Mostrar la meta diaria y la racha en la pantalla principal
maxpro-settings-goal-answers = Respuestas al día
maxpro-settings-goal-grace = Días de gracia por semana (días sin cumplir que no rompen la racha)
maxpro-settings-exam-max-retention = Retención deseada el día del examen (%)
maxpro-settings-local-data-v2 = Las valoraciones de confianza, y las explicaciones que no se guardan en un campo, están en un archivo junto a tu colección ({ $file }). Se incluye en las copias de seguridad y en las exportaciones .colpkg, y se comparte entre dispositivos mediante la carpeta de multimedia si está activado arriba.

## Revisión de calidad

maxpro-quality-title = Revisión de calidad de tarjetas
maxpro-quality-hint = Comprobaciones basadas en las «20 reglas para formular el conocimiento»: tarjetas cortas, huecos para las listas, sin preguntas de sí/no ni ambiguas, sin casi duplicados y revisión de las sanguijuelas. No se cambia nada hasta que actúes.
maxpro-quality-search = Búsqueda
maxpro-quality-run = Comprobar
maxpro-quality-checked =
    { $count ->
        [one] { $count } nota comprobada.
       *[other] { $count } notas comprobadas.
    }
maxpro-quality-truncated = Solo se muestran los primeros problemas; acota la búsqueda para ver el resto.
maxpro-quality-empty = No se han encontrado problemas.
maxpro-quality-question = Pregunta
maxpro-quality-reason = Problema
maxpro-quality-kind-long-question = Pregunta larga ({ $chars } caracteres): divídela en tarjetas más pequeñas.
maxpro-quality-kind-long-answer = Respuesta larga ({ $chars } caracteres): pregunta un dato cada vez.
maxpro-quality-kind-enumeration = Lista de { $items } elementos sin huecos: usa un hueco por elemento o varias tarjetas.
maxpro-quality-kind-yes-no = Respuesta sí/no: pregunta por el dato en sí, para no poder adivinar.
maxpro-quality-kind-ambiguous = Misma pregunta que otra nota con distinta respuesta: añade contexto.
maxpro-quality-kind-near-duplicate = Parecida en un { $percent } % a otra nota: fusiona o borra una.
maxpro-quality-kind-leech = Sanguijuela ({ $lapses } fallos): reescríbela, añade una regla mnemotécnica o suspéndela.
maxpro-quality-short-long-question = Pregunta larga
maxpro-quality-short-long-answer = Respuesta larga
maxpro-quality-short-enumeration = Lista
maxpro-quality-short-yes-no = Sí/no
maxpro-quality-short-ambiguous = Ambigua
maxpro-quality-short-near-duplicate = Casi duplicada
maxpro-quality-short-leech = Sanguijuela
maxpro-quality-edit = Editar
maxpro-quality-edit-other = Otra nota
maxpro-quality-tag = Etiquetar para revisar
maxpro-quality-suspend = Suspender
maxpro-quality-select-all = Seleccionar todo
maxpro-quality-done =
    { $count ->
        [one] Hecho ({ $count } nota).
       *[other] Hecho ({ $count } notas).
    }

## Modo examen

maxpro-exam-title = Modo examen
maxpro-exam-hint = Indica la fecha del examen de un mazo. A medida que se acerca, su retención deseada sube poco a poco hasta el valor de los ajustes, y el límite de tarjetas nuevas de hoy aumenta si hace falta para ver todas a tiempo. Cuando pasa el examen, el mazo vuelve a la normalidad.
maxpro-exam-deck = Mazo
maxpro-exam-date = Fecha del examen
maxpro-exam-set = Fijar
maxpro-exam-remove = Quitar
maxpro-exam-none = No hay exámenes fijados.
maxpro-exam-days-left =
    { $days ->
        [0] Hoy
        [one] Queda { $days } día
       *[other] Quedan { $days } días
    }
maxpro-exam-retention = Retención deseada: { $planned } % (normalmente { $base } %)
maxpro-exam-new = Tarjetas nuevas: { $new } de { $total }
maxpro-exam-new-per-day = Nuevas al día necesarias: { $needed } (preajuste: { $preset })
maxpro-exam-recall = Recuerdo previsto el día del examen si dejaras de estudiar ahora: { $percent } %
maxpro-exam-weak = Tarjetas débiles (menos del 80 % el día del examen): { $count }
maxpro-exam-weak-deck = Estudiar las débiles
maxpro-exam-weak-deck-name = Examen - tarjetas débiles
maxpro-exam-fsrs-off = FSRS está desactivado: la retención deseada solo influye en la programación con FSRS activado (Opciones del mazo).
maxpro-exam-forecast = Previsión hasta el examen
maxpro-exam-forecast-reviews = Repasos programados
maxpro-exam-forecast-new = Nuevas previstas

## Generación con IA

maxpro-ai-title = Generar con IA
maxpro-ai-hint = Pega un texto o elige un archivo PDF o Markdown. Las tarjetas aparecen en la vista previa de abajo, donde puedes editarlas antes de añadirlas.
maxpro-ai-source = Texto de origen
maxpro-ai-generate = Generar tarjetas
maxpro-ai-generating = Generando…
maxpro-ai-pick-file = Elegir PDF o Markdown…
maxpro-ai-settings = Ajustes de IA…
maxpro-ai-not-configured = Configura primero un proveedor y tu clave de API en Ajustes de IA.
maxpro-ai-error = No se pudieron generar las tarjetas: { $error }
maxpro-ai-file-error = No se pudo leer el archivo: { $error }
maxpro-ai-file-loaded = Cargado { $name }.
maxpro-ai-settings-title = Generación de tarjetas con IA
maxpro-ai-provider = Proveedor
maxpro-ai-provider-openai = OpenAI o servidor compatible
maxpro-ai-provider-mock = Simulado (sin conexión, para pruebas)
maxpro-ai-base-url = Dirección de la API
maxpro-ai-model = Modelo
maxpro-ai-api-key = Clave de API
maxpro-ai-max-cards = Máximo de tarjetas por petición
maxpro-ai-language = Idioma de las tarjetas (vacío: el del texto)
maxpro-ai-key-local = La clave se guarda solo en el perfil de este ordenador. Nunca se guarda en la colección, nunca se sincroniza y nunca entra en las exportaciones. El texto que envíes va al proveedor que elijas.
