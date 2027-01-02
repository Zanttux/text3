# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = Arquivo
file-open = Abrir…
file-save = Salvar
status-tabs = { $count ->
    [one] Uma aba
    [many] { $count } abas
   *[other] { $count } abas
    }
error-open = Não foi possível abrir { $name }.
menu-edit = Editar
file-new = Nova aba
file-save-as = Salvar como…
edit-undo = Desfazer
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
status-saved = { $name } salvo
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 com BOM
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Quebras de linha mistas
editor-accessible-name = Editor de texto
button-save = Salvar
button-dont-save = Não salvar
button-cancel = Cancelar
button-apply = Aplicar
button-ok = OK
button-overwrite = Substituir
button-save-as = Salvar como…
dialog-unsaved-title = Salvar as alterações em { $name }?
dialog-unsaved-body = Suas alterações serão perdidas se você não salvá-las.
dialog-conflict-title = { $name } foi alterado no disco
dialog-conflict-body = Outro programa modificou este arquivo depois que você o abriu. Substituir descartará essas alterações.
dialog-readonly-title = { $name } é somente leitura
dialog-readonly-body = Em vez disso, salve uma cópia com outro nome.
error-open-encoding = { $name } não é um texto UTF-8 ou UTF-16. Ele não foi aberto, então seu conteúdo não foi alterado. Use Arquivo > Reabrir com codificação para escolher a codificação.
error-save = Não foi possível salvar { $name }: { $reason }
menu-window = Janela
edit-cut = Recortar
edit-copy = Copiar
edit-paste = Colar
app-quit = Encerrar Text³
app-hide = Ocultar Text³
app-hide-others = Ocultar outros
app-show-all = Mostrar tudo
window-minimize = Minimizar
window-zoom = Zoom
status-recovered = As alterações não salvas da última sessão foram restauradas
status-recovery-failed = Não foi possível salvar uma cópia de recuperação: { $reason }
status-hot-exit-failed = Não foi possível manter as alterações não salvas para a próxima inicialização ({ $reason }); em vez disso, será perguntado.
status-hot-exit-too-large = { $name } é grande demais para ser mantido até a próxima inicialização; em vez disso, será perguntado.
end-session-saving = Guardando alterações não salvas para a próxima inicialização
quit-waiting-unsaved = O Text³ será encerrado quando suas alterações não salvas forem guardadas para a próxima inicialização.
quit-waiting-history = O Text³ será encerrado quando { $name } estiver no histórico local. Saia novamente para encerrar agora.
quit-waiting-history-clear = O Text³ será encerrado quando o histórico local for limpo. Saia novamente para encerrar agora.
status-restored-changed = { $name } mudou no disco depois que suas alterações não salvas foram mantidas. Seu texto está na aba; o arquivo não foi alterado.
status-restored-missing = { $name } não está mais no disco. O texto não salvo continua na aba; salvar cria o arquivo novamente.
edit-duplicate-line = Duplicar linha
edit-delete-line = Excluir linha
edit-join-lines = Unir linhas
edit-move-line-up = Mover linha para cima
edit-move-line-down = Mover linha para baixo
file-close-tab = Fechar aba
file-reopen-tab = Reabrir aba fechada
window-next-tab = Próxima aba
window-prev-tab = Aba anterior
tab-close = Fechar aba
tab-missing-on-disk = Não encontrado no disco
tab-read-only = Somente leitura
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Rolar abas para a esquerda
tabs-scroll-right = Rolar abas para a direita
edit-find = Localizar…
edit-find-next = Localizar próxima
edit-find-prev = Localizar anterior
edit-replace = Substituir…
find-placeholder = Localizar
replace-placeholder = Substituir por
find-match-case = Diferenciar maiúsculas e minúsculas
find-whole-word = Palavra inteira
find-regex = Expressão regular
find-no-results = Nenhum resultado
find-count = { $total ->
    [one] 1 ocorrência
    [many] { $total } ocorrências
   *[other] { $total } ocorrências
    }
find-count-current = { $current } de { $total }
find-prev = Ocorrência anterior
find-next = Próxima ocorrência
find-close = Fechar busca
folder-close = Fechar busca na pasta
replace-one = Substituir
replace-all = Substituir tudo
status-replaced = { $count ->
    [one] 1 ocorrência substituída
    [many] { $count } ocorrências substituídas
   *[other] { $count } ocorrências substituídas
    }
