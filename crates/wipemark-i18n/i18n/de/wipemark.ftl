### Wipemark — deutscher Katalog.
###
### Die Schlüssel stammen aus `en-US/wipemark.ftl`; dort steht auch, was
### beim Übersetzen zu beachten ist. Ein Schlüssel, den es dort nicht
### gibt, lässt die Testsuite scheitern.

-brand-name = Wipemark
-layer-a = Bereinigung
-layer-b = Umschreiben

## Fenster

window-title = { -brand-name }

## Die drei Bereiche

toolbar-import = Importieren…
toolbar-import-tooltip = Dateien oder Ordner auswählen. Sie kommen an wie beim Ablegen.
toolbar-import-choose = Importieren
toolbar-paste = Einfügen
toolbar-paste-text = Text einfügen
toolbar-paste-image = Bild einfügen
toolbar-paste-files = { $count ->
        [one] Datei einfügen
       *[other] { $count } Dateien einfügen
    }
toolbar-paste-items = { $count } Einträge einfügen
toolbar-paste-tooltip = Was in der Zwischenablage liegt, kommt an wie beim Ablegen. Ausgegraut, solange nichts darin ist, was dieses Fenster nehmen kann.
toolbar-help = Hilfe
toolbar-help-tooltip = Was dieses Fenster tut
toolbar-help-drop = Text, ein Bild oder Dateien irgendwo in diesem Fenster ablegen, mit Importieren auswählen – oder aus der Zwischenablage einfügen.
toolbar-help-preview = Den Zeiger auf einer Vorschau ruhen lassen, um sie größer zu sehen. Das Aktionen-Menü am Ende einer Zeile öffnet eine Datei mit der App, die das System nehmen würde.
toolbar-help-pending = „Bereinigen“ und „Umschreiben“ stehen in jeder Zeile und in ihrem Menü „Aktionen“; „Alles bereinigen“ und „Alle umschreiben“ nehmen jede nicht begonnene Zeile. Eine Bereinigung läuft sofort mit der { -layer-a }; eine Umschreibung wartet in der einen Umschreib-Warteschlange — der dieses Fensters, eines Agenten und der Kommandozeile — auf die Engine im Dienst, und „Alle umschreiben“ nennt zuerst den Preis. Ergebnisse kommen dorthin, wo die Seite „Aufbewahrung“ es sagt.
toolbar-help-elsewhere = Das Schnellreinigungs-Panel sitzt in der Menüleiste; die Einstellungen liegen hinter dem Zahnrad unten rechts.

## Mehr von GigLabo

products-button = Mehr von GigLabo
products-button-tooltip = Die anderen Apps und Werkzeuge von GigLabo, jeweils mit einem Link zur Website.
products-title = Mehr von GigLabo
products-intro = { -brand-name } ist eines der Dinge, die bei GigLabo entstehen, einem Studio für Software nach Maß, Web-Apps und KI. Das hier sind die anderen, die wir bauen und betreiben.
products-desktop = Desktop-Apps
products-ai = KI-Werkzeuge
products-web = Im Web
products-studio = Das Studio
products-close = Schließen

queue-column-preview = Vorschau
queue-column-id = ID
queue-column-keyword = Stichwort
queue-column-name = Name
queue-column-kind = Art
queue-column-format = Format
queue-column-size = Größe
queue-column-arrived = Angekommen
queue-column-actions = Aktionen
queue-empty-invite = Noch nichts hier. Text, ein Bild oder Dateien ablegen, Importieren drücken – oder aus der Zwischenablage einfügen.
queue-empty-release = Loslassen, und es sagt, was es ist.
drop-overlay-release = Zum Hinzufügen loslassen
queue-count = { $count ->
        [one] { $count } Eintrag
       *[other] { $count } Einträge
    }
queue-pending = Diese Liste bereinigt und schreibt um — eine Umschreibung nach der anderen, mit der Engine im Dienst, wer auch immer fragte: dieses Fenster, ein Agent oder die Kommandozeile, und eine Zeile sagt, wer. Fertige Zeilen bleiben, bis sie entfernt werden oder die Frist der Seite „Aufbewahrung“ abläuft.
queue-preview-pending = Wird gelesen…
queue-preview-cut = Die ersten { $count } Zeichen; der Rest wird hier nicht gezeigt.
queue-preview-kept = Eine Vorschau, die Wipemark behalten hat. Hinter dieser Zeile liegt keine Datei.
queue-actions = Aktionen
queue-action-open = Öffnen mit
queue-action-compare = Mit dem Ergebnis vergleichen
queue-copy = Kopieren
queue-filter-id = Nach ID suchen
queue-filter-keyword = Nach Stichwort suchen
queue-reset-filters = Filter zurücksetzen
queue-count-filtered = { $count } von { $total ->
        [one] { $total } Eintrag
       *[other] { $total } Einträgen
    }
queue-empty-filtered = Nichts passt zu diesen Filtern.
queue-sort-newest = Neueste zuerst
queue-sort-oldest = Älteste zuerst
queue-page-size = { $count } pro Seite
queue-page = Seite { $page } von { $pages }
queue-previous = Zurück
queue-next = Weiter

## Statuszeile

status-idle-no-engine = Bereit · keine Engine konfiguriert · nur { -layer-a }
status-engine-starting = Die Engine startet · { -layer-a } funktioniert schon
status-idle-here = Bereit · { $model } · nichts verlässt diesen Rechner
status-idle-away = Bereit · { $model } auf { $host } · das Dokument verließe diesen Rechner
status-local-loading = { $model } wird geladen · nichts verlässt diesen Rechner
status-local-loading-progress = { $model } wird geladen — { $percent } % · nichts verlässt diesen Rechner
status-local-loaded = { $model } geladen · { -brand-name } belegt { $ram } · nichts verlässt diesen Rechner
status-local-loaded-unmeasured = { $model } geladen · nichts verlässt diesen Rechner
status-local-failed = { $model } konnte nicht geladen werden: { $reason } · nur { -layer-a }
status-unload = Entladen
status-unload-tooltip = Den Speicher, den { $model } belegt, jetzt freigeben. Sonst ändert sich nichts: Das nächste Umschreiben lädt das Modell wieder.
status-unload-busy-rewrite = Ein Umschreiben verwendet das Modell. Es lässt sich entladen, sobald das Umschreiben endet.
status-unload-busy-check = Die Prüfung auf der Seite „Engine“ verwendet das Modell. Es lässt sich entladen, sobald die Prüfung endet.
status-unload-busy-template = Eine Prüfung oder Anpassung einer Vorlage auf der Seite „Umschreiben“ verwendet das Modell. Es lässt sich entladen, sobald sie endet.

## Einstellungen

settings-title = Einstellungen
settings-open = Einstellungen…
settings-appearance-title = Erscheinungsbild
settings-appearance-description = System folgt dem Schreibtisch, auch wenn er sich ändert, während { -brand-name } geöffnet ist.

settings-language-title = Sprache
settings-language-description = Jede Sprache steht unter ihrem eigenen Namen. System folgt dem Schreibtisch und wird beim Start von { -brand-name } aufgelöst.

settings-setup-title = Einrichtung
settings-setup-description = Der Rundgang, der sich beim ersten Start öffnet: wofür der Speicher dieses Rechners reicht, wer umschreibt, und das Modell oder die Adresse, die das braucht. Er ändert dieselben Zeilen wie die Seiten „Engine“ und „Modelle“ und sonst nichts.
settings-setup-run = Noch einmal durchgehen…
settings-setup-reset = Vergessen, dass er gezeigt wurde (Debug-Build)

## Einrichtung — der Rundgang.

setup-title = { -brand-name } einrichten
setup-skip = Überspringen
setup-back = Zurück
setup-next = Weiter
setup-finish = Fertig

setup-step-welcome = Willkommen
setup-step-machine = Dieser Rechner
setup-step-who = Wer umschreibt
setup-step-model = Das Modell
setup-step-endpoint = Die Adresse
setup-step-done = Fertig

setup-welcome-body = { -brand-name } entfernt KI-Herkunftsspuren aus Ihren eigenen Inhalten in zwei Schichten: { -layer-a }, die die unsichtbaren Zeichen entfernt und deterministisch ist, und { -layer-b }, das ein Sprachmodell um eine Umformulierung bittet. Beide laufen aus diesen Fenstern — „Bereinigen“ und „Umschreiben“ im Hauptfenster, „Bereinigen“ im Panel — sowie über die Kommandozeile und für einen Agenten über MCP. Diese Schritte klären, was das Umschreiben braucht: wer umschreibt, und was dafür nötig ist.
setup-welcome-again = Alles hier lässt sich später in den Einstellungen ändern, und dieser Rundgang lässt sich von deren Seite „Allgemein“ aus wiederholen.

setup-machine-reading = Lese diesen Rechner…
setup-machine-here = Dieser Rechner meldet { $total } MB Arbeitsspeicher und hat Platz für { $model }, das etwa { $ram } MB braucht. Das Umschreiben kann auf diesem Rechner bleiben, und das ist die Empfehlung.
setup-machine-tight = Dieser Rechner meldet { $total } MB Arbeitsspeicher und fasst { $model }, das etwa { $ram } MB braucht — mit wenig Rest für alles andere. Das Umschreiben hier zu behalten bleibt die Empfehlung; eine Adresse ist die Alternative.
setup-machine-away = Dieser Rechner meldet { $total } MB Arbeitsspeicher, und nichts aus dem Katalog passt: dem kleinsten Modell, { $model }, fehlen { $short } MB. Eine Adresse — ein Server anderswo — ist die Empfehlung, und das Dokument ginge dorthin.
setup-machine-unjudged = Der Speicher dieses Rechners ließ sich nicht lesen, also wird nichts daran gemessen und nichts empfohlen. Im nächsten Schritt geht beides; { $model } ist das kleinste Modell im Katalog.
setup-machine-nothing = Der Katalog liefert kein Modell zum Umschreiben, also ist eine Adresse der einzige Weg zu einem.
setup-machine-unified = Ein gemeinsamer Speicher, den sich das Modell mit allem anderen teilt, was gerade läuft.
setup-machine-vram = Grafikspeicher: { $vram } MB. Er entscheidet, wie schnell, nicht ob ein Modell läuft.
setup-machine-vram-unknown = Grafikspeicher: nicht gemessen. Er entscheidet, wie schnell, nicht ob ein Modell läuft, also wird seinetwegen nichts abgelehnt.

setup-who-body = Zwei Dinge können ein Dokument umschreiben, und sie unterscheiden sich in dem einen Punkt, der zählt: ob das Dokument diesen Rechner verlässt.
setup-who-machine-line = Das Dokument verlässt diesen Rechner nie. Braucht ein geladenes Modell.
setup-who-endpoint-line = Ein Server, den Sie benennen. Das Dokument wird dorthin geschickt — und eine entfernte Adresse braucht zudem „{ settings-engine-allow-remote-title }“ auf der Seite „Engine“, bevor irgendetwas geschickt wird.
setup-who-ordered = Erst den einen und dann den anderen zu fragen ist ebenfalls eine Wahl, auf der Seite „Engine“.

setup-model-body = Gewichte werden einmal geladen, vor dem Behalten gegen die Prüfsumme des Katalogs geprüft und bleiben im Datenordner von { -brand-name }, bis sie entfernt werden. Das erste Modell, das ankommt, wird zum Umschreiben gewählt.
setup-model-others = Der übrige Katalog steht auf der Seite „Modelle“.
setup-open-models = Seite „Modelle“ öffnen…

setup-endpoint-body = Anbieter, Adresse, Modellname und Schlüssel sind die Zeilen der Seite „Engine“, und dieser Schritt öffnet sie, statt sie zu wiederholen. Kommen Sie hierher zurück, und die Zeile unten sagt, was diese Zeilen ergeben.
setup-open-engine = Seite „Engine“ öffnen…

setup-done-body = Alles hier Gewählte steht auf den Seiten „Engine“ und „Modelle“, und dieser Rundgang unter Einstellungen › Allgemein.

settings-shortcut-panel-title = Tastenkürzel für das Panel
settings-shortcut-panel-description = Ruft das Panel über das, woran Sie gerade arbeiten, und schickt es wieder weg. Dieses kommt mit einem bereits gesetzten Kürzel: andere Tasten aufnehmen, um es zu ändern; Rücktaste löscht es dauerhaft, Escape lässt es, wie es war.

settings-shortcut-show-title = Tastenkürzel, das { -brand-name } nach vorn holt
settings-shortcut-show-description = Wirkt aus jeder Anwendung, solange { -brand-name } läuft — auch, während das Fenster hinter dem Menüleisten-Symbol verborgen ist. Ins Feld klicken und die Tasten drücken; eine Zusatztaste außer Umschalt ist nötig. Rücktaste löscht es, Escape lässt es, wie es war.

hotkey-placeholder = Zum Festlegen klicken
hotkey-recording = Tasten drücken…
hotkey-needs-modifier = Zusätzlich eine Zusatztaste außer Umschalt gedrückt halten.
hotkey-unrecordable = Diese Taste kann nicht Teil eines Tastenkürzels sein.
hotkey-taken = Wird bereits von „{ $action }“ verwendet.

hotkey-registered = Aktiv aus jeder Anwendung, solange { -brand-name } läuft.
hotkey-refused = Das System hat es nicht angenommen: { $reason }
hotkey-unavailable = Gespeichert, aber nicht aktiv: systemweite Tastenkürzel gibt es auf dieser Plattform noch nicht.
hotkey-unavailable-wayland = Gespeichert, aber nicht aktiv: In einer Wayland-Sitzung hört { -brand-name } kein Tastenkürzel, das in anderen Anwendungen gedrückt wird.
hotkey-gnome-name-panel = { -brand-name } — Panel
hotkey-gnome-name-show = { -brand-name } — nach vorn holen
hotkey-registered-gnome = In den Tastenkürzeln von GNOME eingetragen: wirkt aus jeder Anwendung und startet { -brand-name }, wenn es nicht läuft. Es bleibt dort, auch nachdem { -brand-name } beendet ist; entfernen lässt es sich unter Einstellungen › Tastatur › Eigene Tastenkürzel.
hotkey-taken-gnome = Nicht eingetragen: GNOME verwendet diese Tasten bereits für „{ $name }“ ({ $setting }). Andere Tasten aufnehmen oder diese unter Einstellungen › Tastatur freigeben.
hotkey-unavailable-gnome = Gespeichert, aber nicht aktiv: Dieses GNOME bietet keine eigenen Tastenkürzel, die { -brand-name } eintragen könnte.

## Bereiche der Seitenleiste

settings-section-general = Allgemein
settings-section-placement = Platzierung
settings-section-compare = Vergleich
settings-section-engine = Engine
settings-section-mcp = MCP
settings-section-retention = Aufbewahrung

## Platzierung der Fenster

## Das Panel — das Fenster, das man ruft.

panel-title = Schnelle Reinigung
panel-pending = Dieses Fenster bereinigt; umgeschrieben wird im Hauptfenster — „Umschreiben“ in einer Zeile dort, oder „Alle umschreiben“.
panel-dismiss = Escape schickt es wieder weg.

panel-help = Was hier möglich ist
panel-help-move = Ziehen Sie das Panel an einer beliebigen Stelle, um es zu verschieben.
panel-help-resize = Ziehen Sie an einer Kante oder Ecke, um die Größe zu ändern.
panel-help-dismiss = Escape schickt es weg; die Menüleiste und sein eigener Kurzbefehl holen es zurück.
panel-help-placement = Wo es aufgeht, wird pro Bildschirm gemerkt — in den Einstellungen unter „Platzierung“; und es von Hand zu verschieben sticht alles, was dort gewählt ist.

## Was auf dem Panel landet und was es sich als sein herausstellt.

panel-drop-invite = Text, ein Bild oder Dateien hierher ziehen.
panel-drop-release = Loslassen — dann steht hier, was es ist.
panel-drop-nothing = Bei diesem Ablegen kam nichts an, was sich lesen ließe.
panel-drop-more = … und { $count ->
        [one] ein weiteres
       *[other] { $count } weitere
    }

panel-drop-by-name = Nach dem Namen geurteilt — der Inhalt sagt weder das eine noch das andere.
panel-drop-mismatch = Der Name verspricht { $named }, der Inhalt ist { $found }.

panel-drop-result-beside = Das Ergebnis käme daneben, als { $name } — oder unter eigenem Namen, wenn dieser vergeben ist; die Datei selbst bliebe unberührt.
panel-drop-result-into-file = Das Ergebnis käme nach { $folder }; die Datei selbst bliebe unberührt.
panel-drop-result-into = Das Ergebnis käme nach { $folder }.
panel-drop-result-over = Das Ergebnis träte an seine Stelle, sobald das Original als { $name } beiseitegelegt wäre.
panel-drop-result-as-text = Das Ergebnis käme als Text zurück; keine Datei würde geschrieben.
panel-drop-each-file = Jede Datei darin würde behandelt wie eine abgelegte Datei.
panel-drop-kept-originals = Eine Kopie des Originals bliebe { $period } erhalten.
panel-drop-kept-results = Eine Kopie des Ergebnisses bliebe { $period } erhalten.
panel-drop-kept-both = Kopien des Originals und des Ergebnisses blieben { $period } erhalten.

kind-text = Text
kind-image = Bild
kind-document = Dokument
kind-archive = Archiv
kind-media = Ton oder Video
kind-data = Daten
kind-folder = Ordner
kind-unknown = Nicht erkannt

## Das Vergleichsfenster — das Ergebnis neben seinem Original.

compare-title = Vergleich · { $name }
compare-original = Original
compare-result = Ergebnis
compare-pending = Im Vergleichsfenster ist das Ergebnis das, was die Bereinigung aus dem Original macht, und jede Zeile, die abweicht, ist auf beiden Seiten markiert. Ein bearbeitetes Ergebnis wird dort gespeichert, wo das Ergebnis liegt — nie über dem Original.
compare-reading = Wird gelesen…
compare-same = Das Ergebnis ist das Original, Zeile für Zeile.
compare-changed = { $added ->
        [one] { $added } Zeile hinzugefügt
       *[other] { $added } Zeilen hinzugefügt
    }, { $removed ->
        [one] { $removed } Zeile entfernt
       *[other] { $removed } Zeilen entfernt
    }
compare-refused-not-text = Das ist kein Text, also gibt es nichts, was sich Zeile für Zeile vergleichen ließe.
compare-refused-too-big = Mit { $size } ist es mehr, als dieses Fenster vergleicht; die Grenze liegt bei { $limit }.
compare-refused-unreadable = Es ließ sich nicht lesen.
compare-reset = Zurück zum bereinigten Text
compare-reset-tooltip = Zurückholen, was die Bereinigung aus dem Original macht, und die Änderungen gehen lassen. Das ist eine Änderung wie jede andere und wird gespeichert wie Änderungen.
compare-revert-tooltip = Diesen Absatz des Originals ins Ergebnis zurückholen. Rückgängig nimmt ihn wieder heraus.
compare-line-menu-put-back = Diesen Absatz ins Ergebnis zurückholen
compare-line-menu-copy = Diesen Absatz kopieren
compare-line-menu-put-original-back = Den ursprünglichen Absatz zurückholen
compare-line-menu-copy-original = Den ursprünglichen Absatz kopieren
compare-help = Was dieses Fenster tut
compare-help-marks = Eine rote Markierung am Original ist eine Zeile, die das Ergebnis nicht mehr hat; eine grüne am Ergebnis eine Zeile, die das Original nie hatte.
compare-help-revert = Das » neben einem geänderten Absatz des Originals holt diesen Absatz ins Ergebnis zurück, als eine Änderung, die Rückgängig zurücknimmt.
compare-help-follows = Das Original folgt dem Cursor im Ergebnis, damit beide Seiten im Gleichschritt bleiben.
compare-help-scrolls = Wird eine Seite gerollt, rollt die andere mit, sodass gemeinsame Zeilen auf gleicher Höhe bleiben.
compare-help-toolbar = Die Leiste über dem Ergebnis sind die Befehle des Editors selbst, mit den Kurzbefehlen, auf die er ohnehin hört.
compare-help-words = Innerhalb einer geänderten Passage werden die Wörter, die abweichen, stärker markiert.
compare-help-characters = Innerhalb einer geänderten Passage werden die Zeichen, die abweichen, stärker markiert.
compare-help-settings = Auf der Seite „Vergleich“ der Einstellungen werden fünf Dinge gewählt: was markiert wird, wo die Zeilennummern stehen, ob das Original dem Cursor folgt, ob beide Seiten zusammen rollen und ob Änderungen beim Tippen gespeichert werden. Wo die Zeilennummern stehen, ändert dieses Fenster sofort; der Rest gilt für das nächste Fenster, das aufgeht.
compare-help-close = Hat das Ergebnis ungespeicherte Änderungen, speichert das Schließen dieses Fensters es zuerst.
compare-help-close-asks = Hat das Ergebnis ungespeicherte Änderungen, fragt das Schließen dieses Fensters, ob sie gespeichert werden sollen.
compare-help-save = „Speichern“ am Anfang der Leiste über dem Ergebnis schreibt das bearbeitete Ergebnis dorthin, wo es liegt; die Zeile unter dem Ergebnis sagt, ob es gespeichert ist.

compare-save = Speichern
compare-save-to-file = Änderungen werden über { $name } gespeichert, die eigene Datei des Ergebnisses — nie über dem Original.
compare-save-to-row = Änderungen werden in der Zeile dieses Dokuments in der Liste gespeichert, dem einzigen Ort, an dem das Ergebnis liegt.
compare-save-as-clean = Für dieses Ergebnis ist noch nichts geschrieben: Speichern schreibt es dorthin, wohin die Bereinigung es schreiben würde, als { $name }.
compare-save-as-clean-in-place = Für dieses Ergebnis ist noch nichts geschrieben: Speichern schreibt es über { $name }, wie die Bereinigung es täte, nachdem das Original beiseitegelegt ist.
compare-save-as-clean-row = Von diesem Ergebnis ist noch nichts aufbewahrt: Speichern behält es in der Zeile dieses Dokuments in der Liste, wie die Bereinigung es täte.
compare-save-when-typing = Gespeichert wird einen Moment, nachdem das Tippen aufhört, und beim Schließen des Fensters.
compare-save-when-pressed = Gespeichert wird, wenn „Speichern“ gedrückt wird; wer das Fenster mit ungespeicherten Änderungen schließt, wird zuerst gefragt.
compare-save-nowhere = Dieses Ergebnis ist die Originaldatei selbst, ohne beiseitegelegtes Original, deshalb schreibt „Speichern“ hier nichts.
compare-save-unsaved = Es gibt keine ungespeicherten Änderungen.
compare-save-reading = Der Text wird noch gelesen.
compare-save-refused = Hier gibt es nichts zu speichern.

compare-status-saved = Gespeichert um { $time }
compare-status-saving = Wird gespeichert…
compare-status-unsaved = Ungespeicherte Änderungen
compare-status-not-saved = Nicht gespeichert: { $reason }
compare-not-saved-changed = { $name } wurde auf dem Datenträger geändert, nachdem dieses Fenster es gelesen hatte.
compare-not-saved-link = { $name } ist ein symbolischer Link, und Speichern würde den Link ersetzen statt der Datei, auf die er zeigt.
compare-not-saved-original = Es würde über das Original geschrieben.
compare-not-saved-gone = Die Zeile, die das Ergebnis hielt, ist nicht mehr da.
compare-not-saved-busy = Das Dokument wird gerade bereinigt oder umgeschrieben, oder es wurde umgeschrieben, nachdem dieses Fenster geöffnet wurde; um die Umschreibung zu bearbeiten, öffnen Sie den Vergleich erneut über seine Zeile.
compare-not-saved-same = Der Text ist der des Originals, und ein Ergebnis, das seinem Original gleicht, wird nie geschrieben.
compare-not-saved-unreadable = { $name } ließ sich nicht erneut lesen.

