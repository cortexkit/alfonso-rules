bubblewrap_blocked = { $computer ->
        [here] Linux lässt das Programm bubblewrap auf diesem Computer nicht laufen. Die Befehle der Fonsos sind hier weniger gut geschützt.
        [unnamed] Linux lässt das Programm bubblewrap auf dem anderen Computer nicht laufen. Die Befehle der Fonsos sind dort weniger gut geschützt.
       *[other] Linux lässt das Programm bubblewrap auf { $computer } nicht laufen. Die Befehle der Fonsos sind dort weniger gut geschützt.
    }
    .short = Befehle sind weniger gut geschützt

bubblewrap_install_apt = Die Befehle der Fonsos brauchen bubblewrap für einen besseren Schutz.
    .help = Installiere bubblewrap mit apt.

bubblewrap_install_dnf = Die Befehle der Fonsos brauchen bubblewrap für einen besseren Schutz.
    .help = Installiere bubblewrap mit dnf.

bubblewrap_missing = { $computer ->
        [here] Die Befehle der Fonsos sind auf diesem Computer weniger gut geschützt. Das Programm bubblewrap fehlt.
        [unnamed] Die Befehle der Fonsos sind auf dem anderen Computer weniger gut geschützt. Das Programm bubblewrap fehlt.
       *[other] Die Befehle der Fonsos sind auf { $computer } weniger gut geschützt. Das Programm bubblewrap fehlt.
    }
    .short = Befehle sind weniger gut geschützt
    .help = Installiere das Paket bubblewrap und lass CortexKit sich danach erneut prüfen.

bubblewrap_needs_ubuntu_setup = { $computer ->
        [here] Die Befehle der Fonsos sind auf diesem Computer weniger gut geschützt. Unter Ubuntu braucht bubblewrap eine zusätzliche Einrichtung.
        [unnamed] Die Befehle der Fonsos sind auf dem anderen Computer weniger gut geschützt. Unter Ubuntu braucht bubblewrap eine zusätzliche Einrichtung.
       *[other] Die Befehle der Fonsos sind auf { $computer } weniger gut geschützt. Unter Ubuntu braucht bubblewrap eine zusätzliche Einrichtung.
    }
    .short = Befehle sind weniger gut geschützt
    .help = Installiere bubblewrap und lade das Profil, das Ubuntu dafür mitliefert.

bubblewrap_needs_update = { $computer ->
        [here] Die Befehle der Fonsos sind auf diesem Computer weniger gut geschützt. Das Programm bubblewrap ist hier zu alt.
        [unnamed] Die Befehle der Fonsos sind auf dem anderen Computer weniger gut geschützt. Das Programm bubblewrap ist dort zu alt.
       *[other] Die Befehle der Fonsos sind auf { $computer } weniger gut geschützt. Das Programm bubblewrap ist dort zu alt.
    }
    .short = Befehle sind weniger gut geschützt
    .help = { $computer ->
        [here] Eine neuere Hauptversion von Linux auf diesem Computer sollte ein neueres bubblewrap mitbringen. Bis dahin kannst du CortexKit wie bisher benutzen.
        [unnamed] Eine neuere Hauptversion von Linux auf dem anderen Computer sollte ein neueres bubblewrap mitbringen. Bis dahin kannst du CortexKit wie bisher benutzen.
       *[other] Eine neuere Hauptversion von Linux auf { $computer } sollte ein neueres bubblewrap mitbringen. Bis dahin kannst du CortexKit wie bisher benutzen.
    }

call_graph_late = „{ -agent-foundational-toolkit }“ konnten seit über einer Stunde die Übersicht darüber, welche Funktionen einander aufrufen, nicht fertigstellen. Dateien und Befehle funktionieren. Die Suche nach solchen Aufrufen kann unvollständig sein.
    .short = Funktionsaufrufe werden eventuell nicht alle gefunden

card_check_moved = Die Einstellung für die Identitätsprüfung vor einer Genehmigung gehört jetzt zu „{ -approvals }“. „{ -agent-foundational-toolkit }“ lesen approvals.card_check nicht mehr.
    .short = Identitätsprüfung jetzt unter „{ -approvals }“