language-plain = Texto simples
menu-view = Exibir
app-settings = Configurações…
menu-zoom = Zoom
view-zoom-in = Ampliar
view-zoom-out = Reduzir
view-zoom-reset = Tamanho real
settings-title = Configurações
settings-font-size = Tamanho da fonte
settings-font-size-value = { $size } pt
settings-tab-width = Largura da tabulação
settings-insert-spaces = Inserir espaços ao pressionar Tab
settings-theme = Tema
settings-theme-system = Seguir o sistema
settings-theme-system-detail = Segue as configurações claro, escuro e alto contraste do sistema.
settings-theme-open-folder = Abrir pasta de temas
settings-theme-import = Importar tema…
settings-theme-import-hint = Escolha um .tmTheme do TextMate ou um tema de cores do VS Code (.json). Ele é convertido uma vez em um arquivo .theme na pasta de temas.
settings-theme-import-done = Importado como { $file }. Cores: { $colours }. Configurações não usadas: { $dropped }.
settings-theme-import-failed = Não foi possível importar { $name }: { $reason }
settings-theme-import-too-large = O arquivo é maior que 1 MiB.
settings-theme-import-invalid = O arquivo não é um .tmTheme do TextMate nem um tema de cores do VS Code.
settings-theme-import-no-colours = O tema não tem cores que o Text³ possa usar.
settings-theme-import-no-folder = Não há pasta de configurações.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Mostrar setas para rolar as abas
settings-tab-scroll-arrows-detail = As setas aparecem à esquerda das abas quando nem todas as abas cabem.
settings-theme-folder-failed = Não foi possível abrir a pasta de temas: { $reason }
settings-theme-light = Claro
settings-theme-dark = Escuro
settings-restore-session = Reabrir arquivos da última sessão
settings-hot-exit = Lembrar alterações não salvas ao sair
settings-hot-exit-detail = Sair sem perguntar sobre cada aba não salva. Abas não salvas e sem título voltam com o texto na próxima inicialização, mesmo com a reabertura dos arquivos da última sessão desativada. Fechar uma única aba continua perguntando.
settings-auto-save = Salvar arquivos automaticamente
settings-auto-save-detail = Salva um arquivo que já tem nome quando você sai da aba dele ou da janela e após uma breve pausa na digitação. Um arquivo alterado no disco nunca é substituído.
settings-language = Idioma
settings-language-system = Seguir o sistema
settings-language-note = As alterações de idioma serão aplicadas após reiniciar o Text³.
settings-save-failed = Não foi possível salvar as configurações: { $reason }
tools-export-settings = Exportar configurações…
tools-import-settings = Importar configurações…
settings-file-filter = Configurações do Text³
settings-exported = Configurações exportadas.
settings-exported-macros = Configurações exportadas. As macros incluem o texto digitado durante a gravação.
settings-export-failed = Configurações não exportadas: { $reason }
settings-import-failed = Configurações não importadas: { $reason }
settings-import-other = o arquivo está danificado ou não é um arquivo de configurações exportado
settings-import-newer = o arquivo foi exportado por uma versão mais recente do Text³
settings-import-macros-full = haveria macros demais
settings-import-same = Estas configurações já estão em uso.
settings-import-title = Importar configurações?
settings-import-button = Importar
settings-import-changes = Configurações que mudam: { $count }
settings-import-change = { $name }: { $old } → { $new }
settings-import-more = e mais { $count }
settings-import-shortcuts = Atalhos que mudam: { $count }
settings-import-themes = Temas: { $added } a adicionar, { $replaced } a substituir
settings-import-languages = Linguagens: { $added } a adicionar, { $replaced } a substituir
settings-import-recipes = Receitas: { $added } a adicionar, { $replaced } a substituir
settings-import-macros = Macros: { $added } a adicionar, { $replaced } a substituir
settings-import-note = Nada é excluído. Contém apenas dados. Nenhum código é executado.
settings-import-backup = As configurações atuais são salvas primeiro como { $file }. Para voltar, importe esse arquivo. Os itens adicionados permanecem.
settings-import-no-backup = não foi possível salvar primeiro as configurações atuais: { $reason }
settings-import-left = { $reason }. Já alterado: { $items }
settings-imported = Configurações importadas.
settings-value-on = Sim
settings-value-off = Não
view-command-palette = Paleta de comandos…
palette-placeholder = Digite um comando
view-markdown-source = Código-fonte Markdown
view-markdown-split = Código-fonte e visualização Markdown
view-markdown-preview = Visualização Markdown
preview-too-large = Este documento é grande demais para ser visualizado.
preview-mermaid-unsupported-type = Tipo de diagrama não suportado; exibindo o código-fonte.
preview-mermaid-unsupported-syntax = O diagrama usa uma sintaxe que não pode ser desenhada; exibindo o código-fonte.
preview-mermaid-too-large = O diagrama é grande demais para ser desenhado; exibindo o código-fonte.
menu-tools = Ferramentas
menu-encoding = Codificação
menu-format = Formatar e validar
menu-clean-lines = Ordenar e limpar linhas
menu-case = Alterar maiúsculas/minúsculas
menu-convert = Converter
menu-line-endings = Finais de linha
menu-indentation = Recuo
menu-compare = Comparar
menu-macros = Macros
menu-folding = Dobramento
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
tools-sort-lines-desc = Ordenar linhas em ordem decrescente
tools-sort-lines-natural = Ordenar linhas em ordem natural
tools-sort-lines-ignoring-case = Ordenar linhas sem diferenciar maiúsculas de minúsculas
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
tools-base64-decode = Decodificar Base64
tools-url-encode = Codificar URL
tools-url-decode = Decodificar URL
tools-timestamp-utc = Converter carimbo de data/hora (UTC)
tools-timestamp-local = Converter carimbo de data/hora (local)
tools-uuid-insert = Inserir UUID
tools-base64-error = Base64 inválido: caractere inesperado na posição { $position }
tools-base64-not-text = O Base64 decodificado não é um texto UTF-8 válido
tools-url-error = Codificação percentual inválida na posição { $position }
tools-timestamp-error = Não é um carimbo de data/hora Unix nem uma data ISO 8601
tools-convert-partial = { $count ->
    [one] Não foi possível converter 1 seleção; nada foi alterado
   *[other] Não foi possível converter { $count } seleções; nada foi alterado
}
tools-too-large = A seleção é grande demais para converter (limite de 10 MB)
tools-timestamp-done = Convertido usando { $zone }
tools-zone-local = horário local (UTC{ $offset })
tools-to-lf = Converter quebras de linha para LF
tools-to-crlf = Converter quebras de linha para CRLF
tools-indent-default = Usar o recuo padrão
tools-indent-spaces = Recuar com espaços
tools-indent-tabs = Recuar com tabulações
tools-indent-width-2 = Largura da tabulação: 2
tools-indent-width-4 = Largura da tabulação: 4
tools-indent-width-8 = Largura da tabulação: 8
tools-indent-to-spaces = Converter o recuo em espaços
tools-indent-to-tabs = Converter o recuo em tabulações
tools-indent-settings = Configurações de recuo…
tools-choose-language = Escolher linguagem de sintaxe…
tools-open-link = Abrir link…
tools-json-valid = O JSON é válido
tools-done = Concluído. Desfazer reverte a alteração.
tools-no-change = Nada a alterar
tools-json-error = JSON inválido na linha { $line }, coluna { $column }: { $reason }
json-reason-unterminated-string = string não terminada
json-reason-invalid-u-escape = escape \u inválido
json-reason-invalid-escape = escape inválido
json-reason-control-character-in-string = caractere de controle na string
json-reason-invalid-number = número inválido
json-reason-unexpected-character = caractere inesperado
json-reason-unexpected-content-after-the-value = conteúdo inesperado após o valor
json-reason-unexpected-comma = vírgula inesperada
json-reason-expected-a-string-key = esperava-se uma chave do tipo string
json-reason-expected = esperava-se ':'
json-reason-expected-or-a-closing-bracket = esperava-se ',' ou um colchete de fechamento
json-reason-expected-a-value = esperava-se um valor
json-reason-empty-document = documento vazio
json-reason-unexpected-end-of-input = fim inesperado da entrada
json-reason-too-deeply-nested-to-format = aninhamento profundo demais para formatar
tools-compare = Comparar com…
compare-need-two = Abra outra aba para comparar.
compare-pick-placeholder = Comparar { $name } com
compare-count = { $count ->
    [0] Nenhuma diferença
    [one] 1 alteração
    [many] { $count } alterações
   *[other] { $count } alterações
    }
compare-to-left = Copiar esta alteração para a esquerda
compare-to-right = Copiar esta alteração para a direita
compare-stale = Um documento foi alterado durante a comparação. A comparação foi atualizada; tente novamente.
view-structured = Visualização estruturada (CSV, JSON, XML, YAML)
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
csv-truncated = Exibindo as primeiras 200.000 linhas
csv-edit-cell = Editar célula
csv-insert-row-below = Inserir linha abaixo
csv-delete-row = Excluir linha
csv-read-only = Arquivo somente leitura: a grade não pode ser editada
json-more = … mais { $count }
json-edit-value = Editar valor
json-rename-key = Renomear chave
json-add-after = Adicionar depois
json-add-inside = Adicionar dentro
json-delete-node = Excluir
json-read-only = Arquivo somente leitura: a árvore não pode ser editada
json-invalid-value = Não é um valor JSON válido
json-duplicate-key = O objeto já tem uma chave com este nome
xml-edit-value = Editar valor
xml-edit-text = Editar texto
xml-rename = Renomear
xml-add-attribute = Adicionar atributo
xml-add-child = Adicionar elemento filho
xml-add-after = Adicionar depois
xml-delete = Excluir
xml-invalid-name = Não é um nome XML válido
xml-duplicate-attribute = O elemento já tem um atributo com este nome
xml-not-well-formed = Esta alteração tornaria o XML inválido
yaml-not-preserved = Esta alteração mudaria outras partes do YAML
yaml-key-too-long = Uma chave pode ter no máximo 1024 caracteres
yaml-read-only-flow = O estilo de fluxo (escrito entre colchetes) ainda não pode ser editado na árvore
yaml-read-only-anchor = Valores com âncora (&) não podem ser editados na árvore
yaml-read-only-tag = Valores com tag (!) não podem ser editados na árvore
yaml-read-only-alias = Aliases (*) não podem ser editados na árvore
yaml-read-only-block-scalar = Blocos de texto (| ou >) ainda não podem ser editados na árvore
yaml-read-only-complex-key = Chaves complexas não podem ser editadas na árvore
yaml-read-only-document = Somente o primeiro documento pode ser editado na árvore
yaml-read-only-layout = Esta entrada compartilha suas linhas com outro conteúdo e não pode ser alterada aqui
yaml-read-only-only-child = A única entrada não pode ser removida
dialog-open-link-title = Abrir este link no navegador?
dialog-open-mail-title = Abrir este endereço no seu programa de e-mail?
dialog-open-link-host = Leva para: { $host }
button-open = Abrir
link-blocked = Por segurança, este tipo de link não é aberto.
open-link-none = Não há endereço da web nem de e-mail no cursor.
link-not-found = Arquivo vinculado não encontrado: { $target }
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
file-save-encoding = Salvar com codificação…
encoding-reopen-title = Reabrir com codificação
encoding-save-title = Salvar com codificação
encoding-not-exact = Esta codificação não consegue abrir o arquivo sem alterá-lo: { $reason }
encoding-unencodable = “{ $character }” não pode ser salvo como { $encoding }. Escolha outra codificação ou altere o texto; nada foi gravado.
encoding-save-first = Salve ou desfaça suas alterações antes de reabrir com outra codificação.
image-remote = Imagens remotas não são carregadas.
image-blocked = Somente imagens da pasta deste documento são exibidas.
image-unsupported = Formato de imagem não suportado.
image-too-large = A imagem é grande demais para ser exibida.
image-unreadable = Não foi possível ler a imagem.
settings-theme-high-contrast = Alto contraste escuro
settings-theme-high-contrast-light = Alto contraste claro
view-fold = Recolher
view-unfold = Expandir
view-unfold-all = Expandir tudo
settings-shortcuts = Atalhos de teclado
settings-keymap-preset = Predefinição
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Alterar
settings-shortcut-reset = Redefinir
settings-shortcut-press = Pressione um atalho… (Esc cancela)
settings-shortcut-moved = Atalho movido de:
edit-find-in-folder = Localizar na pasta…
folder-search-placeholder = Localizar na pasta
folder-search-ignored = Buscar em arquivos ignorados
folder-search-ignored-detail = Também busca no que o .gitignore indica e em pastas de compilação como target. Arquivos ocultos continuam de fora.
folder-search-ignored-count = Itens ignorados não pesquisados: { $count }
folder-search-run = Pesquisar
folder-search-stop = Parar
folder-search-no-folder = Escolher pasta
folder-search-summary = { $count ->
    [one] 1 ocorrência
    [many] { $count } ocorrências
   *[other] { $count } ocorrências
    } em { $files ->
    [one] 1 arquivo
    [many] { $files } arquivos
   *[other] { $files } arquivos
    }
