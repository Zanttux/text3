# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = Archivo
file-open = Abrir…
file-save = Guardar
status-tabs = { $count ->
    [one] Una pestaña
   *[other] { $count } pestañas
    }
error-open = No se ha podido abrir { $name }.
menu-edit = Edición
file-new = Nueva pestaña
file-save-as = Guardar como…
edit-undo = Deshacer
edit-redo = Rehacer
edit-select-all = Seleccionar todo
untitled = Sin título
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = Lín. { $line }, col. { $column }
status-selections = { $count ->
    [one] 1 selección
   *[other] { $count } selecciones
    }
status-saved = { $name } guardado
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 con BOM
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Finales de línea mixtos
editor-accessible-name = Editor de texto
button-save = Guardar
button-dont-save = No guardar
button-cancel = Cancelar
button-apply = Aplicar
button-ok = Aceptar
button-overwrite = Sobrescribir
button-save-as = Guardar como…
dialog-unsaved-title = ¿Guardar los cambios en { $name }?
dialog-unsaved-body = Si no guardas los cambios, se perderán.
dialog-conflict-title = { $name } ha cambiado en el disco
dialog-conflict-body = Otro programa ha modificado este archivo después de abrirlo. Si lo sobrescribes, se reemplazarán esos cambios.
dialog-readonly-title = { $name } es de solo lectura
dialog-readonly-body = Guarda una copia con otro nombre.
error-open-encoding = { $name } no es texto UTF-8 ni UTF-16. No se ha abierto, por lo que su contenido no ha cambiado. Usa Archivo > Volver a abrir con codificación para elegir su codificación.
error-save = No se ha podido guardar { $name }: { $reason }
menu-window = Ventana
edit-cut = Cortar
edit-copy = Copiar
edit-paste = Pegar
app-quit = Salir de Text³
app-hide = Ocultar Text³
app-hide-others = Ocultar otros
app-show-all = Mostrar todo
window-minimize = Minimizar
window-zoom = Zoom
status-recovered = Se han restaurado los cambios no guardados de la última sesión
status-recovery-failed = No se ha podido guardar una copia de recuperación: { $reason }
status-hot-exit-failed = No se han podido conservar los cambios sin guardar para el siguiente inicio ({ $reason }); se preguntará por ellos.
status-hot-exit-too-large = { $name } es demasiado grande para conservarlo hasta el siguiente inicio; se preguntará por él.
end-session-saving = Conservando los cambios sin guardar para el próximo inicio
quit-waiting-unsaved = Text³ se cerrará cuando tus cambios sin guardar se hayan conservado para el próximo inicio.
quit-waiting-history = Text³ se cerrará cuando { $name } esté en el historial local. Vuelve a salir para cerrar ahora.
quit-waiting-history-clear = Text³ se cerrará cuando se haya borrado el historial local. Vuelve a salir para cerrar ahora.
status-restored-changed = { $name } ha cambiado en el disco después de conservar tus cambios sin guardar. Tu texto está en la pestaña; el archivo no se ha tocado.
status-restored-missing = { $name } ya no está en el disco. Tu texto sin guardar se conserva en la pestaña; al guardar se vuelve a crear el archivo.
edit-duplicate-line = Duplicar línea
edit-delete-line = Eliminar línea
edit-join-lines = Unir líneas
edit-move-line-up = Subir línea
edit-move-line-down = Bajar línea
file-close-tab = Cerrar pestaña
file-reopen-tab = Volver a abrir pestaña cerrada
window-next-tab = Pestaña siguiente
window-prev-tab = Pestaña anterior
tab-close = Cerrar pestaña
tab-missing-on-disk = No se encuentra en el disco
tab-read-only = Solo lectura
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Desplazar pestañas a la izquierda
tabs-scroll-right = Desplazar pestañas a la derecha
edit-find = Buscar…
edit-find-next = Buscar siguiente
edit-find-prev = Buscar anterior
edit-replace = Reemplazar…
find-placeholder = Buscar
replace-placeholder = Reemplazar por
find-match-case = Coincidir mayúsculas y minúsculas
find-whole-word = Palabra completa
find-regex = Expresión regular
find-no-results = Sin resultados
find-count = { $total ->
    [one] 1 coincidencia
   *[other] { $total } coincidencias
    }
find-count-current = { $current } de { $total }
find-prev = Coincidencia anterior
find-next = Coincidencia siguiente
find-close = Cerrar búsqueda
folder-close = Cerrar búsqueda en carpeta
replace-one = Reemplazar
replace-all = Reemplazar todo
status-replaced = { $count ->
    [one] Se ha reemplazado 1 coincidencia
   *[other] Se han reemplazado { $count } coincidencias
    }