chat_busy = Der Verlauf zum Rückgängigmachen in diesem Chat wird gerade verwendet.
    .help = Versuche es in einer Minute erneut.

command_lookup_unconfirmed = „{ -agent-foundational-toolkit }“ können nicht feststellen, ob dieser Befehl noch läuft, und haben daher kein Stoppsignal gesendet.
    .short = Status des Befehls unklar
    .help = Sieh nach, in welchem Zustand der Befehl ist.

command_message_check = „{ -agent-foundational-toolkit }“ prüfen, ob eine Nachricht zu einem laufenden Befehl fehlt. Du musst nichts tun.
    .short = Prüfung auf fehlende Befehlsnachricht

command_message_missed = „{ -agent-foundational-toolkit }“ haben möglicherweise eine Nachricht zu einem Befehl verpasst. Der Befehl selbst ist nicht betroffen. Prüfe seine Ausgabe direkt.
    .short = Eine Befehlsnachricht fehlt möglicherweise

command_record_gone = { $computer ->
        [here] Dieser Befehl steht hier nicht in der Liste.
        [unnamed] Dieser Befehl steht auf dem anderen Computer nicht in der Liste.
       *[other] Dieser Befehl steht auf { $computer } nicht in der Liste.
    }
    .help = Aktualisiere die Liste der Befehle.

command_results_delayed = „{ -agent-foundational-toolkit }“ können gerade einige Ergebnisse von Hintergrundbefehlen nicht zustellen. Dateien und Befehle funktionieren. Die Zustellung wird von selbst weiter versucht.
    .short = Einige Befehlsergebnisse verspäten sich

command_stop_unconfirmed = „{ -agent-foundational-toolkit }“ konnten nicht bestätigen, dass der Befehl gestoppt wurde.
    .help = Prüfe den Status des Befehls, bevor du es erneut versuchst.

data_folder_unusable = „{ -agent-foundational-toolkit }“ können nicht starten, weil sie ihren Datenordner nicht verwenden können.
    .help = Prüfe, ob das Laufwerk verfügbar und nicht schreibgeschützt ist.

data_format_file_unreadable = { $path ->
        [missing] „{ -agent-foundational-toolkit }“ können die Datei mit dem Datenformat nicht lesen und deshalb nicht starten.
       *[other] „{ -agent-foundational-toolkit }“ können die Datei { $path } mit dem Datenformat nicht lesen und deshalb nicht starten.
    }
    .short = Kein Start: Datenformatdatei nicht lesbar
    .help = Schick uns einen Bericht, damit wir uns das ansehen können.

data_format_needs_update = Die gespeicherten Daten brauchen eine neuere Version von „{ -agent-foundational-toolkit }“.
    .help = Aktualisiere „{ -agent-foundational-toolkit }“.

database_damaged = „{ -agent-foundational-toolkit }“ können keine Dateien bearbeiten und keine Befehle ausführen, weil ihre Datenbank beschädigt ist.
    .short = Dateien bearbeiten und Befehle ausführen geht nicht
    .help = Lass CortexKit sich selbst prüfen. Es sagt dir, was zu tun ist.

database_part_damaged = Ein Teil der Datenbank von „{ -agent-foundational-toolkit }“ ist beschädigt, deshalb werden manche Änderungen oder Befehle vielleicht abgelehnt.
    .short = Manche Änderungen oder Befehle können abgelehnt werden
    .help = Lass CortexKit sich selbst prüfen. Es sagt dir, was zu tun ist.

disk_almost_full = Auf dem Laufwerk mit den Daten von „{ -agent-foundational-toolkit }“ sind nur noch { $free } frei.
    .help = Mach etwas Platz frei.

disk_check_unavailable = „{ -agent-foundational-toolkit }“ konnten nicht prüfen, wie viel Platz auf dem Laufwerk frei ist.

first_check_pending = „{ -agent-foundational-toolkit }“ funktionieren, haben ihre erste Prüfung aber noch nicht abgeschlossen.
    .help = Sieh in ein paar Minuten wieder nach.

first_settings_wait_for_approval = „{ -agent-foundational-toolkit }“ warten auf dich. Prüfe und genehmige ihre Einstellungen in CortexKit, dann starten die Werkzeuge.
    .short = Einstellungen genehmigen, um Werkzeuge zu starten

