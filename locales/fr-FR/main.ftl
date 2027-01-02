# Machine translation by Claude (AI); review by a native speaker required before release.
app-name = Text³
menu-file = Fichier
file-open = Ouvrir…
file-save = Enregistrer
status-tabs = { $count ->
    [one] Un onglet
    [many] { $count } onglets
   *[other] { $count } onglets
    }
error-open = Impossible d’ouvrir { $name }.
menu-edit = Édition
file-new = Nouvel onglet
file-save-as = Enregistrer sous…
edit-undo = Annuler
edit-redo = Rétablir
edit-select-all = Tout sélectionner
untitled = Sans titre
window-title = { $dirty ->
    [yes] ● { $name } — Text³
   *[no] { $name } — Text³
    }
status-position = Ligne { $line }, col. { $column }
status-selections = { $count ->
    [one] { $count } sélection
    [many] { $count } sélections
   *[other] { $count } sélections
    }
status-saved = { $name } enregistré
encoding-utf8 = UTF-8
encoding-utf8-bom = UTF-8 avec BOM
encoding-utf16le = UTF-16 LE
encoding-utf16be = UTF-16 BE
line-ending-lf = LF
line-ending-crlf = CRLF
line-ending-cr = CR
line-ending-mixed = Fins de ligne mixtes
editor-accessible-name = Éditeur de texte
button-save = Enregistrer
button-dont-save = Ne pas enregistrer
button-cancel = Annuler
button-apply = Appliquer
button-ok = OK
button-overwrite = Remplacer
button-save-as = Enregistrer sous…
dialog-unsaved-title = Enregistrer les modifications apportées à { $name } ?
dialog-unsaved-body = Vos modifications seront perdues si vous ne les enregistrez pas.
dialog-conflict-title = { $name } a été modifié sur le disque
dialog-conflict-body = Un autre programme a modifié ce fichier après son ouverture. Le remplacer supprimera ces modifications.
dialog-readonly-title = { $name } est en lecture seule
dialog-readonly-body = Enregistrez plutôt une copie sous un autre nom.
error-open-encoding = { $name } n’est pas un texte UTF-8 ou UTF-16. Il n’a pas été ouvert ; son contenu est donc inchangé. Utilisez Fichier > Rouvrir avec l’encodage pour choisir son encodage.
error-save = Impossible d’enregistrer { $name } : { $reason }
menu-window = Fenêtre
edit-cut = Couper
edit-copy = Copier
edit-paste = Coller
app-quit = Quitter Text³
app-hide = Masquer Text³
app-hide-others = Masquer les autres
app-show-all = Tout afficher
window-minimize = Placer dans le Dock
window-zoom = Réduire/agrandir
status-recovered = Modifications non enregistrées de la dernière session restaurées
status-recovery-failed = Impossible d’enregistrer une copie de récupération : { $reason }
status-hot-exit-failed = Impossible de conserver les modifications non enregistrées pour le prochain démarrage ({ $reason }) ; une confirmation est demandée à la place.
status-hot-exit-too-large = { $name } est trop volumineux pour être conservé jusqu’au prochain démarrage ; une confirmation est demandée à la place.
end-session-saving = Conservation des modifications non enregistrées pour le prochain démarrage
quit-waiting-unsaved = Text³ se fermera quand vos modifications non enregistrées seront conservées pour le prochain démarrage.
quit-waiting-history = Text³ se fermera quand { $name } sera dans l’historique local. Quittez à nouveau pour fermer maintenant.
quit-waiting-history-clear = Text³ se fermera quand l’historique local sera effacé. Quittez à nouveau pour fermer maintenant.
status-restored-changed = { $name } a changé sur le disque après la conservation de vos modifications non enregistrées. Votre texte est dans l’onglet ; le fichier n’a pas été modifié.
status-restored-missing = { $name } n’existe plus sur le disque. Son texte non enregistré est conservé dans l’onglet ; l’enregistrer recrée le fichier.
edit-duplicate-line = Dupliquer la ligne
edit-delete-line = Supprimer la ligne
edit-join-lines = Joindre les lignes
edit-move-line-up = Déplacer la ligne vers le haut
edit-move-line-down = Déplacer la ligne vers le bas
file-close-tab = Fermer l’onglet
file-reopen-tab = Rouvrir l’onglet fermé
window-next-tab = Onglet suivant
window-prev-tab = Onglet précédent
tab-close = Fermer l’onglet
tab-missing-on-disk = Introuvable sur le disque
tab-read-only = Lecture seule
# Tooltip and accessible name of the arrow buttons at the left of the tab row.
# They scroll the row; they do not switch to another tab.
tabs-scroll-left = Faire défiler les onglets vers la gauche
tabs-scroll-right = Faire défiler les onglets vers la droite
edit-find = Rechercher…
edit-find-next = Rechercher le suivant
edit-find-prev = Rechercher le précédent
edit-replace = Remplacer…
find-placeholder = Rechercher
replace-placeholder = Remplacer par
find-match-case = Respecter la casse
find-whole-word = Mot entier
find-regex = Expression régulière
find-no-results = Aucun résultat
find-count = { $total ->
    [one] { $total } occurrence
    [many] { $total } occurrences
   *[other] { $total } occurrences
    }
find-count-current = { $current } sur { $total }
find-prev = Occurrence précédente
find-next = Occurrence suivante
find-close = Fermer la recherche
folder-close = Fermer la recherche dans le dossier
replace-one = Remplacer
replace-all = Tout remplacer
status-replaced = { $count ->
    [one] { $count } occurrence remplacée
    [many] { $count } occurrences remplacées
   *[other] { $count } occurrences remplacées
    }
