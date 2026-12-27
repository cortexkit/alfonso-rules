answer_empty = Die Antwort ist leer.
    .help = Schreib etwas oder wähle eine der Antworten.
answer_without_pictures = Bei dieser Frage kann die Antwort keine Bilder enthalten.
    .help = Sende sie ohne Bilder.
app_mixes_up_skills = Es gibt zwei Skills mit demselben Namen, und diese App kann nicht unterscheiden, welchen du meinst.
    .help = Aktualisiere die App.
app_repeated_wrongly = Die App hat das zweimal mit verschiedenem Inhalt gesendet.
    .help = Versuch es noch einmal.
app_too_old_for_change = Diese App ist zu alt für diese Änderung.
    .help = Aktualisiere die App und versuch es dann noch einmal.
asker_gone = Die Arbeit, zu der diese Frage gehört, ist beendet. Deine Antwort kommt dort nicht mehr an.
    .help = Falls es noch wichtig ist, schreib es dem Fonso im Chat.
automation_being_set_up = Diese Automatisierung wird noch eingerichtet.
    .help = Sieh gleich noch einmal nach.
automation_change_open = Deine Änderung ist gespeichert, aber die Automatisierung ist noch nicht eingerichtet.
    .help = Sieh gleich noch einmal nach.
automation_conflict = Eine Automatisierung wurde angehalten, weil sich zwei Versionen von ihr widersprechen.
automation_needs_own_change = Diese Automatisierung lässt sich nicht zusammen mit anderen Änderungen einschalten.
    .help = Schalte sie zuerst ein und ändere dann den Rest.
automation_not_installed = { $computer ->
        [here] Diese Automatisierung ist auf diesem Computer nicht installiert.
        [unnamed] Diese Automatisierung ist auf dem Computer nicht installiert.
       *[other] Diese Automatisierung ist auf { $computer } nicht installiert.
    }
    .help = Installiere sie zuerst.
automation_not_possible_here = { $computer ->
        [here] Diese Automatisierung kann auf diesem Computer nicht laufen, weil etwas fehlt, das sie braucht.
        [unnamed] Diese Automatisierung kann auf dem Computer nicht laufen, weil etwas fehlt, das sie braucht.
       *[other] Diese Automatisierung kann auf { $computer } nicht laufen, weil etwas fehlt, das sie braucht.
    }
automation_refused = Diese Automatisierung konnte nicht eingeschaltet werden.
background_work_failing = Einige der regelmäßigen Arbeiten, die „{ -agent-coordination }“ im Hintergrund erledigt, schlagen immer wieder fehl. Es wird automatisch noch einmal versucht.
    .help = Falls das so bleibt, lass { -cortexkit } sich selbst prüfen.
bus_unreachable = „{ -agent-coordination }“ kann den { -message-bus } nicht erreichen. Die Apps und deine anderen Computer zeigen deshalb vielleicht etwas Veraltetes.
    .help = Falls das so bleibt, lass { -cortexkit } sich selbst prüfen.
change_not_confirmed = Bei „Bestätige, dass du es bist“ wurde mit Nein geantwortet.
change_not_made = Ein Teil von { -cortexkit } war nicht erreichbar, deshalb wurde nichts geändert.
    .help = Versuch es noch einmal.
change_unknown = Es ist noch nicht bekannt, ob diese Änderung gemacht wurde.
    .help = Sieh in einer Minute nach, bevor du es noch einmal versuchst.
chat_already_here = Einer dieser Chats wurde schon importiert.
    .help = Lass ihn weg und versuch es dann noch einmal.
chat_module_unusable = „{ $module }“ hat die Erlaubnis, deine Chats einzusehen, kann das in diesem aber nicht. Deshalb hat der Chat nicht begonnen.
    .help = Aktualisiere „{ $module }“ oder schalte es aus.
chat_state_unreadable = Nachrichten an einen Fonso warten, weil sein Programm nicht meldet, ob es gerade beschäftigt ist. Sie bleiben gespeichert.
chat_was_replaced = Dieser Fonso macht inzwischen in einem anderen Chat weiter, deshalb wurde nichts geändert.
    .help = Versuch es noch einmal.
computer_starts_nothing = { $computer ->
        [here] Ein anderer deiner Computer hat diesen ersetzt, deshalb startet hier nichts.
        [unnamed] Ein anderer deiner Computer hat den Computer ersetzt, deshalb startet dort nichts.
       *[other] Ein anderer deiner Computer hat { $computer } ersetzt, deshalb startet dort nichts.
    }
    .help = { $computer ->
        [here] Nutze deine Fonsos auf dem anderen Computer oder behalte diesen als neuen Computer.
        [unnamed] Nutze deine Fonsos auf dem anderen Computer oder behalte den ersetzten als neuen Computer.
       *[other] Nutze deine Fonsos auf dem anderen Computer oder behalte { $computer } als neuen Computer.
    }
confirmation_not_ready = „Bestätige, dass du es bist“ kann noch nicht angezeigt werden.
    .help = Versuch es gleich noch einmal.
data_check_unfinished = „{ -agent-coordination }“ konnte die Prüfung der eigenen Daten nicht abschließen. Das heißt nicht, dass damit etwas nicht stimmt.
delivery_not_possible = Auf diesem Weg kann der Fonso das nicht bekommen.
    .help = Wähle einen anderen Weg.
file_changed_meanwhile = Diese Datei hat sich geändert, während sie geöffnet wurde.
    .help = Öffne sie noch einmal.
file_not_picture = Einer Antwort kannst du nur Bilder anhängen.
    .help = Wähle ein Bild im Format PNG, JPEG, GIF oder WebP.
file_too_large = Diese Datei ist größer als { $most }.
    .help = Wähle eine kleinere.
finished_work_waiting = Fertige Aufgaben warten darauf, eingetragen zu werden. Ihre Ergebnisse bleiben erhalten.
first_message_unknown = Es ist noch nicht bekannt, ob deine erste Nachricht angekommen ist.
    .help = Sieh in einer Minute nach, ob der Schnellchat da ist, bevor du die Nachricht noch einmal sendest.
folder_not_approved = { $folder ->
        [missing] Dieser Ordner ist für das Projekt nicht genehmigt.
       *[other] Der Ordner { $folder } ist für das Projekt nicht genehmigt.
    }
    .help = Genehmige ihn im Projekt oder wähle einen anderen.
folder_not_found = { $folder ->
        [missing] Dieser Ordner ist nicht da.
       *[other] Der Ordner { $folder } ist nicht da.
    }
    .help = Wähle einen anderen.
folder_not_readable = { $folder ->
        [missing] Dieser Ordner lässt sich nicht öffnen.
       *[other] Der Ordner { $folder } lässt sich nicht öffnen.
    }
    .help = { $computer ->
        [here] Falls dieser Computer fragt, ob { -cortexkit } ihn öffnen darf, erlaube es. Versuch es dann noch einmal.
        [unnamed] Falls der Computer fragt, ob { -cortexkit } ihn öffnen darf, erlaube es dort. Versuch es dann noch einmal.
       *[other] Falls { $computer } fragt, ob { -cortexkit } ihn öffnen darf, erlaube es dort. Versuch es dann noch einmal.
    }
