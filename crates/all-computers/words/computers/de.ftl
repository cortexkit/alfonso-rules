healthy = Alles in Ordnung
need_attention = { $count ->
    [one] { NUMBER($count) } braucht Aufmerksamkeit
   *[other] { NUMBER($count) } brauchen Aufmerksamkeit
}
off_as_of = Offline seit { $at }
off = Offline
too_old = CortexKit ist zu alt, um hier seine Teile zu zeigen.
refused = Die Teile sind für dieses Gerät nicht freigegeben.
with = Mit { $parts }
missing = –
version_unknown = Unbekannt
unnamed_computer = Unbenannter Computer

parts_need_attention = { $count ->
    [one] { NUMBER($count) } Teil braucht Aufmerksamkeit
   *[other] { NUMBER($count) } Teile brauchen Aufmerksamkeit
}
older_than_on = { $computer ->
    [unnamed] { $count ->
        [one] { NUMBER($count) } Teil älter als auf einem anderen Computer
       *[other] { NUMBER($count) } Teile älter als auf einem anderen Computer
    }
   *[other] { $count ->
        [one] { NUMBER($count) } Teil älter als auf { $computer }
       *[other] { NUMBER($count) } Teile älter als auf { $computer }
    }
}
older_than_on_others = { $count ->
    [one] { NUMBER($count) } Teil älter als auf deinen anderen Computern
   *[other] { NUMBER($count) } Teile älter als auf deinen anderen Computern
}
version_and_newest = { $version }, neueste Version: { $newest }
not_running = Läuft nicht.

from_to = { $from } → { $to }
only_to = { $to }
others_first = { $computer ->
    [unnamed] Ein unbenannter Computer hat { $version }
   *[other] { $computer } hat { $version }
}
others_next = { $computer ->
    [unnamed] { $before }, ein unbenannter Computer { $version }
   *[other] { $before }, { $computer } { $version }
}
others_end = { $before }.
comes_with = Erscheint mit { $part }.
older_notes_missing = Ältere Versionshinweise sind nicht verfügbar.
updates = { $count ->
    [one] { NUMBER($count) } Update
   *[other] { NUMBER($count) } Updates
}
up_to_date = Aktuell
off_updates = { $count ->
    [one] Offline. Zuletzt { NUMBER($count) } Update verfügbar
   *[other] Offline. Zuletzt { NUMBER($count) } Updates verfügbar
}
updates_unknown = Unklar, ob es Updates gibt.
switched_off = { $computer ->
    [unnamed] Updates von hier aus sind auf dem Computer ausgeschaltet.
   *[other] Updates von hier aus sind auf { $computer } ausgeschaltet.
}
doesnt_count = { $computer ->
    [unnamed] Auf dem Computer gilt noch nicht, was du hier bestätigst.
   *[other] Auf { $computer } gilt noch nicht, was du hier bestätigst.
}
asks_there = Auf dem Bildschirm des Computers erscheint „Bestätige, dass du es bist“. Starte das Update dort.
no_room = Auf seiner Festplatte ist kein Platz für die Sicherung vor dem Update.
unfinished = Schließe dort zuerst das frühere Update oder Setup ab.
not_checked = Er hat die Suche nach Updates noch nicht abgeschlossen.
clocks_differ = Die Uhrzeit auf dem Computer weicht zu stark von der auf diesem Gerät ab. Prüfe die Uhrzeit auf beiden Geräten.
start_there = Das Update ließ sich von hier aus nicht starten. Starte es direkt auf dem Computer.
not_from_here = Er lässt sich im Moment nicht von hier aus aktualisieren.

updating = Wird aktualisiert …
downloading = Wird heruntergeladen, { $percent } %
downloading_some = Wird heruntergeladen …
backing_up = Sicherung wird erstellt …
installing = Wird installiert …
restarting = Startet neu …
checking = Wird geprüft …

updates_heading = Updates
your_computers = Deine Computer
whats_new = Neuigkeiten
older_heading = Älter als auf einem anderen Computer
other_parts = Andere Teile
needs_attention_heading = Bitte prüfen
for_computers = Für { $computers }
for_count = Für { NUMBER($count) } Computer
on_computer = { $computer ->
    [unnamed] auf einem unbenannten Computer
   *[other] auf { $computer }
}