github_bot_unconfirmed = Fonsos können gerade nicht als dein Bot auf GitHub schreiben, weil „{ -service-connections }“ den Bot nicht bestätigen können. Andere Funktionen von „{ -agent-foundational-toolkit }“ sind nicht betroffen.
    .short = Fonsos können nicht als dein GitHub-Bot schreiben

head_landlock_unavailable = Deine Fonsos können auf der gewählten Sicherheitsstufe der Sandbox selbst keine Befehle ausführen. Die Sandbox braucht Linux 5.13 oder neuer mit aktiviertem Landlock.
    .short = Fonsos können auf dieser Stufe keine Befehle ausführen

head_sandbox_needs_landlock = Die eigenen Befehle deiner Fonsos laufen ohne Sandbox, weil Landlock nicht verfügbar ist. Die Sandbox braucht Linux 5.13 oder neuer mit aktiviertem Landlock.
    .short = Befehle der Fonsos laufen ohne Sandbox

index_from_newer_version = Ein Suchindex stammt aus einer neueren Version von „{ -agent-foundational-toolkit }“.
    .help = Aktualisiere „{ -agent-foundational-toolkit }“.

index_update_failed = { $projects ->
        [0] „{ -agent-foundational-toolkit }“ konnten die Suchindizes einiger Projekte nicht aktualisieren. Dateien und Befehle funktionieren. Die Suche dort kann langsamer sein oder die neuesten Änderungen übersehen.
        [1] „{ -agent-foundational-toolkit }“ konnten den Suchindex eines Projekts nicht aktualisieren. Dateien und Befehle funktionieren. Die Suche dort kann langsamer sein oder die neuesten Änderungen übersehen.
       *[other] „{ -agent-foundational-toolkit }“ konnten die Suchindizes für { $projects } Projekte nicht aktualisieren. Dateien und Befehle funktionieren. Die Suche dort kann langsamer sein oder die neuesten Änderungen übersehen.
    }
    .short = Die Projektsuche kann Änderungen übersehen

indexes_preparing = „{ -agent-foundational-toolkit }“ bereiten die Suchindizes deiner Projekte vor. Du kannst die Werkzeuge in der Zwischenzeit weiterverwenden.

landlock_unavailable = { $computer ->
        [here] Hilfsagenten können auf diesem Computer keine Befehle ausführen. Die Sandbox von „{ -agent-foundational-toolkit }“ braucht Linux 5.13 oder neuer mit aktiviertem Landlock.
        [unnamed] Hilfsagenten können auf dem anderen Computer keine Befehle ausführen. Die Sandbox von „{ -agent-foundational-toolkit }“ braucht Linux 5.13 oder neuer mit aktiviertem Landlock.
       *[other] Hilfsagenten können auf { $computer } keine Befehle ausführen. Die Sandbox von „{ -agent-foundational-toolkit }“ braucht Linux 5.13 oder neuer mit aktiviertem Landlock.
    }
    .short = Hilfsagenten können keine Befehle ausführen

meaning_engine_missing = Die Suche nach Bedeutung ist aus, weil „{ $module }“ nicht installiert ist. Die Textsuche funktioniert weiterhin.
    .help = Installiere „{ $module }“.

meaning_graphics_unsupported = { $computer ->
        [here] Die Suche nach Bedeutung ist aus, weil die Grafikhardware auf diesem Computer sie nicht unterstützt. Die Textsuche funktioniert weiterhin.
        [unnamed] Die Suche nach Bedeutung ist aus, weil die Grafikhardware auf dem anderen Computer sie nicht unterstützt. Die Textsuche funktioniert weiterhin.
       *[other] Die Suche nach Bedeutung ist aus, weil die Grafikhardware auf { $computer } sie nicht unterstützt. Die Textsuche funktioniert weiterhin.
    }
    .short = Nur die Textsuche ist verfügbar

meaning_index_late = „{ -agent-foundational-toolkit }“ konnten die Suche nach Bedeutung seit über einer Stunde nicht vorbereiten. Dateien und Befehle funktionieren. Die Suche kann langsamer sein oder weniger finden.
    .short = Suche nach Bedeutung noch nicht bereit