folder_too_broad = Das ist dein ganzer Datenträger oder dein ganzer Benutzerordner.
    .help = Wähle einen Ordner darin.
fonso_archived = { $fonso ->
        [unnamed] Dieser Fonso ist archiviert.
       *[other] { $fonso } ist archiviert.
    }
    .help = Hol den Fonso zuerst zurück.
fonso_data_moving = Dieser Fonso wird gerade auf einen anderen Computer verschoben.
    .help = Versuch es in ein paar Sekunden noch einmal.
fonso_gone = { $computer ->
        [here] Dieser Fonso ist nicht mehr auf diesem Computer.
        [unnamed] Dieser Fonso ist nicht mehr auf dem Computer.
       *[other] Dieser Fonso ist nicht mehr auf { $computer }.
    }
fonso_has_reports = An diesen Fonso berichten noch andere.
    .help = Lass sie zuerst an jemand anderen berichten.
fonso_moved_away = Dieser Fonso wurde auf einen anderen Computer verschoben.
    .help = Mach die Änderung dort.
fonso_moving = { $fonso ->
        [unnamed] Dieser Fonso wird gerade auf einen anderen Computer verschoben.
       *[other] { $fonso } wird gerade auf einen anderen Computer verschoben.
    }
    .help = Mach die Änderung, wenn das fertig ist.
fonso_on_other_computer = { $on ->
        [missing] { $fonso ->
                [unnamed] Dieser Fonso läuft auf einem anderen Computer.
               *[other] { $fonso } läuft auf einem anderen Computer.
            }
        [unnamed] { $fonso ->
                [unnamed] Dieser Fonso läuft auf einem anderen Computer.
               *[other] { $fonso } läuft auf einem anderen Computer.
            }
       *[other] { $fonso ->
                [unnamed] Dieser Fonso läuft auf { $on }.
               *[other] { $fonso } läuft auf { $on }.
            }
    }
    .help = Ändere es dort.
fonso_still_starting = { $fonso ->
        [unnamed] Dieser Fonso wird noch eingerichtet.
       *[other] { $fonso } wird noch eingerichtet.
    }
    .help = Versuch es noch einmal, wenn das fertig ist.
form_incomplete = In diesem Formular fehlen Antworten, oder sie passen nicht.
    .help = Sieh sie dir noch einmal an.
health_outdated = Der Status von „{ -agent-coordination }“ wurde seit einer Weile nicht erneuert und stimmt vielleicht nicht mehr.
hire_chat_not_started = Der Chat konnte nicht gestartet werden.
    .help = { $again ->
        [by_itself] Es wird automatisch noch einmal versucht.
       *[other] Schick diesen Fonso in den Ruhestand und stell dann einen neuen ein.
    }
hire_choices_open = Auf dieser Karte ist noch nicht alles ausgewählt.
    .help = Triff die offenen Entscheidungen und genehmige dann den neuen Fonso.
hire_first_message_unsent = Der Chat ist gestartet, aber die erste Nachricht konnte nicht gesendet werden.
    .help = { $again ->
        [by_itself] Es wird automatisch noch einmal versucht.
       *[other] Schick diesen Fonso in den Ruhestand und stell dann einen neuen ein.
    }
hire_folder_left_project = Der Ordner, in dem dieser Fonso startet, gehört nicht mehr zum Projekt.
    .help = { $again ->
        [by_itself] Füge ihn dem Projekt wieder hinzu. Dann wird es automatisch noch einmal versucht.
       *[other] Füge ihn dem Projekt wieder hinzu. Schick dann diesen Fonso in den Ruhestand und stell einen neuen ein.
    }
hire_folder_missing = Der Ordner, in dem dieser Fonso startet, ist nicht mehr da.
    .help = { $again ->
        [by_itself] Leg ihn zurück. Dann wird es automatisch noch einmal versucht.
       *[other] Schick diesen Fonso in den Ruhestand und stell dann einen neuen mit einem anderen Ordner ein.
    }
hire_folder_not_approved = Der Ordner, in dem dieser Fonso startet, ist für das Projekt nicht genehmigt.
    .help = { $again ->
        [by_itself] Genehmige ihn im Projekt. Dann wird es automatisch noch einmal versucht.
       *[other] Genehmige ihn im Projekt. Schick dann diesen Fonso in den Ruhestand und stell einen neuen ein.
    }
hire_install_changed = Was diese Persona installiert, hat sich geändert, deshalb wurde niemand eingestellt.
    .help = Lass dir den Fonso noch einmal vorschlagen, damit du siehst, was neu ist.
hire_install_expired = Dieser Vorschlag hat zu lange gewartet, deshalb wurde niemand eingestellt.
    .help = Lass dir den Fonso noch einmal vorschlagen.
hire_install_refused = Diese Persona konnte nicht installiert werden, deshalb wurde niemand eingestellt.
hire_model_not_offered = { $computer ->
        [here] Das Modell für diesen Fonso ist auf diesem Computer nicht mehr verfügbar.
        [unnamed] Das Modell für diesen Fonso ist auf dem Computer nicht mehr verfügbar.
       *[other] Das Modell für diesen Fonso ist auf { $computer } nicht mehr verfügbar.
    }
    .help = { $again ->
        [by_itself] Es wird automatisch noch einmal versucht. Falls das Modell nicht wiederkommt, schick diesen Fonso in den Ruhestand und stell einen neuen mit einem anderen Modell ein.
       *[other] Schick diesen Fonso in den Ruhestand und stell dann einen neuen mit einem anderen Modell ein.
    }
hire_own_folder_unavailable = Der eigene Ordner dieses Fonso lässt sich nicht öffnen.
    .help = { $again ->
        [by_itself] Prüfe, ob der Datenträger funktioniert und noch Platz hat. Der Start wird automatisch noch einmal versucht.
       *[other] Prüfe, ob der Datenträger funktioniert und noch Platz hat. Schick dann diesen Fonso in den Ruhestand und stell einen neuen ein.
    }
hire_persona_changed = Diese Persona wurde nach dem Vorschlag geändert, deshalb wurde niemand eingestellt.
    .help = Lass dir den Fonso noch einmal vorschlagen, damit du die neue Version siehst.
hire_persona_not_allowed = Mit dieser Persona kann kein Fonso eingestellt werden.
    .help = Wähle eine von { -cortexkit }.
hire_persona_not_ready = Die Persona dieses Fonso ist noch nicht bereit.
    .help = { $again ->
        [by_itself] Es wird automatisch noch einmal versucht.
       *[other] Schick diesen Fonso in den Ruhestand und stell dann einen neuen ein.
    }
