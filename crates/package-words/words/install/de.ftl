pkg_a_file = Eine Datei

pkg_a_permission = Eine Berechtigung

pkg_access_erases = Diese Automatisierung löscht ihre gespeicherten Daten, wenn sie nach dem Update zum ersten Mal läuft.

pkg_access_no_more = Kein zusätzlicher Zugriff.

pkg_access_unchecked = Es konnte nicht geprüft werden, welcher Zugriff sich in dieser Version ändert.

pkg_action_unavailable = In dieser Version nicht verfügbar.

pkg_action_unnamed = Eine Aktion

pkg_actions_changed = Änderungen an den Aktionen des Plugins

pkg_after = Nachher

pkg_also_destinations = Die Felder, die das Ziel angeben, haben sich geändert.

pkg_also_inputs = Die nötigen Eingaben haben sich geändert.

pkg_also_other = Andere Details haben sich geändert.

pkg_also_preview = Die Vorschau vor der Genehmigung hat sich geändert.

pkg_also_risk_source = Die Quelle der Risikoeinstufung hat sich geändert.

pkg_also_wording = Der Text der Anfrage hat sich geändert.

pkg_and_more = und { NUMBER($count) } weitere

pkg_approve_before_all = Du kannst die Genehmigung auch vorher geben. Die Dienste funktionieren, sobald sie verbunden sind.

pkg_asks_first = Fragt jedes Mal zuerst

pkg_asks_not = Fragt nicht vorher

pkg_asks_once_more = { $computer ->
    [unnamed] Der Computer fragt danach noch einmal nach, weil hier nicht alles von CortexKit stammt.
   *[other] { $computer } fragt danach noch einmal nach, weil hier nicht alles von CortexKit stammt.
}

pkg_aspect_access = Zugriff

pkg_aspect_checks = Prüfungen

pkg_aspect_files = Dateien

pkg_aspect_package = Paket

pkg_aspect_publisher = Herausgeber

pkg_aspect_signins = Anmeldungen

pkg_aspect_skills = Enthaltene Skills

pkg_aspect_version = Version

pkg_aspect_warnings = Warnungen

pkg_aspect_words = Titel und Zusammenfassung

pkg_before = Vorher

pkg_blocked = Blockiert

pkg_can_change = Kann ändern

pkg_can_read = Kann lesen

pkg_cancel = Abbrechen

pkg_cant_compare = { WORDS($device, -this-device-first) } kann diese Versionen nicht Zeile für Zeile vergleichen.

pkg_change_added = Neu

pkg_change_changed = Geändert

pkg_change_other = Andere Änderung

pkg_change_removed = Entfernt

pkg_changes = Änderungen

pkg_check_again = Erneut prüfen

pkg_check_status = Status prüfen

pkg_checking_status = Status wird geprüft…

pkg_checksum = Prüfsumme

pkg_choice_unnamed = Eine Auswahl

pkg_choices_heading = Auswahl

pkg_close = Schließen

pkg_compare_cut = Vergleich unvollständig. Nur ein Teil der Änderungen an Dateien ist zu sehen.

pkg_compare_title = Dateien vergleichen

pkg_connect_heading = Nötige Dienste verbinden

pkg_connection_goes = { $service ->
    [missing] Diese Version entfernt die Verbindung. Deine Anmeldung und ihre Berechtigungen bleiben bestehen.
   *[other] Diese Version entfernt die Verbindung. Deine Anmeldung bei { $service } und ihre Berechtigungen bleiben bestehen.
}

pkg_connection_removed_title = Entfernte Verbindung

pkg_details = Details

pkg_done_approval = Die Genehmigung wurde gespeichert.

pkg_earlier_missing = Frühere Änderungen fehlen vielleicht.

pkg_end_not_known = Es ist nicht bekannt, wann diese Prüfung abläuft.

pkg_explanation = Erklärung

pkg_fail_compare = Diese Versionen konnten nicht verglichen werden.

pkg_fail_source = Der Quellcode dieser Version konnte nicht geladen werden.

pkg_failure_no_answer = { $computer ->
    [unnamed] Die Prüfung auf dem Computer war nicht möglich.
   *[other] Die Prüfung auf { $computer } war nicht möglich.
}

pkg_failure_old = { $computer ->
    [unnamed] Der Computer hat eine ältere Prüfung gesendet. Prüfe noch einmal.
   *[other] { $computer } hat eine ältere Prüfung gesendet. Prüfe noch einmal.
}

