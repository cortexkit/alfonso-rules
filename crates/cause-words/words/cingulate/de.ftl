app_too_old = Dafür ist eine neuere Version von Alfonso nötig.
    .help = Aktualisiere Alfonso und versuch es noch einmal.
approvals_unavailable = { $computer ->
        [here] Im Moment kann nichts genehmigt werden. Deine Berechtigungen bleiben, wie sie sind.
        [unnamed] Auf einem Computer kann im Moment nichts genehmigt werden. Deine Berechtigungen bleiben, wie sie sind.
       *[other] Auf { $computer } kann im Moment nichts genehmigt werden. Deine Berechtigungen bleiben, wie sie sind.
    }
database_open_to_others = { $folder ->
        [missing] Andere Personen mit einem Benutzerkonto auf dem Computer können die Daten von „{ -approvals }“ lesen.
       *[other] Andere Personen mit einem Benutzerkonto auf dem Computer können die Daten von „{ -approvals }“ in { $folder } lesen.
    }
    .help = Ändere die Zugriffsrechte des Ordners mit diesen Daten so, dass nur du ihn öffnen kannst.
modules_unknown = „{ -approvals }“ konnte nicht herausfinden, welche Teile von CortexKit es gibt.
    .help = Versuch es gleich noch einmal.
never_started = „{ -approvals }“ ist noch nie gestartet, deshalb gibt es nichts zu prüfen.
not_verified = Es wurde nichts geändert, weil nicht bestätigt wurde, dass du es bist.
    .help = Versuch es noch einmal.
permission_too_large = Diese Berechtigung lässt sich nicht bestätigen. Sie ist zu lang oder hat zu viele frühere ersetzt.
    .help = Widerrufe sie und erteile sie erneut. Beschränke dabei nach Möglichkeit, was sie erlaubt.
permissions_expired = { $count ->
        [one] Eine Berechtigung für deine anderen Computer ist abgelaufen, bevor sie gesendet werden konnte.
       *[other] { $count } Berechtigungen für deine anderen Computer sind abgelaufen, bevor sie gesendet werden konnten.
    }
    .help = Sorg dafür, dass diese Computer online sind, und erlaube es noch einmal, wenn du gefragt wirst.
removals_waiting = { $count ->
        [one] Du hast vor mehr als sechs Tagen eine Berechtigung widerrufen, aber „{ $module }“ hat das noch nicht bestätigt. Bis dahin wird die Berechtigung dort vielleicht noch verwendet.
       *[other] Du hast vor mehr als sechs Tagen { $count } Berechtigungen widerrufen, aber „{ $module }“ hat den Widerruf dieser Berechtigungen noch nicht bestätigt. Bis dahin werden sie dort vielleicht noch verwendet.
    }
    .help = Starte „{ $module }“. Falls es schon läuft, starte es neu. Falls du es deinstalliert hast, musst du nichts tun.
settings_unreadable = „{ -approvals }“ kann die eigenen Einstellungen nicht lesen. Solange das so ist, musst du auch bei alltäglichen Genehmigungen bestätigen, dass du es bist.
    .help = Prüfe die Einstellungen von „{ -approvals }“.
too_many_permissions = Das sind zu viele Berechtigungen, um sie auf einmal zu bestätigen.
    .help = Wähle weniger aus.

a_worker_wants_to_change = Ein Hilfsagent von { $lead } möchte ändern: { $path }
a_worker_wants_to_change_in = { $count ->
        [one] Ein Hilfsagent von { $lead } möchte { $count } Datei oder Ordner in { $folder } ändern
       *[other] Ein Hilfsagent von { $lead } möchte { $count } Dateien oder Ordner in { $folder } ändern
    }
a_worker_wants_to_change_these = { $count ->
        [one] Ein Hilfsagent von { $lead } möchte { $count } Datei oder Ordner ändern: { $paths }
       *[other] Ein Hilfsagent von { $lead } möchte { $count } Dateien oder Ordner ändern: { $paths }
    }
a_worker_wants_to_change_unnamed_file = Ein Hilfsagent von { $lead } möchte eine Datei ändern, hat aber nicht gesagt, welche. Erlaube das nur, wenn du damit gerechnet hast.
a_worker_wants_to_read = Ein Hilfsagent von { $lead } möchte lesen: { $path }
a_worker_wants_to_read_in = { $count ->
        [one] Ein Hilfsagent von { $lead } möchte { $count } Datei oder Ordner in { $folder } lesen
       *[other] Ein Hilfsagent von { $lead } möchte { $count } Dateien oder Ordner in { $folder } lesen
    }
