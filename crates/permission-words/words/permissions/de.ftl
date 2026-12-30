a_computer = ein Computer

a_fonso = ein Fonso

a_service = Unbenannter Dienst

another_computer = Ein anderer Computer

beside = { $left } · { $right }

comma = { $left }, { $right }

holder_project = Alle im Projekt „{ $project }“

holder_unknown = Unbekannter Fonso

holder_with_workers = { $name } mit allen eigenen Hilfsagenten

holder_with_workers_unknown = Unbekannter Fonso und seine Hilfsagenten

one_worker = Einer der Hilfsagenten von { $fonso }

perm_a_project = Alle in einem Projekt

perm_again = Wieder erlauben…

perm_again_not = Das konnte nicht wieder erlaubt werden. Es ist weiterhin nicht erlaubt.

perm_again_not_known = Es ist nicht bekannt, ob das wieder erlaubt ist. Du siehst es dann in der Liste.

perm_again_not_reached = { $computer } war nicht erreichbar. Dort ist es weiterhin nicht erlaubt. Versuch es noch einmal, wenn der Computer wieder da ist.

perm_again_pending = { $computer } hat dieses Verbot noch nicht aufgehoben. Bis dahin ist es weiterhin nicht erlaubt.

perm_all_computers = Auf allen Computern

perm_also_allowed = Soweit die anderen Computer wissen, auch erlaubt

perm_also_denied = Soweit die anderen Computer wissen, auch nicht erlaubt

perm_also_ends = Damit enden auch folgende Berechtigungen:

perm_linked = Diese Berechtigungen enden mit der Berechtigung darüber.

perm_linked_bot = Diese Berechtigungen enden, wenn der Bot den Zugriff auf das Repository verliert.

perm_any_fonso = Jeder Fonso

perm_ask_again = Dieses Verbot aufheben?

perm_ask_cant_sign = Diese Version von Alfonso kann das nicht bestätigen. Mach es auf einem Computer.

perm_ask_changed = Diese Regel hat sich inzwischen geändert.

perm_ask_counts_again = Was du vorher erlaubt hast, gilt dann wieder, außer es fällt unter ein anderes „Nicht erlauben“.

perm_ask_for = Für: { $holder }

perm_ask_gone = Diese Regel gibt es schon nicht mehr.

perm_ask_module_away = { $service } antwortet auf { $computer } nicht. Versuche es gleich noch einmal.

perm_ask_must_ask = { $fonso } muss dann wieder fragen.

perm_ask_must_ask_something = Etwas auf dem Computer muss dann wieder fragen.

perm_ask_must_ask_unknown = Ein Fonso muss dann wieder fragen.

perm_ask_must_ask_with_workers = { $fonso } und alle eigenen Hilfsagenten müssen dann wieder fragen.

perm_ask_must_ask_with_workers_unknown = Ein Fonso und seine Hilfsagenten müssen dann wieder fragen.

perm_ask_no_answer = { $computer } war nicht erreichbar. Es wurde nichts geändert.

perm_ask_not_before = Dieses Verbot lässt sich noch nicht aufheben. Möglich ab: { $time }. Die Uhr des Geräts, auf dem es ausgesprochen wurde, geht falsch.

perm_ask_not_ready = Dieses Verbot kann in einem Moment aufgehoben werden. Versuch es gleich noch einmal.

perm_ask_not_yet = Dieses Verbot lässt sich noch nicht aufheben. Die Uhr des Geräts, auf dem es ausgesprochen wurde, geht falsch.

perm_ask_over = Das hat sich schon erledigt.

perm_ask_revoke = Diese Berechtigung widerrufen?

perm_ask_will_ask = { $fonso } fragt dich beim nächsten Mal.

perm_ask_will_ask_unknown = Für wen das gilt, der fragt dich beim nächsten Mal.

perm_broad = Weitreichender Zugriff

perm_by_itself = Endet automatisch

perm_changed = Hier hat sich inzwischen etwas geändert, deshalb ist nichts passiert. Sieh es dir noch einmal an.

perm_checked_days = { $count ->
    [1] Vor 1 Tag geprüft
   *[other] Vor { NUMBER($count) } Tagen geprüft
}

perm_checked_hours = Vor { NUMBER($count) } Std. geprüft

perm_checked_minutes = Vor { NUMBER($count) } Min. geprüft

