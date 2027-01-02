# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = Ficheiro
file-open = Abrir…
file-save = Guardar
status-tabs = { $count ->
    [one] Um separador
    [many] { $count } separadores
   *[other] { $count } separadores
    }
error-open = Não foi possível abrir { $name }.
menu-edit = Editar
file-new = Novo separador
file-save-as = Guardar como…
edit-undo = Anular
edit-redo = Refazer
edit-select-all = Selecionar tudo
untitled = Sem título
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = Ln { $line }, Col { $column }
status-selections = { $count ->
    [one] 1 seleção
    [many] { $count } seleções
   *[other] { $count } seleções
    }
status-saved = { $name } guardado
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 com BOM
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Fins de linha mistos
editor-accessible-name = Editor de texto
button-save = Guardar
button-dont-save = Não guardar
button-cancel = Cancelar
button-apply = Aplicar
button-ok = OK
button-overwrite = Substituir
button-save-as = Guardar como…
dialog-unsaved-title = Guardar as alterações em { $name }?
dialog-unsaved-body = As alterações serão perdidas se não as guardar.
dialog-conflict-title = { $name } foi alterado no disco
dialog-conflict-body = Outro programa modificou este ficheiro depois de o ter aberto. Substituir elimina essas alterações.
dialog-readonly-title = { $name } é só de leitura
dialog-readonly-body = Em alternativa, guarde uma cópia com outro nome.
error-open-encoding = { $name } não é texto UTF-8 nem UTF-16. Não foi aberto, pelo que o conteúdo não foi alterado. Utilize Ficheiro > Reabrir com codificação para escolher a codificação.
error-save = Não foi possível guardar { $name }: { $reason }
menu-window = Janela
edit-cut = Cortar
edit-copy = Copiar
edit-paste = Colar
app-quit = Sair do Text³
app-hide = Ocultar Text³
app-hide-others = Ocultar outros
app-show-all = Mostrar tudo
window-minimize = Minimizar
window-zoom = Zoom
status-recovered = As alterações não guardadas da última sessão foram restauradas
status-recovery-failed = Não foi possível guardar uma cópia de recuperação: { $reason }
status-hot-exit-failed = Não foi possível manter as alterações não guardadas para o próximo arranque ({ $reason }); em vez disso, será perguntado.
status-hot-exit-too-large = { $name } é demasiado grande para ser mantido até ao próximo arranque; em vez disso, será perguntado.
end-session-saving = A guardar alterações não guardadas para o próximo arranque
quit-waiting-unsaved = O Text³ fecha quando as alterações não guardadas tiverem sido mantidas para o próximo arranque.
quit-waiting-history = O Text³ fecha quando { $name } estiver no histórico local. Saia novamente para fechar já.
quit-waiting-history-clear = O Text³ fecha quando o histórico local tiver sido limpo. Saia novamente para fechar já.
status-restored-changed = { $name } mudou no disco depois de as alterações não guardadas terem sido mantidas. O texto está no separador; o ficheiro não foi alterado.
status-restored-missing = { $name } já não está no disco. O texto não guardado mantém-se no separador; guardar cria o ficheiro novamente.
edit-duplicate-line = Duplicar linha
edit-delete-line = Eliminar linha
edit-join-lines = Unir linhas
edit-move-line-up = Mover linha para cima
edit-move-line-down = Mover linha para baixo
file-close-tab = Fechar separador
file-reopen-tab = Reabrir separador fechado
window-next-tab = Separador seguinte
window-prev-tab = Separador anterior
tab-close = Fechar separador
tab-missing-on-disk = Não encontrado no disco
tab-read-only = Só de leitura
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Deslocar separadores para a esquerda
tabs-scroll-right = Deslocar separadores para a direita
edit-find = Procurar…
edit-find-next = Procurar seguinte
edit-find-prev = Procurar anterior
edit-replace = Substituir…
find-placeholder = Procurar
replace-placeholder = Substituir por
find-match-case = Respeitar maiúsculas/minúsculas
find-whole-word = Palavra inteira
find-regex = Expressão regular
find-no-results = Sem resultados
find-count = { $total ->
    [one] 1 correspondência
    [many] { $total } correspondências
   *[other] { $total } correspondências
    }
find-count-current = { $current } de { $total }
find-prev = Correspondência anterior
find-next = Correspondência seguinte
find-close = Fechar pesquisa
folder-close = Fechar pesquisa na pasta
replace-one = Substituir
replace-all = Substituir tudo
status-replaced = { $count ->
    [one] 1 correspondência substituída
    [many] { $count } correspondências substituídas
   *[other] { $count } correspondências substituídas
    }