hire_place_not_possible = Ein solcher Fonso kann hier nicht eingestellt werden.
    .help = Wähle ein anderes Projekt oder einen anderen Arbeitsbereich.
hire_program_busy = Das Programm, in dem der Chat dieses Fonso läuft, ist beschäftigt.
    .help = { $again ->
        [by_itself] Es wird automatisch noch einmal versucht.
       *[other] Schick diesen Fonso in den Ruhestand und stell dann einen neuen ein.
    }
hire_program_too_old = Das Programm, in dem der Chat dieses Fonso läuft, kann keine neuen Chats starten.
    .help = { $again ->
        [by_itself] Installiere die Updates. Dann wird es automatisch noch einmal versucht.
       *[other] Installiere die Updates. Schick dann diesen Fonso in den Ruhestand und stell einen neuen ein.
    }
hire_program_unreachable = Das Programm, in dem der Chat dieses Fonso läuft, antwortet nicht.
    .help = { $again ->
        [by_itself] Prüfe, ob das Programm läuft. Der Start wird automatisch noch einmal versucht.
       *[other] Schick diesen Fonso in den Ruhestand und stell dann einen neuen ein.
    }
hire_proposal_closed = Dieser Vorschlag ist nicht mehr offen.
hire_publisher_unconfirmed = Diese Persona bringt Skills von einem Herausgeber mit, den du noch nicht bestätigt hast. Deshalb wurde niemand eingestellt.
    .help = Installiere die Persona zuerst selbst, damit du dir die Skills ansehen kannst.
hire_workspace_folder_elsewhere = { $computer ->
        [here] Der Ordner des Arbeitsbereichs ist nicht auf diesem Computer.
        [unnamed] Der Ordner des Arbeitsbereichs ist nicht auf dem Computer.
       *[other] Der Ordner des Arbeitsbereichs ist nicht auf { $computer }.
    }
    .help = { $computer ->
        [here] { $again ->
                [by_itself] Wähle einen Ordner auf diesem Computer. Dann wird es automatisch noch einmal versucht.
               *[other] Wähle einen Ordner auf diesem Computer. Schick dann diesen Fonso in den Ruhestand und stell einen neuen ein.
            }
        [unnamed] { $again ->
                [by_itself] Wähle einen Ordner auf dem Computer. Dann wird es automatisch noch einmal versucht.
               *[other] Wähle einen Ordner auf dem Computer. Schick dann diesen Fonso in den Ruhestand und stell einen neuen ein.
            }
       *[other] { $again ->
                [by_itself] Wähle einen Ordner auf { $computer }. Dann wird es automatisch noch einmal versucht.
               *[other] Wähle einen Ordner auf { $computer }. Schick dann diesen Fonso in den Ruhestand und stell einen neuen ein.
            }
    }
hire_workspace_folder_not_approved = Der Ordner des Arbeitsbereichs ist noch nicht genehmigt.
    .help = { $again ->
        [by_itself] Genehmige ihn im Arbeitsbereich. Dann wird es automatisch noch einmal versucht.
       *[other] Genehmige ihn im Arbeitsbereich. Schick dann diesen Fonso in den Ruhestand und stell einen neuen ein.
    }
hire_workspace_without_folder = Der Arbeitsbereich hat noch keinen Ordner.
    .help = { $again ->
        [by_itself] Wähle einen für den Arbeitsbereich. Dann wird es automatisch noch einmal versucht.
       *[other] Wähle einen für den Arbeitsbereich. Schick dann diesen Fonso in den Ruhestand und stell einen neuen ein.
    }
import_cannot_repeat = Beim Import dieses Chats hilft kein neuer Versuch.
    .help = Starte für ihn einen neuen Import.
import_chat_too_new = Dieser Chat kommt aus einer Version seines Programms, die { -cortexkit } noch nicht lesen kann.
    .help = Aktualisiere { -cortexkit } und versuch es dann noch einmal.
import_chat_unreadable = Dieser Chat konnte nicht umgewandelt werden, deshalb wurde für ihn nichts angelegt.
import_copy_changed = Dieser Chat hat sich nach der Prüfung geändert, deshalb wurde sein Import gestoppt.
    .help = Starte für ihn einen neuen Import.
import_gone = Diesen Import gibt es nicht mehr.
    .help = Sieh dir deine Importe noch einmal an.
import_main_fonso_gone = Der Fonso, an den dieser Chat berichten sollte, ist im Ruhestand.
    .help = Importiere den Chat noch einmal.
import_not_enough_space = Für die Umwandlung dieses Chats ist zu wenig Speicherplatz frei.
    .help = Schaff etwas Platz und versuch es dann noch einmal.
import_not_stopped = Der Import dieses Chats ist nicht stehen geblieben, deshalb gibt es nichts zu wiederholen.
import_old_folder = Dieser Chat kann in seinem neuen Ordner noch nicht starten, weil sein Programm noch den alten sucht.
    .help = Aktualisiere { -cortexkit } und versuch es dann noch einmal.
import_persona_missing = { $computer ->
        [here] Die Persona dieses Fonso ist auf diesem Computer nicht installiert.
        [unnamed] Die Persona dieses Fonso ist auf dem Computer nicht installiert.
       *[other] Die Persona dieses Fonso ist auf { $computer } nicht installiert.
    }
    .help = Installiere sie und versuch es dann noch einmal. Der Fonso und der Chat bleiben, wie sie sind.
import_persona_needs_choices = Bei der Persona dieses Fonso musst du Optionen wählen, deshalb wurde für diesen Chat noch nichts angelegt.
    .help = Installiere die Persona zuerst selbst und versuch es dann noch einmal.
import_persona_not_installed = Die Persona dieses Fonso konnte nicht installiert werden, deshalb wurde für diesen Chat noch nichts angelegt.
    .help = Prüfe die Internetverbindung und versuch es dann noch einmal.
import_persona_refused = Ein Teil von { -cortexkit } hat die Persona dieses Fonso abgelehnt, deshalb wurde für diesen Chat noch nichts angelegt.
    .help = Versuch es noch einmal. Falls der Import wieder stehen bleibt, aktualisiere { -cortexkit }.
import_program_missing = { $computer ->
        [here] Das Programm, aus dem dieser Chat kommt, ist auf diesem Computer nicht installiert.
        [unnamed] Das Programm, aus dem dieser Chat kommt, ist auf dem Computer nicht installiert.
       *[other] Das Programm, aus dem dieser Chat kommt, ist auf { $computer } nicht installiert.
    }
    .help = Installiere es und versuch es dann noch einmal.
import_project_memories_stopped = Das Gedächtnis und die Notizen dieses Projekts konnten nicht übernommen werden.
import_publisher_unconfirmed = Die Persona dieses Fonso bringt Skills von einem Herausgeber mit, den du nicht bestätigt hast. Deshalb wurde für diesen Chat noch nichts angelegt.
    .help = Installiere die Persona zuerst selbst, damit du dir die Skills ansehen kannst. Versuch es dann noch einmal.
