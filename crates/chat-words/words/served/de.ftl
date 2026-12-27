check_command_did = { $count ->
    [one] { $count } Befehl geprüft
   *[other] { $count } Befehle geprüft
}
check_command_now = { $thing ->
    [missing] Prüft einen Befehl
   *[other] Prüft { $thing }
}
list_folder_did = { $count } Ordner aufgelistet
list_folder_now = { $thing ->
    [missing] Liest einen Ordner
   *[other] Liest { $thing }
}
read_file_did = { $count ->
    [one] { $count } Datei gelesen
   *[other] { $count } Dateien gelesen
}
read_file_now = { $thing ->
    [missing] Liest eine Datei
   *[other] Liest { $thing }
}
read_issue_did = { $count ->
    [one] { $count } Issue gelesen
   *[other] { $count } Issues gelesen
}
read_issue_now = { $thing ->
    [missing] Liest ein Issue
   *[other] Liest { $thing }
}
read_pull_request_did = { $count ->
    [one] { $count } Pull Request gelesen
   *[other] { $count } Pull Requests gelesen
}
read_pull_request_now = { $thing ->
    [missing] Liest einen Pull Request
   *[other] Liest { $thing }
}
search_did = { $count ->
    [one] Gesucht
   *[other] { $count }-mal gesucht
}
search_now = { $thing ->
    [missing] Führt eine Suche aus
   *[other] Sucht nach { $thing }
}
stop_command_did = { $count ->
    [one] { $count } Befehl gestoppt
   *[other] { $count } Befehle gestoppt
}
stop_command_now = { $thing ->
    [missing] Stoppt einen Befehl
   *[other] Stoppt { $thing }
}
try_read_file_did = { $count ->
    [one] Lesen von { $count } Datei versucht
   *[other] Lesen von { $count } Dateien versucht
}
try_read_file_now = { $thing ->
    [missing] Liest eine Datei
   *[other] Liest { $thing }
}
try_stop_command_did = { $count ->
    [one] Stoppen von { $count } Befehl versucht
   *[other] Stoppen von { $count } Befehlen versucht
}
try_stop_command_now = { $thing ->
    [missing] Stoppt einen Befehl
   *[other] Stoppt { $thing }
}
wait_command_did = { $count ->
    [one] Auf { $count } Befehl gewartet
   *[other] Auf { $count } Befehle gewartet
}
wait_command_now = { $thing ->
    [missing] Wartet auf einen Befehl
   *[other] Wartet auf { $thing }
}
change_automation_did = { $count ->
    [one] { $count } Automatisierung geändert
   *[other] { $count } Automatisierungen geändert
}
change_automation_now = { $thing ->
    [missing] Ändert eine Automatisierung
   *[other] Ändert { $thing }
}
check_automation_did = { $count ->
    [one] Automatisierungen geprüft
   *[other] Automatisierungen { $count }-mal geprüft
}
check_automation_now = { $thing ->
    [missing] Prüft Automatisierungen
   *[other] Prüft Automatisierungen: { $thing }
}
preview_automation_did = { $count ->
    [one] Vorschau für { $count } Automatisierung erstellt
   *[other] Vorschau für { $count } Automatisierungen erstellt
}
preview_automation_now = { $thing ->
    [missing] Erstellt eine Vorschau
   *[other] Erstellt eine Vorschau von { $thing }
}
run_program_did = { $count ->
    [one] { $count } Programm ausgeführt
   *[other] { $count } Programme ausgeführt
}
run_program_now = { $thing ->
    [missing] Führt ein Programm aus
   *[other] Führt { $thing } aus
}
read_result_did = { $count ->
    [one] { $count } Ergebnisteil gelesen
   *[other] { $count } Ergebnisteile gelesen
}
read_result_now = { $thing ->
    [missing] Liest einen weiteren Teil eines Programmergebnisses
   *[other] Liest in { $thing } weiter
}
search_code_did = { $count ->
    [one] Im Code gesucht
   *[other] { $count }-mal im Code gesucht
}
search_code_now = { $thing ->
    [missing] Sucht im Code
   *[other] Sucht im Code nach { $thing }
}
search_web_did = { $count ->
    [one] Im Web gesucht
   *[other] { $count }-mal im Web gesucht
}
search_web_now = { $thing ->
    [missing] Sucht im Web
   *[other] Sucht im Web nach { $thing }
}