language-plain = Texto simples
menu-view = Ver
app-settings = Definições…
menu-zoom = Zoom
view-zoom-in = Ampliar
view-zoom-out = Reduzir
view-zoom-reset = Tamanho real
settings-title = Definições
settings-font-size = Tamanho do tipo de letra
settings-font-size-value = { $size } pt
settings-tab-width = Largura da tabulação
settings-insert-spaces = Inserir espaços ao premir Tab
settings-theme = Tema
settings-theme-system = Igual ao sistema
settings-theme-system-detail = Segue as definições claro, escuro e alto contraste do sistema.
settings-theme-open-folder = Abrir pasta de temas
settings-theme-import = Importar tema…
settings-theme-import-hint = Escolha um .tmTheme do TextMate ou um tema de cores do VS Code (.json). É convertido uma vez num ficheiro .theme na pasta de temas.
settings-theme-import-done = Importado como { $file }. Cores: { $colours }. Definições não usadas: { $dropped }.
settings-theme-import-failed = Não foi possível importar { $name }: { $reason }
settings-theme-import-too-large = O ficheiro é maior do que 1 MiB.
settings-theme-import-invalid = O ficheiro não é um .tmTheme do TextMate nem um tema de cores do VS Code.
settings-theme-import-no-colours = O tema não tem cores que o Text³ possa usar.
settings-theme-import-no-folder = Não existe pasta de definições.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Mostrar setas para deslocar os separadores
settings-tab-scroll-arrows-detail = As setas aparecem à esquerda dos separadores quando nem todos os separadores cabem.
settings-theme-folder-failed = Não foi possível abrir a pasta de temas: { $reason }
settings-theme-light = Claro
settings-theme-dark = Escuro
settings-restore-session = Reabrir ficheiros da última sessão
settings-hot-exit = Lembrar alterações não guardadas ao sair
settings-hot-exit-detail = Sair sem perguntar por cada separador não guardado. Os separadores não guardados e sem título voltam com o texto no próximo arranque, mesmo com a reabertura dos ficheiros da última sessão desativada. Fechar um único separador continua a perguntar.
settings-auto-save = Guardar ficheiros automaticamente
settings-auto-save-detail = Guarda um ficheiro que já tem nome quando sai do respetivo separador ou da janela e após uma breve pausa na escrita. Um ficheiro alterado no disco nunca é substituído.
settings-language = Idioma
settings-language-system = Igual ao sistema
settings-language-note = As alterações de idioma aplicam-se após reiniciar o Text³.
settings-save-failed = Não foi possível guardar as definições: { $reason }
tools-export-settings = Exportar definições…
tools-import-settings = Importar definições…
settings-file-filter = Definições do Text³
settings-exported = Definições exportadas.
settings-exported-macros = Definições exportadas. As macros incluem o texto escrito durante a gravação.
settings-export-failed = Definições não exportadas: { $reason }
settings-import-failed = Definições não importadas: { $reason }
settings-import-other = o ficheiro está danificado ou não é um ficheiro de definições exportado
settings-import-newer = o ficheiro foi exportado por uma versão mais recente do Text³
settings-import-macros-full = haveria demasiadas macros
settings-import-same = Estas definições já estão em uso.
settings-import-title = Importar definições?
settings-import-button = Importar
settings-import-changes = Definições que mudam: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = e mais { $count }
settings-import-shortcuts = Atalhos que mudam: { $count }
settings-import-themes = Temas: { $added } a adicionar, { $replaced } a substituir
settings-import-languages = Linguagens: { $added } a adicionar, { $replaced } a substituir
settings-import-recipes = Receitas: { $added } a adicionar, { $replaced } a substituir
settings-import-macros = Macros: { $added } a adicionar, { $replaced } a substituir
settings-import-note = Nada é eliminado. Contém apenas dados. Nenhum código é executado.
settings-import-backup = As definições atuais são guardadas primeiro como { $file }. Para voltar atrás, importe esse ficheiro. Os itens adicionados permanecem.
settings-import-no-backup = não foi possível guardar primeiro as definições atuais: { $reason }
settings-import-left = { $reason }. Já alterado: { $items }
settings-imported = Definições importadas.
settings-value-on = Sim
settings-value-off = Não
view-command-palette = Paleta de comandos…
palette-placeholder = Escreva um comando
view-markdown-source = Código-fonte Markdown
view-markdown-split = Código-fonte e pré-visualização Markdown
view-markdown-preview = Pré-visualização Markdown
preview-too-large = Este documento é demasiado grande para pré-visualizar.
preview-mermaid-unsupported-type = Tipo de diagrama não suportado; a mostrar o código-fonte.
preview-mermaid-unsupported-syntax = O diagrama usa sintaxe que não pode ser desenhada; a mostrar o código-fonte.
preview-mermaid-too-large = O diagrama é demasiado grande para ser desenhado; a mostrar o código-fonte.
menu-tools = Ferramentas
menu-encoding = Codificação
menu-format = Formatar e validar
menu-clean-lines = Ordenar e limpar linhas
menu-case = Alterar maiúsculas/minúsculas
menu-convert = Converter
menu-line-endings = Fins de linha
menu-indentation = Avanço
menu-compare = Comparar
menu-macros = Macros
menu-folding = Dobragem
menu-panes = Painéis
menu-lines = Linhas
menu-cursors = Vários cursores
menu-record-macro = Gravar macro
menu-stop-macro = Parar gravação de macro
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = Validar JSON
tools-json-format = Formatar JSON
tools-json-minify = Minificar JSON
tools-sort-lines = Ordenar linhas
tools-sort-lines-desc = Ordenar linhas por ordem decrescente
tools-sort-lines-natural = Ordenar linhas por ordem natural
tools-sort-lines-ignoring-case = Ordenar linhas sem distinguir maiúsculas de minúsculas
tools-unique-lines = Remover linhas duplicadas
tools-trim-trailing = Remover espaços no fim das linhas
tools-upper-case = Maiúsculas
tools-lower-case = Minúsculas
tools-title-case = Iniciais maiúsculas
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Codificar Base64
tools-base64-decode = Descodificar Base64
tools-url-encode = Codificar URL
tools-url-decode = Descodificar URL
tools-timestamp-utc = Converter data e hora (UTC)
tools-timestamp-local = Converter data e hora (local)
tools-uuid-insert = Inserir UUID
tools-base64-error = Base64 inválido: carácter inesperado na posição { $position }
tools-base64-not-text = O Base64 descodificado não é texto UTF-8 válido
tools-url-error = Codificação percentual inválida na posição { $position }
tools-timestamp-error = Não é um carimbo de data/hora Unix nem uma data ISO 8601
tools-convert-partial = { $count ->
    [one] Não foi possível converter 1 seleção; nada foi alterado
   *[other] Não foi possível converter { $count } seleções; nada foi alterado
}
tools-too-large = A seleção é demasiado grande para converter (limite de 10 MB)
tools-timestamp-done = Convertido com { $zone }
tools-zone-local = hora local (UTC{ $offset })
tools-to-lf = Converter fins de linha para LF
tools-to-crlf = Converter fins de linha para CRLF
tools-indent-default = Usar o avanço predefinido
tools-indent-spaces = Avançar com espaços
tools-indent-tabs = Avançar com tabulações
tools-indent-width-2 = Largura da tabulação: 2
tools-indent-width-4 = Largura da tabulação: 4
tools-indent-width-8 = Largura da tabulação: 8
tools-indent-to-spaces = Converter o avanço em espaços
tools-indent-to-tabs = Converter o avanço em tabulações
tools-indent-settings = Definições de avanço…
tools-choose-language = Escolher linguagem de sintaxe…
tools-open-link = Abrir ligação…
tools-json-valid = O JSON é válido
tools-done = Concluído. Anular reverte a alteração.
tools-no-change = Nada a alterar
tools-json-error = JSON inválido na linha { $line }, coluna { $column }: { $reason }
json-reason-unterminated-string = cadeia não terminada
json-reason-invalid-u-escape = escape \u inválido
json-reason-invalid-escape = escape inválido
json-reason-control-character-in-string = carácter de controlo na cadeia
json-reason-invalid-number = número inválido
json-reason-unexpected-character = carácter inesperado
json-reason-unexpected-content-after-the-value = conteúdo inesperado após o valor
json-reason-unexpected-comma = vírgula inesperada
json-reason-expected-a-string-key = esperava-se uma chave do tipo cadeia
json-reason-expected = esperava-se ':'
json-reason-expected-or-a-closing-bracket = esperava-se ',' ou um parêntese de fecho
json-reason-expected-a-value = esperava-se um valor
json-reason-empty-document = documento vazio
json-reason-unexpected-end-of-input = fim inesperado da entrada
json-reason-too-deeply-nested-to-format = aninhamento demasiado profundo para formatar
tools-compare = Comparar com…
compare-need-two = Abra outro separador para comparar.
compare-pick-placeholder = Comparar { $name } com
compare-count = { $count ->
    [0] Sem diferenças
    [one] 1 alteração
    [many] { $count } alterações
   *[other] { $count } alterações
    }
compare-to-left = Copiar esta alteração para a esquerda
compare-to-right = Copiar esta alteração para a direita
compare-stale = Um documento foi alterado durante a comparação. A comparação foi atualizada; tente novamente.
view-structured = Vista estruturada (CSV, JSON, XML, YAML)
csv-delimiter = Delimitador
csv-delimiter-comma = Vírgula
csv-delimiter-semicolon = Ponto e vírgula
csv-delimiter-tab = Tabulação
csv-delimiter-pipe = Barra vertical
csv-rows = { $count ->
    [one] 1 linha
    [many] { $count } linhas
   *[other] { $count } linhas
    }
csv-unterminated = Aspas não fechadas a partir da linha { $line }
csv-truncated = A mostrar as primeiras 200 000 linhas
csv-edit-cell = Editar célula
csv-insert-row-below = Inserir linha abaixo
csv-delete-row = Eliminar linha
csv-read-only = Ficheiro só de leitura: a grelha não pode ser editada
json-more = … mais { $count }
json-edit-value = Editar valor
json-rename-key = Mudar o nome da chave
json-add-after = Adicionar depois
json-add-inside = Adicionar dentro
json-delete-node = Eliminar
json-read-only = Ficheiro só de leitura: a árvore não pode ser editada
json-invalid-value = Não é um valor JSON válido
json-duplicate-key = O objeto já tem uma chave com este nome
xml-edit-value = Editar valor
xml-edit-text = Editar texto
xml-rename = Mudar o nome
xml-add-attribute = Adicionar atributo
xml-add-child = Adicionar elemento filho
xml-add-after = Adicionar depois
xml-delete = Eliminar
xml-invalid-name = Não é um nome XML válido
xml-duplicate-attribute = O elemento já tem um atributo com este nome
xml-not-well-formed = Esta alteração tornaria o XML inválido
yaml-not-preserved = Esta alteração mudaria outras partes do YAML
yaml-key-too-long = Uma chave pode ter no máximo 1024 caracteres
yaml-read-only-flow = O estilo de fluxo (escrito entre parênteses rectos) ainda não pode ser editado na árvore
yaml-read-only-anchor = Os valores com âncora (&) não podem ser editados na árvore
yaml-read-only-tag = Os valores com etiqueta (!) não podem ser editados na árvore
yaml-read-only-alias = Os aliases (*) não podem ser editados na árvore
yaml-read-only-block-scalar = Os blocos de texto (| ou >) ainda não podem ser editados na árvore
yaml-read-only-complex-key = As chaves complexas não podem ser editadas na árvore
yaml-read-only-document = Só o primeiro documento pode ser editado na árvore
yaml-read-only-layout = Esta entrada partilha as suas linhas com outro conteúdo e não pode ser alterada aqui
yaml-read-only-only-child = A única entrada não pode ser removida
dialog-open-link-title = Abrir esta ligação no navegador?
dialog-open-mail-title = Abrir este endereço no seu programa de correio?
dialog-open-link-host = Leva a: { $host }
button-open = Abrir
link-blocked = Por segurança, este tipo de ligação não é aberto.
open-link-none = Não há nenhum endereço Web ou de correio no cursor.
link-not-found = Ficheiro ligado não encontrado: { $target }
enc-windows-1252 = Europeu ocidental
enc-iso-8859-15 = Europeu ocidental
enc-windows-1250 = Europeu central
enc-iso-8859-2 = Europeu central
enc-windows-1251 = Cirílico
enc-koi8-r = Cirílico
enc-windows-1253 = Grego
enc-windows-1254 = Turco
enc-windows-1255 = Hebraico
enc-windows-1256 = Árabe
enc-windows-1257 = Báltico
enc-windows-874 = Tailandês
enc-shift_jis = Japonês
enc-euc-jp = Japonês
enc-gb18030 = Chinês simplificado
enc-big5 = Chinês tradicional
enc-euc-kr = Coreano
file-reopen-encoding = Reabrir com codificação…
file-save-encoding = Guardar com codificação…
encoding-reopen-title = Reabrir com codificação
encoding-save-title = Guardar com codificação
encoding-not-exact = Esta codificação não consegue abrir o ficheiro sem o alterar: { $reason }
encoding-unencodable = “{ $character }” não pode ser guardado como { $encoding }. Escolha outra codificação ou altere o texto; nada foi escrito.
encoding-save-first = Guarde ou anule as alterações antes de reabrir com outra codificação.
image-remote = As imagens remotas não são carregadas.
image-blocked = Só são mostradas imagens da pasta deste documento.
image-unsupported = Formato de imagem não suportado.
image-too-large = A imagem é demasiado grande para ser mostrada.
image-unreadable = Não foi possível ler a imagem.
settings-theme-high-contrast = Alto contraste escuro
settings-theme-high-contrast-light = Alto contraste claro
view-fold = Fechar secção
view-unfold = Abrir secção
view-unfold-all = Abrir todas as secções
settings-shortcuts = Atalhos de teclado
settings-keymap-preset = Predefinição
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Alterar
settings-shortcut-reset = Repor
settings-shortcut-press = Prima um atalho… (Esc cancela)
settings-shortcut-moved = Atalho movido de:
edit-find-in-folder = Procurar na pasta…
folder-search-placeholder = Procurar na pasta
folder-search-ignored = Procurar em ficheiros ignorados
folder-search-ignored-detail = Procura também no que o .gitignore indica e em pastas de compilação como target. Os ficheiros ocultos continuam de fora.
folder-search-ignored-count = Itens ignorados não pesquisados: { $count }
folder-search-run = Pesquisar
folder-search-stop = Parar
folder-search-no-folder = Escolher pasta
folder-search-summary = { $count ->
    [one] 1 correspondência
    [many] { $count } correspondências
   *[other] { $count } correspondências
    } em { $files ->
    [one] 1 ficheiro
    [many] { $files } ficheiros
   *[other] { $files } ficheiros
    }