language-plain = Texte brut
menu-view = Présentation
app-settings = Réglages…
menu-zoom = Zoom
view-zoom-in = Zoom avant
view-zoom-out = Zoom arrière
view-zoom-reset = Taille réelle
settings-title = Réglages
settings-font-size = Taille de police
settings-font-size-value = { $size } pt
settings-tab-width = Largeur de tabulation
settings-insert-spaces = Insérer des espaces avec la touche Tab
settings-theme = Thème
settings-theme-system = Selon le système
settings-theme-system-detail = Suit les réglages clair, sombre et contraste élevé du système.
settings-theme-open-folder = Ouvrir le dossier des thèmes
settings-theme-import = Importer un thème…
settings-theme-import-hint = Choisissez un .tmTheme TextMate ou un thème de couleurs VS Code (.json). Il est converti une fois en fichier .theme dans le dossier des thèmes.
settings-theme-import-done = Importé sous { $file }. Couleurs : { $colours }. Réglages non utilisés : { $dropped }.
settings-theme-import-failed = Impossible d’importer { $name } : { $reason }
settings-theme-import-too-large = Le fichier dépasse 1 Mio.
settings-theme-import-invalid = Le fichier n’est ni un .tmTheme TextMate ni un thème de couleurs VS Code.
settings-theme-import-no-colours = Le thème n’a aucune couleur que Text³ puisse utiliser.
settings-theme-import-no-folder = Il n’y a pas de dossier de réglages.
# Settings › Appearance check box. The arrows scroll the row of open-file tabs sideways.
settings-tab-scroll-arrows = Afficher des flèches pour faire défiler les onglets
settings-tab-scroll-arrows-detail = Les flèches apparaissent à gauche des onglets quand ils ne tiennent pas tous.
settings-theme-folder-failed = Impossible d’ouvrir le dossier des thèmes : { $reason }
settings-theme-light = Clair
settings-theme-dark = Sombre
settings-restore-session = Rouvrir les fichiers de la dernière session
settings-hot-exit = Conserver les modifications non enregistrées à la fermeture
settings-hot-exit-detail = Quitter sans question pour chaque onglet non enregistré. Les onglets non enregistrés et sans titre reviennent avec leur texte au prochain démarrage, même si la réouverture des fichiers de la dernière session est désactivée. La fermeture d’un seul onglet demande toujours confirmation.
settings-auto-save = Enregistrer les fichiers automatiquement
settings-auto-save-detail = Enregistre un fichier qui a déjà un nom lorsque vous quittez son onglet ou la fenêtre, et après une courte pause dans la saisie. Un fichier modifié sur le disque n’est jamais remplacé.
settings-language = Langue
settings-language-system = Selon le système
settings-language-note = Le changement de langue prend effet au redémarrage de Text³.
settings-save-failed = Impossible d’enregistrer les réglages : { $reason }
tools-export-settings = Exporter les réglages…
tools-import-settings = Importer des réglages…
settings-file-filter = Réglages Text³
settings-exported = Réglages exportés.
settings-exported-macros = Réglages exportés. Les macros contiennent le texte saisi pendant leur enregistrement.
settings-export-failed = Réglages non exportés : { $reason }
settings-import-failed = Réglages non importés : { $reason }
settings-import-other = le fichier est endommagé ou n’est pas un fichier de réglages exporté
settings-import-newer = le fichier a été exporté par une version plus récente de Text³
settings-import-macros-full = il y aurait trop de macros
settings-import-same = Ces réglages sont déjà utilisés.
settings-import-title = Importer les réglages ?
settings-import-button = Importer
settings-import-changes = Réglages modifiés : { $count }
settings-import-change = { $name } : { $old } → { $new }
settings-import-more = et { $count } de plus
settings-import-shortcuts = Raccourcis modifiés : { $count }
settings-import-themes = Thèmes : { $added } à ajouter, { $replaced } à remplacer
settings-import-languages = Langages : { $added } à ajouter, { $replaced } à remplacer
settings-import-recipes = Recettes : { $added } à ajouter, { $replaced } à remplacer
settings-import-macros = Macros : { $added } à ajouter, { $replaced } à remplacer
settings-import-note = Rien n’est supprimé. Le fichier ne contient que des données. Aucun code n’est exécuté.
settings-import-backup = Les réglages actuels sont d’abord enregistrés sous { $file }. Pour y revenir, importez ce fichier. Les éléments ajoutés restent.
settings-import-no-backup = les réglages actuels n’ont pas pu être enregistrés d’abord : { $reason }
settings-import-left = { $reason }. Déjà modifié : { $items }
settings-imported = Réglages importés.
settings-value-on = Oui
settings-value-off = Non
view-command-palette = Palette de commandes…
palette-placeholder = Saisissez une commande
view-markdown-source = Source Markdown
view-markdown-split = Source et aperçu Markdown
view-markdown-preview = Aperçu Markdown
preview-too-large = Ce document est trop volumineux pour l’aperçu.
preview-mermaid-unsupported-type = Type de diagramme non pris en charge ; la source est affichée.
preview-mermaid-unsupported-syntax = Le diagramme utilise une syntaxe impossible à dessiner ; la source est affichée.
preview-mermaid-too-large = Le diagramme est trop grand pour être dessiné ; la source est affichée.
menu-tools = Outils
menu-encoding = Encodage
menu-format = Formater et valider
menu-clean-lines = Trier et nettoyer les lignes
menu-case = Changer la casse
menu-convert = Convertir
menu-line-endings = Fins de ligne
menu-indentation = Indentation
menu-compare = Comparer
menu-macros = Macros
menu-folding = Repli
menu-panes = Volets
menu-lines = Lignes
menu-cursors = Curseurs multiples
menu-record-macro = Enregistrer une macro
menu-stop-macro = Arrêter l’enregistrement de la macro
menu-line-ending-lf = LF (Unix/macOS)
menu-line-ending-crlf = CRLF (Windows)
tools-json-validate = Valider le JSON
tools-json-format = Formater le JSON
tools-json-minify = Minifier le JSON
tools-sort-lines = Trier les lignes
tools-sort-lines-desc = Trier les lignes par ordre décroissant
tools-sort-lines-natural = Trier les lignes dans l’ordre naturel
tools-sort-lines-ignoring-case = Trier les lignes sans tenir compte de la casse
tools-unique-lines = Supprimer les lignes en double
tools-trim-trailing = Supprimer les espaces en fin de ligne
tools-upper-case = Majuscules
tools-lower-case = Minuscules
tools-title-case = Majuscules initiales
# The next five are written in the style they name, in every language.
tools-camel-case = camelCase
tools-pascal-case = PascalCase
tools-snake-case = snake_case
tools-kebab-case = kebab-case
tools-constant-case = CONSTANT_CASE
tools-base64-encode = Encoder en Base64
tools-base64-decode = Décoder le Base64
tools-url-encode = Encoder l'URL
tools-url-decode = Décoder l'URL
tools-timestamp-utc = Convertir l'horodatage (UTC)
tools-timestamp-local = Convertir l'horodatage (local)
tools-uuid-insert = Insérer un UUID
tools-base64-error = Base64 non valide : caractère inattendu à la position { $position }
tools-base64-not-text = Le Base64 décodé n'est pas un texte UTF-8 valide
tools-url-error = Encodage en pourcentage non valide à la position { $position }
tools-timestamp-error = Ni un horodatage Unix ni une date ISO 8601
tools-convert-partial = { $count ->
    [one] 1 sélection n'a pas pu être convertie ; rien n'a changé
   *[other] { $count } sélections n'ont pas pu être converties ; rien n'a changé
}
tools-too-large = La sélection est trop grande pour être convertie (limite 10 Mo)
tools-timestamp-done = Converti avec { $zone }
tools-zone-local = heure locale (UTC{ $offset })
tools-to-lf = Convertir les fins de ligne en LF
tools-to-crlf = Convertir les fins de ligne en CRLF
tools-indent-default = Utiliser l’indentation par défaut
tools-indent-spaces = Indenter avec des espaces
tools-indent-tabs = Indenter avec des tabulations
tools-indent-width-2 = Largeur de tabulation : 2
tools-indent-width-4 = Largeur de tabulation : 4
tools-indent-width-8 = Largeur de tabulation : 8
tools-indent-to-spaces = Convertir l’indentation en espaces
tools-indent-to-tabs = Convertir l’indentation en tabulations
tools-indent-settings = Réglages d’indentation…
tools-choose-language = Choisir le langage de syntaxe…
tools-open-link = Ouvrir le lien…
tools-json-valid = Le JSON est valide
tools-done = Terminé. Annuler rétablit l’état précédent.
tools-no-change = Rien à modifier
tools-json-error = JSON non valide à la ligne { $line }, colonne { $column } : { $reason }
json-reason-unterminated-string = chaîne non terminée
json-reason-invalid-u-escape = séquence d’échappement \u non valide
json-reason-invalid-escape = séquence d’échappement non valide
json-reason-control-character-in-string = caractère de contrôle dans une chaîne
json-reason-invalid-number = nombre non valide
json-reason-unexpected-character = caractère inattendu
json-reason-unexpected-content-after-the-value = contenu inattendu après la valeur
json-reason-unexpected-comma = virgule inattendue
json-reason-expected-a-string-key = clé de type chaîne attendue
json-reason-expected = ':' attendu
json-reason-expected-or-a-closing-bracket = ',' ou crochet fermant attendu
json-reason-expected-a-value = valeur attendue
json-reason-empty-document = document vide
json-reason-unexpected-end-of-input = fin de saisie inattendue
json-reason-too-deeply-nested-to-format = imbrication trop profonde pour le formatage
tools-compare = Comparer avec…
compare-need-two = Ouvrez un autre onglet pour effectuer la comparaison.
compare-pick-placeholder = Comparer { $name } avec
compare-count = { $count ->
    [0] Aucune différence
    [one] { $count } modification
    [many] { $count } modifications
   *[other] { $count } modifications
    }
compare-to-left = Copier cette modification à gauche
compare-to-right = Copier cette modification à droite
compare-stale = Un document a été modifié pendant la comparaison. La comparaison a été actualisée ; réessayez.
view-structured = Vue structurée (CSV, JSON, XML, YAML)
csv-delimiter = Séparateur
csv-delimiter-comma = Virgule
csv-delimiter-semicolon = Point-virgule
csv-delimiter-tab = Tabulation
csv-delimiter-pipe = Barre verticale
csv-rows = { $count ->
    [one] { $count } ligne
    [many] { $count } lignes
   *[other] { $count } lignes
    }
csv-unterminated = Guillemet non fermé à partir de la ligne { $line }
csv-truncated = Affichage des 200 000 premières lignes
csv-edit-cell = Modifier la cellule
csv-insert-row-below = Insérer une ligne en dessous
csv-delete-row = Supprimer la ligne
csv-read-only = Fichier en lecture seule : la grille ne peut pas être modifiée
json-more = … { $count } de plus
json-edit-value = Modifier la valeur
json-rename-key = Renommer la clé
json-add-after = Ajouter après
json-add-inside = Ajouter à l’intérieur
json-delete-node = Supprimer
json-read-only = Fichier en lecture seule : l’arbre ne peut pas être modifié
json-invalid-value = Valeur JSON non valide
json-duplicate-key = L’objet a déjà une clé portant ce nom
xml-edit-value = Modifier la valeur
xml-edit-text = Modifier le texte
xml-rename = Renommer
xml-add-attribute = Ajouter un attribut
xml-add-child = Ajouter un élément enfant
xml-add-after = Ajouter après
xml-delete = Supprimer
xml-invalid-name = Nom XML non valide
xml-duplicate-attribute = L’élément a déjà un attribut portant ce nom
xml-not-well-formed = Cette modification rendrait le XML non valide
yaml-not-preserved = Cette modification changerait d'autres parties du YAML
yaml-key-too-long = Une clé peut compter au plus 1024 caractères
yaml-read-only-flow = Le style flow (écrit entre crochets) ne peut pas encore être modifié dans l'arbre
yaml-read-only-anchor = Les valeurs avec une ancre (&) ne peuvent pas être modifiées dans l'arbre
yaml-read-only-tag = Les valeurs avec une étiquette (!) ne peuvent pas être modifiées dans l'arbre
yaml-read-only-alias = Les alias (*) ne peuvent pas être modifiés dans l'arbre
yaml-read-only-block-scalar = Les blocs de texte (| ou >) ne peuvent pas encore être modifiés dans l'arbre
yaml-read-only-complex-key = Les clés complexes ne peuvent pas être modifiées dans l'arbre
yaml-read-only-document = Seul le premier document peut être modifié dans l'arbre
yaml-read-only-layout = Cette entrée partage ses lignes avec d'autre contenu et ne peut pas être modifiée ici
yaml-read-only-only-child = La seule entrée ne peut pas être supprimée
dialog-open-link-title = Ouvrir ce lien dans votre navigateur web ?
dialog-open-mail-title = Ouvrir cette adresse dans votre logiciel de messagerie ?
dialog-open-link-host = Mène à : { $host }
button-open = Ouvrir
link-blocked = Ce type de lien n’est pas ouvert, par sécurité.
open-link-none = Aucune adresse web ou de messagerie au curseur.
link-not-found = Fichier lié introuvable : { $target }
enc-windows-1252 = Europe occidentale
enc-iso-8859-15 = Europe occidentale
enc-windows-1250 = Europe centrale
enc-iso-8859-2 = Europe centrale
enc-windows-1251 = Cyrillique
enc-koi8-r = Cyrillique
enc-windows-1253 = Grec
enc-windows-1254 = Turc
enc-windows-1255 = Hébreu
enc-windows-1256 = Arabe
enc-windows-1257 = Balte
enc-windows-874 = Thaï
enc-shift_jis = Japonais
enc-euc-jp = Japonais
enc-gb18030 = Chinois simplifié
enc-big5 = Chinois traditionnel
enc-euc-kr = Coréen
file-reopen-encoding = Rouvrir avec l’encodage…
file-save-encoding = Enregistrer avec l’encodage…
encoding-reopen-title = Rouvrir avec l’encodage
encoding-save-title = Enregistrer avec l’encodage
encoding-not-exact = Cet encodage ne permet pas d’ouvrir le fichier sans le modifier : { $reason }
encoding-unencodable = « { $character } » ne peut pas être enregistré en { $encoding }. Choisissez un autre encodage ou modifiez le texte ; rien n’a été écrit.
encoding-save-first = Enregistrez ou annulez vos modifications avant de rouvrir avec un autre encodage.
image-remote = Les images distantes ne sont pas chargées.
image-blocked = Seules les images du dossier de ce document sont affichées.
image-unsupported = Format d’image non pris en charge.
image-too-large = L’image est trop grande pour être affichée.
image-unreadable = Impossible de lire l’image.
settings-theme-high-contrast = Contraste élevé sombre
settings-theme-high-contrast-light = Contraste élevé clair
view-fold = Replier
view-unfold = Déplier
view-unfold-all = Tout déplier
settings-shortcuts = Raccourcis clavier
settings-keymap-preset = Préréglage
settings-keymap-default = Text³
settings-keymap-notepadpp = Notepad++
settings-shortcut-change = Modifier
settings-shortcut-reset = Réinitialiser
settings-shortcut-press = Appuyez sur un raccourci… (Esc pour annuler)
settings-shortcut-moved = Raccourci déplacé depuis :
edit-find-in-folder = Rechercher dans le dossier…
folder-search-placeholder = Rechercher dans le dossier
folder-search-ignored = Rechercher dans les fichiers ignorés
folder-search-ignored-detail = Recherche aussi dans ce que nomme .gitignore et dans les dossiers de compilation comme target. Les fichiers masqués restent ignorés.
folder-search-ignored-count = Éléments ignorés non parcourus : { $count }
folder-search-run = Rechercher
folder-search-stop = Arrêter
folder-search-no-folder = Choisir un dossier
folder-search-summary = { $count ->
    [one] { $count } occurrence
    [many] { $count } occurrences
   *[other] { $count } occurrences
    } dans { $files ->
    [one] { $files } fichier
    [many] { $files } fichiers
   *[other] { $files } fichiers
    }
