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
always_let_programs_run_outside = Immer erlauben, dass diese Programme in diesem Projekt außerhalb der Sandbox laufen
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

all_settings = „{ $module }“: alle Einstellungen
also_in_worktrees = Auch in den Arbeitskopien des Projekts
always_programs = Immer erlaubte Programme
answer_allowed = Erlaubt
answer_always = Immer erlaubt
answer_deleted = Gelöscht
answer_for_a_day = Für einen Tag erlaubt
answer_for_an_hour = Für eine Stunde erlaubt
answer_for_this_run = Für diesen Durchlauf erlaubt
answer_for_this_task = Für diese Aufgabe erlaubt
answer_for_this_worker = Erlaubt, bis dieser Hilfsagent fertig ist
answer_in_part = Teilweise erlaubt
answer_not_allowed = Nicht erlaubt
answer_once = Einmal erlaubt
automation_version = Version { $version } auf { $computer }
back_to_version = Zurück auf Version
can_change = Kann ändern: { $what }
can_change_label = Kann ändern
can_read = Kann lesen: { $what }
can_read_label = Kann lesen
can_send = Kann senden: { $what }
can_send_label = Kann senden
computers = Computer
covers_fonso_only = Gilt nur für diesen Fonso, nicht für seine Hilfsagenten
covers_workers = Gilt für den Fonso und alle seine Hilfsagenten
for_a_day = Für einen Tag
for_an_hour = Für eine Stunde
history_change_files = { $count ->
    [one] { $count } Datei oder Ordner ändern
   *[other] { $count } Dateien oder Ordner ändern
}
history_change_files_in = { $count ->
    [one] { $count } Datei oder Ordner in { $folder } ändern
   *[other] { $count } Dateien oder Ordner in { $folder } ändern
}
history_change_path = Ändern: { $path }
history_change_service_settings = Einstellungen des CortexKit-Dienstes ändern
history_change_settings = Einstellungen von „{ $module }“ ändern
history_change_settings_of_several = Einstellungen von { $modules } ändern
history_change_unnamed_file = Eine Datei ändern
history_deleted = Verlauf gelöscht
history_give_program_more_access = Dem Programm „{ $program }“ mehr Zugriff auf den Tresor geben
history_install_automation = Die Automatisierung „{ $automation }“ installieren
history_install_package = { $package } v{ $version } installieren
history_let_program_use_vault = Das neue Programm „{ $program }“ den Tresor verwenden lassen
history_permission = { $place ->
        [none] { $is ->
                [secret] Geheimnis „{ $subject }“
               *[named] { $subject }
            }
        [to] { $is ->
                [secret] Geheimnis „{ $subject }“
               *[named] { $subject }
            } { $resource ->
                [missing] (an einen einzigen Empfänger)
               *[other] (an { $resource })
            }
        [on] { $is ->
                [secret] Geheimnis „{ $subject }“
               *[named] { $subject }
            } { $resource ->
                [missing] (auf einer einzigen Website)
               *[other] (auf { $resource })
            }
       *[in] { $is ->
                [secret] Geheimnis „{ $subject }“
               *[named] { $subject }
            } { $resource ->
                [missing] (an einem einzigen Ort)
               *[other] ({ $resource })
            }
    }{ $what ->
        [nothing] .
        [named] : { $named }.
        [read] : lesen.
        [change] : ändern.
        [send] : senden.
        [read_change] : lesen und ändern.
        [read_send] : lesen und senden.
        [change_send] : ändern und senden.
        [all_three] : lesen, ändern und senden.
        [sent_only_to] { $places ->
                [missing] : geht nur an bestimmte Empfänger.
               *[other] : geht nur an { $places }.
            }
        [sign_in_to] { $places ->
                [missing] : zum Anmelden bei bestimmten Websites.
               *[other] : zum Anmelden bei { $places }.
            }
       *[sudo_on] { $sudo_computer ->
                [missing] : für sudo auf einem Computer.
                [unnamed] : für sudo auf einem Computer.
               *[other] : für sudo auf { $sudo_computer }.
            }
    } { $holder ->
        [fonso] { $who ->
                [missing] Für einen Fonso
               *[other] Für { $who }
            }, { $computers ->
                [1] { $computer ->
                        [missing] auf einem Computer
                        [unnamed] auf einem Computer
                       *[other] auf { $computer }
                    }
               *[other] auf { $computers } Computern
            }
        [fonso_and_workers] { $who ->
                [missing] Für einen Fonso mit allen eigenen Hilfsagenten
               *[other] Für { $who } mit allen eigenen Hilfsagenten
            }, { $computers ->
                [1] { $computer ->
                        [missing] auf einem Computer
                        [unnamed] auf einem Computer
                       *[other] auf { $computer }
                    }
               *[other] auf { $computers } Computern
            }
        [project] { $who ->
                [missing] Für ein Projekt
               *[other] Für das Projekt „{ $who }“
            }, { $computers ->
                [1] { $computer ->
                        [missing] auf einem Computer
                        [unnamed] auf einem Computer
                       *[other] auf { $computer }
                    }
               *[other] auf { $computers } Computern
            }
        [package] { $who ->
                [missing] Für ein Paket
               *[other] Für das Paket „{ $who }“
            }, { $computers ->
                [1] { $computer ->
                        [missing] auf einem Computer
                        [unnamed] auf einem Computer
                       *[other] auf { $computer }
                    }
               *[other] auf { $computers } Computern
            }
        [automation] { $who ->
                [missing] Für eine Automatisierung
               *[other] Für die Automatisierung „{ $who }“
            }, { $computers ->
                [1] { $computer ->
                        [missing] auf einem Computer
                        [unnamed] auf einem Computer
                       *[other] auf { $computer }
                    }
               *[other] auf { $computers } Computern
            }
       *[computer] { $computers ->
                [1] { $computer ->
                        [missing] Für einen ganzen Computer
                        [unnamed] Für einen ganzen Computer
                       *[other] Für den ganzen Computer { $computer }
                    }
               *[other] Für { $computers } ganze Computer
            }
    }.