language-plain = Texto sin formato
menu-view = Visualización
app-settings = Ajustes…
menu-zoom = Zoom
view-zoom-in = Ampliar
view-zoom-out = Reducir
view-zoom-reset = Tamaño real
settings-title = Ajustes
settings-font-size = Tamaño de letra
settings-font-size-value = { $size } pt
settings-tab-width = Ancho de tabulación
settings-insert-spaces = Insertar espacios al pulsar Tab
settings-theme = Tema
settings-theme-system = Según el sistema
settings-theme-system-detail = Sigue el modo claro, oscuro o de alto contraste del sistema.
settings-theme-open-folder = Abrir carpeta de temas
settings-theme-import = Importar tema…
settings-theme-import-hint = Elige un archivo .tmTheme de TextMate o un tema de color de VS Code (.json). Se convierte una sola vez en un archivo .theme, que se guarda en la carpeta de temas.
settings-theme-import-done = Importado como { $file }. Colores: { $colours }. Ajustes no usados: { $dropped }.
settings-theme-import-failed = No se ha podido importar { $name }: { $reason }
settings-theme-import-too-large = El archivo ocupa más de 1 MiB.
settings-theme-import-invalid = El archivo no es un .tmTheme de TextMate ni un tema de color de VS Code.
settings-theme-import-no-colours = El tema no tiene colores que Text³ pueda usar.
settings-theme-import-no-folder = No hay carpeta de ajustes.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Mostrar flechas para desplazar las pestañas
settings-tab-scroll-arrows-detail = Las flechas aparecen a la izquierda de las pestañas cuando no caben todas.
settings-theme-folder-failed = No se ha podido abrir la carpeta de temas: { $reason }
settings-theme-light = Claro
settings-theme-dark = Oscuro
settings-restore-session = Volver a abrir los archivos de la última sesión
settings-hot-exit = Recordar los cambios sin guardar al salir
settings-hot-exit-detail = Al salir, no se pregunta por cada pestaña sin guardar. Las pestañas sin guardar o sin título reaparecen con su texto la próxima vez que abras Text³, aunque esté desactivada la opción de volver a abrir los archivos de la última sesión. Al cerrar una sola pestaña, sí se pregunta.
settings-auto-save = Guardar archivos automáticamente
settings-auto-save-detail = Guarda un archivo que ya tiene nombre al salir de su pestaña o de la ventana y tras una breve pausa al escribir. Un archivo que ha cambiado en el disco nunca se reemplaza.
settings-language = Idioma
settings-language-system = Según el sistema
settings-language-note = Los cambios de idioma se aplican al reiniciar Text³.
settings-save-failed = No se han podido guardar los ajustes: { $reason }
tools-export-settings = Exportar ajustes…
tools-import-settings = Importar ajustes…
settings-file-filter = Ajustes de Text³
settings-exported = Ajustes exportados.
settings-exported-macros = Ajustes exportados. Las macros incluyen el texto escrito al grabarlas.
settings-export-failed = Ajustes no exportados: { $reason }
settings-import-failed = Ajustes no importados: { $reason }
settings-import-other = el archivo está dañado o no es un archivo de ajustes exportado
settings-import-newer = el archivo se exportó con una versión posterior de Text³
settings-import-macros-full = habría demasiadas macros
settings-import-same = Estos ajustes ya están en uso.
settings-import-title = ¿Importar ajustes?
settings-import-button = Importar
settings-import-changes = Ajustes que cambian: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = y { $count } más
settings-import-shortcuts = Atajos que cambian: { $count }
settings-import-themes = Temas: { $added } se añaden, { $replaced } se reemplazan
settings-import-languages = Lenguajes: { $added } se añaden, { $replaced } se reemplazan
settings-import-recipes = Recetas: { $added } se añaden, { $replaced } se reemplazan
settings-import-macros = Macros: { $added } se añaden, { $replaced } se reemplazan
settings-import-note = No se elimina nada. Solo contiene datos. No se ejecuta código.
settings-import-backup = Los ajustes actuales se guardan primero como { $file }. Para volver, importa ese archivo. Lo añadido se conserva.
settings-import-no-backup = no se han podido guardar primero los ajustes actuales: { $reason }
settings-import-left = { $reason }. Ya cambiado: { $items }
settings-imported = Ajustes importados.
settings-value-on = Sí
settings-value-off = No
view-command-palette = Paleta de comandos…
palette-placeholder = Escribe un comando
view-markdown-source = Código Markdown
view-markdown-split = Código y vista previa de Markdown
view-markdown-preview = Vista previa de Markdown
preview-too-large = Este documento es demasiado grande para la vista previa.
preview-mermaid-unsupported-type = Tipo de diagrama no compatible; se muestra el código.
preview-mermaid-unsupported-syntax = El diagrama usa una sintaxis que no se puede dibujar; se muestra el código.
preview-mermaid-too-large = El diagrama es demasiado grande para dibujarlo; se muestra el código.
menu-tools = Herramientas
menu-encoding = Codificación
menu-format = Formatear y validar
menu-clean-lines = Ordenar y limpiar líneas
menu-case = Cambiar mayúsculas/minúsculas
menu-convert = Convertir
menu-line-endings = Finales de línea
menu-indentation = Sangría
menu-compare = Comparar
menu-macros = Macros
menu-folding = Contraer y expandir
menu-panes = Paneles
menu-lines = Líneas
menu-cursors = Varios cursores
menu-record-macro = Grabar macro
menu-stop-macro = Detener grabación de macro
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = Validar JSON
tools-json-format = Formatear JSON
tools-json-minify = Compactar JSON
tools-sort-lines = Ordenar líneas
tools-sort-lines-desc = Ordenar líneas de forma descendente
tools-sort-lines-natural = Ordenar líneas en orden natural
tools-sort-lines-ignoring-case = Ordenar líneas sin distinguir mayúsculas
tools-unique-lines = Eliminar líneas duplicadas
tools-trim-trailing = Eliminar espacios al final de línea
tools-upper-case = Mayúsculas
tools-lower-case = Minúsculas
tools-title-case = Mayúsculas iniciales
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Codificar Base64
tools-base64-decode = Decodificar Base64
tools-url-encode = Codificar URL
tools-url-decode = Decodificar URL
tools-timestamp-utc = Convertir marca de tiempo (UTC)
tools-timestamp-local = Convertir marca de tiempo (local)
tools-uuid-insert = Insertar UUID
tools-base64-error = Base64 no válido: carácter inesperado en la posición { $position }
tools-base64-not-text = El Base64 decodificado no es texto UTF-8 válido
tools-url-error = Codificación porcentual no válida en la posición { $position }
tools-timestamp-error = No es una marca de tiempo Unix ni una fecha ISO 8601
tools-convert-partial = { $count ->
    [one] No se ha podido convertir 1 selección; no se ha cambiado nada
   *[other] No se han podido convertir { $count } selecciones; no se ha cambiado nada
}
tools-too-large = La selección es demasiado grande para convertir (límite 10 MB)
tools-timestamp-done = Convertido con { $zone }
tools-zone-local = hora local (UTC{ $offset })
tools-to-lf = Convertir finales de línea a LF
tools-to-crlf = Convertir finales de línea a CRLF
tools-indent-default = Usar la sangría predeterminada
tools-indent-spaces = Sangrar con espacios
tools-indent-tabs = Sangrar con tabulaciones
tools-indent-width-2 = Ancho de tabulación: 2
tools-indent-width-4 = Ancho de tabulación: 4
tools-indent-width-8 = Ancho de tabulación: 8
tools-indent-to-spaces = Convertir la sangría en espacios
tools-indent-to-tabs = Convertir la sangría en tabulaciones
tools-indent-settings = Ajustes de sangría…
tools-choose-language = Elegir lenguaje de sintaxis…
tools-open-link = Abrir enlace…
tools-json-valid = El JSON es válido
tools-done = Hecho. Deshacer lo revierte.
tools-no-change = No hay nada que cambiar
tools-json-error = JSON no válido en la línea { $line }, columna { $column }: { $reason }
json-reason-unterminated-string = cadena sin terminar
json-reason-invalid-u-escape = secuencia de escape \u no válida
json-reason-invalid-escape = secuencia de escape no válida
json-reason-control-character-in-string = carácter de control en la cadena
json-reason-invalid-number = número no válido
json-reason-unexpected-character = carácter inesperado
json-reason-unexpected-content-after-the-value = contenido inesperado después del valor
json-reason-unexpected-comma = coma inesperada
json-reason-expected-a-string-key = se esperaba una clave de tipo cadena
json-reason-expected = se esperaba ':'
json-reason-expected-or-a-closing-bracket = se esperaba ',' o un corchete de cierre
json-reason-expected-a-value = se esperaba un valor
json-reason-empty-document = documento vacío
json-reason-unexpected-end-of-input = fin de entrada inesperado
json-reason-too-deeply-nested-to-format = anidamiento demasiado profundo para formatear
tools-compare = Comparar con otra pestaña…
compare-need-two = Abre otra pestaña para comparar.
compare-pick-placeholder = Comparar { $name } con
compare-count = { $count ->
    [0] Sin diferencias
    [one] 1 cambio
   *[other] { $count } cambios
    }
compare-to-left = Copiar este cambio a la izquierda
compare-to-right = Copiar este cambio a la derecha
compare-stale = Un documento ha cambiado durante la comparación. Se ha actualizado la comparación; inténtalo de nuevo.
view-structured = Vista estructurada (CSV, JSON, XML, YAML)
csv-delimiter = Delimitador
csv-delimiter-comma = Coma
csv-delimiter-semicolon = Punto y coma
csv-delimiter-tab = Tabulación
csv-delimiter-pipe = Barra vertical
csv-rows = { $count ->
    [one] 1 fila
   *[other] { $count } filas
    }
csv-unterminated = Comillas sin cerrar a partir de la línea { $line }
csv-truncated = Se muestran las primeras 200.000 filas
csv-edit-cell = Editar celda
csv-insert-row-below = Insertar fila debajo
csv-delete-row = Eliminar fila
csv-read-only = Archivo de solo lectura: la cuadrícula no se puede editar
json-more = … { $count } más
json-edit-value = Editar valor
json-rename-key = Cambiar nombre de clave
json-add-after = Añadir después
json-add-inside = Añadir dentro
json-delete-node = Eliminar
json-read-only = Archivo de solo lectura: el árbol no se puede editar
json-invalid-value = No es un valor JSON válido
json-duplicate-key = El objeto ya tiene una clave con este nombre
xml-edit-value = Editar valor
xml-edit-text = Editar texto
xml-rename = Cambiar nombre
xml-add-attribute = Añadir atributo
xml-add-child = Añadir elemento hijo
xml-add-after = Añadir después
xml-delete = Eliminar
xml-invalid-name = No es un nombre XML válido
xml-duplicate-attribute = El elemento ya tiene un atributo con este nombre
xml-not-well-formed = Este cambio haría que el XML no fuera válido
yaml-not-preserved = Este cambio alteraría otras partes del YAML
yaml-key-too-long = Una clave puede tener como máximo 1024 caracteres
yaml-read-only-flow = El estilo de flujo (escrito entre corchetes) aún no se puede editar en el árbol
yaml-read-only-anchor = Los valores con un ancla (&) no se pueden editar en el árbol
yaml-read-only-tag = Los valores con una etiqueta (!) no se pueden editar en el árbol
yaml-read-only-alias = Los alias (*) no se pueden editar en el árbol
yaml-read-only-block-scalar = Los bloques de texto (| o >) aún no se pueden editar en el árbol
yaml-read-only-complex-key = Las claves complejas no se pueden editar en el árbol
yaml-read-only-document = Solo se puede editar el primer documento en el árbol
yaml-read-only-layout = Esta entrada comparte sus líneas con otro contenido y no se puede cambiar aquí
yaml-read-only-only-child = La única entrada no se puede eliminar
dialog-open-link-title = ¿Abrir este enlace en el navegador web?
dialog-open-mail-title = ¿Abrir esta dirección en su programa de correo?
dialog-open-link-host = Lleva a: { $host }
button-open = Abrir
link-blocked = Por seguridad, este tipo de enlace no se abre.
open-link-none = No hay ninguna dirección web ni de correo en el cursor.
link-not-found = No se ha encontrado el archivo enlazado: { $target }
enc-windows-1252 = Europeo occidental
enc-iso-8859-15 = Europeo occidental
enc-windows-1250 = Europeo central
enc-iso-8859-2 = Europeo central
enc-windows-1251 = Cirílico
enc-koi8-r = Cirílico
enc-windows-1253 = Griego
enc-windows-1254 = Turco
enc-windows-1255 = Hebreo
enc-windows-1256 = Árabe
enc-windows-1257 = Báltico
enc-windows-874 = Tailandés
enc-shift_jis = Japonés
enc-euc-jp = Japonés
enc-gb18030 = Chino simplificado
enc-big5 = Chino tradicional
enc-euc-kr = Coreano
file-reopen-encoding = Volver a abrir con codificación…
file-save-encoding = Guardar con codificación…
encoding-reopen-title = Volver a abrir con codificación
encoding-save-title = Guardar con codificación
encoding-not-exact = Esta codificación no puede abrir el archivo sin modificarlo: { $reason }
encoding-unencodable = «{ $character }» no se puede guardar como { $encoding }. Elige otra codificación o modifica el texto; no se ha escrito nada.
encoding-save-first = Guarda o deshaz los cambios antes de volver a abrir con otra codificación.
image-remote = Las imágenes remotas no se cargan.
image-blocked = Solo se muestran las imágenes de la carpeta de este documento.
image-unsupported = Formato de imagen no compatible.
image-too-large = La imagen es demasiado grande para mostrarla.
image-unreadable = No se ha podido leer la imagen.
settings-theme-high-contrast = Alto contraste oscuro
settings-theme-high-contrast-light = Alto contraste claro
view-fold = Contraer
view-unfold = Expandir
view-unfold-all = Expandir todo
settings-shortcuts = Atajos de teclado
settings-keymap-preset = Conjunto de atajos
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Cambiar
settings-shortcut-reset = Restablecer
settings-shortcut-press = Pulsa un atajo… (Esc para cancelar)
settings-shortcut-moved = Atajo movido desde:
edit-find-in-folder = Buscar en carpeta…
folder-search-placeholder = Buscar en carpeta
folder-search-ignored = Buscar en archivos ignorados
folder-search-ignored-detail = Busca también en lo que indica .gitignore y en carpetas de compilación como target. Los archivos ocultos se siguen omitiendo.
folder-search-ignored-count = Elementos ignorados sin buscar: { $count }
folder-search-run = Buscar
folder-search-stop = Detener
folder-search-no-folder = Elegir carpeta
folder-search-summary = { $count ->
    [one] 1 coincidencia
   *[other] { $count } coincidencias
    } en { $files ->
    [one] 1 archivo
   *[other] { $files } archivos
    }