app-check-updates = Rechercher des mises à jour…
update-checking = Recherche de mises à jour…
update-up-to-date = Text³ { $version } est la version la plus récente.
update-no-releases = Aucune version de Text³ n’a encore été publiée.
update-failed = Impossible de rechercher des mises à jour : { $reason }
update-invalid = réponse inattendue
update-available-title = Text³ { $version } est disponible
update-available-body = Ouvrez la page de téléchargement pour l’obtenir. Text³ ne télécharge ni n’installe rien de lui-même.
update-open-page = Ouvrir la page de téléchargement
update-later = Plus tard
settings-check-updates = Rechercher les mises à jour
settings-check-updates-detail = Demande à github.com une fois par jour la version la plus récente de ce canal. Rien d’autre n’est envoyé.
first-run-check-updates = Rechercher des mises à jour une fois par jour
first-run-check-updates-detail = Demande à github.com la dernière version publiée. Rien d’autre n’est envoyé. Vous pourrez modifier ce choix dans Réglages › Général.
first-run-check-updates-nightly-detail = Recherche les compilations nocturnes, produites à chaque modification et non testées comme les versions. Interroge github.com une fois par jour. Rien d’autre n’est envoyé. Vous pourrez modifier ce choix dans Réglages › Général.
settings-updates-off = Désactivé
settings-updates-stable = Versions stables
settings-updates-nightly = Compilations nocturnes
settings-updates-nightly-detail = Les compilations nocturnes sont produites à chaque modification et ne sont pas testées comme les versions. Interroge github.com une fois par jour. Rien d’autre n’est envoyé.
update-status-available = Text³ { $version } est disponible
update-status-nightly = Une compilation nocturne plus récente est disponible ({ $date })
update-nightly-title = Une compilation nocturne plus récente est disponible
update-nightly-body = Compilée le { $date }. Ouvrez la page de téléchargement pour l’obtenir. Text³ ne télécharge ni n’installe rien de lui-même.
file-local-history = Historique local…
menu-local-history = Historique local
file-clear-history = Effacer l’historique local…
history-title = Historique local de { $name }
history-open = Ouvrir
history-restore = Restaurer
history-empty = Aucune version enregistrée pour l’instant. Une copie est conservée à chaque enregistrement.
history-unreadable = Impossible de lire cette version.
history-just-now = À l’instant
history-minutes-ago = { $count ->
    [one] il y a 1 minute
    [many] il y a { $count } minutes
   *[other] il y a { $count } minutes
    }
history-hours-ago = { $count ->
    [one] il y a 1 heure
    [many] il y a { $count } heures
   *[other] il y a { $count } heures
    }
history-days-ago = { $count ->
    [one] il y a 1 jour
    [many] il y a { $count } jours
   *[other] il y a { $count } jours
    }
history-purge-title = Supprimer tout l’historique local ?
history-purge-body = Les copies enregistrées de tous les fichiers sont supprimées de cet ordinateur. Vos fichiers eux-mêmes ne sont pas modifiés.
history-purge-confirm = Supprimer l’historique
history-purged = Historique local supprimé.
settings-local-history = Conserver un historique local des fichiers enregistrés
settings-local-history-detail = Conserve jusqu’à 50 versions par fichier pendant 30 jours, uniquement sur cet ordinateur.
file-open-log = Ouvrir dans la visionneuse de journaux…
log-lines = { $count ->
    [one] { $count } ligne
    [many] { $count } lignes
   *[other] { $count } lignes
    }
log-indexing = Lecture… { $percent } %
log-matches = { $count ->
    [one] { $count } ligne correspondante
    [many] { $count } lignes correspondantes
   *[other] { $count } lignes correspondantes
    }
log-filter-hint = Filtrer les lignes
log-bad-pattern = Motif non valide
log-follow = Suivre
log-opened-large = { $name } est volumineux et a donc été ouvert en lecture seule dans la visionneuse de journaux.
tab-pin = Épingler l’onglet
tab-unpin = Détacher l’onglet
edit-add-cursor-above = Ajouter un curseur au-dessus
edit-add-cursor-below = Ajouter un curseur en dessous
edit-add-cursors-to-line-ends = Ajouter des curseurs en fin de ligne
view-word-wrap = Retour automatique à la ligne
view-check-spelling = Vérifier l’orthographe
menu-go-to = Atteindre
edit-next-spelling-error = Faute d’orthographe suivante
edit-prev-spelling-error = Faute d’orthographe précédente
spell-no-suggestions = Aucune suggestion
spell-add = Ajouter au dictionnaire
spell-ignore = Ignorer dans ce document
spell-no-errors = Aucune faute d’orthographe.
spell-dictionary-add-failed = Impossible d’ajouter le mot : { $error }. Les mots enregistrés sont inchangés. Vérifiez le fichier du dictionnaire personnel, puis réessayez.
spell-search-paused = Recherche de fautes d’orthographe en cours. Appuyez de nouveau sur { $shortcut } pour continuer.
spell-search-paused-no-shortcut = Recherche de fautes d’orthographe en cours. Choisissez de nouveau { $command } pour continuer.
spell-misspelled = Mal orthographié : { $word }. Suggestions : { $suggestions }.
spell-misspelled-no-suggestions = Mal orthographié : { $word }. Aucune suggestion.
spell-needs-dictionary = La vérification orthographique nécessite un dictionnaire Hunspell. Installez-en un pour votre langue (par exemple hunspell-fr).
spell-needs-windows-language = La vérification orthographique nécessite une langue Windows avec orthographe. Ajoutez-en une dans Paramètres › Heure et langue › Langue et région.
spell-unavailable = La vérification orthographique n’est pas encore disponible sur ce système.
settings-spelling-language = Langue de l’orthographe
settings-spelling-match = Automatique (vos langues)
view-minimap = Minicarte
view-invisible-characters = Caractères invisibles
status-invisibles-on = Caractères invisibles affichés.
status-invisibles-off = Caractères invisibles masqués.
view-indent-guides = Repères d’indentation
status-indent-guides-on = Repères d’indentation affichés.
status-indent-guides-off = Repères d’indentation masqués.
view-column-guide = Repère de colonne
status-wrap-on = Les lignes longues sont désormais renvoyées à la ligne selon la largeur de la fenêtre.
status-wrap-off = Les lignes longues ne sont plus renvoyées à la ligne.
settings-word-wrap = Renvoyer automatiquement les lignes longues à la ligne
settings-minimap = Afficher la minicarte
settings-invisibles = Afficher les caractères invisibles
settings-indent-guides = Afficher les repères d’indentation
settings-indent-guides-detail = Dans les fichiers de code, de configuration et de données.
settings-color-swatches = Afficher les échantillons de couleur
settings-column-guide = Afficher un repère de colonne
settings-guide-column = Colonne du repère
settings-suggest-words = Suggérer des mots pendant la saisie de code
settings-suggest-words-detail = Affiche, après trois lettres, les mots correspondants de vos onglets ouverts et les mots-clés du langage. En Markdown et en texte brut, utilisez Compléter le mot dans le menu Édition.
settings-close-pairs = Fermer automatiquement les parenthèses et les guillemets
settings-close-pairs-detail = Dans les fichiers de code, de configuration et de données. Ferme aussi les balises HTML et XML. Si du texte est sélectionné, la parenthèse ou le guillemet saisi l’entoure.
settings-mark-word = Marquer les autres occurrences du mot sélectionné
edit-go-to-line = Aller à la ligne…
edit-go-to-heading = Aller au titre…
edit-go-to-matching-bracket = Aller à la parenthèse correspondante
edit-select-inside-brackets = Sélectionner le contenu entre parenthèses
bracket-no-match = Aucune parenthèse correspondante trouvée.
goto-line-hint = Ligne ou ligne:colonne
goto-line-note = { $count ->
    [one] Le document compte 1 ligne.
    [many] Le document compte { $count } de lignes.
   *[other] Le document compte { $count } lignes.
    }