import_running = Es läuft schon ein Import.
    .help = Warte, bis er fertig ist, und versuch es dann noch einmal.
import_stopped = Der Import dieses Chats ist stehen geblieben.
import_stopped_early = Der Import ist stehen geblieben, bevor für diesen Chat ein Fonso angelegt wurde.
    .help = Versuch es noch einmal.
import_stopped_for_good = Der Import dieses Chats ist stehen geblieben, nachdem der Fonso angelegt war, und kann nicht fortgesetzt werden.
    .help = Schick diesen Fonso in den Ruhestand und importiere den Chat dann noch einmal.
import_summaries_stopped = Der Import ist beim Kopieren der Zusammenfassungen dieses Chats stehen geblieben.
    .help = Versuch es noch einmal. Der Import macht mit demselben Fonso dort weiter, wo er aufgehört hat.
import_undo_history_stopped = Der Import ist stehen geblieben, während kopiert wurde, was sich in diesem Chat rückgängig machen lässt.
    .help = Versuch es noch einmal. Der Import macht mit demselben Fonso dort weiter, wo er aufgehört hat.
import_waits_for_main_fonso = Dieser Chat wartet auf die Leitung seines Projekts, deren Import stehen geblieben ist.
    .help = Versuch es zuerst mit diesem Import noch einmal.
internal_fault = In „{ -agent-coordination }“ ist ein Fehler aufgetreten, deshalb geht im Moment nicht alles.
    .help = Starte „{ -agent-coordination }“ neu.
item_not_available = { $computer ->
        [here] Auf diesem Computer wird das im Moment nicht angeboten.
        [unnamed] Auf dem Computer wird das im Moment nicht angeboten.
       *[other] Auf { $computer } wird das im Moment nicht angeboten.
    }
meeting_not_started = Diese Besprechung hat noch nicht begonnen.
    .help = Sie beginnt automatisch, sobald genug Mitglieder da sind.
messages_waiting = Wichtige Nachrichten an deine Fonsos warten länger als sonst. Sie bleiben gespeichert.
model_not_offered = { $computer ->
        [here] { $model } ist hier nicht verfügbar.
        [unnamed] { $model } ist auf dem Computer nicht verfügbar.
       *[other] { $model } ist auf { $computer } nicht verfügbar.
    }
    .help = Wähle ein anderes Modell.
needed_by_persona = Die Persona dieses Fonso braucht das, deshalb bleibt es eingeschaltet.
no_account_usable = Für die Modelle dieser Aufgabe lässt sich kein Konto verwenden.
    .help = Prüfe deine Anmeldungen.
no_model_available = Für diese Aufgabe war kein Modell verfügbar.
    .help = Bitte den Fonso dieser Aufgabe, sie später noch einmal zu starten.
no_model_fits = Keines der Modelle, die du erlaubst, kann diese Aufgabe erledigen.
    .help = Erlaube mehr Modelle oder melde dich bei einem weiteren Konto an.
no_model_free = Alle Modelle, die diese Aufgabe erledigen könnten, sind gerade beschäftigt oder aufgebraucht.
    .help = Bitte den Fonso dieser Aufgabe, sie später noch einmal zu starten.
no_program_fits = { $computer ->
        [here] Kein Programm auf diesem Computer kann diese Aufgabe ausführen.
        [unnamed] Kein Programm auf dem Computer kann diese Aufgabe ausführen.
       *[other] Kein Programm auf { $computer } kann diese Aufgabe ausführen.
    }
    .help = Prüfe, ob die „{ -model-runner }“ läuft, oder installiere ein weiteres Agentenprogramm.
no_program_for_messages = Nachrichten an einen Fonso konnten nicht zugestellt werden, weil kein Programm da war, das sie annimmt. Sie bleiben gespeichert und gehen hinaus, sobald ein Programm da ist.
older_messages_need_update = { $fonso ->
        [unnamed] Die älteren Nachrichten dieses Fonso lassen sich noch nicht in das andere Programm mitnehmen.
       *[other] Die älteren Nachrichten von { $fonso } lassen sich noch nicht in das andere Programm mitnehmen.
    }
    .help = Aktualisiere { -cortexkit } und versuch es dann noch einmal.
older_messages_not_readable_there = { $fonso ->
        [unnamed] { $program } kann die älteren Nachrichten dieses Fonso nicht lesen, deshalb würden sie dort fehlen.
       *[other] { $program } kann die älteren Nachrichten von { $fonso } nicht lesen, deshalb würden sie dort fehlen.
    }
    .help = Wähle ein anderes Programm.
older_messages_not_ready = { $fonso ->
        [unnamed] Die älteren Nachrichten dieses Fonso wären zurückgeblieben, deshalb hat der Wechsel in das andere Programm nicht begonnen.
       *[other] Die älteren Nachrichten von { $fonso } wären zurückgeblieben, deshalb hat der Wechsel in das andere Programm nicht begonnen.
    }
    .help = Versuch es gleich noch einmal.
only_from_your_apps = Das kannst nur du selbst, in deinen eigenen Apps, in denen du angemeldet bist.
other_computers_too_old = Noch nicht alle deine Computer können das.
    .help = Aktualisiere { -cortexkit } auf den anderen.
own_store_damaged = Die Datenbank von „{ -agent-coordination }“ ist beschädigt, deshalb wird nur noch gelesen und nichts geändert.
    .help = Lass { -cortexkit } sich selbst prüfen, um zu sehen, was nicht stimmt.
own_store_in_use = „{ -agent-coordination }“ wartet darauf, dass ein anderes Programm die Datenbank freigibt. Das dauert meist weniger als eine Minute.
own_store_unreadable = „{ -agent-coordination }“ konnte die eigene Datenbank nicht lesen.
    .help = Prüfe, ob der Datenträger funktioniert und noch Platz hat.
permission_answers_slow = Deine Antworten auf Fragen nach Berechtigungen werden nur langsam verarbeitet. Keine geht verloren.
persona_base_not_possible = Eine eigene Persona kann nicht auf dieser aufbauen.
    .help = Wähle eine andere als Grundlage.
persona_edited_meanwhile = Diese Persona wurde geändert, seit du sie geöffnet hast.
    .help = Öffne die neueste Version und mach dann deine Änderung.
persona_in_move = { $fonsos ->
        [missing] Fonsos mit dieser Persona werden gerade auf einen anderen Computer verschoben.
        [one] { $fonsos } wird gerade mit dieser Persona auf einen anderen Computer verschoben.
       *[other] { $fonsos } werden gerade mit dieser Persona auf einen anderen Computer verschoben.
    }
    .help = Versuch es danach noch einmal.
persona_in_use = { $fonsos ->
        [missing] Diese Persona wird noch verwendet.
        [one] { $fonsos } verwendet diese Persona noch.
       *[other] { $fonsos } verwenden diese Persona noch.
    }
    .help = { $fonsos ->
        [missing] Wähle dort, wo sie verwendet wird, zuerst eine andere.
        [one] Gib diesem Fonso zuerst eine andere Persona.
       *[other] Gib ihnen zuerst eine andere Persona.
    }