compare-changed-title = Das Ergebnis hat sich auf dem Datenträger geändert
compare-changed-body = { $name } wurde geändert, nachdem dieses Fenster es gelesen hatte — in einem anderen Fenster, von einem anderen Programm oder auf der Befehlszeile.
compare-exists-title = Wo das Ergebnis hingehört, liegt schon eine Datei
compare-exists-body = { $name } ist schon da, und Speichern würde das Ergebnis darüber schreiben.
compare-cleaned-since-title = Dieses Dokument wurde bereinigt, nachdem das Fenster geöffnet wurde
compare-cleaned-since-body = { $name } wurde von einer Bereinigung geschrieben, nachdem dieses Fenster das Dokument gelesen hatte.
compare-changed-choices = „Überschreiben“ schreibt den Text dieses Fensters über die Datei. „Ihre behalten“ holt den Text der Datei in dieses Fenster und lässt die Änderungen hier gehen. „Abbrechen“ lässt beides, wie es ist, und speichert nichts, bis wieder „Speichern“ gedrückt wird.
compare-changed-overwrite = Überschreiben
compare-changed-keep = Ihre behalten
compare-changed-cancel = Abbrechen

compare-close-title = Die Änderungen am Ergebnis speichern?
compare-close-body = Das Ergebnis hat ungespeicherte Änderungen. Wird ohne Speichern geschlossen, gehen sie verloren.
compare-close-save = Speichern
compare-close-discard = Verwerfen
compare-close-cancel = Abbrechen
compare-close-nowhere-title = Schließen und die Änderungen verwerfen?
compare-close-nowhere-body = { $reason } „Kopieren und schließen“ legt den bearbeiteten Text vorher in die Zwischenablage.
compare-close-copy = Kopieren und schließen

result-more = Mehr
result-undo = Rückgängig
result-redo = Wiederholen
result-cut = Ausschneiden
result-copy = Kopieren
result-copy-all = Alles kopieren
result-copy-all-empty = Nichts zu kopieren: Das Ergebnis ist leer.
result-paste = Einfügen
result-select-all = Alles auswählen
result-indent = Einrücken
result-outdent = Ausrücken
result-find = Suchen und ersetzen
result-soft-wrap = Lange Zeilen umbrechen
result-whitespace = Leerzeichen anzeigen


settings-compare-title = Wie ein Ergebnis verglichen wird
settings-compare-description = Was das Vergleichsfenster markiert, wenn ein Ergebnis neben sein Original gestellt wird, wie die beiden Seiten angeordnet sind und wann es ein bearbeitetes speichert. Ein Fenster liest diese Einstellungen beim Öffnen; ein bereits offenes behält, womit es geöffnet wurde — außer, wo die Zeilennummern stehen: Dem folgt ein offenes Fenster sofort.
settings-compare-exact = Jedes Zeichen zählt: der Vergleich übersieht kein Leerzeichen, kein Zeilenende und kein Zeichen, das man nicht sehen kann.

settings-compare-grain-title = Was markiert wird
settings-compare-grain-description = Jede Zeile, die abweicht, wird auf beiden Seiten markiert, was auch immer hier gewählt ist. Innerhalb einer Passage, die sich geändert hat — statt nur hinzugekommen oder weggefallen zu sein — können die Markierungen feiner werden: die Wörter, die abweichen, oder die einzelnen Zeichen.
settings-compare-grain-lines = Nur Zeilen
settings-compare-grain-words = Geänderte Wörter
settings-compare-grain-characters = Geänderte Zeichen

settings-compare-gutters-title = Wo die Zeilennummern stehen
settings-compare-gutters-description = „Zur Mitte hin“ setzt die Zeilennummern und Markierungen des Originals an seinen rechten Rand, neben die des Ergebnisses, und seine Bildlaufleiste an seinen äußeren Rand, wie es Programme tun, die Texte nebeneinander vergleichen. „Beide links“ lässt die Zeilennummern und Markierungen jeder Seite links und ihre Bildlaufleiste rechts.
settings-compare-gutters-middle = Zur Mitte hin
settings-compare-gutters-left = Beide links

settings-compare-follow-title = Das Original folgt dem Cursor
settings-compare-follow-description = Wird der Cursor im Ergebnis bewegt, springt der Cursor des Originals auf die Zeile, die an derselben Stelle steht. Ausgeschaltet bleibt der Cursor des Originals, wo er war.

settings-compare-wrap-title = Lange Zeilen umbrechen
settings-compare-wrap-description = Lange Zeilen brechen auf beiden Seiten am Rand ihres Bereichs um, und wo eine Zeile auf einer Seite mehr Reihen einnimmt als ihr Gegenstück auf der anderen, wird die andere Seite mit leeren Reihen aufgefüllt — so beginnen zusammengehörige Zeilen auf gleicher Höhe, wie weit unten sie auch stehen. Die Schaltfläche „Lange Zeilen umbrechen“ über dem Ergebnis schaltet das für beide Seiten eines offenen Fensters ein und aus. Wird gelesen, wenn ein Vergleichsfenster öffnet. Ausgeschaltet läuft eine lange Zeile über den Rand ihres Bereichs hinaus, und jede Seite rollt für sich seitwärts.

settings-compare-sync-scroll-title = Beide Seiten rollen zusammen
settings-compare-sync-scroll-description = Wird eine Seite gerollt — mit dem Mausrad, dem Touchpad, der Bildlaufleiste oder der Tastatur —, rollt die andere mit, sodass die Zeilen, die beide Seiten gemeinsam haben, auf gleicher Höhe bleiben. Mit umbrochenen langen Zeilen sind beide Seiten auf dieselben Reihen aufgefüllt und rollen als eine. Ohne Umbruch bewegt sich die andere Seite durch eine geänderte Passage im Gleichschritt durch ihre eigenen Zeilen. Ausgeschaltet rollt jede Seite für sich.

settings-compare-autosave-title = Änderungen beim Tippen speichern
settings-compare-autosave-description = Ein Vergleichsfenster speichert ein bearbeitetes Ergebnis einen Moment, nachdem das Tippen aufhört, und noch einmal beim Schließen — über die eigene Datei des Ergebnisses oder in seiner Zeile, wenn der Text keine Datei hat, und nie über das Original. Ausgeschaltet speichert ein Fenster, wenn „Speichern“ gedrückt wird, und fragt vor dem Schließen mit ungespeicherten Änderungen.

settings-placement-title = Wo Fenster aufgehen
settings-placement-description = Auf welchem Bildschirm ein { -brand-name }-Fenster aufgeht, und an welcher Stelle dieses Bildschirms.

settings-placement-looking = Die Bildschirme werden gelesen…
settings-placement-attached = { $count ->
        [one] Ein Bildschirm angeschlossen.
       *[other] { $count } Bildschirme angeschlossen.
    }
settings-placement-only-window = Diese Einstellungen platzieren das { -brand-name }-Panel — das Fenster, das man aus der Menüleiste ruft. Die Fenster der Arbeitsfläche gehen nach denselben Regeln auf, sobald es sie gibt; das Hauptfenster und dieses hier platzieren sie nie.
settings-placement-system-decides = Auf diesem Desktop bestimmt das System, wo ein Fenster erscheint; diese Einstellungen werden gespeichert, aber nicht angewendet. Ohne WIPEMARK_WAYLAND gestartet, läuft { -brand-name } über XWayland und platziert das Panel selbst.

settings-placement-close-title = Nach dem Ablegen schließen
settings-placement-close-description = Wird das Fenster auf einen Bildschirmteil gezogen, schließt sich dieses Fenster, damit sichtbar wird, wo es gelandet ist. Ein Klick auf einen Teil lässt dieses Fenster offen.
settings-panel-clear-title = Panel leeren
settings-panel-clear-description = Wird so lange nichts angesehen oder bereinigt, lässt das Panel los, was darauf abgelegt wurde, und lädt zum nächsten Ablegen ein. Was abgelegt wurde, bleibt in jedem Fall in der Liste des Hauptfensters.
settings-panel-clear-seconds = Nach { $count } Sekunden
settings-panel-clear-minutes = { $count ->
        [one] Nach einer Minute
       *[other] Nach { $count } Minuten
    }
settings-panel-clear-never = Nie

settings-placement-screen-title = Öffnen auf
settings-placement-screen-description = Der aktive Bildschirm ist der, auf dem der Zeiger steht, wenn das Fenster aufgeht. Der primäre ist der, auf dem der Schreibtisch die Menüleiste zeigt, wo der Zeiger auch sein mag.
settings-placement-screen-active = Der aktive Bildschirm
settings-placement-screen-primary = Der primäre Bildschirm

settings-placement-display = Bildschirm { $number }
settings-placement-resolution = { $width } × { $height }
settings-placement-primary = Primär
settings-placement-here = Das Panel ist hier
settings-placement-opens-in = Ein Fenster geht { $zone } auf diesem Bildschirm auf.
settings-placement-opens-where-left = Dort, wo Sie es auf diesem Bildschirm hingestellt haben, in der Größe, die Sie ihm gegeben haben.
settings-placement-where-it-was-left = Wo ich es hingestellt habe
settings-placement-restore-default = Standard wiederherstellen
settings-placement-drag-hint = Ziehen Sie es auf einen Teil des Bildschirms, oder klicken Sie einen an. Das Panel selbst zu verschieben oder zu vergrößern sticht beides.

settings-placement-zone-top-left = oben links
settings-placement-zone-top-centre = oben in der Mitte
settings-placement-zone-top-right = oben rechts
settings-placement-zone-middle-left = in der Mitte links
settings-placement-zone-centre = in der Mitte
settings-placement-zone-middle-right = in der Mitte rechts
settings-placement-zone-bottom-left = unten links
settings-placement-zone-bottom-centre = unten in der Mitte
settings-placement-zone-bottom-right = unten rechts

## Engine

settings-engine-title = Umschreib-Engine
settings-engine-description = Umschreiben schickt das Dokument an ein Modell und bewertet, was zurückkommt. Die Bereinigung braucht dafür nie eine Engine und wird auch nie hinter einer verriegelt.

settings-engine-pending = „Umschreiben“ im Hauptfenster, die Umschreibung eines Agenten über den MCP-Server und wipemark-cli rewrite, solange diese Anwendung läuft, gehen alle dorthin, wen diese Seite zuständig macht: hierher oder an den Endpunkt, eine nach der anderen. Die einzige Anfrage dieser Seite selbst ist die Prüfung unten, und sie schickt einen festen Satz.

settings-engine-state-off = Keine Engine. { -brand-name } bereinigt nur, was für sich genommen deterministisch und vollständig ist.
settings-engine-state-ready-local = Konfiguriert, und das Dokument bliebe auf diesem Rechner: { $endpoint }
settings-engine-state-ready-machine = Konfiguriert, und das Dokument verließe diesen Rechner nicht: { $model } läuft hier.
# $engine und $starts sind Produktnamen, Strata oder Basalt: nie übersetzt.
settings-engine-state-ready-process = Konfiguriert, und das Dokument verließe diesen Rechner nicht: Hier läuft eine { $engine }-Engine, eingerichtet durch { $config }.
settings-engine-state-process-not-set-up = Zum Umschreiben ist eine { $engine }-Engine gewählt, und für sie ist keine Startkonfiguration angegeben. Geben Sie eine an, oder wählen Sie bei „{ settings-engine-serves-title }“ etwas anderes.
settings-engine-state-process-mismatch = Zum Umschreiben ist eine { $engine }-Engine gewählt, und die für sie angegebene Startkonfiguration startet eine { $starts }-Engine: { $config }. Zu unterscheiden sind sie am Modell: Das von Basalt ist eine .basalt-Datei. Geben Sie eine Startkonfiguration für { $engine } an, oder wählen Sie bei „{ settings-engine-serves-title }“ etwas anderes.
settings-engine-state-basalt-no-card = Zum Umschreiben ist eine Basalt-Engine gewählt, und sie läuft nur auf einer NVIDIA-Blackwell-Karte (RTX-50-Serie). Auf diesem Rechner wurde keine gefunden. Wählen Sie bei „{ settings-engine-serves-title }“ etwas anderes.
settings-engine-state-model-not-here = Das zum Umschreiben gewählte Modell liegt noch nicht auf diesem Rechner. Laden Sie es auf der Seite „Modelle“ herunter, oder richten Sie diese Seite auf einen Server.
settings-engine-state-starting = Die Engine startet: Das zum Umschreiben gewählte Modell und die Prozessoren, auf denen es läuft, werden noch gesucht. Der erste Start einer neuen Version kann eine halbe Minute dauern.
settings-engine-state-model-unusable = Das zum Umschreiben gewählte Modell { $model } kann diese Version dafür nicht verwenden. Wählen Sie auf der Seite „Modelle“ ein anderes.
settings-engine-state-added-model-changed = Das von Ihnen hinzugefügte und zum Umschreiben gewählte Modell hat sich seit dem Hinzufügen geändert und wird daher nicht geladen. Fügen Sie es auf der Seite „Modelle“ erneut hinzu oder wählen Sie ein anderes.
settings-engine-state-added-model-not-here = Das von Ihnen hinzugefügte und zum Umschreiben gewählte Modell ist nicht mehr dort, wo es war. Legen Sie die Datei zurück oder wählen Sie auf der Seite „Modelle“ ein anderes.
settings-engine-state-added-model-unsupported = Das von Ihnen hinzugefügte und zum Umschreiben gewählte Modell hat ein Chat-Format, das diese Version nicht schreibt, und wird daher nicht geladen. Wählen Sie auf der Seite „Modelle“ ein anderes.
settings-engine-state-no-such-profile = Kein Profil namens „{ $name }“. Es wurde nichts an seiner Stelle verwendet.
settings-engine-state-ready-remote = Konfiguriert. Das Dokument ginge an { $endpoint } — nicht an diesen Rechner.
settings-engine-state-no-model = Kein Modell benannt. Jede Anfrage muss sagen, welches Modell sie beantwortet.
settings-engine-state-no-model-chosen = Auf diesem Rechner ist kein Modell zum Umschreiben gewählt. Gewählt wird eines auf der Seite „Modelle“, sobald es geladen ist.
settings-engine-state-remote-refused = { $host } ist nicht dieser Rechner, und Dokumente von ihm fortzuschicken wurde nicht erlaubt. Schalten Sie unten „{ settings-engine-allow-remote-title }“ ein, oder richten Sie die Adresse wieder auf diesen Rechner.
settings-engine-state-no-key = Für { $origin } ist kein Schlüssel hinterlegt. Dieser Anbieter braucht einen.
settings-engine-state-key-in-the-clear = { $origin } ist eine unverschlüsselte Verbindung zu einem anderen Rechner, der Schlüssel ginge also im Klartext über das Netz. { -brand-name } schickt ihn nicht. Nehmen Sie https oder eine Adresse auf diesem Rechner.
settings-engine-state-key-unreadable = Der Schlüssel ließ sich nicht lesen: { $reason }
settings-engine-state-checking = Suche nach einem hinterlegten Schlüssel…

settings-engine-serves-title = Wer umschreibt
settings-engine-serves-description = Zwei Dinge können ein Dokument umschreiben: ein auf der Seite „Modelle“ geladenes Modell, das diesen Rechner nie verlässt, und die Adresse unten, also ein Server irgendwo. Eine Reihenfolge wird angesagt und nicht verborgen — antwortet die zweite Wahl, sagt der Hinweis oben, welche und warum — und eine entfernte Adresse braucht weiterhin „{ settings-engine-allow-remote-title }“, bevor irgendetwas verschickt wird.
settings-engine-serves-machine = Dieser Rechner
settings-engine-serves-endpoint = Die Adresse
settings-engine-serves-machine-first = Rechner, dann Adresse
settings-engine-serves-endpoint-first = Adresse, dann Rechner
settings-engine-serves-strata = Eine Strata-Engine auf diesem Rechner
settings-engine-serves-basalt = Eine Basalt-Engine auf diesem Rechner
settings-engine-strata-title = Strata-Engine
settings-engine-strata-description = Gilt, wenn „{ settings-engine-serves-title }“ eine Strata-Engine ist: ein Engine-Programm auf diesem Rechner, gestartet aus der Startkonfiguration, die Stratas eigener Starter schreibt, und direkt angesprochen. Eingerichtet wird es durch diese Datei, nicht auf dieser Seite.
settings-engine-basalt-title = Basalt-Engine
settings-engine-basalt-description = Gilt, wenn „{ settings-engine-serves-title }“ eine Basalt-Engine ist: ein Engine-Programm auf diesem Rechner, gestartet aus einer Startkonfiguration, die seine .basalt-Modelldatei nennt, und direkt angesprochen. Es läuft nur auf einer NVIDIA-Blackwell-Karte (RTX-50-Serie). Eingerichtet wird es durch diese Konfiguration, nicht auf dieser Seite.
settings-engine-basalt-unavailable = Auf diesem Rechner nicht verfügbar: Sie braucht eine NVIDIA-Blackwell-Karte (RTX-50-Serie), und es wurde keine gefunden.
settings-engine-process-config = Eingerichtet durch ihre Startkonfiguration: { $path }
settings-engine-process-none = Nicht eingerichtet: keine Startkonfiguration ist angegeben.
settings-engine-state-second-choice = Antwortet, weil die erste Wahl es nicht kann: { $reason }

## Das Modell auf diesem Rechner.

settings-engine-keep-title = Modell geladen halten
settings-engine-keep-description = Für das Modell auf diesem Rechner; ein Endpunkt hält hier nichts. „{ settings-engine-keep-on-demand }“ lädt das Modell, wenn es gebraucht wird, und gibt seinen Speicher nach den Minuten unten ohne Arbeit wieder frei. „{ settings-engine-keep-resident }“ lädt es kurz nach dem Start von { -brand-name } und hält es, bis { -brand-name } beendet oder ein anderes Modell gewählt wird. „{ settings-engine-local-unload }“ gibt es in beiden Fällen frei.
settings-engine-keep-on-demand = Bei Bedarf laden
settings-engine-keep-resident = Geladen halten
settings-engine-idle-title = Entladen nach
settings-engine-idle-description = Wie lange ein bei Bedarf geladenes Modell ohne Arbeit im Speicher bleibt. Ohne Wirkung, solange das Modell geladen gehalten wird.
settings-engine-idle-minutes = { $count ->
        [one] { $count } Minute
       *[other] { $count } Minuten
    }
settings-engine-advanced = Erweitert
settings-engine-lock-title = Modell im Arbeitsspeicher halten (nicht auslagern lassen)
settings-engine-lock-description = Die erste Anfrage nach einer Pause wird dann nicht dadurch gebremst, dass das Modell von der Platte zurückgelesen wird; der Preis ist dieser Speicher, den kein anderes Programm leihen kann, solange das Modell geladen ist. Verweigert das System die Sperre, wird das Modell trotzdem geladen und das Protokoll sagt es.
# E2-dflash2 (D485): ein Entwurfsmodell neben dem lokalen Modell.
settings-engine-speculative-title = Schneller dekodieren mit einem Entwurfsmodell
settings-engine-speculative-description = Ist für das gewählte Modell ein Entwurfsmodell heruntergeladen, wird es daneben geladen und schlägt mehrere Wörter auf einmal vor, die das Modell in einem Schritt prüft. Das ändert, wie schnell das Modell schreibt, nicht, worum es gebeten wird oder wie seine Antwort geprüft wird: bei der niedrigsten Temperatur ist der Text der eigene des Modells, bei höheren bleibt jedes Wort die Wahl des Modells, wenn auch nicht immer dieselbe. Ohne Entwurfsmodell oder ohne Platz für beide läuft das Modell allein, und seine Karte auf der Seite „Modelle“ sagt, warum. Wirkt ab dem nächsten Laden.

settings-engine-local-title = Das Modell auf diesem Rechner
settings-engine-local-not-here = Was gerade zuständig ist, läuft nicht auf diesem Rechner; hier gibt es kein Modell zu laden.
settings-engine-local-not-loaded = { $model } ist nicht geladen.
settings-engine-local-resident-again = „{ settings-engine-keep-resident }“ ist weiterhin gewählt, also wird es beim nächsten Start von { -brand-name } wieder geladen.
settings-engine-local-loading = { $model } wird geladen…
settings-engine-local-loading-progress = { $model } wird geladen — { $percent } % gelesen…
settings-engine-local-loaded = { $model } ist geladen. { -brand-name } belegt { $ram } Speicher, gemessen. Geladen um { $since }.
settings-engine-local-loaded-unmeasured = { $model } ist geladen, seit { $since }. Wie viel Speicher es belegt, ließ sich nicht lesen.
settings-engine-local-file = Die Modelldatei belegt { $size } auf der Platte.
settings-engine-local-failed = Konnte nicht geladen werden: { $reason }
settings-engine-local-unload = Jetzt entladen
settings-engine-local-unload-tooltip = Den Speicher des Modells jetzt freigeben. Die nächste Anfrage lädt es wieder.
settings-engine-local-unload-disabled = Es ist kein Modell geladen, es gibt nichts zu entladen.
settings-engine-local-check = Prüfen
settings-engine-local-check-tooltip = Das Modell laden, falls es nicht geladen ist, und ein paar Wörter schreiben lassen.
settings-engine-local-check-cancel = Abbrechen
settings-engine-local-checking = Wird geprüft…
settings-engine-local-check-answered = Das Modell antwortete: „{ $text }“
settings-engine-local-check-load = Das Laden dauerte { $seconds } s.
settings-engine-local-check-speed = { $tokens } Tokens, { $rate } pro Sekunde nach dem ersten.
settings-engine-local-check-speed-unknown = { $tokens } Tokens — zu wenige, um sie zu messen.
settings-engine-local-check-failed = Die Prüfung lief nicht: { $reason }
settings-engine-local-check-cancelled = Die Prüfung wurde abgebrochen.
settings-engine-local-check-note = Eine Prüfung zeigt, dass das Modell lädt und schreibt. Sie ist keine Umschreibung: „Umschreiben“ im Hauptfenster, ein Agent über MCP und die Kommandozeile verwenden alle dieses Modell.
settings-engine-local-no-tray = Auf diesem System gibt es keinen Eintrag in der Menüleiste; das Schließen des Hauptfensters beendet { -brand-name } also und gibt das Modell frei.

settings-engine-remote-title = Der Endpunkt
settings-engine-remote-asks = Eine Prüfung fragt { $model } unter { $endpoint }.
settings-engine-remote-refused = Der Endpunkt kann nicht gefragt werden: { $reason }
settings-engine-remote-check-tooltip = Einen festen Satz an den Endpunkt schicken und zeigen, was er zurückschreibt.
settings-engine-remote-check-answered = Der Endpunkt antwortete: „{ $text }“
settings-engine-remote-check-first = Das erste Stück kam nach { $seconds } s.
settings-engine-remote-check-speed = { $pieces } Stücke, { $rate } pro Sekunde nach dem ersten.
settings-engine-remote-check-speed-unknown = { $pieces } Stücke — zu wenige, um sie zu messen.
settings-engine-remote-check-note = Eine Prüfung zeigt, dass der Endpunkt antwortet. Sie ist keine Umschreibung: „Umschreiben“ im Hauptfenster, ein Agent über MCP und die Kommandozeile schicken alle ihre Dokumente hierher.
settings-engine-remote-check-sent-to = Ihre Eingabe — ein fester Satz, nie ein Dokument — geht an { $origin }, und das ist nicht dieser Rechner.