meaning_model_missing = Die Suche nach Bedeutung ist aus, weil das Modell { $model } nicht installiert ist. Die Textsuche funktioniert weiterhin.
    .help = Lade das Modell herunter ({ $download }).

page_file_closed = { $file ->
        [missing] Deine Zugriffsregeln lassen nicht zu, dass „{ -agent-foundational-toolkit }“ die Seitendatei öffnen.
       *[other] Deine Zugriffsregeln lassen nicht zu, dass „{ -agent-foundational-toolkit }“ die Datei { $file } öffnen.
    }
    .short = Zugriffsregeln sperren die Seitendatei

page_file_missing = { $file ->
        [missing] Die Seitendatei wurde nicht gefunden.
       *[other] Die Seitendatei { $file } wurde nicht gefunden.
    }
    .help = Prüfe, ob es die ausgewählte Datei gibt.

page_file_unconfirmed = { $file ->
        [missing] „{ -agent-foundational-toolkit }“ konnten nicht feststellen, warum sie die Seitendatei nicht lesen konnten.
       *[other] „{ -agent-foundational-toolkit }“ konnten nicht feststellen, warum sie die Datei { $file } nicht lesen konnten.
    }
    .short = Unklar, warum die Datei nicht lesbar ist
    .help = Prüfe, ob die Datei verfügbar ist.

page_too_big = Die Seite ist größer als { $limit } und kann deshalb nicht angezeigt werden.

permission_gone = Diese gespeicherte Berechtigung steht nicht mehr in der Liste.
    .help = Aktualisiere die Liste der Berechtigungen.

plugin_needs_update = Das Plugin { $plugin } ist älter als die installierte Version von „{ -agent-foundational-toolkit }“. Es kann keine Dateien mehr bearbeiten und keine Befehle mehr ausführen.
    .short = Zum Bearbeiten und Ausführen { $plugin } aktualisieren
    .help = Aktualisiere das Plugin.

sandbox_sockets_open = Ein Befehl kann auf deine gespeicherten Schlüssel und Passwörter sowie auf CortexKits eigene Dateien zugreifen, weil er Programme außerhalb seiner Grenzen starten kann.
    .short = Befehle erreichen gespeicherte Schlüssel und Passwörter

sandbox_sockets_restricted = Befehle können weiterhin die meisten deiner Dateien ändern und CortexKits eigene Dateien lesen. Docker, dein SSH-Agent und andere Programme außerhalb des Projekts lassen sich damit nicht nutzen.
    .short = Befehle haben weiter Zugriff auf viele Dateien

saved_folder_moved = „{ -agent-foundational-toolkit }“ halten den Suchindex für einen gespeicherten Ordner nicht mehr aktuell, weil der Ordner jetzt auf einen anderen Ort verweist. Die Suche kann andere Ordner weiter erfassen.
    .short = Suchindex eines Ordners wird nicht mehr aktualisiert

saved_keys_memory_unsupported = { $computer ->
        [here] Fonsos können auf diesem Computer keine gespeicherten Schlüssel verwenden, weil Linux hier nicht verhindern kann, dass Programme gegenseitig ihren Speicher lesen.
        [unnamed] Fonsos können auf dem anderen Computer keine gespeicherten Schlüssel verwenden, weil Linux dort nicht verhindern kann, dass Programme gegenseitig ihren Speicher lesen.
       *[other] Fonsos können auf { $computer } keine gespeicherten Schlüssel verwenden, weil Linux dort nicht verhindern kann, dass Programme gegenseitig ihren Speicher lesen.
    }
    .short = Gespeicherte Schlüssel gesperrt: Speicherschutz fehlt

saved_keys_need_memory_protection = { $computer ->
        [here] Fonsos können auf diesem Computer keine gespeicherten Schlüssel verwenden, weil Linux hier zulässt, dass Programme gegenseitig ihren Speicher lesen.
        [unnamed] Fonsos können auf dem anderen Computer keine gespeicherten Schlüssel verwenden, weil Linux dort zulässt, dass Programme gegenseitig ihren Speicher lesen.
       *[other] Fonsos können auf { $computer } keine gespeicherten Schlüssel verwenden, weil Linux dort zulässt, dass Programme gegenseitig ihren Speicher lesen.
    }
    .short = Gespeicherte Schlüssel gesperrt: Speicherschutz aus
    .help = Verhindere mit diesem Befehl, dass Programme gegenseitig ihren Speicher lesen.

