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
automation_conflict = { $automations ->
        [missing] Eine Automatisierung wurde pausiert, weil sich zwei Versionen von ihr widersprechen.
        [one] { $automations } wurde pausiert, weil sich zwei Versionen davon widersprechen.
       *[other] { $automations } wurden pausiert, weil sich jeweils zwei Versionen davon widersprechen.
    }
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
bus_unreachable = „{ -agent-coordination }“ kann „{ -message-bus }“ nicht erreichen. Die Apps und deine anderen Computer zeigen deshalb vielleicht etwas Veraltetes.
    .help = Falls das so bleibt, lass { -cortexkit } sich selbst prüfen.
change_not_confirmed = Bei „Bestätige, dass du es bist“ wurde mit Nein geantwortet.
change_not_made = Ein Teil von { -cortexkit } war nicht erreichbar, deshalb wurde nichts geändert.
    .help = Versuch es noch einmal.
change_unknown = Es ist noch nicht bekannt, ob diese Änderung gemacht wurde.
    .help = Sieh in einer Minute nach, bevor du es noch einmal versuchst.
chat_already_here = Einer dieser Chats wurde schon importiert.
    .help = Lass ihn weg und versuch es dann noch einmal.
chat_module_unusable = „{ $module }“ hat die Berechtigung, deine Chats einzusehen, kann das in diesem aber nicht. Deshalb hat der Chat nicht begonnen.
    .help = Aktualisiere oder deaktiviere „{ $module }“.
chat_moving = Der Chat wird gerade auf einen anderen Computer verschoben oder wechselt zu einem anderen Programm.
    .help = Versuch es noch einmal, wenn das fertig ist.
chat_program_not_running = { $program ->
        [missing] Das Chatprogramm reagiert nicht.
       *[other] { $program } reagiert nicht.
    }
    .help = Prüfe, ob es läuft, und versuch es dann noch einmal.
chat_program_too_old = { $program ->
        [missing] Das Chatprogramm braucht ein Update, um den neuen Ordner zu verwenden.
       *[other] { $program } braucht ein Update, um den neuen Ordner zu verwenden.
    }
    .help = Installiere die Updates und versuch es dann noch einmal.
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
        [missing] Diesen Ordner gibt es nicht.
       *[other] Unter { $folder } gibt es keinen Ordner.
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
fonso_admission_wait = { $reason ->
        [computer_replaced] Ein anderer Computer hat übernommen. Nachrichten werden jetzt dort beantwortet.
        [residence_pending] Nach einer Kopie oder Wiederherstellung muss { -cortexkit } noch prüfen, wo dieser Fonso arbeitet.
        [replacement_summary_pending] Der ursprüngliche Computer wird wieder verwendet. { -cortexkit } prüft gerade, welche Arbeit unterbrochen wurde.
        [folder_not_approved] Der Projektordner muss nach der Wiederherstellung noch genehmigt werden.
        [restored_chat_pending] { -cortexkit } prüft gerade den wiederhergestellten Chat mit dem Programm, in dem er läuft.
        [restored_chat_missing] Dieser Fonso kann nicht antworten, weil sein Chat nach der Wiederherstellung fehlt.
       *[other] Dieser Fonso kann noch keine Nachrichten annehmen.
    }
    .help = { $reason ->
        [computer_replaced] Mach auf dem Computer weiter, der übernommen hat.
        [residence_pending] Sorg dafür, dass der Computer online ist. Falls die Prüfung nicht fertig wird, sieh nach, ob es ein Update gibt.
        [replacement_summary_pending] Nachrichten warten, bis die Prüfung fertig ist.
        [folder_not_approved] Genehmige den Projektordner oder wähle aus, wo er jetzt liegt.
        [restored_chat_pending] Nachrichten warten, bis die Prüfung fertig ist.
        [restored_chat_missing] Stelle eine Sicherung wieder her, die den Chat enthält, oder stell für die Arbeit einen neuen Fonso ein.
       *[other] Prüfe den Status des Fonsos auf seinem Computer.
    }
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
    .help = Ändere die Einstellungen dort.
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
    .help = Triff die offenen Entscheidungen und genehmige dann die Einstellung.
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
    .help = { $by ->
        [missing] Lass dir den Fonso noch einmal vorschlagen, damit du siehst, was neu ist.
        [unnamed] Lass dir den Fonso noch einmal vorschlagen, damit du siehst, was neu ist.
       *[other] Bitte { $by }, dir den Fonso noch einmal vorzuschlagen, damit du siehst, was neu ist.
    }
hire_install_expired = Dieser Vorschlag hat zu lange gewartet, deshalb wurde niemand eingestellt.
    .help = { $by ->
        [missing] Lass dir den Fonso noch einmal vorschlagen.
        [unnamed] Lass dir den Fonso noch einmal vorschlagen.
       *[other] Bitte { $by }, dir den Fonso noch einmal vorzuschlagen.
    }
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
hire_own_folder_unavailable = Der eigene Ordner dieses Fonsos lässt sich nicht öffnen.
    .help = { $again ->
        [by_itself] Prüfe, ob der Datenträger funktioniert und noch Platz hat. Der Start wird automatisch noch einmal versucht.
       *[other] Prüfe, ob der Datenträger funktioniert und noch Platz hat. Schick dann diesen Fonso in den Ruhestand und stell einen neuen ein.
    }
hire_persona_changed = Diese Persona wurde nach dem Vorschlag geändert, deshalb wurde niemand eingestellt.
    .help = { $by ->
        [missing] Lass dir den Fonso noch einmal vorschlagen, damit du die neue Version siehst.
        [unnamed] Lass dir den Fonso noch einmal vorschlagen, damit du die neue Version siehst.
       *[other] Bitte { $by }, dir den Fonso noch einmal vorzuschlagen, damit du die neue Version siehst.
    }
hire_persona_not_allowed = Mit dieser Persona kann kein Fonso eingestellt werden.
    .help = Wähle eine von { -cortexkit }.
hire_persona_not_ready = Die Persona dieses Fonsos ist noch nicht bereit.
    .help = { $again ->
        [by_itself] Es wird automatisch noch einmal versucht.
       *[other] Schick diesen Fonso in den Ruhestand und stell dann einen neuen ein.
    }
hire_place_not_possible = Ein solcher Fonso kann hier nicht eingestellt werden.
    .help = Wähle ein anderes Projekt oder einen anderen Arbeitsbereich.
hire_program_busy = { $program ->
        [missing] Das Programm, in dem der Chat dieses Fonsos läuft, ist beschäftigt.
       *[other] { $program }, das Programm, in dem der Chat dieses Fonsos läuft, ist beschäftigt.
    }
    .help = { $again ->
        [by_itself] Es wird automatisch noch einmal versucht.
       *[other] Schick diesen Fonso in den Ruhestand und stell dann einen neuen ein.
    }
hire_program_too_old = { $program ->
        [missing] Das Programm, in dem der Chat dieses Fonsos läuft, kann keine neuen Chats starten.
       *[other] { $program }, das Programm, in dem der Chat dieses Fonsos läuft, kann keine neuen Chats starten.
    }
    .help = { $again ->
        [by_itself] Installiere die Updates. Dann wird es automatisch noch einmal versucht.
       *[other] Installiere die Updates. Schick dann diesen Fonso in den Ruhestand und stell einen neuen ein.
    }
hire_program_unreachable = { $program ->
        [missing] Das Programm, in dem der Chat dieses Fonsos läuft, antwortet nicht.
       *[other] { $program }, das Programm, in dem der Chat dieses Fonsos läuft, antwortet nicht.
    }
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
import_model_not_usable = { $model ->
        [missing] Das Programm, in dem dieser Chat läuft, kann das Modell des Chats hier nicht verwenden.
       *[other] Das Programm, in dem dieser Chat läuft, kann { $model } hier nicht verwenden.
    }
    .help = Wähle ein anderes Modell oder versuch es noch einmal.
import_not_enough_space = Für die Umwandlung dieses Chats ist zu wenig Speicherplatz frei.
    .help = Schaff etwas Platz und versuch es dann noch einmal.
import_not_stopped = Der Import dieses Chats ist nicht stehen geblieben, deshalb gibt es nichts zu wiederholen.
import_old_folder = Dieser Chat kann in seinem neuen Ordner noch nicht starten, weil sein Programm noch den alten sucht.
    .help = Aktualisiere { -cortexkit } und versuch es dann noch einmal.
import_persona_missing = { $computer ->
        [here] Die Persona dieses Fonsos ist auf diesem Computer nicht installiert.
        [unnamed] Die Persona dieses Fonsos ist auf dem Computer nicht installiert.
       *[other] Die Persona dieses Fonsos ist auf { $computer } nicht installiert.
    }
    .help = Installiere sie und versuch es dann noch einmal. Der Fonso und der Chat bleiben, wie sie sind.
import_persona_needs_choices = Bei der Persona dieses Fonsos musst du Optionen wählen, deshalb wurde für diesen Chat noch nichts angelegt.
    .help = Installiere die Persona zuerst selbst und versuch es dann noch einmal.
import_persona_not_installed = Die Persona dieses Fonsos konnte nicht installiert werden, deshalb wurde für diesen Chat noch nichts angelegt.
    .help = Prüfe die Internetverbindung und versuch es dann noch einmal.
import_persona_refused = Ein Teil von { -cortexkit } hat die Persona dieses Fonsos abgelehnt, deshalb wurde für diesen Chat noch nichts angelegt.
    .help = Versuch es noch einmal. Falls der Import wieder stehen bleibt, aktualisiere { -cortexkit }.
