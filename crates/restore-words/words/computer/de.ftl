running_named = { $lost } wird wiederhergestellt
running_day = Die Sicherung vom { DAY($day) } wird wiederhergestellt
running = Ein Computer wird wiederhergestellt
interrupted = Die Wiederherstellung wurde unterbrochen
undoing = Die Wiederherstellung wird rückgängig gemacht
undo_interrupted = Das Rückgängigmachen wurde unterbrochen
spending_stopped = Auf diesem Computer sind bereits Ausgaben erfasst
spending_advice = Verwende einen Computer ohne Ausgabenverlauf. Alfonso kann die beiden Verläufe nicht zusammenführen.
download_stopped = Die Wiederherstellung wurde beim Herunterladen gestoppt
stopped = Die Wiederherstellung wurde gestoppt
partial = Nur ein Teil der Sicherung wurde wiederhergestellt
expired = Die Frist für die Wiederherstellung ist abgelaufen
undone = Die Wiederherstellung wurde rückgängig gemacht
done_named = { $lost } ist wieder da
done_day = Aus der Sicherung vom { DAY($day) } wiederhergestellt
done = Die Wiederherstellung ist abgeschlossen
unknown = Stand der Wiederherstellung

goes_on = Das geht von selbst weiter.
starts_again = { $computer ->
     [here] Es geht weiter, sobald dieser Computer wieder startet.
     [unnamed] Es geht weiter, sobald dieser Computer wieder startet.
    *[other] Es geht weiter, sobald { $computer } wieder startet.
    }
go_on_in_alfonso = { $computer ->
     [here] Du kannst in Alfonso auf diesem Computer damit weitermachen.
     [unnamed] Du kannst in Alfonso auf diesem Computer damit weitermachen.
    *[other] Du kannst in Alfonso auf { $computer } damit weitermachen.
    }
unchanged = Es wurde nichts geändert.
lost_removed = { $lost } gehört nicht mehr zu deinem Konto.

chats = { $computer ->
     [here] Bis das abgeschlossen ist, kannst du in den Chats auf diesem Computer nicht schreiben.
     [unnamed] Bis das abgeschlossen ist, kannst du in den Chats auf diesem Computer nicht schreiben.
    *[other] Bis das abgeschlossen ist, kannst du in den Chats auf { $computer } nicht schreiben.
    }
unknown_part = Teil der Sicherung
waiting = Wartet
downloading = Wird heruntergeladen
ready = Bereit
placing = Wird eingespielt
back = Wieder da
left_out = Ausgelassen
as_before = Wie zuvor
bytes = { $done } von { $total }

checklist = Was noch zu tun ist
tick_not_sent = Deine Änderung an der Checkliste wurde nicht gesendet.
tick_refused = Der Computer hat deine Änderung an der Checkliste nicht angenommen.
tick_uncertain = Deine Änderung an der Checkliste ist vielleicht beim Computer angekommen.
list_label = Wird wiederhergestellt
