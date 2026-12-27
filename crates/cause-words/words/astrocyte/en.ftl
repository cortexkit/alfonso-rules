approvals_unavailable = { -approvals } isn’t available, so paid work that needs approval can’t start.
breakdown_unavailable = This category isn’t available for this report.
    .help = Choose another category.
breakdowns_incompatible = These categories can’t be used together in one report.
    .help = Choose a different combination.
# A call here is one request to an AI model, never talking with a Fonso. The same in `recording_failed`.
call_not_found = { -spending-tracker } couldn’t find this call.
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
limits_not_updated = { -spending-tracker } couldn’t update the totals for spending limits. It may still use earlier figures.
limits_use_utc = { $computer ->
        [here] This computer’s time zone is unknown. Daily and monthly spending limits reset at midnight UTC.
       *[other] The time zone of { $computer } is unknown. Daily and monthly spending limits reset at midnight UTC there.
    }
    .help = { $computer ->
        [here] Check this computer’s time zone.
       *[other] Check the time zone of { $computer }.
    }
period_too_long = The selected period is too long for this report.
    .help = Choose a shorter period.
# An app may be used directly, or in a module that runs it. Other sources are modules on their own.
recording_failed = { $program ->
        [missing] { $module ->
            [missing] { -spending-tracker } had trouble recording new calls.
           *[other] { -spending-tracker } had trouble recording new calls from { $module }.
        }
       *[other] { $module ->
            [missing] { -spending-tracker } had trouble recording new calls from { $program }.
           *[other] { -spending-tracker } had trouble recording new calls from { $program } in { $module }.
        }
    }
    .help = Look at the state of { -spending-tracker } to see the details.
    .command = ck health astrocyte --verbose
records_late = { $program ->
        [missing] { $module ->
            [missing] { -spending-tracker } hasn’t received a recent update.
           *[other] { -spending-tracker } hasn’t received a recent update from { $module }.
        }
       *[other] { $module ->
            [missing] { -spending-tracker } hasn’t received a recent update from { $program }.
           *[other] { -spending-tracker } hasn’t received a recent update from { $program } in { $module }.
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
run_not_found = { -spending-tracker } couldn’t find this run.
settings_not_applied = { -spending-tracker } couldn’t apply the new settings. The previous settings still apply.
    .help = Check your spending settings.
shared_totals_unavailable = { $computer ->
        [here] This computer couldn’t exchange spending totals with your other computers. It won’t allow new paid work under a spending limit.
       *[other] { $computer } couldn’t exchange spending totals with your other computers. It won’t allow new paid work under a spending limit.
    }
shared_totals_unreadable = { $computer ->
        [here] This computer couldn’t read another computer’s spending totals. It won’t allow new paid work under a spending limit.
       *[other] { $computer } couldn’t read another computer’s spending totals. It won’t allow new paid work under a spending limit.
    }
    .help = Check for updates to CortexKit on all your computers.
step_position_expired = The saved position is no longer available in the live history.
    .help = Reload the steps.
unknown_time_zone = { -spending-tracker } doesn’t recognize this time zone.
    .help = Choose another time zone.
