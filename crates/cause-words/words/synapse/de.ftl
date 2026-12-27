busy = „{ -local-ai-engine }“ hat gerade zu viel zu tun.
    .help = Versuch es gleich noch einmal.
could_not_start = „{ -local-ai-engine }“ kann nicht starten.
    .help = Es wird automatisch noch einmal versucht. Falls das nicht hilft, lass { -cortexkit } sich selbst prüfen.
data_from_newer_version = Eine neuere Version von „{ -local-ai-engine }“ hat die Daten schon verändert. Die installierte Version kann deshalb nicht starten.
    .help = Aktualisiere { -cortexkit }.
data_in_use = „{ -local-ai-engine }“ kann nicht starten, weil ein anderes Programm die Daten verwendet.
    .help = Es wird automatisch noch einmal versucht. Falls das so bleibt, starte den Computer neu.
data_replaced = Die Datenbank von „{ -local-ai-engine }“ war beschädigt und wurde ersetzt.
    .help = Deine heruntergeladenen Modelle wurden wiedergefunden. Was gerade noch lief, zum Beispiel ein Download, musst du neu starten. Falls das noch einmal passiert, lass das Laufwerk prüfen.
data_unusable = „{ -local-ai-engine }“ kann nicht starten, weil die Datenbank nicht verwendet werden kann.
    .help = Prüfe, ob dein Benutzerkonto die Dateien von { -cortexkit } ändern darf und ob das Laufwerk funktioniert. Es wird automatisch noch einmal versucht.
disk_full = „{ -local-ai-engine }“ kann nicht starten, weil kein Speicherplatz mehr frei ist.
    .help = Schaff etwas Platz. Danach startet „{ -local-ai-engine }“ automatisch.
download_certificate_refused = { $computer ->
        [here] Dieser Computer vertraut dem Zertifikat nicht, das beim Herunterladen von { $model } zurückkam.
        [unnamed] Der Computer vertraut dem Zertifikat nicht, das beim Herunterladen von { $model } zurückkam.
       *[other] { $computer } vertraut dem Zertifikat nicht, das beim Herunterladen von { $model } zurückkam.
    }
    .help = In Firmennetzwerken kommt das vor. Frag die Person, die dein Netzwerk verwaltet, oder lade das Modell in einem anderen Netzwerk herunter.
download_damaged = Eine Datei von { $model } ist beschädigt angekommen und wurde gelöscht.
    .help = Starte den Download noch einmal. Was vollständig angekommen ist, bleibt erhalten.
download_interrupted = Der Download von { $model } wurde abgebrochen, weil „{ -local-ai-engine }“ neu gestartet wurde.
    .help = Starte ihn noch einmal. Er macht dort weiter, wo er aufgehört hat.
download_lost_connection = Der Download von { $model } wurde gestoppt, weil die Internetverbindung immer wieder abbrach.
    .help = Starte ihn noch einmal, wenn die Verbindung besser ist. Er macht dort weiter, wo er aufgehört hat.
download_refused = { $status ->
        [missing] Die Website, die { $model } anbietet, hat den Download abgelehnt.
       *[other] Die Website, die { $model } anbietet, hat den Download abgelehnt ({ $status }).
    }
    .help = Versuch es später noch einmal. Der Download macht dort weiter, wo er aufgehört hat.
engine_part_missing = { $computer ->
        [here] Auf diesem Computer fehlt ein Teil von „{ -local-ai-engine }“, deshalb laufen einige oder alle Modelle nicht.
        [unnamed] Auf dem Computer fehlt ein Teil von „{ -local-ai-engine }“, deshalb laufen einige oder alle Modelle nicht.
       *[other] Auf { $computer } fehlt ein Teil von „{ -local-ai-engine }“, deshalb laufen einige oder alle Modelle nicht.
    }
    .help = Lass { -cortexkit } den fehlenden Teil installieren.
gpu_check_failed = Der Grafiktreiber hat nicht geantwortet, deshalb kann „{ -local-ai-engine }“ die Grafikkarte nicht verwenden.
    .help = Starte den Computer neu. Falls es noch einmal passiert, aktualisiere den Grafiktreiber.