app-check-updates = Buscar actualizaciones…
update-checking = Buscando actualizaciones…
update-up-to-date = Text³ { $version } es la versión más reciente.
update-no-releases = Todavía no se ha publicado ninguna versión de Text³.
update-failed = No se han podido buscar actualizaciones: { $reason }
update-invalid = respuesta inesperada
update-available-title = Text³ { $version } está disponible
update-available-body = Abre la página de descarga para obtenerla. Text³ no descarga ni instala nada por sí mismo.
update-open-page = Abrir página de descarga
update-later = Más tarde
settings-check-updates = Buscar actualizaciones
settings-check-updates-detail = Consulta github.com una vez al día para saber cuál es la compilación más reciente de este canal. No se envía nada más.
first-run-check-updates = Buscar actualizaciones una vez al día
first-run-check-updates-detail = Consulta github.com para saber cuál es la última versión publicada. No se envía nada más. Puedes cambiarlo más tarde en Ajustes › General.
first-run-check-updates-nightly-detail = Busca compilaciones nocturnas, que se crean con cada cambio y no se prueban igual que las versiones estables. Consulta github.com una vez al día. No se envía nada más. Puedes cambiarlo más tarde en Ajustes › General.
settings-updates-off = Desactivado
settings-updates-stable = Versiones estables
settings-updates-nightly = Compilaciones nocturnas
settings-updates-nightly-detail = Las compilaciones nocturnas se crean con cada cambio y no se prueban igual que las versiones estables. Consulta github.com una vez al día. No se envía nada más.
update-status-available = Text³ { $version } está disponible
update-status-nightly = Hay una compilación nocturna más reciente ({ $date })
update-nightly-title = Hay una compilación nocturna más reciente
update-nightly-body = Compilada el { $date }. Abre la página de descarga para obtenerla. Text³ no descarga ni instala nada por sí mismo.
file-local-history = Historial local…
menu-local-history = Historial local
file-clear-history = Borrar historial local…
history-title = Historial local de { $name }
history-open = Abrir
history-restore = Restaurar
history-empty = Aún no hay versiones guardadas. Se conserva una copia cada vez que guardas.
history-unreadable = No se ha podido leer esta versión.
history-just-now = Ahora mismo
history-minutes-ago = { $count ->
    [one] hace 1 minuto
   *[other] hace { $count } minutos
    }
history-hours-ago = { $count ->
    [one] hace 1 hora
   *[other] hace { $count } horas
    }
history-days-ago = { $count ->
    [one] hace 1 día
   *[other] hace { $count } días
    }
history-purge-title = ¿Borrar todo el historial local?
history-purge-body = Las copias guardadas de todos los archivos se borran de este ordenador. Tus archivos no se modifican.
history-purge-confirm = Borrar historial
history-purged = Historial local borrado.
settings-local-history = Conservar el historial local de los archivos guardados
settings-local-history-detail = Conserva hasta 50 versiones por archivo durante 30 días, solo en este ordenador.
file-open-log = Abrir en el visor de registros…
log-lines = { $count ->
    [one] 1 línea
   *[other] { $count } líneas
    }
log-indexing = Leyendo… { $percent } %
log-matches = { $count ->
    [one] 1 línea coincidente
   *[other] { $count } líneas coincidentes
    }
log-filter-hint = Filtrar líneas
log-bad-pattern = Patrón no válido
log-follow = Seguir
log-opened-large = { $name } es grande, así que se abrió en solo lectura en el visor de registros.
tab-pin = Fijar pestaña
tab-unpin = Desfijar pestaña
edit-add-cursor-above = Añadir cursor arriba
edit-add-cursor-below = Añadir cursor abajo
edit-add-cursors-to-line-ends = Añadir cursores al final de las líneas
view-word-wrap = Ajuste de línea
view-check-spelling = Revisar ortografía
menu-go-to = Ir a
edit-next-spelling-error = Error ortográfico siguiente
edit-prev-spelling-error = Error ortográfico anterior
spell-no-suggestions = Sin sugerencias
spell-add = Añadir al diccionario
spell-ignore = Ignorar en este documento
spell-no-errors = No hay errores ortográficos.
spell-dictionary-add-failed = No se pudo añadir la palabra: { $error }. Las palabras guardadas no han cambiado. Comprueba el archivo del diccionario personal e inténtalo de nuevo.
spell-search-paused = Todavía buscando errores ortográficos. Pulsa { $shortcut } de nuevo para continuar.
spell-search-paused-no-shortcut = Todavía buscando errores ortográficos. Elige { $command } de nuevo para continuar.
spell-misspelled = Mal escrito: { $word }. Sugerencias: { $suggestions }.
spell-misspelled-no-suggestions = Mal escrito: { $word }. Sin sugerencias.
spell-needs-dictionary = La revisión ortográfica necesita un diccionario Hunspell. Instala uno para tu idioma (por ejemplo hunspell-es).
spell-needs-windows-language = La revisión ortográfica necesita un idioma de Windows con ortografía. Añade uno en Configuración › Hora e idioma › Idioma y región.
spell-unavailable = La revisión ortográfica aún no está disponible en este sistema.
settings-spelling-language = Idioma del corrector ortográfico
settings-spelling-match = Auto (sus idiomas)
view-minimap = Minimapa
view-invisible-characters = Caracteres invisibles
status-invisibles-on = Caracteres invisibles mostrados.
status-invisibles-off = Caracteres invisibles ocultos.
view-indent-guides = Guías de sangría
status-indent-guides-on = Guías de sangría mostradas.
status-indent-guides-off = Guías de sangría ocultas.
view-column-guide = Guía de columna
status-wrap-on = Las líneas largas se ajustan ahora al ancho de la ventana.
status-wrap-off = Las líneas largas ya no se ajustan.
settings-word-wrap = Ajustar las líneas largas
settings-minimap = Mostrar minimapa
settings-invisibles = Mostrar caracteres invisibles
settings-indent-guides = Mostrar guías de sangría
settings-indent-guides-detail = En archivos de código, configuración y datos.
settings-color-swatches = Mostrar muestras de color
settings-column-guide = Mostrar una guía de columna
settings-guide-column = Columna de la guía
settings-suggest-words = Sugerir palabras al escribir código
settings-suggest-words-detail = A partir de la tercera letra, muestra las palabras de tus pestañas abiertas y las palabras clave del lenguaje que coinciden. En Markdown y texto sin formato, usa Completar palabra en el menú Edición.
settings-close-pairs = Cerrar paréntesis y comillas automáticamente
settings-close-pairs-detail = En archivos de código, configuración y datos. También cierra las etiquetas HTML y XML. Con texto seleccionado, el paréntesis o la comilla que escribas lo rodea.
settings-mark-word = Marcar otras apariciones de la palabra seleccionada
edit-go-to-line = Ir a la línea…
edit-go-to-heading = Ir al encabezado…
edit-go-to-matching-bracket = Ir al paréntesis correspondiente
edit-select-inside-brackets = Seleccionar el contenido entre paréntesis
bracket-no-match = No se encontró el paréntesis correspondiente.
goto-line-hint = Línea o línea:columna
goto-line-note = { $count ->
    [one] El documento tiene 1 línea.
   *[other] El documento tiene { $count } líneas.
    }