app-check-updates = Verificar Atualizações…
update-checking = Verificando atualizações…
update-up-to-date = Text³ { $version } é a versão mais recente.
update-no-releases = Nenhuma versão do Text³ foi publicada ainda.
update-failed = Não foi possível verificar atualizações: { $reason }
update-invalid = resposta inesperada
update-available-title = Text³ { $version } está disponível
update-available-body = Abra a página de download para obtê-lo. O Text³ não baixa nem instala nada por conta própria.
update-open-page = Abrir Página de Download
update-later = Mais tarde
settings-check-updates = Verificar atualizações
settings-check-updates-detail = Consulta o github.com uma vez por dia sobre a build mais recente deste canal. Nada mais é enviado.
first-run-check-updates = Verificar atualizações uma vez por dia
first-run-check-updates-detail = Consulta o github.com sobre a versão mais recente. Nada mais é enviado. Você pode mudar isso depois em Ajustes › Geral.
first-run-check-updates-nightly-detail = Procura builds noturnas, que são geradas a cada alteração e não são testadas como as versões. Consulta o github.com uma vez por dia. Nada mais é enviado. Você pode mudar isso depois em Ajustes › Geral.
settings-updates-off = Desativado
settings-updates-stable = Versões estáveis
settings-updates-nightly = Builds noturnas
settings-updates-nightly-detail = As builds noturnas são geradas a cada alteração e não são testadas como as versões. Consulta o github.com uma vez por dia. Nada mais é enviado.
update-status-available = Text³ { $version } está disponível
update-status-nightly = Há uma build noturna mais recente ({ $date })
update-nightly-title = Há uma build noturna mais recente
update-nightly-body = Gerada em { $date }. Abra a página de download para obtê-lo. O Text³ não baixa nem instala nada por conta própria.
file-local-history = Histórico local…
menu-local-history = Histórico local
file-clear-history = Limpar histórico local…
history-title = Histórico local de { $name }
history-open = Abrir
history-restore = Restaurar
history-empty = Ainda não há versões salvas. Uma cópia é mantida sempre que você salva.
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
history-purge-title = Excluir todo o histórico local?
history-purge-body = As cópias salvas de todos os arquivos são removidas deste computador. Os seus arquivos não são alterados.
history-purge-confirm = Excluir histórico
history-purged = Histórico local excluído.
settings-local-history = Manter histórico local dos arquivos salvos
settings-local-history-detail = Mantém até 50 versões por arquivo durante 30 dias, somente neste computador.
file-open-log = Abrir no visualizador de logs…
log-lines = { $count ->
    [one] { $count } linha
    [many] { $count } linhas
   *[other] { $count } linhas
    }
log-indexing = Lendo… { $percent }%
log-matches = { $count ->
    [one] { $count } linha correspondente
    [many] { $count } linhas correspondentes
   *[other] { $count } linhas correspondentes
    }
log-filter-hint = Filtrar linhas
log-bad-pattern = Padrão inválido
log-follow = Acompanhar
log-opened-large = { $name } é grande, então foi aberto como somente leitura no visualizador de logs.
tab-pin = Fixar aba
tab-unpin = Desafixar aba
edit-add-cursor-above = Adicionar cursor acima
edit-add-cursor-below = Adicionar cursor abaixo
edit-add-cursors-to-line-ends = Adicionar cursores no fim das linhas
view-word-wrap = Quebra automática de linha
view-check-spelling = Verificar ortografia
menu-go-to = Ir para
edit-next-spelling-error = Próximo erro de ortografia
edit-prev-spelling-error = Erro de ortografia anterior
spell-no-suggestions = Nenhuma sugestão
spell-add = Adicionar ao dicionário
spell-ignore = Ignorar neste documento
spell-no-errors = Nenhum erro de ortografia.
spell-dictionary-add-failed = Não foi possível adicionar a palavra: { $error }. As palavras salvas não foram alteradas. Verifique o arquivo do dicionário pessoal e tente novamente.
spell-search-paused = Ainda procurando erros de ortografia. Pressione { $shortcut } de novo para continuar.
spell-search-paused-no-shortcut = Ainda procurando erros de ortografia. Escolha { $command } de novo para continuar.
spell-misspelled = Erro de ortografia: { $word }. Sugestões: { $suggestions }.
spell-misspelled-no-suggestions = Erro de ortografia: { $word }. Nenhuma sugestão.
spell-needs-dictionary = A verificação ortográfica precisa de um dicionário Hunspell. Instale um para o seu idioma (por exemplo hunspell-pt-br).
spell-needs-windows-language = A verificação ortográfica precisa de um idioma do Windows com ortografia. Adicione um em Configurações › Hora e idioma › Idioma e região.
spell-unavailable = A verificação ortográfica ainda não está disponível neste sistema.
settings-spelling-language = Idioma da ortografia
settings-spelling-match = Automático (seus idiomas)
view-minimap = Minimapa
view-invisible-characters = Caracteres invisíveis
status-invisibles-on = Caracteres invisíveis exibidos.
status-invisibles-off = Caracteres invisíveis ocultos.
view-indent-guides = Guias de recuo
status-indent-guides-on = Guias de recuo exibidas.
status-indent-guides-off = Guias de recuo ocultas.
view-column-guide = Guia de coluna
status-wrap-on = As linhas longas agora são quebradas na largura da janela.
status-wrap-off = As linhas longas não são mais quebradas.
settings-word-wrap = Quebrar linhas longas
settings-minimap = Mostrar minimapa
settings-invisibles = Mostrar caracteres invisíveis
settings-indent-guides = Mostrar guias de recuo
settings-indent-guides-detail = Em arquivos de código, configuração e dados.
settings-color-swatches = Mostrar amostras de cor
settings-column-guide = Mostrar uma guia de coluna
settings-guide-column = Coluna da guia
settings-suggest-words = Sugerir palavras ao digitar código
settings-suggest-words-detail = Mostra, após três letras, palavras correspondentes das suas abas abertas e as palavras-chave da linguagem. Em Markdown e texto simples, use Completar palavra no menu Editar.
settings-close-pairs = Fechar parênteses e aspas automaticamente
settings-close-pairs-detail = Em arquivos de código, configuração e dados. Também fecha tags HTML e XML. Com texto selecionado, o parêntese ou as aspas digitadas ficam ao redor dele.
settings-mark-word = Marcar outras ocorrências da palavra selecionada
edit-go-to-line = Ir para a linha…
edit-go-to-heading = Ir para o título…
edit-go-to-matching-bracket = Ir para o parêntese correspondente
edit-select-inside-brackets = Selecionar conteúdo entre parênteses
bracket-no-match = Nenhum parêntese correspondente encontrado.
goto-line-hint = Linha ou linha:coluna
goto-line-note = { $count ->
    [one] O documento tem 1 linha.
    [many] O documento tem { $count } de linhas.
   *[other] O documento tem { $count } linhas.
    }