pkg_file_changes = Änderungen an Dateien

pkg_file_mismatch = Diese Datei passt nicht zur Prüfung. Prüfe die Pakete noch einmal.

pkg_flow_allow_first = Erlaube den neuen Zugriff zuerst oben.

pkg_flow_allow_more = Mehr Zugriff für „{ $flow }“ erlauben

pkg_flow_can_more = „{ $flow }“ kann nach diesem Update mehr

pkg_flow_erases = Dieses Update löscht, was die Automatisierung gespeichert hat. Genehmige es in Alfonso auf einem Computer.

pkg_flow_not_compared = { $computer ->
    [unnamed] Der Computer konnte nicht vergleichen, was dieses Update darf. Genehmige es in Alfonso auf einem Computer.
   *[other] { $computer } konnte nicht vergleichen, was dieses Update darf. Genehmige es in Alfonso auf einem Computer.
}

pkg_for_proposal = Diese Prüfung gehört zu einem Vorschlag.

pkg_grows_change_data = Kann jetzt mit { $operation } Daten ändern

pkg_grows_claims = Meldet für { $fonso } einen Anspruch auf { $kind } an. „Agentenkoordination“ beachtet diesen Anspruch nicht.

pkg_grows_claims_audience = Meldet für die Fonsos, für die sie bestimmt ist, einen Anspruch auf { $kind } an. „Agentenkoordination“ beachtet diesen Anspruch nicht.

pkg_grows_claims_self = Meldet für den Fonso, der sie ausführt, einen Anspruch auf { $kind } an. „Agentenkoordination“ beachtet diesen Anspruch nicht.

pkg_grows_event = Kann starten, wenn { $source } ein Ereignis meldet.

pkg_grows_folder = Kann auf einen weiteren Ordner zugreifen: { $folder }

pkg_grows_folder_wider = Hat mehr Zugriff auf diesen Ordner: { $folder }

pkg_grows_folder_write = Kann jetzt in diesen Ordner schreiben: { $folder }

pkg_grows_mentions = Kann in { $room } weitere Fonsos erwähnen.

pkg_grows_operation = Kann eine neue Funktion verwenden: { $operation }

pkg_grows_private_provider = Kann private Inhalte an einen weiteren Modellanbieter senden: { $provider }

pkg_grows_site = Kann eine weitere Website kontaktieren: { $site }

pkg_grows_site_method = Kann jetzt { $method } auf { $site } verwenden

pkg_grows_spend_with = Kann mit { $operation } Geld für Modellaufrufe ausgeben

pkg_grows_use_on_behalf = Kann { $operation } im Namen eines anderen Fonsos verwenden.

pkg_incomplete_title = Einige Pakete konnten nicht geprüft werden.

pkg_keeps_access = Fonsos, die dieses Plugin jetzt verwenden können, behalten den Zugriff nach dem Update.

pkg_limited_inputs = Das Plugin legt einige Eingaben fest oder schränkt sie ein.

pkg_line_no_answer = { $computer ->
    [unnamed] Der Computer hat nicht geantwortet.
   *[other] { $computer } hat nicht geantwortet.
}

pkg_loaded = { $here } von { $total }

pkg_loading_compare = Dateien werden verglichen…

pkg_loading_source = Quellcode wird geladen…

pkg_loses_plugin = Fonsos verlieren den Zugriff auf diesen Dienst über das Plugin.

pkg_mark_kept = Wie bisher

pkg_mark_new = Neu

pkg_mark_removed = Entfernt

pkg_more_aud_agent = Kann für einen anderen Fonso laufen.

pkg_more_aud_global = Kann für Fonsos in allen Arbeitsbereichen laufen.

pkg_more_aud_ws = Kann für Fonsos in einem neuen Arbeitsbereich laufen.

pkg_more_break = Kann { $fonso } auch während der Ruhezeiten aufwecken.

pkg_more_break_audience = Kann die Fonsos, für die sie bestimmt ist, auch während ihrer Ruhezeiten aufwecken.

pkg_more_break_self = Kann den Fonso, der sie ausführt, auch während seiner Ruhezeiten aufwecken.

pkg_more_cap_removed = Ein Ausgabenlimit für Modelle wurde entfernt.

pkg_more_cap_run = Kann pro Lauf mehr für Modellaufrufe ausgeben.

pkg_more_cap_usd = Kann mehr für Modellaufrufe ausgeben.