goto-line-invalid = Introduce un número de línea, seguido opcionalmente de :columna.
goto-heading-hint = Escribe para filtrar los encabezados
goto-heading-none = Este documento no tiene encabezados.
edit-goto-anything = Ir a cualquier cosa…
goto-anything-hint = Nombre de archivo, o :línea, @símbolo, #texto
goto-anything-line = Ir a la línea { $line }
goto-anything-open = abierto
goto-anything-scanning = Listando archivos de { $folder }…
goto-anything-scanned = Archivos en { $folder }: { $count }
goto-anything-ignored = Elementos ignorados sin mostrar: { $count }
goto-anything-limit = Solo se muestran los primeros { $max } archivos de { $folder }.
folder-search-no-access = Sin acceso a { $folder }. Elige la carpeta para poder buscar en ella.
folder-access-message = Elige { $folder } para dar a Text³ acceso a sus archivos.
goto-anything-no-access = Sin acceso a { $folder }. Elige la carpeta para ver sus archivos.
folder-choose = Elegir carpeta…
goto-anything-symbols-none = No hay símbolos en este documento.
goto-anything-matches-none = No hay coincidencias en este documento.
format-xml = XML
format-yaml = YAML
tools-tree-error = { $format } no válido en la línea { $line }, columna { $column }: { $reason }
edit-select-next-occurrence = Seleccionar siguiente coincidencia
tools-record-macro = Iniciar o detener la grabación de macro
tools-play-macro = Reproducir macro
macro-recording = Grabando macro
macro-recorded = { $count ->
    [one] Macro grabada: 1 paso.
   *[other] Macro grabada: { $count } pasos.
    }
tools-compare-saved = Comparar con la versión guardada
tools-compare-clipboard = Comparar con el portapapeles
compare-saved-label = { $name } (en disco)
compare-clipboard-label = Portapapeles
compare-saved-failed = No se ha podido leer el archivo guardado: { $reason }
compare-clipboard-empty = El portapapeles no contiene texto para comparar.
error-save-disk-full = No se ha guardado { $name }: el disco está lleno. El archivo del disco no ha cambiado y tu texto sigue aquí. Libera espacio o usa Guardar como para guardarlo en otro lugar.
error-save-permission = No se ha guardado { $name }: no tienes permiso para escribir en esa ubicación. El archivo del disco no ha cambiado. Usa Guardar como para guardarlo en otro lugar.
error-save-read-only-volume = No se ha guardado { $name }: el disco es de solo lectura. El archivo del disco no ha cambiado. Usa Guardar como para guardarlo en otro lugar.
auto-save-refused = No se ha guardado automáticamente: { $reason }
auto-save-changed = ha cambiado en el disco
auto-save-read-only = solo lectura
auto-save-disk-full = disco lleno
auto-save-permission = sin permiso de escritura
auto-save-missing = ya no está en el disco
auto-save-encoding = un carácter no existe en { $encoding }
disk-reloaded = { $name } ha cambiado en el disco y se ha vuelto a cargar. Deshacer lo revierte.
disk-changed = Ha cambiado en el disco
disk-unreadable = No se pudo leer del disco
disk-gone = Ya no está en el disco
disk-keep = Conservar mi versión
replace-preview-title = { $count ->
    [one] ¿Reemplazar 1 coincidencia?
   *[other] ¿Reemplazar { $count } coincidencias?
    }
replace-preview-confirm = { $count ->
    [one] Reemplazar 1
   *[other] Reemplazar { $count }
    }
replace-preview-more = Solo se muestran las primeras 200 líneas modificadas.
replace-preview-stale = El documento ha cambiado; no se ha reemplazado nada. Vuelve a ejecutar Reemplazar todo.
encoding-detected = Abierto como { $encoding } (detectado a partir del contenido del archivo).
encoding-suggested = Sugerida a partir del contenido del archivo: { $encoding }. Revisa la vista previa antes de abrir.
app-about = Acerca de Text³
menu-help = Ayuda
app-help = Ayuda de Text³
app-keyboard-shortcuts = Atajos de teclado
app-report-problem = Informar de un problema
about-version = Versión { $version }
about-license = Libre y de código abierto bajo la Mozilla Public License 2.0.
about-ai = Desarrollado con ayuda de IA (Claude, de Anthropic) bajo la dirección de su responsable.
about-notices = Los componentes de terceros y sus licencias se enumeran en THIRD_PARTY_NOTICES, incluido en cada versión.
about-source = Código fuente e incidencias en GitHub
about-privacy = Política de privacidad
about-sponsor = Patrocinar Text³ en GitHub
about-support = Text³ es gratuito, funciona sin conexión y no tiene anuncios ni seguimiento. Su desarrollo se financia con patrocinios.
about-support-store = Text³ es gratuito y funciona sin conexión, sin anuncios ni seguimiento.
about-star = Dar una estrella a Text³ en GitHub
support-title = Apoyar Text³
support-sponsor = Patrocinar en GitHub
support-star = Dar una estrella en GitHub
support-thanks = Gracias por usar Text³.
support-done = Hecho
support-dont-show = No volver a mostrar
settings-support-note = Mostrar la nota de apoyo al proyecto después de cada actualización
support-link-hint = Abre github.com en el navegador
# The optional support purchase of the store builds. "Support" means backing
# the project, not technical help; do not write "donate". $price is the
# store's own price text, such as "4.99 €".
app-support = Apoyar Text³…
support-once = Una compra de apoyo es un pago único. Es opcional y no desbloquea nada.
support-buy = Apoyar con { $price }
support-loading = Obteniendo los precios de la tienda.
support-unreachable = No se pudo conectar con la tienda.
support-retry = Reintentar
support-disabled = Las compras están desactivadas en este dispositivo.
support-working = Esperando a la tienda.
support-pending = Esperando aprobación.
support-failed = La compra no se ha completado.
support-bought = Gracias por tu apoyo.
tools-xml-validate = Validar XML
tools-yaml-validate = Validar YAML
tools-markup-valid = El { $format } es válido
file-open-recent = Abrir reciente…
file-save-all = Guardar todo
file-revert = Volver a la versión guardada
recent-hint = Escribe para filtrar los archivos recientes
recent-none = Aún no hay archivos recientes.
revert-title = ¿Descartar los cambios en { $name }?
revert-body = El archivo se vuelve a cargar desde el disco. Deshacer recupera sus cambios.
revert-confirm = Descartar y volver a cargar
revert-done = { $name } se ha vuelto a cargar desde el disco.
status-saved-all = { $count ->
    [0] No hay nada que guardar.
    [one] Se ha guardado 1 archivo.
   *[other] Se han guardado { $count } archivos.
    }
edit-toggle-comment = Poner o quitar comentario de línea
edit-complete-word = Completar palabra
menu-bookmarks = Marcadores
edit-toggle-bookmark = Poner o quitar marcador
edit-next-bookmark = Marcador siguiente
edit-prev-bookmark = Marcador anterior
edit-go-to-bookmark = Ir a marcador…
edit-clear-bookmarks = Borrar marcadores
bookmark-added = Marcador añadido en la línea { $line }.
bookmark-removed = Marcador quitado de la línea { $line }.
bookmark-wrapped-first = Se volvió al primer marcador.
bookmark-wrapped-last = Se volvió al último marcador.
bookmark-none = Este documento no tiene marcadores.
bookmark-cleared = Marcadores borrados.
bookmark-hint = Escribe para filtrar marcadores
bookmark-line = Línea { $line }
menu-markdown = Markdown
edit-md-bold = Negrita
edit-md-italic = Cursiva
edit-md-code = Código en línea
edit-md-link = Enlace
edit-md-heading = Encabezado
edit-md-bullet = Lista con viñetas
edit-md-numbered = Lista numerada
edit-md-task = Lista de tareas
edit-md-quote = Cita
md-heading-level = Encabezado de nivel { $level }.
md-heading-removed = Encabezado quitado.
edit-indent = Aumentar sangría de líneas
edit-outdent = Reducir sangría de líneas
comment-unsupported = Este tipo de archivo no tiene comentarios de línea.
completion-list = Sugerencias
completion-count = { $count ->
    [one] Una sugerencia
    [many] { $count } sugerencias
   *[other] { $count } sugerencias
    }
completion-none = No hay sugerencias
tab-close-others = Cerrar las demás pestañas
tab-close-all = Cerrar todas las pestañas
file-copy-path = Copiar ruta del archivo
file-reveal-macos = Mostrar en el Finder
file-reveal-windows = Mostrar en el Explorador de archivos
file-reveal-other = Mostrar en el gestor de archivos
status-path-copied = Ruta del archivo copiada.
tabs-kept-unsaved = { $count ->
    [one] Se mantuvo abierta 1 pestaña con cambios sin guardar.
   *[other] Se mantuvieron abiertas { $count } pestañas con cambios sin guardar.
    }
status-indent-tabs = Tabulaciones
status-indent-spaces = Espacios: { $count }
find-searching = Buscando…
compare-ignore-whitespace = Ignorar espacios en blanco
tools-compare-file = Comparar con un archivo…
compare-file-failed = No se ha podido comparar con { $name }: { $reason }
cli-help =
    Uso:
      text3 [ARCHIVO…]                   abrir archivos
      text3 ARCHIVO:12:5                 abrir un archivo en una línea y columna
      text3 --wait ARCHIVO               esperar hasta que se cierren los archivos
      text3 -                            abrir lo que escribe otro programa
      text3 --diff IZQUIERDA DERECHA     comparar dos archivos en paralelo
      text3 --version                    mostrar la versión
      text3 --help                       mostrar esta ayuda
    Usa -- antes de los nombres de archivo que empiecen por un guion.