a_worker_wants_to_read_these = { $count ->
        [one] Ein Hilfsagent von { $lead } möchte { $count } Datei oder Ordner lesen: { $paths }
       *[other] Ein Hilfsagent von { $lead } möchte { $count } Dateien oder Ordner lesen: { $paths }
    }
a_worker_wants_to_read_unnamed_file = Ein Hilfsagent von { $lead } möchte eine Datei lesen, hat aber nicht gesagt, welche. Erlaube das nur, wenn du damit gerechnet hast.
a_worker_wants_to_run = Ein Hilfsagent von { $lead } möchte ausführen: { $command }
action = Aktion
allow_changes_covered_for_worker = Bis dieser Hilfsagent fertig ist, erlauben: Ändern von allem unter „Gilt für“
allow_changes_for_worker = Bis dieser Hilfsagent fertig ist, erlauben: Ändern von { $file }
allow_changes_in_for_worker = Bis dieser Hilfsagent fertig ist, erlauben: Ändern von allem in { $folder }
allow_commands_in_for_worker = Bis dieser Hilfsagent fertig ist, erlauben: Ausführen von Befehlen in { $folder }
allow_commands_like_for_worker = Bis dieser Hilfsagent fertig ist, erlauben: Ausführen von Befehlen wie { $pattern }
allow_every_command_for_worker = Bis dieser Hilfsagent fertig ist, erlauben: Ausführen jedes Befehls
allow_once = Einmal erlauben
allow_reading_covered_for_worker = Bis dieser Hilfsagent fertig ist, erlauben: Lesen von allem unter „Gilt für“
allow_reading_for_worker = Bis dieser Hilfsagent fertig ist, erlauben: Lesen von { $file }
allow_reading_in_for_worker = Bis dieser Hilfsagent fertig ist, erlauben: Lesen von allem in { $folder }
allow_this_command_for_worker = Bis dieser Hilfsagent fertig ist, erlauben: Ausführen dieses Befehls
always_allow_changes = Immer erlauben: Ändern von { $file }
always_allow_changes_covered = Immer erlauben: Ändern von allem unter „Gilt für“
always_allow_changes_in = Immer erlauben: Ändern von allem in { $folder }
always_allow_changes_to_everything_in = Immer erlauben: Ändern von allem in { $folder }
always_allow_commands_in = Immer erlauben: Ausführen von Befehlen in { $folder }
always_allow_commands_like = Immer erlauben: Ausführen von Befehlen wie { $pattern }
always_allow_every_command = Immer erlauben: Ausführen jedes Befehls
always_allow_programs = Immer erlauben: diese Programme für dieses Projekt
always_allow_reading = Immer erlauben: Lesen von { $file }
always_allow_reading_covered = Immer erlauben: Lesen von allem unter „Gilt für“
always_allow_reading_everything_in = Immer erlauben: Lesen von allem in { $folder }
always_allow_reading_in = Immer erlauben: Lesen von allem in { $folder }
always_allow_this_command = Immer erlauben: Ausführen dieses Befehls
always_let_programs_run_outside = Immer erlauben: Ausführen dieser Programme außerhalb der Sandbox in diesem Projekt
changes_files = Dateien ändern
command = Befehl
command_not_read_in_full = „{ -agent-foundational-toolkit }“ konnte nicht jeden Teil dieses Befehls lesen. Der Befehl verwendet deshalb vielleicht Dateien, die hier nicht gezeigt werden.
covers = Gilt für
do_not_allow = Nicht erlauben
do_not_run = Nicht ausführen
everything = Alles
files_and_folders = Dateien und Ordner
folder = Ordner
folder_and_everything = { $folder } und alles darin
fonso_note = Notiz des Fonsos
fonso_permission = Berechtigung für einen Fonso
macos_permission = macOS-Berechtigung
paths = Dateien und Ordner
program_needs_folder = { $program } braucht die Berechtigung von macOS für den Zugriff auf { $folder }
reads_files = Dateien lesen
reason = Grund
run_once = Einmal ausführen
run_one_command_outside_sandbox = Einen Befehl außerhalb der Sandbox ausführen?
runs_command = Einen Befehl ausführen
runs_outside_sandbox = { $level ->
        [credentials] Läuft außerhalb der Sandbox „Nur Zugangsdaten“, mit vollem Zugriff auf deine Zugangsdaten und Dateien.
        [strict] Läuft außerhalb der Sandbox „Streng“, mit vollem Zugriff auf deine Zugangsdaten und Dateien.
       *[standard] Läuft außerhalb der Sandbox „Standard“, mit vollem Zugriff auf deine Zugangsdaten und Dateien.
    }