goto-line-invalid = Saisissez un numéro de ligne, éventuellement suivi de :colonne.
goto-heading-hint = Tapez pour filtrer les titres
goto-heading-none = Ce document ne contient aucun titre.
edit-goto-anything = Aller à n’importe quoi…
goto-anything-hint = Nom de fichier, ou :ligne, @symbole, #texte
goto-anything-line = Aller à la ligne { $line }
goto-anything-open = ouvert
goto-anything-scanning = Liste des fichiers de { $folder }…
goto-anything-scanned = Fichiers dans { $folder } : { $count }
goto-anything-ignored = Éléments ignorés non listés : { $count }
goto-anything-limit = Seuls les { $max } premiers fichiers de { $folder } sont listés.
folder-search-no-access = Pas d’accès à { $folder }. Choisissez le dossier pour pouvoir y rechercher.
folder-access-message = Choisissez { $folder } pour donner à Text³ l’accès à ses fichiers.
goto-anything-no-access = Pas d’accès à { $folder }. Choisissez le dossier pour afficher ses fichiers.
folder-choose = Choisir un dossier…
goto-anything-symbols-none = Aucun symbole dans ce document.
goto-anything-matches-none = Aucun résultat dans ce document.
format-xml = XML
format-yaml = YAML
tools-tree-error = { $format } non valide à la ligne { $line }, colonne { $column } : { $reason }
edit-select-next-occurrence = Sélectionner l’occurrence suivante
tools-record-macro = Démarrer ou arrêter l’enregistrement de la macro
tools-play-macro = Exécuter la macro
macro-recording = Enregistrement de la macro
macro-recorded = { $count ->
    [one] Macro enregistrée : 1 étape.
    [many] Macro enregistrée : { $count } d’étapes.
   *[other] Macro enregistrée : { $count } étapes.
    }
tools-compare-saved = Comparer avec la version enregistrée
tools-compare-clipboard = Comparer avec le presse-papiers
compare-saved-label = { $name } (sur le disque)
compare-clipboard-label = Presse-papiers
compare-saved-failed = Impossible de lire le fichier enregistré : { $reason }
compare-clipboard-empty = Le presse-papiers ne contient aucun texte à comparer.
error-save-disk-full = { $name } n’a pas été enregistré : le disque est plein. Le fichier sur le disque n’a pas changé et votre texte est toujours là. Libérez de l’espace ou utilisez Enregistrer sous pour l’enregistrer ailleurs.
error-save-permission = { $name } n’a pas été enregistré : vous n’avez pas l’autorisation d’écrire à cet emplacement. Le fichier sur le disque n’a pas changé. Utilisez Enregistrer sous pour l’enregistrer ailleurs.
error-save-read-only-volume = { $name } n’a pas été enregistré : le disque est en lecture seule. Le fichier sur le disque n’a pas changé. Utilisez Enregistrer sous pour l’enregistrer ailleurs.
auto-save-refused = Non enregistré automatiquement : { $reason }
auto-save-changed = modifié sur le disque
auto-save-read-only = lecture seule
auto-save-disk-full = disque plein
auto-save-permission = pas d’autorisation d’écriture
auto-save-missing = n’est plus sur le disque
auto-save-encoding = un caractère n’existe pas en { $encoding }
disk-reloaded = { $name } a été modifié sur le disque et rechargé. Annuler rétablit l’état précédent.
disk-changed = Modifié sur le disque
disk-unreadable = Lecture impossible depuis le disque
disk-gone = N’est plus sur le disque
disk-keep = Garder ma version
replace-preview-title = { $count ->
    [one] Remplacer { $count } occurrence ?
    [many] Remplacer { $count } occurrences ?
   *[other] Remplacer { $count } occurrences ?
    }
replace-preview-confirm = { $count ->
    [one] Remplacer { $count }
    [many] Remplacer { $count }
   *[other] Remplacer { $count }
    }
replace-preview-more = Seules les 200 premières lignes modifiées sont affichées.
replace-preview-stale = Le document a changé ; rien n’a été remplacé. Relancez Tout remplacer.
encoding-detected = Ouvert en { $encoding } (détecté à partir du contenu du fichier).
encoding-suggested = Suggéré d’après le contenu du fichier : { $encoding }. Vérifiez l’aperçu avant d’ouvrir.
app-about = À propos de Text³
menu-help = Aide
app-help = Aide de Text³
app-keyboard-shortcuts = Raccourcis clavier
app-report-problem = Signaler un problème
about-version = Version { $version }
about-license = Libre et open source sous la Mozilla Public License 2.0.
about-ai = Développé avec l’aide de l’IA (Claude d’Anthropic) sous la direction de son mainteneur.
about-notices = Les composants tiers et leurs licences sont répertoriés dans THIRD_PARTY_NOTICES, inclus dans chaque version.
about-source = Code source et signalements sur GitHub
about-privacy = Politique de confidentialité
about-sponsor = Soutenir Text³ sur GitHub
about-support = Text³ est gratuit, fonctionne hors ligne et n'a ni publicité ni suivi. Son développement est financé par le parrainage.
about-support-store = Text³ est gratuit et fonctionne hors ligne, sans publicité ni suivi.
about-star = Mettre une étoile à Text³ sur GitHub
support-title = Soutenir Text³
support-sponsor = Parrainer sur GitHub
support-star = Mettre une étoile sur GitHub
support-thanks = Merci d'utiliser Text³.
support-done = Terminé
support-dont-show = Ne plus afficher
settings-support-note = Afficher la note de soutien après les mises à jour
support-link-hint = Ouvre github.com dans le navigateur
# The optional support purchase of the store builds. "Support" means backing
# the project, not technical help; do not write "donate". $price is the
# store's own price text, such as "4.99 €".
app-support = Soutenir Text³…
support-once = Un achat de soutien est un paiement unique. Il est facultatif et ne débloque rien.
support-buy = Soutenir avec { $price }
support-loading = Récupération des prix auprès de la boutique.
support-unreachable = Impossible de joindre la boutique.
support-retry = Réessayer
support-disabled = Les achats sont désactivés sur cet appareil.
support-working = En attente de la boutique.
support-pending = En attente d’approbation.
support-failed = L’achat n’a pas abouti.
support-bought = Merci pour votre soutien.
tools-xml-validate = Valider le XML
tools-yaml-validate = Valider le YAML
tools-markup-valid = Le { $format } est valide
file-open-recent = Ouvrir un fichier récent…
file-save-all = Tout enregistrer
file-revert = Revenir à la version enregistrée
recent-hint = Tapez pour filtrer les fichiers récents
recent-none = Aucun fichier récent pour le moment.
revert-title = Abandonner les modifications de { $name } ?
revert-body = Le fichier est rechargé depuis le disque. Annuler rétablit vos modifications.
revert-confirm = Abandonner et recharger
revert-done = { $name } a été rechargé depuis le disque.
status-saved-all = { $count ->
    [0] Rien à enregistrer.
    [one] { $count } fichier enregistré.
    [many] { $count } de fichiers enregistrés.
   *[other] { $count } fichiers enregistrés.
    }
edit-toggle-comment = Basculer le commentaire de ligne
edit-complete-word = Compléter le mot
menu-bookmarks = Signets
edit-toggle-bookmark = Basculer le signet
edit-next-bookmark = Signet suivant
edit-prev-bookmark = Signet précédent
edit-go-to-bookmark = Aller au signet…
edit-clear-bookmarks = Effacer les signets
bookmark-added = Signet ajouté à la ligne { $line }.
bookmark-removed = Signet retiré de la ligne { $line }.
bookmark-wrapped-first = Retour au premier signet.
bookmark-wrapped-last = Retour au dernier signet.
bookmark-none = Ce document n’a pas de signets.
bookmark-cleared = Signets effacés.
bookmark-hint = Saisissez pour filtrer les signets
bookmark-line = Ligne { $line }
menu-markdown = Markdown
edit-md-bold = Gras
edit-md-italic = Italique
edit-md-code = Code en ligne
edit-md-link = Lien
edit-md-heading = Titre
edit-md-bullet = Liste à puces
edit-md-numbered = Liste numérotée
edit-md-task = Liste de tâches
edit-md-quote = Citation
md-heading-level = Titre de niveau { $level }.
md-heading-removed = Titre retiré.
edit-indent = Mettre les lignes en retrait
edit-outdent = Retirer le retrait des lignes
comment-unsupported = Ce type de fichier n’a pas de commentaires de ligne.
completion-list = Suggestions
completion-count = { $count ->
    [one] Une suggestion
    [many] { $count } suggestions
   *[other] { $count } suggestions
    }
completion-none = Aucune suggestion
tab-close-others = Fermer les autres onglets
tab-close-all = Fermer tous les onglets
file-copy-path = Copier le chemin du fichier
file-reveal-macos = Afficher dans le Finder
file-reveal-windows = Afficher dans l’Explorateur de fichiers
file-reveal-other = Afficher dans le gestionnaire de fichiers
status-path-copied = Chemin du fichier copié.
tabs-kept-unsaved = { $count ->
    [one] 1 onglet avec des modifications non enregistrées est resté ouvert.
    [many] { $count } onglets avec des modifications non enregistrées sont restés ouverts.
   *[other] { $count } onglets avec des modifications non enregistrées sont restés ouverts.
    }