persona_name_taken = Du hast schon eine Persona mit diesem Namen.
    .help = Wähle einen anderen Namen.
persona_needed_for_sessions = Schnellchats verwenden diese Persona und könnten mit dieser Änderung nicht mehr starten.
    .help = Wähle für sie zuerst eine andere Persona.
persona_not_installed = { $computer ->
        [here] Diese Persona ist auf diesem Computer nicht installiert.
        [unnamed] Diese Persona ist auf dem Computer nicht installiert.
       *[other] Diese Persona ist auf { $computer } nicht installiert.
    }
    .help = Installiere sie oder wähle eine andere.
persona_not_taken_yet = Die neue Persona ist gespeichert, aber der Chat verwendet sie noch nicht.
    .help = Wähle sie noch einmal, um es neu zu versuchen.
persona_only_for_fonsos = Diese Persona ist nur für Fonsos, nicht für Schnellchats.
    .help = Wähle eine andere Persona.
persona_option_fixed = Diese Option lässt sich in einer eigenen Persona nicht ändern.
persona_option_taken = Die Persona, auf der diese aufbaut, hat schon eine Option mit diesem Namen.
    .help = Gib deiner einen anderen Namen.
persona_part_missing = { $computer ->
        [here] Etwas, das diese Persona braucht, ist auf diesem Computer nicht verfügbar.
        [unnamed] Etwas, das diese Persona braucht, ist auf dem Computer nicht verfügbar.
       *[other] Etwas, das diese Persona braucht, ist auf { $computer } nicht verfügbar.
    }
    .help = Wähle eine andere Persona oder installiere, was fehlt.
persona_text_has_errors = Die Anweisungen der Persona enthalten Fehler.
    .help = Korrigiere sie und speichere dann noch einmal.
persona_too_many_layers = Diese Persona baut auf zu vielen anderen auf.
    .help = Wähle als Grundlage eine, die näher am Original ist.
plan_being_reviewed = Dieser Plan wird gerade noch einmal geprüft.
    .help = Antworte, wenn die neue Version da ist.
plugins_unread = Die Plugins dieses Fonso konnten nicht geprüft werden.
    .help = Versuch es noch einmal.
program_already_used = { $fonso ->
        [unnamed] Dieser Fonso läuft schon in { $program }.
       *[other] { $fonso } läuft schon in { $program }.
    }
program_cannot_host = { $program } kann den Chat dieses Fonso nicht ausführen.
    .help = Wähle ein anderes Programm.
program_change_gone = Diesen Wechsel gibt es nicht mehr.
program_change_needs_part = { $module ->
        [missing] Ein Teil von { -cortexkit } läuft nicht, deshalb kann der Wechsel in das andere Programm nicht beginnen.
       *[other] „{ $module }“ läuft nicht, deshalb kann der Wechsel in das andere Programm nicht beginnen.
    }
    .help = { $module ->
        [missing] Versuch es noch einmal, wenn alles läuft.
       *[other] Versuch es noch einmal, wenn „{ $module }“ läuft.
    }
program_change_past_stop = Dieser Wechsel lässt sich nicht mehr stoppen. Er wird abgeschlossen oder automatisch rückgängig gemacht.
program_change_running = { $fonso ->
        [unnamed] Dieser Fonso wechselt schon in ein anderes Programm.
       *[other] { $fonso } wechselt schon in ein anderes Programm.
    }
program_change_unchecked = { $fonso ->
        [unnamed] Es ließ sich nicht prüfen, ob das Gedächtnis dieses Fonso in das andere Programm mitkommt.
       *[other] Es ließ sich nicht prüfen, ob das Gedächtnis von { $fonso } in das andere Programm mitkommt.
    }
    .help = Versuch es gleich noch einmal.
program_keeps_model = Das Programm, in dem dieser Chat läuft, kann das Modell eines laufenden Chats nicht ändern.
    .help = Installiere die Updates oder beginne einen neuen Chat mit dem anderen Modell.
program_not_ready = { $program } kann gerade keinen Chat starten.
    .help = Versuch es gleich noch einmal oder wähle ein anderes Programm.
project_folder_not_here = { $folder ->
        [missing] { $computer ->
                [here] Der Ordner dieses Projekts ist nicht auf diesem Computer.
                [unnamed] Der Ordner dieses Projekts ist nicht auf dem Computer.
               *[other] Der Ordner dieses Projekts ist nicht auf { $computer }.
            }
       *[other] { $computer ->
                [here] Der Ordner { $folder } dieses Projekts ist nicht auf diesem Computer.
                [unnamed] Der Ordner { $folder } dieses Projekts ist nicht auf dem Computer.
               *[other] Der Ordner { $folder } dieses Projekts ist nicht auf { $computer }.
            }
    }
    .help = { $computer ->
        [here] Wähle einen Ordner auf diesem Computer oder einen anderen Computer.
        [unnamed] Wähle einen Ordner auf dem Computer oder einen anderen Computer.
       *[other] Wähle einen Ordner auf { $computer } oder einen anderen Computer.
    }
project_gets_fonso = Für eines dieser Projekte wird schon ein Fonso eingerichtet.
    .help = Versuch es noch einmal, wenn das fertig ist.
project_has_fonso = { $fonso ->
        [missing] Dieses Projekt hat schon eine Leitung.
        [unnamed] Dieses Projekt hat schon eine Leitung.
       *[other] Dieses Projekt hat schon eine Leitung: { $fonso }.
    }
    .help = { $fonso ->
        [missing] Gib beim Einstellen an, dass der neue Fonso an die Projektleitung berichtet.
        [unnamed] Gib beim Einstellen an, dass der neue Fonso an die Projektleitung berichtet.
       *[other] Gib beim Einstellen an, dass der neue Fonso an { $fonso } berichtet.
    }
project_has_unfinished_hire = { $fonso ->
        [unnamed] Für dieses Projekt wurde ein Fonso eingestellt, aber das wurde nicht abgeschlossen.
       *[other] { $fonso } wurde für dieses Projekt eingestellt, aber das wurde nicht abgeschlossen.
    }
    .help = { $fonso ->
        [unnamed] Schick diesen Fonso in den Ruhestand und stell dann einen neuen ein.
       *[other] Schick { $fonso } in den Ruhestand und stell dann einen neuen Fonso ein.
    }
project_unknown_here = { $computer ->
        [here] Dieser Computer kennt dieses Projekt nicht.
        [unnamed] Der Computer kennt dieses Projekt nicht.
       *[other] { $computer } kennt dieses Projekt nicht.
    }
    .help = Falls du es gerade erst angelegt hast, versuch es gleich noch einmal.
project_without_folder = Dieses Projekt oder dieser Arbeitsbereich hat noch keinen Ordner.
    .help = Wähle zuerst einen Ordner dafür.