app-check-updates = Procurar atualizações…
update-checking = A procurar atualizações…
update-up-to-date = Text³ { $version } é a versão mais recente.
update-no-releases = Ainda não foi publicada nenhuma versão do Text³.
update-failed = Não foi possível procurar atualizações: { $reason }
update-invalid = resposta inesperada
update-available-title = Text³ { $version } está disponível
update-available-body = Abra a página de transferência para o obter. O Text³ não transfere nem instala nada por si só.
update-open-page = Abrir página de transferência
update-later = Mais tarde
settings-check-updates = Procurar atualizações
settings-check-updates-detail = Consulta o github.com uma vez por dia sobre a compilação mais recente deste canal. Nada mais é enviado.
first-run-check-updates = Procurar atualizações uma vez por dia
first-run-check-updates-detail = Consulta o github.com sobre a versão mais recente. Nada mais é enviado. Pode alterar isto mais tarde em Definições › Geral.
first-run-check-updates-nightly-detail = Procura compilações noturnas, que são geradas a cada alteração e não são testadas como as versões. Consulta o github.com uma vez por dia. Nada mais é enviado. Pode alterar isto mais tarde em Definições › Geral.
settings-updates-off = Desativado
settings-updates-stable = Versões estáveis
settings-updates-nightly = Compilações noturnas
settings-updates-nightly-detail = As compilações noturnas são geradas a cada alteração e não são testadas como as versões. Consulta o github.com uma vez por dia. Nada mais é enviado.
update-status-available = Text³ { $version } está disponível
update-status-nightly = Há uma compilação noturna mais recente ({ $date })
update-nightly-title = Há uma compilação noturna mais recente
update-nightly-body = Compilada em { $date }. Abra a página de transferência para o obter. O Text³ não transfere nem instala nada por si só.
file-local-history = Histórico local…
menu-local-history = Histórico local
file-clear-history = Limpar histórico local…
history-title = Histórico local de { $name }
history-open = Abrir
history-restore = Restaurar
history-empty = Ainda não há versões guardadas. É mantida uma cópia sempre que guarda.
history-unreadable = Não foi possível ler esta versão.
history-just-now = Agora mesmo
history-minutes-ago = { $count ->
    [one] há 1 minuto
    [many] há { $count } minutos
   *[other] há { $count } minutos
    }
history-hours-ago = { $count ->
    [one] há 1 hora
    [many] há { $count } horas
   *[other] há { $count } horas
    }
history-days-ago = { $count ->
    [one] há 1 dia
    [many] há { $count } dias
   *[other] há { $count } dias
    }
history-purge-title = Eliminar todo o histórico local?
history-purge-body = As cópias guardadas de todos os ficheiros são removidas deste computador. Os seus ficheiros não são alterados.
history-purge-confirm = Eliminar histórico
history-purged = Histórico local eliminado.
settings-local-history = Manter histórico local dos ficheiros guardados
settings-local-history-detail = Mantém até 50 versões por ficheiro durante 30 dias, apenas neste computador.
file-open-log = Abrir no visualizador de registos…
log-lines = { $count ->
    [one] { $count } linha
    [many] { $count } linhas
   *[other] { $count } linhas
    }
log-indexing = A ler… { $percent }%
log-matches = { $count ->
    [one] { $count } linha correspondente
    [many] { $count } linhas correspondentes
   *[other] { $count } linhas correspondentes
    }
log-filter-hint = Filtrar linhas
log-bad-pattern = Padrão inválido
log-follow = Acompanhar
log-opened-large = { $name } é grande, por isso foi aberto só de leitura no visualizador de registos.
tab-pin = Afixar separador
tab-unpin = Desafixar separador
edit-add-cursor-above = Adicionar cursor acima
edit-add-cursor-below = Adicionar cursor abaixo
edit-add-cursors-to-line-ends = Adicionar cursores no fim das linhas
view-word-wrap = Moldar texto
view-check-spelling = Verificar ortografia
menu-go-to = Ir para
edit-next-spelling-error = Erro ortográfico seguinte
edit-prev-spelling-error = Erro ortográfico anterior
spell-no-suggestions = Sem sugestões
spell-add = Adicionar ao dicionário
spell-ignore = Ignorar neste documento
spell-no-errors = Sem erros ortográficos.
spell-dictionary-add-failed = Não foi possível adicionar a palavra: { $error }. As palavras guardadas não foram alteradas. Verifique o ficheiro do dicionário pessoal e tente novamente.
spell-search-paused = Ainda à procura de erros ortográficos. Prima { $shortcut } novamente para continuar.
spell-search-paused-no-shortcut = Ainda à procura de erros ortográficos. Escolha { $command } novamente para continuar.
spell-misspelled = Erro ortográfico: { $word }. Sugestões: { $suggestions }.
spell-misspelled-no-suggestions = Erro ortográfico: { $word }. Sem sugestões.
spell-needs-dictionary = A verificação ortográfica precisa de um dicionário Hunspell. Instale um para o seu idioma (por exemplo hunspell-pt-pt).
spell-needs-windows-language = A verificação ortográfica precisa de um idioma do Windows com ortografia. Adicione um em Definições › Hora e idioma › Idioma e região.
spell-unavailable = A verificação ortográfica ainda não está disponível neste sistema.
settings-spelling-language = Idioma da ortografia
settings-spelling-match = Automático (os seus idiomas)
view-minimap = Minimapa
view-invisible-characters = Caracteres invisíveis
status-invisibles-on = Caracteres invisíveis mostrados.
status-invisibles-off = Caracteres invisíveis ocultos.
view-indent-guides = Guias de avanço
status-indent-guides-on = Guias de avanço mostradas.
status-indent-guides-off = Guias de avanço ocultas.
view-column-guide = Guia de coluna
status-wrap-on = As linhas longas são agora moldadas à largura da janela.
status-wrap-off = As linhas longas já não são moldadas.
settings-word-wrap = Moldar linhas longas
settings-minimap = Mostrar minimapa
settings-invisibles = Mostrar caracteres invisíveis
settings-indent-guides = Mostrar guias de avanço
settings-indent-guides-detail = Em ficheiros de código, configuração e dados.
settings-color-swatches = Mostrar amostras de cor
settings-column-guide = Mostrar uma guia de coluna
settings-guide-column = Coluna da guia
settings-suggest-words = Sugerir palavras ao escrever código
settings-suggest-words-detail = Mostra, após três letras, palavras correspondentes dos separadores abertos e as palavras-chave da linguagem. Em Markdown e texto simples, utilize Completar palavra no menu Editar.
settings-close-pairs = Fechar parênteses e aspas automaticamente
settings-close-pairs-detail = Em ficheiros de código, configuração e dados. Também fecha etiquetas HTML e XML. Com texto selecionado, o parêntese ou as aspas que escrever ficam à volta dele.
settings-mark-word = Marcar outras ocorrências da palavra selecionada
edit-go-to-line = Ir para a linha…
edit-go-to-heading = Ir para o título…
edit-go-to-matching-bracket = Ir para o parêntese correspondente
edit-select-inside-brackets = Selecionar conteúdo entre parênteses
bracket-no-match = Não foi encontrado um parêntese correspondente.
goto-line-hint = Linha ou linha:coluna
goto-line-note = { $count ->
    [one] O documento tem 1 linha.
    [many] O documento tem { $count } de linhas.
   *[other] O documento tem { $count } linhas.
    }