pkg_more_cap_window = Kann den erlaubten Betrag schon früher noch einmal ausgeben.

pkg_more_digest_piggy = Kann eine Zusammenfassung mit einer anderen Nachricht mitsenden, ohne den Fonso aufzuwecken.

pkg_more_digest_silent = Kann eine Zusammenfassung ohne Hinweis speichern.

pkg_more_digest_wake = Kann einen Fonso aufwecken, um eine Zusammenfassung zuzustellen.

pkg_more_facts = Kann Fakten über Fonsos lesen.

pkg_more_facts_target = Kann Fakten über { $fonso } lesen.

pkg_more_facts_target_audience = Kann Fakten über die Fonsos lesen, für die sie bestimmt ist.

pkg_more_facts_target_self = Kann Fakten über den Fonso lesen, der sie ausführt.

pkg_more_facts_text = Kann den privaten Inhalt von Fakten lesen.

pkg_more_max_targets = Kann jetzt pro Lauf Aktionen für bis zu { NUMBER($count) } Fonsos ausführen.

pkg_more_notice_louder = Kann Hinweise kennzeichnen, damit du sie beachtest.

pkg_more_notice_sink = Kann Hinweise an den Besitzer senden.

pkg_more_secret_added = Kann einen weiteren Schlüssel verwenden.

pkg_more_secret_changed = Kann einen Schlüssel für mehr Arten von Anfragen verwenden.

pkg_more_sink_digest = Kann Zusammenfassungen an einen weiteren Empfänger senden.

pkg_more_sink_room = Kann in einen weiteren Raum schreiben.

pkg_more_sink_wait = Kann auf einem Board das Warten von Einträgen beenden.

pkg_more_spend_money = Kann Geld für Modellaufrufe ausgeben.

pkg_more_target_board = Kann Aktionen auf weiteren Boards ausführen.

pkg_more_target_board_read = Kann weitere Boards lesen.

pkg_more_target_status = Kann den Status weiterer Fonsos abfragen.

pkg_more_template_body = Die Vorlage der Automatisierung hat sich geändert.

pkg_more_template_params = Die Einstellungen der Vorlage haben sich geändert.

pkg_needs_newer_app = { WORDS($device, -this-device-first) } braucht eine neuere Version von Alfonso, um diese Prüfung zu zeigen.

pkg_needs_permission_again = Nach dem Update brauchen Fonsos erneut eine Berechtigung, um dieses Plugin zu verwenden.

pkg_never_arrived = { $computer ->
    [unnamed] Der Computer hat keinen Eintrag zu dieser Anfrage. Prüfe erneut, bevor du es installierst.
   *[other] { $computer } hat keinen Eintrag zu dieser Anfrage. Prüfe erneut, bevor du es installierst.
}

pkg_new_in = Neu in { $version }

pkg_no_computer = { WORDS($device, -this-device-first) } weiß nicht, um welchen Computer es hier geht. Deshalb kannst du hier nichts installieren.

pkg_no_connection = Fügt keine Verbindung zu einem Dienst hinzu.

pkg_no_diff_lines = Die geänderten Zeilen werden hier nicht angezeigt. Vergleiche sie auf einem Computer.

pkg_no_notes = Keine Versionshinweise verfügbar.

pkg_no_notes_compare = Keine Versionshinweise verfügbar. Unter „Details“ kannst du die Dateien vergleichen.

pkg_no_yes_hidden = Diese Prüfung enthält Zeichen, die niemand sehen kann. Sie sind markiert.

pkg_no_yes_incomplete = { $count ->
    [one] { $computer ->
        [unnamed] Der Computer konnte nicht alles prüfen: { NUMBER($count) } Paket fehlt.
       *[other] { $computer } konnte nicht alles prüfen: { NUMBER($count) } Paket fehlt.
    }
   *[other] { $computer ->
        [unnamed] Der Computer konnte nicht alles prüfen: { NUMBER($count) } Pakete fehlen.
       *[other] { $computer } konnte nicht alles prüfen: { NUMBER($count) } Pakete fehlen.
    }
}

pkg_no_yes_not_clear = Teile dieser Prüfung passen nicht zusammen, deshalb kannst du sie hier nicht genehmigen. Prüfe noch einmal.

pkg_no_yes_update_app = Diese Prüfung enthält etwas, das diese Version von Alfonso nicht anzeigen kann. Aktualisiere Alfonso und prüfe dann noch einmal.