engine-refusal-not-built = Dieser Build hat keine lokale Engine.
engine-refusal-no-such-file = Die Modelldatei ist nicht da: { $path }
engine-refusal-would-not-fit = Das Modell braucht etwa { $need }, und dieser Rechner hat { $have }.
engine-refusal-no-backend = Es wurde kein Prozessor gefunden, auf dem das Modell laufen könnte.
engine-refusal-load-failed = Das Modell konnte nicht geladen werden.
engine-refusal-stopped = Die lokale Engine wurde beendet. Das Modell erneut zu wählen startet sie neu.
engine-refusal-nothing-on-duty = Es ist nichts zuständig, das antworten könnte.
engine-refusal-starting = Die Engine startet noch.
engine-refusal-redirected = Der Endpunkt antwortete mit { $status } und verwies auf { $origin }. Weiterleitungen folgt { -brand-name } nicht: Korrigieren Sie stattdessen die Adresse.
engine-refusal-redirected-nowhere = Der Endpunkt antwortete mit { $status }, einer Weiterleitung. Weiterleitungen folgt { -brand-name } nicht: Korrigieren Sie stattdessen die Adresse.
engine-refusal-key-rejected = Der Endpunkt hat den Schlüssel nicht angenommen ({ $status }).
engine-refusal-not-found = Der Endpunkt kennt dieses Modell oder diese Adresse nicht. Prüfen Sie den Namen des Modells — bei Ollama auch, ob es mit „pull“ geholt wurde.
engine-refusal-rate-limited-for = Der Endpunkt begrenzt die Anfragen und bittet, { $seconds } s zu warten.
engine-refusal-rate-limited = Der Endpunkt begrenzt die Anfragen. Versuchen Sie es später noch einmal.
engine-refusal-refused = Der Endpunkt hat die Anfrage abgelehnt ({ $status }).
engine-refusal-key-unreadable = Der Schlüssel ließ sich nicht aus dem Anmeldeinformationsspeicher lesen: { $reason }
engine-refusal-no-key = Für diesen Endpunkt ist kein Schlüssel hinterlegt.
engine-refusal-key-unsendable-empty = Der für diesen Endpunkt hinterlegte Schlüssel ist leer, und es wurde nichts gesendet. Bitte den Schlüssel auf der Seite „Engine“ erneut speichern.
engine-refusal-key-unsendable-not-ascii = Der für diesen Endpunkt hinterlegte Schlüssel enthält ein Zeichen, das kein reines ASCII ist und das eine Anfrage nicht tragen kann; es wurde nichts gesendet. Bitte den Schlüssel auf der Seite „Engine“ erneut speichern.
engine-refusal-key-unsendable-control = Der für diesen Endpunkt hinterlegte Schlüssel enthält ein Steuerzeichen, das eine Anfrage nicht tragen kann; es wurde nichts gesendet. Bitte den Schlüssel auf der Seite „Engine“ erneut speichern.
engine-refusal-key-unsendable-space = Der für diesen Endpunkt hinterlegte Schlüssel enthält ein Leerzeichen, das eine Anfrage nicht tragen kann; es wurde nichts gesendet. Bitte den Schlüssel auf der Seite „Engine“ erneut speichern.
engine-refusal-chat-format-no-template = Dieses Modell enthält keine Chat-Vorlage, daher kann { -brand-name } kein Gespräch dafür schreiben. Wählen Sie ein anderes Modell.
engine-refusal-chat-format-unrecognised = Das Chat-Format dieses Modells wird noch nicht unterstützt: { -brand-name } erkennt seine Chat-Vorlage nicht und rät keine. Wählen Sie ein anderes Modell.

settings-engine-profile-title = Gespeichertes Profil
settings-engine-profile-description = Alle Einstellungen dieser Seite außer dem Schlüssel, unter einem Namen abgelegt. Ein Profil auszuwählen übernimmt alles auf einmal, und unter einem schon vergebenen Namen zu speichern ersetzt es. Der Schlüssel bleibt im Anmeldeinformationsspeicher dieses Rechners, abgelegt unter der Adresse, und gilt für jedes Profil, das dorthin zeigt.
settings-engine-profile-placeholder = Gespeichertes Profil wählen
settings-engine-profile-name-placeholder = Diesen Einstellungen einen Namen geben
settings-engine-profile-save = Speichern…
settings-engine-profile-delete = Löschen
settings-engine-profile-saved = Gespeichert als „{ $name }“.
settings-engine-profile-modified = „{ $name }“, mit ungespeicherten Änderungen.
settings-engine-profile-unsaved = Unter keinem Namen gespeichert.
settings-engine-profile-no-key = Der Schlüssel gehört nicht zum Profil.

settings-engine-profile-name-title = Diese Einstellungen speichern
settings-engine-profile-name-body = Unter einem neuen Namen oder unter einem, den Sie schon verwenden.
settings-engine-profile-name-taken = Eines davon ersetzen:
settings-engine-profile-name-confirm = Speichern
settings-engine-profile-delete-title = „{ $name }“ löschen?
settings-engine-profile-delete-body = Nur die gespeicherte Kopie verschwindet. Die Einstellungen auf dieser Seite bleiben genau so, wie sie sind, und der Schlüssel im Anmeldeinformationsspeicher dieses Rechners ebenso.
settings-engine-profile-delete-confirm = Löschen
settings-engine-profile-cancel = Abbrechen

settings-engine-provider-title = Anbieter
settings-engine-provider-description = Ollama spricht sein eigenes /api/chat; der andere erreicht alles, was /v1/chat/completions bedient. Ohne Engine läuft { -layer-a } für sich weiter.
settings-engine-provider-off = Keine Engine
settings-engine-provider-openai = OpenAI-kompatibel

settings-engine-endpoint-title = Adresse
settings-engine-endpoint-description = Die Basis-URL ohne Pfad — den passenden hängt { -brand-name } selbst an. Nur http und https, und eine URL mit Benutzernamen oder Passwort darin wird abgelehnt.

settings-engine-model-title = Modell
settings-engine-model-description = Der Name, unter dem die Gegenstelle das Modell kennt, genau so geschrieben — llama3.1:8b, gpt-4o-mini, deepseek/deepseek-chat.

settings-engine-key-title = API-Schlüssel
settings-engine-key-description = Liegt im Anmeldeinformationsspeicher dieses Rechners, abgelegt unter der Adresse, für die er eingegeben wurde, und nie in den eigenen Einstellungen von { -brand-name }. Nach dem Speichern wird er nicht wieder angezeigt.
settings-engine-key-placeholder = Schlüssel einfügen, um ihn zu hinterlegen
settings-engine-key-save = Speichern
settings-engine-key-forget = Verwerfen
settings-engine-key-stored = Für { $origin } ist ein Schlüssel hinterlegt.
settings-engine-key-absent = Für { $origin } ist kein Schlüssel hinterlegt.
settings-engine-key-not-used = Dieser Anbieter schickt keinen Schlüssel. Ollamas eigene API kennt keinen Authorization-Header.
settings-engine-key-would-be-in-the-clear = { $origin } ist unverschlüsselt und nicht dieser Rechner. Ein dort hinterlegter Schlüssel ginge nur im Klartext hinaus, also schickt { -brand-name } keinen.
settings-engine-key-failed = Der Anmeldeinformationsspeicher hat abgelehnt: { $reason }
settings-engine-key-refused-not-ascii = Nicht gespeichert: Dieser Schlüssel enthält ein Zeichen, das kein reines ASCII ist — einen Buchstaben einer anderen Tastaturbelegung, einen typografischen Strich oder ein unsichtbares Zeichen aus dem Einfügen —, und eine Anfrage kann es nicht tragen. Bitte den Schlüssel erneut einfügen.
settings-engine-key-refused-control = Nicht gespeichert: Dieser Schlüssel enthält ein Steuerzeichen, das eine Anfrage nicht tragen kann. Bitte den Schlüssel erneut einfügen.
settings-engine-key-refused-space = Nicht gespeichert: Dieser Schlüssel enthält ein Leerzeichen, und kein Anbieter vergibt Schlüssel mit einem. Bitte den Schlüssel erneut einfügen.
settings-engine-key-refused-empty = Nicht gespeichert: Im Feld steht kein Schlüssel.
settings-engine-key-not-persistent = Dieser Rechner hat keinen Anmeldeinformationsspeicher, den { -brand-name } erreicht; ein hier eingegebener Schlüssel hält nur, bis die Anwendung schließt.

settings-engine-allow-remote-title = Entfernte Adresse erlauben
settings-engine-allow-remote-description = Aus muss die Adresse dieser Rechner sein. An geht der Text jedes Dokuments an den, der sie betreibt — genau der Sinn eines gehosteten Modells, und eine Entscheidung, die man trifft statt in sie hineinzurutschen.

settings-engine-temperature-title = Temperatur
settings-engine-temperature-description = Zwischen 0 und 2. Höher entfernt sich weiter vom Wortlaut, was der Sinn des Umschreibens ist und zugleich der Weg, auf dem eine Tatsache verloren geht.

settings-engine-reasoning-title = Denkaufwand
settings-engine-reasoning-description = In einer Paraphrase steckt kein Schlussfolgern. Wird als „none“ geschickt; „off“ lässt das Feld ganz weg, für Server, die den Wert ablehnen statt ihn zu übergehen.
settings-engine-reasoning-off = Aus (weglassen)
settings-engine-reasoning-none = Keiner
settings-engine-reasoning-low = Gering
settings-engine-reasoning-medium = Mittel
settings-engine-reasoning-high = Hoch

settings-engine-timeout-title = Zeitlimit
settings-engine-timeout-description = Sekunden, die auf eine Antwort gewartet wird, bevor sie aufgegeben wird. Ein Modell, das denkt, kann für einen Satz Minuten brauchen.

## MCP

settings-section-models = Modelle
settings-models-title = Lokale Modelle
settings-models-description = Offene Gewichte, die auf dieses Gerät geladen und gegen die Prüfsumme im Katalog von { -brand-name } geprüft werden. Nichts wird geladen, bevor Sie es verlangen.
settings-models-pending = Ein heruntergeladenes Modell kann auf der Seite „Engine“ geladen und geprüft werden, und es schreibt im Hauptfenster, über MCP und mit wipemark-cli rewrite um. Die Bereinigung braucht davon nichts.
settings-models-folder-title = Modellordner
settings-models-folder-description = Wohin Downloads gelegt werden und wo { -brand-name } nach Modelldateien sucht — in diesem Ordner und in jedem Ordner darunter. Ein geleertes Feld stellt den Standard wieder her.
settings-models-folder-choose = Auswählen…
settings-models-folder-default = Standard
settings-models-folder-busy = Warten Sie, bis der Download beendet ist, bevor Sie den Ordner verschieben.
settings-models-folder-missing = Modellordner: { $path } — existiert noch nicht; der erste Download legt ihn an.
settings-models-folder-unreadable = Modellordner: { $path } — konnte nicht gelesen werden: { $reason }
settings-models-folder-read = Modellordner: { $path } — { $installed ->
        [one] ein Katalogmodell hier
       *[other] { $installed } Katalogmodelle hier
    }, { $other ->
        [0] sonst nichts, das wie ein Modell aussieht
        [one] eine weitere Modelldatei
       *[other] { $other } weitere Modelldateien
    }.
settings-models-found-title = Außerdem in diesem Ordner
settings-models-found-description = Modelldateien, die beim Durchsuchen des Ordners und aller Unterordner gefunden wurden und die der Katalog von { -brand-name } nicht hat. Fügen Sie eine als Modell hinzu, um sie zu verwenden: { -brand-name } hält dann ihre Prüfsumme fest, kann aber nicht dafür bürgen, was sie ist.
settings-models-rewrite-title = Modell zum Umschreiben
settings-models-rewrite-description = Welches Modell auf diesem Rechner ein Umschreiben verwenden würde — aus dem Katalog heruntergeladen oder von Ihnen hinzugefügt. Aufgeführt sind nur Modelle, die bereits auf diesem Gerät liegen; ein Modell wird für einen Zweck gewählt, und Umschreiben ist der einzige Zweck, für den dieser Build Gewichte mitbringt.
settings-models-rewrite-none = Kein lokales Modell
settings-models-size = { $size } Download
settings-models-needs = Braucht etwa { $ram } MB
settings-models-download = Laden
settings-models-resume = Fortsetzen
settings-models-cancel = Anhalten
settings-models-remove = Entfernen
settings-models-installed = Auf diesem Gerät
settings-models-progress = { $done } von { $total }
settings-models-verifying = Prüfe, was schon da ist …
settings-models-checking = Prüfe { $done } von { $total } gegen den Katalog …
settings-models-host = Dieses Gerät meldet { $ram } MB Arbeitsspeicher.
settings-models-host-unknown = Der Arbeitsspeicher dieses Geräts war nicht lesbar, daher wird unten nichts daran gemessen.
settings-models-fit-roomy = Dafür ist Platz, und der Rest des Geräts bleibt benutzbar.
settings-models-recommended = Für diesen Rechner empfohlen
settings-models-experimental = Experimentell
settings-models-fit-tight = Würde passen, mit wenig Rest für alles andere.
settings-models-fit-too-big = { $short } MB mehr Arbeitsspeicher, als dieses Gerät hat.
settings-models-fit-unknown = Nicht beurteilt: Der Arbeitsspeicher dieses Geräts war nicht lesbar.
settings-models-damaged = Auf diesem Gerät, aber nicht das, was der Katalog beschreibt. Entfernen und neu laden.
settings-models-found-at = Gefunden unter { $path }. { -brand-name } hat diese Datei nicht heruntergeladen; sie wird dort verwendet, wo sie liegt, und nie entfernt.
settings-models-foreign = Eine Datei unter { $path } trägt den Namen dieses Modells, aber nicht seinen Inhalt. { -brand-name } hat sie nicht heruntergeladen und benutzt oder entfernt sie daher nicht; verschieben Sie sie, um dieses Modell hier herunterzuladen.
settings-models-foreign-part = Über die Teildatei unter { $path } hat { -brand-name } keine Aufzeichnung – ein Download eines anderen Programms oder eine Datei, zu der die Aufzeichnung nicht mehr passt –, daher setzt es sie weder fort noch entfernt es sie; verschieben Sie sie, um dieses Modell hier herunterzuladen.
settings-models-loading = Wird in den Speicher geladen — { $percent } % gelesen…
# E2-dflash2: die Zeile auf der Karte eines Modells mit Entwurfsmodell.
settings-models-draft-ready = Schneller dekodieren: { $draft } ist heruntergeladen und wird neben diesem Modell geladen.
settings-models-draft-decoding = Schneller dekodieren: { $draft } läuft neben diesem Modell.
settings-models-draft-refused = Sein Entwurfsmodell wurde nicht geladen, deshalb läuft dieses Modell allein: { $reason }
settings-models-draft-off = Schneller dekodieren ist auf der Seite „Engine“ ausgeschaltet, deshalb läuft dieses Modell ohne sein Entwurfsmodell.
settings-models-draft-absent = Laden Sie { $draft } unten herunter, damit dieses Modell schneller schreibt.
settings-models-draft-no-room = Dieser Rechner hat keinen Platz für dieses Modell und sein Entwurfsmodell zusammen (etwa { $need } MB), deshalb läuft es allein.
settings-models-draft-for = Kein Modell, das umschreibt: ein Entwurfsmodell für { $model }, das bei eingeschaltetem schnelleren Dekodieren daneben geladen wird, damit es schneller schreibt.
draft-refusal-not-dflash = die Datei ist kein DFlash-Entwurfsmodell.
draft-refusal-dflash1 = es ist ein DFlash-1-Entwurfsmodell, und ausgeführt werden nur DFlash2-Entwurfsmodelle.
draft-refusal-malformed = sein Block, sein Selektor oder seine Liste der Schichten ist keine, die dieser Build liest.
draft-refusal-vocabulary = sein Vokabular ist nicht das dieses Modells.
draft-refusal-hidden-size = es wurde für ein Modell anderer Größe trainiert.
draft-refusal-layers = es liest Schichten, die dieses Modell nicht hat.
draft-refusal-no-rollback = dieser Build kann den rekurrenten Zustand dieses Modells nicht um einen abgelehnten Block zurücksetzen.
draft-refusal-load = es konnte nicht geladen werden; das Protokoll sagt, warum.
draft-refusal-no-room = zusammen brauchen sie etwa { $need } MB, und { $have } MB sind verfügbar.
settings-models-failed = Der Download wurde beendet: { $reason }
settings-models-stopped = Angehalten. Das bereits Geladene bleibt erhalten, der nächste Versuch setzt darauf auf.
settings-models-add-file = Modelldatei hinzufügen…
settings-models-add-file-description = Eine GGUF-Datei irgendwo auf diesem Rechner, die der Katalog nicht hat. { -brand-name } hält beim Hinzufügen ihre Prüfsumme fest und kann nicht dafür bürgen, was sie ist.
settings-models-add-as = Als Modell hinzufügen…
settings-models-added-by-you = Von Ihnen hinzugefügt
settings-models-user-needs = Braucht etwa { $ram } MB (geschätzt)
settings-models-user-context = Kontext { $context } Token
settings-models-user-changed = Seit dem Hinzufügen geändert: Die Datei ist nicht die, deren Prüfsumme festgehalten wurde, daher wird sie nicht geladen. Fügen Sie sie erneut hinzu, um sie so zu verwenden, wie sie jetzt ist, oder vergessen Sie sie.
settings-models-user-missing = Die Datei ist nicht mehr da, daher wird das Modell nicht geladen. Legen Sie sie zurück und prüfen Sie erneut, oder vergessen Sie das Modell.
settings-models-user-unreadable = Die Datei konnte nicht gelesen werden: { $reason }
settings-models-user-chat-refused = Sein Chat-Format wird noch nicht unterstützt, daher wird das Laden abgelehnt.
settings-models-user-adding = Wird hinzugefügt — { $done } von { $total } gelesen, um die Prüfsumme festzuhalten…
settings-models-user-add-failed = { $name } wurde nicht hinzugefügt: { $reason }
settings-models-add-changed-while-read = Die Datei hat sich beim Lesen geändert, sodass Header und Prüfsumme zwei verschiedene Dateien beschreiben würden. Nichts wurde geschrieben; fügen Sie sie erneut hinzu, sobald sie sich nicht mehr ändert.
settings-models-not-removed = { $model } wurde nicht entfernt: Seine Datei ist auch { $added }, ein Modell, das Sie hinzugefügt haben. Vergessen Sie zuerst jenes, wenn Sie die Datei entfernen wollen.
settings-models-forget = Vergessen
settings-models-recheck = Erneut prüfen
settings-models-add-again = Erneut hinzufügen…
settings-models-forget-title = { $name } vergessen?
settings-models-forget-body = Die Datei bleibt, wo sie ist: { -brand-name } löscht nie eine Datei, die es nicht heruntergeladen hat. Das Modell wird nicht mehr aufgeführt und nicht mehr verwendet, und erneutes Hinzufügen liest es vollständig.
settings-models-forget-confirm = Vergessen
settings-models-add-title = Modell hinzufügen
settings-models-add-not-catalogue = Dieses Modell stammt nicht aus dem Katalog von { -brand-name }. { -brand-name } hält jetzt die Prüfsumme der Datei fest und lehnt die Datei später ab, wenn sie sich ändert, kann aber nicht dafür bürgen, was das Modell ist.
settings-models-add-file-line = { $path } · { $size }
settings-models-add-architecture = Architektur: { $arch }
settings-models-add-weights = Parameter: { $params } · Quantisierung: { $quant }
settings-models-add-not-stated = nicht angegeben
settings-models-add-trained = Trainiert mit einem Kontext von { $tokens } Token.
settings-models-add-trained-unknown = Der Header sagt nicht, mit welchem Kontext es trainiert wurde.
settings-models-add-chat-supported = Chat-Format: unterstützt ({ $family }).
settings-models-add-chat-no-template = Chat-Format: nicht unterstützt — die Datei enthält keine Chat-Vorlage. Das Laden wird abgelehnt.
settings-models-add-chat-unrecognised = Chat-Format: noch nicht unterstützt — { -brand-name } erkennt seine Chat-Vorlage nicht und rät keine. Das Laden wird abgelehnt.
settings-models-add-chat-not-built = Chat-Format: nicht beurteilt — dieser Build kann auf diesem Rechner kein Modell ausführen.
settings-models-add-memory = Speicher: etwa { $total } bei diesem Kontext — geschätzt aus dem Header der Datei: { $weights } für die Gewichte, { $cache } für den Kontext-Cache und { $overhead } zum Arbeiten. Was ein Laden belegt, wird danach gemessen.
settings-models-add-memory-coarse = Der Header beschreibt den Kontext-Cache nicht, daher wird ein typischer angenommen.
settings-models-add-name = Name
settings-models-add-purpose = Zweck
settings-models-add-context = Kontext, in Token
settings-models-add-context-bounds = Zwischen { $min } und { $max } Token.
settings-models-add-again-note = Diese Datei ist bereits als { $name } hinzugefügt. Erneutes Hinzufügen liest sie vollständig und hält ihre Prüfsumme so fest, wie sie jetzt ist.
settings-models-add-confirm = Hinzufügen
settings-models-add-cancel = Abbrechen
settings-models-add-reading = Der Header der Datei wird gelesen…
settings-models-add-unreadable = { $path } konnte nicht hinzugefügt werden: Ihr Header ließ sich nicht lesen ({ $reason }).
settings-models-add-not-offered = { $path } wird nicht als Modell angeboten. { $why }
settings-models-role-rewrite = Umschreiben
models-not-offered-projector = Ein Bild- oder Audio-Projektor (mmproj): die Hälfte eines multimodalen Modells und kein Modell für sich.
models-not-offered-adapter = Ein LoRA-Adapter: Er verändert ein Modell und ist keines.
models-not-offered-no-weights = Sie enthält ein Vokabular und keine Gewichte.
models-not-offered-not-a-writer = Ein Embedding-, Encoder- oder Sprachmodell, keines, das Text schreibt.
models-not-offered-speech = Ein Sprach- oder Audiomodell, laut Name oder Tags: Es hört oder spricht und schreibt keinen Text um.
models-not-offered-no-chat-template = Sie enthält keine Chat-Vorlage und ist daher kein Chat-Modell, das { -brand-name } fragen kann.
models-not-offered-not-gguf = Keine GGUF-Datei: Die lokale Engine führt nur GGUF-Modelle aus.
models-not-offered-not-a-file = Keine gewöhnliche Datei — eine Pipe, ein Gerät oder ein Ordner —, daher wurde sie nicht geöffnet.
models-not-offered-unreadable = Ihr Header ließ sich nicht lesen: { $reason }

settings-retention-title = Was aufbewahrt wird
settings-retention-description = Wohin ein Ergebnis geht, was mit der Datei geschieht, aus der es stammt, und ob { -brand-name } eine Kopie von dem behält, was ohne Datei ankam.