gpu_driver_old = Der NVIDIA-Treiber ist zu alt für „{ -local-ai-engine }“.
    .help = Aktualisiere ihn auf Version { $needed } oder neuer.
gpu_restart_needed = Der NVIDIA-Treiber wurde aktualisiert, aber der Computer seitdem nicht neu gestartet.
    .help = Starte den Computer neu.
memory_full = { $model ->
        [missing] { $memory ->
                [missing] Für das Modell ist gerade kein Arbeitsspeicher frei.
                [graphics] Auf der Grafikkarte ist gerade kein Platz für das Modell.
                [computer] { $computer ->
                        [here] Auf diesem Computer ist gerade kein Arbeitsspeicher für das Modell frei.
                        [unnamed] Auf dem Computer ist gerade kein Arbeitsspeicher für das Modell frei.
                       *[other] Auf { $computer } ist gerade kein Arbeitsspeicher für das Modell frei.
                    }
               *[other] Für das Modell ist gerade kein Arbeitsspeicher frei.
            }
       *[other] { $memory ->
                [missing] Für { $model } ist gerade kein Arbeitsspeicher frei.
                [graphics] Auf der Grafikkarte ist gerade kein Platz für { $model }.
                [computer] { $computer ->
                        [here] Auf diesem Computer ist gerade kein Arbeitsspeicher für { $model } frei.
                        [unnamed] Auf dem Computer ist gerade kein Arbeitsspeicher für { $model } frei.
                       *[other] Auf { $computer } ist gerade kein Arbeitsspeicher für { $model } frei.
                    }
               *[other] Für { $model } ist gerade kein Arbeitsspeicher frei.
            }
    }
    .help = Schließ ein Programm, das viel Arbeitsspeicher braucht, zum Beispiel ein Spiel, und versuch es noch einmal.
model_check_failed = { $computer ->
        [here] { $model } hat bei einem Test auf diesem Computer falsche Ergebnisse geliefert und wird deshalb hier nicht verwendet.
        [unnamed] { $model } hat bei einem Test auf dem Computer falsche Ergebnisse geliefert und wird deshalb dort nicht verwendet.
       *[other] { $model } hat bei einem Test auf { $computer } falsche Ergebnisse geliefert und wird deshalb dort nicht verwendet.
    }
    .help = Entferne das Modell und lade es neu herunter. Falls das nicht hilft, wähle ein anderes.
model_downloading = { $model } wird noch heruntergeladen.
model_getting_ready = { $model ->
        [missing] Das Modell wird noch vorbereitet.
       *[other] { $model } wird noch vorbereitet.
    }
    .help = { $left ->
        [missing] Versuch es gleich noch einmal.
       *[other] Das dauert noch etwa { $left }. Versuch es dann noch einmal.
    }
model_in_use = { $model } wird gerade verwendet.
    .help = Versuch es noch einmal, wenn die Arbeit damit fertig ist.
model_not_downloaded = { $computer ->
        [here] { $model } ist noch nicht auf diesem Computer.
        [unnamed] { $model } ist noch nicht auf dem Computer.
       *[other] { $model } ist noch nicht auf { $computer }.
    }
    .help = Lade das Modell zuerst herunter.
model_paused = Die Modelle auf der Neural Engine sind bis { $until } pausiert.
    .help = Die Pause endet automatisch.
model_resting = { $model ->
        [missing] Das Modell ist zweimal hintereinander abgestürzt und macht jetzt eine Pause.
       *[other] { $model } ist zweimal hintereinander abgestürzt und macht jetzt eine Pause.
    }
    .help = { $until ->
        [missing] Nach zehn Minuten kannst du es wieder verwenden.
       *[other] Ab { $until } kannst du es wieder verwenden.
    }