update_all = Alle Computer aktualisieren …
update_all_title = Alle Computer aktualisieren?
open_one = { $computer ->
    [unnamed] Den Computer aktualisieren …
   *[other] { $computer } aktualisieren …
}
open_one_title = { $computer ->
    [unnamed] Den Computer aktualisieren?
   *[other] { $computer } aktualisieren?
}
what_happens_on_one = { $computer ->
    [unnamed] Die Fonsos auf dem Computer pausieren etwa eine Minute und machen dann von selbst weiter.
   *[other] Die Fonsos auf { $computer } pausieren etwa eine Minute und machen dann von selbst weiter.
}
what_happens = Die Fonsos auf jedem Computer pausieren etwa eine Minute und machen dann von selbst weiter.
what_happens_in_turn = Die Fonsos auf jedem Computer pausieren etwa eine Minute und machen dann von selbst weiter. Die Computer werden nacheinander aktualisiert.
what_happens_here_last = { $computer ->
    [unnamed] Die Fonsos auf jedem Computer pausieren etwa eine Minute und machen dann von selbst weiter. Dieser Computer wird zuletzt aktualisiert, weil Alfonso dabei neu startet.
   *[other] Die Fonsos auf jedem Computer pausieren etwa eine Minute und machen dann von selbst weiter. { $computer } wird zuletzt aktualisiert, weil Alfonso dabei neu startet.
}
update_some = { NUMBER($count) } Computer aktualisieren
update_one = { $computer ->
    [unnamed] Computer aktualisieren
   *[other] { $computer } aktualisieren
}
updating_computers = Deine Computer werden aktualisiert
may_close_window = Du kannst dieses Fenster schließen. Die Updates laufen weiter.
may_close_app = Du kannst Alfonso schließen. Öffne die App wieder, um den nächsten Computer zu aktualisieren.
stop_after = { $computer ->
    [unnamed] Nach diesem Computer anhalten
   *[other] Nach { $computer } anhalten
}
stops_after = { $computer ->
    [unnamed] Das Update dieses Computers läuft noch zu Ende.
   *[other] Das Update von { $computer } läuft noch zu Ende.
} { $count ->
    [one] Der andere Computer bleibt, wie er ist.
   *[other] Die anderen bleiben, wie sie sind.
}

waits_for = { $computer ->
    [unnamed] Wartet auf einen anderen Computer
   *[other] Wartet auf { $computer }
}
starting = Startet …
away_since = { $computer ->
    [unnamed] Der Computer ist seit { $at } offline.
   *[other] { $computer } ist seit { $at } offline.
}
away = { $computer ->
    [unnamed] Der Computer ist noch nicht wieder online.
   *[other] { $computer } ist noch nicht wieder online.
}
updated = Aktualisiert
updated_not_running = { $count ->
    [one] Aktualisiert, aber { $parts } läuft dort nicht.
   *[other] Aktualisiert, aber { $parts } laufen dort nicht.
}
updated_need_attention = { $count ->
    [one] Aktualisiert, aber { $parts } braucht dort Aufmerksamkeit.
   *[other] Aktualisiert, aber { $parts } brauchen dort Aufmerksamkeit.
}
nothing_changed = Update fehlgeschlagen. Dort hat sich nichts geändert.
not_finished = Update nicht abgeschlossen. Sieh auf dem Computer nach.
not_finished_yet = Noch nicht fertig. Starte das Update noch einmal.
off_now = Offline. Aktualisiere den Computer, wenn er wieder online ist.
busy = Dort läuft gerade ein anderes Update.
asks_first = Du musst dieses Gerät auch auf dem Computer selbst erlauben.
allow_there = { $computer ->
    [unnamed] Erlaube dieses Gerät zuerst auf dem Computer. Dort wird die Anfrage gerade angezeigt.
   *[other] Erlaube dieses Gerät zuerst auf { $computer }. Dort wird die Anfrage gerade angezeigt.
}
doesnt_start = { $computer ->
    [unnamed] Der Computer hat das Update noch nicht gestartet.
   *[other] { $computer } hat das Update noch nicht gestartet.
}
not_started = Nicht gestartet.

but_not_running = { $computer ->
    [unnamed] { $count ->
        [one] Der Computer wurde aktualisiert, aber { $parts } läuft dort nicht.
       *[other] Der Computer wurde aktualisiert, aber { $parts } laufen dort nicht.
    }
   *[other] { $count ->
        [one] { $computer } wurde aktualisiert, aber { $parts } läuft dort nicht.
       *[other] { $computer } wurde aktualisiert, aber { $parts } laufen dort nicht.
    }
}
but_need_attention = { $computer ->
    [unnamed] { $count ->
        [one] Der Computer wurde aktualisiert, aber { $parts } braucht dort Aufmerksamkeit.
       *[other] Der Computer wurde aktualisiert, aber { $parts } brauchen dort Aufmerksamkeit.
    }
   *[other] { $count ->
        [one] { $computer } wurde aktualisiert, aber { $parts } braucht dort Aufmerksamkeit.
       *[other] { $computer } wurde aktualisiert, aber { $parts } brauchen dort Aufmerksamkeit.
    }
}
didnt_finish = { $computer ->
    [unnamed] Das Update auf dem Computer wurde nicht abgeschlossen.
   *[other] Das Update auf { $computer } wurde nicht abgeschlossen.
}
all_the_same = { $computer ->
    [unnamed] { $before } Den nächsten Computer trotzdem aktualisieren?
   *[other] { $before } { $computer } trotzdem aktualisieren?
}