perm_checked_now = Gerade eben geprüft

perm_confirm = Bestätigen…

perm_confirm_all = Alle bestätigen…

perm_count = { $count ->
    [one] { NUMBER($count) } Berechtigung
   *[other] { NUMBER($count) } Berechtigungen
}

perm_doesnt_count = Gilt im Moment nicht

perm_effect_unknown = Diese App erkennt nicht, was das erlaubt

perm_elsewhere_not_known = { WORDS($device, -this-device-first) } weiß nicht, ob das einer der hier gezeigten Computer ist.

perm_elsewhere_not_paired = { WORDS($device, -this-device-first) } ist nicht mit dem anderen Computer gekoppelt.

perm_elsewhere_not_paired_allowed = { WORDS($device, -this-device-first) } ist nicht mit dem anderen Computer gekoppelt. Widerrufe die Berechtigung dort.

perm_elsewhere_not_paired_refused = { WORDS($device, -this-device-first) } ist nicht mit dem anderen Computer gekoppelt. Ändere es dort.

perm_elsewhere_not_read = { WORDS($device, -this-device-first) } kann das gerade nicht auf diesem anderen Computer prüfen.

perm_flows = Automatisierungen

perm_heading_fonsos = Fonsos

perm_heading_other = Andere

perm_here_not_accepted = { WORDS($device, -this-device-first) } ist noch nicht dafür eingerichtet, Berechtigungen auf { $computer } zu bestätigen.

perm_installed = Installiertes Plugin

perm_intro = Was deine Fonsos dürfen, ohne dich zu fragen.

perm_keeps = Diese Berechtigung bleibt bestehen auf: { $computers }.

perm_latest = Spätestens { $time }

perm_left = Auf { $computer } zurückgeblieben. { $fonso } läuft jetzt auf { $other_computer }.

perm_mail_account = Konto: { $address }

perm_mail_anyone = Alle

perm_mail_anyone_at = Alle Adressen unter { $site }

perm_mail_from = Von: { $address }

perm_mail_replies = Nur Antworten auf E-Mails, die an { $address } gesendet wurden

perm_mail_rule_id = Regel-ID: { $id }

perm_mail_same = Eine andere Regel hat denselben Wortlaut, verwendet aber eine andere Anmeldung bei Google.

perm_mail_sent_from = Versand über { $computer }

perm_mail_sent_from_unknown = Versand über einen anderen Computer

perm_mail_sent_from_unknown_with_id = Versand über einen anderen Computer · { $id }

perm_mail_to = An: { $recipient }

perm_mail_unreadable = Absender und Empfänger sind nicht verfügbar.

perm_needs_confirm = Für { $computer } fehlt noch deine Bestätigung

perm_no_match = Keine Berechtigung passt zu „{ $query }“

perm_no_matches = Keine passenden Berechtigungen

perm_none = Keine Berechtigungen.

perm_none_here = Hier sind keine Berechtigungen aufgeführt.

perm_not_checked = Noch nicht geprüft

perm_not_counting_yet = Gilt auf { $computer } noch nicht

perm_not_known = Es ist nicht bekannt, ob das widerrufen wurde.

perm_not_reached = { $computer } hat das noch nicht bestätigt. Die Berechtigung gilt dort vielleicht noch.

perm_not_revoked = Konnte nicht widerrufen werden. Es ist weiterhin erlaubt.

perm_not_revoked_only = Konnte nicht widerrufen werden.

perm_not_since = Nicht erneut geprüft · Stand: { $time }

perm_not_verified = Es wurde nichts geändert. Die Identitätsprüfung wurde nicht abgeschlossen.

perm_note_from = Stand der Berechtigungen: { $time }.

perm_note_incomplete = Einige Berechtigungen von „{ $service }“ auf { $computer } konnten nicht gelesen werden. Solange das so ist, gelten sie nicht.

perm_note_not_allowed = { WORDS($device, -this-device-first) } darf die Berechtigungen auf { $computer } nicht einsehen.

perm_note_not_kept = { $count ->
    [one] { NUMBER($count) } E-Mail-Regel fehlt hier, bis { $computer } antwortet.
   *[other] { NUMBER($count) } E-Mail-Regeln fehlen hier, bis { $computer } antwortet.
}

perm_note_not_yet = { $computer } hat noch nicht geantwortet