input-too-large = La entrada supera los { $size } MB y no se ha abierto.
input-unreadable = No se ha podido leer la entrada como texto UTF-8 o UTF-16.
cli-unknown-option = Opción desconocida { $option }.
cli-diff-needs-two = --diff necesita dos archivos: text3 --diff IZQUIERDA DERECHA
window-move-tab-left = Mover pestaña a la izquierda
window-move-tab-right = Mover pestaña a la derecha
edit-skip-occurrence = Saltar a la siguiente coincidencia
edit-select-all-occurrences = Seleccionar todas las coincidencias
too-many-cursors = Harían falta más de 10.000 cursores. No se ha seleccionado nada.
no-word-at-cursor = No hay ninguna palabra en el cursor.
edit-insert-at-cursors = Insertar texto o números…
insert-at-cursors-hint = Texto, o números como 1, 10+5, 001, 0x0A
insert-at-cursors-empty = Escribe texto, o un número inicial con un +paso o -paso opcional. Empieza con un apóstrofo para insertar un número como texto.
insert-at-cursors-numbers = Inserta { $values } en { $count ->
        [one] 1 cursor
       *[other] { $count } cursores
    }
insert-at-cursors-text = Inserta «{ $text }» en { $count ->
        [one] 1 cursor
       *[other] { $count } cursores
    }
insert-at-cursors-below-zero = La secuencia baja de 0 en el cursor { $n }. Usa un paso menor.
insert-at-cursors-too-large = La secuencia es demasiado grande en el cursor { $n }. Usa un inicio o paso menor.
insert-at-cursors-nothing = No se insertó nada.
tools-play-macro-times = Reproducir macro varias veces…
macro-times-hint = Número de veces
macro-times-note = De 1 a { $max }
macro-times-invalid = Introduce un número de 1 a { $max }.
view-outline = Esquema
view-distraction-free = Modo sin distracciones
focus-mode-on = Modo sin distracciones. Pulsa Esc para salir.
focus-mode-off = Modo sin distracciones desactivado
view-log-follow = Seguir registro
view-compare-ignore-whitespace = Ignorar espacios en blanco al comparar
outline-empty = No hay encabezados en este documento.
outline-close = Cerrar esquema
folder-replace-placeholder = Reemplazar por
folder-replace-name = Reemplazar en la carpeta por
folder-replace-run = Reemplazar en archivos…
replace-files-title = ¿Reemplazar { $count ->
    [one] 1 coincidencia
   *[other] { $count } coincidencias
    } en { $files ->
    [one] 1 archivo
   *[other] { $files } archivos
    }?
replace-files-body = Los archivos abiertos en una pestaña se cambian allí y el cambio se puede deshacer; guárdalos tú. Los demás archivos se guardan ahora y su contenido anterior se conserva en el historial local si está activado. Si un archivo ha cambiado en el disco mientras tanto, se omite.
replace-files-confirm = { $files ->
    [one] Reemplazar en { $files } archivo
   *[other] Reemplazar en { $files } archivos
}
replace-files-no-history = El historial local está desactivado, así que los archivos guardados ahora no se podrán restaurar.
replace-files-done = { $count ->
    [one] Se ha reemplazado 1 coincidencia
   *[other] Se han reemplazado { $count } coincidencias
    } en { $files ->
    [one] 1 archivo
   *[other] { $files } archivos
    } (abiertos en pestañas: { $open }, sin guardar).
replace-files-failed = { $failed ->
    [one] 1 archivo no se ha cambiado:
   *[other] { $failed } archivos no se han cambiado; el primero:
    } { $first }
image-outside = Esta imagen está fuera de la carpeta del documento.
image-allow = Mostrar imágenes de esta carpeta
cli-help-integration =
    Integración con el gestor de archivos (solo para el usuario actual):
      text3 --register            añadir Text³ a «Abrir con» (Linux, Windows)
      text3 --unregister          quitarlo de nuevo
      text3 --default-apps[=plain,markdown,code,data,web]
                                  hacer de Text³ la aplicación predeterminada para estos archivos
cli-registered = Text³ se ha añadido a «Abrir con». { $place }
cli-unregistered = Text³ se ha quitado de «Abrir con».
cli-register-failed = No se ha podido cambiar la integración con el gestor de archivos: { $reason }
cli-register-macos = En macOS no hay que registrar nada: en cuanto Text³.app esté en la carpeta Aplicaciones, el Finder lo ofrecerá en «Abrir con».
cli-register-store-windows = La versión de Microsoft Store no necesita registro: Windows ofrece Text³ en «Abrir con» y las aplicaciones predeterminadas se eligen en Configuración › Aplicaciones › Aplicaciones predeterminadas.
cli-default-apps-set = Text³ abre ahora estos tipos de archivo: { $types }
cli-default-apps-unknown = Grupo de tipos de archivo desconocido: { $group }. Grupos conocidos: plain, markdown, code, data, web.
setup-title = Configurar Text³
default-apps-title = Abrir archivos con Text³
default-apps-body = Text³ puede ser la aplicación que abre estos archivos al hacer doble clic en ellos. Puedes cambiarlo más tarde en Ajustes › General.
default-apps-body-windows = En Windows eliges tú las aplicaciones predeterminadas: Text³ abre Configuración › Aplicaciones predeterminadas, donde eliges Text³ para cada tipo de archivo.
default-apps-unavailable = Esta copia de Text³ no puede cambiar las aplicaciones predeterminadas: es una copia portátil o, en macOS, no se inició desde Text³.app.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³ no puede cambiar las aplicaciones predeterminadas: falta el programa xdg-mime. Instala el paquete xdg-utils y vuelve a abrir esta ventana.
default-apps-stopped = La tarea en segundo plano se detuvo.
default-apps-plain = Texto y registros
default-apps-markdown = Markdown
default-apps-code = Código fuente y scripts
default-apps-data = Datos y configuración
default-apps-web = Páginas web y estilos
default-apps-is-default = ya es Text³
default-apps-apply = Hacer de Text³ la predeterminada
default-apps-open-settings = Abrir Configuración de Windows
default-apps-not-now = Ahora no
default-apps-close = Cerrar
window-close = Cerrar
default-apps-done = Text³ abre ahora los tipos de archivo elegidos.
default-apps-settings-opened = La Configuración de Windows está abierta: elige Text³ para los tipos de archivo que debe abrir.
default-apps-failed = No se han podido cambiar las aplicaciones predeterminadas: { $reason }
settings-default-apps = Aplicaciones predeterminadas
settings-default-apps-button = Elegir tipos de archivo…
settings-tab-general = General
settings-tab-editor = Editor
settings-tab-appearance = Apariencia
settings-shortcut-search = Buscar comandos o teclas
settings-font = Tipo de letra
settings-font-default = De ancho fijo, integrado
settings-font-filter = Filtrar tipos de letra
settings-font-none = Ningún tipo de letra coincide
settings-font-count = { $count ->
    [one] 1 tipo de letra
   *[other] { $count } tipos de letra
    }