import_program_missing = { $program ->
        [missing] { $computer ->
            [here] Das Programm, aus dem dieser Chat kommt, ist auf diesem Computer nicht installiert.
            [unnamed] Das Programm, aus dem dieser Chat kommt, ist auf dem Computer nicht installiert.
           *[other] Das Programm, aus dem dieser Chat kommt, ist auf { $computer } nicht installiert.
        }
       *[other] { $computer ->
            [here] Dieser Chat kommt aus { $program }. Das Programm ist auf diesem Computer nicht installiert.
            [unnamed] Dieser Chat kommt aus { $program }. Das Programm ist auf dem Computer nicht installiert.
           *[other] Dieser Chat kommt aus { $program }. Das Programm ist auf { $computer } nicht installiert.
        }
    }
    .help = Installiere es und versuch es dann noch einmal.
import_project_memories_stopped = Das Gedächtnis und die Notizen dieses Projekts konnten nicht übernommen werden.
import_publisher_unconfirmed = Die Persona dieses Fonsos bringt Skills von einem Herausgeber mit, den du nicht bestätigt hast. Deshalb wurde für diesen Chat noch nichts angelegt.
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
move_part_missing = { $problem ->
        [switched_off] „{ $module }“ ist auf dem Computer, auf den der Fonso verschoben werden soll, ausgeschaltet. Der Fonso braucht es.
        [too_old] „{ $module }“ ist auf dem Computer, auf den der Fonso verschoben werden soll, zu alt. Der Fonso braucht es.
        [not_running] „{ $module }“ läuft auf dem Computer, auf den der Fonso verschoben werden soll, nicht. Der Fonso braucht es.
        [not_installed] „{ $module }“ ist auf dem Computer, auf den der Fonso verschoben werden soll, nicht installiert. Der Fonso braucht es.
       *[other] „{ $module }“ lässt sich auf dem Computer, auf den der Fonso verschoben werden soll, nicht verwenden. Der Fonso braucht es.
    }
    .help = { $problem ->
        [switched_off] Schalte es dort ein und verschiebe den Fonso dann noch einmal.
        [too_old] Aktualisiere es dort und verschiebe den Fonso dann noch einmal.
        [not_running] Starte es dort und verschiebe den Fonso dann noch einmal.
        [not_installed] Installiere es dort und verschiebe den Fonso dann noch einmal.
       *[other] Sieh dort nach und verschiebe den Fonso dann noch einmal.
    }
needed_by_persona = Die Persona dieses Fonsos braucht das, deshalb bleibt es eingeschaltet.
no_account_usable = Für die Modelle dieser Aufgabe lässt sich kein Konto verwenden.
    .help = Prüfe deine Anmeldungen.
no_model_available = Für diese Aufgabe war kein Modell verfügbar.
    .help = Bitte den Fonso dieser Aufgabe, sie später noch einmal zu starten.
no_model_fits = Keines der Modelle, die du erlaubst, kann diese Aufgabe erledigen.
    .help = Erlaube mehr Modelle oder melde dich bei einem weiteren Konto an.
no_model_free = Alle Modelle, die diese Aufgabe erledigen könnten, sind gerade beschäftigt oder haben ihr Limit erreicht.
    .help = Bitte den Fonso dieser Aufgabe, sie später noch einmal zu starten.
no_program_fits = { $computer ->
        [here] Kein Programm auf diesem Computer kann diese Aufgabe ausführen.
        [unnamed] Kein Programm auf dem Computer kann diese Aufgabe ausführen.
       *[other] Kein Programm auf { $computer } kann diese Aufgabe ausführen.
    }
    .help = Prüfe, ob die „{ -model-runner }“ läuft, oder installiere ein weiteres Agentenprogramm.
no_program_for_messages = Nachrichten an einen Fonso konnten nicht zugestellt werden, weil kein Programm da war, das sie annimmt. Sie bleiben gespeichert und werden gesendet, sobald ein Programm da ist.
older_messages_cannot_move_now = { $fonso ->
        [unnamed] Der Chat dieses Fonsos kann gerade nicht in ein anderes Programm wechseln.
       *[other] Der Chat von { $fonso } kann gerade nicht in ein anderes Programm wechseln.
    }
    .help = Versuch es später noch einmal.
older_messages_damaged = { $fonso ->
        [unnamed] Einige ältere Nachrichten dieses Fonsos fehlen oder sind beschädigt, deshalb kann der Chat nicht in ein anderes Programm wechseln. Der Fonso arbeitet in seinem jetzigen Programm weiter.
       *[other] Einige ältere Nachrichten von { $fonso } fehlen oder sind beschädigt, deshalb kann der Chat nicht in ein anderes Programm wechseln. { $fonso } arbeitet im jetzigen Programm weiter.
    }
older_messages_need_summary = { $fonso ->
        [unnamed] Einige ältere Nachrichten dieses Fonsos lassen sich erst in das andere Programm mitnehmen, wenn der Chatverlauf erneut zusammengefasst wurde.
       *[other] Einige ältere Nachrichten von { $fonso } lassen sich erst in das andere Programm mitnehmen, wenn der Chatverlauf erneut zusammengefasst wurde.
    }
    .help = Die Zusammenfassung wird automatisch erstellt. Versuch es später noch einmal.
older_messages_need_update = { $fonso ->
        [unnamed] Die älteren Nachrichten dieses Fonsos lassen sich noch nicht in das andere Programm mitnehmen.
       *[other] Die älteren Nachrichten von { $fonso } lassen sich noch nicht in das andere Programm mitnehmen.
    }
    .help = Aktualisiere { -cortexkit } und versuch es dann noch einmal.
older_messages_not_readable_there = { $fonso ->
        [unnamed] { $program } kann die älteren Nachrichten dieses Fonsos nicht lesen, deshalb würden sie dort fehlen.
       *[other] { $program } kann die älteren Nachrichten von { $fonso } nicht lesen, deshalb würden sie dort fehlen.
    }
    .help = Wähle ein anderes Programm.