runs_outside_sandbox_level = { $level ->
        [credentials] Läuft außerhalb der Sandbox „Nur Zugangsdaten“, mit vollem Zugriff auf deine Zugangsdaten und Dateien.
        [strict] Läuft außerhalb der Sandbox „Streng“, mit vollem Zugriff auf deine Zugangsdaten und Dateien.
       *[standard] Läuft außerhalb der Sandbox „Standard“, mit vollem Zugriff auf deine Zugangsdaten und Dateien.
    }
session_permission = Berechtigung für einen Schnellchat
shell_command = Shell-Befehl
until_worker_ends_changes = Bis dieser Hilfsagent fertig ist, erlauben: Ändern von { $file }
until_worker_ends_changes_covered = Bis dieser Hilfsagent fertig ist, erlauben: Ändern von allem unter „Gilt für“
until_worker_ends_changes_to_everything_in = Bis dieser Hilfsagent fertig ist, erlauben: Ändern von allem in { $folder }
until_worker_ends_reading = Bis dieser Hilfsagent fertig ist, erlauben: Lesen von { $file }
until_worker_ends_reading_covered = Bis dieser Hilfsagent fertig ist, erlauben: Lesen von allem unter „Gilt für“
until_worker_ends_reading_everything_in = Bis dieser Hilfsagent fertig ist, erlauben: Lesen von allem in { $folder }
wants_to_change = { $who ->
        [named] { $asker ->
            [missing] Ein Fonso möchte ändern: { $path }
           *[other] { $asker } möchte ändern: { $path }
        }
        [session] Ein Schnellchat möchte ändern: { $path }
       *[unnamed] Ein Fonso möchte ändern: { $path }
    }
wants_to_change_in = { $who ->
        [named] { $asker ->
            [missing] { $count ->
                [one] Ein Fonso möchte { $count } Datei oder Ordner in { $folder } ändern
               *[other] Ein Fonso möchte { $count } Dateien oder Ordner in { $folder } ändern
            }
           *[other] { $count ->
                [one] { $asker } möchte { $count } Datei oder Ordner in { $folder } ändern
               *[other] { $asker } möchte { $count } Dateien oder Ordner in { $folder } ändern
            }
        }
        [session] { $count ->
            [one] Ein Schnellchat möchte { $count } Datei oder Ordner in { $folder } ändern
           *[other] Ein Schnellchat möchte { $count } Dateien oder Ordner in { $folder } ändern
        }
       *[unnamed] { $count ->
            [one] Ein Fonso möchte { $count } Datei oder Ordner in { $folder } ändern
           *[other] Ein Fonso möchte { $count } Dateien oder Ordner in { $folder } ändern
        }
    }
wants_to_change_these = { $who ->
        [named] { $asker ->
            [missing] { $count ->
                [one] Ein Fonso möchte { $count } Datei oder Ordner ändern: { $paths }
               *[other] Ein Fonso möchte { $count } Dateien oder Ordner ändern: { $paths }
            }
           *[other] { $count ->
                [one] { $asker } möchte { $count } Datei oder Ordner ändern: { $paths }
               *[other] { $asker } möchte { $count } Dateien oder Ordner ändern: { $paths }
            }
        }
        [session] { $count ->
            [one] Ein Schnellchat möchte { $count } Datei oder Ordner ändern: { $paths }
           *[other] Ein Schnellchat möchte { $count } Dateien oder Ordner ändern: { $paths }
        }
       *[unnamed] { $count ->
            [one] Ein Fonso möchte { $count } Datei oder Ordner ändern: { $paths }
           *[other] Ein Fonso möchte { $count } Dateien oder Ordner ändern: { $paths }
        }
    }
wants_to_change_unknown = { $who ->
        [named] { $asker ->
            [missing] Ein Fonso möchte eine Datei ändern, hat aber nicht gesagt, welche
           *[other] { $asker } möchte eine Datei ändern, hat aber nicht gesagt, welche
        }
        [session] Ein Schnellchat möchte eine Datei ändern, hat aber nicht gesagt, welche
       *[unnamed] Ein Fonso möchte eine Datei ändern, hat aber nicht gesagt, welche
    }