goto-line-invalid = Digite um número de linha, opcionalmente seguido de :coluna.
goto-heading-hint = Digite para filtrar os títulos
goto-heading-none = Este documento não tem títulos.
edit-goto-anything = Ir para qualquer coisa…
goto-anything-hint = Nome do arquivo, ou :linha, @símbolo, #texto
goto-anything-line = Ir para a linha { $line }
goto-anything-open = aberto
goto-anything-scanning = Listando arquivos em { $folder }…
goto-anything-scanned = Arquivos em { $folder }: { $count }
goto-anything-ignored = Itens ignorados não listados: { $count }
goto-anything-limit = Somente os primeiros { $max } arquivos em { $folder } são listados.
folder-search-no-access = Sem acesso a { $folder }. Escolha a pasta para poder pesquisar nela.
folder-access-message = Escolha { $folder } para dar ao Text³ acesso aos arquivos dela.
goto-anything-no-access = Sem acesso a { $folder }. Escolha a pasta para listar os arquivos dela.
folder-choose = Escolher pasta…
goto-anything-symbols-none = Nenhum símbolo neste documento.
goto-anything-matches-none = Nenhuma ocorrência neste documento.
format-xml = XML
format-yaml = YAML
tools-tree-error = { $format } inválido na linha { $line }, coluna { $column }: { $reason }
edit-select-next-occurrence = Selecionar próxima ocorrência
tools-record-macro = Iniciar ou parar gravação de macro
tools-play-macro = Reproduzir macro
macro-recording = Gravando macro
macro-recorded = { $count ->
    [one] Macro gravada: 1 etapa.
    [many] Macro gravada: { $count } de etapas.
   *[other] Macro gravada: { $count } etapas.
    }
tools-compare-saved = Comparar com a versão salva
tools-compare-clipboard = Comparar com a área de transferência
compare-saved-label = { $name } (no disco)
compare-clipboard-label = Área de transferência
compare-saved-failed = Não foi possível ler o arquivo salvo: { $reason }
compare-clipboard-empty = A área de transferência não contém texto para comparar.
error-save-disk-full = { $name } não foi salvo: o disco está cheio. O arquivo no disco não foi alterado e seu texto continua aqui. Libere espaço ou use Salvar como para salvá-lo em outro local.
error-save-permission = { $name } não foi salvo: você não tem permissão para gravar nesse local. O arquivo no disco não foi alterado. Use Salvar como para salvá-lo em outro local.
error-save-read-only-volume = { $name } não foi salvo: o disco é somente leitura. O arquivo no disco não foi alterado. Use Salvar como para salvá-lo em outro local.
auto-save-refused = Não salvo automaticamente: { $reason }
auto-save-changed = alterado no disco
auto-save-read-only = somente leitura
auto-save-disk-full = disco cheio
auto-save-permission = sem permissão de gravação
auto-save-missing = não está mais no disco
auto-save-encoding = um caractere não existe em { $encoding }
disk-reloaded = { $name } foi alterado no disco e recarregado. Desfazer reverte a alteração.
disk-changed = Alterado no disco
disk-unreadable = Não foi possível ler do disco
disk-gone = Não está mais no disco
disk-keep = Manter minha versão
replace-preview-title = { $count ->
    [one] Substituir { $count } ocorrência?
    [many] Substituir { $count } ocorrências?
   *[other] Substituir { $count } ocorrências?
    }
replace-preview-confirm = { $count ->
    [one] Substituir { $count }
    [many] Substituir { $count }
   *[other] Substituir { $count }
    }
replace-preview-more = Apenas as primeiras 200 linhas alteradas são exibidas.
replace-preview-stale = O documento foi alterado; nada foi substituído. Execute Substituir tudo novamente.
encoding-detected = Aberto como { $encoding } (detectado a partir do conteúdo do arquivo).
encoding-suggested = Sugerida com base no conteúdo do arquivo: { $encoding }. Verifique a pré-visualização antes de abrir.
app-about = Sobre o Text³
menu-help = Ajuda
app-help = Ajuda do Text³
app-keyboard-shortcuts = Atalhos de teclado
app-report-problem = Relatar um problema
about-version = Versão { $version }
about-license = Livre e de código aberto sob a Mozilla Public License 2.0.
about-ai = Desenvolvido com ajuda de IA (Claude, da Anthropic) sob a direção do mantenedor.
about-notices = Os componentes de terceiros e suas licenças estão listados em THIRD_PARTY_NOTICES, incluído em cada versão.
about-source = Código-fonte e issues no GitHub
about-privacy = Política de privacidade
about-sponsor = Patrocinar o Text³ no GitHub
about-support = O Text³ é gratuito, funciona offline e não tem anúncios nem rastreamento. O desenvolvimento é financiado por patrocínios.
about-support-store = O Text³ é gratuito e funciona offline, sem anúncios nem rastreamento.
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
support-loading = Obtendo os preços da loja.
support-unreachable = Não foi possível acessar a loja.
support-retry = Tentar novamente
support-disabled = As compras estão desativadas neste dispositivo.
support-working = Aguardando a loja.
support-pending = Aguardando aprovação.
support-failed = A compra não foi concluída.
support-bought = Obrigado pelo seu apoio.
tools-xml-validate = Validar XML
tools-yaml-validate = Validar YAML
tools-markup-valid = O { $format } é válido
file-open-recent = Abrir recente…
file-save-all = Salvar tudo
file-revert = Reverter para a versão salva
recent-hint = Digite para filtrar os arquivos recentes
recent-none = Ainda não há arquivos recentes.
revert-title = Descartar as alterações em { $name }?
revert-body = O arquivo é recarregado do disco. Desfazer traz suas alterações de volta.
revert-confirm = Descartar e recarregar
revert-done = { $name } foi recarregado do disco.
status-saved-all = { $count ->
    [0] Nada para salvar.
    [one] { $count } arquivo salvo.
    [many] { $count } de arquivos salvos.
   *[other] { $count } arquivos salvos.
    }
edit-toggle-comment = Alternar comentário de linha
edit-complete-word = Completar palavra
menu-bookmarks = Marcadores
edit-toggle-bookmark = Alternar marcador
edit-next-bookmark = Próximo marcador
edit-prev-bookmark = Marcador anterior
edit-go-to-bookmark = Ir para marcador…
edit-clear-bookmarks = Limpar marcadores
bookmark-added = Marcador adicionado na linha { $line }.
bookmark-removed = Marcador removido da linha { $line }.
bookmark-wrapped-first = Voltou ao primeiro marcador.
bookmark-wrapped-last = Voltou ao último marcador.
bookmark-none = Este documento não tem marcadores.
bookmark-cleared = Marcadores limpos.
bookmark-hint = Digite para filtrar marcadores
bookmark-line = Linha { $line }
menu-markdown = Markdown
edit-md-bold = Negrito
edit-md-italic = Itálico
edit-md-code = Código em linha
edit-md-link = Link
edit-md-heading = Título
edit-md-bullet = Lista com marcadores
edit-md-numbered = Lista numerada
edit-md-task = Lista de tarefas
edit-md-quote = Citação
md-heading-level = Título de nível { $level }.
md-heading-removed = Título removido.
edit-indent = Recuar linhas
edit-outdent = Remover recuo das linhas
comment-unsupported = Este tipo de arquivo não tem comentários de linha.
completion-list = Sugestões
completion-count = { $count ->
    [one] Uma sugestão
    [many] { $count } sugestões
   *[other] { $count } sugestões
    }
completion-none = Nenhuma sugestão
tab-close-others = Fechar outras abas
tab-close-all = Fechar todas as abas
file-copy-path = Copiar caminho do arquivo
file-reveal-macos = Mostrar no Finder
file-reveal-windows = Mostrar no Explorador de Arquivos
file-reveal-other = Mostrar no gerenciador de arquivos
status-path-copied = Caminho do arquivo copiado.
tabs-kept-unsaved = { $count ->
    [one] 1 aba com alterações não salvas foi mantida aberta.
    [many] { $count } abas com alterações não salvas foram mantidas abertas.
   *[other] { $count } abas com alterações não salvas foram mantidas abertas.
    }