status-indent-tabs = Tabulations
status-indent-spaces = Espaces: { $count }
find-searching = Recherche en cours…
compare-ignore-whitespace = Ignorer les espaces
tools-compare-file = Comparer avec un fichier…
compare-file-failed = Impossible de comparer avec { $name } : { $reason }
cli-help =
    Utilisation :
      text3 [FICHIER…]               ouvrir des fichiers
      text3 FICHIER:12:5             ouvrir un fichier à une ligne et une colonne
      text3 --wait FICHIER           attendre la fermeture des fichiers
      text3 -                        ouvrir la sortie d’un autre programme
      text3 --diff GAUCHE DROITE     comparer deux fichiers côte à côte
      text3 --version                afficher la version
      text3 --help                   afficher cette aide
    Utilisez -- avant les noms de fichiers qui commencent par un tiret.
input-too-large = L’entrée dépasse { $size } Mo et n’a pas été ouverte.
input-unreadable = L’entrée n’a pas pu être lue comme du texte UTF-8 ou UTF-16.
cli-unknown-option = Option inconnue { $option }.
cli-diff-needs-two = --diff nécessite deux fichiers : text3 --diff GAUCHE DROITE
window-move-tab-left = Déplacer l’onglet vers la gauche
window-move-tab-right = Déplacer l’onglet vers la droite
edit-skip-occurrence = Passer à l’occurrence suivante
edit-select-all-occurrences = Sélectionner toutes les occurrences
too-many-cursors = Il faudrait plus de 10 000 curseurs. Rien n’a été sélectionné.
no-word-at-cursor = Aucun mot au niveau du curseur.
edit-insert-at-cursors = Insérer du texte ou des nombres…
insert-at-cursors-hint = Texte, ou nombres comme 1, 10+5, 001, 0x0A
insert-at-cursors-empty = Saisissez du texte, ou un nombre de départ avec un +pas ou -pas facultatif. Commencez par une apostrophe pour insérer un nombre comme texte.
insert-at-cursors-numbers = Insère { $values } à { $count ->
        [one] 1 curseur
       *[other] { $count } curseurs
    }
insert-at-cursors-text = Insère « { $text } » à { $count ->
        [one] 1 curseur
       *[other] { $count } curseurs
    }
insert-at-cursors-below-zero = La suite passe sous 0 au curseur { $n }. Utilisez un pas plus petit.
insert-at-cursors-too-large = La suite devient trop grande au curseur { $n }. Utilisez un départ ou un pas plus petit.
insert-at-cursors-nothing = Rien n’a été inséré.
tools-play-macro-times = Exécuter la macro plusieurs fois…
macro-times-hint = Nombre de fois
macro-times-note = De 1 à { $max }
macro-times-invalid = Saisissez un nombre de 1 à { $max }.
view-outline = Plan
view-distraction-free = Mode sans distraction
focus-mode-on = Mode sans distraction. Appuyez sur Échap pour quitter.
focus-mode-off = Mode sans distraction désactivé
view-log-follow = Suivre le journal
view-compare-ignore-whitespace = Ignorer les espaces dans la comparaison
outline-empty = Aucun titre dans ce document.
outline-close = Fermer le plan
folder-replace-placeholder = Remplacer par
folder-replace-name = Remplacer dans le dossier par
folder-replace-run = Remplacer dans les fichiers…
replace-files-title = Remplacer { $count ->
    [one] { $count } occurrence
    [many] { $count } occurrences
   *[other] { $count } occurrences
    } dans { $files ->
    [one] { $files } fichier
    [many] { $files } fichiers
   *[other] { $files } fichiers
    } ?
replace-files-body = Les fichiers ouverts dans un onglet y sont modifiés et la modification peut être annulée ; enregistrez-les vous-même. Les autres fichiers sont enregistrés maintenant et leur contenu précédent est conservé dans l’historique local s’il est activé. Un fichier modifié sur le disque entre-temps est ignoré.
replace-files-confirm = { $files ->
    [one] Remplacer dans { $files } fichier
   *[other] Remplacer dans { $files } fichiers
}
replace-files-no-history = L’historique local est désactivé : les fichiers enregistrés maintenant ne pourront pas être restaurés.
replace-files-done = { $count ->
    [one] { $count } occurrence remplacée
    [many] { $count } occurrences remplacées
   *[other] { $count } occurrences remplacées
    } dans { $files ->
    [one] { $files } fichier
    [many] { $files } fichiers
   *[other] { $files } fichiers
    } (ouverts dans des onglets : { $open }, non enregistrés).
replace-files-failed = { $failed ->
    [one] { $failed } fichier n’a pas été modifié :
    [many] { $failed } fichiers n’ont pas été modifiés ; premier :
   *[other] { $failed } fichiers n’ont pas été modifiés ; premier :
    } { $first }
image-outside = Cette image se trouve hors du dossier du document.
image-allow = Afficher les images de ce dossier
cli-help-integration =
    Intégration au gestionnaire de fichiers (utilisateur actuel uniquement) :
      text3 --register            ajouter Text³ à « Ouvrir avec » (Linux, Windows)
      text3 --unregister          le retirer
      text3 --default-apps[=plain,markdown,code,data,web]
                                  faire de Text³ l’application par défaut pour ces fichiers
cli-registered = Text³ a été ajouté à « Ouvrir avec ». { $place }
cli-unregistered = Text³ a été retiré de « Ouvrir avec ».
cli-register-failed = Impossible de modifier l’intégration au gestionnaire de fichiers : { $reason }
cli-register-macos = Sous macOS, aucun enregistrement n’est nécessaire : dès que Text³.app se trouve dans le dossier Applications, le Finder le propose dans « Ouvrir avec ».
cli-register-store-windows = La version Microsoft Store ne nécessite aucun enregistrement : Windows propose Text³ dans « Ouvrir avec », et vous choisissez les applications par défaut dans Paramètres › Applications › Applications par défaut.
cli-default-apps-set = Text³ ouvre désormais ces types de fichiers : { $types }
cli-default-apps-unknown = Groupe de types de fichiers inconnu : { $group }. Groupes connus : plain, markdown, code, data, web.
setup-title = Configurer Text³
default-apps-title = Ouvrir les fichiers avec Text³
default-apps-body = Text³ peut être l’application qui ouvre ces fichiers lorsque vous double-cliquez dessus. Vous pourrez modifier ce choix dans Réglages › Général.
default-apps-body-windows = Sous Windows, vous choisissez vous-même les applications par défaut : Text³ ouvre Paramètres › Applications par défaut, où vous choisissez Text³ pour chaque type de fichier.
default-apps-unavailable = Cette copie de Text³ ne peut pas modifier les applications par défaut : c’est une copie portable, ou sous macOS elle n’a pas été lancée depuis Text³.app.
# Do not translate xdg-mime and xdg-utils (program and package names).
default-apps-unavailable-xdg = Text³ ne peut pas modifier les applications par défaut : le programme xdg-mime est absent. Installez le paquet xdg-utils, puis rouvrez cette fenêtre.
default-apps-stopped = La tâche en arrière-plan s’est arrêtée.
default-apps-plain = Texte et journaux
default-apps-markdown = Markdown
default-apps-code = Code source et scripts
default-apps-data = Données et configuration
default-apps-web = Pages web et styles
default-apps-is-default = déjà Text³
default-apps-apply = Faire de Text³ l’application par défaut
default-apps-open-settings = Ouvrir les paramètres Windows
default-apps-not-now = Pas maintenant
default-apps-close = Fermer
window-close = Fermer
default-apps-done = Text³ ouvre désormais les types de fichiers choisis.
default-apps-settings-opened = Les paramètres Windows sont ouverts : choisissez Text³ pour les types de fichiers qu’il doit ouvrir.
default-apps-failed = Les applications par défaut n’ont pas pu être modifiées : { $reason }
settings-default-apps = Applications par défaut
settings-default-apps-button = Choisir les types de fichiers…
settings-tab-general = Général
settings-tab-editor = Éditeur
settings-tab-appearance = Apparence
settings-shortcut-search = Rechercher des commandes ou des touches
settings-font = Police
settings-font-default = Police à chasse fixe intégrée
settings-font-filter = Filtrer les polices
settings-font-none = Aucune police correspondante
settings-font-count = { $count ->
    [one] 1 police
   *[other] { $count } polices
    }