project_without_fonso = Dieses Projekt hat noch keine Leitung, an die ein neuer Fonso berichten könnte.
    .help = Stell zuerst die Projektleitung ein.
projects_unreadable = Deine Projekte können gerade nicht gelesen werden, deshalb wurde nichts gestartet.
    .help = Versuch es gleich noch einmal.
purpose_missing = Sag, wofür dieser Fonso da ist.
purpose_too_long = { $most ->
        [missing] Deine Beschreibung, wofür dieser Fonso da ist, ist zu lang.
        [one] Deine Beschreibung, wofür dieser Fonso da ist, ist zu lang. Höchstens { $most } Zeichen ist möglich.
       *[other] Deine Beschreibung, wofür dieser Fonso da ist, ist zu lang. Höchstens { $most } Zeichen sind möglich.
    }
question_answered = Diese Frage ist schon beantwortet.
question_changed = Diese Frage hat sich geändert, während du geantwortet hast.
    .help = Sieh sie dir noch einmal an und antworte dann.
question_closed = Diese Frage ist schon geschlossen.
question_gone = Diese Frage gibt es nicht mehr.
question_not_saved = Das konnte nicht gespeichert werden.
    .help = Versuch es noch einmal.
question_not_yours = Diese Frage ist nicht an dich gerichtet.
question_waits_for_fonso = { $fonso ->
        [missing] Diese Frage ist für einen anderen Fonso.
        [unnamed] Diese Frage ist für einen anderen Fonso.
       *[other] Diese Frage ist für { $fonso }.
    }
    .help = { $fonso ->
        [missing] Der Fonso kann antworten oder die Frage an dich weitergeben.
        [unnamed] Der Fonso kann antworten oder die Frage an dich weitergeben.
       *[other] { $fonso } kann antworten oder die Frage an dich weitergeben.
    }
reason_missing = Sag, warum das nicht behoben wird.
records_not_readable_now = „{ -agent-coordination }“ kommt gerade nicht an die eigenen Aufzeichnungen heran.
    .help = Versuch es gleich noch einmal.
records_skipped = „{ -agent-coordination }“ hat einige Nachrichten übersprungen, die nicht lesbar waren.
release_details_wrong = Eine der Angaben zu dieser Veröffentlichung kann nicht verwendet werden.
    .help = Prüfe die Angaben und versuch es dann noch einmal.
release_needs_catalog_base = Diese Persona kann nicht veröffentlicht werden, weil sie auf einer aufbaut, die nicht im Katalog ist.
    .help = Lass sie zuerst auf einer Persona aus dem Katalog aufbauen.
release_not_written = Der Ordner für diese Veröffentlichung konnte nicht geschrieben werden.
    .help = Prüfe, ob genug Speicherplatz frei ist, und versuch es dann noch einmal.
release_running = Diese Veröffentlichung wird schon vorbereitet.
    .help = Warte, bis das fertig ist.
release_version_taken = Diese Version ist schon veröffentlicht.
    .help = Wähle eine höhere Versionsnummer.
release_without_changes = Seit diese Persona zuletzt veröffentlicht wurde, hat sich nichts geändert.
reports_in_a_circle = Diese Fonsos würden aneinander berichten.
    .help = Wähle jemand anderen, an den berichtet wird.
reports_to_needs_update = Damit ein Fonso an einen anderen berichten kann, ist eine neuere Version von { -cortexkit } nötig.
    .help = Aktualisiere { -cortexkit } oder stell den Fonso ein, ohne anzugeben, an wen berichtet wird.
reports_to_not_possible = An den Fonso, den du gewählt hast, kann niemand berichten.
    .help = Wähle einen anderen aus demselben Arbeitsbereich.
request_slow = Eine Anfrage an die „{ -agent-coordination }“ dauert viel länger als sonst.
restore_cut_off = Die Wiederherstellung ist auf halbem Weg stehen geblieben, deshalb sind deine Fonsos noch nicht zurück.
    .help = { $computer ->
        [here] Mach die Wiederherstellung rückgängig und starte sie dann noch einmal. Die Daten, die vorher auf diesem Computer waren, sind noch da.
        [unnamed] Mach die Wiederherstellung rückgängig und starte sie dann noch einmal. Die Daten, die vorher auf dem Computer waren, sind noch da.
       *[other] Mach die Wiederherstellung rückgängig und starte sie dann noch einmal. Die Daten, die vorher auf { $computer } waren, sind noch da.
    }
review_gone = Diese Durchsicht gibt es nicht mehr.
review_note_too_long = Diese Notiz ist zu lang.
    .help = Kürze sie oder schreib zwei.
room_being_created = Dieser Raum wird noch angelegt.
    .help = Versuch es gleich noch einmal.
room_being_repaired = Dieser Raum wird schon repariert.
    .help = Du bekommst einen Hinweis, wenn das fertig ist.
room_busy = In diesem Raum ist gerade zu viel los.
    .help = Versuch es gleich noch einmal.
room_by_invitation = In diesen Raum kommst du nur mit einer Einladung.
    .help = Bitte jemanden darum, der schon im Raum ist.
room_cannot_be_repaired = Dieser Raum lässt sich nicht sicher reparieren.
    .help = Leg einen neuen an, um weiterzumachen.
room_change_unsaved = Es ist nicht sicher, ob diese Änderung am Raum gespeichert wurde.
    .help = Sieh im Raum nach, bevor du es noch einmal versuchst.
room_closed = Dieser Raum ist geschlossen.
    .help = Leg einen neuen an, um weiterzumachen.
room_damaged = Dieser Raum ist beschädigt.
    .help = Repariere ihn und versuch es dann noch einmal.
room_entered_already = Du bist schon in diesem Raum.
room_fonso_already_in = { $fonso ->
        [missing] Dieser Fonso ist schon in diesem Raum.
        [unnamed] Dieser Fonso ist schon in diesem Raum.
       *[other] { $fonso } ist schon in diesem Raum.
    }
room_fonso_has_no_chat = { $fonso ->
        [missing] Dieser Fonso hat keinen laufenden Chat.
        [unnamed] Dieser Fonso hat keinen laufenden Chat.
       *[other] { $fonso } hat keinen laufenden Chat.
    }
    .help = Starte den Chat und lade den Fonso dann noch einmal ein.
room_fonso_not_in = { $fonso ->
        [missing] Dieser Fonso ist nicht mehr in diesem Raum.
        [unnamed] Dieser Fonso ist nicht mehr in diesem Raum.
       *[other] { $fonso } ist nicht mehr in diesem Raum.
    }
room_fonso_place_unknown = { $fonso ->
        [missing] Dieser Fonso ist gerade nicht erreichbar.
        [unnamed] Dieser Fonso ist gerade nicht erreichbar.
       *[other] { $fonso } ist gerade nicht erreichbar.
    }
    .help = Versuch es in einer Minute noch einmal.
