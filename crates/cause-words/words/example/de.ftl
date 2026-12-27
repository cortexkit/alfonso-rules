answered_slowly = { $fonso } hat für eine Antwort in { $project ->
        [unnamed] einem Projekt
       *[other] { $project }
    } { $took } gebraucht. { $project ->
        [unnamed] Das Projekt ist groß.
       *[other] { $project } ist groß.
    }
backup_away = { $computer ->
        [unnamed] Einer deiner Computer ist nicht erreichbar.
       *[other] { $computer } ist nicht erreichbar.
    }
    .help = { $since ->
        [missing] Schalte ihn ein.
       *[other] Schalte ihn ein. Zuletzt war er am { DAY($since) } da, genauer: { $since }.
    }
files_changed = { $files ->
        [one] { $files } hat sich geändert.
       *[other] { $files } haben sich geändert.
    }
no_space = Auf dem Speicher sind noch { $free } frei, und { $needed } werden gebraucht.
    .help = Schaffe Platz.
only_in_part = Das steht nur zum Teil da.
refused = { $why ->
        [missing] { $company } hat abgelehnt: „{ $said }“
        [too_long] Der Text ist zu lang für { $model }. { $company } sagt: „{ $said }“
        [too_many] Es gab zu viele Anfragen für { $model }. { $company } sagt: „{ $said }“
       *[other] { $company } hat es abgelehnt, { $model } zu verwenden: „{ $said }“
    }
spent = Das Limit von { $amount } ist aufgebraucht.
    .help = In { LEFT($ends) } steht das Limit wieder zur Verfügung.
    .short = Limit aufgebraucht
two_keys_stored = { $count ->
        [missing] Für { $provider } sind mehrere Schlüssel gespeichert
        [2] Für { $provider } sind zwei Schlüssel gespeichert
        [one] Für { $provider } ist ein Schlüssel zu viel gespeichert
       *[other] Für { $provider } sind { $count } Schlüssel gespeichert
    }, und „{ $module }“ weiß nicht, welcher wem gehört.
    .help = Entferne den, den du nicht verwendest.
    .short = Mehrere Schlüssel, ein Anbieter
wrong_setting = { $program } kennt eine Einstellung in { $file } nicht.
    .help = Lass CortexKit nachsehen, was nicht stimmt.

# Approval card phrases.
about_report = Über den Bericht
allow_once = Einmal erlauben
allow_over_limit = { $amount } über dem Limit erlauben
allow_settings_change = { $count ->
    [1] die Änderung einer Einstellung für { $plugin } erlauben
   *[other] die Änderung von { $count } Einstellungen für { $plugin } erlauben
}
    .alone = { $count ->
        [1] Änderung einer Einstellung für { $plugin } erlauben?
       *[other] Änderung von { $count } Einstellungen für { $plugin } erlauben?
    }
always_allow_recipient = { $where ->
    [this_computer] E-Mails an { $recipient } auf diesem Computer immer erlauben
   *[signed_computers] E-Mails an { $recipient } immer erlauben
}
amount = { $amount }
calendar_heading = Kalender
calendar_noun = Kalender
card_count = { $count } Kalender
card_ignored_optional = Mach weiter.
card_names = { $names }
card_optional = { $folder ->
    [missing] Mach weiter.
   *[other] Mach in { $folder } weiter.
}
card_quote = Dort steht „{ $quote }“.
card_set = { WORDS($permissions, -example-permission) }
card_system = { $computer ->
        [here] eine Nachricht senden
        [unnamed] auf einem deiner Computer eine Nachricht senden
       *[other] auf { $computer } eine Nachricht senden
    }
    .alone = { $computer ->
        [here] Eine Nachricht senden?
        [unnamed] Auf einem deiner Computer eine Nachricht senden?
       *[other] Auf { $computer } eine Nachricht senden?
    }
card_time = { $at }
choose_calendars = Kalender auswählen
confirm_amount_over_limit = { $amount } über dem Tageslimit bestätigen?
daily = Täglich
daily_limit = Tageslimit
dont_send = Nicht senden
dry_run = Probelauf
enter_one_use_password = Einmalpasswort eingeben
hourly = Stündlich
interval = Intervall
may_send_more_mail = Dieser Bericht verschickt möglicherweise mehr E-Mails.
not_now = Nicht jetzt
over_daily_limit = Das Tageslimit um { $amount } überschreiten?
password_opens_for_this_command = Das Passwort wird nur für diesen Befehl geöffnet.
report_interval = Der Bericht läuft jetzt alle { $interval }.
run_over_daily_limit = Für diesen Lauf Ausgaben von { $amount } über dem heutigen Limit erlauben?
send = Senden
send_email = Eine E-Mail senden
send_one_email = Eine E-Mail an { $recipient } senden
sudo_password = Sudo-Passwort
total_with_run = Gesamt mit diesem Lauf
update_report = { $report } aktualisieren?
version = Version { $number }
wants_to_send_email = { $sender } möchte mit { $plugin } eine E-Mail senden.
which_calendars_to_read = Welche Kalender darf { $agent } lesen?