settings-font-loading = Recherche des polices installées…
settings-font-missing = La police { $font } est introuvable ; la police intégrée est utilisée.
language-auto = Détecter automatiquement
language-choose = Choisir le langage de syntaxe de cet onglet
tools-xml-format = Formater le XML
tools-save-macro = Enregistrer la macro sous un nom…
tools-play-saved-macro = Exécuter une macro enregistrée…
tools-delete-saved-macro = Supprimer une macro enregistrée…
macro-save-hint = Nom de la macro
macro-save-note = Une macro enregistrée portant le même nom est remplacée.
macro-save-empty = Rien à enregistrer : enregistrez d’abord une macro.
macro-saved = Macro enregistrée : { $name }
macro-deleted = Macro supprimée : { $name }
macro-name-invalid = Saisissez un nom de 1 à { $max } caractères sur une seule ligne.
macro-save-too-large = Cette macro est trop longue pour être enregistrée.
macro-save-full = Au plus { $max } macros peuvent être enregistrées. Supprimez-en une d’abord.
macro-save-failed = Impossible d’enregistrer les macros : { $error }
macro-saved-hint = Tapez pour filtrer les macros enregistrées
macro-saved-none = Aucune macro enregistrée pour le moment.
settings-shortcut-import-npp = Importer depuis Notepad++…
settings-shortcut-import-npp-hint = Choisissez un fichier shortcuts.xml de Notepad++. Sous Windows, il se trouve dans %AppData%\Notepad++\shortcuts.xml.
settings-shortcut-import-npp-done = Importés depuis Notepad++ : { $imported }. Ignorés : { $skipped }. Conflits restants : { $conflicts }.
settings-shortcut-import-npp-failed = Impossible d’importer { $name } : { $reason }
settings-shortcut-import-npp-too-large = Le fichier dépasse 1 Mio.
settings-shortcut-import-npp-invalid = Le fichier n’est pas un shortcuts.xml valide de Notepad++.
view-split-right = Fractionner à droite
view-split-down = Fractionner vers le bas
view-close-pane = Fermer le volet
view-focus-next-pane = Volet suivant
view-focus-prev-pane = Volet précédent
view-focus-next-region = Zone suivante
view-focus-prev-region = Zone précédente
status-pane-limit = Nombre maximal de volets atteint ({ $max } au plus).
a11y-csv-grid = Tableau CSV
a11y-log-lines = Lignes du journal
a11y-grid-cell = Ligne { $row }, colonne { $column } : { $name }
a11y-grid-cell-plain = Ligne { $row }, colonne { $column }
a11y-grid-column-header = En-tête de la colonne { $column }
a11y-grid-row-header = Ligne { $row }
a11y-edit-field = Modification : { $item }
a11y-json-tree = Arbre JSON
a11y-xml-tree = Arbre XML
a11y-yaml-tree = Arbre YAML
a11y-tree-item = Niveau { $level }
a11y-tree-item-expanded = Niveau { $level }, développé
a11y-tree-item-collapsed = Niveau { $level }, réduit
a11y-tree-object = Objet, entrées : { $count }
a11y-tree-list = Liste, éléments : { $count }
a11y-tree-element = Élément { $name }
a11y-tree-attribute = Attribut { $name }
a11y-tree-text = Texte
a11y-pane = Volet { $pane } sur { $count } : { $name }
a11y-pane-active = Volet { $pane } sur { $count } : { $name }, actif
a11y-pane-editor = Éditeur de texte, volet { $pane } sur { $count } : { $name }
a11y-mermaid-flowchart = Organigramme. Nœuds : { $nodes }, liens : { $links }.
a11y-mermaid-sequence = Diagramme de séquence. Participants : { $participants }, messages : { $messages }.
a11y-mermaid-state = Diagramme d’états. États : { $states }, transitions : { $transitions }.
a11y-mermaid-class = Diagramme de classes. Classes : { $classes }, relations : { $relations }.
a11y-mermaid-er = Diagramme entité-association. Entités : { $entities }, associations : { $relations }.
a11y-mermaid-gantt = Diagramme de Gantt, { $title }. Sections : { $sections }, tâches : { $tasks }, du { $start } au { $end }.
a11y-mermaid-gantt-untitled = Diagramme de Gantt. Sections : { $sections }, tâches : { $tasks }, du { $start } au { $end }.
preview-mermaid-gantt-excludes = Les jours exclus sont ignorés ; les durées comptent les jours calendaires.
a11y-mermaid-pie = Diagramme circulaire, { $title }. { $list }.
a11y-mermaid-pie-untitled = Diagramme circulaire. { $list }.
a11y-mermaid-journey = Parcours utilisateur, { $title }. Sections : { $sections }, tâches : { $tasks }.
a11y-mermaid-journey-untitled = Parcours utilisateur. Sections : { $sections }, tâches : { $tasks }.
preview-mermaid-journey-score = { $score }/5
a11y-mermaid-timeline = Frise chronologique, { $title }. Périodes : { $periods }, événements : { $events }.
a11y-mermaid-timeline-untitled = Frise chronologique. Périodes : { $periods }, événements : { $events }.
a11y-mermaid-mindmap = Carte mentale, { $root }. Idées : { $ideas }.
a11y-mermaid-quadrant = Graphique en quadrants, { $title }. Points : { $list }.
a11y-mermaid-quadrant-untitled = Graphique en quadrants. Points : { $list }.
preview-mermaid-pie-ignored = Les parts de valeur nulle ou négative ne sont pas affichées.
a11y-task-empty = Tâche vide
a11y-shortcut-change = Modifier le raccourci de { $command }
a11y-shortcut-change-current = Modifier le raccourci de { $command }, actuellement { $keys }
a11y-shortcut-reset = Réinitialiser le raccourci de { $command }
status-line-ending-choose = Changer les fins de ligne de ce fichier
status-encoding-choose = Rouvrir ou enregistrer avec un autre encodage
status-indent-choose = Modifier l’indentation de ce fichier
status-position-choose = Aller à la ligne
a11y-settings-sections = Sections des paramètres
a11y-tab-strip = Fichiers ouverts
a11y-tab-unsaved = { $name }, modifications non enregistrées
a11y-tab-log = { $name }, visionneuse de journal, lecture seule
a11y-tab-compare = { $left } comparé à { $right }
migration-copied = Les réglages et données d’une version précédente ont été copiés dans Text³. Les anciens dossiers n’ont pas été modifiés.

# Character and word count (status bar)
# How one thousand is written with digit grouping: the characters between
# 1 and 000 separate groups of three digits.
number-thousand = 1{ "\u00A0" }000
count-status = Caractères: { $chars } · Mots: { $words }
count-status-selection = Caractères: { $chars } sur { $total-chars } · Mots: { $words } sur { $total-words }
count-choose = Nombre de caractères, de mots, de lignes et d’octets
count-a11y-pending = Caractères et mots : pas encore comptés. Ouvrez pour les compter.
count-heading-selection = Sélection
count-heading-document = Document
count-characters = Caractères
count-characters-no-spaces = Caractères (sans espaces)
count-words = Mots
count-lines = Lignes
count-bytes = Octets ({ $encoding })
count-unencodable = Certains caractères ne peuvent pas être enregistrés en { $encoding }.
count-counting = Comptage…
settings-show-counts = Afficher le nombre de caractères et de mots dans la barre d’état
view-folder-sidebar = Barre latérale de dossier
file-open-folder = Ouvrir un dossier…
view-reveal-in-sidebar = Afficher le fichier actif dans la barre latérale
sidebar-refresh = Actualiser
sidebar-close = Fermer la barre latérale de dossier
sidebar-name = Barre latérale de dossier : { $folder }
sidebar-name-empty = Barre latérale de dossier
sidebar-empty-title = Aucun dossier ouvert
sidebar-empty-body = Ouvrez un dossier pour voir ses fichiers ici.
sidebar-loading = Chargement…
sidebar-more = { $count ->
    [one] … et 1 autre
   *[other] … et { $count } autres
    }
sidebar-failed = Impossible de lire ce dossier : { $reason }
sidebar-open = Ouvrir
sidebar-open-other-pane = Ouvrir dans l’autre volet
sidebar-new-file = Nouveau fichier
sidebar-new-folder = Nouveau dossier
sidebar-rename = Renommer
sidebar-trash = Mettre à la corbeille
sidebar-name-field = Nom
sidebar-trashed = { $name } mis à la { $bin }
sidebar-bin-macos = corbeille
sidebar-bin-windows = corbeille
sidebar-bin-other = corbeille
sidebar-trash-title = Mettre { $name } à la { $bin } ?
sidebar-trash-body = Éléments à l’intérieur : { $count }. Vous pouvez le restaurer depuis la { $bin }.
sidebar-err-exists = { $name } existe déjà ici.
sidebar-err-invalid = Un nom ne peut pas être vide ni contenir \ : * ? { "\"" } < > |.
sidebar-err-outside = Cet emplacement est en dehors du dossier ouvert.
sidebar-err-rename = Impossible de renommer { $name } : { $reason }. Rien n’a été modifié.
sidebar-err-create = Impossible de créer { $name } : { $reason }. Rien n’a été modifié.
sidebar-err-trash = Impossible de mettre { $name } à la { $bin } : { $reason }. Il n’a pas été supprimé.
sidebar-renamed = Renommé : { $name }
sidebar-created = Créé : { $name }
file-rename = Renommer le fichier
goto-anything-no-folder = Enregistrez le fichier ou ouvrez un dossier pour lister ses fichiers.

language-open-folder = Ouvrir le dossier des définitions de langages
language-folder-failed = Impossible d’ouvrir le dossier des définitions de langages : { $reason }
language-loaded = Langage « { $name } » chargé.
language-error-line = { $file }, ligne { $line } : { $reason }
language-error-format = clé = valeur attendu
language-error-key = clé inconnue « { $key } »
language-error-value = « { $key } » a une valeur non autorisée
language-error-limit = « { $key } » a plus de { $max } entrées
language-error-name = { $file } : le nom manque ou est déjà utilisé par un autre langage
language-error-size = { $file } dépasse { $max } Ko
language-error-read = Impossible de lire { $file } : { $reason }
language-error-encoding = { $file } n’est pas du texte UTF-8
language-error-too-many = { $file } n’a pas été lu : seuls les { $max } premiers fichiers de langage sont lus
language-error-skipped = { $error }. Ce fichier n’a pas été chargé ; les autres langages fonctionnent toujours. Corrigez-le et enregistrez-le à nouveau.