settings-font-loading = Buscando tipos de letra instalados…
settings-font-missing = No se ha encontrado el tipo de letra { $font }; se usa el integrado.
language-auto = Detectar automáticamente
language-choose = Elegir el lenguaje de sintaxis de esta pestaña
tools-xml-format = Formatear XML
tools-save-macro = Guardar macro…
tools-play-saved-macro = Reproducir macro guardada…
tools-delete-saved-macro = Eliminar macro guardada…
macro-save-hint = Nombre de la macro
macro-save-note = Se sustituye la macro guardada con el mismo nombre.
macro-save-empty = Nada que guardar: graba primero una macro.
macro-saved = Macro guardada: { $name }
macro-deleted = Macro eliminada: { $name }
macro-name-invalid = Escribe un nombre de 1 a { $max } caracteres en una sola línea.
macro-save-too-large = Esta macro es demasiado larga para guardarla.
macro-save-full = Se pueden guardar como máximo { $max } macros. Elimina una primero.
macro-save-failed = No se han podido guardar las macros: { $error }
macro-saved-hint = Escribe para filtrar las macros guardadas
macro-saved-none = Aún no hay macros guardadas.
settings-shortcut-import-npp = Importar de Notepad++…
settings-shortcut-import-npp-hint = Elige un archivo shortcuts.xml de Notepad++. En Windows está en %AppData%\Notepad++\shortcuts.xml.
settings-shortcut-import-npp-done = Importados de Notepad++: { $imported }. Omitidos: { $skipped }. Conflictos pendientes: { $conflicts }.
settings-shortcut-import-npp-failed = No se ha podido importar { $name }: { $reason }
settings-shortcut-import-npp-too-large = El archivo ocupa más de 1 MiB.
settings-shortcut-import-npp-invalid = El archivo no es un shortcuts.xml válido de Notepad++.
view-split-right = Dividir a la derecha
view-split-down = Dividir hacia abajo
view-close-pane = Cerrar panel
view-focus-next-pane = Ir al panel siguiente
view-focus-prev-pane = Ir al panel anterior
view-focus-next-region = Ir a la región siguiente
view-focus-prev-region = Ir a la región anterior
status-pane-limit = Se ha alcanzado el límite de paneles (máximo { $max }).
a11y-csv-grid = Tabla CSV
a11y-log-lines = Líneas del registro
a11y-grid-cell = Fila { $row }, columna { $column }: { $name }
a11y-grid-cell-plain = Fila { $row }, columna { $column }
a11y-grid-column-header = Encabezado de la columna { $column }
a11y-grid-row-header = Fila { $row }
a11y-edit-field = Editando: { $item }
a11y-json-tree = Árbol JSON
a11y-xml-tree = Árbol XML
a11y-yaml-tree = Árbol YAML
a11y-tree-item = Nivel { $level }
a11y-tree-item-expanded = Nivel { $level }, expandido
a11y-tree-item-collapsed = Nivel { $level }, contraído
a11y-tree-object = Objeto, entradas: { $count }
a11y-tree-list = Lista, elementos: { $count }
a11y-tree-element = Elemento { $name }
a11y-tree-attribute = Atributo { $name }
a11y-tree-text = Texto
a11y-pane = Panel { $pane } de { $count }: { $name }
a11y-pane-active = Panel { $pane } de { $count }: { $name }, activo
a11y-pane-editor = Editor de texto, panel { $pane } de { $count }: { $name }
a11y-mermaid-flowchart = Diagrama de flujo. Nodos: { $nodes }, enlaces: { $links }.
a11y-mermaid-sequence = Diagrama de secuencia. Participantes: { $participants }, mensajes: { $messages }.
a11y-mermaid-state = Diagrama de estados. Estados: { $states }, transiciones: { $transitions }.
a11y-mermaid-class = Diagrama de clases. Clases: { $classes }, relaciones: { $relations }.
a11y-mermaid-er = Diagrama entidad-relación. Entidades: { $entities }, relaciones: { $relations }.
a11y-mermaid-gantt = Diagrama de Gantt, { $title }. Secciones: { $sections }, tareas: { $tasks }, del { $start } al { $end }.
a11y-mermaid-gantt-untitled = Diagrama de Gantt. Secciones: { $sections }, tareas: { $tasks }, del { $start } al { $end }.
preview-mermaid-gantt-excludes = Se ignoran los días excluidos; las duraciones cuentan días naturales.
a11y-mermaid-pie = Gráfico circular, { $title }. { $list }.
a11y-mermaid-pie-untitled = Gráfico circular. { $list }.
a11y-mermaid-journey = Recorrido del usuario, { $title }. Secciones: { $sections }, tareas: { $tasks }.
a11y-mermaid-journey-untitled = Recorrido del usuario. Secciones: { $sections }, tareas: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Cronología, { $title }. Periodos: { $periods }, eventos: { $events }.
a11y-mermaid-timeline-untitled = Cronología. Periodos: { $periods }, eventos: { $events }.
a11y-mermaid-mindmap = Mapa mental, { $root }. Ideas: { $ideas }.
a11y-mermaid-quadrant = Gráfico de cuadrantes, { $title }. Puntos: { $list }.
a11y-mermaid-quadrant-untitled = Gráfico de cuadrantes. Puntos: { $list }.
preview-mermaid-pie-ignored = No se muestran los sectores con valor cero o negativo.
a11y-task-empty = Tarea vacía
a11y-shortcut-change = Cambiar el atajo de { $command }
a11y-shortcut-change-current = Cambiar el atajo de { $command }, ahora { $keys }
a11y-shortcut-reset = Restablecer el atajo de { $command }
status-line-ending-choose = Cambiar los finales de línea de este archivo
status-encoding-choose = Volver a abrir o guardar con otra codificación
status-indent-choose = Cambiar la sangría de este archivo
status-position-choose = Ir a la línea
a11y-settings-sections = Secciones de ajustes
a11y-tab-strip = Archivos abiertos
a11y-tab-unsaved = { $name }, cambios sin guardar
a11y-tab-log = { $name }, visor de registros, solo lectura
a11y-tab-compare = { $left } comparado con { $right }
migration-copied = Los ajustes y datos de una versión anterior se copiaron a Text³. Las carpetas antiguas no se han modificado.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "." }000
count-status = Caracteres: { $chars } · Palabras: { $words }
count-status-selection = Caracteres: { $chars } de { $total-chars } · Palabras: { $words } de { $total-words }
count-choose = Recuento de caracteres, palabras, líneas y bytes
count-a11y-pending = Caracteres y palabras: aún sin contar. Ábrelo para contarlos.
count-heading-selection = Selección
count-heading-document = Documento
count-characters = Caracteres
count-characters-no-spaces = Caracteres (sin espacios)
count-words = Palabras
count-lines = Líneas
count-bytes = Bytes ({ $encoding })
count-unencodable = Algunos caracteres no se pueden guardar como { $encoding }.
count-counting = Contando…
settings-show-counts = Mostrar el recuento de caracteres y palabras en la barra de estado
view-folder-sidebar = Barra lateral de carpeta
file-open-folder = Abrir carpeta…
view-reveal-in-sidebar = Mostrar el archivo activo en la barra lateral
sidebar-refresh = Actualizar
sidebar-close = Cerrar la barra lateral de carpeta
sidebar-name = Barra lateral de carpeta: { $folder }
sidebar-name-empty = Barra lateral de carpeta
sidebar-empty-title = Ninguna carpeta abierta
sidebar-empty-body = Abre una carpeta para ver sus archivos aquí.
sidebar-loading = Cargando…
sidebar-more = { $count ->
    [one] … y 1 más
   *[other] … y { $count } más
    }
sidebar-failed = No se ha podido leer esta carpeta: { $reason }
sidebar-open = Abrir
sidebar-open-other-pane = Abrir en el otro panel
sidebar-new-file = Nuevo archivo
sidebar-new-folder = Nueva carpeta
sidebar-rename = Renombrar
sidebar-trash = Mover a la papelera
sidebar-name-field = Nombre
sidebar-trashed = { $name } movido a la { $bin }
sidebar-bin-macos = papelera
sidebar-bin-windows = papelera
sidebar-bin-other = papelera
sidebar-trash-title = ¿Mover { $name } a la { $bin }?
sidebar-trash-body = Elementos dentro: { $count }. Puedes restaurarla desde la { $bin }.
sidebar-err-exists = { $name } ya existe aquí.
sidebar-err-invalid = Un nombre no puede estar vacío ni contener \ : * ? { "\"" } < > |.
sidebar-err-outside = Eso está fuera de la carpeta abierta.
sidebar-err-rename = No se pudo renombrar { $name }: { $reason }. No se cambió nada.
sidebar-err-create = No se pudo crear { $name }: { $reason }. No se cambió nada.
sidebar-err-trash = No se pudo mover { $name } a la { $bin }: { $reason }. No se eliminó.
sidebar-renamed = Renombrado: { $name }
sidebar-created = Creado: { $name }
file-rename = Renombrar archivo
goto-anything-no-folder = Guarda el archivo o abre una carpeta para listar sus archivos.

language-open-folder = Abrir carpeta de definiciones de lenguaje
language-folder-failed = No se ha podido abrir la carpeta de definiciones de lenguaje: { $reason }
language-loaded = Lenguaje «{ $name }» cargado.
language-error-line = { $file }, línea { $line }: { $reason }
language-error-format = se esperaba clave = valor
language-error-key = clave desconocida «{ $key }»
language-error-value = «{ $key }» tiene un valor no permitido
language-error-limit = «{ $key }» tiene más de { $max } entradas
language-error-name = { $file }: falta el nombre o ya lo usa otro lenguaje
language-error-size = { $file } ocupa más de { $max } KB
language-error-read = No se ha podido leer { $file }: { $reason }
language-error-encoding = { $file } no es texto UTF-8
language-error-too-many = { $file } no se leyó: solo se leen los primeros { $max } archivos de lenguaje
language-error-skipped = { $error }. Este archivo no se cargó; los demás lenguajes siguen funcionando. Corrígelo y guarda de nuevo.

language-pick-hint = Escribe para filtrar los lenguajes de sintaxis
theme-error-line = { $file }, línea { $line }: { $reason }
theme-error-format = se esperaba clave = valor
theme-error-key = clave desconocida «{ $key }»
theme-error-color = «{ $key }» no es un color #RRGGBB
theme-error-style = «{ $key }» solo admite bold, italic o underline después del color
theme-error-name = { $file }: falta el nombre
theme-error-size = { $file } ocupa más de { $max } KB
theme-error-encoding = { $file } no es texto UTF-8
theme-error-read = No se ha podido leer { $file }: { $reason }
theme-error-too-many = { $file } no se leyó: solo se leen los primeros { $max } archivos de tema
theme-error-kept = { $error }. El tema conserva su aspecto actual; corrige el archivo y guarda de nuevo.
theme-file-missing = Falta el archivo del tema o está vacío. El tema conserva su aspecto actual; restaura el archivo y guárdalo.
theme-contrast-low = Contraste bajo: «{ $key }» sobre «{ $background }» es de { $ratio }:1. Se recomienda al menos { $needed }:1.

