quoted = „{ $text }“

beside = { $left } · { $right }

comma = { $left }, { $right }

cat_a_fonso = Ein Fonso

cat_a_fonso_inside = ein Fonso

cat_a_package = Ein Paket

cat_a_project = Ein Projekt

cat_action_tools = Werkzeuge zum Ändern

cat_another_service = einen anderen Dienst

cat_came_by_itself = Automatisch aktualisiert: { DAY($date) }

cat_can_label = Was damit möglich ist

cat_certified = Nachweislich von CortexKit

cat_changes_label = Ändert

cat_check_incomplete = Bei der letzten Suche nach Updates wurden nicht alle Pakete geprüft.

cat_check_invalid = Die Update-Liste einer Paketquelle konnte nicht überprüft werden.

cat_check_no_registry = Für einen Herausgeber ist keine Paketquelle eingerichtet.

cat_check_other = Eine Paketquelle konnte nicht gelesen werden.

cat_check_toomany = Eine Paketquelle hat mehr Versionen, als der Computer durchsehen kann.

cat_check_unreachable = Eine Paketquelle war nicht erreichbar.

cat_checking = Wird geprüft…

cat_checksum = Prüfsumme

cat_chosen_unknown = Es ist nicht bekannt, welche Version ausgewählt ist

cat_computer_by_key = Computer · Schlüssel { $key }

cat_computer_not_yet = { $computer ->
    [unnamed] Der Computer hat noch nicht geantwortet.
   *[other] { $computer } hat noch nicht geantwortet.
}

cat_computer_partial = Die Ergebnisse von den Computern sind unvollständig.

cat_computer_refused = { $computer ->
    [unnamed] { WORDS($device, -this-device-first) } erfährt vom Computer nicht, was dort installiert ist.
   *[other] { WORDS($device, -this-device-first) } erfährt von { $computer } nicht, was dort installiert ist.
}

cat_computer_silent = { $computer ->
    [unnamed] Der Computer antwortet nicht.
   *[other] { $computer } antwortet nicht.
}

cat_computer_silent_at = { $computer ->
    [unnamed] Der Computer antwortet nicht. Du siehst, was da war. Stand: { $time }.
   *[other] { $computer } antwortet nicht. Du siehst, was da war. Stand: { $time }.
}

cat_computer_stale = Für einige Computer siehst du ältere Ergebnisse.

cat_earlier_results = Du siehst frühere Ergebnisse von den Computern.

cat_filter_abilities = Fähigkeiten

cat_filter_all = Alle

cat_filter_flows = Automatisierungen

cat_filter_memory_packs = Gedächtnispakete

cat_filter_personas = Personas

cat_filter_plugins = Plugins

cat_filter_skills = Skills

cat_here_label = Hier

cat_how_by_itself = Automatisches Update möglich

cat_kind_ability = Fähigkeit

cat_kind_flow = Automatisierung

cat_kind_memory_pack = Gedächtnispaket

cat_kind_package = Paket

cat_kind_persona = Persona

cat_kind_plugin = Plugin

cat_kind_skill = Skill

cat_label_publisher = Herausgeber

cat_latest_version = Neueste Version

cat_no_button_no_answer = Gerade antwortet kein Computer.

cat_no_button_no_computer = Füge einen Computer hinzu, um Pakete zu installieren.

cat_no_button_not_listed = Dieses Paket ist nicht mehr im Katalog.

cat_no_button_not_phone = Aktualisiere CortexKit auf deinem Computer, damit { WORDS($device, -this-device) } Pakete installieren kann.

cat_no_button_not_understood = Aktualisiere Alfonso, um das hier zu installieren.

cat_no_button_old = Dieses Paket kann installiert werden, sobald der Katalog neu geladen ist.

cat_no_button_unclear = Die Antwort des Computers ist unvollständig, deshalb kann von hier aus gerade nichts installiert werden.

cat_no_match = Im Katalog passt nichts zu „{ $query }“.

cat_not_found = „{ $name }“ gibt es im Katalog nicht.

cat_no_packages = Keine Pakete in dieser Ansicht.

cat_not_in_use = Installiert · Nicht verwendet

cat_not_installed = Nicht installiert

cat_not_selected = Nicht ausgewählt

cat_on_computers = Auf deinen Computern

cat_only_dependency = Nur hier, weil andere Pakete es brauchen

cat_package_unavailable = Die Details zu diesem Paket sind nicht verfügbar.

cat_personal_on = { $computer ->
    [unnamed] Von dir verwendet · auf dem Computer
   *[other] Von dir verwendet · auf { $computer }
}

cat_personal_unknown = Von dir verwendet · auf einem Computer

cat_platform_other = Anderes System

cat_public_partial = Die Ergebnisse aus dem Katalog sind unvollständig.

cat_public_reading = Katalog wird geladen…

cat_public_stale = Der Katalog konnte nicht neu geladen werden. Du siehst frühere Ergebnisse.

cat_public_unreachable = Der Katalog ist im Moment nicht erreichbar.