status-indent-tabs = Tabulações
status-indent-spaces = Espaços: { $count }
find-searching = Pesquisando…
compare-ignore-whitespace = Ignorar espaços em branco
tools-compare-file = Comparar com um arquivo…
compare-file-failed = Não foi possível comparar com { $name }: { $reason }
cli-help =
    Uso:
      text3 [ARQUIVO…]                  abrir arquivos
      text3 ARQUIVO:12:5                abrir um arquivo em uma linha e coluna
      text3 --wait ARQUIVO              esperar até que os arquivos sejam fechados
      text3 -                           abrir a saída de outro programa
      text3 --diff ESQUERDA DIREITA     comparar dois arquivos lado a lado
      text3 --version                   mostrar a versão
      text3 --help                      mostrar esta ajuda
    Use -- antes de nomes de arquivo que começam com hífen.
input-too-large = A entrada tem mais de { $size } MB e não foi aberta.
input-unreadable = Não foi possível ler a entrada como texto UTF-8 ou UTF-16.
cli-unknown-option = Opção desconhecida { $option }.
cli-diff-needs-two = --diff precisa de dois arquivos: text3 --diff ESQUERDA DIREITA
window-move-tab-left = Mover aba para a esquerda
window-move-tab-right = Mover aba para a direita
edit-skip-occurrence = Pular para a próxima ocorrência
edit-select-all-occurrences = Selecionar todas as ocorrências
too-many-cursors = Seriam necessários mais de 10.000 cursores. Nada foi selecionado.
no-word-at-cursor = Não há palavra no cursor.
edit-insert-at-cursors = Inserir texto ou números…
insert-at-cursors-hint = Texto, ou números como 1, 10+5, 001, 0x0A
insert-at-cursors-empty = Digite texto, ou um número inicial com um +passo ou -passo opcional. Comece com um apóstrofo para inserir um número como texto.
insert-at-cursors-numbers = Insere { $values } em { $count ->
        [one] 1 cursor
       *[other] { $count } cursores
    }
insert-at-cursors-text = Insere “{ $text }” em { $count ->
        [one] 1 cursor
       *[other] { $count } cursores
    }
insert-at-cursors-below-zero = A sequência fica abaixo de 0 no cursor { $n }. Use um passo menor.
insert-at-cursors-too-large = A sequência fica grande demais no cursor { $n }. Use um início ou passo menor.
insert-at-cursors-nothing = Nada foi inserido.
tools-play-macro-times = Reproduzir macro várias vezes…
macro-times-hint = Número de vezes
macro-times-note = De 1 a { $max }
macro-times-invalid = Digite um número de 1 a { $max }.
view-outline = Estrutura de tópicos
view-distraction-free = Modo sem distrações
focus-mode-on = Modo sem distrações. Pressione Esc para sair.
focus-mode-off = Modo sem distrações desativado
view-log-follow = Acompanhar log
view-compare-ignore-whitespace = Ignorar espaços na comparação
outline-empty = Não há títulos neste documento.
outline-close = Fechar estrutura
folder-replace-placeholder = Substituir por
folder-replace-name = Substituir na pasta por
folder-replace-run = Substituir nos arquivos…
replace-files-title = Substituir { $count ->
    [one] { $count } ocorrência
    [many] { $count } ocorrências
   *[other] { $count } ocorrências
    } em { $files ->
    [one] { $files } arquivo
    [many] { $files } arquivos
   *[other] { $files } arquivos
    }?
replace-files-body = Os arquivos abertos em uma aba são alterados nela e a alteração pode ser desfeita; salve-os você mesmo. Os outros arquivos são salvos agora, e o conteúdo anterior é mantido no histórico local quando ele está ativado. Um arquivo que foi alterado no disco nesse meio-tempo é ignorado.
replace-files-confirm = { $files ->
    [one] Substituir em { $files } arquivo
   *[other] Substituir em { $files } arquivos
}
replace-files-no-history = O histórico local está desativado, então os arquivos salvos agora não poderão ser restaurados.
replace-files-done = { $count ->
    [one] { $count } ocorrência substituída
    [many] { $count } ocorrências substituídas
   *[other] { $count } ocorrências substituídas
    } em { $files ->
    [one] { $files } arquivo
    [many] { $files } arquivos
   *[other] { $files } arquivos
    } (abertos em abas: { $open }, não salvos).
replace-files-failed = { $failed ->
    [one] { $failed } arquivo não foi alterado:
    [many] { $failed } arquivos não foram alterados; primeiro:
   *[other] { $failed } arquivos não foram alterados; primeiro:
    } { $first }
image-outside = Esta imagem está fora da pasta do documento.
image-allow = Exibir imagens desta pasta
cli-help-integration =
    Integração com o gerenciador de arquivos (somente o usuário atual):
      text3 --register            adiciona o Text³ a "Abrir com" (Linux, Windows)
      text3 --unregister          remove-o novamente
      text3 --default-apps[=plain,markdown,code,data,web]
                                  tornar o Text³ o app padrão para estes arquivos
cli-registered = O Text³ foi adicionado a "Abrir com". { $place }
cli-unregistered = O Text³ foi removido de "Abrir com".
cli-register-failed = Não foi possível alterar a integração com o gerenciador de arquivos: { $reason }
cli-register-macos = No macOS não é preciso registrar nada: quando o Text³.app estiver na pasta Aplicativos, o Finder o oferecerá em "Abrir com".
cli-register-store-windows = A versão da Microsoft Store não precisa de registro: o Windows oferece o Text³ em "Abrir com", e você escolhe os aplicativos padrão em Configurações › Aplicativos › Aplicativos padrão.
cli-default-apps-set = O Text³ agora abre estes tipos de arquivo: { $types }
cli-default-apps-unknown = Grupo de tipos de arquivo desconhecido: { $group }. Grupos conhecidos: plain, markdown, code, data, web.
setup-title = Configurar o Text³
default-apps-title = Abrir arquivos com o Text³
default-apps-body = O Text³ pode ser o app que abre estes arquivos quando você clica duas vezes neles. Você pode mudar isso depois em Ajustes › Geral.
default-apps-body-windows = No Windows, você mesmo escolhe os apps padrão: o Text³ abre Configurações › Aplicativos padrão, onde você escolhe o Text³ para cada tipo de arquivo.
default-apps-unavailable = Esta cópia do Text³ não pode alterar os apps padrão: é uma cópia portátil ou, no macOS, não foi iniciada pelo Text³.app.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = O Text³ não pode alterar os apps padrão: o programa xdg-mime não está instalado. Instale o pacote xdg-utils e abra esta janela novamente.
default-apps-stopped = A tarefa em segundo plano parou.
default-apps-plain = Texto e logs
default-apps-markdown = Markdown
default-apps-code = Código-fonte e scripts
default-apps-data = Dados e configuração
default-apps-web = Páginas web e estilos
default-apps-is-default = já é o Text³
default-apps-apply = Tornar o Text³ padrão
default-apps-open-settings = Abrir Configurações do Windows
default-apps-not-now = Agora não
default-apps-close = Fechar
window-close = Fechar
default-apps-done = O Text³ agora abre os tipos de arquivo escolhidos.
default-apps-settings-opened = As Configurações do Windows estão abertas: escolha o Text³ para os tipos de arquivo que ele deve abrir.
default-apps-failed = Não foi possível alterar os apps padrão: { $reason }
settings-default-apps = Apps padrão
settings-default-apps-button = Escolher tipos de arquivo…
settings-tab-general = Geral
settings-tab-editor = Editor
settings-tab-appearance = Aparência
settings-shortcut-search = Pesquisar comandos ou teclas
settings-font = Fonte
settings-font-default = Monoespaçada integrada
settings-font-filter = Filtrar fontes
settings-font-none = Nenhuma fonte correspondente
settings-font-count = { $count ->
    [one] 1 fonte
   *[other] { $count } fontes
    }