history_permissions = { $fonsos ->
        [missing] { $automations ->
            [missing] { $count ->
                [one] { $count } Berechtigung
               *[other] { $count } Berechtigungen
            }, { $computers ->
                [1] { $computer ->
                        [missing] auf einem Computer
                        [unnamed] auf einem Computer
                       *[other] auf { $computer }
                    }
               *[other] auf { $computers } Computern
            }
           *[other] { $count ->
                [one] { $count } Berechtigung
               *[other] { $count } Berechtigungen
            } für { $automations ->
                [one] { $automations } Automatisierung
               *[other] { $automations } Automatisierungen
            }, { $computers ->
                [1] { $computer ->
                        [missing] auf einem Computer
                        [unnamed] auf einem Computer
                       *[other] auf { $computer }
                    }
               *[other] auf { $computers } Computern
            }
        }
       *[other] { $automations ->
            [missing] { $count ->
                [one] { $count } Berechtigung
               *[other] { $count } Berechtigungen
            } für { $fonsos ->
                [one] { $fonsos } Fonso
               *[other] { $fonsos } Fonsos
            }, { $computers ->
                [1] { $computer ->
                        [missing] auf einem Computer
                        [unnamed] auf einem Computer
                       *[other] auf { $computer }
                    }
               *[other] auf { $computers } Computern
            }
           *[other] { $count ->
                [one] { $count } Berechtigung
               *[other] { $count } Berechtigungen
            } für { $fonsos ->
                [one] { $fonsos } Fonso
               *[other] { $fonsos } Fonsos
            } und { $automations ->
                [one] { $automations } Automatisierung
               *[other] { $automations } Automatisierungen
            }, { $computers ->
                [1] { $computer ->
                        [missing] auf einem Computer
                        [unnamed] auf einem Computer
                       *[other] auf { $computer }
                    }
               *[other] auf { $computers } Computern
            }
        }
    }