again_too_late = Deine Bestätigung ist abgelaufen. Bestätige noch einmal für { $computers }.
again_too_late_count = Deine Bestätigung ist abgelaufen. Bestätige noch einmal für { NUMBER($count) } Computer.
again_changed = Die anstehenden Updates haben sich geändert. Bestätige noch einmal für { $computers }.
again_changed_count = Die anstehenden Updates haben sich geändert. Bestätige noch einmal für { NUMBER($count) } Computer.
again = Bestätige noch einmal für { $computers }.
again_count = Bestätige noch einmal für { NUMBER($count) } Computer.

refused_changed = { $computer ->
    [unnamed] Auf dem Computer stehen jetzt andere Updates an. Sieh sie dir an und bestätige noch einmal.
   *[other] Auf { $computer } stehen jetzt andere Updates an. Sieh sie dir an und bestätige noch einmal.
}
refused_too_late = Deine Bestätigung ist abgelaufen. Bestätige noch einmal.
refused_clocks = { $computer ->
    [unnamed] Die Uhrzeiten auf diesem Gerät und auf dem Computer weichen zu stark voneinander ab. Prüfe auf beiden die Uhrzeit und bestätige dann noch einmal.
   *[other] Die Uhrzeiten auf diesem Gerät und auf { $computer } weichen zu stark voneinander ab. Prüfe auf beiden die Uhrzeit und bestätige dann noch einmal.
}
refused_not_kept = { $computer ->
    [unnamed] Der Computer hat deine Bestätigung nicht mehr. Bestätige noch einmal.
   *[other] { $computer } hat deine Bestätigung nicht mehr. Bestätige noch einmal.
}
refused_not_valid = { $computer ->
    [unnamed] Der Computer konnte deine Bestätigung nicht annehmen und wurde deshalb nicht aktualisiert.
   *[other] { $computer } konnte deine Bestätigung nicht annehmen und wurde deshalb nicht aktualisiert.
}
rests_on = { $computer ->
        [unnamed] Arbeitet vorerst nicht
       *[other] Arbeitet auf { $computer } vorerst nicht
    }
rests_removed = { $computer ->
        [unnamed] Auf dem Computer, der aus deinem Konto entfernt wurde, arbeitet dieser Fonso vorerst nicht.
       *[other] Dieser Fonso arbeitet auf { $computer } vorerst nicht, weil der Computer aus deinem Konto entfernt wurde.
    }
rests_open_there = Wenn er wieder arbeiten soll, öffne dort in Alfonso die Seite „Computer“.
rests_for_now = { $computer ->
        [unnamed] Dieser Fonso arbeitet vorerst nicht.
       *[other] Dieser Fonso arbeitet auf { $computer } vorerst nicht.
    }
removed_here = Dieser Computer wurde aus deinem Konto entfernt
rest_here_one = { $fonso ->
        [unnamed] Der Fonso dieses Computers arbeitet vielleicht schon auf einem anderen Computer und deshalb hier vorerst nicht. Auch seine Automationen laufen hier nicht, und Nachrichten an ihn warten. Füge diesen Computer wieder hinzu, dann geht alles von selbst weiter.
       *[other] { $fonso } arbeitet vielleicht schon auf einem anderen Computer und deshalb hier vorerst nicht. Auch die Automationen laufen hier nicht, und Nachrichten an diesen Fonso warten. Füge diesen Computer wieder hinzu, dann geht alles von selbst weiter.
    }
rest_here_several = Die { $count } Fonsos dieses Computers arbeiten vielleicht schon auf einem anderen Computer und deshalb hier vorerst nicht. Auch ihre Automationen laufen hier nicht, und Nachrichten an sie warten. Füge diesen Computer wieder hinzu, dann geht alles von selbst weiter.
add_again = Diesen Computer hinzufügen…
let_one_work = Hier arbeiten lassen
let_several_work = Hier arbeiten lassen
only_if_one = Lass den Fonso hier nur arbeiten, wenn es ihn auf keinem anderen Computer gibt. Arbeitet er schon auf einem anderen Computer, würde derselbe Fonso auf beiden gleichzeitig arbeiten.
only_if_several = Lass die Fonsos hier nur arbeiten, wenn keiner von ihnen auf einem anderen Computer ist. Wer schon auf einem anderen Computer arbeitet, würde auf beiden gleichzeitig arbeiten.
rests_here = Arbeitet hier vorerst nicht
rests_here_because = Arbeitet hier vorerst nicht, weil dieser Computer aus deinem Konto entfernt wurde.
rests_here_in_chat = { $fonso ->
        [unnamed] Dieser Fonso arbeitet hier vorerst nicht, weil dieser Computer aus deinem Konto entfernt wurde. Deine Nachrichten warten.
       *[other] { $fonso } arbeitet hier vorerst nicht, weil dieser Computer aus deinem Konto entfernt wurde. Deine Nachrichten warten.
    }
open_computers = „Computer“ öffnen
waits_while_resting = { $fonso ->
        [unnamed] Wartet. Dieser Fonso arbeitet hier vorerst nicht.
       *[other] Wartet. { $fonso } arbeitet hier vorerst nicht.
    }