pkg_not_accepted = { $computer ->
    [unnamed] { WORDS($device, -this-device-first) } ist noch nicht für Genehmigungen auf dem Computer eingerichtet.
   *[other] { WORDS($device, -this-device-first) } ist noch nicht für Genehmigungen auf { $computer } eingerichtet.
}

pkg_not_sent_over = Nicht gesendet: Die Prüfung war abgelaufen. Es wurde nichts installiert.

pkg_not_sent_stored = Nicht gesendet: { WORDS($device, -this-device-first) } konnte die Anfrage vorher nicht speichern. Es wurde nichts installiert.

pkg_not_sent_way = { $computer ->
    [unnamed] Nicht gesendet: Der Computer war nicht erreichbar. Es wurde nichts installiert.
   *[other] Nicht gesendet: { $computer } war nicht erreichbar. Es wurde nichts installiert.
}

pkg_nothing_installed = Es wurde nichts installiert.

pkg_nothing_value = Nichts

pkg_only_on = { $computer ->
    [unnamed] Nur auf dem Computer
   *[other] Nur auf { $computer }
}

pkg_outside_publisher = { $count ->
    [one] Dieses Paket stammt von einem externen Herausgeber.
   *[other] Diese Pakete stammen von externen Herausgebern.
}

pkg_overview = Übersicht

pkg_package_of = { $package } { $version }

pkg_package_version = { $package } · { $version }

pkg_parent = Gebraucht von: { $parent }

pkg_part_of_request = Das gehört zu einer Anfrage

pkg_permissions_changed = Die Berechtigungen haben sich inzwischen geändert. Es wurde nichts installiert.

pkg_permissions_count = { $count ->
    [one] { NUMBER($count) } Berechtigung
   *[other] { NUMBER($count) } Berechtigungen
}

pkg_permissions_size = Sie brauchen { $size }

pkg_permissions_too_many = { NUMBER($count) } Berechtigungen. Auf einmal kannst du höchstens { NUMBER($most) } genehmigen.

pkg_persona_note = Wird auf deinen Computern installiert. Einen Fonso stellst du separat ein.

pkg_pick_at_least_in = Wähle unter „{ $heading }“ mindestens { NUMBER($count) } aus

pkg_pick_between_in = Wähle unter „{ $heading }“ { NUMBER($low) } bis { NUMBER($high) } aus

pkg_pick_exactly_in = Wähle unter „{ $heading }“ { NUMBER($count) } aus

pkg_pick_none_in = Wähle unter „{ $heading }“ nichts aus

pkg_pick_one_or_two_in = Wähle unter „{ $heading }“ 1 oder 2 aus

pkg_pick_up_to_in = Wähle unter „{ $heading }“ höchstens { NUMBER($count) } aus

pkg_reads_fact = Lesen

pkg_refusal_applying = Eine andere Anfrage zu dieser Prüfung läuft noch.

pkg_refusal_changed = Die Prüfung hat sich geändert. Prüfe die Pakete noch einmal.

pkg_refusal_held = Ein anderes installiertes Paket ist auf die jetzige Version dieses Pakets angewiesen. Ändere zuerst das andere Paket auf dem Computer.

pkg_refusal_key = Diese Anfrage wurde schon einmal gesendet. Prüfe noch einmal, um fortzufahren.

pkg_refusal_mod_broken = Die Antwort von „{ $service }“ ist nicht brauchbar.

pkg_refusal_mod_broken_unknown = Die Antwort eines Dienstes ist nicht brauchbar.

pkg_refusal_mod_refused = „{ $service }“ hat die Pakete nicht angenommen.

pkg_refusal_mod_refused_unknown = Ein Dienst hat die Pakete nicht angenommen.

pkg_refusal_mod_silent = „{ $service }“ hat bei der Prüfung dieses Pakets nicht geantwortet.

pkg_refusal_mod_silent_unknown = Ein Dienst hat bei der Prüfung dieses Pakets nicht geantwortet.

pkg_refusal_nobody = Der Computer kann gerade nicht prüfen, ob du es bist.

pkg_refusal_not_allowed = { $computer ->
    [unnamed] { WORDS($device, -this-device-first) } darf das auf dem Computer nicht tun.
   *[other] { WORDS($device, -this-device-first) } darf das auf { $computer } nicht tun.
}