perm_note_off = „{ $service }“ ist auf { $computer } ausgeschaltet

perm_note_off_from = Stand der Angaben: { $time }.

perm_note_quiet = { $computer } antwortet nicht

perm_note_rows = { $count ->
    [one] { NUMBER($count) } Berechtigung kann nicht angezeigt werden. Sieh sie dir auf { $computer } an.
   *[other] { NUMBER($count) } Berechtigungen können nicht angezeigt werden. Sieh sie dir auf { $computer } an.
}

perm_note_silent = { $computer } antwortet nicht, deshalb fehlen hier die Berechtigungen von dort.

perm_note_silent_many = Diese Computer antworten nicht. Ihre Berechtigungen stehen deshalb nicht in der Liste: { $computers }.

perm_note_starting = { $computer } startet noch, deshalb fehlen hier vielleicht einige Berechtigungen von dort.

perm_note_starting_long = { $computer } hat noch nicht alles gestartet, deshalb fehlen hier vielleicht einige Berechtigungen von dort.

perm_note_unread = Es konnte nicht gelesen werden, was „{ $service }“ auf { $computer } erlaubt.

perm_nothing = Ohne Nachfrage ist nichts erlaubt.

perm_on_computer = Ändere das auf einem Computer.

perm_only_on = Nur auf { $computer }

perm_others = Andere

perm_pending = Die Berechtigung wird noch widerrufen. Bis dahin ist der Zugriff vielleicht noch erlaubt.

perm_programs = Programme

perm_reading = Berechtigungen werden geladen…

perm_refused = Nicht erlaubt

perm_removal_unreadable = Der Fortschritt beim Entfernen konnte nicht ermittelt werden.

perm_removed_failed = Auf { $computer } entfernt. Auf anderen Computern konnte das nicht bestätigt werden. Entferne es auf jedem Computer unten, auf dem es noch aktiv ist.

perm_removed_everywhere = Auf allen Computern entfernt.

perm_removed_here = Auf { $computer } entfernt.

perm_removed_not_confirmed = Auf { $computer } entfernt. Auf anderen Computern konnte das nicht bestätigt werden.

perm_removed_only_here = Nur auf { $computer } entfernt.

perm_removing = Auf { $computer } entfernt. Wird auf anderen Computern entfernt…

perm_revoke = Widerrufen

perm_revoke_unreadable = Es konnte nicht gelesen werden, wo das schon widerrufen ist.

perm_revoked = Wurde widerrufen

perm_revoked_everywhere = Wurde auf allen Computern widerrufen.

perm_revoked_everywhere_stopping = Wurde auf allen Computern widerrufen. Arbeit mit dieser Berechtigung wird gestoppt.

perm_revoked_failed = Wurde auf { $computer } widerrufen. Auf anderen Computern konnte das nicht bestätigt werden. Widerrufe die Berechtigung auf jedem Computer unten, auf dem sie noch aktiv ist.

perm_revoked_here = Wurde auf { $computer } widerrufen.

perm_revoked_not_confirmed = Wurde auf { $computer } widerrufen. Auf anderen Computern konnte das nicht bestätigt werden.

perm_revoked_only_here = Wurde nur auf { $computer } widerrufen.

perm_revoked_stopping = Wurde widerrufen. Arbeit mit dieser Berechtigung wird gestoppt.

perm_revoked_stopping_on = Wurde auf { $computer } widerrufen. Laufende Arbeit mit dieser Berechtigung wird gestoppt.

perm_revoked_stopping_only_on = Wurde nur auf { $computer } widerrufen. Laufende Arbeit mit dieser Berechtigung wird gestoppt.

perm_revoking = Wird widerrufen…

perm_revoking_elsewhere = Wurde auf { $computer } widerrufen. Auf anderen Computern läuft der Widerruf…

perm_says = { $computer }:

perm_search = Berechtigungen durchsuchen

perm_services = Dienste von CortexKit

perm_sheet_again = Darf { $fonso } wieder fragen?

perm_sheet_again_unknown = Darf ein Fonso wieder fragen?

perm_sheet_older = Falls es dort eine ältere Berechtigung dafür gibt, kann { $fonso } sie ohne Nachfrage nutzen.

perm_sheet_older_unknown = Falls es dort eine ältere Berechtigung dafür gibt, gilt sie dort wieder ohne Nachfrage.