history_read_files = { $count ->
    [one] { $count } Datei oder Ordner lesen
   *[other] { $count } Dateien oder Ordner lesen
}
history_read_files_in = { $count ->
    [one] { $count } Datei oder Ordner in { $folder } lesen
   *[other] { $count } Dateien oder Ordner in { $folder } lesen
}
history_read_path = Lesen: { $path }
history_read_unnamed_file = Eine Datei lesen
history_recovery_file = Wiederherstellungsdatei mit Passkey für { $computer } erstellen
history_run_command = Ausführen: { $command }
history_run_command_more = Ausführen: { $command }…
history_run_outside_sandbox = Einen Befehl außerhalb der Sandbox ausführen
history_sign_in_with = Mit „{ $secret }“ anmelden bei { $places }
history_use_secret = „{ $secret }“ verwenden für { $places }
history_use_secret_for_ssh = „{ $secret }“ verwenden für SSH zu { $user }@{ $host }
history_use_secret_for_sudo = „{ $secret }“ verwenden für sudo
history_use_secrets = { $count ->
        [one] { $count } gespeichertes Geheimnis verwenden
       *[other] { $count } gespeicherte Geheimnisse verwenden
    }
holder_computer = { $computer ->
    [missing] Dieser Computer
    [unnamed] Jener Computer
   *[other] { $computer }
}
how_long = Wie lange
may_read_category = Jedes Geheimnis in „{ $category }“ lesen
may_read_entry = „{ $entry }“ lesen
may_see_category = Sehen, welche Geheimnisse in „{ $category }“ sind, ohne sie zu lesen
may_see_entry = Sehen, dass es „{ $entry }“ gibt, ohne es zu lesen
module_declares = { $module ->
        [missing] Was der Teil nach eigenen Angaben braucht
       *[other] „{ $module }“: was dieser Teil nach eigenen Angaben braucht
    }
named_in = { $subject } ({ $resource })
named_on = { $subject } (auf { $resource })
named_secret = Geheimnis „{ $secret }“
named_to = { $subject } (an { $resource })
new_program = Neues Programm
once = Einmal
program = „{ $module }“: Programm { $program }
program_changed = „{ $module }“: Das Programm dieses Teils hat sich geändert
project = Projekt
reviewed_program = { $module ->
    [missing] Das genehmigte Programm
   *[other] „{ $module }“: das genehmigte Programm
}
safety_level = Sicherheitsstufe
sent_to = Geht nur an { $places }
service_settings = { $module ->
        [missing] Der CortexKit-Dienst
       *[other] „{ $module }“: der CortexKit-Dienst
    }
setting = Einstellung
setting_name = { $project ->
        [missing] „{ $module }“: { $setting }
       *[other] „{ $module }“: { $setting } (Projekt „{ $project }“)
    }
settings_file = Einstellungsdatei
settings_file_accepted = { $file } in { $folder } so akzeptieren, wie die Datei damals war
settings_file_changes = { $file } in { $folder } ändern
settings_file_deletion_accepted = Akzeptieren, dass { $file } in { $folder } gelöscht wurde
settings_file_only = { $module ->
        [missing] Einstellungsdatei geändert, aber keine Einstellung
       *[other] „{ $module }“: Einstellungsdatei geändert, aber keine Einstellung
    }
sign_in_with_this_login = Mit diesem Login anmelden
until_revoked = Bis du sie widerrufst
used_by_ssh_for = Wird von SSH für { $user }@{ $host }:{ $port } verwendet
used_by_sudo_on = Wird von sudo auf { $computer } verwendet