settings-retention-beside = Ergebnisse werden neben die Datei geschrieben, als name.cleaned.ext — oder, wenn der Name vergeben ist, als name.cleaned-<id>.ext, der eigene Name der Zeile; die Datei selbst und was schon daneben liegt, wird nie angerührt.
settings-retention-into = Ergebnisse werden nach { $folder } geschrieben, unter dem eigenen Namen der Zeile, wenn der übliche vergeben ist; die Datei selbst wird nie angerührt.
settings-retention-over = Eine Datei wird durch ihr Ergebnis ersetzt, sobald das Original als name.original.ext beiseitegelegt ist — und ein bereits vorhandenes Original wird nie überschrieben.
settings-retention-keeps-nothing = Was ohne Datei ankommt — Eingefügtes, aus einem Browser Gezogenes — wird nicht aufbewahrt, sobald das Ergebnis es ersetzt hat.
settings-retention-keeps-originals = Das Original von Eingefügtem oder Gezogenem bleibt in { $folder } { $period } erhalten, wenn das Bereinigen daran etwas geändert hat; Ergebnisse nicht.
settings-retention-keeps-results = Das Ergebnis von Eingefügtem oder Gezogenem bleibt in { $folder } { $period } erhalten; Originale nicht.
settings-retention-keeps-both = Original und Ergebnis von Eingefügtem oder Gezogenem bleiben in { $folder } { $period } erhalten, wenn das Bereinigen daran etwas geändert hat.
settings-retention-keeps-previews = Ein Bild ohne Datei dahinter — von einem Agenten geschickt, eingefügt — behält für seine Zeile dennoch eine kleine Vorschau ohne Metadaten, solange die Zeile bleibt; unten unter „Bildvorschauen behalten“ lässt sich das abschalten.
settings-retention-pending = Die Fenster folgen diesen Regeln: eine Bereinigung nimmt sie, wenn sie beginnt, eine Umschreibung, wenn sie eingereiht wird — geschrieben wird, wohin sie damals sagten, auch nach einem Neustart. Die Kommandozeile und Agenten lesen keine davon — der Kommandozeile wird bei jedem Aufruf gesagt, wohin ihr Ergebnis geht, und ein Agent bekommt sein Ergebnis zurück.

settings-retention-destination-title = Wohin Ergebnisse gehen
settings-retention-destination-description = „Neben die Datei“ schreibt name.cleaned.ext daneben — oder name.cleaned-<id>.ext nach der Zeile, wenn der Name vergeben ist — und lässt die Datei, wie sie ist. Der Ergebnisordner ist der unten. „Anstelle der Datei“ ersetzt sie — nachdem das Original als name.original.ext beiseitegelegt wurde, und nie über ein bereits vorhandenes Original.
settings-retention-destination-beside = Neben die Datei
settings-retention-destination-folder = In den Ergebnisordner
settings-retention-destination-replace = Anstelle der Datei

settings-retention-folder-title = Ergebnisordner
settings-retention-folder-description = Wohin Ergebnisse gehen, wenn sie in einen Ordner gehen — und wohin ein Ergebnis geht, das neben keiner Datei liegen kann, etwa ein aus einem Browser gezogenes Bild. Ein leeres Feld stellt den Downloads-Ordner wieder her.

settings-retention-originals-title = Eingefügtes behalten
settings-retention-originals-description = Eingefügter Text und hineingezogene Bilder haben keine Datei hinter sich; sobald das Ergebnis sie ersetzt hat, ist das Original weg. Behält eine Kopie im eigenen Ordner von { -brand-name } für den Zeitraum unten, so wie sie ankam, samt Auszeichnung. Eine Datei wird nie hierher kopiert: Die Datei ist das Original.

settings-retention-results-title = Ergebnisse behalten
settings-retention-results-description = Das Ergebnis von Eingefügtem oder Gezogenem, für den Zeitraum unten im eigenen Ordner von { -brand-name } behalten, damit es erreichbar bleibt, wenn die Zwischenablage längst etwas anderes enthält. Ein in eine Datei geschriebenes Ergebnis wird nicht hierher kopiert.

settings-retention-period-title = Wie lange
settings-retention-period-description = Wie lange eine behaltene Kopie bleibt, bevor { -brand-name } sie entfernt. Außerhalb des eigenen Ordners von { -brand-name } wird dadurch nie etwas entfernt.
settings-retention-period-day = Einen Tag
settings-retention-period-week = Eine Woche
settings-retention-period-month = Einen Monat
settings-retention-period-quarter = Drei Monate
settings-retention-period-forever = Bis zum Löschen von Hand
settings-retention-span-day = einen Tag lang
settings-retention-span-week = eine Woche lang
settings-retention-span-month = einen Monat lang
settings-retention-span-quarter = drei Monate lang
settings-retention-span-forever = bis zum Löschen von Hand

settings-mcp-title = MCP-Server
settings-mcp-description = Ein Agent kann { -layer-a } über das Model Context Protocol auf seine eigene Ausgabe anwenden und mit der zuständigen Engine umschreiben.
settings-mcp-tools = Fünf Werkzeuge arbeiten: inspect zeigt, was die { -layer-a } an einem Text ändern würde, clean nimmt diese Änderungen vor und meldet jede mit ihrer Position, inspect_image und clean_image tun dasselbe mit einem PNG, JPEG oder WebP — mit seinen Metadaten und mit den sichtbaren Markierungen in seinen Pixeln, die diese Version kennt und die clean_image entfernt, wenn es sie belegen kann; Markierungen, die kein Auge sieht, werden weder gesucht noch entfernt —, und rewrite lässt die zuständige Engine den Text zwischen zwei Durchgängen der { -layer-a } umschreiben, in derselben Warteschlange wie die Umschreibungen des Hauptfensters — das Dokument geht dorthin, wohin die Seite „Engine“ es schickt. Umschreiben geschieht nach bestem Bemühen, und sein Bericht sagt, was es nicht feststellt. Jede Bereinigung und Umschreibung ist eine Zeile in der Liste des Hauptfensters, es sei denn, der Aufruf sagt record: false. Umgeschrieben wird mit den Vorlagen der Seite „Umschreiben“ oder mit dem Vorlagenprofil, das das Argument profile nennt.

settings-mcp-status-off = Läuft nicht.
settings-mcp-status-starting = Startet…
settings-mcp-status-listening = Läuft und antwortet unter { $url }
settings-mcp-status-moved = Port { $wanted } war bereits belegt, daher wurde { $port } genommen. Das Snippet unten ist das passende.
settings-mcp-status-failed = Start fehlgeschlagen: { $reason }

settings-mcp-exposed = { $address } ist aus dem Netz erreichbar, und dieser Server verlangt kein Passwort. Alles, was diesen Rechner erreicht, kann { -layer-a } darauf ausführen.

settings-mcp-enabled-title = Über MCP anbieten
settings-mcp-enabled-description = Startet mit { -brand-name } und läuft, solange es läuft. Wird die Adresse oder der Port unten geändert, startet er neu.

settings-mcp-bind-title = Lauschen auf
settings-mcp-bind-description = Jede Adresse dieses Rechners — 127.0.0.1 antwortet nur ihm selbst, 0.0.0.0 antwortet allem, was ihn erreicht, und 192.168.1.101 antwortet nur auf dieser Schnittstelle.

settings-mcp-port-title = Port
settings-mcp-port-description = Zwischen 1024 und 65535. Ein bereits belegter Port wird übersprungen: der Server nimmt den nächsten freien und sagt, welchen.

settings-mcp-endpoint = Clients verbinden sich mit { $url }

settings-mcp-snippets-title = Client verbinden
settings-mcp-snippets-description = Dies in die Konfiguration des Clients einfügen. In einen vorhandenen mcpServers-Block einfügen, statt ihn zu ersetzen.
settings-mcp-copy = Kopieren
settings-mcp-copied = Kopiert

settings-mcp-client-generic = Beliebiger MCP-Client

## Erscheinungsbild

theme-system = System
theme-light = Hell
theme-dark = Dunkel

## Sprache

language-autonym = Deutsch
language-selector-label = Sprache
language-system = System ({ $language })

## Das dritte Regal (Spezifikation §0.1, Regel 3)

report-not-established-title = Nicht belegt
report-not-established-vendor-detector-evasion = Umgehung des herstellereigenen Detektors — nicht geprüft, ein Orakel dafür gibt es nicht
report-not-established-human-authorship = menschliche Urheberschaft — von keiner Prüfung dieses Werkzeugs belegt
report-not-established-unknown-mark-schemes = Markierungen in Verfahren, die dieser Build nicht umsetzt — es wurde nicht danach gesucht
report-not-established-invisible-pixel-marks = unsichtbare Markierungen in den Pixeln des Bildes — nicht gesucht, nicht entfernt

unicode-class-zero-width = breitenloses Zeichen
unicode-class-zwj = breitenloser Verbinder
unicode-class-bidi-control = Steuerzeichen der Schreibrichtung
unicode-class-tag-character = Tag-Zeichen
unicode-class-variation-selector = Variantenselektor
unicode-class-soft-hyphen = bedingter Trennstrich
unicode-class-exotic-space = ungewöhnliches Leerzeichen
unicode-class-noncharacter = Nichtzeichen
unicode-class-private-use = Zeichen für private Nutzung
unicode-class-default-ignorable = ignorierbares Formatzeichen
unicode-class-homoglyph = Buchstabe aus einer anderen Schrift

confidence-confirmed = bestätigt
confidence-probable = wahrscheinlich
confidence-informational = zur Information
confidence-likely-false-positive = wahrscheinlich keine Markierung

## Menüleiste

tray-show = { -brand-name } anzeigen
tray-panel = Panel anzeigen
tray-panel-hide = Panel ausblenden
tray-clean-clipboard = Zwischenablage säubern — noch nicht
tray-unload-model = Modell entladen
tray-appearance = Erscheinungsbild
tray-quit = { -brand-name } beenden

## Kommandozeile

cli-about = Entfernt KI-Herkunftsmarkierungen aus Ihren eigenen Texten und Bildern

cli-help-usage = Aufruf:
cli-help-commands = Befehle:
cli-help-arguments = Argumente:
cli-help-options = Optionen:
cli-help-print-help = Hilfe anzeigen
cli-help-print-version = Version anzeigen
cli-command-help = Diese Meldung anzeigen, oder die Hilfe zum angegebenen Befehl.

cli-command-inspect = Meldet, was in einem Dokument oder in einem PNG-, JPEG- oder WebP-Bild steckt — in seinen Metadaten, und ein sichtbares Zeichen in seinen Pixeln, das ein bekanntes Profil beschreibt —, ohne es zu ändern. Nach unsichtbaren Zeichen in den Pixeln wird nicht gesucht.
cli-command-clean = Nur { -layer-a }: deterministisch, nachprüfbar, ohne Modell. Ein PNG-, JPEG- oder WebP-Bild verliert seine Metadaten mit KI-Herkunft; ist das alles, bleiben seine Bilddaten Byte für Byte erhalten. Ein nachgewiesenes sichtbares Zeichen wird entfernt, und das Bild wird dann neu geschrieben — ein JPEG mit Qualität 95, ein verlustbehaftetes WebP verlustfrei. Unsichtbare Zeichen in den Pixeln bleiben.
cli-command-rewrite = { -layer-a }, dann ein Umschreiben durch das Modell, dann wieder { -layer-a }.
cli-command-models = Die Modelle auf diesem Rechner verwalten: die Downloads aus dem Katalog und die von Ihnen hinzugefügten.
cli-command-models-list = Jedes Modell im Katalog auflisten, was davon auf diesem Rechner liegt und ob es passt.
cli-command-models-pull = Ein Modell anhand seiner Id herunterladen, eine Teildatei wird fortgesetzt.
cli-command-models-verify = Ein Modell vollständig neu hashen: ein Katalogmodell gegen den Katalog, ein von Ihnen hinzugefügtes gegen die beim Hinzufügen festgehaltene Prüfsumme. Exit 1, wenn es nicht passt oder fehlt.
cli-command-models-rm = Ein installiertes Modell löschen.
cli-command-models-add = Eine GGUF-Datei hinzufügen, die der Katalog nicht hat: ihren Header lesen, sie einmal hashen und unter einer Id festhalten. Die Datei wird nie verschoben oder kopiert.
cli-command-models-forget = Ein von Ihnen hinzugefügtes Modell vergessen. Die Datei wird nie gelöscht.
cli-command-models-inspect = Ein Modell auf Hugging Face ansehen, bevor etwas heruntergeladen wird: seine Dateien beim Commit, auf dem die Revision des Links steht, mit Größen und Prüfsummen, und — aus dem Anfang einer GGUF gelesen — was es ist, ob dieser Build mit ihm sprechen kann und ob es auf diesen Rechner passt. Lädt nichts herunter und hält nichts fest.
cli-command-audit = Einen Ordner durchlaufen und jede Textdatei darin mit Funden melden, und jedes PNG, JPEG oder WebP, dessen Metadaten KI-Herkunft tragen oder dessen Pixel ein sichtbares Zeichen tragen, für Pre-Commit-Hooks und CI. Nach unsichtbaren Zeichen in den Pixeln wird nicht gesucht. Exit 3, sobald eine Datei nicht gelesen werden konnte — auch wenn andere Funde hatten: Ein Scan mit einer Lücke ist nicht vollständig.

cli-arg-path-or-stdin = Zu lesende Datei, oder `-` für die Standardeingabe.
cli-arg-path = Zu lesende Datei.
cli-arg-link = Ein Modell auf Hugging Face: https://huggingface.co/<Besitzer>/<Repository>, der Link einer Datei, hf://<Besitzer>/<Repository>@<Commit>/<Datei> oder <Besitzer>/<Repository>.
cli-arg-file = Welche Datei des Repositorys gelesen wird, wenn es mehr als eine GGUF enthält.
cli-arg-entry = Einen Entwurf des Katalogeintrags für die Datei auf die Standardausgabe schreiben, den Rest auf die Standardfehlerausgabe.
cli-arg-out = Ausgabedatei, oder `-` für die Standardausgabe. Standard ist `<name>.cleaned.<ext>` neben der Eingabe — nie über eine, die schon da ist —, und die Standardausgabe, wenn die Eingabe die Standardeingabe ist; direktes Überschreiben braucht ein ausdrückliches Flag und ist nie der Standard.
cli-arg-nfkc = NFKC-Normalisierung anwenden (standardmäßig aus — sie ändert mehr als nur Herkunftsmarkierungen).
cli-arg-aggressive = Auch einen Buchstaben aus einer anderen Schrift innerhalb eines Wortes ersetzen (ein Homoglyph). Gemeldet werden solche Buchstaben in jedem Fall; höhere Falsch-positiv-Rate, deshalb nur auf Wunsch.
cli-arg-json = Maschinenlesbares JSON statt Fließtext.
cli-arg-tactic = Wie das Modell gefragt wird: paraphrase (Standard), humanize oder back_translate. structural und code gibt es in dieser Version nicht.
cli-arg-candidates = Kandidaten je Abschnitt. Ohne Angabe entscheidet, wer umschreibt: 1 für ein Modell allein auf dem Prozessor dieses Rechners, 2 für eines auf einer Grafikkarte oder einen Endpunkt.
cli-arg-rounds = Höchstzahl der Durchgänge je Abschnitt. Ohne Angabe bis zu 2, und der zweite nur, wenn kein Kandidat des ersten bestanden hat.
cli-arg-intensity = Wie weit paraphrase und humanize sich vom Wortlaut entfernen dürfen: light, moderate (Standard) oder strong.
cli-arg-format = Was der Text ist: plain, markdown oder html. Ohne Angabe das, was die Datei ist; für alles andere plain. In markdown und html wird nur der Fließtext umgeschrieben.
cli-arg-prompts = Eine JSON-Datei mit Vorlagenzeilen über denen, die die Anwendung gespeichert hat — der Schlüssel einer Zeile und entweder ihr gespeicherter Wert oder der Text der Vorlage —, oder eine Datei, in die ein Vorlagenprofil exportiert wurde. Eine Vorlage, die eine Regel bricht, hält den Lauf an, bevor etwas gesendet wird.
cli-arg-profile = Ein Vorlagenprofil, mit dem statt der von der Anwendung gespeicherten Vorlagen umgeschrieben wird: die ID eines eingebauten — shipped oder keep-voice — oder die ID oder der Name eines auf der Seite „Umschreiben“ gespeicherten, gelesen aus der Datenbank der Anwendung, in die nichts geschrieben wird. --prompts legt seine Vorlagen darüber.
cli-arg-seed = Der Basis-Seed. Ohne Angabe bekommt jeder Lauf einen neuen, und ein erneuter Lauf schreibt anders um; der Seed aus einem Bericht, zurückgegeben, wiederholt einen Lauf auf einem Modell dieses Rechners.
cli-arg-id = Die Id eines Modells: aus dem Katalog oder eines von Ihnen hinzugefügten (user-…).
cli-arg-model-path = Die GGUF-Datei, die hinzugefügt werden soll.
cli-arg-name = Wie es heißen soll. Standardmäßig der Name, den die Datei sich selbst gibt.
cli-arg-role = Wofür es da ist: rewrite, der einzige Zweck, für den diese Version Modelle hinzufügt.
cli-arg-ctx = Das Kontextfenster, mit dem es geladen wird, in Token.
cli-arg-dir = Zu durchlaufendes Verzeichnis.
cli-arg-sarif = SARIF-Ausgabe für Code-Scanning-Dashboards.
cli-arg-in-place = Die Datei durch ihren bereinigten Text oder ihr bereinigtes Bild ersetzen. Das Original wird vorher daneben als `<name>.original.<ext>` beiseitegelegt, und ein bereits vorhandenes Original wird nie überschrieben: Der Lauf verweigert dann. Wenn nichts zu ändern ist, wird nichts angefasst.
cli-arg-all-metadata = Für ein Bild: jeden Metadatenblock entfernen, nicht nur die KI-Herkunft — auch Kameradaten (EXIF, mit der Ausrichtung, auf die sich ein Bild verlassen kann, um aufrecht zu erscheinen), XMP, IPTC, Kommentare. Farbprofile bleiben in jedem Fall erhalten: Ohne eines sieht das Bild anders aus. Nicht für Text.
cli-arg-no-original = Mit --in-place: keine Kopie des Originals behalten — für Dateien unter Versionsverwaltung, deren Historie die Kopie ist.
cli-arg-language = Sprache für Meldungen und Hilfe, als BCP-47-Tag wie de oder ru. Hat Vorrang vor WIPEMARK_LANG, der in den Einstellungen gespeicherten Sprache und dem Betriebssystem, in dieser Reihenfolge.

cli-report-stdin = Standardeingabe
cli-report-none = { $source }: Keines der Zeichen, nach denen diese Version sucht, wurde gefunden.
cli-report-noted = { $source }: { $count ->
        [one] ein Zeichen gefunden, und es ist wahrscheinlich keine Markierung.
       *[other] { $count } Zeichen gefunden, und keines davon ist wahrscheinlich eine Markierung.
    }
cli-report-suspicious = { $source }: { $count ->
        [one] ein Zeichen gefunden, und es sieht nach einer Markierung aus.
       *[other] { $count } Zeichen gefunden, und mindestens eines davon sieht nach einer Markierung aus.
    }
cli-report-would-remove = Würde entfernt:
cli-report-would-replace = Würde ersetzt:
cli-report-would-keep = Würde behalten:
cli-report-removed = Entfernt:
cli-report-replaced = Ersetzt:
cli-report-kept = Behalten:
cli-report-row = { $character } · { $class } · { $confidence } · { $count ->
        [one] einmal, bei Byte { $positions }
       *[other] { $count }-mal, bei den Bytes { $positions }
    }
cli-report-more = { $shown } und { $more } weitere
cli-report-homoglyphs-kept = Buchstaben aus einer anderen Schrift wurden gefunden und nicht ersetzt; clean ersetzt sie nur mit --aggressive, jeweils durch den gleich aussehenden Buchstaben der eigenen Schrift des Wortes.
cli-report-offsets = Die Byte-Positionen zählen den Text als UTF-8; die Eingabe war { $encoding }.
cli-report-unicode = Geprüft gegen Unicode { $version }.
cli-clean-written = Das Ergebnis steht in { $path }.
cli-clean-untouched = { $source } selbst wurde nicht verändert.
cli-clean-nfkc = Zusätzlich wurde die NFKC-Normalisierung angewendet; was sie freigelegt hat, wurde in weiteren Durchgängen bereinigt, und --json zählt es ohne Positionen.
cli-clean-later = { $count ->
        [one] Ein weiteres Zeichen, das NFKC freigelegt hat, wurde in einem weiteren Durchgang entfernt oder ersetzt; es hat keine Position in der Eingabe, daher kann eine Zeile oben es noch als behalten aufführen.
       *[other] { $count } weitere Zeichen, die NFKC freigelegt hat, wurden in weiteren Durchgängen entfernt oder ersetzt; sie haben keine Position in der Eingabe, daher kann eine Zeile oben sie noch als behalten aufführen.
    }
cli-no-such-file = { $path } existiert nicht.
cli-is-a-folder = { $path } ist ein Ordner. inspect und clean lesen eine Datei oder die Standardeingabe; audit durchläuft einen Ordner.
cli-out-is-a-folder = --out nennt einen Ordner, { $path }. Erwartet wird der Name einer Datei.
cli-out-is-input = --out nennt die Datei, die gelesen wird, { $path }. Um die Datei zu ersetzen, gibt es --in-place, das das Original vorher beiseitelegt.
cli-unreadable = { $path } konnte nicht gelesen werden: { $reason }. Nicht gelesen heißt nicht sauber.
cli-not-text = { $path }: Der Inhalt ist { $format }, kein Text, also hat die { -layer-a } hier nichts zu lesen. Nicht gelesen heißt nicht sauber.
cli-not-text-unknown = { $path } ist in keiner Kodierung Text, die diese Version liest. Nicht gelesen heißt nicht sauber.
cli-unnamed-encoding = { $path } ist Text in einer 8-Bit-Kodierung, die diese Version nicht benennt. Als UTF-8 speichern und erneut ausführen; bis dahin ist die Datei nicht gelesen, und nicht gelesen heißt nicht sauber.
cli-invalid-encoding = { $path } ist bei Byte { $offset } kein gültiges { $encoding }. Nicht gelesen heißt nicht sauber.
cli-name-disagrees = { $path }: Der Name verspricht { $named }, der Inhalt ist { $found }; gelesen wurde nach dem Inhalt.
cli-write-failed = { $path } konnte nicht geschrieben werden: { $reason }. Das Ergebnis wurde nicht gespeichert.

cli-in-place-stdin = --in-place ersetzt eine Datei, und die Standardeingabe ist keine. Eine Datei nennen oder das Ergebnis mit --out schreiben.
cli-in-place-link = { $path } ist ein symbolischer Link. --in-place ersetzt Dateien, keine Links; auf die Datei anwenden, auf die der Link zeigt.
cli-in-place-original-exists = { $original } existiert bereits, und ein früher beiseitegelegtes Original wird nie überschrieben. { $path } wurde nicht geändert. { $original } woandershin verschieben oder mit --no-original ausführen.
cli-in-place-set-aside-failed = { $path } konnte nicht als { $original } beiseitegelegt werden: { $reason }. Nichts wurde geändert.
cli-in-place-write-failed = Der bereinigte Text konnte nicht nach { $path } geschrieben werden: { $reason }. { $path } wurde nicht geändert.
cli-in-place-stranded = Der bereinigte Text konnte nicht nach { $path } geschrieben werden ({ $reason }), und das Original konnte nicht zurückgelegt werden ({ $restore }). Das Original liegt jetzt unter { $original }.
cli-in-place-original = Das Original wurde als { $original } beiseitegelegt.
cli-in-place-no-original = Keine Kopie des Originals wurde behalten (--no-original).
cli-in-place-unchanged = { $source }: Es war nichts zu ändern, die Datei wurde also nicht angefasst und kein Original beiseitegelegt.

cli-audit-not-a-folder = { $path } ist kein Ordner. audit durchläuft einen Ordner; inspect und clean lesen eine Datei.
cli-audit-file = { $path }: { $count ->
        [one] { $count } Fund
       *[other] { $count } Funde
    } ({ $classes })