search_paused_disk_full = Das Laufwerk ist voll. „{ -agent-foundational-toolkit }“ funktionieren, aber die Suche kann die neuesten Änderungen übersehen, bis wieder Platz frei ist.
    .short = Laufwerk voll: Suche kann Änderungen übersehen

service_setup_unfinished = „{ -agent-foundational-toolkit }“ können ihre Werkzeuge nicht starten, weil die Einrichtung mit dem CortexKit-Dienst noch nicht abgeschlossen ist. Sie versuchen es von selbst weiter.
    .short = Werkzeuge warten auf den Abschluss der Einrichtung

service_too_old = Einige Funktionen von „{ -agent-foundational-toolkit }“ brauchen eine neuere Version von CortexKit. Dateien, Suche und Befehle funktionieren.
    .short = Einige Werkzeuge brauchen ein neueres CortexKit
    .help = Aktualisiere CortexKit.

settings_disagree = „{ -agent-foundational-toolkit }“ können nicht starten, weil ihre Einstellungen nicht mit denen in CortexKit übereinstimmen.
    .short = Kein Start: Einstellungen stimmen nicht überein
    .help = Prüfe die Einstellungen und aktualisiere danach CortexKit.

settings_file_could_not_read = { $path ->
        [missing] „{ -agent-foundational-toolkit }“ konnten ihre Einstellungsdatei nicht lesen.
       *[other] „{ -agent-foundational-toolkit }“ konnten ihre Einstellungsdatei { $path } nicht lesen.
    }
    .help = Prüfe, ob die Datei verfügbar und lesbar ist.

settings_file_not_utf8 = { $path ->
        [missing] Die Einstellungsdatei ist nicht im Textformat UTF-8 gespeichert.
       *[other] Die Einstellungsdatei { $path } ist nicht im Textformat UTF-8 gespeichert.
    }
    .help = Speichere die Datei als UTF-8.

settings_file_too_large = { $path ->
        [missing] Die Einstellungsdatei ist zu groß zum Lesen.
       *[other] Die Einstellungsdatei { $path } ist zu groß zum Lesen.
    }
    .help = Verkleinere die Datei.

settings_file_unusable = „{ -agent-foundational-toolkit }“ können ihre Einstellungsdatei nicht verwenden. Sie verwenden die Standardeinstellungen und können strengere Grenzen anwenden.
    .short = Standardeinstellungen werden verwendet
    .help = Prüfe, welche Einstellungen nicht gelesen werden konnten.

settings_invalid_jsonc = { $path ->
        [missing] Die Einstellungsdatei von „{ -agent-foundational-toolkit }“ enthält einen Schreibfehler.
       *[other] Die Einstellungsdatei { $path } enthält einen Schreibfehler.
    }
    .help = { $line ->
        [missing] Suche nach einem fehlenden Komma, Anführungszeichen oder einer fehlenden Klammer.
       *[other] Suche in der Nähe von Zeile { $line } nach einem fehlenden Komma, Anführungszeichen oder einer fehlenden Klammer.
    }

settings_retired_keys = Die Einstellungsdatei von „{ -agent-foundational-toolkit }“ verwendet alte Namen für Einstellungen.
    .help = Lass CortexKit diese Namen ändern.

settings_skipped = „{ -agent-foundational-toolkit }“ lassen einige Einstellungen in ihrer Datei aus, weil sie sie nicht verwenden können. Die restlichen Einstellungen funktionieren.
    .short = Einige Einstellungen wurden ausgelassen
    .help = Prüfe die ausgelassenen Einstellungen.

settings_wait_for_approval = Neue Einstellungen für „{ -agent-foundational-toolkit }“ warten auf deine Genehmigung. Bis dahin gelten die Einstellungen, die du zuletzt genehmigt hast.
    .short = Neue Einstellungen warten auf Genehmigung

starting = „{ -agent-foundational-toolkit }“ starten. Ihre Werkzeuge sind noch nicht bereit.