settings-font-loading = Procurando fontes instaladas…
settings-font-missing = A fonte { $font } não foi encontrada; usando a fonte integrada.
language-auto = Detectar automaticamente
language-choose = Escolher a linguagem de sintaxe desta aba
tools-xml-format = Formatar XML
tools-save-macro = Salvar macro…
tools-play-saved-macro = Reproduzir macro salva…
tools-delete-saved-macro = Excluir macro salva…
macro-save-hint = Nome da macro
macro-save-note = Uma macro salva com o mesmo nome será substituída.
macro-save-empty = Nada para salvar: grave uma macro primeiro.
macro-saved = Macro salva: { $name }
macro-deleted = Macro excluída: { $name }
macro-name-invalid = Digite um nome de 1 a { $max } caracteres em uma única linha.
macro-save-too-large = Esta macro é longa demais para ser salva.
macro-save-full = É possível salvar no máximo { $max } macros. Exclua uma primeiro.
macro-save-failed = Não foi possível salvar as macros: { $error }
macro-saved-hint = Digite para filtrar as macros salvas
macro-saved-none = Ainda não há macros salvas.
settings-shortcut-import-npp = Importar do Notepad++…
settings-shortcut-import-npp-hint = Escolha um shortcuts.xml do Notepad++. No Windows, ele fica em %AppData%\Notepad++\shortcuts.xml.
settings-shortcut-import-npp-done = Importados do Notepad++: { $imported }. Ignorados: { $skipped }. Conflitos restantes: { $conflicts }.
settings-shortcut-import-npp-failed = Não foi possível importar { $name }: { $reason }
settings-shortcut-import-npp-too-large = O arquivo é maior que 1 MiB.
settings-shortcut-import-npp-invalid = O arquivo não é um shortcuts.xml válido do Notepad++.
view-split-right = Dividir à direita
view-split-down = Dividir para baixo
view-close-pane = Fechar painel
view-focus-next-pane = Ir para o próximo painel
view-focus-prev-pane = Ir para o painel anterior
view-focus-next-region = Ir para a próxima região
view-focus-prev-region = Ir para a região anterior
status-pane-limit = Limite de painéis atingido (no máximo { $max }).
a11y-csv-grid = Tabela CSV
a11y-log-lines = Linhas do log
a11y-grid-cell = Linha { $row }, coluna { $column }: { $name }
a11y-grid-cell-plain = Linha { $row }, coluna { $column }
a11y-grid-column-header = Cabeçalho da coluna { $column }
a11y-grid-row-header = Linha { $row }
a11y-edit-field = Editando: { $item }
a11y-json-tree = Árvore JSON
a11y-xml-tree = Árvore XML
a11y-yaml-tree = Árvore YAML
a11y-tree-item = Nível { $level }
a11y-tree-item-expanded = Nível { $level }, expandido
a11y-tree-item-collapsed = Nível { $level }, recolhido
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
a11y-mermaid-er = Diagrama entidade-relacionamento. Entidades: { $entities }, relacionamentos: { $relations }.
a11y-mermaid-gantt = Gráfico de Gantt, { $title }. Seções: { $sections }, tarefas: { $tasks }, de { $start } a { $end }.
a11y-mermaid-gantt-untitled = Gráfico de Gantt. Seções: { $sections }, tarefas: { $tasks }, de { $start } a { $end }.
preview-mermaid-gantt-excludes = Os dias excluídos são ignorados; as durações contam dias corridos.
a11y-mermaid-pie = Gráfico de pizza, { $title }. { $list }.
a11y-mermaid-pie-untitled = Gráfico de pizza. { $list }.
a11y-mermaid-journey = Jornada do usuário, { $title }. Seções: { $sections }, tarefas: { $tasks }.
a11y-mermaid-journey-untitled = Jornada do usuário. Seções: { $sections }, tarefas: { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Linha do tempo, { $title }. Períodos: { $periods }, eventos: { $events }.
a11y-mermaid-timeline-untitled = Linha do tempo. Períodos: { $periods }, eventos: { $events }.
a11y-mermaid-mindmap = Mapa mental, { $root }. Ideias: { $ideas }.
a11y-mermaid-quadrant = Gráfico de quadrantes, { $title }. Pontos: { $list }.
a11y-mermaid-quadrant-untitled = Gráfico de quadrantes. Pontos: { $list }.
preview-mermaid-pie-ignored = Fatias com valor zero ou negativo não são mostradas.
a11y-task-empty = Tarefa vazia
a11y-shortcut-change = Alterar o atalho de { $command }
a11y-shortcut-change-current = Alterar o atalho de { $command }, atual: { $keys }
a11y-shortcut-reset = Redefinir o atalho de { $command }
status-line-ending-choose = Alterar as quebras de linha deste arquivo
status-encoding-choose = Reabrir ou salvar com outra codificação
status-indent-choose = Alterar o recuo deste arquivo
status-position-choose = Ir para a linha
a11y-settings-sections = Seções das configurações
a11y-tab-strip = Arquivos abertos
a11y-tab-unsaved = { $name }, alterações não salvas
a11y-tab-log = { $name }, visualizador de log, somente leitura
a11y-tab-compare = { $left } comparado com { $right }
migration-copied = As configurações e os dados de uma versão anterior foram copiados para o Text³. As pastas antigas não foram alteradas.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "." }000
count-status = Caracteres: { $chars } · Palavras: { $words }
count-status-selection = Caracteres: { $chars } de { $total-chars } · Palavras: { $words } de { $total-words }
count-choose = Contagem de caracteres, palavras, linhas e bytes
count-a11y-pending = Caracteres e palavras: ainda não contados. Abra para contar.
count-heading-selection = Seleção
count-heading-document = Documento
count-characters = Caracteres
count-characters-no-spaces = Caracteres (sem espaços)
count-words = Palavras
count-lines = Linhas
count-bytes = Bytes ({ $encoding })
count-unencodable = Alguns caracteres não podem ser salvos como { $encoding }.
count-counting = Contando…
settings-show-counts = Mostrar a contagem de caracteres e palavras na barra de status
view-folder-sidebar = Barra lateral de pasta
file-open-folder = Abrir pasta…
view-reveal-in-sidebar = Mostrar o arquivo ativo na barra lateral
sidebar-refresh = Atualizar
sidebar-close = Fechar a barra lateral de pasta
sidebar-name = Barra lateral de pasta: { $folder }
sidebar-name-empty = Barra lateral de pasta
sidebar-empty-title = Nenhuma pasta aberta
sidebar-empty-body = Abra uma pasta para ver os arquivos aqui.
sidebar-loading = Carregando…
sidebar-more = { $count ->
    [one] … e mais 1
   *[other] … e mais { $count }
    }
sidebar-failed = Não foi possível ler esta pasta: { $reason }
sidebar-open = Abrir
sidebar-open-other-pane = Abrir no outro painel
sidebar-new-file = Novo arquivo
sidebar-new-folder = Nova pasta
sidebar-rename = Renomear
sidebar-trash = Mover para a Lixeira
sidebar-name-field = Nome
sidebar-trashed = { $name } movido para a { $bin }
sidebar-bin-macos = Lixeira
sidebar-bin-windows = Lixeira
sidebar-bin-other = Lixeira
sidebar-trash-title = Mover { $name } para a { $bin }?
sidebar-trash-body = Itens dentro: { $count }. Você pode restaurá-la pela { $bin }.
sidebar-err-exists = { $name } já existe aqui.
sidebar-err-invalid = Um nome não pode ficar vazio nem conter \ : * ? { "\"" } < > |.
sidebar-err-outside = Isso está fora da pasta aberta.
sidebar-err-rename = Não foi possível renomear { $name }: { $reason }. Nada foi alterado.
sidebar-err-create = Não foi possível criar { $name }: { $reason }. Nada foi alterado.
sidebar-err-trash = Não foi possível mover { $name } para a { $bin }: { $reason }. Não foi excluído.
sidebar-renamed = Renomeado: { $name }
sidebar-created = Criado: { $name }
file-rename = Renomear arquivo
goto-anything-no-folder = Salve o arquivo ou abra uma pasta para listar os arquivos.

language-open-folder = Abrir pasta de definições de linguagem
language-folder-failed = Não foi possível abrir a pasta de definições de linguagem: { $reason }
language-loaded = Linguagem “{ $name }” carregada.
language-error-line = { $file }, linha { $line }: { $reason }
language-error-format = esperado chave = valor
language-error-key = chave desconhecida “{ $key }”
language-error-value = “{ $key }” tem um valor não permitido
language-error-limit = “{ $key }” tem mais de { $max } entradas
language-error-name = { $file }: o nome está faltando ou já é usado por outra linguagem
language-error-size = { $file } é maior que { $max } KB
language-error-read = Não foi possível ler { $file }: { $reason }
language-error-encoding = { $file } não é texto UTF-8
language-error-too-many = { $file } não foi lido: só os primeiros { $max } arquivos de linguagem são lidos
language-error-skipped = { $error }. Este arquivo não foi carregado; as outras linguagens continuam funcionando. Corrija-o e salve novamente.