file-print = Imprimir…
file-export-pdf = Exportar como PDF…
print-line-numbers = Números de línea
print-syntax-colors = Colores de sintaxis
print-header-footer = Encabezado y pie de página
print-range = Texto que imprimir
print-range-all = Todo el texto
print-range-selection = Selección
print-markdown-label = Markdown:
print-markdown = Markdown
print-markdown-source = Código
print-markdown-preview = Vista previa
print-page-of = Página { $page } de { $pages }
print-preparing = Preparando { $name } para imprimir
print-failed = { $name } no se imprimió. Tu texto no ha cambiado.
print-quit-waiting = Text³ se cerrará cuando { $name } se haya enviado a la impresora. Vuelve a salir para cerrar ahora.
print-quit-waiting-export = Text³ se cerrará cuando se haya guardado { $pdf }. Vuelve a salir para cerrar ahora sin él.
pdf-export-title = Exportar como PDF
pdf-export-button = Exportar
pdf-export-selection = Solo la selección
pdf-exporting = Exportando { $pdf }. Pulsa Esc para detener.
pdf-exported = Se ha exportado { $pdf }
pdf-export-failed = { $pdf } no se ha guardado: { $reason }. El texto no ha cambiado. Elige otro lugar e inténtalo de nuevo.
pdf-export-tab-closed = { $pdf } no se exportó: se cerró su pestaña.
pdf-reason-denied = no puedes guardar en esa carpeta
pdf-reason-full = el disco está lleno
pdf-reason-no-printer = la impresora «Microsoft Print to PDF» está desactivada en Características de Windows o no está instalada
pdf-reason-printer = la impresora «Microsoft Print to PDF» informó de un problema con el trabajo
pdf-reason-other = el sistema no ha podido escribir el PDF
pdf-reason-open = ese archivo está abierto en Text³
pdf-export-in-use = { $pdf } lo está usando otra aplicación, así que no se ha reemplazado. El nuevo PDF es { $kept }.
pdf-export-appeared = Apareció un archivo llamado { $pdf } durante la exportación, así que no se ha reemplazado. El nuevo PDF es { $kept }.
goto-anything-moved = Este atajo ahora imprime. Ir a cualquier cosa es { $shortcut }.
macos-local-network-usage = Permite que el diálogo de impresión encuentre impresoras en tu red local. Text³ no lo usa para nada más.

# Toolbar (#548)
view-toolbar = Barra de herramientas
menu-show = Mostrar
settings-tab-toolbar = Barra de herramientas
settings-toolbar-show = Mostrar la barra de herramientas
settings-toolbar-items = Elementos de la barra de herramientas
settings-toolbar-move-up = Subir
settings-toolbar-move-down = Bajar
settings-toolbar-remove = Quitar
settings-toolbar-add-command = Añadir comando…
settings-toolbar-add-separator = Añadir separador
settings-toolbar-reset = Restablecer valores predeterminados
settings-toolbar-hint = Los comandos se añaden después del elemento seleccionado. Arrastra los elementos para reordenarlos.
settings-toolbar-separator = Separador
settings-toolbar-empty = La barra de herramientas no tiene elementos. Añade un comando o restablece los valores predeterminados.
settings-toolbar-moved = { $command }, posición { $position } de { $count }
toolbar-customize = Personalizar barra de herramientas…
toolbar-hide = Ocultar barra de herramientas
toolbar-remove-item = Quitar de la barra de herramientas
toolbar-more = Más comandos de la barra de herramientas
a11y-toolbar = Barra de herramientas
palette-add-to-toolbar = Elige un comando para añadirlo a la barra de herramientas
palette-on-toolbar = En la barra de herramientas

# Toolbar appearance (#780)
toolbar-display = Mostrar
toolbar-icons-only = Solo iconos
toolbar-icons-text = Iconos y texto
toolbar-text-only = Solo texto
toolbar-icon-size = Tamaño de icono
toolbar-icon-small = Pequeño
toolbar-icon-large = Grande
toolbar-change-icon = Cambiar icono…
toolbar-reset-icon = Restablecer icono

# Change marks against the committed version (#466)
tools-compare-committed = Comparar con la versión confirmada
compare-committed-label = Versión confirmada
edit-next-change = Cambio siguiente
edit-prev-change = Cambio anterior
edit-stage-change = Preparar cambio
edit-discard-change = Descartar cambio
change-staged = Cambio { $index } de { $total } preparado.
change-staged-unsaved = Cambio { $index } de { $total } preparado desde el texto del editor (aún sin guardar).
change-discarded = Cambio { $index } de { $total } descartado.
change-already-staged = El cambio { $index } ya está preparado.
change-none-here = No hay ningún cambio en el cursor.
change-err-no-git = No se ha encontrado Git. No se ha cambiado nada.
change-err-locked = Git está ocupado con otra operación (index.lock). Inténtalo de nuevo en un momento.
change-err-conflict = Este archivo tiene conflictos de fusión. Resuélvelos primero.
change-err-failed = No se ha podido preparar el cambio: { $reason }. Tu texto no ha cambiado.
change-err-encoding = Solo se pueden preparar archivos UTF-8. No se ha cambiado nada.
settings-change-marks = Marcar las líneas cambiadas en el margen
change-added = Cambio { $index } de { $total }, { $count ->
    [1] línea { $first }
   *[other] líneas { $first } a { $last }
    }, añadido
change-changed = Cambio { $index } de { $total }, { $count ->
    [1] línea { $first }
   *[other] líneas { $first } a { $last }
    }, modificado