language-pick-hint = Tapez pour filtrer les langages de syntaxe
theme-error-line = { $file }, ligne { $line } : { $reason }
theme-error-format = clé = valeur attendu
theme-error-key = clé inconnue « { $key } »
theme-error-color = « { $key } » n’est pas une couleur #RRGGBB
theme-error-style = « { $key } » ne peut être suivi, après la couleur, que de bold, italic ou underline
theme-error-name = { $file } : le nom manque
theme-error-size = { $file } dépasse { $max } Ko
theme-error-encoding = { $file } n’est pas du texte UTF-8
theme-error-read = Impossible de lire { $file } : { $reason }
theme-error-too-many = { $file } n’a pas été lu : seuls les { $max } premiers fichiers de thème sont lus
theme-error-kept = { $error }. Le thème garde son apparence actuelle ; corrigez le fichier et enregistrez-le à nouveau.
theme-file-missing = Le fichier du thème est absent ou vide. Le thème garde son apparence actuelle ; restaurez le fichier et enregistrez-le.
theme-contrast-low = Contraste faible : « { $key } » sur « { $background } » est de { $ratio }:1. Au moins { $needed }:1 est recommandé.

file-print = Imprimer…
file-export-pdf = Exporter en PDF…
print-line-numbers = Numéros de ligne
print-syntax-colors = Couleurs de syntaxe
print-header-footer = En-tête et pied de page
print-range = Texte à imprimer
print-range-all = Tout le texte
print-range-selection = Sélection
print-markdown-label = Markdown :
print-markdown = Markdown
print-markdown-source = Source
print-markdown-preview = Aperçu
print-page-of = Page { $page } sur { $pages }
print-preparing = Préparation de { $name } pour l’impression
print-failed = { $name } n’a pas été imprimé. Votre texte n’a pas changé.
print-quit-waiting = Text³ se fermera quand { $name } aura été envoyé à l’imprimante. Quittez à nouveau pour fermer maintenant.
print-quit-waiting-export = Text³ se fermera quand { $pdf } aura été enregistré. Quittez à nouveau pour fermer maintenant sans lui.
pdf-export-title = Exporter en PDF
pdf-export-button = Exporter
pdf-export-selection = Sélection uniquement
pdf-exporting = Export de { $pdf }. Appuyez sur Échap pour arrêter.
pdf-exported = { $pdf } exporté
pdf-export-failed = { $pdf } n’a pas été enregistré : { $reason }. Votre texte est inchangé. Choisissez un autre emplacement et réessayez.
pdf-export-tab-closed = { $pdf } n’a pas été exporté : son onglet a été fermé.
pdf-reason-denied = vous ne pouvez pas enregistrer dans ce dossier
pdf-reason-full = le disque est plein
pdf-reason-no-printer = l’imprimante « Microsoft Print to PDF » est désactivée dans les fonctionnalités de Windows ou n’est pas installée
pdf-reason-printer = l’imprimante « Microsoft Print to PDF » a signalé un problème avec la tâche
pdf-reason-other = le système n’a pas pu écrire le PDF
pdf-reason-open = ce fichier est ouvert dans Text³
pdf-export-in-use = { $pdf } est utilisé par une autre app et n’a donc pas été remplacé. Le nouveau PDF est { $kept }.
pdf-export-appeared = Un fichier nommé { $pdf } est apparu pendant l’exportation et n’a donc pas été remplacé. Le nouveau PDF est { $kept }.
goto-anything-moved = Ce raccourci imprime désormais. Aller à n’importe quoi est { $shortcut }.
macos-local-network-usage = Permet à la fenêtre d’impression de trouver les imprimantes de votre réseau local. Text³ ne s’en sert pour rien d’autre.

# Toolbar (#548)
view-toolbar = Barre d’outils
menu-show = Afficher
settings-tab-toolbar = Barre d’outils
settings-toolbar-show = Afficher la barre d’outils
settings-toolbar-items = Éléments de la barre d’outils
settings-toolbar-move-up = Monter
settings-toolbar-move-down = Descendre
settings-toolbar-remove = Supprimer
settings-toolbar-add-command = Ajouter une commande…
settings-toolbar-add-separator = Ajouter un séparateur
settings-toolbar-reset = Rétablir par défaut
settings-toolbar-hint = Les commandes sont ajoutées après l’élément sélectionné. Faites glisser les éléments pour les réorganiser.
settings-toolbar-separator = Séparateur
settings-toolbar-empty = La barre d’outils ne contient aucun élément. Ajoutez une commande ou rétablissez la valeur par défaut.
settings-toolbar-moved = { $command }, position { $position } sur { $count }
toolbar-customize = Personnaliser la barre d’outils…
toolbar-hide = Masquer la barre d’outils
toolbar-remove-item = Retirer de la barre d’outils
toolbar-more = Autres commandes de la barre d’outils
a11y-toolbar = Barre d’outils
palette-add-to-toolbar = Choisissez une commande à ajouter à la barre d’outils
palette-on-toolbar = Dans la barre d’outils

# Toolbar appearance (#780)
toolbar-display = Afficher
toolbar-icons-only = Icônes seules
toolbar-icons-text = Icônes et texte
toolbar-text-only = Texte seul
toolbar-icon-size = Taille des icônes
toolbar-icon-small = Petite
toolbar-icon-large = Grande
toolbar-change-icon = Changer l’icône…
toolbar-reset-icon = Rétablir l’icône

# Change marks against the committed version (#466)
tools-compare-committed = Comparer avec la version validée
compare-committed-label = Version validée
edit-next-change = Modification suivante
edit-prev-change = Modification précédente
edit-stage-change = Indexer la modification
edit-discard-change = Annuler la modification
change-staged = Modification { $index } sur { $total } indexée.
change-staged-unsaved = Modification { $index } sur { $total } indexée depuis le texte de l’éditeur (pas encore enregistré).
change-discarded = Modification { $index } sur { $total } annulée.
change-already-staged = La modification { $index } est déjà indexée.
change-none-here = Il n’y a aucune modification au niveau du curseur.
change-err-no-git = Git est introuvable. Rien n’a été modifié.
change-err-locked = Git est occupé par une autre opération (index.lock). Réessayez dans un instant.
change-err-conflict = Ce fichier contient des conflits de fusion. Résolvez-les d’abord.
change-err-failed = Impossible d’indexer la modification : { $reason }. Votre texte est inchangé.
change-err-encoding = Seuls les fichiers UTF-8 peuvent être indexés. Rien n’a été modifié.
settings-change-marks = Marquer les lignes modifiées dans la marge
change-added = Modification { $index } sur { $total }, { $count ->
    [1] ligne { $first }
   *[other] lignes { $first } à { $last }
    }, ajoutée
change-changed = Modification { $index } sur { $total }, { $count ->
    [1] ligne { $first }
   *[other] lignes { $first } à { $last }
    }, modifiée
change-deleted = Modification { $index } sur { $total }, suppression avant la ligne { $line }
change-deleted-end = Modification { $index } sur { $total }, suppression à la fin
change-none = Aucune modification depuis la dernière validation.
change-not-committed = Ce fichier n’a pas de version validée.
change-too-large = Fichier trop volumineux pour les marques de modification.
compare-committed-unavailable = Impossible de démarrer la lecture de la version validée.
change-tip-added = Ligne ajoutée
change-tip-changed = Ligne modifiée
change-tip-deleted = Lignes supprimées au-dessus
settings-keymode = Mode des touches
settings-keymode-standard = Standard
settings-keymode-vim = Vim
view-vim-mode = Touches Vim
vim-mode-normal = NORMAL
vim-mode-insert = INSERTION
vim-mode-visual = VISUEL
vim-mode-visual-line = VISUEL LIGNE
vim-announce-normal = Mode normal
vim-announce-insert = Mode insertion
vim-announce-visual = Mode visuel
vim-announce-visual-line = Mode visuel ligne
vim-too-large = Ce nombre produirait trop de texte. Rien n'a été modifié.
vim-label-search = Rechercher
vim-label-search-back = Rechercher en arrière
vim-label-command = Ligne de commande
vim-not-found = Motif introuvable : { $pattern }
vim-no-search = Aucune recherche précédente
vim-not-a-command = Pas une commande Text³ : { $text }
vim-press-esc = Rien n'a été modifié. Appuyez sur Échap pour continuer.
vim-macro-not-kept = La macro { $name } n’a pas été enregistrée : la souris, les menus et les recherches ne peuvent pas être rejoués.
vim-macro-none-yet = Il n’y a pas de macro à répéter.
vim-macro-missing = Il n’y a pas de macro { $name }.
vim-macro-ended = La macro a été arrêtée : elle durait trop longtemps ou produisait trop de texte. Annuler revient sur tout.