older_messages_not_ready = { $fonso ->
        [unnamed] Die älteren Nachrichten dieses Fonsos wären zurückgeblieben, deshalb hat der Wechsel in das andere Programm nicht begonnen.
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
plugins_unread = Die Plugins dieses Fonsos konnten nicht geprüft werden.
    .help = Versuch es noch einmal.
program_already_used = { $fonso ->
        [unnamed] Dieser Fonso läuft schon in { $program }.
       *[other] { $fonso } läuft schon in { $program }.
    }
program_cannot_host = { $program } kann den Chat dieses Fonsos nicht ausführen.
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
program_change_past_stop = Dieser Wechsel lässt sich nicht mehr stoppen. Entweder wird er abgeschlossen, oder der Fonso kehrt von selbst in sein altes Programm zurück.
program_change_running = { $fonso ->
        [unnamed] Dieser Fonso wechselt schon in ein anderes Programm.
       *[other] { $fonso } wechselt schon in ein anderes Programm.
    }
program_change_unchecked = { $fonso ->
        [unnamed] Es ließ sich nicht prüfen, ob das Gedächtnis dieses Fonsos in das andere Programm mitkommt.
       *[other] Es ließ sich nicht prüfen, ob das Gedächtnis von { $fonso } in das andere Programm mitkommt.
    }
    .help = Versuch es gleich noch einmal.
program_keeps_model = Das Programm, in dem dieser Chat läuft, kann das Modell eines laufenden Chats nicht ändern.
    .help = Installiere die Updates oder beginne einen neuen Chat mit dem anderen Modell.
program_not_ready = { $program } kann gerade keinen Chat starten.
    .help = Versuch es gleich noch einmal oder wähle ein anderes Programm.
project_folder_changing = Der Ordner dieses Projekts wird gerade verschoben, deshalb startet darin nichts Neues.
    .help = Versuch es gleich noch einmal.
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
        [unnamed] Die Einstellung eines Fonsos für dieses Projekt wurde begonnen, aber nicht abgeschlossen.
       *[other] Die Einstellung von { $fonso } für dieses Projekt wurde begonnen, aber nicht abgeschlossen.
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
        [one] Deine Beschreibung, wofür dieser Fonso da ist, ist zu lang. Sie darf höchstens { $most } Zeichen haben.
       *[other] Deine Beschreibung, wofür dieser Fonso da ist, ist zu lang. Sie darf höchstens { $most } Zeichen haben.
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
release_has_local_skills = Diese Persona kann nicht veröffentlicht werden, weil sie Skill-Ordner verwendet, die es nur auf diesem Computer gibt.
    .help = Veröffentliche zuerst diese Skills oder entferne sie aus der Persona.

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
fonso_not_made_here = { $fonsos ->
        [missing] { $computer ->
                [here] Ein Fonso, der jetzt auf diesem Computer lebt, würde durch diese Sicherung neuere Daten verlieren. Deshalb wurde nichts geändert.
                [unnamed] Ein Fonso, der jetzt auf dem Computer lebt, würde durch diese Sicherung neuere Daten verlieren. Deshalb wurde nichts geändert.
               *[other] Ein Fonso, der jetzt auf { $computer } lebt, würde durch diese Sicherung neuere Daten verlieren. Deshalb wurde nichts geändert.
            }
        [one] { $computer ->
                [here] { $fonsos } lebt jetzt auf diesem Computer und würde durch diese Sicherung neuere Daten verlieren. Deshalb wurde nichts geändert.
                [unnamed] { $fonsos } lebt jetzt auf dem Computer und würde durch diese Sicherung neuere Daten verlieren. Deshalb wurde nichts geändert.
               *[other] { $fonsos } lebt jetzt auf { $computer } und würde durch diese Sicherung neuere Daten verlieren. Deshalb wurde nichts geändert.
            }
       *[other] { $computer ->
                [here] { $fonsos } leben jetzt auf diesem Computer und würden durch diese Sicherung neuere Daten verlieren. Deshalb wurde nichts geändert.
                [unnamed] { $fonsos } leben jetzt auf dem Computer und würden durch diese Sicherung neuere Daten verlieren. Deshalb wurde nichts geändert.
               *[other] { $fonsos } leben jetzt auf { $computer } und würden durch diese Sicherung neuere Daten verlieren. Deshalb wurde nichts geändert.
            }
    }
    .help = { $fonsos ->
        [missing] Stell die Sicherung auf einem anderen Computer wieder her, oder verschiebe diesen Fonso zuerst auf einen anderen Computer.
        [one] Stell die Sicherung auf einem anderen Computer wieder her, oder verschiebe diesen Fonso zuerst auf einen anderen Computer.
       *[other] Stell die Sicherung auf einem anderen Computer wieder her, oder verschiebe diese Fonsos zuerst auf einen anderen Computer.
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
room_members_only_here = Die Mitgliederliste einer Besprechung kannst du nur ändern, wenn du selbst daran teilnimmst.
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
                [missing] Diesen Raum gibt es nur auf dem betroffenen Computer, und dieser Fonso ist auf einem anderen.
                [unnamed] Diesen Raum gibt es nur auf dem betroffenen Computer, und dieser Fonso ist auf einem anderen.
               *[other] Diesen Raum gibt es nur auf dem betroffenen Computer, und { $fonso } ist auf einem anderen.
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
spending_not_checked = { -cortexkit } kann deine Ausgabenlimits gerade nicht prüfen, deshalb wurde nichts gestartet.
    .help = Versuch es in ein paar Minuten noch einmal.
spending_unsettled = „{ -spending-tracker }“ rechnet deine bisherigen Ausgaben noch zusammen, deshalb wurde nichts gestartet.
    .help = Versuch es in einer Minute noch einmal.
starts_failed = „{ -agent-coordination }“ konnte mehrmals nicht richtig starten, deshalb wird nur noch gelesen und nichts geändert.
    .help = Installiere eine neuere Version oder lass { -cortexkit } sich selbst prüfen.
switch_check_stalled = Die Prüfung des Gedächtnisses dieses Fonsos war nach einer Stunde nicht fertig, deshalb hat sich nichts geändert.
    .help = Versuch es später noch einmal.
switch_not_enough_space = { $needed ->
        [missing] { $computer ->
            [here] Auf diesem Computer ist für den Wechsel nicht genug Speicherplatz frei. Nichts wurde verschoben.
            [unnamed] Auf dem Computer ist für den Wechsel nicht genug Speicherplatz frei. Nichts wurde verschoben.
           *[other] Auf { $computer } ist für den Wechsel nicht genug Speicherplatz frei. Nichts wurde verschoben.
        }
       *[other] { $free ->
            [missing] { $computer ->
                [here] Auf diesem Computer ist für den Wechsel nicht genug Speicherplatz frei. Nichts wurde verschoben.
                [unnamed] Auf dem Computer ist für den Wechsel nicht genug Speicherplatz frei. Nichts wurde verschoben.
               *[other] Auf { $computer } ist für den Wechsel nicht genug Speicherplatz frei. Nichts wurde verschoben.
            }
           *[other] { $computer ->
                [here] Für den Wechsel müssen { $needed } Speicherplatz frei sein, auf diesem Computer sind es { $free }. Nichts wurde verschoben.
                [unnamed] Für den Wechsel müssen { $needed } Speicherplatz frei sein, auf dem Computer sind es { $free }. Nichts wurde verschoben.
               *[other] Für den Wechsel müssen { $needed } Speicherplatz frei sein, auf { $computer } sind es { $free }. Nichts wurde verschoben.
            }
        }
    }
    .help = Gib etwas Speicherplatz frei und versuch es dann noch einmal.
switch_part_not_understood = Die laufende Version von { -cortexkit } kann die Antwort von „{ $module }“ nicht lesen.
    .help = Aktualisiere { -cortexkit } und versuch es dann noch einmal.
switch_part_refused = „{ $module }“ hat einen Schritt des Wechsels in ein anderes Programm abgelehnt.
switch_part_silent = „{ $module }“ hat zehn Minuten lang nicht geantwortet, deshalb wurde der Wechsel in ein anderes Programm abgebrochen.
    .help = Prüfe, ob „{ $module }“ läuft, und versuch dann erneut, das Programm zu wechseln.
switch_saving_stalled = Beim Speichern der älteren Nachrichten dieses Fonsos ging es eine Stunde lang nicht voran, deshalb hat sich nichts geändert.
    .help = Versuch es später noch einmal.
switch_stopped = Der Wechsel in ein anderes Programm ist stehen geblieben, bevor er fertig war.
    .help = Versuch es später noch einmal.
switch_summary_spend_limit = { $resets ->
        [missing] Für den Wechsel musste zuerst der Chat des Fonsos zusammengefasst werden, aber ein Ausgabenlimit ist erreicht. Nichts wurde verschoben.
       *[other] Für den Wechsel musste zuerst der Chat des Fonsos zusammengefasst werden, aber ein Ausgabenlimit ist erreicht. Nichts wurde verschoben. Das Limit wird zu diesem Zeitpunkt zurückgesetzt: { $resets }.
    }
    .help = Erhöhe das Limit oder warte, bis es zurückgesetzt wird, bevor du den Wechsel neu startest.
switch_summary_stalled = Bei der Zusammenfassung dieses Chats ging es eine Stunde lang nicht voran, deshalb hat sich nichts geändert.
    .help = Versuch es später noch einmal.
switch_turn_paused = Bei diesem Fonso ist eine begonnene Antwort pausiert.
    .help = Stoppe diese Antwort und versuch dann erneut, das Programm zu wechseln.
switch_turn_too_long = Dieser Fonso war nach 15 Minuten noch am Antworten, deshalb hat sich nichts geändert.
    .help = Versuch es noch einmal, wenn die Antwort fertig ist.
switch_turn_waits_for_limit = Dieser Fonso steckt mitten in einer Antwort, die darauf wartet, dass das Limit des Kontos zurückgesetzt wird.
    .help = Stoppe diese Antwort und versuch dann erneut, das Programm zu wechseln.
switch_turn_waits_for_sign_in = Dieser Fonso steckt mitten in einer Antwort, die darauf wartet, dass du dich neu anmeldest.
    .help = Melde dich an oder stoppe diese Antwort. Versuch dann erneut, das Programm zu wechseln.
switch_turn_waits_for_spending = Dieser Fonso steckt mitten in einer Antwort, die auf deine Entscheidung zu einem Ausgabenlimit wartet.
    .help = Entscheide über das Ausgabenlimit oder stoppe diese Antwort. Versuch dann erneut, das Programm zu wechseln.
task_cost_declined = Die Aufgabe wurde gestoppt, weil du die Kosten für den nächsten Schritt nicht genehmigt hast.
task_goes_on_without_extra_cost = Ein Ausgabenlimit ist erreicht. Die Aufgabe läuft mit einem Modell weiter, das nichts extra kostet. Du musst nichts tun.
task_waits_for_model = { $waits_for ->
    [missing] Die Aufgabe wartet auf ein Modell.
    [paid_choice] Die Aufgabe wartet auf deine Entscheidung zu einem Schlüssel mit Abrechnung pro Nutzung.
    [concurrency_full] Die Aufgabe wartet, weil das Modell bereits so viele Aufgaben gleichzeitig ausführt, wie das Konto erlaubt.
    [routing_outage] Die Aufgabe wartet, weil „{ -ai-model-routing }“ nicht antwortet.
   *[other] Die Aufgabe wartet auf ein Modell.
}

work_waits_for_paid_choice = Die Arbeit wartet auf deine Entscheidung zu einem Schlüssel mit Abrechnung pro Nutzung.
work_waits_for_paid_choice_more = Das einzige Modell, das diese Arbeit erledigen könnte, braucht einen Schlüssel, bei dem du für jede Nutzung zahlst. Entscheide unter „Anmeldungen und Schlüssel“, ob Fonsos ihn verwenden dürfen. Ohne deine Zustimmung wartet die Arbeit weiter.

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
task_program_too_old = Das Programm, in dem diese Aufgabe läuft, kann etwas nicht, was für die Aufgabe nötig ist.
    .help = Aktualisiere { -cortexkit } und bitte dann den Fonso dieser Aufgabe, sie noch einmal zu starten.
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
    .help = Lass den Fonso stattdessen nach einigen davon suchen.
tools_with_same_name = { $tool ->
        [missing] Zwei Werkzeuge haben denselben Namen, deshalb können nicht beide eingeschaltet sein.
       *[other] Zwei Werkzeuge heißen { $tool }, deshalb können nicht beide eingeschaltet sein.
    }
    .help = Schalte eines davon aus.
turn_failed = Die letzte Antwort endete mit einem Fehler.
    .help = Schreib noch einmal, um weiterzumachen.
turn_running = Eine Antwort wird gerade geschrieben.
    .help = Versuch es noch einmal, wenn die Antwort fertig ist.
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
       *[other] Weck jeden Fonso auf, sobald er wieder arbeiten soll.
    }
wakeups_stuck = Automatisierungen können deine Fonsos gerade nicht aufwecken. Die Weckrufe bleiben gespeichert.
work_records_differ = Was „{ -agent-coordination }“ über laufende Arbeit weiß, stimmt nicht mit dem überein, was gespeichert ist.
work_running = { $count ->
        [0] In diesem Ordner laufen noch Aufgaben.
        [one] In diesem Ordner läuft noch eine Aufgabe.
       *[other] In diesem Ordner laufen noch { $count } Aufgaben.
    }
    .help = Versuch es noch einmal, wenn die Arbeit fertig ist.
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
allow = Erlauben
allow_module = „{ $module }“ Zugriff auf deine Chats auf { $on } erlauben?
allow_module_more = „{ $module }“ mehr Zugriff auf deine Chats auf { $on } erlauben?
change_given_up = { $fonso } bleibt bei { $from }
change_not_possible = Der Wechsel von { $from } zu { $to } wurde abgebrochen. { $why ->
        [unknown_chat] „{ -context-and-memory-manager }“ kennt den Chat des Fonsos nicht, deshalb kann das Gedächtnis nicht mitkommen.
        [memory_moving] Das Gedächtnis des Fonsos wird schon übertragen.
        [memory_moved] Das Gedächtnis des Fonsos wurde schon an eine andere Stelle übertragen.
        [busy] Der Chat des Fonsos war mit einer anderen Arbeit beschäftigt. Versuch es später noch einmal.
        [needs_an_answer] Der Fonso muss im Chat einmal antworten, bevor das Gedächtnis mitkommen kann. Sende eine Nachricht und versuch es dann noch einmal.
        [memory_behind] Die neuesten Nachrichten sind noch nicht im Gedächtnis des Fonsos. Versuch es in ein paar Minuten noch einmal.
        [summaries_off] Für den Chat des Fonsos sind Zusammenfassungen ausgeschaltet, deshalb kann das Gedächtnis nicht mitkommen.
        [other_change_open] Am Chat des Fonsos ist schon eine andere Änderung offen.
        [no_cut] Der Verlauf des Fonsos lässt sich gerade nicht sicher teilen. Versuch es nach der nächsten Antwort noch einmal.
        [no_history] Der Chat des Fonsos hat noch keinen Verlauf, deshalb gibt es nichts mitzunehmen.
        [memory_not_ready] Das Gedächtnis des Fonsos war nach 15 Minuten noch nicht bereit. Versuch es später noch einmal.
        [memory_refused] „{ -context-and-memory-manager }“ hat im Gedächtnis des Fonsos etwas gefunden, das noch nicht mitkommen kann.
        [older_messages_differ] Die Liste der älteren Nachrichten des Fonsos passt nicht zu der vom letzten Wechsel. Vor einem Update hilft kein neuer Versuch.
        [older_messages_not_saved] { $from } kann die älteren Nachrichten des Fonsos noch nicht für { $to } speichern.
        [older_messages_not_read] { $to } kann die älteren Nachrichten des Fonsos noch nicht lesen. Aktualisiere { -cortexkit } und versuch es dann noch einmal.
        [not_enough_space] { $computer ->
            [here] Auf diesem Computer ist nicht genug Speicherplatz frei. Gib etwas Speicherplatz frei und versuch es dann noch einmal.
            [unnamed] Auf einem deiner Computer ist nicht genug Speicherplatz frei. Gib etwas Speicherplatz frei und versuch es dann noch einmal.
           *[other] Auf { $computer } ist nicht genug Speicherplatz frei. Gib etwas Speicherplatz frei und versuch es dann noch einmal.
        }
        [memory_left_behind] { $to } hat das Gedächtnis des Fonsos nicht bekommen. Versuch es noch einmal. Falls es wieder dort stehen bleibt, braucht { $from } ein Update.
        [spending_limit] Für den Wechsel musste zuerst der Chat des Fonsos zusammengefasst werden, aber ein Ausgabenlimit ist erreicht. Erhöhe das Limit oder versuche es nach dem Zurücksetzen erneut.
       *[other] Es wurde nichts übertragen. Auf der Seite des Fonsos steht mehr dazu.
    }
change_part_failed = { $how ->
        [refused] „{ $module }“ hat einen Schritt des Wechsels zu { $to } abgelehnt, deshalb wurde nichts übertragen.
        [silent] „{ $module }“ hat zehn Minuten lang nicht geantwortet. Deshalb wurde der Wechsel zu { $to } abgebrochen und nichts übertragen.
       *[not_understood] Die laufende Version von { -cortexkit } kann die Antwort von „{ $module }“ nicht lesen. Deshalb wurde der Wechsel zu { $to } abgebrochen und nichts übertragen.
    }
change_stalled = { $step ->
        [summary] Bei der Zusammenfassung des Verlaufs ging es eine Stunde lang nicht voran, deshalb wurde der Wechsel zu { $to } abgebrochen.
        [check] Die Prüfung des Gedächtnisses war nach einer Stunde nicht fertig, deshalb wurde der Wechsel zu { $to } abgebrochen.
       *[saving] Beim Speichern der älteren Nachrichten ging es eine Stunde lang nicht voran, deshalb wurde der Wechsel zu { $to } abgebrochen.
    } Versuch es später noch einmal.
change_stuck = { $fonso } steckt beim Wechsel zu { $to } fest
change_stuck_more = Nachrichten warten, bis der Wechsel abgeschlossen ist. Öffne die Seite von { $fonso }, um zu sehen, woran es liegt, und versuch es dort noch einmal.
change_turn_paused = { $why ->
        [limit] Eine angefangene Antwort wartet darauf, dass das Limit des Kontos für das Modell zurückgesetzt wird, und ein Wechsel ist erst möglich, wenn diese Antwort beendet ist. Stoppe diese Antwort und versuch dann den Wechsel noch einmal.
        [spending] Eine angefangene Antwort wartet auf deine Entscheidung zu einem Ausgabenlimit, und ein Wechsel ist erst möglich, wenn diese Antwort beendet ist. Entscheide über das Limit oder stoppe diese Antwort. Versuch dann den Wechsel noch einmal.
        [sign_in] Eine angefangene Antwort wartet darauf, dass du dich beim Konto für das Modell neu anmeldest, und ein Wechsel ist erst möglich, wenn diese Antwort beendet ist. Melde dich an oder stoppe diese Antwort. Versuch dann den Wechsel noch einmal.
       *[other] Eine angefangene Antwort ist pausiert, und ein Wechsel ist erst möglich, wenn diese Antwort beendet ist. Stoppe diese Antwort und versuch dann den Wechsel noch einmal.
    }
change_turn_too_long = Nach 15 Minuten lief noch eine Antwort, deshalb wurde der Wechsel zu { $to } abgebrochen. Versuch es noch einmal, wenn die Antwort fertig ist.
change_waits = { $to } ist noch nicht bereit für { $fonso }
change_waits_more = Der Chat ist gespeichert, und der Wechsel geht von selbst weiter, sobald { $to } antwortet. Du musst nichts tun.
chat_module_gone = { $how ->
        [removed] { $computer ->
            [here] „{ $module }“ wurde von diesem Computer entfernt
            [unnamed] „{ $module }“ wurde von einem Computer entfernt
           *[other] „{ $module }“ wurde von { $computer } entfernt
        }
       *[stopped] { $computer ->
            [here] „{ $module }“ wurde auf diesem Computer ausgeschaltet
            [unnamed] „{ $module }“ wurde auf einem Computer ausgeschaltet
           *[other] „{ $module }“ wurde auf { $computer } ausgeschaltet
        }
    }
chat_module_gone_more = Deine Chats laufen ohne diesen Teil weiter. Was er geprüft oder geändert hätte, geht jetzt unverändert an das Modell.
chat_module_gone_needed = { $how ->
        [removed] { $computer ->
            [here] „{ $module }“ wurde von diesem Computer entfernt
            [unnamed] „{ $module }“ wurde von einem Computer entfernt
           *[other] „{ $module }“ wurde von { $computer } entfernt
        }
       *[stopped] { $computer ->
            [here] „{ $module }“ wurde auf diesem Computer ausgeschaltet
            [unnamed] „{ $module }“ wurde auf einem Computer ausgeschaltet
           *[other] „{ $module }“ wurde auf { $computer } ausgeschaltet
        }
    }
chat_module_gone_needed_more = { $fonsos ->
        [missing] Ein Fonso braucht diesen Teil und kann die Werkzeuge, die er prüft, erst wieder nutzen, wenn er wieder verfügbar ist.
        [one] { $fonsos } braucht diesen Teil und kann die Werkzeuge, die er prüft, erst wieder nutzen, wenn er wieder verfügbar ist.
       *[other] { $fonsos } brauchen diesen Teil und können die Werkzeuge, die er prüft, erst wieder nutzen, wenn er wieder verfügbar ist.
    } Deine anderen Chats laufen ohne diesen Teil weiter.
do_not_allow = Nicht erlauben
fonso_admission_wait_notice = { $computer ->
        [here] { $fonsos } { $fonsos ->
                [one] kann
               *[other] können
            } auf diesem Computer gerade keine Nachrichten annehmen
        [unnamed] { $fonsos } { $fonsos ->
                [one] kann
               *[other] können
            } auf einem deiner Computer gerade keine Nachrichten annehmen
       *[other] { $fonsos } { $fonsos ->
                [one] kann
               *[other] können
            } auf { $computer } gerade keine Nachrichten annehmen
    }
fonso_admission_wait_notice_more = { $reason ->
        [computer_replaced] Der Computer wurde durch einen anderen ersetzt. Nachrichten werden jetzt dort beantwortet.
        [residence_pending] Die Daten des Computers wurden kopiert oder wiederhergestellt, und { -cortexkit } muss noch bestätigen, welche Fonsos auf ihm arbeiten. Nachrichten warten bis dahin. Sorg dafür, dass der Computer online ist. Falls es so bleibt, sieh nach, ob es ein Update gibt.
        [replacement_summary_pending] Der Computer wird wieder verwendet, nachdem ein anderer ihn ersetzt hatte. { -cortexkit } prüft noch, welche Arbeit unterbrochen wurde. Nachrichten warten bis dahin.
        [folder_not_approved] Die Daten stammen aus einer Sicherung, und der Projektordner ist auf dem Computer noch nicht genehmigt. Genehmige den Ordner oder wähle aus, wo er jetzt liegt. Nachrichten warten bis dahin.
        [restored_chat_pending] Nachrichten warten, während { -cortexkit } den wiederhergestellten Chat mit dem Programm prüft, in dem er läuft.
       *[restored_chat_missing] Der Chat ist nicht auf dem Computer, und ohne ihn kann niemand antworten. Stelle eine Sicherung wieder her, die den Chat enthält, oder stell für die Arbeit einen neuen Fonso ein.
    }
fonso_chat_missing = Der Chat von { $fonso } ist nicht in der Sicherung.
fonso_chat_missing_more = Board, Aufgaben und Nachrichten sind da, aber ohne den Chat ist keine Antwort möglich. Stelle eine andere Sicherung wieder her, die den Chat enthält, oder stell für die Arbeit einen neuen Fonso ein.
fonso_chat_takes_no_changes = { $fonso } bekommt keine neuen Anweisungen oder Werkzeuge mehr
fonso_chat_takes_no_changes_more = CortexKit hat eine Einstellung geändert. Sobald der Chat läuft, lässt sie sich dort nicht mehr ändern. { $fonso } arbeitet weiter wie bisher. Damit die Änderung wirksam wird, lass den Fonso in ein anderes Programm wechseln. Dort beginnt ein neuer Chat, und der bisherige Verlauf bleibt erhalten.
fonso_chat_not_started = Der Chat von { $fonso } ist nicht gestartet
fonso_chat_not_started_more = Die wartenden Nachrichten bleiben gespeichert. Der nächste Versuch kommt innerhalb einer Stunde, oder sofort, wenn du das Modell oder den Projektordner änderst.
fonso_chat_refuses_messages = Der Chat von { $fonso } lehnt Nachrichten ab
fonso_chat_refuses_messages_more = { $waiting ->
        [1] Die wartende Nachricht bleibt gespeichert.
       *[other] Alle { $waiting } wartenden Nachrichten bleiben gespeichert.
    } Es wird noch einmal versucht, sie zuzustellen, wenn das Programm, in dem der Chat läuft, neu startet oder wenn du die Einstellungen von { $fonso } änderst.
fonso_files_kept = { $computer ->
        [here] Eigene Dateien von { $fonso } sind noch auf diesem Computer
        [unnamed] Eigene Dateien von { $fonso } sind noch auf einem Computer
       *[other] Eigene Dateien von { $fonso } sind noch auf { $computer }
    }
fonso_files_kept_more = { $fonso } ist im Ruhestand, aber die Dateien wurden nicht gelöscht. Sie liegen in { $folder }. Kopiere, was du behalten willst. Danach kannst du den Ordner löschen.
fonso_files_stayed = { $computer ->
        [here] Eigene Dateien von { $fonso } sind auf diesem Computer geblieben
        [unnamed] Eigene Dateien von { $fonso } sind auf dem alten Computer geblieben
       *[other] Eigene Dateien von { $fonso } sind auf { $computer } geblieben
    }
fonso_files_stayed_more = Sie liegen in { $folder }. Kopiere die nötigen auf den neuen Computer und frag { $fonso } dort, in welchem Ordner die Arbeit liegt.
fonso_files_left_more = Alle Dateien liegen noch in { $folder }. { $count ->
        [1] Nicht übernommen: { $files }
       *[other] { $count } Dateien wurden nicht übernommen: { $files }
    }
fonso_files_not_archived = { $how ->
        [all] Die eigenen Dateien von { $fonso } fehlen im Archiv
       *[some] Einige eigene Dateien von { $fonso } fehlen im Archiv
    }
fonso_files_not_archived_more = Die Dateien liegen noch in { $folder }. Beim Archivieren werden sie nicht gelöscht.
fonso_files_not_written = { $computer ->
        [here] Einige eigene Dateien von { $fonso } konnten auf diesem Computer nicht gespeichert werden
        [unnamed] Einige eigene Dateien von { $fonso } konnten auf dem neuen Computer nicht gespeichert werden
       *[other] Einige eigene Dateien von { $fonso } konnten auf { $computer } nicht gespeichert werden
    }
fonso_files_not_written_more = Alle Dateien sind noch auf dem Computer, von dem { $fonso } kam. { $count ->
        [1] Nicht übernommen: { $files }
       *[other] { $count } Dateien wurden nicht übernommen: { $files }
    }
fonso_files_stayed_some = { $computer ->
        [here] Einige eigene Dateien von { $fonso } sind auf diesem Computer geblieben
        [unnamed] Einige eigene Dateien von { $fonso } sind auf dem alten Computer geblieben
       *[other] Einige eigene Dateien von { $fonso } sind auf { $computer } geblieben
    }
fonso_folder_not_approved = { $fonso } wartet, bis du den Ordner genehmigst
fonso_folder_not_approved_more = { $waiting ->
        [1] Die wartende Nachricht bleibt gespeichert.
       *[other] Alle { $waiting } wartenden Nachrichten bleiben gespeichert.
    } Sobald du den Ordner im Projekt genehmigst, werden die wartenden Nachrichten gesendet.
fonso_gets_no_messages = { $fonso } bekommt keine Nachrichten
fonso_gets_no_messages_more = Das Programm, in dem der Chat läuft, lehnt sie immer wieder ab. { $waiting ->
        [1] Die wartende Nachricht bleibt gespeichert. Es wird erneut versucht, sie zuzustellen.
       *[other] Alle { $waiting } wartenden Nachrichten bleiben gespeichert. Es wird erneut versucht, sie zuzustellen.
    }
fonso_messages_on_hold = Nachrichten an { $fonso } werden zurückgehalten
fonso_messages_on_hold_more = Das Programm, in dem der Chat läuft, hat sie abgelehnt, und ein neuer Versuch hilft nicht. { $waiting ->
        [1] Die wartende Nachricht bleibt gespeichert.
       *[other] Alle { $waiting } wartenden Nachrichten bleiben gespeichert.
    } Die wartenden Nachrichten werden gesendet, sobald der Chat neu eingerichtet ist, zum Beispiel wenn { $fonso } in ein anderes Programm wechselt.
fonso_needs_sign_in = { $fonso } braucht eine Anmeldung
fonso_needs_sign_in_more = { $computer ->
        [here] Das Modell ist von { $company }, und auf diesem Computer ist niemand bei { $company } angemeldet.
        [unnamed] Das Modell ist von { $company }, und auf dem Computer ist niemand bei { $company } angemeldet.
       *[other] Das Modell ist von { $company }, und auf { $computer } ist niemand bei { $company } angemeldet.
    } Melde dich an oder wähle ein anderes Modell. Bis dahin warten die Nachrichten.
fonso_needs_spending_check = { $fonso } wartet auf eine neue Prüfung der Kosten
fonso_needs_spending_check_more = Die frühere Genehmigung passt nicht mehr zu dieser Arbeit, deshalb wurde nichts gesendet. Schreib { $fonso }, um weiterzumachen. Die Kosten werden dann neu geprüft.
fonso_runs_again = { $fonso } läuft wieder, und die wartenden Nachrichten werden gesendet
fonso_turns_fail = { $count ->
        [1] { $fonso } kann nicht antworten: Die letzte Antwort endete mit einem Fehler
       *[other] { $fonso } kann nicht antworten: Die letzten { $count } Antworten endeten mit einem Fehler
    }
fonso_turns_fail_more = Beginn: { $since }. Die Nachrichten warten, bis eine Antwort wieder gelingt.
fonso_waits_for_answer = { $fonso } wartet schon { $waited } auf deine Antwort
fonso_waits_for_module = { $fonso } wartet auf „{ $module }“: Du hast diesen Teil in den Chats des Fonsos noch nicht erlaubt
fonso_waits_for_module_more = Erlaube den Teil dort oder gib { $fonso } eine andere Persona.
fonso_without_account = { $fonso } kann nicht laufen: Kein Konto für das Modell ist frei
fonso_without_account_more = Die Nachrichten bleiben gespeichert und werden gesendet, sobald ein Konto frei ist oder wenn du ein anderes Modell wählst.
fonsos_reported_elsewhere = { $computer ->
        [here] Mehrere Fonsos dieses Computers wurden gleichzeitig auf einem anderen gemeldet
        [unnamed] Mehrere Fonsos eines Computers wurden gleichzeitig auf einem anderen gemeldet
       *[other] Mehrere Fonsos von { $computer } wurden gleichzeitig auf einem anderen Computer gemeldet
    }
fonsos_reported_elsewhere_more = Das ist kein normales Verschieben, deshalb wurde keiner ihrer Chats beendet. Sieh bei jedem Fonso auf der Seite nach, auf welchem Computer er läuft. Falls einer wirklich verschoben wurde, starte „{ -agent-coordination }“ neu, sobald das abgeschlossen ist.
fonsos_without_chat = { $fonsos ->
        [one] { $fonsos } kann nicht antworten, weil dieser Fonso erst danach dazugekommen ist. Schick diesen Fonso in den Ruhestand und stell ihn noch einmal ein.
       *[other] { $fonsos } können nicht antworten, weil sie erst danach dazugekommen sind. Schick sie in den Ruhestand und stell sie noch einmal ein.
    }
hire_again_approve = { $name } einstellen, obwohl sich geändert hat, was die Persona installiert?
hire_changed = Was die Persona installiert, hat sich nach deiner ersten Genehmigung geändert. Deshalb wartet die Einstellung auf eine neue Genehmigung.
hire_fonso = Neuen Fonso namens { $name } einstellen?
hire_lives_on = Der neue Fonso wird auf { $on } laufen. Dort läuft auch der Fonso, der ihn vorschlägt.
hire_model = Modell: { $model }.
hire_persona = Persona: { $persona }.
hire_program = Programm: { $program }.
hire_purpose = Zweck:
hire_starts_in = Startet im Ordner { $folder }.
hire_tag = Kürzel: { $tag }.
hire_workspace_head = Neue Leitung des Arbeitsbereichs namens { $name } einstellen?
hook_answer_add = Kann die Antworten des Modells lesen und sie mit Text ergänzen.
hook_answer_read = Kann die Antworten des Modells lesen.
hook_call_ask = Kann dich fragen, bevor ein Werkzeugaufruf ausgeführt wird.
hook_call_change = Kann einen Werkzeugaufruf ändern, bevor er ausgeführt wird.
hook_call_stop = Kann einen Werkzeugaufruf stoppen, bevor er ausgeführt wird.
hook_message_add = Kann deine Nachrichten lesen und sie mit Text ergänzen.
hook_message_change = Kann deine Nachrichten lesen und ändern, bevor das Modell sie sieht.
hook_message_read = Kann deine Nachrichten lesen.
hook_new = Neu:
hook_only_count = { $count ->
        [one] Nur für { $count } Werkzeug.
       *[other] Nur für { $count } Werkzeuge.
    }
hook_only_tools = Nur für { $tools }.
hook_result_add = Kann die Ergebnisse von Werkzeugen lesen und sie mit Text ergänzen.
hook_result_change = Kann die Ergebnisse von Werkzeugen lesen und ändern, bevor das Modell oder ein Programm sie sieht.
hook_result_read = Kann die Ergebnisse von Werkzeugen lesen.
hook_tools = { $what ->
        [call_stop] Werkzeugaufrufe, die dieser Teil stoppen kann
        [call_ask] Werkzeugaufrufe, zu denen dieser Teil dich fragen kann
        [call_change] Werkzeugaufrufe, die dieser Teil ändern kann
        [result_change] Werkzeuge, deren Ergebnisse dieser Teil lesen und ändern kann
        [result_add] Werkzeuge, deren Ergebnisse dieser Teil lesen und mit Text ergänzen kann
       *[result_read] Werkzeuge, deren Ergebnisse dieser Teil lesen kann
    }
hook_until_removed = Diese Berechtigung gilt für alle deine Fonsos auf { $on } und für die Arbeit, die sie vergeben, bis du sie auf der Seite „Berechtigungen“ widerrufst.
hook_waits_calls = Wenn dieser Teil nicht läuft, werden diese Werkzeugaufrufe nicht ausgeführt.
hook_waits_messages = Wenn dieser Teil nicht läuft, können deine Nachrichten nicht gesendet werden.
hook_waits_results = Wenn dieser Teil nicht läuft, bekommt das Modell die Ergebnisse dieser Werkzeuge nicht.
import_brought_nothing = { $chats ->
        [0] Nicht übernommen: Gedächtnis und Notizen deiner Projekte
        [1] Der Chat konnte nicht übernommen werden
       *[other] Keiner der { $chats } Chats wurde übernommen
    }
import_brought_nothing_more = { $again ->
        [yes] Sieh im Import nach, woran es lag, und versuch es noch einmal.
       *[no] Sieh im Import nach, woran es lag.
    }
import_finished = { $computer ->
        [here] { $chats ->
            [0] Jetzt hier: Gedächtnis und Notizen deiner Projekte
            [1] Der Chat ist jetzt hier
           *[other] Alle { $chats } Chats sind jetzt hier
        }
        [unnamed] { $chats ->
            [0] Übernommen: Gedächtnis und Notizen deiner Projekte
            [1] Der Chat wurde übernommen
           *[other] Alle { $chats } Chats wurden übernommen
        }
       *[other] { $chats ->
            [0] Jetzt auf { $computer }: Gedächtnis und Notizen deiner Projekte
            [1] Der Chat ist jetzt auf { $computer }
           *[other] Alle { $chats } Chats sind jetzt auf { $computer }
        }
    }
import_finished_in_part = { $chats ->
        [one] { $ready } von { $chats } Chat übernommen
       *[other] { $ready } von { $chats } Chats übernommen
    }
import_finished_in_part_more = { $again ->
        [yes] Sieh im Import nach, woran es bei den anderen lag, und versuch es mit ihnen noch einmal.
       *[no] Sieh im Import nach, woran es bei den anderen lag.
    }
import_finished_more = Alle Fonsos dieser Projekte können das Gedächtnis und die Notizen nutzen.
import_long_chats = Bei einem langen Chat kann es ein paar Minuten dauern, bis alle Nachrichten zu sehen sind.
import_projects_failed = { $projects ->
        [1] Das Gedächtnis und die Notizen eines Projekts konnten nicht übernommen werden.
       *[other] Das Gedächtnis und die Notizen von { $projects } Projekten konnten nicht übernommen werden.
    }
import_projects_in_part = { $projects ->
        [one] Gedächtnis und Notizen übernommen: { $ready } von { $projects } Projekt
       *[other] Gedächtnis und Notizen übernommen: { $ready } von { $projects } Projekten
    }
import_projects_missing = { $computer ->
        [here] { $chats ->
            [1] Der Chat ist jetzt hier, aber nicht alles kam mit
           *[other] Alle { $chats } Chats sind jetzt hier, aber nicht alles kam mit
        }
        [unnamed] { $chats ->
            [1] Der Chat wurde übernommen, aber nicht alles kam mit
           *[other] Alle { $chats } Chats wurden übernommen, aber nicht alles kam mit
        }
       *[other] { $chats ->
            [1] Der Chat ist jetzt auf { $computer }, aber nicht alles kam mit
           *[other] Alle { $chats } Chats sind jetzt auf { $computer }, aber nicht alles kam mit
        }
    }
import_see_why = { $again ->
        [yes] Sieh im Import nach, woran es lag, und versuch es dort noch einmal.
       *[no] Sieh im Import nach, woran es lag.
    }
install_persona = Persona { $name } { $version }:
install_persona_needed = Persona { $name } { $version }, auf der eine andere aufbaut:
install_role = Rolle für Hilfsagenten { $name } { $version }:
install_skill = Skill { $name } { $version }:
message_delivered_late = Deine Nachricht an { $fonso } ist doch angekommen
message_delivered_late_more = { $computer ->
        [here] { $to ->
            [missing] Der andere Computer hat sie rechtzeitig angenommen, aber dieser Computer hat das erst jetzt erfahren.
            [unnamed] Der andere Computer hat sie rechtzeitig angenommen, aber dieser Computer hat das erst jetzt erfahren.
           *[other] { $to } hat sie rechtzeitig angenommen, aber dieser Computer hat das erst jetzt erfahren.
        }
        [unnamed] { $to ->
            [missing] Der andere Computer hat sie rechtzeitig angenommen, aber der Computer, der sie weitergegeben hat, hat es erst jetzt erfahren.
            [unnamed] Der andere Computer hat sie rechtzeitig angenommen, aber der Computer, der sie weitergegeben hat, hat es erst jetzt erfahren.
           *[other] { $to } hat sie rechtzeitig angenommen, aber der Computer, der sie weitergegeben hat, hat es erst jetzt erfahren.
        }
       *[other] { $to ->
            [missing] Der andere Computer hat sie rechtzeitig angenommen, aber { $computer } hat das erst jetzt erfahren.
            [unnamed] Der andere Computer hat sie rechtzeitig angenommen, aber { $computer } hat das erst jetzt erfahren.
           *[other] { $to } hat sie rechtzeitig angenommen, aber { $computer } hat das erst jetzt erfahren.
        }
    } Sende sie nicht noch einmal.
message_not_delivered = Deine Nachricht hat { $fonso } nicht erreicht
message_not_delivered_file = { $to ->
        [missing] { $fonso } läuft auf einem anderen Computer, und eine Nachricht mit einer Datei lässt sich dorthin noch nicht weitergeben.
        [unnamed] { $fonso } läuft auf einem anderen Computer, und eine Nachricht mit einer Datei lässt sich dorthin noch nicht weitergeben.
       *[other] { $fonso } läuft auf { $to }, und eine Nachricht mit einer Datei lässt sich dorthin noch nicht weitergeben.
    } Sende sie stattdessen in Alfonso im Chat von { $fonso }.
message_not_delivered_long = { $to ->
        [missing] { $fonso } läuft auf einem anderen Computer, und deine Nachricht ist zu lang, um dorthin weitergegeben zu werden.
        [unnamed] { $fonso } läuft auf einem anderen Computer, und deine Nachricht ist zu lang, um dorthin weitergegeben zu werden.
       *[other] { $fonso } läuft auf { $to }, und deine Nachricht ist zu lang, um dorthin weitergegeben zu werden.
    } Teile sie auf oder sende sie in Alfonso im Chat von { $fonso }.
message_not_delivered_offline = { $to ->
        [missing] { $fonso } läuft auf einem anderen Computer, und der andere Computer war { $waited } lang nicht erreichbar.
        [unnamed] { $fonso } läuft auf einem anderen Computer, und der andere Computer war { $waited } lang nicht erreichbar.
       *[other] { $fonso } läuft auf { $to }, und der andere Computer war { $waited } lang nicht erreichbar.
    } Sende deine Nachricht noch einmal, sobald { $to ->
        [missing] der andere Computer
        [unnamed] der andere Computer
       *[other] { $to }
    } eingeschaltet ist.
module = Teil von CortexKit
module_as_before_until_answer = Bis du antwortest, tut „{ $module }“ nur, was du früher erlaubt hast.
module_unused_until_answer = Bis du antwortest, wird „{ $module }“ in keinem Chat verwendet.
move_unconfirmed = { $to ->
        [missing] Der Umzug von { $fonso } auf einen anderen Computer ist noch nicht bestätigt
        [unnamed] Der Umzug von { $fonso } auf einen anderen Computer ist noch nicht bestätigt
       *[other] Der Umzug von { $fonso } auf { $to } ist noch nicht bestätigt
    }
move_unconfirmed_more = Der Fonso läuft schon dort, aber der andere Computer hat noch nicht bestätigt, dass alle Daten da sind. { $computer ->
        [here] Die Kopie hier bleibt, wie sie ist.
        [unnamed] Die Kopie auf dem alten Computer bleibt, wie sie ist.
       *[other] Die Kopie auf { $computer } bleibt, wie sie ist.
    }
program = Programm
program_takes_no_messages = Bei „{ $module }“ kommen keine Nachrichten an
program_takes_no_messages_more = { $fonsos ->
        [one] { $fonsos } hat { $stuck } lang keine bekommen.
       *[other] { $fonsos } haben { $stuck } lang keine bekommen.
    } Die Nachrichten warten und kommen an, sobald es wieder geht.
project_folder_gone = Einige Chats haben den Ordner ihres Projekts verloren
project_folder_gone_more = Der Ordner { $folder } wurde aus seinem Projekt entfernt, und kein anderer Ordner hat ihn ersetzt. Die Fonsos und Schnellchats, die dort gearbeitet haben, warten. Damit sie weitermachen können, füge diesen Ordner dem Projekt wieder hinzu.
records_set_back = Die Aufzeichnungen von { -cortexkit } sind auf einem älteren Stand
records_set_back_more = Was von { $from } bis { $to } passiert ist, fehlt: Nachrichten können verloren sein oder zweimal ankommen, fertige Arbeit kann offen aussehen, und Fragen, die du beantwortet hast, sind wieder offen.
retire_fonso = Eingestellten Fonso { $fonso } in den Ruhestand schicken?
retire_means = Der Ruhestand ist endgültig. Der Chat wird gelöscht, die Arbeit dieses Fonsos wird gestoppt und seine Fragen werden geschlossen. Sichere deshalb vorher, was du aus dem Chat noch brauchst.
room_copy_removed = { $computer ->
        [here] Die Kopie von Raum „{ $room }“ wurde auf diesem Computer entfernt: Sie ließ sich nicht wiederherstellen
        [unnamed] Die Kopie von Raum „{ $room }“ wurde auf einem Computer entfernt: Sie ließ sich nicht wiederherstellen
       *[other] Die Kopie von Raum „{ $room }“ wurde auf { $computer } entfernt: Sie ließ sich nicht wiederherstellen
    }
room_flows_again = Die Nachrichten kommen wieder an.
room_gets_nothing = { $computer ->
        [here] Raum „{ $room }“ bekommt keine Nachrichten mehr von deinen anderen Computern
        [unnamed] Raum „{ $room }“ bekommt auf einem Computer keine Nachrichten mehr von den anderen
       *[other] Raum „{ $room }“ bekommt auf { $computer } keine Nachrichten mehr von deinen anderen Computern
    }
room_holds_posts = Raum „{ $room }“ hält Nachrichten zurück
room_holds_posts_more = Seit zehn Minuten ist nicht bekannt, auf welchem Computer einige der Mitglieder sind. Sobald das klar ist, werden die Nachrichten gesendet.
room_only_here = { $computer ->
        [here] Raum „{ $room }“ gibt es jetzt nur noch auf diesem Computer, mit dem ganzen Verlauf
        [unnamed] Raum „{ $room }“ gibt es jetzt nur noch auf einem einzigen Computer, mit dem ganzen Verlauf
       *[other] Raum „{ $room }“ gibt es jetzt nur noch auf { $computer }, mit dem ganzen Verlauf
    }
room_only_here_more = Neue Nachrichten aus dem Raum kommen auf deinen anderen Computern nicht mehr an.
room_partly_rebuilt = { $computer ->
        [here] Raum „{ $room }“ ist auf diesem Computer nur teilweise wiederhergestellt
        [unnamed] Raum „{ $room }“ ist auf einem Computer nur teilweise wiederhergestellt
       *[other] Raum „{ $room }“ ist auf { $computer } nur teilweise wiederhergestellt
    }
room_partly_rebuilt_more = { $before ->
        [missing] Anzahl der Nachrichten, die wieder da sind: { $back }.
       *[other] { $before ->
                [one] Wieder da: { $back } von { $before } Nachricht.
               *[other] Wieder da: { $back } von { $before } Nachrichten.
            }
    } { $computer ->
        [here] Die übrigen sind auf diesem Computer nicht mehr lesbar.
        [unnamed] Die übrigen sind auf dem Computer nicht mehr lesbar.
       *[other] Die übrigen sind auf { $computer } nicht mehr lesbar.
    }
room_paused_damaged = Raum „{ $room }“ ist pausiert
room_paused_damaged_more = Eine Nachricht von einem anderen Computer ist beschädigt. Die nachfolgenden Nachrichten warten.
room_posts_carried = { $computer ->
        [here] Die Nachrichten, die nur dieser Computer hatte, sind jetzt auch auf deinen anderen Computern.
        [unnamed] Die Nachrichten, die nur der eine Computer hatte, sind jetzt auch auf deinen anderen Computern.
       *[other] Die Nachrichten, die nur { $computer } hatte, sind jetzt auch auf deinen anderen Computern.
    }
room_rebuilt = { $computer ->
        [here] Raum „{ $room }“ ist auf diesem Computer wiederhergestellt
        [unnamed] Raum „{ $room }“ ist auf einem Computer wiederhergestellt
       *[other] Raum „{ $room }“ ist auf { $computer } wiederhergestellt
    }
room_rebuilt_more = Alle Nachrichten, die deine Computer teilen, sind da.
room_still_damaged = { $computer ->
        [here] Raum „{ $room }“ ist auf diesem Computer immer noch beschädigt
        [unnamed] Raum „{ $room }“ ist auf einem Computer immer noch beschädigt
       *[other] Raum „{ $room }“ ist auf { $computer } immer noch beschädigt
    }
room_still_damaged_more = { $computer ->
        [here] Die Nachrichten hier sind unverändert.
        [unnamed] Die Nachrichten dort sind unverändert.
       *[other] Die Nachrichten auf { $computer } sind unverändert.
    }
room_why = { $why ->
        [incomplete] Die anderen Computer haben nicht mehr alle Nachrichten, die für die Wiederherstellung nötig sind.
        [gap] Im gemeinsamen Verlauf ist eine Lücke, oder zwei Computer haben verschiedene Fassungen desselben Raums.
        [unreadable] Eine Nachricht im gemeinsamen Verlauf ließ sich nicht öffnen oder speichern.
       *[not_received] Der gemeinsame Verlauf kam unvollständig oder unlesbar an.
    }
rooms_not_allowed = { $computer ->
        [here] Dieser Computer darf nicht in die gemeinsamen Räume
        [unnamed] Einer deiner Computer darf nicht in die gemeinsamen Räume
       *[other] { $computer } darf nicht in die gemeinsamen Räume
    }
rooms_not_allowed_more = Die gemeinsamen Räume bekommen dort keine Nachrichten von den anderen Computern.
rooms_paused_identity = { $computer ->
        [here] Gemeinsame Räume sind auf diesem Computer pausiert
        [unnamed] Gemeinsame Räume sind auf einem Computer pausiert
       *[other] Gemeinsame Räume sind auf { $computer } pausiert
    }
rooms_paused_identity_more = { $computer ->
        [here] Die Räume kennen diesen Computer unter einer anderen Identität.
        [unnamed] Die Räume kennen den Computer unter einer anderen Identität.
       *[other] Die Räume kennen { $computer } unter einer anderen Identität.
    }
rooms_stuck = { $computer ->
        [here] Nachrichten in gemeinsamen Räumen verlassen diesen Computer nicht
        [unnamed] Nachrichten in gemeinsamen Räumen verlassen einen deiner Computer nicht
       *[other] Nachrichten in gemeinsamen Räumen verlassen { $computer } nicht
    }
rooms_stuck_more = Die nächste Nachricht, die hinausgehen soll, stammt von einem anderen Computer.
runs_scripts = Kann diese Skripte ausführen: { $scripts }
spend_limit_too_little_left = { $period ->
        [day] Ausgabenlimit reicht vielleicht nicht für den nächsten Schritt: { $limit } pro Tag
        [month] Ausgabenlimit reicht vielleicht nicht für den nächsten Schritt: { $limit } pro Monat
       *[other] Ausgabenlimit reicht vielleicht nicht für den nächsten Schritt: { $limit } pro Zeitraum
    }
spend_limit_too_little_left_more = { $covers ->
        [everything] Das Limit gilt für alle kostenpflichtigen Arbeiten.
        [fonso] { $name ->
            [missing] Das Limit zählt, was einer deiner Fonsos ausgibt.
           *[other] Das Limit zählt, was der Fonso { $name } ausgibt.
        }
        [project] { $name ->
            [missing] Das Limit zählt, was eines deiner Projekte ausgibt.
           *[other] Das Limit zählt, was das Projekt { $name } ausgibt.
        }
        [sign_in] { $name ->
            [missing] Das Limit zählt, was über eine deiner Anmeldungen ausgegeben wird.
           *[other] Das Limit zählt, was über die Anmeldung { $name } ausgegeben wird.
        }
       *[other] Das Limit gilt für einen Teil deiner kostenpflichtigen Arbeiten.
    } Übrig: { $left }. Verbraucht oder für laufende Arbeit reserviert: { $used }. Die Arbeit geht von selbst weiter, wenn andere Arbeit fertig ist, wenn du das Limit erhöhst oder wenn es zurückgesetzt wird. Zurücksetzung: { $resets }.
spend_limit_used_up = { $period ->
        [day] Ausgabenlimit aufgebraucht: { $limit } pro Tag
        [month] Ausgabenlimit aufgebraucht: { $limit } pro Monat
       *[other] Ausgabenlimit aufgebraucht: { $limit } pro Zeitraum
    }
spend_limit_used_up_more = { $covers ->
        [everything] Das Limit gilt für alle kostenpflichtigen Arbeiten.
        [fonso] { $name ->
            [missing] Das Limit zählt, was einer deiner Fonsos ausgibt.
           *[other] Das Limit zählt, was der Fonso { $name } ausgibt.
        }
        [project] { $name ->
            [missing] Das Limit zählt, was eines deiner Projekte ausgibt.
           *[other] Das Limit zählt, was das Projekt { $name } ausgibt.
        }
        [sign_in] { $name ->
            [missing] Das Limit zählt, was über eine deiner Anmeldungen ausgegeben wird.
           *[other] Das Limit zählt, was über die Anmeldung { $name } ausgegeben wird.
        }
       *[other] Das Limit gilt für einen Teil deiner kostenpflichtigen Arbeiten.
    } Verbraucht oder für laufende Arbeit reserviert: { $used }. Kostenpflichtige Arbeit wird abgelehnt, bis das Limit zurückgesetzt wird oder bis du es erhöhst. Zurücksetzung: { $resets }.
turn_too_long = Die letzte Anfrage hatte etwa { $requested } Token, mehr als die { $window }, die das Modell annimmt.
turn_too_long_unknown = Die letzte Anfrage war länger, als das Modell annimmt.
work_stuck = { $kind ->
        [worker] Ein Hilfsagent von { $fonso } kommt nicht weiter
        [research] Eine Recherche von { $fonso } kommt nicht weiter
        [review] Eine Durchsicht durch mehrere Modelle für { $fonso } kommt nicht weiter
       *[other] Eine Arbeit von { $fonso } kommt nicht weiter
    }
work_stuck_more = { $stuck } lang ging nichts voran. Auch nach zwei Warnungen hat { $fonso } das Problem nicht behoben. Frag { $fonso } danach.
work_waits_for_any_room = Arbeit wartet auf ein freies Modell
work_waits_for_any_room_more = { $count ->
        [1] Eine Aufgabe wartet seit { $since }.
       *[other] { $count } Aufgaben warten seit { $since }.
    } Alle Modelle, die für diese Arbeit erlaubt sind, sind beschäftigt oder haben ihr Limit erreicht. Nächster Versuch: { $next }. Die Arbeit geht von selbst weiter.
work_waits_for_room = Arbeit wartet, bis { $model } wieder frei ist
work_waits_for_room_more = { $count ->
        [1] Eine Aufgabe wartet seit { $since }.
       *[other] { $count } Aufgaben warten seit { $since }.
    } Nächster Versuch: { $next }. Die Arbeit geht von selbst weiter.
worker_folder_not_joined = Der Ordner eines Hilfsagenten fürs Programmieren ist nicht mit dem verschobenen Projekt verbunden
worker_folder_not_joined_more = Alle Dateien liegen noch in { $folder }. Jede Minute wird es automatisch noch einmal versucht. Wenn du es selbst reparieren willst, öffne den neuen Ordner des Projekts in einem Terminal und führe diesen Befehl aus: git worktree repair
hook_removed_both = Ab jetzt werden Werkzeugaufrufe deiner Fonsos ohne Prüfung durch diesen Teil ausgeführt. Deine Nachrichten und die Ergebnisse von Werkzeugen sehen deine Fonsos ohne seine Änderungen.
hook_removed_changes = Ab jetzt sehen deine Fonsos deine Nachrichten und die Ergebnisse von Werkzeugen ohne Änderungen durch diesen Teil.
hook_removed_checks = Ab jetzt werden Werkzeugaufrufe deiner Fonsos ohne Prüfung durch diesen Teil ausgeführt.
module_answer_faulty = „{ $module }“ läuft, aber die Beschreibung, was dieser Teil in Chats tut, ist fehlerhaft. Eine andere Version davon kann das ändern.
module_chats_go_on = Deine Chats gehen ohne diesen Teil weiter.
module_chats_wait = Neue Chats warten, bis sich das ändert oder bis du diesen Teil ausschaltest oder seine Berechtigung auf der Seite „Berechtigungen“ widerrufst. Chats, die schon laufen, gehen unverändert weiter.
module_denied = „{ $module }“ darf in deinen Chats nicht arbeiten.
module_denied_more = „{ $module }“ darf in deinen Chats nur tun, was du vorher erlaubt hast.
module_needs_newer = { $programs ->
        [broca] „{ $module }“ braucht etwas, das „{ -model-runner }“ nicht kann. Eine neuere Version von „{ -model-runner }“ oder von diesem Teil kann das ändern.
        [thalamus] „{ $module }“ braucht etwas, das „{ -third-party-harnesses }“ nicht kann. Eine neuere Version von „{ -third-party-harnesses }“ oder von diesem Teil kann das ändern.
       *[both] „{ $module }“ braucht etwas, das „{ -model-runner }“ und „{ -third-party-harnesses }“ nicht können. Neuere Versionen von beiden oder von diesem Teil können das ändern.
    }
module_not_answering = „{ $module }“ läuft, hat aber nicht geantwortet, als ein Chat zuletzt gefragt hat, was dieser Teil tut.
module_not_supported = { $programs ->
        [broca] „{ -model-runner }“ kann mit Teilen wie „{ $module }“ nicht arbeiten. Ein Update von „{ -model-runner }“ kann das ändern.
        [thalamus] „{ -third-party-harnesses }“ kann mit Teilen wie „{ $module }“ nicht arbeiten. Ein Update von „{ -third-party-harnesses }“ kann das ändern.
       *[both] „{ -model-runner }“ und „{ -third-party-harnesses }“ können mit Teilen wie „{ $module }“ nicht arbeiten. Ein Update von beiden kann das ändern.
    }
module_program_too_old = { $programs ->
        [broca] Was „{ $module }“ in Chats tut, braucht eine neuere Version von „{ -model-runner }“.
        [thalamus] Was „{ $module }“ in Chats tut, braucht eine neuere Version von „{ -third-party-harnesses }“.
       *[both] Was „{ $module }“ in Chats tut, braucht neuere Versionen von „{ -model-runner }“ und „{ -third-party-harnesses }“.
    }
module_refused_to_say = „{ $module }“ läuft, hat sich aber geweigert zu sagen, was dieser Teil in Chats tut.
your_chats = Deine Chats

fonso_persona_missing = { $computer ->
        [here] Die Persona von { $fonso } ist auf diesem Computer nicht mehr installiert.
        [unnamed] Die Persona von { $fonso } ist auf dem Computer von { $fonso } nicht mehr installiert.
       *[other] Die Persona von { $fonso } ist auf { $computer } nicht mehr installiert.
    }
fonso_persona_missing_more = { $fonso } arbeitet mit den bisherigen Anweisungen und Werkzeugen weiter. Um etwas zu ändern, installiere die Persona erneut aus dem Katalog oder wähle auf der Seite von { $fonso } eine andere aus.
fonso_newest_chat = { $state ->
        [goes_on] { $fonso } macht im neuesten Chat weiter.
        [not_yet] { $fonso } kann im neuesten Chat noch nicht weitermachen.
        [not_found] Der neueste Chat von { $fonso } wurde noch nicht gefunden.
        [not_known] { $fonso } kann noch nicht weitermachen.
       *[newer_gone] { $fonso } bleibt im jetzigen Chat.
    }
fonso_newest_chat_more = { $state ->
        [goes_on] Nach dem Zurücksetzen auf einen früheren Stand kannte { -cortexkit } nur einen älteren Chat von { $fonso }. Inzwischen hat { -cortexkit } den neuesten Chat gefunden, und { $fonso } arbeitet dort weiter.
        [not_yet] { -cortexkit } wurde auf einen früheren Stand zurückgesetzt. { $fonso } muss zurück in den neuesten Chat, doch das Programm, in dem er läuft, kann ihn noch nicht fortsetzen. Nachrichten an { $fonso } bleiben in der Warteschlange. { -cortexkit } versucht es weiter.
        [not_found] Seit dem Zurücksetzen auf einen früheren Stand kennt { -cortexkit } nur einen älteren, bereits beendeten Chat von { $fonso }. Nachrichten an { $fonso } bleiben in der Warteschlange, und { -cortexkit } sucht jede Stunde erneut. Falls { $fonso } auf einem anderen deiner Computer gearbeitet hat, schalte den Computer ein.
        [not_known] Nach dem Zurücksetzen auf einen früheren Stand muss { -cortexkit } erst herausfinden, welcher Chat von { $fonso } der neueste ist. Das zuständige Programm antwortet noch nicht. Nachrichten an { $fonso } bleiben in der Warteschlange, und { -cortexkit } fragt weiter nach.
       *[newer_gone] Du hast den neueren Chat gewählt, aber er ist nicht mehr da. { $fonso } macht im jetzigen Chat weiter.
    }