cat_publisher_warning = Nicht von CortexKit. { $publisher } hat dieses Paket veröffentlicht und die Angaben dazu selbst geschrieben. CortexKit hat es nicht geprüft.

cat_read_tools = Werkzeuge zum Lesen

cat_reads_label = Liest

cat_reason_access = Genehmigung für neuen Zugriff nötig

cat_reason_choices = Auswahl nötig

cat_reason_connection = Neue Verbindung nötig

cat_reason_incomplete = Prüfung unvollständig

cat_reason_major = Neue Hauptversion

cat_reason_person = Jemand muss entscheiden

cat_reason_publisher = Herausgeber muss erst genehmigt werden

cat_reason_removes = Entfernt ein Paket

cat_reason_too_new = Automatisches Update möglich ab { $time }

cat_reason_tried = Schon versucht

cat_removal_pending = Zum Entfernen vorgemerkt

cat_remove_ability = Entferne diese Fähigkeit in Alfonso auf einem Computer.

cat_remove_on_computer = Entferne es in Alfonso auf einem Computer.

cat_remove_persona = Weise in Alfonso auf einem Computer zuerst diesen Fonsos eine andere Persona zu: { $people }. Dann kannst du diese Persona entfernen.

cat_repository = Repository

cat_review_install = Installation prüfen…

cat_review_on = { $computer ->
    [unnamed] Auf dem Computer prüfen…
   *[other] Auf { $computer } prüfen…
}

cat_review_update = Update prüfen…

cat_role = Rolle

cat_role_base = Grundgedächtnis

cat_role_fonsos = Für Fonsos

cat_role_other = Diese App weiß nicht, wofür es da ist.

cat_role_project = Für Projekte

cat_row_changes = { NUMBER($count) } zum Ändern

cat_row_reads = { NUMBER($count) } zum Lesen

cat_search = Katalog durchsuchen

cat_section_find = Plugin finden

cat_section_in_use = Wird verwendet

cat_selected = Ausgewählt

cat_selected_versions = Ausgewählt: { $version }

cat_selection_unknown = Auswahl nicht bekannt

cat_show_all = Alle { NUMBER($count) } anzeigen

cat_state_needs_approval = Genehmigung nötig

cat_state_not_available = Nicht verfügbar

cat_state_not_ready = Noch nicht bereit

cat_state_offline = Offline

cat_state_ready = Einsatzbereit

cat_state_unknown = Status unbekannt

cat_switch_access = Updates von CortexKit können den Zugriff erweitern. Andere Updates brauchen vorher eine Genehmigung auf dem jeweiligen Computer und erweitern den Zugriff nicht.

cat_switch_checking = Einstellung wird geprüft…

cat_switch_elsewhere = Nicht geändert. Diese Einstellung wurde zuerst auf einem anderen Gerät geändert.

cat_switch_not_changed = Nicht geändert.

cat_switch_not_ready = Nicht geändert. Die Computer sind noch nicht miteinander verbunden. Versuch es gleich noch einmal.

cat_switch_not_verified = Nicht geändert. Es wurde nicht bestätigt, dass du es bist.

cat_switch_scope = Gilt für alle Computer. Updates können 24 Stunden nach der Veröffentlichung installiert werden.

cat_switch_title = Automatische Paket-Updates

cat_switch_unavailable = Einstellung nicht verfügbar

cat_switch_unconfirmed = Es ist nicht sicher, ob die Einstellung geändert wurde.

cat_there_at = Du siehst, was da war. Stand: { $time }

cat_title = Katalog

cat_tools_from_server = Werkzeuge kommen von seinem Server

cat_tools_later = Die Aktionen siehst du, wenn du die Verbindung herstellst.

cat_topic_ai_models = KI-Modelle

cat_topic_browser = Browser und Desktop

cat_topic_calendar = Kalender

cat_topic_code = Code

cat_topic_communication = Nachrichten und E-Mail

cat_topic_data = Daten

cat_topic_design = Design

cat_topic_documents = Dokumente und Dateien

cat_topic_finance = Geld

cat_topic_infrastructure = Server und Cloud

cat_topic_lifestyle = Alltag

cat_topic_media = Fotos, Videos und Musik

cat_topic_meetings = Besprechungen

cat_topic_observability = Überwachung

cat_topic_other = Andere

cat_topic_sales = Vertrieb und Marketing

cat_topic_search = Suche und Recherche

cat_topic_tasks = Aufgaben und Projekte

cat_trouble_chosen = Die gewählte Version hat sich dort inzwischen geändert. Der nächste Versuch gilt der neu gewählten Version.

cat_trouble_other = Dieses Paket ist dort noch nicht bereit. Der Computer versucht es automatisch noch einmal.

cat_trouble_other_package = Das Paket { $package } ist dort noch nicht bereit. Der Computer versucht es automatisch noch einmal.

cat_trouble_publisher = Der Herausgeber ist dort noch nicht genehmigt.

cat_trouble_refused = „{ $service }“ hat dieses Paket nicht angenommen. Es wird automatisch noch einmal versucht.