perm_sheet_again_yes = { $check_by ->
    [then_verify] Wieder erlauben und danach deine Identität prüfen
   *[other] Mit { WORDS($check_by, -check-method) } wieder erlauben
}

perm_sheet_confirm_title = { $count ->
    [1] Diese Berechtigung bestätigen?
   *[other] Diese { NUMBER($count) } Berechtigungen bestätigen?
}

perm_sheet_confirm_yes = { $check_by ->
    [then_verify] Bestätigen und danach deine Identität prüfen
   *[other] Mit { WORDS($check_by, -check-method) } bestätigen
}

perm_sheet_goes_away_all = Dieses „Nein“ gilt dann auf allen deinen Computern nicht mehr.

perm_sheet_goes_away_on = Dieses „Nein“ gilt dann auf { $computers } nicht mehr.

perm_sheet_not_signed = { WORDS($device, -this-device-first) } konnte nicht unterschreiben. Es wurde nichts geändert. Versuch es erneut.

perm_sheet_scroll = Zum Bestätigen bis ans Ende scrollen

perm_sheet_scroll_again = Scrolle nach unten, um es wieder zu erlauben

perm_sheet_some = { NUMBER($count) } von { NUMBER($total) }

perm_sheet_whole_again = Das gehört zusammen und kann nur als Ganzes wieder erlaubt werden.

perm_sheet_whole_confirm = Das gehört zusammen und kann nur als Ganzes bestätigt werden.

perm_signed_again = Gesendet. Die Computer müssen es noch übernehmen.

perm_signed_confirmed = Bestätigt. { $computer } muss es noch übernehmen.

perm_signed_not_confirmed = Das konnte nicht bestätigt werden. Auf { $computer } gilt es weiterhin nicht.

perm_signed_not_known = Noch steht nicht fest, ob das angekommen ist.

perm_signed_unsure = Noch steht nicht fest, ob das angekommen ist. Alfonso versucht es weiter.

perm_state_active = Aktiv

perm_state_changing = Wird geändert

perm_state_expired = Abgelaufen

perm_state_not_confirmed = Nicht bestätigt

perm_state_not_there_yet = Noch nicht angekommen

perm_state_on = { $computer }: { $state }

perm_state_other = Status nicht verfügbar

perm_state_pending = Wird entfernt

perm_state_queued = Wartet auf den Computer

perm_state_refused = Abgelehnt

perm_state_removed = Entfernt

perm_state_replaced = Ersetzt

perm_state_revoking = Wird widerrufen

perm_still_allowed = Weiterhin erlaubt auf { $computers } (nicht erreichbar).

perm_still_counts = Die Regel gilt noch auf { $computers }, bis die Änderung dort bestätigt ist.

perm_still_counts_and_another = Die Regel gilt noch auf { $computers } und einem anderen Computer, bis die Änderung dort bestätigt ist.

perm_still_counts_another = Die Regel gilt noch auf einem anderen Computer, bis die Änderung dort bestätigt ist.

perm_still_not = Weiterhin nicht erlaubt auf { $computers }.

perm_still_refused = Weiterhin nicht erlaubt auf { $computers } (nicht erreichbar).

perm_stopped_by = Gilt nicht wegen „{ $rule }“

perm_stopped_by_other = Gilt nicht wegen einer anderen Regel

perm_these_computers = Auf diesen Computern

perm_time_over = Die Zeit dafür ist um

perm_title = Berechtigungen

perm_unavailable = { $computer } kann das gerade nicht, deshalb wurde nichts geändert. Versuch es später noch einmal.

perm_until_worker = Bis die Arbeit dieses Hilfsagenten endet

perm_went_back = Die Berechtigungen auf { $computer } wurden aus der Sicherung vom { DAY($date) } wiederhergestellt. Einige, die du seitdem widerrufen hast, gelten vielleicht wieder.

perm_went_back_dismiss = Ausblenden

perm_yes_again_all = Auf allen Computern wieder erlauben

perm_yes_again_on = Auf { $computer } wieder erlauben

perm_yes_again_these = Auf diesen Computern wieder erlauben

perm_yes_all = Auf allen Computern widerrufen

perm_yes_on = Auf { $computer } widerrufen

perm_yes_these = Auf diesen Computern widerrufen

perm_yours = Deine

state_with_reason = { $state } · { $reason }

the_computer = Der Computer
