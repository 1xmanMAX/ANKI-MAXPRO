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
maxpro-settings-local-data = Las valoraciones de confianza, y las explicaciones que no se guardan en un campo, están en un archivo junto a tu colección ({ $file }). No se sincronizan con AnkiWeb ni se incluyen en las copias de seguridad de Anki.
maxpro-settings-save = Guardar
maxpro-settings-saved = Ajustes guardados.