room_gone = Diesen Raum gibt es nicht mehr.
room_member_stays = { $who ->
        [you] Du kannst dich nicht selbst aus einem Raum entfernen. Verlass den Raum stattdessen.
        [person] Aus einem Raum lassen sich nur Fonsos entfernen.
       *[other] Der Fonso, der einen Raum leitet, lässt sich nicht daraus entfernen.
    }
room_members_only_here = Du kannst nur die Mitglieder einer Besprechung ändern, an der du teilnimmst.
    .help = Tritt ihr zuerst bei.
room_messages_stuck = Nachrichten in Räumen kommen gerade nicht bei deinen Fonsos an. Sie bleiben gespeichert.
room_not_damaged = Dieser Raum ist nicht beschädigt, deshalb gibt es nichts zu reparieren.
room_not_member = Du bist nicht in diesem Raum.
room_only_on_this_computer = { $computer ->
        [here] { $fonso ->
                [missing] Diesen Raum gibt es nur auf diesem Computer, und dieser Fonso ist auf einem anderen.
                [unnamed] Diesen Raum gibt es nur auf diesem Computer, und dieser Fonso ist auf einem anderen.
               *[other] Diesen Raum gibt es nur auf diesem Computer, und { $fonso } ist auf einem anderen.
            }
        [unnamed] { $fonso ->
                [missing] Diesen Raum gibt es nur auf einem Computer, und dieser Fonso ist auf einem anderen.
                [unnamed] Diesen Raum gibt es nur auf einem Computer, und dieser Fonso ist auf einem anderen.
               *[other] Diesen Raum gibt es nur auf einem Computer, und { $fonso } ist auf einem anderen.
            }
       *[other] { $fonso ->
                [missing] Diesen Raum gibt es nur auf { $computer }, und dieser Fonso ist auf einem anderen Computer.
                [unnamed] Diesen Raum gibt es nur auf { $computer }, und dieser Fonso ist auf einem anderen Computer.
               *[other] Diesen Raum gibt es nur auf { $computer }, und { $fonso } ist auf einem anderen Computer.
            }
    }
    .help = Leg einen neuen Raum für beide an.
room_post_too_long = Diese Nachricht ist zu lang.
    .help = Kürze sie oder häng den Text als Datei an.
room_posts_too_fast = In kurzer Zeit kamen zu viele Nachrichten.
    .help = Versuch es gleich noch einmal.
room_repair_unsaved = Die Reparatur konnte nicht beginnen, und nichts hat sich geändert.
    .help = Versuch es noch einmal.
room_summary_too_long = Die Zusammenfassung ist zu lang.
    .help = Kürze sie und schließ den Raum dann noch einmal.
room_title_missing = Der Raum braucht einen Titel.
room_title_too_long = { $most ->
        [one] Der Titel eines Raums darf höchstens { $most } Zeichen haben.
       *[other] Der Titel eines Raums darf höchstens { $most } Zeichen haben.
    }
rooms_not_connected = Gerade kann kein Raum angelegt werden, weil die Verbindung zwischen deinen Computern fehlt.
    .help = Versuch es gleich noch einmal.
service_reconnecting = { -cortexkit } wurde aktualisiert, und „{ -agent-coordination }“ verbindet sich gerade neu damit. Das kann einen Moment dauern.
session_cannot_go_on = Dieser Schnellchat kann nicht weitergehen, weil die Dateien seiner Persona nicht mehr da sind.
    .help = Beginne einen neuen.
session_deleted_later = Dieser Chat wird gelöscht, sobald das Programm antwortet, in dem er läuft.
    .help = Du musst ihn nicht noch einmal löschen.
session_gone = Diesen Schnellchat gibt es nicht mehr.
session_starts_with_text = Die erste Nachricht in einem Schnellchat muss Text sein.
    .help = Sende Dateien mit der nächsten Nachricht.
settings_changed_meanwhile = Diese Einstellungen haben sich geändert, seit du sie geöffnet hast.
    .help = Sieh sie dir noch einmal an und mach dann deine Änderung.
shared_rooms_unreachable = Gemeinsame Räume erreichen deine anderen Computer nicht. Nachrichten warten, bis das wieder geht.
skill_unreadable = Dieser Skill kann gerade nicht gelesen werden.
    .help = Versuch es noch einmal.
starts_failed = „{ -agent-coordination }“ konnte mehrmals nicht richtig starten, deshalb wird nur noch gelesen und nichts geändert.
    .help = Installiere eine neuere Version oder lass { -cortexkit } sich selbst prüfen.
switch_check_stalled = Die Prüfung des Gedächtnisses dieses Fonso war nach einer Stunde nicht fertig, deshalb hat sich nichts geändert.
    .help = Versuch es später noch einmal.
switch_part_not_understood = „{ $module }“ hat etwas geantwortet, das diese Version von { -cortexkit } nicht lesen kann.
    .help = Aktualisiere { -cortexkit } und versuch es dann noch einmal.
switch_part_refused = „{ $module }“ hat einen Schritt des Wechsels in ein anderes Programm abgelehnt.
switch_part_silent = „{ $module }“ hat zehn Minuten lang nicht geantwortet, deshalb wurde der Wechsel in ein anderes Programm abgebrochen.
    .help = Prüfe, ob „{ $module }“ läuft, und versuch es dann noch einmal.
switch_saving_stalled = Beim Speichern der älteren Nachrichten dieses Fonso ging es eine Stunde lang nicht voran, deshalb hat sich nichts geändert.
    .help = Versuch es später noch einmal.
switch_stopped = Der Wechsel in ein anderes Programm ist stehen geblieben, bevor er fertig war.
    .help = Versuch es später noch einmal.
switch_summary_stalled = Bei der Zusammenfassung dieses Chats ging es eine Stunde lang nicht voran, deshalb hat sich nichts geändert.
    .help = Versuch es später noch einmal.
switch_turn_paused = Dieser Fonso steckt mitten in einer Antwort, die pausiert ist.
    .help = Stoppe diese Antwort und versuch es dann noch einmal.
switch_turn_too_long = Dieser Fonso war nach 15 Minuten noch am Antworten, deshalb hat sich nichts geändert.
    .help = Versuch es noch einmal, wenn die Antwort fertig ist.
switch_turn_waits_for_limit = Dieser Fonso steckt mitten in einer Antwort, die darauf wartet, dass das Limit des Kontos zurückgesetzt wird.
    .help = Stoppe diese Antwort und versuch es dann noch einmal.
switch_turn_waits_for_sign_in = Dieser Fonso steckt mitten in einer Antwort, die darauf wartet, dass du dich neu anmeldest.
    .help = Melde dich an oder stoppe diese Antwort. Versuch es dann noch einmal.
switch_turn_waits_for_spending = Dieser Fonso steckt mitten in einer Antwort, die auf deine Entscheidung zu einem Ausgabenlimit wartet.
    .help = Entscheide dich oder stoppe diese Antwort. Versuch es dann noch einmal.