cat_trouble_refused_package = „{ $service }“ hat das Paket { $package } nicht angenommen. Der Computer versucht es automatisch noch einmal.

cat_trouble_refused_unknown = Ein Dienst hat dieses Paket nicht angenommen. Es wird automatisch noch einmal versucht.

cat_trouble_refused_unknown_package = Ein Dienst hat das Paket { $package } nicht angenommen. Der Computer versucht es automatisch noch einmal.

cat_trouble_registry = Die Paketquelle hat nicht rechtzeitig geantwortet. Es wird automatisch noch einmal versucht.

cat_trouble_silent = „{ $service }“ hat zu diesem Paket nicht geantwortet. Es wird automatisch noch einmal versucht.

cat_trouble_silent_package = „{ $service }“ hat auf die Anfrage zum Paket { $package } nicht geantwortet. Der Computer versucht es automatisch noch einmal.

cat_trouble_silent_unknown = Ein Dienst hat zu diesem Paket nicht geantwortet. Es wird automatisch noch einmal versucht.

cat_trouble_silent_unknown_package = Ein Dienst hat auf die Anfrage zum Paket { $package } nicht geantwortet. Der Computer versucht es automatisch noch einmal.

cat_trouble_unclear = „{ $service }“ hat etwas geantwortet, das nicht verwendet werden konnte. Es wird automatisch noch einmal versucht.

cat_trouble_unclear_package = Die Antwort von „{ $service }“ zum Paket { $package } konnte nicht verwendet werden. Der Computer versucht es automatisch noch einmal.

cat_trouble_unclear_unknown = Ein Dienst hat etwas geantwortet, das nicht verwendet werden konnte. Es wird automatisch noch einmal versucht.

cat_trouble_unclear_unknown_package = Die Antwort eines Dienstes zum Paket { $package } konnte nicht verwendet werden. Der Computer versucht es automatisch noch einmal.

cat_turn_on_for = Für einen Fonso einschalten…

cat_turn_on_title = Für einen Fonso einschalten

cat_update_available = Update verfügbar

cat_update_unknown = Es ist nicht bekannt, ob es eine neuere Version gibt

cat_update_version = Update verfügbar · { $version }

cat_use_unknown = Verwendung unbekannt

cat_used_at_least = Verwendet von { $fonso } und eventuell weiteren

cat_used_at_least_fonsos = { $count ->
    [one] Mindestens von { NUMBER($count) } Fonso verwendet
   *[other] Mindestens von { NUMBER($count) } Fonsos verwendet
}

cat_used_at_least_fonsos_and_projects = { $projects ->
    [one] Mindestens von { NUMBER($fonsos) } Fonsos und in { NUMBER($projects) } Projekt verwendet
   *[other] Mindestens von { NUMBER($fonsos) } Fonsos und in { NUMBER($projects) } Projekten verwendet
}

cat_used_at_least_name_and_projects = { $count ->
    [one] Verwendet von { $fonso } und in { NUMBER($count) } Projekt (soweit bekannt)
   *[other] Verwendet von { $fonso } und in { NUMBER($count) } Projekten (soweit bekannt)
}

cat_used_at_least_one_fonso_and_projects = { $count ->
    [one] Mindestens von 1 Fonso und in { NUMBER($count) } Projekt verwendet
   *[other] Mindestens von 1 Fonso und in { NUMBER($count) } Projekten verwendet
}

cat_used_at_least_projects = { $count ->
    [one] Mindestens in { NUMBER($count) } Projekt verwendet
   *[other] Mindestens in { NUMBER($count) } Projekten verwendet
}

cat_used_by = Verwendet von { $fonso }

cat_used_by_fonsos = { $count ->
    [one] Verwendet von { NUMBER($count) } Fonso
   *[other] Verwendet von { NUMBER($count) } Fonsos
}

cat_used_by_fonsos_and_projects = { $projects ->
    [one] Verwendet von { NUMBER($fonsos) } Fonsos und in { NUMBER($projects) } Projekt
   *[other] Verwendet von { NUMBER($fonsos) } Fonsos und in { NUMBER($projects) } Projekten
}

cat_used_by_name_and_projects = { $count ->
    [one] Verwendet von { $fonso } und in { NUMBER($count) } Projekt
   *[other] Verwendet von { $fonso } und in { NUMBER($count) } Projekten
}

cat_used_by_one_fonso_and_projects = { $count ->
    [one] Verwendet von 1 Fonso und in { NUMBER($count) } Projekt
   *[other] Verwendet von 1 Fonso und in { NUMBER($count) } Projekten
}

cat_used_by_projects = { $count ->
    [one] Verwendet in { NUMBER($count) } Projekt
   *[other] Verwendet in { NUMBER($count) } Projekten
}

cat_version_label = Version { $version }

cat_version_published = { $version }, veröffentlicht am { DAY($date) }

cat_waiting_for_services = Wartet auf { $services }

cat_works_on = Läuft auf