# Extension packages, data only (#942). A package is a folder in the
# extensions folder; “package” and “extension” mean that, not a software
# update or a spelling dictionary.
extensions-open-folder = Ouvrir le dossier des extensions
extensions-folder-failed = Le dossier des extensions n’a pas pu être ouvert : { $reason }
menu-extensions = Extensions
extensions-install-folder = Installer une extension depuis un dossier…
extensions-install-file = Installer une extension depuis un fichier…
extensions-file-filter = Archive d’extension
extensions-manage = Gérer les extensions…
extensions-use = Utiliser les extensions
extensions-none = Aucune extension installée.
extension-not-loaded = Non chargé : { $reason }
extension-remove = Supprimer…
extension-remove-name = Supprimer « { $name } »…
extension-install-title = Installer « { $name } » ?
extension-replace-title = Remplacer « { $name } » ?
extension-install-version = Version { $version }
extension-install-author = Auteur : { $author }
extension-install-description = Description : { $description }
extension-install-contents = Langages : { $languages }, thèmes : { $themes }, recettes : { $recipes }
extension-install-data-only = Elle ne contient que des données. Aucun code n’est exécuté.
extension-install-commands = Commandes : { $names }
extension-command-name = « { $name } »
extension-code-unavailable = Cette version de Text³ n’exécute pas le code des extensions : les commandes de celle-ci ne sont pas disponibles.
extension-install-hash = SHA-256
extension-replace-installed = Installée : version { $version }
extension-replace-new = Nouvelle : version { $version }
extension-replace-note = Les fichiers installés sont supprimés.
extension-replace-unreadable = La version installée est illisible.
extension-install-confirm = Installer
extension-replace-confirm = Remplacer
extension-installed = Extension installée : { $name }
extension-preparing = Vérification de l’extension…
extension-same = Cette extension est déjà installée.
extension-install-failed = Non installée : { $reason }. Rien n’a été modifié.
extension-error-archive = l’archive est endommagée ou illisible
extension-error-entry = « { $file } » a un chemin non autorisé
extension-error-duplicate = « { $file } » apparaît deux fois
extension-error-archive-size = l’archive contient trop de données une fois décompressée
extension-error-write = impossible d’écrire les fichiers
extension-error-changed = l’extension installée a changé après l’affichage de la boîte de dialogue
extension-error-read = impossible de lire les fichiers
extension-what-mb = Mo
extension-error-package = { $package } : { $reason }
extension-error-manifest = package.toml est absent ou invalide
extension-error-id = le nom du dossier ne peut utiliser que a-z, 0-9 et « - », 32 caractères au plus
extension-error-file-id = le nom du fichier ne peut utiliser que a-z, 0-9 et « - », 32 caractères au plus
extension-error-limit = plus de { $max } { $what }
extension-what-packages = paquets
extension-what-files = fichiers
extension-error-link = « { $file } » est un lien ; les liens ne sont pas suivis
extension-error-recipe = { $file } n’est pas du texte UTF-8 de { $max } Ko au plus
extension-error-module = { $file } est absent ou dépasse { $max } Mo
extension-error-wasm = { $file } n’est pas un module WebAssembly
extension-error-api = package.toml demande une « api » que cette version de Text³ n’a pas
extension-error-commands = les commandes exigent « api = 1 », des clés « command.1 » à « command.16 » avec chacune un nom de 1 à 40 caractères sans guillemets, et le fichier { $file }
extension-error-clash = « { $name } » est déjà utilisé ; celui-ci n’a pas été chargé
extension-error-claimed = « { $name } » utilise des types de fichier qu’un langage intégré gère déjà ; celui-ci n’a pas été chargé
extension-error-more = et { $count } autres problèmes
tools-run-extension-command = Exécuter une commande d’extension…
extension-command-entry = Extension « { $package } » : { $command }
extension-command-hint = Choisir une commande d’extension
extension-command-none = Aucune commande d’extension. Installez une extension qui en a.
extension-command-done = { $name } : terminé.
extension-command-failed = { $name } n’a pas été exécutée : { $reason }. Votre texte n’a pas été modifié.
extension-command-message = { $name } n’a rien modifié. Message de l’extension : { $message }
extension-command-stale = L’onglet ou le texte a changé pendant l’exécution de { $name }. Votre texte n’a pas été modifié.
extension-command-dialog = Une boîte de dialogue était ouverte à la fin de { $name }. Votre texte n’a pas été modifié.
extension-reason-limit = elle demande plus de temps ou de mémoire qu’une extension ne peut en utiliser
extension-reason-input = le texte dépasse { $max } Mo
extension-reason-result = son résultat est trop volumineux
extension-reason-code = son code n’a pas pu être exécuté
extension-reason-changed = ses fichiers ont changé ; choisissez-la de nouveau
extension-reason-encoding = ce fichier n’est pas en UTF-8
extension-reason-cancelled = elle a été annulée
extension-reason-gone = l’extension a été désactivée ou supprimée
extension-turned-off = L’extension « { $name } » a été désactivée après avoir atteint trois fois une limite. Vous pouvez la réactiver dans Réglages › Extensions.
extension-install-code = Elle contient du code : { $count ->
        [one] 1 commande de texte
       *[other] { $count } commandes de texte
    }. Le code ne reçoit que le texte sur lequel vous l’exécutez et quelques informations à son sujet (langage, fin de ligne, largeur de tabulation). Il n’a accès ni à vos fichiers ni au réseau.
extension-what-recipe-mb = Mo de fichiers de recettes

settings-icons = Icônes
settings-icons-default = Text³ (par défaut)
icon-pack-error-size = Le jeu d’icônes « { $name } » dépasse { $max } Ko ; les icônes intégrées sont utilisées
icon-pack-error-encoding = Le jeu d’icônes « { $name } » n’est pas du texte UTF-8 ; les icônes intégrées sont utilisées
icon-pack-error-read = Le jeu d’icônes « { $name } » n’a pas pu être lu : { $reason }
icon-pack-skipped = Jeu d’icônes « { $name } » : { $count } non utilisées, les icônes intégrées sont dessinées à la place. Premier problème à la ligne { $line } : { $reason }
icon-pack-why-syntax = non compris
icon-pack-why-range = un nombre est hors de -2 à 18 (rayon de cercle 0,1 à 10)
icon-pack-why-size = trop de segments ou de points
icon-pack-why-duplicate = l’icône est définie deux fois
icon-pack-why-many = seules les 200 premières icônes sont lues

# Recipes (#956)
menu-recipes = Recettes
tools-run-recipe = Exécuter une recette…
tools-open-recipes-folder = Ouvrir le dossier des recettes
recipe-palette-entry = Recette : { $name }
recipe-pick-hint = Choisissez une recette à exécuter
recipe-pick-none = Aucune recette pour l’instant. Placez des fichiers .t3recipe.json dans le dossier des recettes (Outils › Recettes › Ouvrir le dossier des recettes).
recipe-error-step-failed = L’étape { $n } ({ $action }) n’a pas pu s’exécuter : { $reason }. Votre texte n’a pas été modifié.
recipe-error-unknown-step = Cette recette utilise une action que Text³ ne connaît pas ({ $id }). Elle n’a pas été exécutée.
recipe-error-invalid = Ce fichier de recette n’est pas valide. Votre texte n’a pas été modifié.
recipe-cancelled = Recette annulée. Votre texte n’a pas été modifié.
recipe-done = Recette terminée. Étapes : { $count }. Annuler la rétablit.
recipe-stale = Le texte a changé pendant l’exécution de la recette. Votre texte n’a pas été modifié.
recipe-reason-too-large = le résultat dépasse 64 Mo
recipe-running = Exécution de { $name }…
recipe-preview-title = Aperçu : { $name }
recipe-preview-confirm = Appliquer la recette
recipe-folder-failed = Le dossier des recettes n’a pas pu être ouvert : { $reason }
recipe-loading = Recherche des recettes…
recipe-error-crashed = La recette s’est arrêtée de façon inattendue. Votre texte n’a pas été modifié.
recipe-example-tidy-lines = Nettoyer les lignes
recipe-example-unique-sorted = Lignes uniques triées
recipe-example-base64-json = Décoder le Base64 en JSON lisible
recipe-example-json-url = Minifier le JSON pour une URL
recipe-example-spaces-lf = Espaces et LF
recipe-example-label = { $name } (exemple)
tools-copy-example-recipe = Copier une recette d’exemple…
recipe-copy-hint = Choisissez un exemple à copier
recipe-copied = Copié dans vos recettes : { $name }
recipe-copy-failed = L’exemple n’a pas pu être copié : { $reason }
tools-save-recipe = Enregistrer les dernières actions en recette…
recipe-save-hint = Nom de la recette
recipe-save-note = Étapes : { $steps }. Une de vos recettes du même nom est remplacée.
recipe-save-empty = Rien à enregistrer. Utilisez d’abord une action du menu Outils, comme Trier les lignes.
recipe-save-too-long = Au plus { $max } actions peuvent être enregistrées. Rien n’a été enregistré.
recipe-save-full = Au plus { $max } recettes peuvent être enregistrées. Supprimez-en une d’abord.
recipe-saved = Recette enregistrée : { $name }
recipe-save-failed = La recette n’a pas pu être enregistrée : { $reason }
tools-new-recipe = Nouvelle recette…
tools-edit-recipe = Modifier une recette…
recipe-editor-title = Éditeur de recettes
recipe-edit-hint = Choisissez une recette à modifier
recipe-steps = Étapes
recipe-add-step = Ajouter une étape…
recipe-no-steps = Aucune étape pour l’instant. Ajoutez une étape.
recipe-step-remove-empty = Supprimer les lignes vides
recipe-step-reverse = Inverser l’ordre des lignes
recipe-name-taken = Une recette porte déjà ce nom.
settings-editor-example-recipes = Afficher les recettes d’exemple
save-cut-title = L’enregistrement de { $name } n’a pas abouti
save-cut-incomplete = Le fichier est peut-être incomplet.
save-cut-missing = Le fichier n’est plus sur le disque.
save-cut-unchecked = Text³ ne peut pas lire le fichier pour le moment, il est donc peut-être incomplet.
save-cut-kept = Text³ a conservé une copie du texte qu’il contenait avant cet enregistrement du { $date }.
save-cut-newer = Votre texte non enregistré, plus récent, est aussi restauré, dans l’onglet de ce fichier.
save-cut-stays = La copie est conservée jusqu’à ce que vous la supprimiez.
save-cut-bad-copy = Text³ ne peut pas lire la copie de l’ancien texte.
save-cut-open = Ouvrir l’ancien texte
save-cut-later = Plus tard
save-cut-delete = Supprimer l’ancien texte
save-cut-tab = { $name } (ancien texte)
save-cut-conflict-body = Le dernier enregistrement de ce fichier n’a pas abouti. Le remplacer écrasera son contenu actuel.
save-cut-delete-failed = Impossible de supprimer l’ancien texte : { $reason }
error-file-dialog-unavailable = Aucune boîte de dialogue de fichier trouvée. Installez xdg-desktop-portal-gtk ou zenity ; vos modifications restent ouvertes.