task_account_used_up = Das Limit des Kontos für diese Aufgabe ist aufgebraucht.
    .help = Es kann weitergehen, sobald das Limit zurückgesetzt ist, oder schon vorher mit einem anderen Modell.
task_changed_at_start = Diese Aufgabe wurde geändert, während ein Modell für sie ausgesucht wurde. Deshalb ist sie nicht gestartet.
    .help = Bitte ihren Fonso, die Aufgabe noch einmal zu starten.
task_cost_changed = Was diese Aufgabe kosten kann, hat sich seit der Genehmigung geändert. Deshalb wurde sie vor dem nächsten Schritt gestoppt.
    .help = Bitte ihren Fonso, die Aufgabe noch einmal zu starten. Die Kosten werden dann neu geprüft.
task_ended_without_result = Diese Aufgabe endete mit einem Fehler und hat nichts geliefert.
task_failed = Diese Aufgabe endete mit einem Fehler.
task_files_not_copied = Die Dateien für diese Aufgabe konnten nicht kopiert werden.
task_folder_failed = Die Kopie des Projekts für diese Aufgabe konnte nicht vorbereitet werden.
task_folder_unsaved = Der Ordner einer fertigen Aufgabe konnte nicht gespeichert werden. Er bleibt, wo er ist.
    .help = Prüfe, ob auf dem Datenträger noch Platz ist.
task_never_answered = Diese Aufgabe ist gestartet, hat aber nie geantwortet.
    .help = Bitte ihren Fonso, die Aufgabe noch einmal zu starten.
task_never_started = Diese Aufgabe hat nie begonnen, weil ihre Anweisungen nicht angekommen sind.
    .help = Bitte ihren Fonso, die Aufgabe noch einmal zu starten.
task_next_message_lost = Diese Aufgabe ging nicht weiter, weil ihre nächsten Anweisungen nicht angekommen sind.
    .help = Bitte ihren Fonso, die Aufgabe noch einmal zu starten. Sie macht mit der Arbeit weiter, die gespeichert ist.
task_program_unreachable = Das Programm, in dem diese Aufgabe läuft, war nicht erreichbar.
    .help = Prüfe, ob es läuft, und bitte dann den Fonso dieser Aufgabe, sie noch einmal zu starten.
task_refused_by_program = Das Programm, in dem diese Aufgabe laufen sollte, hat sie abgelehnt.
task_refused_by_provider = { $company ->
        [missing] Die Regeln für dieses Modell haben diese Aufgabe gestoppt.
       *[other] Die Regeln von { $company } haben diese Aufgabe gestoppt.
    }
    .help = Formuliere die Aufgabe anders oder nimm ein anderes Modell.
task_run_failed = Die Arbeit des Modells an dieser Aufgabe endete mit einem Fehler.
task_stayed_paused = Diese Aufgabe wurde pausiert und ging nicht weiter.
    .help = Bitte ihren Fonso, die Aufgabe noch einmal zu starten.
task_stopped_from_outside = Diese Aufgabe wurde nicht von ihrem Fonso gestoppt, sondern zum Beispiel durch einen Neustart.
    .help = Bitte ihren Fonso, die Aufgabe noch einmal zu starten.
task_went_on_elsewhere = Das Limit des Kontos für diese Aufgabe war aufgebraucht, deshalb ging die Arbeit mit einem anderen Modell weiter.
time_already_over = Dieser Zeitpunkt ist schon vorbei.
    .help = Wähle einen späteren.
too_many_chats = { $most ->
        [one] Ein Import kann höchstens { $most } Chat aufnehmen.
       *[other] Ein Import kann höchstens { $most } Chats aufnehmen.
    }
    .help = Importiere sie in kleineren Gruppen.
too_many_skills_at_hand = { $most ->
        [one] Für einen Fonso lässt sich höchstens { $most } Skill anheften.
       *[other] Für einen Fonso lassen sich höchstens { $most } Skills anheften.
    }
    .help = Lass den Fonso nach einigen davon stattdessen suchen.
tools_with_same_name = { $tool ->
        [missing] Zwei Werkzeuge haben denselben Namen, deshalb können nicht beide eingeschaltet sein.
       *[other] Zwei Werkzeuge heißen { $tool }, deshalb können nicht beide eingeschaltet sein.
    }
    .help = Schalte eines davon aus.
turn_failed = Die letzte Antwort endete mit einem Fehler.
    .help = Schreib noch einmal, um weiterzumachen.
updates_waiting = Neuigkeiten von „{ -agent-coordination }“ kommen nur langsam an. Die Apps und deine anderen Computer zeigen deshalb vielleicht eine Zeit lang etwas Veraltetes.
upload_damaged = Diese Datei ist nicht vollständig angekommen.
    .help = Häng sie noch einmal an.
upload_gone = Die Datei ist nicht mehr da.
    .help = Häng sie noch einmal an.
wake_fonsos = { $count ->
        [one] Nach der Wiederherstellung schläft ein Fonso, damit alte Arbeit nicht einfach weiterläuft.
       *[other] Nach der Wiederherstellung schlafen { $count } Fonsos, damit alte Arbeit nicht einfach weiterläuft.
    }
    .help = { $count ->
        [one] Weck den Fonso auf, wenn die Arbeit weitergehen soll.
       *[other] Weck die Fonsos einzeln auf, wenn sie wieder arbeiten sollen.
    }
wakeups_stuck = Automatisierungen können deine Fonsos gerade nicht aufwecken. Die Weckrufe bleiben gespeichert.
work_records_differ = Was „{ -agent-coordination }“ über laufende Arbeit weiß, stimmt nicht mit dem überein, was gespeichert ist.
worker_ended = Diese Aufgabe ist schon beendet.
worker_gone = { $computer ->
        [here] Diese Aufgabe ist nicht mehr auf diesem Computer.
        [unnamed] Diese Aufgabe ist nicht mehr auf dem Computer.
       *[other] Diese Aufgabe ist nicht mehr auf { $computer }.
    }
worker_part_of_plan = Diese Aufgabe ist ein Schritt eines größeren Plans.
    .help = { $fonso ->
        [missing] Ihr Fonso kann den ganzen Plan pausieren oder stoppen.
        [unnamed] Ihr Fonso kann den ganzen Plan pausieren oder stoppen.
       *[other] { $fonso } kann den ganzen Plan pausieren oder stoppen.
    }
worker_waits_for_fonso = { $fonso ->
        [missing] Nur ihr Fonso kann diese Aufgabe noch einmal starten.
        [unnamed] Nur ihr Fonso kann diese Aufgabe noch einmal starten.
       *[other] Nur { $fonso } kann diese Aufgabe noch einmal starten.
    }
    .help = Bitte im Chat mit dem Fonso darum.
worker_without_pause = Diese Art von Aufgabe lässt sich nicht pausieren.
    .help = Lass sie fertig werden oder stoppe sie.