wants_to_change_unnamed_file = { $who ->
        [named] { $asker ->
            [missing] Ein Fonso möchte eine Datei ändern, hat aber nicht gesagt, welche. Erlaube das nur, wenn du damit gerechnet hast.
           *[other] { $asker } möchte eine Datei ändern, hat aber nicht gesagt, welche. Erlaube das nur, wenn du damit gerechnet hast.
        }
        [session] Ein Schnellchat möchte eine Datei ändern, hat aber nicht gesagt, welche. Erlaube das nur, wenn du damit gerechnet hast.
       *[unnamed] Ein Fonso möchte eine Datei ändern, hat aber nicht gesagt, welche. Erlaube das nur, wenn du damit gerechnet hast.
    }
wants_to_read = { $who ->
        [named] { $asker ->
            [missing] Ein Fonso möchte lesen: { $path }
           *[other] { $asker } möchte lesen: { $path }
        }
        [session] Ein Schnellchat möchte lesen: { $path }
       *[unnamed] Ein Fonso möchte lesen: { $path }
    }
wants_to_read_in = { $who ->
        [named] { $asker ->
            [missing] { $count ->
                [one] Ein Fonso möchte { $count } Datei oder Ordner in { $folder } lesen
               *[other] Ein Fonso möchte { $count } Dateien oder Ordner in { $folder } lesen
            }
           *[other] { $count ->
                [one] { $asker } möchte { $count } Datei oder Ordner in { $folder } lesen
               *[other] { $asker } möchte { $count } Dateien oder Ordner in { $folder } lesen
            }
        }
        [session] { $count ->
            [one] Ein Schnellchat möchte { $count } Datei oder Ordner in { $folder } lesen
           *[other] Ein Schnellchat möchte { $count } Dateien oder Ordner in { $folder } lesen
        }
       *[unnamed] { $count ->
            [one] Ein Fonso möchte { $count } Datei oder Ordner in { $folder } lesen
           *[other] Ein Fonso möchte { $count } Dateien oder Ordner in { $folder } lesen
        }
    }
wants_to_read_these = { $who ->
        [named] { $asker ->
            [missing] { $count ->
                [one] Ein Fonso möchte { $count } Datei oder Ordner lesen: { $paths }
               *[other] Ein Fonso möchte { $count } Dateien oder Ordner lesen: { $paths }
            }
           *[other] { $count ->
                [one] { $asker } möchte { $count } Datei oder Ordner lesen: { $paths }
               *[other] { $asker } möchte { $count } Dateien oder Ordner lesen: { $paths }
            }
        }
        [session] { $count ->
            [one] Ein Schnellchat möchte { $count } Datei oder Ordner lesen: { $paths }
           *[other] Ein Schnellchat möchte { $count } Dateien oder Ordner lesen: { $paths }
        }
       *[unnamed] { $count ->
            [one] Ein Fonso möchte { $count } Datei oder Ordner lesen: { $paths }
           *[other] Ein Fonso möchte { $count } Dateien oder Ordner lesen: { $paths }
        }
    }
wants_to_read_unknown = { $who ->
        [named] { $asker ->
            [missing] Ein Fonso möchte eine Datei lesen, hat aber nicht gesagt, welche
           *[other] { $asker } möchte eine Datei lesen, hat aber nicht gesagt, welche
        }
        [session] Ein Schnellchat möchte eine Datei lesen, hat aber nicht gesagt, welche
       *[unnamed] Ein Fonso möchte eine Datei lesen, hat aber nicht gesagt, welche
    }
wants_to_read_unnamed_file = { $who ->
        [named] { $asker ->
            [missing] Ein Fonso möchte eine Datei lesen, hat aber nicht gesagt, welche. Erlaube das nur, wenn du damit gerechnet hast.
           *[other] { $asker } möchte eine Datei lesen, hat aber nicht gesagt, welche. Erlaube das nur, wenn du damit gerechnet hast.
        }
        [session] Ein Schnellchat möchte eine Datei lesen, hat aber nicht gesagt, welche. Erlaube das nur, wenn du damit gerechnet hast.
       *[unnamed] Ein Fonso möchte eine Datei lesen, hat aber nicht gesagt, welche. Erlaube das nur, wenn du damit gerechnet hast.
    }
wants_to_run = { $who ->
        [named] { $asker ->
            [missing] Ein Fonso möchte ausführen: { $command }
           *[other] { $asker } möchte ausführen: { $command }
        }
        [session] Ein Schnellchat möchte ausführen: { $command }
       *[unnamed] Ein Fonso möchte ausführen: { $command }
    }
worker_permission = Berechtigung für einen Hilfsagenten