pkg_refusal_not_needed = { $computer ->
    [unnamed] Diese Version braucht auf dem Computer keine Genehmigung mehr.
   *[other] Diese Version braucht auf { $computer } keine Genehmigung mehr.
}

pkg_refusal_not_there = Der Computer hat diese Prüfung nicht mehr. Prüfe noch einmal.

pkg_refusal_over = Die Prüfung ist abgelaufen. Prüfe die Pakete noch einmal.

pkg_refusal_permissions = Seit deiner Auswahl haben sich die Berechtigungen hinter den Optionen geändert.

pkg_refusal_too_large = Diese Prüfung ist zu groß. Wähle weniger Pakete.

pkg_refusal_wrong_choice = Deine Auswahl enthält etwas, das der Computer nicht anbietet. Prüfe die Auswahl.

pkg_refused_request = Diese Anfrage wurde abgelehnt.

pkg_reply_missing = Es ist noch keine Antwort da. Prüfe den Status, bevor du es noch einmal versuchst.

pkg_requested_by = Angefragt von { $fonso }

pkg_requested_by_unknown = Angefragt von einem Fonso

pkg_returns_keys = Blockiert, weil diese Aktion Zugangsdaten zurückgeben kann.

pkg_review_mismatch = Die Prüfung passt nicht zu den ausgewählten Paketversionen.

pkg_review_replaced = Die Prüfung hat sich geändert. Sieh dir die neue Liste an, bevor du noch einmal entscheidest.

pkg_review_unreadable = Konnte nicht geprüft werden. Der Computer hat Angaben geschickt, die diese App nicht verwenden kann.

pkg_risk_destructive = Endgültig löschen

pkg_risk_other = Risiko nicht bekannt

pkg_risk_read = Lesen

pkg_risk_write = Ändern

pkg_runs = Läuft

pkg_saved_no_hire = Es wurde kein Fonso eingestellt.

pkg_saved_version = Version { $version } ist für deine Computer ausgewählt.

pkg_saving_approval = Wird gespeichert…

pkg_saving_selection = Auswahl wird gespeichert…

pkg_scopes_asked = Angeforderter Kontozugriff

pkg_scopes_changed = Änderungen am Kontozugriff

pkg_scopes_fewer = { $service ->
    [missing] Das Plugin verlangt weniger Zugriff. Dieses Update widerruft keine Berechtigungen in deinem Konto.
   *[other] Das Plugin verlangt weniger Zugriff. Dieses Update widerruft keine Berechtigungen in deinem Konto bei { $service }.
}

pkg_scopes_new = { $count ->
    [one] Das Plugin bekommt die neue Berechtigung nicht durch das Update.
   *[other] Das Plugin bekommt die neuen Berechtigungen nicht durch das Update.
}

pkg_scopes_note = Das Plugin fragt nach diesen Berechtigungen. Die Installation erteilt sie nicht.

pkg_scopes_same = Das Plugin verlangt dieselben Berechtigungen wie bisher.

pkg_scopes_untouched = { $service ->
    [missing] Dieses Update erteilt keine Berechtigungen in deinem Konto und widerruft auch keine.
   *[other] Dieses Update erteilt keine Berechtigungen in deinem Konto bei { $service } und widerruft auch keine.
}

pkg_sends_email = Sendet E-Mails. Dafür ist „Einmal senden“ oder eine passende E-Mail-Regel nötig.

pkg_service_label = Verbindung zu einem Dienst

pkg_signin_fallback = Eine Anmeldung

pkg_signin_label = Anmeldung

pkg_signin_method_changed = Die Anmeldemethode hat sich geändert.

pkg_source_title = Quellcode

pkg_state_checking = Dieses Paket und alles, was es braucht, werden geprüft…

pkg_status_there = Schon installiert

pkg_status_will_go = Wird entfernt

pkg_status_will_install = Wird installiert

pkg_status_will_update = Wird aktualisiert

pkg_target_email = E-Mail-Adresse

pkg_target_other = Anderes Ziel

pkg_target_web = Website

pkg_targets = { $count ->
    [one] Ziel: { $targets }
   *[other] Ziele: { $targets }
}

pkg_ticks_too_large = Die Berechtigungen brauchen mehr Platz, als da ist. Wähle weniger aus.

pkg_title_approval = Genehmigung prüfen

pkg_title_install = Installation prüfen

pkg_title_update = Update prüfen

pkg_tools_from_server = Die Liste der Werkzeuge kommt vom Server.

pkg_tools_label = Werkzeuge