goto-line-invalid = Introduza um número de linha, opcionalmente seguido de :coluna.
goto-heading-hint = Escreva para filtrar os títulos
goto-heading-none = Este documento não tem títulos.
edit-goto-anything = Ir para qualquer coisa…
goto-anything-hint = Nome do ficheiro, ou :linha, @símbolo, #texto
goto-anything-line = Ir para a linha { $line }
goto-anything-open = aberto
goto-anything-scanning = A listar ficheiros em { $folder }…
goto-anything-scanned = Ficheiros em { $folder }: { $count }
goto-anything-ignored = Itens ignorados não listados: { $count }
goto-anything-limit = Só são listados os primeiros { $max } ficheiros em { $folder }.
folder-search-no-access = Sem acesso a { $folder }. Escolha a pasta para poder pesquisar nela.
folder-access-message = Escolha { $folder } para dar ao Text³ acesso aos respetivos ficheiros.
goto-anything-no-access = Sem acesso a { $folder }. Escolha a pasta para listar os respetivos ficheiros.
folder-choose = Escolher pasta…
goto-anything-symbols-none = Nenhum símbolo neste documento.
goto-anything-matches-none = Nenhuma correspondência neste documento.
format-xml = XML
format-yaml = YAML
tools-tree-error = { $format } inválido na linha { $line }, coluna { $column }: { $reason }
edit-select-next-occurrence = Selecionar ocorrência seguinte
tools-record-macro = Iniciar ou parar a gravação de macro
tools-play-macro = Reproduzir macro
macro-recording = A gravar macro
macro-recorded = { $count ->
    [one] Macro gravada: 1 passo.
    [many] Macro gravada: { $count } de passos.
   *[other] Macro gravada: { $count } passos.
    }
tools-compare-saved = Comparar com a versão guardada
tools-compare-clipboard = Comparar com a área de transferência
compare-saved-label = { $name } (no disco)
compare-clipboard-label = Área de transferência
compare-saved-failed = Não foi possível ler o ficheiro guardado: { $reason }
compare-clipboard-empty = A área de transferência não contém texto para comparar.
error-save-disk-full = { $name } não foi guardado: o disco está cheio. O ficheiro no disco não foi alterado e o texto continua aqui. Liberte espaço ou utilize Guardar como para o guardar noutro local.
error-save-permission = { $name } não foi guardado: não tem permissão para escrever nesse local. O ficheiro no disco não foi alterado. Utilize Guardar como para o guardar noutro local.
error-save-read-only-volume = { $name } não foi guardado: o disco é só de leitura. O ficheiro no disco não foi alterado. Utilize Guardar como para o guardar noutro local.
auto-save-refused = Não guardado automaticamente: { $reason }
auto-save-changed = alterado no disco
auto-save-read-only = só de leitura
auto-save-disk-full = disco cheio
auto-save-permission = sem permissão de escrita
auto-save-missing = já não está no disco
auto-save-encoding = um carácter não existe em { $encoding }
disk-reloaded = { $name } foi alterado no disco e recarregado. Anular reverte a alteração.
disk-changed = Alterado no disco
disk-unreadable = Não foi possível ler do disco
disk-gone = Já não está no disco
disk-keep = Manter a minha versão
replace-preview-title = { $count ->
    [one] Substituir 1 correspondência?
    [many] Substituir { $count } correspondências?
   *[other] Substituir { $count } correspondências?
    }
replace-preview-confirm = { $count ->
    [one] Substituir 1
    [many] Substituir { $count }
   *[other] Substituir { $count }
    }
replace-preview-more = Só são mostradas as primeiras 200 linhas alteradas.
replace-preview-stale = O documento foi alterado; nada foi substituído. Execute novamente Substituir tudo.
encoding-detected = Aberto como { $encoding } (detetado a partir do conteúdo do ficheiro).
encoding-suggested = Sugerida com base no conteúdo do ficheiro: { $encoding }. Verifique a pré-visualização antes de abrir.
app-about = Acerca do Text³
menu-help = Ajuda
app-help = Ajuda do Text³
app-keyboard-shortcuts = Atalhos de teclado
app-report-problem = Comunicar um problema
about-version = Versão { $version }
about-license = Livre e de código aberto ao abrigo da Mozilla Public License 2.0.
about-ai = Desenvolvido com ajuda de IA (Claude, da Anthropic) sob a direção do responsável pelo projeto.
about-notices = Os componentes de terceiros e as respetivas licenças estão listados em THIRD_PARTY_NOTICES, incluído em cada versão.
about-source = Código-fonte e problemas no GitHub
about-privacy = Política de privacidade
about-sponsor = Patrocinar o Text³ no GitHub
about-support = O Text³ é gratuito, funciona offline e não tem anúncios nem rastreio. O desenvolvimento é financiado por patrocínios.
about-support-store = O Text³ é gratuito e funciona offline, sem anúncios nem rastreio.
about-star = Dar uma estrela ao Text³ no GitHub
support-title = Apoie o Text³
support-sponsor = Patrocinar no GitHub
support-star = Dar uma estrela no GitHub
support-thanks = Obrigado por usar o Text³.
support-done = Concluído
support-dont-show = Não mostrar novamente
settings-support-note = Mostrar a nota de apoio após atualizações
support-link-hint = Abre o github.com no navegador
# The optional support purchase of the store builds. "Support" means backing
# the project, not technical help; do not write "donate". $price is the
# store's own price text, such as "4.99 €".
app-support = Apoiar o Text³…
support-once = Uma compra de apoio é um pagamento único. É opcional e não desbloqueia nada.
support-buy = Apoiar com { $price }
support-loading = A obter os preços da loja.
support-unreachable = Não foi possível contactar a loja.
support-retry = Tentar novamente
support-disabled = As compras estão desativadas neste dispositivo.
support-working = A aguardar a loja.
support-pending = A aguardar aprovação.
support-failed = A compra não foi concluída.
support-bought = Obrigado pelo seu apoio.
tools-xml-validate = Validar XML
tools-yaml-validate = Validar YAML
tools-markup-valid = O { $format } é válido
file-open-recent = Abrir recente…
file-save-all = Guardar tudo
file-revert = Reverter para a versão guardada
recent-hint = Escreva para filtrar os ficheiros recentes
recent-none = Ainda não há ficheiros recentes.
revert-title = Descartar as alterações em { $name }?
revert-body = O ficheiro é recarregado do disco. Anular recupera as suas alterações.
revert-confirm = Descartar e recarregar
revert-done = { $name } foi recarregado do disco.
status-saved-all = { $count ->
    [0] Nada para guardar.
    [one] 1 ficheiro guardado.
    [many] { $count } de ficheiros guardados.
   *[other] { $count } ficheiros guardados.
    }
edit-toggle-comment = Alternar comentário de linha
edit-complete-word = Completar palavra
menu-bookmarks = Marcadores
edit-toggle-bookmark = Alternar marcador
edit-next-bookmark = Marcador seguinte
edit-prev-bookmark = Marcador anterior
edit-go-to-bookmark = Ir para marcador…
edit-clear-bookmarks = Limpar marcadores
bookmark-added = Marcador adicionado na linha { $line }.
bookmark-removed = Marcador removido da linha { $line }.
bookmark-wrapped-first = Voltou ao primeiro marcador.
bookmark-wrapped-last = Voltou ao último marcador.
bookmark-none = Este documento não tem marcadores.
bookmark-cleared = Marcadores limpos.
bookmark-hint = Escreva para filtrar marcadores
bookmark-line = Linha { $line }
menu-markdown = Markdown
edit-md-bold = Negrito
edit-md-italic = Itálico
edit-md-code = Código em linha
edit-md-link = Ligação
edit-md-heading = Título
edit-md-bullet = Lista com marcas
edit-md-numbered = Lista numerada
edit-md-task = Lista de tarefas
edit-md-quote = Citação
md-heading-level = Título de nível { $level }.
md-heading-removed = Título removido.
edit-indent = Avançar linhas
edit-outdent = Recuar linhas
comment-unsupported = Este tipo de ficheiro não tem comentários de linha.
completion-list = Sugestões
completion-count = { $count ->
    [one] Uma sugestão
    [many] { $count } sugestões
   *[other] { $count } sugestões
    }
completion-none = Sem sugestões
tab-close-others = Fechar outros separadores
tab-close-all = Fechar todos os separadores
file-copy-path = Copiar caminho do ficheiro
file-reveal-macos = Mostrar no Finder
file-reveal-windows = Mostrar no Explorador de Ficheiros
file-reveal-other = Mostrar no gestor de ficheiros
status-path-copied = Caminho do ficheiro copiado.
tabs-kept-unsaved = { $count ->
    [one] 1 separador com alterações não guardadas foi mantido aberto.
    [many] { $count } separadores com alterações não guardadas foram mantidos abertos.
   *[other] { $count } separadores com alterações não guardadas foram mantidos abertos.
    }
status-indent-tabs = Tabulações
status-indent-spaces = Espaços: { $count }
find-searching = A pesquisar…
compare-ignore-whitespace = Ignorar espaços em branco
tools-compare-file = Comparar com um ficheiro…
compare-file-failed = Não foi possível comparar com { $name }: { $reason }
cli-help =
    Utilização:
      text3 [FICHEIRO…]                 abrir ficheiros
      text3 FICHEIRO:12:5               abrir um ficheiro numa linha e coluna
      text3 --wait FICHEIRO             esperar até os ficheiros serem fechados
      text3 -                           abrir a saída de outro programa
      text3 --diff ESQUERDA DIREITA     comparar dois ficheiros lado a lado
      text3 --version                   mostrar a versão
      text3 --help                      mostrar esta ajuda
    Utilize -- antes de nomes de ficheiro que comecem por hífen.