change-deleted = Cambio { $index } de { $total }, eliminado antes de la línea { $line }
change-deleted-end = Cambio { $index } de { $total }, eliminado al final
change-none = No hay cambios desde la última confirmación.
change-not-committed = Este archivo no tiene una versión confirmada.
change-too-large = Archivo demasiado grande para las marcas de cambios.
compare-committed-unavailable = No se ha podido iniciar la lectura de la versión confirmada.
change-tip-added = Línea añadida
change-tip-changed = Línea modificada
change-tip-deleted = Líneas eliminadas arriba
settings-keymode = Modo de teclas
settings-keymode-standard = Estándar
settings-keymode-vim = Vim
view-vim-mode = Teclas de Vim
vim-mode-normal = NORMAL
vim-mode-insert = INSERTAR
vim-mode-visual = VISUAL
vim-mode-visual-line = VISUAL DE LÍNEA
vim-announce-normal = Modo normal
vim-announce-insert = Modo insertar
vim-announce-visual = Modo visual
vim-announce-visual-line = Modo visual de línea
vim-too-large = Ese número produciría demasiado texto. No se cambió nada.
vim-label-search = Buscar
vim-label-search-back = Buscar hacia atrás
vim-label-command = Línea de comandos
vim-not-found = Patrón no encontrado: { $pattern }
vim-no-search = No hay búsqueda anterior
vim-not-a-command = No es un comando de Text³: { $text }
vim-press-esc = No se cambió nada. Pulse Esc para continuar.
vim-macro-not-kept = La macro { $name } no se grabó: el ratón, los menús y las búsquedas no se pueden reproducir.
vim-macro-none-yet = No hay ninguna macro que repetir.
vim-macro-missing = No hay ninguna macro { $name }.
vim-macro-ended = La macro se detuvo: tardó demasiado o produjo demasiado texto. Deshacer lo revierte todo.

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Abrir carpeta de extensiones
extensions-folder-failed = No se pudo abrir la carpeta de extensiones: { $reason }
menu-extensions = Extensiones
extensions-install-folder = Instalar extensión desde carpeta…
extensions-install-file = Instalar extensión desde archivo…
extensions-file-filter = Archivo comprimido de extensión
extensions-manage = Gestionar extensiones…
extensions-use = Usar extensiones
extensions-none = No hay extensiones instaladas.
extension-not-loaded = No se ha cargado: { $reason }
extension-remove = Quitar…
extension-remove-name = Quitar «{ $name }»…
extension-install-title = ¿Instalar «{ $name }»?
extension-replace-title = ¿Sustituir «{ $name }»?
extension-install-version = Versión { $version }
extension-install-author = Autor: { $author }
extension-install-description = Descripción: { $description }
extension-install-contents = Lenguajes: { $languages }, temas: { $themes }, recetas: { $recipes }
extension-install-data-only = Solo contiene datos. No se ejecuta ningún código.
extension-install-commands = Comandos: { $names }
extension-command-name = «{ $name }»
extension-code-unavailable = Esta versión de Text³ no ejecuta código de extensiones, así que sus comandos no están disponibles.
extension-install-hash = SHA-256
extension-replace-installed = Instalada: versión { $version }
extension-replace-new = Nueva: versión { $version }
extension-replace-note = Los archivos instalados se eliminan.
extension-replace-unreadable = No se puede leer la versión instalada.
extension-install-confirm = Instalar
extension-replace-confirm = Sustituir
extension-installed = Extensión instalada: { $name }
extension-preparing = Comprobando la extensión…
extension-same = Esta extensión ya está instalada.
extension-install-failed = No se ha instalado: { $reason }. No se ha cambiado nada.
extension-error-archive = el archivo comprimido está dañado o no se puede leer
extension-error-entry = «{ $file }» tiene una ruta no permitida
extension-error-duplicate = «{ $file }» aparece dos veces
extension-error-archive-size = el archivo comprimido contiene demasiados datos al descomprimirse
extension-error-write = no se han podido escribir los archivos
extension-error-changed = la extensión instalada cambió después de mostrarse el diálogo
extension-error-read = no se han podido leer los archivos
extension-what-mb = MB
extension-error-package = { $package }: { $reason }
extension-error-manifest = package.toml falta o no es válido
extension-error-id = el nombre de la carpeta solo puede usar a-z, 0-9 y «-», hasta 32 caracteres
extension-error-file-id = el nombre del archivo solo puede usar a-z, 0-9 y «-», hasta 32 caracteres
extension-error-limit = más de { $max } { $what }
extension-what-packages = paquetes
extension-what-files = archivos
extension-error-link = «{ $file }» es un enlace; los enlaces no se siguen
extension-error-recipe = { $file } no es texto UTF-8 de como máximo { $max } KB
extension-error-module = { $file } falta o supera los { $max } MB
extension-error-wasm = { $file } no es un módulo WebAssembly
extension-error-api = package.toml pide una «api» que esta versión de Text³ no tiene
extension-error-commands = los comandos necesitan «api = 1», las claves «command.1» a «command.16», cada una con un nombre de 1 a 40 caracteres y sin comillas, y el archivo { $file }
extension-error-clash = «{ $name }» ya está en uso; este no se cargó
extension-error-claimed = «{ $name }» usa tipos de archivo que un lenguaje integrado ya gestiona; este no se cargó
extension-error-more = y { $count } problemas más
tools-run-extension-command = Ejecutar comando de extensión…
extension-command-entry = Extensión «{ $package }»: { $command }
extension-command-hint = Elige un comando de extensión
extension-command-none = No hay comandos de extensiones. Instala una extensión que los tenga.
extension-command-done = { $name } ha terminado.
extension-command-failed = { $name } no se ha ejecutado: { $reason }. Tu texto no ha cambiado.
extension-command-message = { $name } no ha cambiado nada. Mensaje de la extensión: { $message }
extension-command-stale = La pestaña o el texto cambiaron mientras se ejecutaba { $name }. Tu texto no ha cambiado.
extension-command-dialog = Había un cuadro de diálogo abierto cuando terminó { $name }. Tu texto no ha cambiado.
extension-reason-limit = necesita más tiempo o memoria de lo que puede usar una extensión
extension-reason-input = el texto ocupa más de { $max } MB
extension-reason-result = el resultado es demasiado grande
extension-reason-code = no se ha podido ejecutar su código
extension-reason-changed = sus archivos han cambiado; vuelve a elegirlo
extension-reason-encoding = este archivo no está en UTF-8
extension-reason-cancelled = se ha cancelado
extension-reason-gone = la extensión se ha desactivado o eliminado
extension-turned-off = La extensión «{ $name }» se ha desactivado al alcanzar un límite tres veces. Puedes activarla en Ajustes › Extensiones.
extension-install-code = Contiene código: { $count ->
        [one] 1 comando de texto
       *[other] { $count } comandos de texto
    }. El código solo recibe el texto sobre el que lo ejecutas y algunos datos sobre él (lenguaje, fin de línea, ancho de tabulación). No tiene acceso a tus archivos ni a la red.
extension-what-recipe-mb = MB de archivos de recetas

settings-icons = Iconos
settings-icons-default = Text³ (predeterminado)
icon-pack-error-size = El paquete de iconos «{ $name }» supera { $max } KB; se usan los iconos integrados
icon-pack-error-encoding = El paquete de iconos «{ $name }» no es texto UTF-8; se usan los iconos integrados
icon-pack-error-read = No se ha podido leer el paquete de iconos «{ $name }»: { $reason }
icon-pack-skipped = Paquete de iconos «{ $name }»: { $count } sin usar, se dibujan los iconos integrados. Primer problema en la línea { $line }: { $reason }
icon-pack-why-syntax = no entendido
icon-pack-why-range = un número está fuera de -2 a 18 (radio del círculo 0,1 a 10)
icon-pack-why-size = demasiados segmentos o puntos
icon-pack-why-duplicate = el icono está definido dos veces
icon-pack-why-many = solo se leen los primeros 200 iconos

# Recipes (#956)
menu-recipes = Recetas
tools-run-recipe = Ejecutar receta…
tools-open-recipes-folder = Abrir carpeta de recetas
recipe-palette-entry = Receta: { $name }
recipe-pick-hint = Elige una receta para ejecutar
recipe-pick-none = Aún no hay recetas. Coloca archivos .t3recipe.json en la carpeta de recetas (Herramientas › Recetas › Abrir carpeta de recetas).
recipe-error-step-failed = El paso { $n } ({ $action }) no se pudo ejecutar: { $reason }. Tu texto no se ha modificado.
recipe-error-unknown-step = Esta receta usa una acción que Text³ no tiene ({ $id }). No se ejecutó.
recipe-error-invalid = Este archivo de receta no es válido. Tu texto no se ha modificado.
recipe-cancelled = Receta cancelada. Tu texto no se ha modificado.
recipe-done = Receta terminada. Pasos: { $count }. Deshacer la revierte.
recipe-stale = El texto cambió mientras se ejecutaba la receta. Tu texto no se ha modificado.
recipe-reason-too-large = el resultado supera los 64 MB
recipe-running = Ejecutando { $name }…
recipe-preview-title = Vista previa: { $name }
recipe-preview-confirm = Aplicar receta
recipe-folder-failed = No se pudo abrir la carpeta de recetas: { $reason }
recipe-loading = Buscando recetas…
recipe-error-crashed = La receta se detuvo inesperadamente. Tu texto no se ha modificado.
recipe-example-tidy-lines = Limpiar líneas
recipe-example-unique-sorted = Líneas únicas ordenadas
recipe-example-base64-json = Decodificar Base64 a JSON legible
recipe-example-json-url = Compactar JSON para una URL
recipe-example-spaces-lf = Espacios y LF
recipe-example-label = { $name } (ejemplo)
tools-copy-example-recipe = Copiar receta de ejemplo…
recipe-copy-hint = Elige un ejemplo para copiar
recipe-copied = Copiada a tus recetas: { $name }
recipe-copy-failed = No se pudo copiar el ejemplo: { $reason }
tools-save-recipe = Guardar últimas acciones como receta…
recipe-save-hint = Nombre de la receta
recipe-save-note = Pasos: { $steps }. Se sustituye una receta tuya con el mismo nombre.
recipe-save-empty = Nada que guardar. Usa primero una acción de Herramientas, como Ordenar líneas.
recipe-save-too-long = Se pueden guardar como máximo { $max } acciones. No se ha guardado nada.
recipe-save-full = Se pueden guardar como máximo { $max } recetas. Elimina una primero.
recipe-saved = Receta guardada: { $name }
recipe-save-failed = No se pudo guardar la receta: { $reason }
tools-new-recipe = Nueva receta…
tools-edit-recipe = Editar receta…
recipe-editor-title = Editor de recetas
recipe-edit-hint = Elige una receta para editar
recipe-steps = Pasos
recipe-add-step = Añadir paso…
recipe-no-steps = Aún no hay pasos. Añade un paso.
recipe-step-remove-empty = Eliminar líneas vacías
recipe-step-reverse = Invertir el orden de las líneas
recipe-name-taken = Ya existe una receta con este nombre.
settings-editor-example-recipes = Mostrar recetas de ejemplo
save-cut-title = No se terminó de guardar { $name }
save-cut-incomplete = Puede que el archivo esté incompleto.
save-cut-missing = El archivo ya no está en el disco.
save-cut-unchecked = Text³ no puede leer el archivo ahora, así que puede que esté incompleto.
save-cut-kept = Text³ conservó una copia del texto que tenía antes de ese guardado, hecho el { $date }.
save-cut-newer = Tu texto más reciente sin guardar también se ha restaurado, en la pestaña de este archivo.
save-cut-stays = La copia se conserva hasta que la borres.
save-cut-bad-copy = Text³ no puede leer la copia del texto anterior.
save-cut-open = Abrir texto anterior
save-cut-later = Más tarde
save-cut-delete = Borrar texto anterior
save-cut-tab = { $name } (texto anterior)
save-cut-conflict-body = El último guardado de este archivo no se terminó. Si lo sobrescribes, se reemplazará lo que contiene ahora.
save-cut-delete-failed = No se ha podido borrar el texto anterior: { $reason }
error-file-dialog-unavailable = No se encontró un diálogo de archivos. Instala xdg-desktop-portal-gtk o zenity; tus cambios siguen abiertos.