language-pick-hint = Digite para filtrar as linguagens de sintaxe
theme-error-line = { $file }, linha { $line }: { $reason }
theme-error-format = esperado chave = valor
theme-error-key = chave desconhecida “{ $key }”
theme-error-color = “{ $key }” não é uma cor #RRGGBB
theme-error-style = “{ $key }” só aceita bold, italic ou underline depois da cor
theme-error-name = { $file }: o nome está faltando
theme-error-size = { $file } é maior que { $max } KB
theme-error-encoding = { $file } não é texto UTF-8
theme-error-read = Não foi possível ler { $file }: { $reason }
theme-error-too-many = { $file } não foi lido: só os primeiros { $max } arquivos de tema são lidos
theme-error-kept = { $error }. O tema mantém a aparência atual; corrija o arquivo e salve novamente.
theme-file-missing = O arquivo do tema está ausente ou vazio. O tema mantém a aparência atual; restaure o arquivo e salve-o.
theme-contrast-low = Contraste baixo: “{ $key }” sobre “{ $background }” é de { $ratio }:1. Recomenda-se pelo menos { $needed }:1.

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
print-markdown-preview = Visualização
print-page-of = Página { $page } de { $pages }
print-preparing = Preparando { $name } para impressão
print-failed = { $name } não foi impresso. Seu texto não foi alterado.
print-quit-waiting = O Text³ será encerrado quando { $name } for enviado à impressora. Saia novamente para encerrar agora.
print-quit-waiting-export = O Text³ será encerrado quando { $pdf } for salvo. Saia novamente para encerrar agora sem ele.
pdf-export-title = Exportar como PDF
pdf-export-button = Exportar
pdf-export-selection = Somente a seleção
pdf-exporting = Exportando { $pdf }. Pressione Esc para parar.
pdf-exported = { $pdf } exportado
pdf-export-failed = { $pdf } não foi salvo: { $reason }. Seu texto não foi alterado. Escolha outro local e tente novamente.
pdf-export-tab-closed = { $pdf } não foi exportado: a aba foi fechada.
pdf-reason-denied = você não pode salvar nessa pasta
pdf-reason-full = o disco está cheio
pdf-reason-no-printer = a impressora “Microsoft Print to PDF” está desativada nos Recursos do Windows ou não está instalada
pdf-reason-printer = a impressora “Microsoft Print to PDF” relatou um problema com o trabalho
pdf-reason-other = o sistema não conseguiu gravar o PDF
pdf-reason-open = esse arquivo está aberto no Text³
pdf-export-in-use = { $pdf } está em uso por outro app, por isso não foi substituído. O novo PDF é { $kept }.
pdf-export-appeared = Um arquivo chamado { $pdf } apareceu durante a exportação, por isso não foi substituído. O novo PDF é { $kept }.
goto-anything-moved = Este atalho agora imprime. Ir para qualquer coisa é { $shortcut }.
macos-local-network-usage = Permite que a janela de impressão encontre impressoras na sua rede local. O Text³ não usa isso para mais nada.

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
settings-toolbar-reset = Restaurar padrão
settings-toolbar-hint = Os comandos são adicionados após o item selecionado. Arraste os itens para reordená-los.
settings-toolbar-separator = Separador
settings-toolbar-empty = A barra de ferramentas não tem itens. Adicione um comando ou restaure o padrão.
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
toolbar-icons-only = Somente ícones
toolbar-icons-text = Ícones e texto
toolbar-text-only = Somente texto
toolbar-icon-size = Tamanho dos ícones
toolbar-icon-small = Pequeno
toolbar-icon-large = Grande
toolbar-change-icon = Alterar ícone…
toolbar-reset-icon = Restaurar ícone

# Change marks against the committed version (#466)
tools-compare-committed = Comparar com a versão confirmada
compare-committed-label = Versão confirmada
edit-next-change = Próxima alteração
edit-prev-change = Alteração anterior
edit-stage-change = Preparar alteração
edit-discard-change = Descartar alteração
change-staged = Alteração { $index } de { $total } preparada.
change-staged-unsaved = Alteração { $index } de { $total } preparada a partir do texto no editor (ainda não salvo).
change-discarded = Alteração { $index } de { $total } descartada.
change-already-staged = A alteração { $index } já está preparada.
change-none-here = Não há alteração no cursor.
change-err-no-git = O Git não foi encontrado. Nada foi alterado.
change-err-locked = O Git está ocupado com outra operação (index.lock). Tente novamente em instantes.
change-err-conflict = Este arquivo tem conflitos de mesclagem. Resolva-os primeiro.
change-err-failed = Não foi possível preparar a alteração: { $reason }. Seu texto não foi alterado.
change-err-encoding = Somente arquivos UTF-8 podem ser preparados. Nada foi alterado.
settings-change-marks = Marcar linhas alteradas na margem
change-added = Alteração { $index } de { $total }, { $count ->
    [1] linha { $first }
   *[other] linhas { $first } a { $last }
    }, adicionada
change-changed = Alteração { $index } de { $total }, { $count ->
    [1] linha { $first }
   *[other] linhas { $first } a { $last }
    }, alterada
change-deleted = Alteração { $index } de { $total }, excluída antes da linha { $line }
change-deleted-end = Alteração { $index } de { $total }, excluída no final
change-none = Nenhuma alteração desde o último commit.
change-not-committed = Este arquivo não tem versão confirmada.
change-too-large = Arquivo grande demais para marcas de alteração.
compare-committed-unavailable = Não foi possível iniciar a leitura da versão commitada.
change-tip-added = Linha adicionada
change-tip-changed = Linha alterada
change-tip-deleted = Linhas excluídas acima
settings-keymode = Modo de teclas
settings-keymode-standard = Padrão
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
vim-too-large = Essa quantidade produziria texto demais. Nada foi alterado.
vim-label-search = Pesquisar
vim-label-search-back = Pesquisar para trás
vim-label-command = Linha de comando
vim-not-found = Padrão não encontrado: { $pattern }
vim-no-search = Nenhuma pesquisa anterior
vim-not-a-command = Não é um comando do Text³: { $text }
vim-press-esc = Nada foi alterado. Pressione Esc para continuar.
vim-macro-not-kept = A macro { $name } não foi gravada: o mouse, os menus e as buscas não podem ser reproduzidos.
vim-macro-none-yet = Não há macro para repetir.
vim-macro-missing = Não existe a macro { $name }.
vim-macro-ended = A macro foi interrompida: demorou demais ou gerou texto demais. Desfazer reverte tudo.

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Abrir pasta de extensões
extensions-folder-failed = Não foi possível abrir a pasta de extensões: { $reason }
menu-extensions = Extensões
extensions-install-folder = Instalar extensão de uma pasta…
extensions-install-file = Instalar extensão de um arquivo…
extensions-file-filter = Arquivo compactado de extensão
extensions-manage = Gerenciar extensões…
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
extension-code-unavailable = Esta versão do Text³ não executa código de extensões, por isso os comandos da extensão não estão disponíveis.
extension-install-hash = SHA-256
extension-replace-installed = Instalada: versão { $version }
extension-replace-new = Nova: versão { $version }
extension-replace-note = Os arquivos instalados são removidos.
extension-replace-unreadable = Não é possível ler a versão instalada.
extension-install-confirm = Instalar
extension-replace-confirm = Substituir
extension-installed = Extensão instalada: { $name }
extension-preparing = Verificando a extensão…
extension-same = Esta extensão já está instalada.
extension-install-failed = Não instalada: { $reason }. Nada foi alterado.
extension-error-archive = o arquivo compactado está danificado ou não pode ser lido
extension-error-entry = “{ $file }” tem um caminho não permitido
extension-error-duplicate = “{ $file }” aparece duas vezes
extension-error-archive-size = o arquivo compactado contém dados demais ao ser descompactado
extension-error-write = não foi possível gravar os arquivos
extension-error-changed = a extensão instalada mudou depois que a caixa de diálogo foi exibida
extension-error-read = não foi possível ler os arquivos
extension-what-mb = MB
extension-error-package = { $package }: { $reason }
extension-error-manifest = package.toml está ausente ou é inválido
extension-error-id = o nome da pasta só pode usar a-z, 0-9 e “-”, no máximo 32 caracteres
extension-error-file-id = o nome do arquivo só pode usar a-z, 0-9 e “-”, no máximo 32 caracteres
extension-error-limit = mais de { $max } { $what }
extension-what-packages = pacotes
extension-what-files = arquivos
extension-error-link = “{ $file }” é um link; links não são seguidos
extension-error-recipe = { $file } não é texto UTF-8 de no máximo { $max } KB
extension-error-module = { $file } está ausente ou tem mais de { $max } MB
extension-error-wasm = { $file } não é um módulo WebAssembly
extension-error-api = package.toml pede uma “api” que esta versão do Text³ não tem
extension-error-commands = os comandos precisam de “api = 1”, das chaves “command.1” a “command.16”, cada uma com um nome de 1 a 40 caracteres e sem aspas, e do arquivo { $file }
extension-error-clash = “{ $name }” já está em uso; este não foi carregado
extension-error-claimed = “{ $name }” usa tipos de arquivo que uma linguagem integrada já trata; este não foi carregado
extension-error-more = e mais { $count } problemas
tools-run-extension-command = Executar comando de extensão…
extension-command-entry = Extensão “{ $package }”: { $command }
extension-command-hint = Escolha um comando de extensão
extension-command-none = Nenhum comando de extensão. Instale uma extensão que os tenha.
extension-command-done = { $name } concluído.
extension-command-failed = { $name } não foi executado: { $reason }. Seu texto não foi alterado.
extension-command-message = { $name } não alterou nada. Mensagem da extensão: { $message }
extension-command-stale = A aba ou o texto mudou enquanto { $name } era executado. Seu texto não foi alterado.
extension-command-dialog = Havia uma caixa de diálogo aberta quando { $name } terminou. Seu texto não foi alterado.
extension-reason-limit = precisa de mais tempo ou memória do que uma extensão pode usar
extension-reason-input = o texto é maior que { $max } MB
extension-reason-result = o resultado é grande demais
extension-reason-code = não foi possível executar o código
extension-reason-changed = os arquivos mudaram; escolha novamente
extension-reason-encoding = este arquivo não está em UTF-8
extension-reason-cancelled = foi cancelado
extension-reason-gone = a extensão foi desativada ou removida
extension-turned-off = A extensão “{ $name }” foi desativada após atingir um limite três vezes. Você pode ativá-la em Configurações › Extensões.
extension-install-code = Contém código: { $count ->
        [one] 1 comando de texto
       *[other] { $count } comandos de texto
    }. O código recebe apenas o texto em que você o executa e algumas informações sobre ele (linguagem, fim de linha, largura da tabulação). Ele não tem acesso aos seus arquivos nem à rede.