input-too-large = A entrada tem mais de { $size } MB e não foi aberta.
input-unreadable = Não foi possível ler a entrada como texto UTF-8 ou UTF-16.
cli-unknown-option = Opção desconhecida { $option }.
cli-diff-needs-two = --diff precisa de dois ficheiros: text3 --diff ESQUERDA DIREITA
window-move-tab-left = Mover separador para a esquerda
window-move-tab-right = Mover separador para a direita
edit-skip-occurrence = Saltar para a ocorrência seguinte
edit-select-all-occurrences = Selecionar todas as ocorrências
too-many-cursors = Seriam necessários mais de 10 000 cursores. Nada foi selecionado.
no-word-at-cursor = Não há nenhuma palavra no cursor.
edit-insert-at-cursors = Inserir texto ou números…
insert-at-cursors-hint = Texto, ou números como 1, 10+5, 001, 0x0A
insert-at-cursors-empty = Escreva texto, ou um número inicial com um +passo ou -passo opcional. Comece com um apóstrofo para inserir um número como texto.
insert-at-cursors-numbers = Insere { $values } em { $count ->
        [one] 1 cursor
       *[other] { $count } cursores
    }
insert-at-cursors-text = Insere «{ $text }» em { $count ->
        [one] 1 cursor
       *[other] { $count } cursores
    }
insert-at-cursors-below-zero = A sequência fica abaixo de 0 no cursor { $n }. Use um passo menor.
insert-at-cursors-too-large = A sequência fica demasiado grande no cursor { $n }. Use um início ou passo menor.
insert-at-cursors-nothing = Nada foi inserido.
tools-play-macro-times = Reproduzir macro várias vezes…
macro-times-hint = Número de vezes
macro-times-note = De 1 a { $max }
macro-times-invalid = Introduza um número de 1 a { $max }.
view-outline = Estrutura
view-distraction-free = Modo sem distrações
focus-mode-on = Modo sem distrações. Prima Esc para sair.
focus-mode-off = Modo sem distrações desativado
view-log-follow = Acompanhar registo
view-compare-ignore-whitespace = Ignorar espaços na comparação
outline-empty = Não existem títulos neste documento.
outline-close = Fechar estrutura
folder-replace-placeholder = Substituir por
folder-replace-name = Substituir na pasta por
folder-replace-run = Substituir nos ficheiros…
replace-files-title = Substituir { $count ->
    [one] { $count } correspondência
    [many] { $count } correspondências
   *[other] { $count } correspondências
    } em { $files ->
    [one] { $files } ficheiro
    [many] { $files } ficheiros
   *[other] { $files } ficheiros
    }?
replace-files-body = Os ficheiros abertos num separador são alterados aí e a alteração pode ser anulada; guarde-os manualmente. Os restantes ficheiros são guardados agora e o conteúdo anterior é mantido no histórico local, se estiver ativado. Um ficheiro que tenha sido alterado no disco entretanto é ignorado.
replace-files-confirm = { $files ->
    [one] Substituir em { $files } ficheiro
   *[other] Substituir em { $files } ficheiros
}
replace-files-no-history = O histórico local está desligado, por isso os ficheiros guardados agora não podem ser restaurados.
replace-files-done = { $count ->
    [one] { $count } correspondência substituída
    [many] { $count } correspondências substituídas
   *[other] { $count } correspondências substituídas
    } em { $files ->
    [one] { $files } ficheiro
    [many] { $files } ficheiros
   *[other] { $files } ficheiros
    } (abertos em separadores: { $open }, não guardados).
replace-files-failed = { $failed ->
    [one] { $failed } ficheiro não foi alterado:
    [many] { $failed } ficheiros não foram alterados; primeiro:
   *[other] { $failed } ficheiros não foram alterados; primeiro:
    } { $first }
image-outside = Esta imagem está fora da pasta do documento.
image-allow = Mostrar imagens desta pasta
cli-help-integration =
    Integração com o gestor de ficheiros (apenas o utilizador atual):
      text3 --register            adiciona o Text³ a "Abrir com" (Linux, Windows)
      text3 --unregister          remove-o novamente
      text3 --default-apps[=plain,markdown,code,data,web]
                                  tornar o Text³ a aplicação predefinida para estes ficheiros
cli-registered = O Text³ foi adicionado a "Abrir com". { $place }
cli-unregistered = O Text³ foi removido de "Abrir com".
cli-register-failed = Não foi possível alterar a integração com o gestor de ficheiros: { $reason }
cli-register-macos = No macOS não é necessário registar nada: assim que o Text³.app estiver na pasta Aplicações, o Finder disponibiliza-o em "Abrir com".
cli-register-store-windows = A versão da Microsoft Store não precisa de registo: o Windows oferece o Text³ em "Abrir com" e as aplicações predefinidas escolhem-se em Definições › Aplicações › Aplicações predefinidas.
cli-default-apps-set = O Text³ abre agora estes tipos de ficheiro: { $types }
cli-default-apps-unknown = Grupo de tipos de ficheiro desconhecido: { $group }. Grupos conhecidos: plain, markdown, code, data, web.
setup-title = Configurar o Text³
default-apps-title = Abrir ficheiros com o Text³
default-apps-body = O Text³ pode ser a aplicação que abre estes ficheiros quando faz duplo clique neles. Pode alterar isto mais tarde em Definições › Geral.
default-apps-body-windows = No Windows, é o utilizador que escolhe as aplicações predefinidas: o Text³ abre Definições › Aplicações predefinidas, onde escolhe o Text³ para cada tipo de ficheiro.
default-apps-unavailable = Esta cópia do Text³ não pode alterar as aplicações predefinidas: é uma cópia portátil ou, no macOS, não foi iniciada a partir do Text³.app.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = O Text³ não pode alterar as aplicações predefinidas: falta o programa xdg-mime. Instale o pacote xdg-utils e volte a abrir esta janela.
default-apps-stopped = A tarefa em segundo plano parou.
default-apps-plain = Texto e registos
default-apps-markdown = Markdown
default-apps-code = Código-fonte e scripts
default-apps-data = Dados e configuração
default-apps-web = Páginas web e estilos
default-apps-is-default = já é o Text³
default-apps-apply = Tornar o Text³ predefinido
default-apps-open-settings = Abrir Definições do Windows
default-apps-not-now = Agora não
default-apps-close = Fechar
window-close = Fechar
default-apps-done = O Text³ abre agora os tipos de ficheiro escolhidos.
default-apps-settings-opened = As Definições do Windows estão abertas: escolha o Text³ para os tipos de ficheiro que deve abrir.
default-apps-failed = Não foi possível alterar as aplicações predefinidas: { $reason }
settings-default-apps = Aplicações predefinidas
settings-default-apps-button = Escolher tipos de ficheiro…
settings-tab-general = Geral
settings-tab-editor = Editor
settings-tab-appearance = Aspeto
settings-shortcut-search = Pesquisar comandos ou teclas
settings-font = Tipo de letra
settings-font-default = Monoespaçado integrado
settings-font-filter = Filtrar tipos de letra
settings-font-none = Nenhum tipo de letra correspondente
settings-font-count = { $count ->
    [one] 1 tipo de letra
   *[other] { $count } tipos de letra
    }
