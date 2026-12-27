answered_slowly = { $fonso } hat für eine Antwort in { $project ->
        [unnamed] einem Projekt
       *[other] { $project }
    } { $took } gebraucht. { $project } ist groß.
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
    .help = Es beginnt neu in { LEFT($ends) }.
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