cli-audit-summary = { $root }: gescannt { $scanned } · mit Funden { $findings } · übersprungen { $skipped } · nicht lesbar { $unreadable }
cli-audit-unreadable-title = Nicht lesbar, also nicht als sauber gezeigt:
cli-audit-image-visible = { $path }: { $count ->
    [one] eine sichtbare Markierung
   *[other] { $count } sichtbare Markierungen
} ({ $profiles })
cli-audit-image = { $path }: { $container }, { $count ->
        [one] ein Block
       *[other] { $count } Blöcke
    } mit KI-Herkunft ({ $kinds })

cli-image-none = { $source }: { $container }, keine Metadatenblöcke.
cli-image-noted = { $source }: { $container }, { $count ->
        [one] ein Metadatenblock, und er weist nicht auf KI-Herkunft hin.
       *[other] { $count } Metadatenblöcke, und keiner davon weist auf KI-Herkunft hin.
    }
cli-image-ai = { $source }: { $container }, { $count ->
        [one] ein Metadatenblock
       *[other] { $count } Metadatenblöcke
    }, { $ai ->
        [one] einer davon mit KI-Herkunft.
       *[other] { $ai } davon mit KI-Herkunft.
    }
cli-image-row = { $where } · { $kind } · ab Byte { $offset } · { $length ->
        [one] { $size } Byte
       *[other] { $size } Bytes
    }
cli-image-evidence = { $signal }, in { $field }: { $matched }
cli-image-evidence-generator = { $signal } ({ $generator }), in { $field }: { $matched }
cli-image-rendering = Farbinformationen (ein ICC-Profil, Gamma, sRGB) bleiben in jedem Fall erhalten: Ohne sie sähe das Bild anders aus.
cli-image-exif-removed = Ein EXIF-Block nannte einen Bildgenerator und wurde deshalb ganz entfernt, samt den Kameradaten darin.
cli-image-all-metadata = --all-metadata hat auch die Kameradaten entfernt.
cli-image-orientation-removed = Die Drehung des Bildes stand in den entfernten Kameradaten: Ein Programm, das es aufrecht gezeigt hat, zeigt es jetzt so, wie es gespeichert ist – gedreht oder gespiegelt.
cli-image-pixels = Die Pixel wurden auf die sichtbaren Markierungen geprüft, die diese Version kennt. Markierungen, die kein Auge sieht, werden nicht gesucht, und nichts hier sagt, dass das Bild keine trägt.
cli-image-visible-title = Sichtbare Markierungen
cli-image-visible-none = In den Pixeln wurde keine sichtbare Markierung gefunden, die diese Version kennt.
cli-image-visible-row = { $profile } ({ $vendor }, { $product }) · { $width }×{ $height } bei { $x },{ $y } · { $placed }
cli-image-visible-placed-row = an ihrer bekannten Stelle
cli-image-visible-placed-searched = durch Suchen gefunden
cli-image-visible-proved = belegt: Korrelation { $ncc }, Stärke { $gain }, Kantenanteil { $ratio }
cli-image-visible-refused = gesehen, nicht belegt: { $reason }
cli-image-refusal-transparent = das Bild ist unter der Markierung nicht deckend
cli-image-refusal-opaque = die Markierung ist überall deckend ({ $holes } Pixel), und darunter lässt sich nichts zurückgewinnen
cli-image-refusal-gain = ihre Kanten verschwinden bei einer Stärke von { $k }, nicht bei ihrer eigenen
cli-image-refusal-edges = nach dem Entfernen bliebe { $ratio } ihres Umrisses
cli-image-refusal-out-of-range = das Entfernen würde { $share } der Werte aus dem Wertebereich schieben
cli-image-visible-restored = { $profile }: { $changed } Pixel wiederhergestellt.
cli-image-visible-exact = Die wiederhergestellten Pixel sind die ursprünglichen Werte bis auf eine Stufe.
cli-image-visible-inexact = Das Bild war verlustbehaftet gespeichert; die Wiederherstellung ist so nah, wie die gespeicherten Werte es erlauben, aber nicht exakt.
cli-image-visible-holes = { $holes } Pixel unter einem deckenden Teil der Markierung ließen sich nicht zurückgewinnen und blieben, wie sie waren.
cli-image-visible-outline = Entlang ihres Randes ist ein Umriss der Markierung geblieben — im Mittel { $levels } Stufen vom Bild um sie herum im am stärksten abweichenden Farbkanal, { $share } % ihrer Kontur —, mehr als diese Version zulässt, daher gilt die Markierung als noch im Ergebnis.
cli-image-visible-texture = Entlang des Randes der Markierung ist eine Körnung geblieben — beim 95. Perzentil liegen ihre Pixel { $levels } Stufen von ihren Nachbarn, im Bild um sie herum { $around } —, mehr als diese Version zulässt, daher gilt die Markierung als noch im Ergebnis.
cli-image-visible-smoothed = Die wiederhergestellte Fläche ist glatter als das Bild um sie herum — beim 95. Perzentil liegen ihre Pixel { $levels } Stufen von ihren Nachbarn, im Bild um sie herum { $around } —, weniger als diese Version zulässt, daher gilt die Markierung als noch im Ergebnis.
cli-image-visible-clamped = { $clamped ->
        [one] Beim Umkehren der Überblendung fiel { $clamped } Wert aus dem Wertebereich und wurde begrenzt, daher ist die Wiederherstellung nicht exakt.
       *[other] Beim Umkehren der Überblendung fielen { $clamped } Werte aus dem Wertebereich und wurden begrenzt, daher ist die Wiederherstellung nicht exakt.
    }
cli-image-visible-fitted = Die Deckkraftkarte der Markierung wurde an echten Ausgaben gemessen und nicht vom Hersteller übernommen, daher wird keine exakte Wiederherstellung behauptet.
cli-image-visible-resampled = Die Markierung stand nicht an der Stelle und in der Größe, für die ihre Karte gezeichnet ist; die Karte wurde umgerechnet, daher wird keine exakte Wiederherstellung behauptet.
cli-image-visible-searched = Die Markierung wurde von der Suche gefunden, nicht an der Stelle, die ihr Profil nennt, daher wird keine exakte Wiederherstellung behauptet.
cli-image-visible-residual = Entlang ihres schwachen Randes liegt die wiederhergestellte Markierung im Mittel { $levels } Stufen vom Bild um sie herum, im am stärksten abweichenden Farbkanal.
cli-image-visible-left = Eine sichtbare Markierung wurde gefunden und ist noch im Ergebnis.
cli-image-visible-not-restorable = Diese Art Bild (ein CMYK-JPEG) schreibt diese Version nicht zurück, daher blieb die Markierung.
cli-image-visible-not-examined-animated = Ein animiertes Bild: Seine Einzelbilder wurden nicht auf sichtbare Markierungen geprüft, nur seine Metadaten. Nicht geprüft ist nicht sauber.
cli-image-visible-not-examined-catalogue = Der Katalog sichtbarer Markierungen dieses Builds wurde nicht geladen, daher wurden die Pixel nicht geprüft. Nicht geprüft ist nicht sauber.
cli-image-visible-not-examined-decode = Die Pixel des Bildes ließen sich nicht dekodieren, daher wurden sie nicht auf sichtbare Markierungen geprüft. Nicht gelesen ist nicht sauber.
cli-image-encoded-jpeg = Das Bild wurde als JPEG mit Qualität { $quality } neu kodiert.
cli-image-encoded-webp = Das Bild wurde als verlustfreies WebP geschrieben.
cli-image-encoded-webp-from-lossy = Das Bild war verlustbehaftetes WebP und wurde als verlustfreies WebP geschrieben: Die Datei ist größer, und kein weiterer Verlust kam hinzu.
cli-image-encoded-png = Das PNG wurde mit den wiederhergestellten Pixeln neu geschrieben.
cli-image-encoded-png-colour = Der Farbtyp des PNG hat sich geändert: Die wiederhergestellten Farben passten nicht in den ursprünglichen.
cli-image-encoded-png-interlace = Das PNG wurde ohne Zeilensprung geschrieben.
cli-image-proof-failed = { $path }: Das Ergebnis hat seine eigene Prüfung nicht bestanden, daher wurde nichts geschrieben. Das ist ein Fehler dieser Version.
cli-image-encode-failed = { $path }: Das wiederhergestellte Bild ließ sich nicht zurückschreiben. Nichts wurde geschrieben.

cli-image-not-yet = { $path }: { $container }-Bilder sind in dieser Version noch nicht dabei. Es wurden keine Metadaten gelesen und nichts geschrieben.
cli-image-unknown = { $path }: Diese Bytes sind kein Bild, das diese Version öffnet. Nichts wurde geschrieben.
cli-image-multi-picture = { $path } enthält nach dem ersten Bild weitere (MPF), und dieses Entfernen würde deren Index falsch machen: Metadaten hinter dem Index würden sie verschieben, oder der Index ließ sich nicht lesen, um ihn zu berichtigen. Nichts wurde geschrieben.
cli-image-reframe = { $path }: Die Pixel des Bildes haben sich geändert, und diese Version kann sie nicht in diese Datei zurückschreiben: Sie ist animiert oder enthält einen Teil, den diese Version nicht kennt. Nichts wurde geschrieben.
cli-image-malformed = { $path } ist keine { $container }-Datei, die diese Version lesen kann: { $defect }, bei Byte { $offset }. Nicht gelesen heißt nicht sauber.
cli-image-text-flag = { $path } ist ein Bild ({ $container }), und { $flag } ist für Text. Nichts wurde geschrieben.
cli-image-all-metadata-text = { $path } ist kein Bild, und --all-metadata ist für Bilder. Nichts wurde geschrieben.
cli-image-to-terminal = Das bereinigte Bild ginge an ein Terminal. Mit -o in eine Datei schreiben oder die Standardausgabe umleiten.
cli-image-json-stdout = --json schreibt seine Antwort auf die Standardausgabe, und das Bild ginge ebenfalls dorthin; das Bild mit -o in eine Datei schreiben.
cli-image-still-marked = { $path }: Das Ergebnis trüge noch Metadaten mit KI-Herkunft, deshalb wurde es nicht geschrieben. Nicht jede Markierung ließ sich entfernen.

image-kind-c2pa = C2PA-Manifest
image-kind-exif = EXIF
image-kind-xmp = XMP
image-kind-iptc = IPTC
image-kind-generator-parameters = Generatorparameter
image-kind-other-text = Text
image-kind-rendering = Farbinformationen
image-kind-other = sonstige Metadaten

image-signal-c2pa-manifest = ein C2PA-Manifest
image-signal-c2pa-reference = ein Verweis auf ein C2PA-Manifest
image-signal-digital-source-type = ein IPTC-Digital-Source-Type, der ein Modell oder einen Algorithmus nennt
image-signal-generator-key = ein Textschlüssel, den ein Bildgenerator schreibt
image-signal-generator-text = die Signatur eines Bildgenerators

image-defect-truncated = sie endet mitten in einem Block
image-defect-bad-signature = ihre Signatur steht nicht an ihrem Platz
image-defect-header-not-first = ihr Kopf ist nicht der erste Block
image-defect-no-end = ihr fehlt die Endmarke
image-defect-bad-length = ein Block hat eine Länge, die kein Block haben kann
image-defect-bad-chunk-type = der Name eines Chunks besteht nicht aus vier Buchstaben
image-defect-bad-marker = wo eine Marke stehen muss, steht ein anderes Byte
image-defect-riff-size = ihr RIFF-Kopf gibt mehr Bytes an, als die Datei hat
image-defect-bad-text = ein Text-Chunk ist nicht wie einer aufgebaut
image-defect-inflate = ein komprimierter Text lässt sich nicht entpacken
image-defect-inflate-limit = ein komprimierter Text wird beim Entpacken größer als die Grenze, die diese Version liest

cli-models-folder = Modellordner: { $path }
cli-models-entry = { $id } · { $name } · { $roles } · { $size } · { $state } · { $fit }
cli-models-chosen = zum Umschreiben gewählt
cli-models-experimental = experimentell, nie als Vorgabe angeboten
cli-models-inspect-repo = { $repo } beim Commit { $commit }
cli-models-inspect-licence = Lizenz: { $licence }
cli-models-inspect-gated = zugangsbeschränkt ({ $gate }): Ein Konto muss die Lizenz auf Hugging Face annehmen, und der Downloader von Wipemark hat keines — er kann dieses Modell nicht herunterladen
cli-models-inspect-files = { $count ->
        [one] eine GGUF-Datei:
       *[other] { $count } GGUF-Dateien:
    }
cli-models-inspect-file = { $path } · { $size } · sha256 { $sha }
cli-models-inspect-file-unhashed = { $path } · { $size } · keine sha256 auf Hugging Face
cli-models-inspect-no-gguf = keine GGUF-Datei bei diesem Commit: Wipemark führt nur GGUF-Modelle aus
cli-models-inspect-choose = nennen Sie eine mit --file, um ihren Header zu lesen
cli-models-inspect-read = { $path }, der Header aus den ersten { $megabytes } MB gelesen:
cli-models-inspect-facts = { $architecture } · { $parameters } · { $quant } · trainiert auf { $ctx } Token
cli-models-inspect-not-stated = nicht angegeben
cli-models-inspect-memory = braucht etwa { $mb } MB bei { $ctx } Token · { $fit }
cli-models-inspect-not-offered = kein Modell zum Umschreiben: { $why }
cli-models-inspect-unread = { $path }: der Header war nicht lesbar: { $reason }
cli-models-inspect-entry = ein Entwurf für manifests/models.v1.json steht auf der Standardausgabe: quality_tier, langs und notes schreiben Sie, und er bleibt experimental, bis der Prüfstand anderes sagt
cli-models-inspect-bad-link = kein Modell auf Hugging Face: { $link } — geben Sie https://huggingface.co/<Besitzer>/<Repository>, den Link einer Datei, hf://<Besitzer>/<Repository>@<Commit>/<Datei> oder <Besitzer>/<Repository> an
cli-models-inspect-endpoint = { $var }: { $reason }
cli-models-inspect-failed = Hugging Face hat zu { $repo } nicht geantwortet: { $reason }
cli-models-inspect-not-found = { $repo }: kein solches Modell und keine solche Revision auf Hugging Face, oder kein öffentliches
cli-models-inspect-no-file = { $repo } hat beim Commit { $commit } keine Datei { $path }
cli-models-inspect-not-gguf = { $path } ist keine GGUF-Datei: Wipemark führt nur GGUF-Modelle aus
cli-models-inspect-entry-needs-file = --entry entwirft den Eintrag einer Datei: nennen Sie sie mit --file
cli-models-draft-entry = { $id } · { $name } · ein Entwurfsmodell für { $target }, nie allein verwendet · { $size } · { $state }
cli-models-draft-off = nicht verwendet: schnelleres Dekodieren ist in der Anwendung ausgeschaltet
cli-models-found-at = gefunden unter { $path }
cli-models-foreign-at = unter { $path } liegt eine fremde Datei dieses Namens, sie bleibt, wie sie ist
cli-models-foreign-part-at = unter { $path } liegt eine Teildatei, über die { -brand-name } keine Aufzeichnung hat; sie bleibt, wie sie ist
cli-models-state-present = auf diesem Rechner, entspricht dem Katalog
cli-models-state-absent = nicht heruntergeladen
cli-models-state-partial = teilweise heruntergeladen ({ $percent } %), pull setzt fort
cli-models-state-mismatch = auf diesem Rechner, entspricht aber nicht dem Katalog
cli-models-fit-fits = passt auf diesen Rechner
cli-models-fit-tight = passt auf diesen Rechner, mit wenig Reserve
cli-models-fit-too-big = braucht { $short } MB mehr Speicher, als dieser Rechner hat
cli-models-fit-unknown = ob es auf diesen Rechner passt, ist unbekannt
cli-models-size = { $gigabytes } GB
cli-models-others-title = Außerdem in diesem Ordner, nicht im Katalog — aufgelistet, nicht geprüft und nicht geladen; jede davon lässt sich mit wipemark-cli models add <Pfad> hinzufügen:
cli-models-folder-unreadable = Der Modellordner { $path } konnte nicht gelesen werden: { $reason }.
cli-models-unknown-id = { $id } steht nicht im Katalog. Seine Ids sind: { $ids }.
cli-models-pull-present = { $id } liegt bereits auf diesem Rechner und entspricht dem Katalog: { $path }
cli-models-pull-progress = { $id }: { $done } von { $total } MB ({ $percent } %)
cli-models-pull-done = { $id } wurde heruntergeladen und entspricht dem Katalog: { $path }
cli-models-pull-cancelled = { $id }: abgebrochen. Das Heruntergeladene bleibt erhalten; pull erneut ausführen, um fortzusetzen.
cli-models-pull-mismatch = { $id }: { $file } entspricht nicht dem Katalog (erwartet sha256 { $expected }, erhalten { $actual }), wurde also verworfen, die Teildatei mit ihm. Nichts wurde installiert.
cli-models-pull-no-room = { $id } braucht { $need } MB auf dem Volume mit { $path }, und { $free } MB sind frei. Nichts wurde heruntergeladen.
cli-models-pull-failed = { $id } konnte nicht heruntergeladen werden: { $reason }. Das bisher Heruntergeladene bleibt erhalten; pull erneut ausführen, um fortzusetzen.
cli-models-pull-occupied = { $id } wurde nicht heruntergeladen: { $path } ist keine Datei, die { -brand-name } heruntergeladen hat; sie bleibt, wie sie ist, und nichts wurde geholt. Verschieben Sie sie und führen Sie pull erneut aus.
cli-models-pull-occupied-part = { $id } wurde nicht heruntergeladen: { $path } ist eine Teildatei, über die { -brand-name } keine Aufzeichnung hat; sie bleibt, wie sie ist, und nichts wurde geholt. Verschieben Sie sie und führen Sie pull erneut aus.
cli-models-verify-ok = { $id } entspricht dem Katalog: Jede Datei wurde vollständig gehasht.
cli-models-verify-absent = { $id } liegt nicht auf diesem Rechner ({ $file } fehlt), entspricht also nicht dem Katalog.
cli-models-verify-mismatch = { $id }: { $file } entspricht nicht dem Katalog (erwartet sha256 { $expected }, erhalten { $actual }). pull lädt die Datei erneut herunter.
cli-models-verify-unreadable = { $id }: { $file } konnte nicht gelesen werden: { $reason }. Nicht gelesen ist nicht geprüft.
cli-models-rm-removed = { $id } wurde aus { $path } entfernt.
cli-models-rm-absent = { $id } lag nicht auf diesem Rechner; nichts wurde entfernt.
cli-models-rm-found = { $id } liegt unter { $path }, wohin { -brand-name } es nicht heruntergeladen hat; nichts wurde entfernt.
cli-models-rm-added = { $id } wurde nicht entfernt: { $path } ist auch { $added }, ein Modell, das Sie hinzugefügt haben. Führen Sie zuerst wipemark-cli models forget { $added } aus, wenn Sie die Datei entfernen wollen.
cli-models-rm-found-part = { $id } hat unter { $path } eine Teildatei, über die { -brand-name } keine Aufzeichnung hat; nichts wurde entfernt.
cli-models-rm-chosen = Es war das zum Umschreiben gewählte Modell: Die Anwendung zeigt kein gewähltes Modell, bis ein anderes ausgewählt wird. Dieser Befehl ändert diese Einstellung nicht.
cli-models-rm-failed = { $id } konnte nicht aus { $path } entfernt werden: { $reason }.
cli-models-user-entry = { $id } · { $name } · { $roles } · { $size } · { $state } · { $fit } · von Ihnen hinzugefügt: { $path }
cli-models-state-user-present = auf diesem Rechner, stimmt mit der beim Hinzufügen festgehaltenen Prüfsumme überein
cli-models-state-user-changed = seit dem Hinzufügen geändert, wird nicht geladen, bis es erneut hinzugefügt wird
cli-models-state-user-missing = nicht mehr unter seinem Pfad
cli-models-state-user-unreadable = konnte nicht gelesen werden: { $reason }
cli-models-add-done = { $id }: { $path } wurde als { $name } hinzugefügt. Seine Prüfsumme ist festgehalten; { -brand-name } kann nicht dafür bürgen, was das Modell ist.
cli-models-add-again = { $id }: { $path } wurde erneut als { $name } hinzugefügt; seine Prüfsumme ist so festgehalten, wie die Datei jetzt ist.
cli-models-add-unreadable = { $path } konnte nicht hinzugefügt werden: Sein Header ließ sich nicht lesen ({ $reason }).
cli-models-add-not-offered = { $path } wurde nicht hinzugefügt: { $why }
cli-models-add-no-database = Unter { $path } gibt es noch keine Datenbank von { -brand-name }: Öffnen Sie die Anwendung einmal und führen Sie den Befehl dann erneut aus. Nichts wurde hinzugefügt.
cli-models-add-database = In die Datenbank der Anwendung unter { $path } kann dieser Befehl nicht schreiben: { $reason }. Öffnen Sie die Anwendung einmal und führen Sie den Befehl dann erneut aus. Nichts wurde hinzugefügt.
cli-models-add-role = { $role } ist kein Zweck, für den diese Version ein Modell hinzufügt; sie fügt Modelle für rewrite hinzu.
cli-models-add-ctx = { $ctx } Token liegt außerhalb dessen, was dieses Modell nimmt: zwischen { $min } und { $max }.
cli-models-add-name = Der Name ist leer, länger als { $max } Zeichen oder enthält ein Steuerzeichen.
cli-models-add-hash-failed = { $path } konnte nicht vollständig gelesen werden: { $reason }. Nichts wurde hinzugefügt.
cli-models-add-changed = { $path } hat sich beim Lesen geändert: Header und Prüfsumme würden zwei verschiedene Dateien beschreiben. Nichts wurde hinzugefügt.
cli-models-add-progress = { $path }: { $done } von { $total } MB gelesen ({ $percent } %)
cli-models-forget-done = { $id } ({ $name }) ist vergessen. Die Datei bleibt unter { $path }: { -brand-name } löscht nie eine Datei, die es nicht heruntergeladen hat.
cli-models-forget-catalogue = { $id } ist ein Modell aus dem Katalog, keines, das Sie hinzugefügt haben: rm entfernt einen Download davon.
cli-models-user-not-downloadable = { $id } ist ein Modell, das Sie aus { $path } hinzugefügt haben: Es gibt nichts herunterzuladen oder zu entfernen. Vergessen Sie es, um es nicht mehr zu verwenden.
cli-models-unknown-model = { $id } ist weder im Katalog noch ein von Ihnen hinzugefügtes Modell. Die Ids sind: { $ids }.
cli-models-verify-user-ok = { $id } stimmt mit der beim Hinzufügen festgehaltenen Prüfsumme überein: Die Datei wurde vollständig gehasht.
cli-models-verify-user-changed = { $id }: { $path } ist nicht die Datei, die hinzugefügt wurde — ihre Prüfsumme weicht ab. Fügen Sie sie erneut hinzu, um sie so zu verwenden, wie sie jetzt ist.
cli-models-verify-user-missing = { $id }: { $path } ist nicht mehr da.
cli-models-verify-user-unreadable = { $id }: { $path } konnte nicht gelesen werden: { $reason }. Nicht gelesen ist nicht geprüft.

cli-unknown-language = unbekannte Sprache `{ $requested }`, es wird zurückgefallen. Verfügbar: { $available }