settings-font-loading = A procurar tipos de letra instalados…
settings-font-missing = O tipo de letra { $font } não foi encontrado; a utilizar o tipo de letra integrado.
language-auto = Detetar automaticamente
language-choose = Escolher a linguagem de sintaxe deste separador
tools-xml-format = Formatar XML
tools-save-macro = Guardar macro…
tools-play-saved-macro = Reproduzir macro guardada…
tools-delete-saved-macro = Eliminar macro guardada…
macro-save-hint = Nome da macro
macro-save-note = Uma macro guardada com o mesmo nome é substituída.
macro-save-empty = Nada para guardar: grave primeiro uma macro.
macro-saved = Macro guardada: { $name }
macro-deleted = Macro eliminada: { $name }
macro-name-invalid = Escreva um nome de 1 a { $max } carateres numa só linha.
macro-save-too-large = Esta macro é demasiado longa para ser guardada.
macro-save-full = É possível guardar no máximo { $max } macros. Elimine uma primeiro.
macro-save-failed = Não foi possível guardar as macros: { $error }
macro-saved-hint = Escreva para filtrar as macros guardadas
macro-saved-none = Ainda não há macros guardadas.
settings-shortcut-import-npp = Importar do Notepad++…
settings-shortcut-import-npp-hint = Escolha um shortcuts.xml do Notepad++. No Windows, encontra-se em %AppData%\Notepad++\shortcuts.xml.
settings-shortcut-import-npp-done = Importados do Notepad++: { $imported }. Ignorados: { $skipped }. Conflitos por resolver: { $conflicts }.
settings-shortcut-import-npp-failed = Não foi possível importar { $name }: { $reason }
settings-shortcut-import-npp-too-large = O ficheiro tem mais de 1 MiB.
settings-shortcut-import-npp-invalid = O ficheiro não é um shortcuts.xml válido do Notepad++.
view-split-right = Dividir à direita
view-split-down = Dividir para baixo
view-close-pane = Fechar painel
view-focus-next-pane = Ir para o painel seguinte
view-focus-prev-pane = Ir para o painel anterior
view-focus-next-region = Ir para a região seguinte
view-focus-prev-region = Ir para a região anterior
status-pane-limit = Limite de painéis atingido (no máximo { $max }).
a11y-csv-grid = Tabela CSV
a11y-log-lines = Linhas do registo
a11y-grid-cell = Linha { $row }, coluna { $column }: { $name }
a11y-grid-cell-plain = Linha { $row }, coluna { $column }
a11y-grid-column-header = Cabeçalho da coluna { $column }
a11y-grid-row-header = Linha { $row }
a11y-edit-field = A editar: { $item }
a11y-json-tree = Árvore JSON
a11y-xml-tree = Árvore XML
a11y-yaml-tree = Árvore YAML
a11y-tree-item = Nível { $level }
a11y-tree-item-expanded = Nível { $level }, expandido
a11y-tree-item-collapsed = Nível { $level }, fechado
a11y-tree-object = Objeto, entradas: { $count }
a11y-tree-list = Lista, itens: { $count }
a11y-tree-element = Elemento { $name }
a11y-tree-attribute = Atributo { $name }
a11y-tree-text = Texto
a11y-pane = Painel { $pane } de { $count }: { $name }
a11y-pane-active = Painel { $pane } de { $count }: { $name }, ativo
a11y-pane-editor = Editor de texto, painel { $pane } de { $count }: { $name }
a11y-mermaid-flowchart = Fluxograma. Nós: { $nodes }, ligações: { $links }.
a11y-mermaid-sequence = Diagrama de sequência. Participantes: { $participants }, mensagens: { $messages }.
a11y-mermaid-state = Diagrama de estados. Estados: { $states }, transições: { $transitions }.
a11y-mermaid-class = Diagrama de classes. Classes: { $classes }, relações: { $relations }.
a11y-mermaid-er = Diagrama entidade-relação. Entidades: { $entities }, relações: { $relations }.
a11y-mermaid-gantt = Gráfico de Gantt, { $title }. Secções: { $sections }, tarefas: { $tasks }, de { $start } a { $end }.
a11y-mermaid-gantt-untitled = Gráfico de Gantt. Secções: { $sections }, tarefas: { $tasks }, de { $start } a { $end }.
preview-mermaid-gantt-excludes = Os dias excluídos são ignorados; as durações contam dias de calendário.
a11y-mermaid-pie = Gráfico circular, { $title }. { $list }.
a11y-mermaid-pie-untitled = Gráfico circular. { $list }.
a11y-mermaid-journey = Percurso do utilizador, { $title }. Secções: { $sections }, tarefas: { $tasks }.
a11y-mermaid-journey-untitled = Percurso do utilizador. Secções: { $sections }, tarefas: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Cronologia, { $title }. Períodos: { $periods }, eventos: { $events }.
a11y-mermaid-timeline-untitled = Cronologia. Períodos: { $periods }, eventos: { $events }.
a11y-mermaid-mindmap = Mapa mental, { $root }. Ideias: { $ideas }.
a11y-mermaid-quadrant = Gráfico de quadrantes, { $title }. Pontos: { $list }.
a11y-mermaid-quadrant-untitled = Gráfico de quadrantes. Pontos: { $list }.
preview-mermaid-pie-ignored = As fatias com valor zero ou negativo não são mostradas.
a11y-task-empty = Tarefa vazia
a11y-shortcut-change = Alterar o atalho de { $command }
a11y-shortcut-change-current = Alterar o atalho de { $command }, atual: { $keys }
a11y-shortcut-reset = Repor o atalho de { $command }
status-line-ending-choose = Alterar as quebras de linha deste ficheiro
status-encoding-choose = Reabrir ou guardar com outra codificação
status-indent-choose = Alterar o avanço deste ficheiro
status-position-choose = Ir para a linha
a11y-settings-sections = Secções das definições
a11y-tab-strip = Ficheiros abertos
a11y-tab-unsaved = { $name }, alterações não guardadas
a11y-tab-log = { $name }, visualizador de registos, só de leitura
a11y-tab-compare = { $left } comparado com { $right }
migration-copied = As definições e os dados de uma versão anterior foram copiados para o Text³. As pastas antigas não foram alteradas.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "\u00A0" }000
count-status = Carateres: { $chars } · Palavras: { $words }
count-status-selection = Carateres: { $chars } de { $total-chars } · Palavras: { $words } de { $total-words }
count-choose = Contagem de carateres, palavras, linhas e bytes
count-a11y-pending = Carateres e palavras: ainda não contados. Abra para contar.
count-heading-selection = Seleção
count-heading-document = Documento
count-characters = Carateres
count-characters-no-spaces = Carateres (sem espaços)
count-words = Palavras
count-lines = Linhas
count-bytes = Bytes ({ $encoding })
count-unencodable = Alguns carateres não podem ser guardados como { $encoding }.
count-counting = A contar…
settings-show-counts = Mostrar a contagem de carateres e palavras na barra de estado
view-folder-sidebar = Barra lateral de pasta
file-open-folder = Abrir pasta…
view-reveal-in-sidebar = Mostrar o ficheiro ativo na barra lateral
sidebar-refresh = Atualizar
sidebar-close = Fechar a barra lateral de pasta
sidebar-name = Barra lateral de pasta: { $folder }
sidebar-name-empty = Barra lateral de pasta
sidebar-empty-title = Nenhuma pasta aberta
sidebar-empty-body = Abra uma pasta para ver os ficheiros aqui.
sidebar-loading = A carregar…
sidebar-more = { $count ->
    [one] … e mais 1
   *[other] … e mais { $count }
    }
sidebar-failed = Não foi possível ler esta pasta: { $reason }
sidebar-open = Abrir
sidebar-open-other-pane = Abrir no outro painel
sidebar-new-file = Novo ficheiro
sidebar-new-folder = Nova pasta
sidebar-rename = Mudar o nome
sidebar-trash = Mover para o Lixo
sidebar-name-field = Nome
sidebar-trashed = { $name } movido para o { $bin }
sidebar-bin-macos = Lixo
sidebar-bin-windows = Reciclagem
sidebar-bin-other = Lixo
sidebar-trash-title = Mover { $name } para o { $bin }?
sidebar-trash-body = Itens no interior: { $count }. Pode restaurá-la a partir do { $bin }.
sidebar-err-exists = { $name } já existe aqui.
sidebar-err-invalid = Um nome não pode estar vazio nem conter \ : * ? { "\"" } < > |.
sidebar-err-outside = Isto está fora da pasta aberta.
sidebar-err-rename = Não foi possível mudar o nome de { $name }: { $reason }. Nada foi alterado.
sidebar-err-create = Não foi possível criar { $name }: { $reason }. Nada foi alterado.
sidebar-err-trash = Não foi possível mover { $name } para o { $bin }: { $reason }. Não foi eliminado.
sidebar-renamed = Nome alterado: { $name }
sidebar-created = Criado: { $name }
file-rename = Mudar o nome do ficheiro
goto-anything-no-folder = Guarde o ficheiro ou abra uma pasta para listar os ficheiros.

language-open-folder = Abrir pasta de definições de linguagem
language-folder-failed = Não foi possível abrir a pasta de definições de linguagem: { $reason }
language-loaded = Linguagem «{ $name }» carregada.
language-error-line = { $file }, linha { $line }: { $reason }
language-error-format = esperado chave = valor
language-error-key = chave desconhecida «{ $key }»
language-error-value = «{ $key }» tem um valor não permitido
language-error-limit = «{ $key }» tem mais de { $max } entradas
language-error-name = { $file }: o nome está em falta ou já é usado por outra linguagem
language-error-size = { $file } é maior do que { $max } KB
language-error-read = Não foi possível ler { $file }: { $reason }
language-error-encoding = { $file } não é texto UTF-8
language-error-too-many = { $file } não foi lido: só são lidos os primeiros { $max } ficheiros de linguagem
language-error-skipped = { $error }. Este ficheiro não foi carregado; as outras linguagens continuam a funcionar. Corrija-o e guarde novamente.

language-pick-hint = Escreva para filtrar as linguagens de sintaxe
theme-error-line = { $file }, linha { $line }: { $reason }
theme-error-format = esperado chave = valor
theme-error-key = chave desconhecida «{ $key }»
theme-error-color = «{ $key }» não é uma cor #RRGGBB
theme-error-style = «{ $key }» só admite bold, italic ou underline depois da cor
theme-error-name = { $file }: o nome está em falta
theme-error-size = { $file } é maior do que { $max } KB
theme-error-encoding = { $file } não é texto UTF-8
theme-error-read = Não foi possível ler { $file }: { $reason }
theme-error-too-many = { $file } não foi lido: só são lidos os primeiros { $max } ficheiros de tema
theme-error-kept = { $error }. O tema mantém o aspeto atual; corrija o ficheiro e guarde novamente.
theme-file-missing = O ficheiro do tema está em falta ou vazio. O tema mantém o aspeto atual; restaure o ficheiro e guarde-o.
theme-contrast-low = Contraste baixo: «{ $key }» sobre «{ $background }» é de { $ratio }:1. Recomenda-se pelo menos { $needed }:1.

