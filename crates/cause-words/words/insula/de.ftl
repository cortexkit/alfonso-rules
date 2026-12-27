account_gone = Dieses Konto gibt es nicht mehr.
address_not_allowed = Die Adresse für { $provider } in den Einstellungen kann nicht verwendet werden.
    .help = Korrigiere sie. { $computer ->
        [here] Eine Adresse außerhalb dieses Computers muss mit https:// beginnen.
        [unnamed] Eine Adresse außerhalb des Computers muss mit https:// beginnen.
       *[other] Eine Adresse außerhalb von { $computer } muss mit https:// beginnen.
    }
answer_not_understood = { $company } hat auf eine Weise geantwortet, die diese Version von „{ -usage-limits }“ nicht lesen kann.
    .help = Aktualisiere „{ -usage-limits }“.
failed_inside = In „{ -usage-limits }“ ist ein Fehler aufgetreten, deshalb können die Zahlen falsch sein.
    .help = { -cortexkit } startet diesen Teil von selbst neu.
internal_fault = „{ -usage-limits }“ konnte dieses Konto nicht lesen. Es wird automatisch noch einmal versucht.
key_lacks_right = Dieser Schlüssel für { $provider } darf keine Limits lesen.
    .help = Gib ihm dieses Recht bei { $provider } oder speichere einen anderen Schlüssel.
key_refused = { $company } akzeptiert diesen Schlüssel nicht.
    .help = Speichere einen neuen Schlüssel.
key_unreadable = Der für { $provider } gespeicherte Schlüssel kann nicht verwendet werden. Vielleicht wurde etwas anderes eingefügt.
    .help = Speichere den Schlüssel noch einmal.
kind_needed = Dieses Konto hat mehrere Arten gespeicherter Resets.
    .help = Wähle aus, welcher verwendet werden soll.
local_file_unreadable = Die Anmeldedatei von { $program } kann nicht gelesen werden.
    .help = { $computer ->
        [here] Melde dich auf diesem Computer in { $program } neu an.
        [unnamed] Melde dich auf dem Computer in { $program } neu an.
       *[other] Melde dich auf { $computer } in { $program } neu an.
    }
local_login_ended = Die Anmeldung für { $provider } in { $program } gilt nicht mehr.
    .help = { $computer ->
        [here] Melde dich auf diesem Computer in { $program } neu an.
        [unnamed] Melde dich auf dem Computer in { $program } neu an.
       *[other] Melde dich auf { $computer } in { $program } neu an.
    }
needs_owner = Dieses Konto darf die Abrechnung von { $provider } nicht sehen.
    .help = Wende dich an die Inhaber der Organisation.
no_limits = { $company } nennt für dieses Konto keine Limits.
no_recent_reading = Es gibt keine aktuellen Zahlen von { $program }.
    .help = { $computer ->
        [here] Öffne { $program } auf diesem Computer.
        [unnamed] Öffne { $program } auf dem Computer.
       *[other] Öffne { $program } auf { $computer }.
    }
no_reset_left = Dieses Konto bei { $provider } hat keinen gespeicherten Reset mehr.
not_from_here = Gespeicherte Resets können nur in Alfonso verwendet werden.
not_set_up = Für { $provider } ist weder eine Anmeldung noch ein Schlüssel gespeichert.
old_settings_file = Eine Einstellungsdatei aus einer alten Version ist noch da. Sie wird nicht mehr verwendet.
    .help = Du kannst sie löschen.
payment_method_missing = { $company } verlangt zuerst eine Zahlungsmethode.
    .help = Füge bei { $company } eine hinzu.
person_needed = Mehrere Personen teilen sich diesen Arbeitsbereich.
    .help = Wähle aus, wessen Reset verwendet werden soll.
program_not_running = { $program } läuft nicht, deshalb können die Limits nicht gelesen werden.
    .help = { $computer ->
        [here] Starte { $program } auf diesem Computer.
        [unnamed] Starte { $program } auf dem Computer.
       *[other] Starte { $program } auf { $computer }.
    }
provider_asks_to_wait = { $until ->
        [missing] { $company } beantwortet eine Weile keine weiteren Fragen.
       *[other] { $company } antwortet wieder ab { $until }.
    }
provider_has_a_fault = { $provider } hat im Moment ein Problem.
provider_unreachable = { $provider } ist im Moment nicht erreichbar.
readings_stopped = Seit { $since } wurden keine Limits mehr gelesen.
    .help = Starte „{ -usage-limits }“ neu.
refused = { $company } hat es abgelehnt, die Limits dieses Kontos zu zeigen.
reset_answer_missing = Von { $company } kam keine klare Antwort.
reset_not_on_plan = { $company } erlaubt mit dem Tarif dieses Kontos keinen gespeicherten Reset. Es wurde nichts verwendet.
reset_not_recorded = Der Reset für { $provider } wurde verwendet, aber „{ -usage-limits }“ konnte das nicht aufschreiben.
    .help = Sieh dir das Konto an, bevor du einen weiteren verwendest.
reset_refused = { $company } hat es abgelehnt, den Reset zu verwenden.
reset_used_recently = Für dieses Konto wurde vor Kurzem ein gespeicherter Reset verwendet. { $until ->
        [missing] Warte etwas bis zum nächsten.
       *[other] Der nächste ist ab { $until } möglich.
    }
resets_held_back = Es wird kein gespeicherter Reset automatisch verwendet, weil eine Einstellung nicht gelesen werden kann.
    .help = Korrigiere die Einstellungen von „{ -usage-limits }“.
settings_incomplete = { $setting ->
        [missing] Für { $provider } fehlt eine Einstellung.
       *[other] Für { $provider } fehlt die Einstellung { $setting }.
    }
    .help = Ergänze sie.
sign_in_ended = Die Anmeldung für { $provider } gilt nicht mehr.
    .help = Melde dich neu an.
vault_locked = Der { -credential-vault } ist gesperrt, deshalb fehlen Limits oder sind veraltet.
    .help = Entsperre ihn.
vault_no_access = Der { -credential-vault } lässt „{ -usage-limits }“ keine Anmeldung lesen.
    .help = Sieh dir die Berechtigungen von „{ -usage-limits }“ an.
vault_refused = Der { -credential-vault } gibt nicht heraus, was für { $provider } gespeichert ist.
    .help = Melde dich neu an oder speichere den Schlüssel noch einmal.
vault_silent = Der { -credential-vault } antwortet nicht, deshalb fehlen Limits oder sind veraltet.
web_login_ended = Die Web-Anmeldung für { $provider } gilt nicht mehr.
    .help = Melde dich auf der Website an und speichere die Anmeldung erneut.
workspace_closed = Dieser Arbeitsbereich bei { $provider } ist geschlossen.
    .help = Entferne die zugehörige Anmeldung.
