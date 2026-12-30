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

# Approval card phrases.
about_report = About the report
allow_once = Allow once
allow_over_limit = Allow { $amount } over the limit
allow_settings_change = { $count ->
    [1] allow the change of one setting for { $plugin }
   *[other] allow the change of { $count } settings for { $plugin }
}
    .alone = { $count ->
        [1] Allow the change of one setting for { $plugin }?
       *[other] Allow the change of { $count } settings for { $plugin }?
    }
always_allow_recipient = { $where ->
    [this_computer] Always allow emails to { $recipient } on this computer
   *[signed_computers] Always allow emails to { $recipient }
}
amount = { $amount }
calendar_heading = Calendars
calendar_noun = calendars
card_count = { $count ->
    [one] { $count } calendar
   *[other] { $count } calendars
}
card_ignored_optional = Continue.
card_names = { $names }
card_optional = { $folder ->
    [missing] Continue.
   *[other] Continue in { $folder }.
}
card_quote = It says “{ $quote }”.
card_set = { WORDS($permissions, -example-permission) }
card_system = { $computer ->
        [here] send a message
        [unnamed] send a message on one of your computers
       *[other] send a message on { $computer }
    }
    .alone = { $computer ->
        [here] Send a message?
        [unnamed] Send a message on one of your computers?
       *[other] Send a message on { $computer }?
    }
card_time = { $at }
card_untranslated = Details
choose_calendars = Choose calendars
confirm_amount_over_limit = Confirm spending { $amount } over the daily limit?
daily = Daily
daily_limit = Daily limit
dont_send = Don’t send
dry_run = Dry run
enter_one_use_password = Enter a one-use password
hourly = Hourly
interval = Interval
may_send_more_mail = This report may send more mail.
not_now = Not now
over_daily_limit = Go over the daily limit by { $amount }?
password_opens_for_this_command = The password opens only for this command.
report_interval = The report now runs every { $interval }.
run_over_daily_limit = Allow this run to spend { $amount } over today’s limit?
send = Send
send_email = Send an email
send_one_email = Send one email to { $recipient }
sudo_password = Sudo password
total_with_run = Total with this run
update_report = Update { $report }?
version = Version { $number }
wants_to_send_email = { $sender } wants to send an email with { $plugin }.
which_calendars_to_read = Which calendars may { $agent } read?
