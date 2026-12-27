# An invented part of CortexKit, only for the tests. Its sentences use everything that a file with words may have.

answered_slowly = { $fonso } took { $took } for an answer in { $project }. { $project } is large.
backup_away = { $computer ->
        [unnamed] One of your computers can’t be reached.
       *[other] { $computer } can’t be reached.
    }
    .help = { $since ->
        [missing] Switch it on.
       *[other] Switch it on. It was last there on { DAY($since) }, at { $since }.
    }
files_changed = { $files ->
        [one] { $files } has changed.
       *[other] { $files } have changed.
    }
no_space = The disk has { $free } left, and { $needed } are needed.
    .help = Make room on it.
only_in_part = This stands there only in part.
    .help = So all of it comes in English.
refused = { $why ->
        [missing] { $company } refused: “{ $said }”
        [too_long] The text is too long for { $model }. { $company } says: “{ $said }”
        [too_many] There were too many requests for { $model }. { $company } says: “{ $said }”
       *[other] { $company } refused to use { $model }: “{ $said }”
    }
spent = The limit of { $amount } is used up.
    .help = It starts anew in { LEFT($ends) }.
    .short = Limit used up
two_keys_stored = { $count ->
        [missing] Several keys are saved for { $provider }
        [2] Two keys are saved for { $provider }
        [one] One key too many is saved for { $provider }
       *[other] { $count } keys are saved for { $provider }
    }, and { $module } can’t tell whose is whose.
    .help = Remove the one that you don’t use.
    .short = Several keys, one provider
wrong_setting = { $program } doesn’t know a setting in { $file }.
    .help = Let CortexKit look for what is wrong.
    .command = ck doctor
