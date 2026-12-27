approvals_unavailable = { -approvals } isn’t available, so paid work that needs approval can’t start.
    .help = Try again in a moment.
breakdown_unavailable = This category isn’t available for this report.
    .help = Choose another category.
breakdowns_incompatible = These categories can’t be used together in one report.
    .help = Choose a different combination.
# A request here is one that can cost money: to an AI model, or for a search, a picture or a voice. The same in `recording_failed`.
call_not_found = { -spending-tracker } couldn’t find this request.
combined_read_unavailable = { -spending-tracker } couldn’t get figures for all your computers.
    .help = Choose one computer or try again later.
filter_empty = A filter has no values selected.
    .help = Select a value or remove the filter.
freshness_unknown = { -spending-tracker } couldn’t check how up to date its records are.
    .help = If this continues, let CortexKit check itself.
    .command = ck doctor
history_not_supported = This version of { -spending-tracker } can’t show the cache history for that program.
hour_offset_unsupported = Hourly figures are available only when the time difference from UTC is a whole number of hours throughout the period.
    .help = Choose daily figures or use UTC.
invalid_date_range = The report needs a start date before the end date.
limits_not_updated = { -spending-tracker } couldn’t update the totals. Spending could go over a limit.
limits_use_utc = { $computer ->
        [here] This computer’s time zone is unknown. Daily and monthly spending limits reset at midnight UTC.
        [unnamed] The time zone of a computer is unknown. Daily and monthly spending limits reset at midnight UTC there.
       *[other] The time zone of { $computer } is unknown. Daily and monthly spending limits reset at midnight UTC there.
    }
    .help = { $computer ->
        [here] Check this computer’s time zone.
        [unnamed] Check that computer’s time zone.
       *[other] Check the time zone of { $computer }.
    }
period_too_long = The selected period is too long for this report.
    .help = Choose a shorter period.
# An app may be used directly, or in a module that runs it. Other sources are modules on their own.
recording_failed = { $program ->
        [missing] { $module ->
            [missing] { -spending-tracker } had trouble recording new requests.
           *[other] { -spending-tracker } had trouble recording new requests from { $module }.
        }
       *[other] { $module ->
            [missing] { -spending-tracker } had trouble recording new requests from { $program }.
           *[other] { -spending-tracker } had trouble recording new requests from { $program } in { $module }.
        }
    }
    .help = Look at the state of { -spending-tracker } to see the details.
    .command = ck health astrocyte --verbose
records_late = { $program ->
        [missing] { $module ->
            [missing] { -spending-tracker } hasn’t received a recent update. It keeps trying.
           *[other] { -spending-tracker } hasn’t received a recent update from { $module }. It keeps trying.
        }
       *[other] { $module ->
            [missing] { -spending-tracker } hasn’t received a recent update from { $program }. It keeps trying.
           *[other] { -spending-tracker } hasn’t received a recent update from { $program } in { $module }. It keeps trying.
        }
    }
records_skipped = { $program ->
        [missing] { $module ->
            [missing] { -spending-tracker } couldn’t read some new records. Spending may be missing.
           *[other] { -spending-tracker } couldn’t read some new records from { $module }. Spending may be missing.
        }
       *[other] { $module ->
            [missing] { -spending-tracker } couldn’t read some new records from { $program }. Spending may be missing.
           *[other] { -spending-tracker } couldn’t read some new records from { $program } in { $module }. Spending may be missing.
        }
    }
    .help = Check for updates to CortexKit.
reply_too_large = The result is too large to send in one reply.
    .help = Request less data at a time.
run_not_found = This run wasn’t found.
    .help = Its computer may no longer be listed.
settings_not_applied = { -spending-tracker } couldn’t apply the new settings. The previous settings still apply.
    .help = Check your spending settings.
shared_totals_unavailable = { $computer ->
        [here] This computer couldn’t exchange spending totals with your other computers. It won’t allow new paid work under a spending limit.
        [unnamed] A computer couldn’t exchange spending totals with your other computers. It won’t allow new paid work under a spending limit.
       *[other] { $computer } couldn’t exchange spending totals with your other computers. It won’t allow new paid work under a spending limit.
    }
    .help = Check the connection to the main computer. Paid work under a limit can resume when spending totals are up to date.
shared_totals_unreadable = { $computer ->
        [here] This computer couldn’t read another computer’s spending totals. It won’t allow new paid work under a spending limit.
        [unnamed] A computer couldn’t read another computer’s spending totals. It won’t allow new paid work under a spending limit.
       *[other] { $computer } couldn’t read another computer’s spending totals. It won’t allow new paid work under a spending limit.
    }
    .help = Check for updates to CortexKit on all your computers.
# Records from two computers can't be put together.
spending_history_here = { $computer ->
        [here] There are already records of spending on this computer. They were kept, and the ones from the backup weren’t added.
        [unnamed] There are already records of spending on that computer. They were kept, and the ones from the backup weren’t added.
       *[other] There are already records of spending on { $computer }. They were kept, and the ones from the backup weren’t added.
    }
    .help = Bring them back on a computer that has none yet.
step_position_expired = The saved position is no longer available in the live history.
    .help = Reload the steps.
unknown_time_zone = { -spending-tracker } doesn’t recognize this time zone.
    .help = Choose another time zone.