pkg_tools_other = Es ist nicht bekannt, woher die Werkzeuge stammen.

pkg_tools_reviewed_label = Geprüft

pkg_unchecked = { $package } konnte nicht geprüft werden.

pkg_unchecked_dependency = { $package } wurde nicht geprüft, weil ein dafür nötiges Paket nicht geprüft werden konnte.

pkg_unchecked_no_answer = „{ $service }“ hat zu { $package } nicht geantwortet. Prüfe es gleich noch einmal.

pkg_unchecked_no_role = { $computer ->
    [unnamed] Kein Dienst auf dem Computer bietet, was { $package } braucht.
   *[other] Kein Dienst auf { $computer } bietet, was { $package } braucht.
}

pkg_unchecked_no_service = { $computer ->
    [unnamed] Kein Dienst auf dem Computer kann { $package } ausführen.
   *[other] Kein Dienst auf { $computer } kann { $package } ausführen.
}

pkg_unchecked_off = { $computer ->
    [unnamed] „{ $service }“ ist auf dem Computer ausgeschaltet, deshalb konnte { $package } nicht geprüft werden.
   *[other] „{ $service }“ ist auf { $computer } ausgeschaltet, deshalb konnte { $package } nicht geprüft werden.
}

pkg_unchecked_on = { $computer ->
    [unnamed] { $package } konnte auf dem Computer nicht geprüft werden.
   *[other] { $package } konnte auf { $computer } nicht geprüft werden.
}

pkg_unchecked_too_old = { $computer ->
    [unnamed] „{ $service }“ auf dem Computer ist zu alt, um { $package } zu prüfen. Aktualisiere „{ $service }“ und prüfe es dann noch einmal.
   *[other] „{ $service }“ auf { $computer } ist zu alt, um { $package } zu prüfen. Aktualisiere „{ $service }“ und prüfe es dann noch einmal.
}

pkg_url_label = URL

pkg_usage_not_reported = Keine Meldung zur Verwendung.

pkg_used_by = Verwendet von

pkg_used_by_fonsos = { $count ->
    [one] Verwendet von { NUMBER($count) } Fonso
   *[other] Verwendet von { NUMBER($count) } Fonsos
}

pkg_used_by_nobody = Keine Fonsos

pkg_detach_auto = Automatisch
pkg_detach_other = Andere Art

pkg_uses_unlisted = { $count ->
    [one] { NUMBER($count) } weitere Verwendung steht nicht in der Liste.
   *[other] { NUMBER($count) } weitere Verwendungen stehen nicht in der Liste.
}

pkg_verify_incomplete = Es wurde nicht bestätigt, dass du es bist.

pkg_version_change = Version { $before } → { $after }

pkg_what_changed = Was sich geändert hat

pkg_whats_new = Was ist neu?

pkg_writes_fact = Ändern

pkg_written_by = Verfasst von { $publisher }

pkg_written_by_publisher = Vom Herausgeber geschrieben

pkg_wrong_contradicts = Zwei Teile der Prüfung widersprechen sich.

pkg_wrong_hidden = Etwas hier enthält Zeichen, die niemand sehen kann.

pkg_wrong_newer = Etwas hier ist neuer als diese Version von Alfonso.

pkg_wrong_unreadable = Ein Teil der Prüfung kann nicht gelesen werden.

pkg_yes_approve = { $check_by ->
    [icon] { $computer ->
        [unnamed] Für den Computer genehmigen
       *[other] Für { $computer } genehmigen
    }
    [then_verify] { $computer ->
        [unnamed] Für den Computer genehmigen, dann bestätigen, dass du es bist
       *[other] Für { $computer } genehmigen, dann bestätigen, dass du es bist
    }
   *[other] { $computer ->
        [unnamed] Mit { WORDS($check_by, -check-method) } für den Computer genehmigen
       *[other] Mit { WORDS($check_by, -check-method) } für { $computer } genehmigen
    }
}

pkg_yes_install = { $check_by ->
    [icon] Installieren
    [then_verify] Installieren, dann bestätigen, dass du es bist
   *[other] Mit { WORDS($check_by, -check-method) } installieren
}

pkg_yes_update = { $check_by ->
    [icon] Aktualisieren
    [then_verify] Aktualisieren, dann bestätigen, dass du es bist
   *[other] Mit { WORDS($check_by, -check-method) } aktualisieren
}

pkg_you_can_close = Du kannst das jetzt schließen.