cli-rewrite-tactic-structural = Die Taktik structural schreibt ein Dokument aus einer Gliederung neu und ist in dieser Version nicht dabei. Nichts wurde umgeschrieben.
cli-rewrite-tactic-code = Die Taktik code gibt es in dieser Version nicht. Nichts wurde umgeschrieben.
cli-rewrite-needs-app-endpoint = Das Umschreiben ist auf einen Endpunkt eingestellt, und die Kommandozeile erreicht einen nur über die laufende Anwendung { -brand-name }. Starten Sie sie und führen Sie dies erneut aus — oder lassen Sie auf ihrer Seite „Engine“ ein Modell auf diesem Rechner umschreiben. Nichts wurde umgeschrieben.
cli-rewrite-needs-app-fallback = Das zum Umschreiben gewählte Modell ist nicht auf diesem Rechner, und der Endpunkt, der stattdessen antworten soll, ist nur über die laufende Anwendung { -brand-name } erreichbar. Laden Sie das Modell herunter, oder starten Sie die Anwendung und führen Sie dies erneut aus. Nichts wurde umgeschrieben.
cli-rewrite-no-model = Es ist kein Modell auf diesem Rechner zum Umschreiben gewählt. Laden Sie eines mit wipemark-cli models pull und wählen Sie es auf der Seite „Modelle“ der Anwendung — oder starten Sie die Anwendung mit einem zuständigen Endpunkt. Nichts wurde umgeschrieben.
cli-rewrite-model-not-here = Das zum Umschreiben gewählte Modell, { $id }, ist nicht vollständig auf diesem Rechner; wipemark-cli models pull { $id } holt es. Nichts wurde umgeschrieben.
cli-rewrite-added-model-not-here = Das zum Umschreiben gewählte Modell, { $id }, haben Sie hinzugefügt, und seine Datei hat sich geändert oder ist weg; wipemark-cli models verify { $id } sagt, was davon zutrifft. Nichts wurde umgeschrieben.
cli-rewrite-process-not-set-up = Zum Umschreiben ist eine { $engine }-Engine eingestellt, und für sie ist keine Startkonfiguration angegeben. Geben Sie eine in den Einstellungen der Anwendung an, oder wählen Sie, wer sonst umschreibt. Nichts wurde umgeschrieben.
cli-rewrite-process-mismatch = Zum Umschreiben ist eine { $engine }-Engine eingestellt, und die für sie angegebene Startkonfiguration startet eine { $starts }-Engine: { $config }. Zu unterscheiden sind sie am Modell: Das von Basalt ist eine .basalt-Datei. Geben Sie in den Einstellungen der Anwendung eine Startkonfiguration für { $engine } an, oder wählen Sie, wer sonst umschreibt. Nichts wurde umgeschrieben.
cli-rewrite-basalt-no-card = Zum Umschreiben ist eine Basalt-Engine eingestellt, die nur auf einer NVIDIA-Blackwell-Karte (RTX-50-Serie) läuft. Auf diesem Rechner wurde keine gefunden. Wählen Sie in den Einstellungen der Anwendung, wer sonst umschreibt. Nichts wurde umgeschrieben.
cli-rewrite-unavailable = Nichts wurde umgeschrieben: { $reason }
cli-rewrite-failed = Nichts wurde umgeschrieben: Der Auftrag ist fehlgeschlagen ({ $reason }).
cli-rewrite-cancelled = Abgebrochen. Nichts wurde geschrieben.
cli-rewrite-lost = Die Anwendung hat aufgehört zu antworten, bevor die Umschreibung zurückkam. Nichts wurde geschrieben. Wurde die Anwendung geschlossen oder beendet, wird diese Umschreibung nicht fertig — führen Sie den Befehl noch einmal aus.
cli-rewrite-app-refused = Die laufende Anwendung hat nicht umgeschrieben: { $reason }
cli-rewrite-served-app = Umgeschrieben von der laufenden Anwendung { -brand-name }, mit ihrer zuständigen Engine.
cli-rewrite-served-here = Umgeschrieben von diesem Befehl, mit dem zum Umschreiben gewählten Modell.
cli-rewrite-price = { $calls ->
        [one] Das Modell wird höchstens einmal gefragt, für etwa { $tokens } Token.
       *[other] Das Modell wird höchstens { $calls }-mal gefragt — { $expected }-mal, wenn jeder Absatz sofort besteht — für etwa { $tokens } Token.
    }
cli-rewrite-progress = Absatz { $chunk } von { $chunks } · Kandidat { $candidate } von { $candidates } · Durchgang { $round } von { $rounds }
cli-rewrite-summary = { $chunks ->
        [0] Es enthielt keinen Fließtext zum Umschreiben; Code, Überschriften und Auszeichnung bleiben, wie sie sind.
        [one] { $rewritten } von einem Absatz wurde umgeschrieben.
       *[other] { $rewritten } von { $chunks } Absätzen wurden umgeschrieben.
    }
cli-rewrite-kept = { $kept ->
        [one] Ein Absatz behält sein bereinigtes Original: Kein Kandidat dafür hat die Prüfungen bestanden. Nicht alles wurde umgeschrieben, deshalb ist der Exit-Code 3.
       *[other] { $kept } Absätze behalten ihr bereinigtes Original: Kein Kandidat dafür hat die Prüfungen bestanden. Nicht alles wurde umgeschrieben, deshalb ist der Exit-Code 3.
    }
cli-rewrite-not-rewritten = Nichts wurde umgeschrieben: { $why }. Nichts wurde geschrieben, und der Exit-Code ist 2.
cli-rewrite-attempts = { $attempts ->
        [one] Das Modell schrieb einen Kandidaten; abgelehnt: { $rejected }.
       *[other] Das Modell schrieb { $attempts } Kandidaten; abgelehnt: { $rejected }.
    }
cli-rewrite-best-effort = Umschreiben geschieht nach bestem Bemühen: Es ändert den Wortlaut, und was es nicht feststellt, steht unten.
cli-rewrite-seed = Basis-Seed { $seed }; --seed { $seed } wiederholt diesen Lauf auf einem Modell dieses Rechners.
cli-prompts-unreadable = Die Vorlagendatei { $path } konnte nicht gelesen werden: { $reason }. Nichts wurde umgeschrieben.
cli-prompts-not-rows = Die Vorlagendatei { $path } ist kein JSON-Objekt aus Vorlagenzeilen ({ $reason }). Nichts wurde umgeschrieben.
cli-prompts-unknown-row = Die Vorlagendatei { $path } nennt { $key }, und diese Vorlagenzeile gibt es in dieser Version nicht. Nichts wurde umgeschrieben.
cli-prompts-invalid = Die Vorlage { $key } in { $path } bricht die Regel { $rule }. Nichts wurde umgeschrieben.
cli-profile-unknown = Es gibt kein Vorlagenprofil { $profile }: Die eingebauten sind shipped und keep-voice, die gespeicherten stehen auf der Seite „Umschreiben“. Nichts wurde umgeschrieben.
cli-profile-refused = Das Vorlagenprofil { $profile } lässt sich nicht verwenden: { $reason }. Nichts wurde umgeschrieben.
cli-prompts-file-refused = Die Vorlagendatei { $path } lässt sich nicht verwenden: { $reason }. Nichts wurde umgeschrieben.

## The windows clean (E7)

toolbar-clean-all = Alles bereinigen
toolbar-clean-all-tooltip = Jede wartende Zeile bereinigen, die sich bereinigen lässt – eine nach der anderen, in der Reihenfolge ihres Eintreffens. Ausgegraut, solange es keine gibt.
queue-column-status = Status
queue-status-waiting = Nicht begonnen
queue-status-waiting-tooltip = Noch wurde nichts damit angefragt, und nichts geschieht, bis Sie es anfragen: „Bereinigen“ oder „Umschreiben“ in seiner Zeile, oder „Alles bereinigen“ und „Alle umschreiben“ in der Werkzeugleiste. „Einstellungen › Allgemein › Eingang verarbeiten“ kann es beim Eintreffen tun.
queue-status-unable = Nicht bereinigbar
queue-status-queued = Zum Bereinigen eingereiht
queue-status-queued-tooltip = Wartet auf die Bereinigung davor: Es wird immer eines nach dem anderen bereinigt, in der verlangten Reihenfolge.
queue-status-cleaning = Wird bereinigt…
queue-status-cleaning-tooltip = Wird gerade bereinigt. Geschrieben wird erst, wenn es fertig ist.
queue-status-nothing-found = Keine Markierungen gefunden
queue-status-cleaned = Bereinigt
queue-status-partly = Teilweise bereinigt
queue-status-cleaned-edited = Bereinigt, dann bearbeitet
queue-status-partly-edited = Teilweise bereinigt, dann bearbeitet
queue-status-edited-tooltip = Danach im Vergleichsfenster von Hand bearbeitet und wie getippt gespeichert: Nichts hat die Änderungen auf Markierungen geprüft.
queue-status-not-cleaned = Nicht bereinigt
queue-status-failed = Bereinigen fehlgeschlagen
queue-action-clean = Bereinigen
queue-action-clean-done = Das wurde schon bereinigt.
queue-action-clean-busy = Das steht schon zur Bereinigung an.
queue-action-open-result = Ergebnis öffnen
queue-action-reveal-result = Ergebnis im Ordner zeigen
queue-action-copy-result = Ergebnis kopieren
queue-action-copy-result-image = Ergebnisbild kopieren
queue-went-written = Geschrieben als { $name }
queue-went-replaced = Über das vorhandene { $name } geschrieben
queue-went-in-place = Anstelle der Datei geschrieben
queue-went-set-aside = Original beiseitegelegt als { $name }
queue-went-kept = Aufbewahrt in { $folder }
queue-went-as-text = Der bereinigte Text liegt bereit: „Ergebnis kopieren“ steht im Menü „Aktionen“.
queue-went-nothing = Nichts wurde geschrieben.
status-cleaning = Bereinige { $current } von { $total }
clean-said-nothing-found = Geprüft: keine unsichtbaren Markierungen und keine KI-Herkunftsangaben gefunden, also gab es nichts zu entfernen, und kein Ergebnis wurde geschrieben. Die Datei selbst wurde gefunden und gelesen.
clean-said-cleaned-text = { $count ->
        [one] Ein Zeichen wurde entfernt oder ersetzt.
       *[other] { $count } Zeichen wurden entfernt oder ersetzt.
    }
clean-said-cleaned-picture = Was das Bild als von KI gemacht kennzeichnete, wurde entfernt.
clean-said-partly-kept = Gefunden wurde etwas, das bei den Standardeinstellungen bleibt – ein Buchstabe aus einem anderen Alphabet, der wie ein lateinischer aussieht –, also wurde nichts geändert.
clean-said-partly-mark = Ein sichtbares Zeichen ist noch im Bild: Es ließ sich nicht ganz entfernen.
clean-said-partly-animated = Die Einzelbilder eines animierten Bildes werden nicht auf ein sichtbares Zeichen geprüft; eines dort ist weder gefunden noch ausgeschlossen.
clean-said-partly-unexamined = Die Pixel des Bildes ließen sich nicht prüfen; ein sichtbares Zeichen dort ist weder gefunden noch ausgeschlossen.
clean-refused-not-yet = { $format }-Bilder werden in dieser Version noch nicht gelesen.
clean-refused-folder = Ein Ordner wird nicht als Ganzes bereinigt; legen Sie stattdessen die Dateien darin ab.
clean-refused-kind = Weder die Textbereinigung noch die Bildbereinigung liest so etwas: { $what }.
clean-refused-unnamed-encoding = Die Zeichen sind in einer Kodierung, die sich nicht benennen ließ, und eine Kodierung wird nie geraten.
clean-refused-unread = Aus dem Inhalt ließ sich nichts feststellen, und ein Name allein reicht zum Bereinigen nicht.
clean-refused-too-big = Mit { $size } ist das mehr, als ein Fenster bereinigt; die Grenze liegt bei { $limit }.
clean-refused-unreadable = Es ließ sich nicht lesen.
clean-refused-undecodable = An Byte { $offset } ist es kein gültiges { $encoding }, also wurde nichts geändert.
clean-refused-picture-unknown = Das ist kein Bild, das diese Version lesen kann.
clean-refused-picture-malformed = Das ist keine { $format }-Datei, die diese Version lesen kann: Sie ist an Byte { $offset } beschädigt. Nicht gelesen heißt nicht sauber.
clean-refused-picture-unsupported = Es verwendet an Byte { $offset } etwas in { $format }, das diese Version nicht unterstützt.
clean-refused-picture-decode = Die Pixel ließen sich nicht dekodieren, also wurde es nicht bereinigt.
clean-refused-picture-encode = Das wiederhergestellte Bild ließ sich nicht zurückschreiben, also wurde nichts geschrieben.
clean-refused-picture-proof = Das Ergebnis hat seine eigene Prüfung nicht bestanden, also wurde nichts geschrieben. Das ist ein Fehler dieser Version.
clean-refused-still-marked = Das Ergebnis trüge noch Metadaten zur KI-Herkunft, also wurde es nicht geschrieben.
clean-refused-exists = { $name } und alle eigenen Namen dieser Zeile danach sind vergeben; alles blieb, wie es war. Nichts wurde geschrieben.
clean-refused-original-exists = { $name } ist schon da: Ein früher beiseitegelegtes Original wird nie überschrieben, also wurde nichts geändert.
clean-refused-link = { $name } ist ein symbolischer Link, und „Anstelle der Datei“ ersetzt eine Datei, keinen Link – also wurde nichts geändert. Bereinigen Sie die Datei, auf die er zeigt, oder wählen Sie auf der Seite „Aufbewahrung“ einen anderen Ort für Ergebnisse.
clean-refused-same-file = Das Ergebnis wäre auf der Datei selbst gelandet, also wurde nichts geschrieben.
clean-refused-nowhere = Nach den Einstellungen der Seite „Aufbewahrung“ kann dieses Ergebnis nirgendwohin.
clean-failed-write = { $path } ließ sich nicht schreiben ({ $error }). Sonst wurde nichts geändert.
clean-failed-set-aside = Die Datei ließ sich nicht als { $name } beiseitelegen ({ $error }), also wurde nichts geändert.
clean-failed-stranded = Das Ergebnis ließ sich nicht schreiben und das Original nicht zurücklegen: Es liegt unter { $path } ({ $error }).
clean-failed-panicked = Das Bereinigen brach an einem Fehler dieser Version ab, bevor es fertig war; der Fehler steht im Protokoll. Sehen Sie nach, wohin das Ergebnis gekommen wäre, bevor Sie es erneut bereinigen.
queue-action-report = Bericht…
queue-action-report-journal = Den vollständigen Bericht behält das Fenster, das ihn erstellt hat; für diese Zeile behält die Liste eine Zusammenfassung, die ihr Status nennt.
window-report-title = Bericht · { $name }
window-report-arrived = Was ankam
window-report-happened = Was geschah
window-report-verifiable = Überprüfbar
window-report-best-effort = Nach bestem Bemühen
window-report-result = Das Ergebnis: { $path }
window-report-original = Das Original, beiseitegelegt: { $path }
window-report-edited = Danach im Vergleichsfenster von Hand bearbeitet und wie getippt gespeichert: Nichts hat die Änderungen auf Markierungen geprüft.
window-report-kept = Aufbewahrte Kopien: { $path }
window-report-finding = { $codepoint } { $name } · { $class } · { $confidence } · { $count ->
        [one] einmal
       *[other] { $count }-mal
    }
window-report-removed-none = Die Bereinigung hat aus diesem Text nichts entfernt.
window-report-normalized = { $count ->
        [one] Ein Zeichen wurde normalisiert.
       *[other] { $count } Zeichen wurden normalisiert.
    }
window-report-kept-homoglyph = Bei den Standardeinstellungen behalten: Ein Buchstabe aus einer anderen Schrift wird nur von einer aggressiven Bereinigung ersetzt, und ein Fenster führt keine aus.
window-report-kept-in-place = Behalten, wo es eine Aufgabe hat: in einem Emoji oder einer Schrift, die es braucht.
window-report-kept-space = Als Typografie behalten: Dokumente verwenden ein solches Leerzeichen mit Absicht, daher wird es zur Information gemeldet und bleibt, wie es ist.
window-report-picture-checked = Das Ergebnis wurde erneut gelesen: Es enthält keine Metadaten zur KI-Herkunft mehr.
window-report-picture-still = Erneut gelesen, trug das Ergebnis noch Metadaten zur KI-Herkunft.
window-report-shelf-empty = Für diese Bereinigung steht hier nichts.
window-report-not-read = Es wurde nicht gelesen, also wurde hier nichts geprüft.
window-report-copy-json = JSON kopieren
window-report-copy-markdown = Als Markdown kopieren
window-report-close = Schließen
window-report-copied = Kopiert.

panel-looking = Wird angesehen…
panel-found-text = { $count ->
        [one] Ein Zeichen zu entfernen oder zu ersetzen.
       *[other] { $count } Zeichen zu entfernen oder zu ersetzen.
    }
panel-found-text-nothing = Nichts zu entfernen.
panel-found-text-kept = Nichts zu entfernen; ein Buchstabe aus einem anderen Alphabet, der wie ein lateinischer aussieht, bleibt bei den Standardeinstellungen stehen.
panel-found-picture-both = KI-Metadaten und ein sichtbares Zeichen.
panel-found-picture-metadata = KI-Metadaten.
panel-found-picture-mark = Ein sichtbares Zeichen.
panel-found-picture-nothing = Nichts gefunden – weder in den Metadaten noch unter den sichtbaren Zeichen, die diese Version kennt.
panel-found-not-examined = { $metadata ->
        [yes] KI-Metadaten;
       *[no] Keine KI-Metadaten;
    } { $why ->
        [animated] Die Einzelbilder eines animierten Bildes werden nicht auf ein sichtbares Zeichen geprüft.
        [catalogue] Der Katalog sichtbarer Zeichen wurde nicht geladen, also wurden die Pixel nicht geprüft.
       *[decode] Die Pixel ließen sich nicht dekodieren, also wurden sie nicht geprüft.
    }
panel-clean = Bereinigen
panel-clean-tooltip = Bereinigen, was hier abgelegt wurde, eins nach dem anderen; jedes Ergebnis kommt dorthin, wo die Seite „Aufbewahrung“ es sagt. Ausgegraut, solange eine Bereinigung läuft oder hier nichts mehr zu bereinigen ist.
panel-cleaning = Wird bereinigt…

## E4-6b
##
## Die Fenster schreiben um. „Umschreiben“ in einer Zeile und „Alle
## umschreiben“ in der Werkzeugleiste stellen ein Dokument in die eine
## Umschreib-Warteschlange der Anwendung — die der Fenster, eines Agenten
## und der Befehlszeile — mit der Engine im Dienst; „Alle umschreiben“
## nennt zuerst den Preis. Die Tabelle ist das Journal: jedes übergebene
## Dokument ist eine Zeile mit ihrem Zustand, und die Zeilen überstehen
## einen Neustart. $reason ist eine Kennung oder die Worte einer Engine,
## nie übersetzt; $model der eigene Name eines Modells; $host ein Server.
queue-column-process = Bearbeiten
queue-action-rewrite = Umschreiben
queue-action-rewrite-busy = Schon in der Umschreib-Warteschlange oder wird umgeschrieben.
queue-action-rewrite-cleaning = Wird gerade bereinigt; danach umschreiben.
queue-action-rewrite-not-text = Nur Text wird umgeschrieben; ein Bild wird bereinigt.
queue-action-clean-rewriting = Wird gerade umgeschrieben; eine Bereinigung jetzt würde mit dem Umschreiben um dieselbe Datei konkurrieren.
queue-action-not-kept = Kam ohne Datei, und der Text wurde nicht behalten — es lässt sich nicht noch einmal bearbeiten.
queue-action-cancel = Umschreiben abbrechen
queue-action-remove = Aus der Liste entfernen
queue-status-rewrite-queued = Zum Umschreiben eingereiht
queue-status-rewrite-queued-tooltip = Wartet, bis es an der Reihe ist: ein Dokument nach dem anderen, in der Reihenfolge der Anfragen, wer auch immer fragte.
queue-status-held = Wartet auf eine Engine
queue-status-held-tooltip = Gerade kann keine Engine es übernehmen: { $reason }. Es beginnt von selbst, sobald eine kann.
queue-status-paused-tooltip = Das Umschreiben ist angehalten; „Fortsetzen“ in der Werkzeugleiste setzt es fort.
queue-status-rewriting = Wird umgeschrieben…
queue-status-rewriting-chunk = Absatz { $chunk } von { $chunks } wird umgeschrieben.
queue-status-rewriting-tooltip = Wird von der Engine im Dienst umgeschrieben.
queue-status-working = In Bearbeitung…
queue-status-rewritten = Umgeschrieben
queue-status-partly-rewritten = Teilweise umgeschrieben
queue-status-rewritten-edited = Umgeschrieben, dann bearbeitet
queue-status-partly-rewritten-edited = Teilweise umgeschrieben, dann bearbeitet
queue-status-not-rewritten = Nicht umgeschrieben
queue-status-rewrite-failed = Umschreiben fehlgeschlagen
queue-status-cancelled = Umschreiben abgebrochen
queue-status-findings = Markierungen gefunden
queue-said-working = In Arbeit.
queue-said-cancelled = Abgebrochen; nichts wurde geschrieben.
queue-said-rewrite-failed = Das Umschreiben wurde nicht fertig ({ $reason }); über das Original wurde nichts geschrieben.
queue-said-recorded-failed = Nicht fertig geworden ({ $reason }).
queue-said-rewritten = Umgeschrieben von { $model }, { $chunks ->
        [one] { $chunks } Absatz
       *[other] { $chunks } Absätze
    }. Das Ergebnis ist die am stärksten veränderte Fassung, die jede Prüfung bestand — kein Urteil, dass sie sich besser liest.
queue-said-partly-rewritten = { $kept } von { $chunks ->
        [one] { $chunks } Absatz
       *[other] { $chunks } Absätzen
    } behielten ihr bereinigtes Original: kein Kandidat bestand die Prüfungen.
queue-said-recorded-refused = Nicht erledigt ({ $reason }); nichts wurde angerührt.
queue-said-not-rewritten = Nichts wurde umgeschrieben: { $why }. Nichts wurde geschrieben.
not-rewritten-every = { $reason ->
        [empty] jede Antwort der Engine war leer
        [engine] die Engine scheiterte an jeder Anfrage
        [truncated] jede Antwort wurde an ihrer Längengrenze abgeschnitten
        [guard] eine Prüfung wies jede Antwort ab — eine Zahl, ein Name oder ein geschützter Abschnitt ging verloren, die Länge änderte sich zu stark, ein Link, eine Aufzählung oder ein Absatz zerbrach, die Wörter wurden nur umgestellt, der Text davor wurde wiederholt, oder die Klammern eines Platzhalters oder eine Markierung blieben stehen
        [language] jede Antwort war in einer anderen Sprache
        [restore] keine Antwort ließ sich in das Dokument zurücksetzen
        [no-op] jede Antwort ließ den Text, wie er war
        [marker-in-answer] jede Antwort enthielt eine der eigenen Markierungen der Anfrage
        [no-tactic] keine Art, die Engine zu fragen, passt zu diesem Dokument
        [marker-in-text] der Text enthält eine der eigenen Markierungen der Anfrage und wurde deshalb nicht gesendet
       *[other] keine Antwort bestand die Prüfungen
    }