file-print = Imprimir…
file-export-pdf = Exportar como PDF…
print-line-numbers = Números de linha
print-syntax-colors = Cores de sintaxe
print-header-footer = Cabeçalho e rodapé
print-range = Texto a imprimir
print-range-all = Todo o texto
print-range-selection = Seleção
print-markdown-label = Markdown:
print-markdown = Markdown
print-markdown-source = Código-fonte
print-markdown-preview = Pré-visualização
print-page-of = Página { $page } de { $pages }
print-preparing = A preparar { $name } para impressão
print-failed = { $name } não foi impresso. O seu texto não foi alterado.
print-quit-waiting = O Text³ fecha quando { $name } tiver sido enviado para a impressora. Saia novamente para fechar já.
print-quit-waiting-export = O Text³ fecha quando { $pdf } tiver sido guardado. Saia novamente para fechar já sem ele.
pdf-export-title = Exportar como PDF
pdf-export-button = Exportar
pdf-export-selection = Apenas a seleção
pdf-exporting = A exportar { $pdf }. Prima Esc para parar.
pdf-exported = { $pdf } exportado
pdf-export-failed = { $pdf } não foi guardado: { $reason }. O seu texto não foi alterado. Escolha outro local e tente novamente.
pdf-export-tab-closed = { $pdf } não foi exportado: o separador foi fechado.
pdf-reason-denied = não pode guardar nessa pasta
pdf-reason-full = o disco está cheio
pdf-reason-no-printer = a impressora «Microsoft Print to PDF» está desativada nas Funcionalidades do Windows ou não está instalada
pdf-reason-printer = a impressora «Microsoft Print to PDF» comunicou um problema com o trabalho
pdf-reason-other = o sistema não conseguiu escrever o PDF
pdf-reason-open = esse ficheiro está aberto no Text³
pdf-export-in-use = { $pdf } está a ser usado por outra app, por isso não foi substituído. O novo PDF é { $kept }.
pdf-export-appeared = Um ficheiro chamado { $pdf } apareceu durante a exportação, por isso não foi substituído. O novo PDF é { $kept }.
goto-anything-moved = Este atalho agora imprime. Ir para qualquer coisa é { $shortcut }.
macos-local-network-usage = Permite que a janela de impressão encontre impressoras na sua rede local. O Text³ não usa isto para mais nada.

# Toolbar (#548)
view-toolbar = Barra de ferramentas
menu-show = Mostrar
settings-tab-toolbar = Barra de ferramentas
settings-toolbar-show = Mostrar a barra de ferramentas
settings-toolbar-items = Itens da barra de ferramentas
settings-toolbar-move-up = Mover para cima
settings-toolbar-move-down = Mover para baixo
settings-toolbar-remove = Remover
settings-toolbar-add-command = Adicionar comando…
settings-toolbar-add-separator = Adicionar separador
settings-toolbar-reset = Repor predefinição
settings-toolbar-hint = Os comandos são adicionados a seguir ao item selecionado. Arraste os itens para os reordenar.
settings-toolbar-separator = Separador
settings-toolbar-empty = A barra de ferramentas não tem itens. Adicione um comando ou reponha a predefinição.
settings-toolbar-moved = { $command }, posição { $position } de { $count }
toolbar-customize = Personalizar barra de ferramentas…
toolbar-hide = Ocultar barra de ferramentas
toolbar-remove-item = Remover da barra de ferramentas
toolbar-more = Mais comandos da barra de ferramentas
a11y-toolbar = Barra de ferramentas
palette-add-to-toolbar = Escolha um comando para adicionar à barra de ferramentas
palette-on-toolbar = Na barra de ferramentas

# Toolbar appearance (#780)
toolbar-display = Mostrar
toolbar-icons-only = Apenas ícones
toolbar-icons-text = Ícones e texto
toolbar-text-only = Apenas texto
toolbar-icon-size = Tamanho dos ícones
toolbar-icon-small = Pequeno
toolbar-icon-large = Grande
toolbar-change-icon = Alterar ícone…
toolbar-reset-icon = Repor ícone

# Change marks against the committed version (#466)
tools-compare-committed = Comparar com a versão confirmada
compare-committed-label = Versão confirmada
edit-next-change = Alteração seguinte
edit-prev-change = Alteração anterior
edit-stage-change = Preparar alteração
edit-discard-change = Descartar alteração
change-staged = Alteração { $index } de { $total } preparada.
change-staged-unsaved = Alteração { $index } de { $total } preparada a partir do texto no editor (ainda não guardado).
change-discarded = Alteração { $index } de { $total } descartada.
change-already-staged = A alteração { $index } já está preparada.
change-none-here = Não há nenhuma alteração no cursor.
change-err-no-git = O Git não foi encontrado. Nada foi alterado.
change-err-locked = O Git está ocupado com outra operação (index.lock). Tente novamente dentro de instantes.
change-err-conflict = Este ficheiro tem conflitos de fusão. Resolva-os primeiro.
change-err-failed = Não foi possível preparar a alteração: { $reason }. O seu texto não foi alterado.
change-err-encoding = Só é possível preparar ficheiros UTF-8. Nada foi alterado.
settings-change-marks = Marcar linhas alteradas na margem
change-added = Alteração { $index } de { $total }, { $count ->
    [1] linha { $first }
   *[other] linhas { $first } a { $last }
    }, adicionada
change-changed = Alteração { $index } de { $total }, { $count ->
    [1] linha { $first }
   *[other] linhas { $first } a { $last }
    }, alterada