extension-what-recipe-mb = MB de arquivos de receitas

settings-icons = Ícones
settings-icons-default = Text³ (padrão)
icon-pack-error-size = O pacote de ícones “{ $name }” é maior que { $max } KB; os ícones integrados são usados
icon-pack-error-encoding = O pacote de ícones “{ $name }” não é texto UTF-8; os ícones integrados são usados
icon-pack-error-read = Não foi possível ler o pacote de ícones “{ $name }”: { $reason }
icon-pack-skipped = Pacote de ícones “{ $name }”: { $count } sem uso, os ícones integrados são desenhados no lugar. Primeiro problema na linha { $line }: { $reason }
icon-pack-why-syntax = não compreendido
icon-pack-why-range = um número está fora de -2 a 18 (raio do círculo 0,1 a 10)
icon-pack-why-size = segmentos ou pontos demais
icon-pack-why-duplicate = o ícone está definido duas vezes
icon-pack-why-many = apenas os primeiros 200 ícones são lidos

# Recipes (#956)
menu-recipes = Receitas
tools-run-recipe = Executar receita…
tools-open-recipes-folder = Abrir pasta de receitas
recipe-palette-entry = Receita: { $name }
recipe-pick-hint = Escolha uma receita para executar
recipe-pick-none = Ainda não há receitas. Coloque arquivos .t3recipe.json na pasta de receitas (Ferramentas › Receitas › Abrir pasta de receitas).
recipe-error-step-failed = A etapa { $n } ({ $action }) não pôde ser executada: { $reason }. Seu texto não foi alterado.
recipe-error-unknown-step = Esta receita usa uma ação que o Text³ não tem ({ $id }). Ela não foi executada.
recipe-error-invalid = Este arquivo de receita não é válido. Seu texto não foi alterado.
recipe-cancelled = Receita cancelada. Seu texto não foi alterado.
recipe-done = Receita concluída. Etapas: { $count }. Desfazer a reverte.
recipe-stale = O texto mudou enquanto a receita era executada. Seu texto não foi alterado.
recipe-reason-too-large = o resultado é maior que 64 MB
recipe-running = Executando { $name }…
recipe-preview-title = Pré-visualização: { $name }
recipe-preview-confirm = Aplicar receita
recipe-folder-failed = Não foi possível abrir a pasta de receitas: { $reason }
recipe-loading = Procurando receitas…
recipe-error-crashed = A receita parou inesperadamente. Seu texto não foi alterado.
recipe-example-tidy-lines = Arrumar linhas
recipe-example-unique-sorted = Linhas únicas ordenadas
recipe-example-base64-json = Decodificar Base64 em JSON legível
recipe-example-json-url = Minificar JSON para uma URL
recipe-example-spaces-lf = Espaços e LF
recipe-example-label = { $name } (exemplo)
tools-copy-example-recipe = Copiar receita de exemplo…
recipe-copy-hint = Escolha um exemplo para copiar
recipe-copied = Copiada para suas receitas: { $name }
recipe-copy-failed = Não foi possível copiar o exemplo: { $reason }
tools-save-recipe = Salvar últimas ações como receita…
recipe-save-hint = Nome da receita
recipe-save-note = Etapas: { $steps }. Uma receita sua com o mesmo nome é substituída.
recipe-save-empty = Nada para salvar. Use primeiro uma ação de Ferramentas, como Ordenar linhas.
recipe-save-too-long = É possível salvar no máximo { $max } ações. Nada foi salvo.
recipe-save-full = É possível salvar no máximo { $max } receitas. Exclua uma primeiro.
recipe-saved = Receita salva: { $name }
recipe-save-failed = Não foi possível salvar a receita: { $reason }
tools-new-recipe = Nova receita…
tools-edit-recipe = Editar receita…
recipe-editor-title = Editor de receitas
recipe-edit-hint = Escolha uma receita para editar
recipe-steps = Etapas
recipe-add-step = Adicionar etapa…
recipe-no-steps = Ainda não há etapas. Adicione uma etapa.
recipe-step-remove-empty = Remover linhas vazias
recipe-step-reverse = Inverter a ordem das linhas
recipe-name-taken = Já existe uma receita com este nome.
settings-editor-example-recipes = Mostrar receitas de exemplo
save-cut-title = O salvamento de { $name } não foi concluído
save-cut-incomplete = O arquivo pode estar incompleto.
save-cut-missing = O arquivo não está mais no disco.
save-cut-unchecked = O Text³ não consegue ler o arquivo agora, então ele pode estar incompleto.
save-cut-kept = O Text³ manteve uma cópia do texto que ele tinha antes desse salvamento, feito em { $date }.
save-cut-newer = Seu texto não salvo mais recente também foi restaurado, na aba deste arquivo.
save-cut-stays = A cópia permanece até você excluí-la.
save-cut-bad-copy = O Text³ não consegue ler a cópia do texto anterior.
save-cut-open = Abrir texto antigo
save-cut-later = Mais tarde
save-cut-delete = Excluir texto antigo
save-cut-tab = { $name } (texto antigo)
save-cut-conflict-body = O último salvamento deste arquivo não foi concluído. Substituir descartará o que está nele agora.
save-cut-delete-failed = Não foi possível excluir o texto antigo: { $reason }
error-file-dialog-unavailable = Nenhuma caixa de diálogo de arquivo encontrada. Instale xdg-desktop-portal-gtk ou zenity; suas alterações continuam abertas.