not-rewritten-most = keine der { $attempts } Antworten bestand die Prüfungen, am häufigsten ({ $count }), weil { $reason ->
        [empty] die Antwort der Engine leer war
        [engine] die Engine scheiterte
        [truncated] die Antwort an ihrer Längengrenze abgeschnitten wurde
        [guard] eine Prüfung eine verlorene Zahl, einen verlorenen Namen oder Abschnitt, eine zu starke Längenänderung, einen zerbrochenen Link, eine Aufzählung oder einen Absatz, nur umgestellte Wörter, den wiederholten Text davor oder stehen gebliebene Platzhalterklammern oder Markierungen fand
        [language] die Antwort in einer anderen Sprache war
        [restore] sich die Antwort nicht in das Dokument zurücksetzen ließ
        [no-op] die Antwort den Text ließ, wie er war
        [marker-in-answer] die Antwort eine Markierung der Anfrage enthielt
       *[other] die Antwort sie nicht bestand
    }
queue-said-recorded-found = { -layer-a } fand { $findings } und behielt { $kept }.
queue-said-recorded = So, wie das Journal es festhielt.
queue-went-caller = An den Anfragenden zurückgegeben und nirgends behalten.
queue-went-row = In dieser Liste behalten, bis die Zeile entfernt wird: „Ergebnis kopieren“ steht im Menü „Aktionen“.
queue-origin-panel = Aus dem Panel
queue-origin-launch = In der Befehlszeile der Anwendung genannt
queue-origin-cli = Aus der Befehlszeile
queue-origin-agent = Von einem Agenten
queue-price = Etwa { $calls } Aufrufe des Modells, bis zu { $tokens } geschriebene Tokens.
toolbar-rewrite-all = Alle umschreiben
toolbar-rewrite-all-tooltip = Jeden noch nicht umgeschriebenen Text — nicht begonnen oder bereinigt — mit der Engine im Dienst umschreiben, einen nach dem anderen; zuerst wird der Preis genannt, und nichts beginnt ohne Ihre Zustimmung. Ausgegraut, solange es keinen gibt oder niemand im Dienst ist.
toolbar-pause = Anhalten
toolbar-pause-tooltip = Die Umschreib-Warteschlange anhalten — die jedes Fensters und jedes Agenten. Das Dokument, das gerade umgeschrieben wird, wartet wieder, mit den schon fertigen Absätzen.
toolbar-resume = Fortsetzen
toolbar-resume-tooltip = Die Umschreib-Warteschlange dort fortsetzen, wo sie angehalten wurde.
toolbar-clear-finished = Fertige entfernen
toolbar-clear-finished-tooltip = Jede fertige Zeile aus der Liste und aus dem Journal nehmen. Schon geschriebene Ergebnisse bleiben, wo sie sind.
rewrite-price-title = { $count ->
        [one] { $count } Dokument
       *[other] { $count } Dokumente
    } umschreiben?
rewrite-price-calls = Etwa { $expected } Aufrufe des Modells, höchstens { $worst }.
rewrite-price-tokens = Bis zu { $tokens } geschriebene Tokens.
rewrite-price-time = Etwa { $minutes } Min. bei der Rate, die die letzte Prüfung maß.
rewrite-price-time-unknown = Wie lange, ist unbekannt: „Prüfen“ auf der Seite „Engine“ misst die Rate dieser Engine.
rewrite-price-here = Nichts verlässt diesen Rechner.
rewrite-price-away = Jedes Dokument wird an { $host } gesendet.
rewrite-price-go = Umschreiben
rewrite-cancel = Abbrechen
rewrite-send-title = { $count ->
        [one] { $count } Dokument
       *[other] { $count } Dokumente
    } an { $host } senden?
rewrite-send-body = „Eingang verarbeiten“ steht auf Umschreiben, und die Engine im Dienst ist nicht auf diesem Rechner: Was gerade ankam, würde zum Umschreiben dorthin gesendet.
rewrite-send-go = Senden und umschreiben
status-rewriting = Umschreiben { $current } von { $total } · Absatz { $chunk } von { $chunks }
status-rewriting-starting = Umschreiben { $current } von { $total }
status-rewrites-held = Umschreiben wartet auf eine Engine: { $reason }
status-rewrites-paused = Das Umschreiben ist angehalten · { $count } warten
status-rewrites-settling = Umschreibungen warten auf den Wechsel der Engine
compare-rewritten-banner = Die Umschreibung, wie sie geliefert oder zuletzt gespeichert wurde — begonnen hat sie als die am stärksten veränderte Fassung, die jede Prüfung bestand.
compare-rewritten-kept = { $kept } von { $chunks } Absätzen behielten ihr bereinigtes Original: kein Kandidat bestand die Prüfungen.
compare-not-rewritten-banner = Nichts wurde umgeschrieben: Dies ist das bereinigte Original, unverändert — für keinen Absatz bestand ein Kandidat die Prüfungen.
compare-reset-rewritten = Zurück zum umgeschriebenen Text
compare-reset-rewritten-tooltip = Das Ergebnis so zurückholen, wie dieses Fenster es geöffnet hat — die Umschreibung, wie sie geliefert oder zuletzt gespeichert wurde — und die Änderungen gehen lassen. Das ist eine Änderung wie jede andere und wird gespeichert wie Änderungen.
settings-arrival-title = Eingang verarbeiten
settings-arrival-description = Was mit etwas geschieht, das im Hauptfenster ankommt. „Nichts“ wartet auf eine Schaltfläche; „Bereinigen“ bereinigt sofort; „Umschreiben“ schreibt mit der Engine im Dienst um — und wenn diese Engine nicht auf diesem Rechner ist, fragt jeder Eingang, bevor etwas gesendet wird.
settings-arrival-nothing = Nichts — auf eine Schaltfläche warten
settings-arrival-clean = Bereinigen
settings-arrival-rewrite = Umschreiben
settings-journal-keep-title = Fertige Zeilen behalten
settings-journal-keep-description = Wie lange eine fertige Zeile in der Liste des Hauptfensters bleibt — wer auch immer sie anfragte, Befehlszeile und Agenten eingeschlossen. Eine Zeile behält, was geschah und wohin das Ergebnis ging, nie den Text. Schon geschriebene Ergebnisse werden dadurch nie entfernt.
settings-journal-previews-title = Bildvorschauen behalten
settings-journal-previews-description = Ein Bild ohne Datei dahinter — von einem Agenten geschickt oder in ein Fenster eingefügt — behält für seine Zeile in der Liste des Hauptfensters eine kleine Vorschau im eigenen Ordner von Wipemark: vom Ergebnis, wenn es eines gibt, neu aus seinen Pixeln geschrieben, also ohne Metadaten. Eine Vorschau geht mit ihrer Zeile. Ausgeschaltet entstehen keine neuen, und keine wird gelöscht.
settings-journal-previews-count = { $count ->
        [0] Es werden keine Vorschauen behalten.
        [one] Eine Vorschau wird behalten, { $size }.
       *[other] { $count } Vorschauen werden behalten, { $size }.
    }
settings-journal-previews-delete = Behaltene Vorschauen löschen
settings-journal-days = { $days ->
        [one] { $days } Tag
       *[other] { $days } Tage
    }

## E4-6b — the command line
cli-arg-record = Für diese Ansicht eine Zeile im Journal der Anwendung hinterlassen, das ihr Hauptfenster zeigt. Eine Ansicht ändert nichts und wird ohne dieses Flag nicht festgehalten.
cli-arg-no-record = Für diesen Lauf keine Zeile im Journal der Anwendung hinterlassen. Ohne das Flag erscheint der Lauf im Hauptfenster der Anwendung, als von der Befehlszeile gekommen.
cli-arg-out-rewrite = Ausgabedatei, oder `-` für die Standardausgabe. Standard ist `<name>.rewritten.<ext>` neben der Eingabe — das `<name>.cleaned.<ext>` einer Bereinigung ist ein anderes Ergebnis —, und die Standardausgabe, wenn die Eingabe die Standardeingabe ist; direktes Überschreiben braucht ein ausdrückliches Flag und ist nie der Standard.
cli-journal-too-old = Im Journal der Anwendung wurde nichts festgehalten: ihre Datenbank unter { $path } stammt von einer älteren Version, und die Anwendung bringt sie beim nächsten Start auf den neuesten Stand.
cli-journal-newer = Im Journal der Anwendung wurde nichts festgehalten: ihre Datenbank unter { $path } wurde von einer neueren Version von { -brand-name } geschrieben.
cli-journal-unwritable = Im Journal der Anwendung wurde nichts festgehalten: in ihre Datenbank unter { $path } konnte nicht geschrieben werden ({ $reason }).

## E4-6b — the host verification's fixes
queue-action-remove-waited = Ein Agent oder die Kommandozeile wartet auf diese Umschreibung. Brechen Sie sie zuerst ab: Der Aufrufer erfährt es, und danach lässt sich die Zeile entfernen.
rewrite-consent-title = { $count ->
        [one] Das wartende Dokument an { $host } senden?
       *[other] Die { $count } wartenden Dokumente an { $host } senden?
    }
rewrite-consent-body-here = Sie wurden angefragt, als das Umschreiben auf diesem Rechner blieb. Zuständig ist jetzt { $host }: Jedes würde zum Umschreiben dorthin gesendet.
rewrite-consent-body-away = Sie wurden angefragt, als das Umschreiben an { $was } ging. Zuständig ist jetzt { $host }: Jedes würde stattdessen dorthin gesendet.
rewrite-consent-hold = Nichts beginnt, bevor Sie antworten. „Abbrechen“ lässt sie warten; „Fortsetzen“ in der Werkzeugleiste fragt erneut, ebenso eine andere zuständige Engine.
rewrite-consent-go = Senden
status-rewrites-asking = Umschreibungen warten auf Ihre Antwort: an { $host } senden?
queue-status-asking-tooltip = Wartet auf Ihre Antwort: Die zuständige Engine würde es an { $host } senden, und dorthin sollte es nicht.
cli-rewritten-exists = { $path } gibt es schon, und eine Umschreibung schreibt nie über eine Datei, die sie nicht selbst angelegt hat. Nennen Sie mit -o eine andere Datei, oder ersetzen Sie die Eingabe selbst mit --in-place, das das Original vorher beiseitelegt. Nichts wurde umgeschrieben.
cli-cleaned-exists = { $path } gibt es schon, und eine Bereinigung schreibt nie über ein Ergebnis, das schon da ist — es kann eine Bearbeitung enthalten. Nennen Sie mit -o eine andere Datei, oder ersetzen Sie die Eingabe selbst mit --in-place, das das Original vorher beiseitelegt. Nichts wurde bereinigt.

## E4-6c
##
## Der Bereich „Umschreiben“ der Einstellungen: die Vorlagen, die ein Modell
## bekommt, die Mittlersprache der Rückübersetzung, die Prüfung einer
## Vorlage an einem eingebauten Beispiel und die Anpassung in eine andere
## Sprache durch das Modell. $key, $rule, $tactic, $guard, $marker,
## $placeholder, $variable, $name und $suggestion sind Formate und werden
## nicht übersetzt. Sprachnamen kommen aus `prompts-lang-*`.

settings-section-prompts = Umschreiben
settings-prompts-title = Umschreiben
settings-prompts-description = Wie ein Modell zum Umschreiben aufgefordert wird: die Vorlagen, die es bekommt, in jeder Sprache, und die Sprache, über die die Rückübersetzung läuft.
settings-prompts-pivot-title = Rückübersetzung über
settings-prompts-pivot-description = Die Sprache, in die back_translate einen Absatz übersetzt und aus der es ihn zurückübersetzt. Ist es die Sprache des Dokuments selbst, gilt für dieses Dokument die Voreinstellung, denn Englisch ins Englische ist keine Übersetzung.
prompts-pivot-by-document = Nach der Sprache des Dokuments
prompts-pivot-unread = Die Zeile der Mittlersprache enthält { $value }, das diese Version nicht verwenden kann: Es gilt die Voreinstellung, und die Zeile bleibt, wie sie ist, bis eine Auswahl hier sie ersetzt.
prompts-lang-en = Englisch
prompts-lang-ru = Russisch
prompts-lang-de = Deutsch
prompts-turn-system = system
prompts-turn-user = user
prompts-banner-what = Eine Vorlage ist das, was ein Modell bekommt, um einen Absatz umzuschreiben: ein system-Zug mit den Regeln und ein user-Zug mit der Aufgabe. Gespeichert werden nur Ihre Änderungen; „Auf Auslieferung zurücksetzen“ löscht Ihre.
prompts-banner-markers = Die Markierungen um den Absatz und seinen Kontext und die Platzhalter ⟦n⟧ schreibt das Produkt selbst; von Hand lassen sie sich nicht schreiben.
prompts-banner-protected = { $variable } ist einmal pro Schritt nötig, in einem der beiden Züge: Ohne die Regel zu den Platzhaltern wird jeder Absatz mit Code oder einem Link verworfen.
prompts-banner-same-rows = Die Befehlszeile und Agenten über MCP schreiben mit denselben Vorlagen um. Eine --prompts-Datei der Befehlszeile oder das Argument templates eines Agenten legt für einen Lauf eigene darüber, und --profile oder das Argument profile eines Agenten setzt für einen Lauf ein Vorlagenprofil an ihre Stelle; nichts davon ändert hier etwas.
prompts-banner-away = Ein Umschreiben schickt den zusammengesetzten Prompt mit dem Dokument an { $origin }.
prompts-variables-title = Variablen
prompts-var-text = Der Absatz zwischen den Markierungen. Nur im user-Zug, genau einmal im user-Zug jedes Schritts.
prompts-var-prev-context = Das Ende des vorigen Absatzes zwischen eigenen Markierungen, mit dem Satz, ihn nicht umzuschreiben; beim ersten Absatz nichts. Nur im user-Zug, höchstens einmal. Ohne sie wird kein Kontext gesendet.
prompts-var-protected = Der Satz zu den Platzhaltern ⟦n⟧; nichts, wenn der Absatz keine hat. In einem der beiden Züge, mindestens einmal pro Schritt.
prompts-var-intensity = Der Satz zur Intensität; bei mittlerer nichts. Nur im user-Zug, freiwillig: Ohne sie bewirkt die Intensität nichts.
prompts-var-no-names = Für den Namen einer Sprache gibt es keine Variable: Eine Vorlage nennt ihre eigene Sprache selbst, in eigenen Worten.
prompts-slots-title = Vorlagen
prompts-tactic-structural-note = Nicht in dieser Version: Kein Umschreiben verwendet sie, nur „Vorlage prüfen“ probiert sie aus.
prompts-tactic-code-note = Nicht in dieser Version: bearbeitbar, aber noch von nichts verwendet.
prompts-tag-hand = Ihre
prompts-tag-machine = angepasst, nicht durchgesehen
prompts-tag-machine-reviewed = angepasst, durchgesehen
prompts-tag-unreadable = unlesbare Zeile
prompts-tag-stale = veraltet
prompts-slot-heading = { $language } · { $tactic } · Schritt { $step } · Zug { $turn }
prompts-reading = Die Vorlagen werden gelesen …
prompts-origin-shipped = Die ausgelieferte Vorlage ist in Gebrauch.
prompts-origin-hand = Ihre Vorlage ist in Gebrauch, von Hand geschrieben.
prompts-origin-hand-adapted = Ihre Vorlage ist in Gebrauch, von Hand angepasst aus der Sprache { $source }.
prompts-origin-machine = In Gebrauch: vom Modell angepasst aus der Sprache { $source }, nicht durchgesehen. Einmal gespeichert, gilt sie als durchgesehen.
prompts-origin-machine-reviewed = In Gebrauch: vom Modell angepasst aus der Sprache { $source }, durchgesehen.
prompts-unread = Diese Version kann die Zeile nicht lesen, daher ist die ausgelieferte Vorlage in Gebrauch. Die Zeile bleibt, wie sie ist, bis „Auf Auslieferung zurücksetzen“ sie löscht: { $value }
prompts-unread-not-json = Die Zeile ist kein JSON, daher ist die ausgelieferte Vorlage in Gebrauch. Die Zeile bleibt, wie sie ist, bis „Auf Auslieferung zurücksetzen“ sie löscht.
prompts-coverage-here = Diese Änderung gilt nur für Dokumente in der Sprache { $here }; für Dokumente in anderen Sprachen ({ $others }) gilt die ausgelieferte Vorlage.
prompts-coverage-elsewhere = Ihre Änderungen an dieser Vorlage ({ $changed }) gelten hier nicht: Für Dokumente in der Sprache { $here } gilt die ausgelieferte.
prompts-stale-shipped = Die ausgelieferte Vorlage hat sich geändert, nachdem Ihre daraus gemacht wurde. Ihre ist weiter in Gebrauch, und nichts wird zusammengeführt.
prompts-keep-mine = Meine behalten
prompts-kept = Behalten: Ihre gilt jetzt als aus der heutigen ausgelieferten Vorlage gemacht.
prompts-stale-source = Die Quelle ({ $source }) hat sich geändert, nachdem diese Anpassung ({ $target }) daraus gemacht wurde. Die Anpassung ist weiter in Gebrauch.
prompts-stale-source-was-shipped = Sie wurde aus der ausgelieferten Vorlage gemacht; darunter, was sich seitdem an der Quelle geändert hat.
prompts-stale-source-unknown = Die frühere Quelle wird nicht aufbewahrt, daher wird nur die heutige gezeigt.
prompts-diff-legend-shipped = − nur in der heutigen ausgelieferten · + nur in Ihrer
prompts-diff-legend-before-after = − vorher · + jetzt
prompts-unsaved = Ungespeicherte Änderungen. Wenn Sie eine andere Vorlage wählen, gehen sie verloren.
prompts-adapted-from-label = Von Hand angepasst aus:
prompts-adapted-from-own = In dieser Sprache geschrieben
prompts-save = Speichern
prompts-undo-edits = Änderungen verwerfen
prompts-reset = Auf Auslieferung zurücksetzen
prompts-saved = Gespeichert.
prompts-saved-warnings = Gespeichert, mit den Warnungen oben.
prompts-saved-reviewed = Gespeichert und als durchgesehen markiert.
prompts-unchanged = Nichts zu speichern: Das ist die ausgelieferte Vorlage.
prompts-refused = Nicht gespeichert: Die Vorlage verletzt eine Regel oben. Nichts wurde geschrieben.
prompts-reset-done = Zurückgesetzt: Die ausgelieferte Vorlage ist in Gebrauch.
prompts-reset-refused = Nicht zurückgesetzt: Der Zug { $turn } dieses Schritts verlässt sich bei { $variable } auf diesen ({ $rule }). Setzen Sie zuerst jenen Zug zurück oder fügen Sie ihm { $variable } hinzu.
prompts-write-failed = Die Zeile konnte nicht geschrieben werden: { $reason }
prompts-problem-error = Fehler
prompts-problem-warning = Warnung
prompts-problem-at = (Zeile { $line }, Spalte { $column })
prompts-problem-unknown-variable = { $name } ist keine Variable.
prompts-problem-unknown-variable-suggest = { $name } ist keine Variable; meinten Sie { $suggestion }?
prompts-problem-unclosed-open = Diese öffnende Klammer hat in ihrer Zeile keine schließende. Eine wörtliche Klammer wird doppelt geschrieben.
prompts-problem-unclosed-close = Diese schließende Klammer hat in ihrer Zeile keine öffnende. Eine wörtliche Klammer wird doppelt geschrieben.
prompts-problem-missing-text = { $variable } fehlt: Der user-Zug enthält sie genau einmal.
prompts-problem-missing-protected = { $variable } steht in keinem Zug dieses Schritts; einer von beiden muss sie enthalten.
prompts-problem-missing-other = { $variable } fehlt.
prompts-problem-repeated = { $variable } kommt { $count }-mal vor; erlaubt ist einmal.
prompts-problem-misplaced = { $variable } gehört in den user-Zug, nicht in den system-Zug.
prompts-problem-marker = { $marker } schreibt das Produkt, nie eine Vorlage.
prompts-problem-bracket = Die Klammern ⟦ und ⟧ sind die Platzhalter des Dokuments; eine Vorlage darf sie nicht schreiben.
prompts-problem-empty = Die Vorlage ist leer. Um die ausgelieferte zu verwenden, setzen Sie auf Auslieferung zurück.
prompts-problem-too-long = Etwa { $tokens } Tokens: mehr als ein Zehntel des Modellfensters ({ $limit } Tokens), sodass einem Absatz zu wenig Platz bliebe.
prompts-problem-script = Die meisten Buchstaben dieser Vorlage sind nicht { $script }, die Schrift ihres Satzes: Ein Modell neigt dazu, in der Sprache seiner Anweisungen zu antworten.
prompts-script-latin = lateinisch
prompts-script-cyrillic = kyrillisch
prompts-problem-nothing-but-text = Der user-Zug hat keine Anweisung um seine Variablen, daher ist unklar, was das Modell tun soll.
prompts-problem-no-intensity = Eine Intensität ist eingestellt, und diese Vorlage hat kein { $variable }, daher bewirkt die Intensität nichts.
prompts-problem-stale = Die ausgelieferte Vorlage hat sich geändert, nachdem diese daraus gemacht wurde.
prompts-problem-variables-differ = Die Variablen der Anpassung sind nicht die ihrer Quelle. Fehlend: { $missing }. Überzählig: { $extra }.
prompts-none = keine
prompts-check = Vorlage prüfen
prompts-stop = Anhalten
prompts-check-note = Eine Prüfung der Vorlage, kein Umschreiben eines Dokuments: Ein eingebauter Beispielabsatz ({ $language }) wird mit der Vorlage umgeschrieben, so wie sie im Feld steht, gespeichert oder nicht.
prompts-check-whole-tactic = Beide Schritte von { $tactic } laufen, sodass das Urteil über den Text fällt, der zurückkommt.
prompts-sent-to = Die Prüfung schickt das Beispiel und die Vorlagen, eine Anpassung die Quellvorlage an { $origin }. Sonst verlässt nichts diesen Rechner.
prompts-check-errors = Eine Vorlage mit Fehlern lässt sich nicht prüfen.
prompts-check-code = code ist nicht in dieser Version, daher gibt es nichts, woran es sich prüfen ließe.
prompts-check-other-broken = Die gespeicherte Vorlage { $key } verletzt eine Regel, daher ließe sich der Schritt nicht zusammensetzen. Korrigieren oder zurücksetzen Sie sie zuerst.
prompts-checking = Prüfe …
prompts-check-loading = Das Modell wird geladen: { $percent } %
prompts-check-step = Schritt { $step }, auf { $language }: { $tokens } Tokens in { $seconds } s. Die Antwort des Modells:
prompts-check-stripped = Die Bereinigung hat entfernt: { $what }
prompts-check-guard-passed = { $guard }: bestanden
prompts-check-guard-rejected = { $guard }: verworfen. { $reason }
prompts-check-passed = Urteil: Das wäre ein Kandidat. Abweichung { $divergence }, Länge { $ratio } des Beispiels.
prompts-check-rejected = Urteil: Das würde verworfen. { $why }
prompts-check-time = Insgesamt { $tokens } Tokens in { $seconds } s.
prompts-check-cancelled = Die Prüfung wurde angehalten.
prompts-check-failed = Die Prüfung konnte nicht laufen: { $reason }
prompts-stripped-think = die Überlegungen des Modells
prompts-stripped-marker = { $marker }, { $count }-mal
prompts-stripped-invented-markers = ein Paar erfundener Markierungen um die Antwort
prompts-stripped-fence = ein Codeblock um die Antwort
prompts-stripped-quotes = die Anführungszeichen { $open } { $close } um die Antwort
prompts-reason-placeholder-missing = { $placeholder } kam nicht zurück.
prompts-reason-placeholder-duplicated = { $placeholder } kam { $count }-mal zurück.
prompts-reason-placeholder-invented = { $placeholder } stand nicht im Text.
prompts-reason-number-missing = Die Zahl { $value } fehlt.
prompts-reason-length-drift = Die Länge liegt bei { $ratio } des Originals, außerhalb von { $min } bis { $max }.
prompts-reason-script-drift = Der Anteil der Buchstaben der Schrift { $script } hat sich um { $points } Prozentpunkte verschoben.
prompts-reason-identifier-missing = { $token } fehlt.
prompts-reason-pair-broken = { $open } und { $close } öffnen und schließen einen Link oder ein Element und kamen vertauscht, überkreuzt oder leer zurück.
prompts-reason-paragraphs-changed = Der Text hatte { $source } Absatzumbrüche, die Antwort hat { $candidate }.
prompts-reason-words-reordered = Die Antwort sind dieselben { $words } Wörter in anderer Reihenfolge.
prompts-reason-order-reversed = Die Aufzählung von „{ $first }“ bis „{ $last }“ kam umgekehrt zurück.
prompts-reason-context-echoed = Die Antwort wiederholt { $words } Wörter des Textes davor: „{ $text }“.
prompts-reason-placeholder-malformed = „{ $text }“ trägt die Klammern eines Platzhalters, ist aber keiner der Platzhalter des Textes.
prompts-reason-marker-left = Die Antwort enthält „{ $text }“, eine Markierung wie die der Anfrage.
prompts-reason-item-broken = Ein Listenpunkt kam auf mehrere Zeilen verteilt zurück.
prompts-failure-overflow = die Anfrage brauchte { $used } von { $limit } Tokens
prompts-rejected-engine = Schritt { $step }: Die Engine ist gescheitert. { $reason }
prompts-rejected-truncated = Schritt { $step } wurde an seinem Token-Budget abgeschnitten.
prompts-rejected-empty = Schritt { $step } hat nichts geantwortet.
prompts-rejected-guard = Der Guard { $guard } hat es verworfen: { $reason }
prompts-rejected-language = Es ist nicht { $expected }: Es liest sich als { $found }.
prompts-rejected-language-unknown = Es ist nicht { $expected }: Es liest sich als keine Sprache, die diese Version kennt.
prompts-rejected-restore = Es lässt sich nicht ins Dokument zurücksetzen: { $reason }
prompts-rejected-no-op = Es ist das Beispiel bis auf die Zeichensetzung: Abweichung { $divergence }, unter { $floor }.
prompts-rejected-marker = Die Antwort auf Schritt { $step } enthielt { $marker }, daher ließ sich der nächste Schritt nicht stellen.
prompts-adapt-from = Mit dem Modell anpassen aus: { $language }
prompts-adapt-note = Schickt die Vorlage ({ $source }), kein Dokument, an die zuständige Engine, die eine Fassung in der Sprache { $target } schreibt. Sie wird nur gespeichert, wenn sie dieselben Regeln besteht, und als nicht durchgesehen markiert.
prompts-adapt-own-template = Diese Vorlage wurde in ihrer eigenen Sprache geschrieben; eine Anpassung durch das Modell würde sie ersetzen. Setzen Sie zuerst auf Auslieferung zurück, um mit dem Modell anzupassen.
prompts-adapt-no-such-slot = diese Vorlage hat keine Fassung in jener Sprache
prompts-adapting = Passe an …
prompts-adapt-saved = Angepasst und gespeichert, als nicht durchgesehen markiert. Lesen Sie sie und speichern Sie sie einmal, um sie als durchgesehen zu markieren.
prompts-adapt-refused = Die Anpassung des Modells verletzt eine Regel unten, daher wurde nichts gespeichert. Was es geschrieben hat:
prompts-adapt-failed = Die Anpassung konnte nicht laufen: { $reason }
prompts-adapt-truncated = Die Antwort des Modells wurde abgeschnitten, daher wurde nichts gespeichert.
prompts-adapt-empty = Das Modell hat nichts geantwortet, daher wurde nichts gespeichert.
prompts-adapt-cancelled = Die Anpassung wurde angehalten; nichts wurde gespeichert.
prompts-shipped-show = Ausgelieferte Vorlage zeigen
prompts-shipped-hide = Ausgelieferte Vorlage ausblenden
prompts-fragments-title = Sätze, die das Produkt hier hinzufügt. In dieser Version sind sie nicht bearbeitbar.
prompts-fragment-protected = Was aus der Platzhalter-Variable wird, wenn der Absatz Platzhalter hat:
prompts-fragment-context = Was auf den Kontext folgt:
prompts-fragment-light = Was aus der Intensitäts-Variable bei leicht wird:
prompts-fragment-strong = Was aus der Intensitäts-Variable bei stark wird:
prompts-fragment-fallback = Was dem englischen Satz für ein Dokument hinzugefügt wird, dessen Sprache nicht erkannt wurde:
prompts-problem-invisible = { $character } ist ein unsichtbares Zeichen, das die Bereinigung entfernt; eine Vorlage darf es daher nicht enthalten (insgesamt { $count }).
prompts-save-shipped-text = Das ist die ausgelieferte Vorlage, und gespeichert werden nur Ihre Änderungen, daher wurde nichts geschrieben. Um die ausgelieferte Vorlage zu verwenden, setzen Sie auf Auslieferung zurück.
prompts-save-unreadable = Diese Version kann die gespeicherte Zeile nicht lesen, und Speichern würde sie ersetzen, daher wurde nichts geschrieben. „Auf Auslieferung zurücksetzen“ löscht die Zeile; danach speichern Sie Ihre.
prompts-save-while-adapting = Speichern wartet, während das Modell diese Vorlage anpasst. Halten Sie die Anpassung an oder warten Sie sie ab.
prompts-adapt-unreadable = Diese Version kann die gespeicherte Zeile nicht lesen, und die Anpassung durch das Modell würde sie ersetzen. Setzen Sie zuerst auf Auslieferung zurück.
prompts-adapt-overtaken = Die Vorlage hat sich geändert, während das Modell sie anpasste, daher wurde die Anpassung nicht darüber gespeichert.
prompts-adapt-not-stored = Nichts wurde gespeichert. Was das Modell geschrieben hat:
prompts-stale-source-keep = Speichern lässt diese Warnung stehen. „Meine behalten“ markiert Ihre als aus der heutigen Vorlage ({ $source }) angepasst.
prompts-kept-source = Behalten: Ihre gilt jetzt als aus der heutigen Quelle angepasst.