change-deleted = Alteração { $index } de { $total }, eliminada antes da linha { $line }
change-deleted-end = Alteração { $index } de { $total }, eliminada no fim
change-none = Sem alterações desde o último commit.
change-not-committed = Este ficheiro não tem versão confirmada.
change-too-large = Ficheiro demasiado grande para marcas de alteração.
compare-committed-unavailable = Não foi possível iniciar a leitura da versão submetida.
change-tip-added = Linha adicionada
change-tip-changed = Linha alterada
change-tip-deleted = Linhas eliminadas acima
settings-keymode = Modo de teclas
settings-keymode-standard = Predefinido
settings-keymode-vim = Vim
view-vim-mode = Teclas do Vim
vim-mode-normal = NORMAL
vim-mode-insert = INSERÇÃO
vim-mode-visual = VISUAL
vim-mode-visual-line = VISUAL DE LINHA
vim-announce-normal = Modo normal
vim-announce-insert = Modo de inserção
vim-announce-visual = Modo visual
vim-announce-visual-line = Modo visual de linha
vim-too-large = Essa quantidade produziria texto a mais. Nada foi alterado.
vim-label-search = Pesquisar
vim-label-search-back = Pesquisar para trás
vim-label-command = Linha de comandos
vim-not-found = Padrão não encontrado: { $pattern }
vim-no-search = Nenhuma pesquisa anterior
vim-not-a-command = Não é um comando do Text³: { $text }
vim-press-esc = Nada foi alterado. Prima Esc para continuar.
vim-macro-not-kept = A macro { $name } não foi gravada: o rato, os menus e as pesquisas não podem ser reproduzidos.
vim-macro-none-yet = Não há macro para repetir.
vim-macro-missing = Não existe a macro { $name }.
vim-macro-ended = A macro foi interrompida: demorou demasiado ou gerou demasiado texto. Anular reverte tudo.

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Abrir pasta de extensões
extensions-folder-failed = Não foi possível abrir a pasta de extensões: { $reason }
menu-extensions = Extensões
extensions-install-folder = Instalar extensão a partir de uma pasta…
extensions-install-file = Instalar extensão a partir de um ficheiro…
extensions-file-filter = Arquivo de extensão
extensions-manage = Gerir extensões…
extensions-use = Usar extensões
extensions-none = Nenhuma extensão instalada.
extension-not-loaded = Não carregada: { $reason }
extension-remove = Remover…
extension-remove-name = Remover “{ $name }”…
extension-install-title = Instalar “{ $name }”?
extension-replace-title = Substituir “{ $name }”?
extension-install-version = Versão { $version }
extension-install-author = Autor: { $author }
extension-install-description = Descrição: { $description }
extension-install-contents = Linguagens: { $languages }, temas: { $themes }, receitas: { $recipes }
extension-install-data-only = Contém apenas dados. Nenhum código é executado.
extension-install-commands = Comandos: { $names }
extension-command-name = “{ $name }”
extension-code-unavailable = Esta versão do Text³ não executa código de extensões, pelo que os comandos da extensão não estão disponíveis.
extension-install-hash = SHA-256
extension-replace-installed = Instalada: versão { $version }
extension-replace-new = Nova: versão { $version }
extension-replace-note = Os ficheiros instalados são removidos.
extension-replace-unreadable = Não é possível ler a versão instalada.
extension-install-confirm = Instalar
extension-replace-confirm = Substituir
extension-installed = Extensão instalada: { $name }
extension-preparing = A verificar a extensão…
extension-same = Esta extensão já está instalada.
extension-install-failed = Não instalada: { $reason }. Nada foi alterado.
extension-error-archive = o arquivo está danificado ou não pode ser lido
extension-error-entry = “{ $file }” tem um caminho não permitido
extension-error-duplicate = “{ $file }” aparece duas vezes
extension-error-archive-size = o arquivo contém demasiados dados quando descomprimido
extension-error-write = não foi possível escrever os ficheiros
extension-error-changed = a extensão instalada mudou depois de a caixa de diálogo ser mostrada
extension-error-read = não foi possível ler os ficheiros
extension-what-mb = MB
extension-error-package = { $package }: { $reason }
extension-error-manifest = package.toml está em falta ou é inválido
extension-error-id = o nome da pasta só pode usar a-z, 0-9 e “-”, no máximo 32 carateres
extension-error-file-id = o nome do ficheiro só pode usar a-z, 0-9 e “-”, no máximo 32 carateres
extension-error-limit = mais de { $max } { $what }
extension-what-packages = pacotes
extension-what-files = ficheiros
extension-error-link = “{ $file }” é uma ligação; as ligações não são seguidas
extension-error-recipe = { $file } não é texto UTF-8 de no máximo { $max } KB
extension-error-module = { $file } está em falta ou tem mais de { $max } MB
extension-error-wasm = { $file } não é um módulo WebAssembly
extension-error-api = package.toml pede uma “api” que esta versão do Text³ não tem
extension-error-commands = os comandos precisam de “api = 1”, das chaves “command.1” a “command.16”, cada uma com um nome de 1 a 40 caracteres e sem aspas, e do ficheiro { $file }
extension-error-clash = “{ $name }” já está em uso; este não foi carregado
extension-error-claimed = “{ $name }” usa tipos de ficheiro que uma linguagem integrada já trata; este não foi carregado
extension-error-more = e mais { $count } problemas
tools-run-extension-command = Executar comando de extensão…
extension-command-entry = Extensão “{ $package }”: { $command }
extension-command-hint = Escolha um comando de extensão
extension-command-none = Não há comandos de extensões. Instale uma extensão que os tenha.
extension-command-done = { $name } terminou.
extension-command-failed = { $name } não foi executado: { $reason }. O seu texto não foi alterado.
extension-command-message = { $name } não alterou nada. Mensagem da extensão: { $message }
extension-command-stale = O separador ou o texto mudou enquanto { $name } era executado. O seu texto não foi alterado.
extension-command-dialog = Estava aberta uma caixa de diálogo quando { $name } terminou. O seu texto não foi alterado.
extension-reason-limit = precisa de mais tempo ou memória do que uma extensão pode usar
extension-reason-input = o texto é maior do que { $max } MB
extension-reason-result = o resultado é demasiado grande
extension-reason-code = não foi possível executar o código
extension-reason-changed = os ficheiros mudaram; escolha novamente
extension-reason-encoding = este ficheiro não está em UTF-8
extension-reason-cancelled = foi cancelado
extension-reason-gone = a extensão foi desativada ou removida
extension-turned-off = A extensão “{ $name }” foi desativada depois de atingir um limite três vezes. Pode ativá-la em Definições › Extensões.
extension-install-code = Contém código: { $count ->
        [one] 1 comando de texto
       *[other] { $count } comandos de texto
    }. O código recebe apenas o texto em que o executa e algumas informações sobre ele (linguagem, fim de linha, largura da tabulação). Não tem acesso aos seus ficheiros nem à rede.
extension-what-recipe-mb = MB de ficheiros de receitas

settings-icons = Ícones
settings-icons-default = Text³ (predefinição)
icon-pack-error-size = O pacote de ícones “{ $name }” é maior que { $max } KB; são usados os ícones integrados
icon-pack-error-encoding = O pacote de ícones “{ $name }” não é texto UTF-8; são usados os ícones integrados
icon-pack-error-read = Não foi possível ler o pacote de ícones “{ $name }”: { $reason }
icon-pack-skipped = Pacote de ícones “{ $name }”: { $count } não utilizados, são desenhados os ícones integrados. Primeiro problema na linha { $line }: { $reason }
icon-pack-why-syntax = não compreendido
icon-pack-why-range = um número está fora de -2 a 18 (raio do círculo 0,1 a 10)
icon-pack-why-size = demasiados segmentos ou pontos
icon-pack-why-duplicate = o ícone está definido duas vezes
icon-pack-why-many = só são lidos os primeiros 200 ícones

# Recipes (#956)
menu-recipes = Receitas
tools-run-recipe = Executar receita…
tools-open-recipes-folder = Abrir pasta de receitas
recipe-palette-entry = Receita: { $name }
recipe-pick-hint = Escolha uma receita para executar
recipe-pick-none = Ainda não há receitas. Coloque ficheiros .t3recipe.json na pasta de receitas (Ferramentas › Receitas › Abrir pasta de receitas).
recipe-error-step-failed = O passo { $n } ({ $action }) não pôde ser executado: { $reason }. O seu texto não foi alterado.
recipe-error-unknown-step = Esta receita usa uma ação que o Text³ não tem ({ $id }). Não foi executada.
recipe-error-invalid = Este ficheiro de receita não é válido. O seu texto não foi alterado.
recipe-cancelled = Receita cancelada. O seu texto não foi alterado.
recipe-done = Receita concluída. Passos: { $count }. Anular reverte-a.
recipe-stale = O texto mudou enquanto a receita era executada. O seu texto não foi alterado.
recipe-reason-too-large = o resultado é maior que 64 MB
recipe-running = A executar { $name }…
recipe-preview-title = Pré-visualização: { $name }
recipe-preview-confirm = Aplicar receita
recipe-folder-failed = Não foi possível abrir a pasta de receitas: { $reason }
recipe-loading = A procurar receitas…
recipe-error-crashed = A receita parou inesperadamente. O seu texto não foi alterado.
recipe-example-tidy-lines = Arrumar linhas
recipe-example-unique-sorted = Linhas únicas ordenadas
recipe-example-base64-json = Descodificar Base64 para JSON legível
recipe-example-json-url = Minificar JSON para um URL
recipe-example-spaces-lf = Espaços e LF
recipe-example-label = { $name } (exemplo)
tools-copy-example-recipe = Copiar receita de exemplo…
recipe-copy-hint = Escolha um exemplo para copiar
recipe-copied = Copiada para as suas receitas: { $name }
recipe-copy-failed = Não foi possível copiar o exemplo: { $reason }
tools-save-recipe = Guardar últimas ações como receita…
recipe-save-hint = Nome da receita
recipe-save-note = Passos: { $steps }. Uma receita sua com o mesmo nome é substituída.
recipe-save-empty = Nada para guardar. Use primeiro uma ação de Ferramentas, como Ordenar linhas.
recipe-save-too-long = É possível guardar no máximo { $max } ações. Nada foi guardado.
recipe-save-full = É possível guardar no máximo { $max } receitas. Elimine uma primeiro.
recipe-saved = Receita guardada: { $name }
recipe-save-failed = Não foi possível guardar a receita: { $reason }
tools-new-recipe = Nova receita…
tools-edit-recipe = Editar receita…
recipe-editor-title = Editor de receitas
recipe-edit-hint = Escolha uma receita para editar
recipe-steps = Passos
recipe-add-step = Adicionar passo…
recipe-no-steps = Ainda não há passos. Adicione um passo.
recipe-step-remove-empty = Remover linhas vazias
recipe-step-reverse = Inverter a ordem das linhas
recipe-name-taken = Já existe uma receita com este nome.
settings-editor-example-recipes = Mostrar receitas de exemplo
save-cut-title = A gravação de { $name } não foi concluída
save-cut-incomplete = O ficheiro pode estar incompleto.
save-cut-missing = O ficheiro já não está no disco.
save-cut-unchecked = O Text³ não consegue ler o ficheiro agora, por isso pode estar incompleto.
save-cut-kept = O Text³ guardou uma cópia do texto que ele tinha antes dessa gravação, feita em { $date }.
save-cut-newer = O texto mais recente por guardar também foi restaurado, no separador deste ficheiro.
save-cut-stays = A cópia permanece até a eliminar.
save-cut-bad-copy = O Text³ não consegue ler a cópia do texto anterior.
save-cut-open = Abrir texto antigo
save-cut-later = Mais tarde
save-cut-delete = Eliminar texto antigo
save-cut-tab = { $name } (texto antigo)
save-cut-conflict-body = A última gravação deste ficheiro não foi concluída. Substituir elimina o que está nele agora.
save-cut-delete-failed = Não foi possível eliminar o texto antigo: { $reason }
error-file-dialog-unavailable = Não foi encontrada uma caixa de diálogo de ficheiros. Instale xdg-desktop-portal-gtk ou zenity; as suas alterações continuam abertas.