model_too_big = { $memory ->
        [missing] { $model } braucht mehr Arbeitsspeicher, als vorhanden ist.
        [graphics] { $model } braucht mehr Speicher, als die Grafikkarte hat.
        [computer] { $computer ->
                [here] { $model } braucht mehr Arbeitsspeicher, als dieser Computer hat.
                [unnamed] { $model } braucht mehr Arbeitsspeicher, als der Computer hat.
               *[other] { $model } braucht mehr Arbeitsspeicher, als { $computer } hat.
            }
       *[other] { $model } braucht mehr Arbeitsspeicher, als vorhanden ist.
    }
    .help = Wähle ein kleineres Modell.
model_unknown = „{ -local-ai-engine }“ kennt kein Modell namens { $asked_for }.
    .help = Wähle ein anderes.
models_folder_unusable = „{ -local-ai-engine }“ kann nicht starten, weil der Ordner mit den Modellen nicht verwendet werden kann.
    .help = Prüfe, ob das Laufwerk angeschlossen ist und ob dein Benutzerkonto den Ordner ändern darf. Es wird automatisch noch einmal versucht.
no_model_for_task = { $task ->
        [ranking] { $computer ->
                [here] Auf diesem Computer gibt es noch kein Modell, das Suchergebnisse sortiert.
                [unnamed] Auf dem Computer gibt es noch kein Modell, das Suchergebnisse sortiert.
               *[other] Auf { $computer } gibt es noch kein Modell, das Suchergebnisse sortiert.
            }
        [search] { $computer ->
                [here] Auf diesem Computer gibt es noch kein Modell für die Suche nach Bedeutung.
                [unnamed] Auf dem Computer gibt es noch kein Modell für die Suche nach Bedeutung.
               *[other] Auf { $computer } gibt es noch kein Modell für die Suche nach Bedeutung.
            }
       *[other] { $computer ->
                [here] Auf diesem Computer gibt es dafür noch kein Modell.
                [unnamed] Auf dem Computer gibt es dafür noch kein Modell.
               *[other] Auf { $computer } gibt es dafür noch kein Modell.
            }
    }
    .help = Lade zuerst eines herunter.
no_room_for_model = Für { $model } ist nicht genug Speicherplatz frei.
    .help = { $needed ->
        [missing] Schaff etwas Platz und versuch es noch einmal.
       *[other] { $free ->
                [missing] Nötig sind { $needed }. Schaff etwas Platz und versuch es noch einmal.
               *[other] Nötig sind { $needed }, frei sind { $free }. Schaff etwas Platz und versuch es noch einmal.
            }
    }
no_usable_gpu = { $computer ->
        [here] Dieser Computer hat keine Grafikkarte, die „{ -local-ai-engine }“ verwenden kann.
        [unnamed] Der Computer hat keine Grafikkarte, die „{ -local-ai-engine }“ verwenden kann.
       *[other] { $computer } hat keine Grafikkarte, die „{ -local-ai-engine }“ verwenden kann.
    }
    .help = Hat der betroffene Computer eine Grafikkarte von NVIDIA, AMD oder Intel, installiere ihren neuesten Treiber. Sonst wähle ein Online-Modell.
recordings_folder_unusable = „{ -local-ai-engine }“ kann nicht starten, weil der Ordner für Aufnahmen nicht verwendet werden kann.
    .help = Prüfe, ob dein Benutzerkonto die Dateien von { -cortexkit } ändern darf und ob das Laufwerk funktioniert. Es wird automatisch noch einmal versucht.
text_too_long = Dieser Text ist zu lang für das Modell.
    .help = Nimm einen kürzeren.
took_too_long = „{ -local-ai-engine }“ hat nicht rechtzeitig geantwortet.
    .help = Versuch es noch einmal. Es geht schneller, wenn der Computer weniger zu tun hat.
work_crashed = Das Modell ist dabei abgestürzt.
    .help = Versuch es noch einmal. Falls es jedes Mal passiert, liegt es an diesem Text oder dieser Aufnahme.
work_interrupted = „{ -local-ai-engine }“ wurde neu gestartet, bevor das fertig war.
    .help = Starte es noch einmal.