## E4-9
##
## Vorlagenprofile auf der Seite „Umschreiben“. Siehe den Kommentar in en-US.

settings-prompts-profile-title = Vorlagenprofil
settings-prompts-profile-description = Ein ganzer Satz Vorlagen unter einem Namen. Ein gewähltes Profil setzt seine Vorlagen an die Stelle der Vorlagen unten — alle oder keine —, und jedes Umschreiben verwendet die Vorlagen unten.
prompts-profile-shipped = Ausgeliefert
prompts-profile-keep-voice = Stimme bewahren
prompts-profile-custom = Eigene (nicht gespeichert)
prompts-profile-on = Die Vorlagen unten sind { $name }.
prompts-profile-custom-since = Die Vorlagen unten waren { $name } und haben sich seitdem geändert. „Aktualisieren“ speichert sie in { $name }, „Als Profil speichern“ unter einem anderen Namen.
prompts-profile-custom-none = Die Vorlagen unten sind nicht als Profil gespeichert. „Als Profil speichern“ bewahrt sie unter einem Namen.
prompts-profile-built-in-note = Ein eingebautes Profil lässt sich nicht aktualisieren, umbenennen oder löschen. „Duplizieren“ macht daraus eines von Ihnen.
prompts-profile-drifted = { $count ->
        [one] Eine Vorlage von { $name } entstand über einer ausgelieferten Vorlage, die sich seitdem geändert hat.
       *[other] { $count } Vorlagen von { $name } entstanden über ausgelieferten Vorlagen, die sich seitdem geändert haben.
    } Es lässt sich trotzdem wählen: Jede solche Vorlage sagt es unten, mit „Meine behalten“.
prompts-profile-drifted-tag = über älteren Vorlagen entstanden
prompts-profile-save-as = Als Profil speichern…
prompts-profile-update = „{ $name }“ aktualisieren
prompts-profile-rename = Umbenennen…
prompts-profile-duplicate = Duplizieren…
prompts-profile-delete = Löschen…
prompts-profile-export = Exportieren…
prompts-profile-import = Importieren…
prompts-profile-reason-unknown-row = die Vorlage { $key } gibt es in dieser Version nicht
prompts-profile-reason-unreadable = die Vorlage { $key } kann diese Version nicht lesen
prompts-profile-reason-breaks = die Vorlage { $key } bricht die Regel { $rule }
prompts-profile-reason-gone = das Profil gibt es nicht mehr
prompts-profile-reason-unreadable-row = die Zeile { $key } unten kann diese Version nicht lesen, und nur „Auf Auslieferung zurücksetzen“ ersetzt sie
prompts-profile-applied = { $name } ist in Gebrauch: Seine Vorlagen stehen unten.
prompts-profile-refused = { $name } wurde nicht gewählt: { $reason }. Unten hat sich nichts geändert.
prompts-profile-saved = Gespeichert als { $name }.
prompts-profile-updated = { $name } enthält jetzt die Vorlagen unten.
prompts-profile-renamed = Umbenannt in { $name }.
prompts-profile-duplicated = Dupliziert als { $name }. Unten hat sich nichts geändert.
prompts-profile-imported = Importiert als { $name }. Es steht in der Liste, und unten ändert sich nichts, bis es gewählt wird.
prompts-profile-deleted = { $name } ist gelöscht. Die Vorlagen unten haben sich nicht geändert.
prompts-profile-taken = { $name } ist schon der Name eines Profils. Geben Sie einen anderen.
prompts-profile-reserved = { $name } ist der Name eines eingebauten Profils. Geben Sie einen anderen.
prompts-profile-unnamed = So lässt sich kein Profil benennen: Ein Name braucht einen Buchstaben oder eine Ziffer, hat höchstens 60 Zeichen und kein unsichtbares Zeichen.
prompts-profile-exported = Exportiert nach { $path }.
prompts-profile-export-failed = Die Datei konnte nicht geschrieben werden: { $reason }
prompts-profile-import-refused = { $path } wurde nicht importiert: { $reason }. Nichts wurde gespeichert.
prompts-profile-file-unreadable = sie ließ sich nicht lesen ({ $reason })
prompts-profile-file-not-regular = sie ist keine gewöhnliche Datei
prompts-profile-file-too-big = sie ist größer, als eine Vorlagendatei sein kann
prompts-profile-file-not-json = sie ist kein JSON ({ $reason })
prompts-profile-file-not-templates = sie ist keine Vorlagendatei
prompts-profile-file-format = sie nennt das Format { $format }, das diese Version nicht liest
prompts-profile-file-name = sie trägt keinen Namen, den ein Profil haben kann
prompts-profile-file-no-slots = sie enthält keine Vorlagen
prompts-profile-name-title = Die Vorlagen als Profil speichern
prompts-profile-name-body = Jede Vorlage unten wird unter diesem Namen bewahrt. Ein Name aus der Liste ersetzt dieses Profil.
prompts-profile-name-taken = Eines Ihrer Profile ersetzen:
prompts-profile-name-confirm = Speichern
prompts-profile-name-placeholder = Diesem Vorlagensatz einen Namen geben
prompts-profile-cancel = Abbrechen
prompts-profile-rename-title = „{ $name }“ umbenennen
prompts-profile-rename-body = Nur der Name ändert sich; die Vorlagen darin bleiben, wie sie sind.
prompts-profile-rename-confirm = Umbenennen
prompts-profile-duplicate-title = „{ $name }“ duplizieren
prompts-profile-duplicate-body = Ein neues Profil von Ihnen mit denselben Vorlagen. Unten ändert sich nichts.
prompts-profile-duplicate-confirm = Duplizieren
prompts-profile-copy-name = { $name } (Kopie)
prompts-profile-delete-title = „{ $name }“ löschen?
prompts-profile-delete-body = Nur das gespeicherte Profil verschwindet. Die Vorlagen unten bleiben genau so, wie sie sind.
prompts-profile-delete-confirm = Löschen
prompts-profile-unsaved-title = Die Vorlagen unten sind nicht als Profil gespeichert
prompts-profile-unsaved-body = Wenn Sie „{ $name }“ wählen, ersetzt es sie. Speichern Sie sie zuerst als Profil, oder verwerfen Sie sie.
prompts-profile-unsaved-save = Als Profil speichern…
prompts-profile-unsaved-discard = Verwerfen
prompts-profile-import-title = Der Name „{ $name }“ ist vergeben
prompts-profile-import-body = Die Vorlagen der Datei werden als neues Profil von Ihnen unter einem anderen Namen bewahrt. Unten ändert sich nichts.
prompts-profile-import-confirm = Importieren

## Redo a row (D703–D708)
queue-action-clean-again = Erneut bereinigen
queue-action-rewrite-again = Erneut umschreiben
queue-action-clean-rewritten = Es wurde umgeschrieben, und ein Umschreiben enthält die Bereinigung — „Erneut umschreiben“ macht es noch einmal.
queue-action-again-in-place = Es wurde anstelle der Datei bearbeitet: Die Datei enthält jetzt das Ergebnis, und das Original ist als { $name } beiseitegelegt. Ziehen Sie das Original hierher, um es erneut zu bearbeiten.
queue-again-edited-title = { $name } erneut verarbeiten?
queue-again-edited-body = Sein Ergebnis wurde von Hand bearbeitet und gespeichert. { $action ->
        [rewrite] Erneutes Umschreiben ersetzt diese Änderungen.
       *[clean] Erneutes Bereinigen ersetzt diese Änderungen.
    }
queue-again-edited-go = Erneut verarbeiten

## Why an item of a row's Actions menu is greyed, on the line under it
## (D731). Each names what is missing, never who handed the thing over.
queue-action-why-not-kept = Von diesem Text wurde nichts behalten: Er ging an den zurück, der ihn geschickt hat.
queue-action-why-gone = Die Datei ist nicht mehr dort, wo sie war.
queue-action-why-no-result = Es gibt noch kein Ergebnis.
queue-action-why-to-caller = Das Ergebnis ging an den zurück, der es angefordert hat; hier wurde nichts geschrieben.
queue-action-why-no-file = Kam ohne Datei.
queue-action-why-nothing-written = Dafür wurde nichts geschrieben; der Status sagt, warum.

## Ein zweiter Start auf einem Datenordner, den schon ein anderes
## { -brand-name } hält (D792).
launch-already-running = { -brand-name } läuft bereits mit diesem Datenordner; sein Fenster wurde nach vorn geholt. --import=, --clean=, --compare=, --settings, --profile= und --setup nimmt nur der Start an, der es startet: Verwenden Sie dieses Fenster, oder beenden Sie { -brand-name } und führen Sie den Befehl erneut aus.
launch-not-answering = { -brand-name } läuft bereits mit diesem Datenordner und hat nicht geantwortet. Warten Sie, bis es fertig gestartet ist, oder beenden Sie es, und führen Sie den Befehl erneut aus.
## New versions (D780–D789): the check, the download and the install
##
## $version and $installed are version numbers (0.2.0), never translated.
## $host is a host name (releases.giglabo.com); $url and $path are a URL
## and a path, as they are; $when is a date and time already written as
## numbers (2026-10-16 14:02); $size, $done and $total are megabytes,
## already written as numbers; $platform and $format are the release
## service's own tokens (linux-x64, AppImage), never translated.
settings-updates-title = Neue Versionen
settings-updates-description = Einmal am Tag fragt { -brand-name } bei releases.giglabo.com nach, welche Version die neueste ist. Die Anfrage enthält keine Kennung, keine Versionsnummer und nichts über Ihre Dokumente; der Server sieht die Adresse dieses Computers, wie jede Website. Heruntergeladen wird nichts, bevor Sie es wählen.
settings-updates-check-now = Jetzt prüfen
settings-updates-checking = Wird geprüft…
settings-updates-never = Noch nicht geprüft.
settings-updates-current = Dies ist { $version }, die neueste geprüfte Version. Geprüft { $when }.
settings-updates-available = { $version } ist verfügbar. Geprüft { $when }.
settings-updates-skipped = { $version } ist verfügbar, und Sie haben sie übersprungen. „Jetzt prüfen“ bietet sie wieder an.
settings-updates-failed = Prüfung um { $when } nicht möglich: { $reason }.
settings-updates-refused = Eine neuere Version, { $version }, wurde angekündigt, aber ihre Signatur stimmte nicht, deshalb wird sie nicht angeboten.
settings-updates-development = Ein Entwicklungs-Build prüft nicht von selbst auf neue Versionen. „Jetzt prüfen“ sagt, was er anbieten würde.
settings-updates-no-keys = Dieser Build enthält keinen Schlüssel, um die Signatur einer neuen Version zu prüfen, und kann daher nicht nach Updates suchen.
settings-updates-no-build = Für diesen Computer wird keine Version von { -brand-name } gebaut.
settings-updates-windows = Aktualisieren aus dem Fenster und die tägliche Prüfung sind unter Windows in dieser Version nicht dabei. Zum Aktualisieren installieren Sie mit dem nächsten Installationsprogramm über diese Kopie; Sie finden es auf der Release-Seite.
settings-updates-releases = Release-Seite
settings-updates-open = Aktualisieren…
settings-updates-open-download = Herunterladen…
setup-done-updates = Einmal am Tag nach neuen Versionen suchen
update-ask = Einmal am Tag nach neuen Versionen von { -brand-name } suchen? Die Anfrage enthält nichts über Sie oder Ihre Dokumente, und heruntergeladen wird nichts, bevor Sie es wählen.
update-ask-yes = Ja
update-ask-no = Nein
status-update-available = { $version } ist verfügbar
tray-update = Auf { $version } aktualisieren…
update-dialog-title = { -brand-name } { $version }
update-dialog-body = Sie haben { $installed }. Das Update lädt { $size } MB von { $host }, prüft die Signatur und startet { -brand-name } neu.
update-dialog-body-mac = Sie haben { $installed }. Das Update lädt { $size } MB von { $host }, prüft die Signatur und die Notarisierung durch Apple und startet { -brand-name } neu.
update-dialog-body-download = Sie haben { $installed }. „Herunterladen…“ speichert die { $size } MB große Datei von { $host }, sobald ihre Signatur geprüft ist; installieren Sie sie selbst.
update-now = Aktualisieren und neu starten
update-on-quit = Beim Beenden aktualisieren
update-later = Später
update-cancel = Abbrechen
update-skip = Diese Version überspringen
update-whats-new = Was ist neu
update-download = Herunterladen…
update-downloading = Wird geladen — { $done } von { $total } MB
update-checking = Die neue Kopie wird geprüft…
update-ready = Bereit.
update-ready-on-quit = Bereit: { -brand-name } { $version } wird beim Beenden eingesetzt.
update-restart-now = Jetzt neu starten
update-waits-rewrite = Wartet, bis das Umschreiben fertig ist.
update-waits-clean = Wartet, bis die Bereinigung fertig ist.
update-waits-download = Wartet, bis der Modell-Download fertig ist.
update-waits-compare = Der Vergleich enthält ungespeicherte Änderungen. Speichern Sie sie oder schließen Sie zuerst den Vergleich.
update-drops-pastes = { $count ->
        [one] Ein bereinigter eingefügter Text ist nur im Speicher und ist nach dem Neustart weg.
       *[other] { $count } bereinigte eingefügte Texte sind nur im Speicher und sind nach dem Neustart weg.
    }
update-notify-deb = Diese Kopie wurde mit apt installiert, also aktualisiert apt sie: „Herunterladen…“ speichert das Paket, sobald seine Signatur geprüft ist.
update-notify-move = macOS führt diese Kopie an einem Ort aus, an dem sie nicht ersetzt werden kann. Verschieben Sie { -brand-name } zuerst in „Programme“.
update-notify-unsigned = Diese Kopie ist nicht mit der Developer ID von { -brand-name } signiert und kann sich daher nicht selbst ersetzen.
update-notify-readonly = Diese Kopie liegt in einem Ordner, in den Sie nicht schreiben dürfen, und kann sich daher nicht selbst ersetzen.
update-notify-development = Ein Entwicklungs-Build ersetzt sich nicht selbst.
update-downloaded = Geprüft und gespeichert: { $path }
update-deb-verified = Geprüft. Installieren Sie es mit: sudo apt install { $path }
update-copy = Kopieren
update-show = Im Ordner zeigen
update-failed = Das Update wurde nicht eingesetzt: { $reason }. { -brand-name } ist unverändert.
update-reason-connection = keine Verbindung
update-reason-timeout = keine Antwort in der Zeit
update-reason-tls = die sichere Verbindung kam nicht zustande
update-reason-redirect = die Antwort war eine Weiterleitung, und Weiterleitungen wird nicht gefolgt
update-reason-status = die Antwort war { $status }
update-reason-too-large = die Antwort war größer, als ein Release-Manifest sein kann
update-reason-shape = die Antwort war kein Release-Manifest
update-reason-read = die Antwort brach ab
update-reason-longer = der Download war länger als angekündigt
update-reason-shorter = der Download endete zu früh
update-reason-sha256 = der Download ist nicht die signierte Datei
update-reason-write = der Download konnte nicht gespeichert werden
update-reason-cancelled = abgebrochen
update-reason-mount = das Disk-Image ließ sich nicht öffnen
update-reason-stage = die neue Kopie ließ sich nicht neben diese legen
update-reason-requirement = die neue Kopie ist nicht mit der Developer ID von { -brand-name } signiert
update-reason-gatekeeper = macOS hat die neue Kopie nicht als notarisiert angenommen
update-reason-identity = die neue Kopie ist nicht { -brand-name }
update-reason-version = die neue Kopie ist nicht die angebotene Version
update-reason-starts = die neue Kopie startete nicht
update-reason-swap = die beiden Kopien ließen sich nicht tauschen
cli-command-update = Prüfen, ob es eine neuere Version gibt, signiert und geprüft. Installiert nichts: Die Anwendung aktualisiert sich selbst, oder Sie laden die Datei herunter.
cli-arg-check = Jetzt prüfen: was installiert ist, welche Version für diese Installation die neueste geprüfte ist und wo es sie gibt.
cli-update-current = { -brand-name } { $version } ist die neueste geprüfte Version für diese Installation ({ $platform }, { $format }).
cli-update-available = { -brand-name } { $version } ist verfügbar, und ihre Signatur stimmt. Dies ist { $installed }.
cli-update-get = Aktualisieren Sie aus der Anwendung, oder laden Sie es herunter: { $url }
cli-update-get-deb = Herunterladen und mit sudo apt install ./{ $file } installieren — { $url }
cli-update-unverified = Eine neuere Version, { $version }, wurde angekündigt, aber ihre Signatur stimmte nicht, deshalb wird sie nicht angeboten.
cli-update-no-keys = Dieser Build enthält keinen Schlüssel, um die Signatur einer neuen Version zu prüfen, und kann daher nicht nach Updates suchen.
cli-update-no-build = Für diesen Computer wird keine Version von { -brand-name } gebaut.
cli-update-windows = Die Prüfung auf neue Versionen und das Aktualisieren sind unter Windows in dieser Version nicht dabei. Zum Aktualisieren installieren Sie mit dem nächsten Installationsprogramm über diese Kopie: { $url }
cli-update-failed = { $host } konnte nicht geprüft werden: { $reason }.
cli-update-installs-nothing = Die Kommandozeile installiert nichts. Aktualisieren Sie aus der Anwendung, oder laden Sie eine neue Version herunter: { $url }
cli-update-bad-base = WIPEMARK_UPDATE_BASE muss http auf einer Loopback-Adresse mit Port nennen, nicht { $value }.