stop_not_allowed_here = { $computer ->
        [here] Von hier aus kannst du Befehle sehen, aber nicht stoppen.
        [unnamed] Auf diesem Weg kannst du Befehle auf dem anderen Computer sehen, aber nicht stoppen.
       *[other] Auf diesem Weg kannst du Befehle auf { $computer } sehen, aber nicht stoppen.
    }

text_index_late = „{ -agent-foundational-toolkit }“ konnten den Index für die Textsuche seit über einer Stunde nicht fertigstellen. Dateien und Befehle funktionieren. Die Suche kann langsamer sein oder weniger finden.
    .short = Die Textsuche kann unvollständig sein

too_busy_to_check = „{ -agent-foundational-toolkit }“ funktionieren, sind aber gerade zu beschäftigt, um sich selbst zu prüfen.
    .help = Sieh in ein paar Minuten wieder nach.

tools_not_ready = „{ -agent-foundational-toolkit }“ konnten ihre Werkzeuge nicht startklar machen.
    .help = Starte „{ -agent-foundational-toolkit }“ neu. Wenn das nicht hilft, lass CortexKit sich selbst prüfen.

undo_history_exists = Der Chat, der den Verlauf zum Rückgängigmachen bekommen soll, hat bereits einen eigenen Verlauf.

undo_history_of_another_fonso = Der Verlauf zum Rückgängigmachen lässt sich nicht von einem Fonso zu einem anderen kopieren.

undo_history_unconfirmed = „{ -agent-foundational-toolkit }“ konnten nicht bestätigen, dass der Verlauf zum Rückgängigmachen kopiert wurde.
    .help = Prüfe im neuen Chat, ob das Rückgängigmachen funktioniert, bevor du es erneut versuchst.

windows_sandbox_launcher_invalid = „{ -agent-foundational-toolkit }“ konnten das Programm { $program } zum Starten der Windows-Sandbox nicht überprüfen.
    .help = Installiere „{ -agent-foundational-toolkit }“ erneut.

windows_sandbox_launcher_missing = Das Programm { $program } zum Starten der Windows-Sandbox fehlt.
    .help = Installiere „{ -agent-foundational-toolkit }“ erneut.

windows_sandbox_needs_shell = Die Windows-Sandbox braucht PowerShell 7 oder Git Bash.
    .help = Installiere PowerShell 7 mit diesem Befehl oder installiere Git Bash.

windows_sandbox_needs_update = Die Sandbox braucht Windows 11 mit den neuesten Updates.
    .help = Führe Windows Update aus und starte den Computer neu.

local_secret_allow_hour = Für eine Stunde erlauben

local_secret_allow_hours = { $hours ->
        [1] Für eine Stunde erlauben
       *[other] Für { $hours } Stunden erlauben
    }
local_secret_allow_once = Einmal erlauben
local_secret_allow_session = Bis zum Ende dieses Chats erlauben
local_secret_command = Befehl
local_secret_decline = Ablehnen
local_secret_expects = Vom Fonso erwartetes Ergebnis
local_secret_folder = Ordner
local_secret_git_fetch_prompt = Erlauben, dass Git mit deinen gespeicherten Anmeldedaten Daten aus { $repository } herunterlädt?
local_secret_git_fetch_title = Herunterladen mit Git erlauben?
local_secret_git_how = So funktioniert es
local_secret_git_push_prompt = Erlauben, dass Git mit deinen gespeicherten Anmeldedaten Änderungen ins Repository { $repository } hochlädt?
local_secret_git_push_title = Hochladen von Änderungen mit Git erlauben?
local_secret_git_token = Git selbst sieht deine Anmeldedaten nie. „{ -agent-foundational-toolkit }“ fügt sie nur Anfragen an { $host } hinzu.
local_secret_purpose = Der Fonso sagt
local_secret_send = Senden
local_secret_ssh_allows = Was du damit erlaubst
local_secret_ssh_passphrase = Passwort des SSH-Schlüssels { $file }
local_secret_ssh_passphrase_prompt = „{ -agent-foundational-toolkit }“ bekommt das Passwort und entsperrt damit den SSH-Schlüssel. Der Fonso und das SSH-Programm sehen das Passwort nie. Nach der Anmeldung kann der Fonso auf { $host } als { $user } jeden Befehl ausführen.
local_secret_ssh_passphrase_title = Passwort des SSH-Schlüssels { $file } eingeben und bei { $user }@{ $host } anmelden?
local_secret_ssh_prompt = Mit deinem SSH-Schlüssel bei { $user }@{ $host } anmelden?
local_secret_ssh_shell = Nach der Anmeldung kann der Fonso auf { $host } als { $user } jeden Befehl ausführen.
local_secret_ssh_title = Anmeldung über SSH erlauben?
local_secret_sudo_password = Passwort von { $user } auf { $computer }
local_secret_sudo_prompt = Läuft als Administrator und außerhalb der Sandbox, mit vollem Zugriff auf den ganzen Computer. Das Passwort wird nur für diesen Befehl verwendet. Der Fonso sieht es nie.
local_secret_sudo_title = Passwort eingeben und einen Befehl auf { $computer } als Administrator ausführen?
local_secret_undoable = Kann es laut dem Fonso rückgängig gemacht werden?
local_secret_undoable_no = Nein
local_secret_undoable_unknown = Das weiß der Fonso nicht
local_secret_undoable_yes = Ja
sandbox_escape_agent_writable = Du wirst jedes Mal gefragt, weil ein Fonso ein Programm ändern könnte, das dieser Befehl möglicherweise startet.