# A program receives a saved password. Only the name of the password is shown.
arguments = Argumente
history_use_secret_for_program = „{ $secret }“ für { $program } verwenden
no_arguments = keine
program_file = Tatsächliche Programmdatei
program_path = Programm
used_by_program_on = Wird von { $program } auf { $computer } verwendet
warning = Warnung
what_for = Wofür
a_permission_in = eine Berechtigung in „{ $module }“
about = Betrifft
all_computers = Alle Computer
and_more = und { $count } weitere
answer_allowed_again = Wieder erlaubt
answer_removed = Entfernt
answer_revoked = Widerrufen
by_ability_off = Ausschalten der Fähigkeit
by_ability_reduced = Verkleinern der Auswahl für die Fähigkeit
by_command_line = Verwenden der Befehlszeile
history_allowed = Erlaubt
history_denial_given = Ein „Nicht erlauben“ festgelegt
allowed_with = Erlaubt durch
set_with = Festgelegt durch
counts_on = Gilt auf
by_plugin_on = Einschalten des Plugins
by_server_added = Hinzufügen des Tool-Servers
by_rule_added = Hinzufügen der Regel
by_ability_on = Einschalten der Fähigkeit
by_ability_widened = Erweitern der Auswahl für die Fähigkeit
by_ability_changed = Ändern der Auswahl für Fähigkeiten
by_command = Ein Befehl (wer ihn ausgeführt hat, ist nicht bekannt)
by_plugin_off = Ausschalten des Plugins
by_plugin_only_read = Auswählen von „Nur lesen“
by_plugin_read_and_write = Auswählen von „Lesen und schreiben“
by_server = Entfernen des Tool-Servers
by_server_change = Akzeptieren einer Änderung am Tool-Server
do_not_allow_rule = Nicht erlauben
every_fonso = Jeder Fonso
everyone_in = Alle in „{ $project }“
history_denial_removed = Ein „Nicht erlauben“ entfernt
history_denials_lifted = { $count ->
    [1] Ein „Nicht erlauben“ auf allen Computern zurückgenommen
   *[other] { $count } Regeln „Nicht erlauben“ auf allen Computern zurückgenommen
}
history_revoked = Widerrufen
kept_by = Gespeichert bei
module_name = { $module }
no_longer_counts = Gilt nicht mehr
permission = Berechtigung
removed_on = Entfernt auf
removed_with = Entfernt durch
revoke_only_here = { $computer ->
    [here] Das gilt vielleicht auch auf deinen anderen Computern. Diese Version von CortexKit kann es nur auf diesem Computer widerrufen.
    [unnamed] Das gilt vielleicht auch auf deinen anderen Computern. Die Version von CortexKit auf jenem Computer kann es nur dort widerrufen.
   *[other] Das gilt vielleicht auch auf deinen anderen Computern. Die Version von CortexKit auf { $computer } kann es nur dort widerrufen.
}
revoked_on = Widerrufen auf
revoked_with = Widerrufen durch
stopped_by_a_denial = Hat gerade keine Wirkung: Ein „Nicht erlauben“ verhindert das.
this_computer = { $computer ->
    [here] Dieser Computer
    [unnamed] Jener Computer
   *[other] { $computer }
}
you = Du

recovery_transfer = Wiederherstellungsschlüssel für einen anderen Computer
give_recovery_key_question = Den Wiederherstellungsschlüssel von { $sender } an { $receiver } weitergeben?
recovery_transfer_from = Von
recovery_transfer_to = An
computer_with_id = { $computer } ({ $id })
recovery_transfer_opens = Was der Schlüssel öffnet
recovery_key_opens = Jede Cloud-Sicherung oder Kopie eines Tresors, die dieser Schlüssel schützt, einschließlich der darin enthaltenen Schlüssel, die nur auf einem Computer gespeichert sind.
recovery_transfer_later = Später
recovery_key_stays = Auch wenn du { $receiver } entfernst, kannst du den Schlüssel nicht zurückholen
give_recovery_key = Wiederherstellungsschlüssel weitergeben
decline = Ablehnen