permission_bash = Für diesen Befehl ist deine Erlaubnis nötig.
permission_macos_steps = Erlaube { $program } unter „Systemeinstellungen“ → „Datenschutz & Sicherheit“ → „Dateien & Ordner“ den Zugriff auf diesen Ordner und versuch es dann noch einmal.
permission_read_file = Gilt nur für das Lesen dieser Datei.
permission_read_tree = Gilt für das Lesen von allem in diesem Ordner und seinen Unterordnern. Ausgenommen sind Orte, die immer gesperrt sind, zum Beispiel gespeicherte Logins.
permission_remote_read = { $agent } auf { $computer } möchte Dateien in { $folder } lesen.
permission_remote_write = { $agent } auf { $computer } möchte Dateien in { $folder } lesen und ändern.
permission_write_file = Gilt nur für das Lesen und Ändern dieser Datei.
permission_write_tree = Gilt für das Lesen und Ändern von allem in diesem Ordner und seinen Unterordnern. Ausgenommen sind Orte, die immer gesperrt sind, zum Beispiel gespeicherte Logins.

permission_row_programs = Ausführung außerhalb der Sandbox erlaubt: { $programs }
permission_row_programs_with_checkouts = Ausführung außerhalb der Sandbox erlaubt: { $programs }. Auch in diesen Arbeitskopien: { $checkouts }
permission_row_read_file = die Datei { $file } lesen
permission_row_read_tree = Dateien in { $folder } lesen
permission_row_remote_read = { $agent } auf { $computer }, nur lesen
permission_row_remote_write = { $agent } auf { $computer }, lesen und ändern
permission_row_write_file = die Datei { $file } lesen und ändern
permission_row_write_tree = Dateien in { $folder } lesen und ändern

only_this_program_runs_outside = Nur dieses Programm läuft außerhalb der Sandbox. Der Rest des Befehls bleibt darin.
program_door_can_change_whole_login = „{ $program }“ kann alles ändern, was dein Benutzerkonto ändern kann.
program_door_can_open_any_folder = „{ $program }“ kann einem Befehl Zugriff auf jeden Ordner auf diesem Computer geben.
program_door_pin_changed = „{ $program }“ hat sich geändert, seit du es erlaubt hast.
program_door_runs_project_code = „{ $program }“ führt Dateien aus diesem Projekt aus. Mit „Immer erlauben“ kann ein Fonso darüber alles außerhalb der Sandbox ausführen.
program_door_runs_project_files = „{ $program }“ führt Dateien aus diesem Projekt aus.
sudo_consent_dont_run = Nicht ausführen
sudo_consent_fingerprint = Der Befehl bekommt vollen Zugriff auf den ganzen Computer. Nach deinem Ja fragt dein Mac dort nach deinem Fingerabdruck oder Passwort.
sudo_consent_full_access = Der Befehl bekommt vollen Zugriff auf den ganzen Computer.
sudo_consent_run_once = Einmal ausführen
sudo_consent_title = Einen Befehl auf { $computer } als Administrator ausführen?
