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
# Only while a backup is being restored. $folder is the whole path of the folder with the damaged records.
store_damaged = { $computer ->
        [here] The spending records on this computer are damaged.
        [unnamed] The spending records on that computer are damaged.
       *[other] The spending records on { $computer } are damaged.
    }
    .help = Stop { -spending-tracker }, move the folder “{ $folder }” aside, then start the restore again. The old folder stays as it is.
unknown_time_zone = { -spending-tracker } doesn’t recognize this time zone.
    .help = Choose another time zone.

### Phrases: the texts of the cards that ask whether money may be spent. These cards are filed with the same English, letter by letter.

# Sentence in the question.
add_with_reservation = Including the earlier reservation, this would add { $amount } to the total.

# Decision button. Spending already exceeds the limit, so extra is measured from the current total.
allow_from_total = Allow up to { $extra } above { $total }

# Decision button. Only this request, not the rest of the run.
allow_once = Allow once

# Decision button.
allow_over_limit = Allow up to { $extra } over the limit

# Decision button. The cap on extra spending for one run, not the price of its next step.
allow_run = Allow up to { $extra } extra

# Sentence in the question. Allow once is the name of the button.
allow_search = Allow once runs this search.

# Sentence in the question.
already_counted = { $period ->
        [day] Today’s total is already { $total }, including reservations.
       *[month] This month’s total is already { $total }, including reservations.
    }

# Fact value. Exact money value. Do not round.
amount = { $amount }

# Fact label. Maximum total allowed at each check, not an invoice amount.
approval_ceiling = { $period ->
        [day] Approval ceiling today
       *[month] Approval ceiling this month
    }

# Sentence in the question.
ask_once = Allow it once?

# What happens if the person does not answer.
blocked_at = The spend stays blocked while the limit is reached.

# What happens if the person does not answer.
blocked_media = The media request stays blocked without approval.

# What happens if the person does not answer.
blocked_over = The spend stays blocked while it exceeds the limit.

# What happens if the person does not answer.
blocked_request = The request stays blocked without approval.

# What happens if the person does not answer.
blocked_step = The step stays blocked without approval.

# Fact label. Price of the media request.
cost = Cost

# Fact label.
daily_limit = Daily limit

# Decision button. Declines the spending request.
deny = Don’t allow

# Fact label.
estimated_request = Estimated request cost

# Fact label.
estimated_step = Estimated step cost

# Reason in the question and the value of the reason fact.
exceeds_allowance = This would exceed a media allowance.

# Reason in the question and the value of the reason fact.
exceeds_limit = This would exceed a spending limit.

# Fact label. This is a cap on additional spending for this run alone.
extra_run = Extra for this run only

# Fact label. The extra money covers this one model reply only.
extra_step = Extra for this step only

# Fact value. What the media request makes. The size and the file format can follow after a comma.
images = { $count ->
        [one] { $count } image
       *[other] { $count } images
    }

# Sentence in the question. The scope says whose limit or allowance this is.
limit_amount = { $period ->
        [day] { $scope ->
            [overall] Your daily limit is { $limit }.
            [sign_in] This sign-in’s daily limit is { $limit }.
            [project] This project’s daily limit is { $limit }.
           *[alfonso] This Fonso’s daily limit is { $limit }.
        }
       *[month] { $scope ->
            [overall] Your monthly limit is { $limit }.
            [sign_in] This sign-in’s monthly limit is { $limit }.
            [project] This project’s monthly limit is { $limit }.
           *[alfonso] This Fonso’s monthly limit is { $limit }.
        }
    }

# Fact value.
limit_balance = { $limit } limit, { $counted } counted, { $left } left

# Sentence in the question. The scope says whose limit or allowance this is.
limit_remaining = { $period ->
        [day] { $scope ->
            [overall] Your { $limit } daily limit has { $left } left, counting reservations.
            [sign_in] This sign-in’s { $limit } daily limit has { $left } left, counting reservations.
            [project] This project’s { $limit } daily limit has { $left } left, counting reservations.
           *[alfonso] This Fonso’s { $limit } daily limit has { $left } left, counting reservations.
        }
       *[month] { $scope ->
            [overall] Your { $limit } monthly limit has { $left } left, counting reservations.
            [sign_in] This sign-in’s { $limit } monthly limit has { $left } left, counting reservations.
            [project] This project’s { $limit } monthly limit has { $left } left, counting reservations.
           *[alfonso] This Fonso’s { $limit } monthly limit has { $left } left, counting reservations.
        }
    }

# Sentence in the question. The scope says whose limit or allowance this is.
limit_used = { $period ->
        [day] { $scope ->
            [overall] Your { $limit } daily limit is used up.
            [sign_in] This sign-in’s { $limit } daily limit is used up.
            [project] This project’s { $limit } daily limit is used up.
           *[alfonso] This Fonso’s { $limit } daily limit is used up.
        }
       *[month] { $scope ->
            [overall] Your { $limit } monthly limit is used up.
            [sign_in] This sign-in’s { $limit } monthly limit is used up.
            [project] This project’s { $limit } monthly limit is used up.
           *[alfonso] This Fonso’s { $limit } monthly limit is used up.
        }
    }

# Sentence in the question. The output is a description supplied by the requester.
make_for = Make { $output } for { $amount }?

# Sentence in the question. The price follows in a sentence of its own.
make_images = { $count ->
        [one] Make { $count } image?
       *[other] Make { $count } images?
    }

# Sentence in the question. The price follows in a sentence of its own.
make_music = { $count ->
        [one] Make { $count } piece of music?
       *[other] Make { $count } pieces of music?
    }

# Sentence in the question. The output is a description supplied by the requester.
make_output = Make { $output }?

# Sentence in the question. An AI voice reads a text aloud, and the result is a sound file.
make_speech = Turn the text into speech?

# Sentence in the question. The speech in a recording becomes written text.
make_transcript = Write down what is said in the recording?

# Sentence in the question. The price follows in a sentence of its own.
make_videos = { $count ->
        [one] Make { $count } video?
       *[other] Make { $count } videos?
    }

# Fact label. The scope says whose limit or allowance this is.
media_allowance = { $kind ->
        [media] { $media_scope ->
            [overall] Overall media allowance
            [project] Project media allowance
            [alfonso] Fonso media allowance
           *[workspace] Workspace media allowance
        }
        [image] { $media_scope ->
            [overall] Overall image allowance
            [project] Project image allowance
            [alfonso] Fonso image allowance
           *[workspace] Workspace image allowance
        }
        [video] { $media_scope ->
            [overall] Overall video allowance
            [project] Project video allowance
            [alfonso] Fonso video allowance
           *[workspace] Workspace video allowance
        }
        [speech] { $media_scope ->
            [overall] Overall speech allowance
            [project] Project speech allowance
            [alfonso] Fonso speech allowance
           *[workspace] Workspace speech allowance
        }
        [transcription] { $media_scope ->
            [overall] Overall transcription allowance
            [project] Project transcription allowance
            [alfonso] Fonso transcription allowance
           *[workspace] Workspace transcription allowance
        }
       *[music] { $media_scope ->
            [overall] Overall music allowance
            [project] Project music allowance
            [alfonso] Fonso music allowance
           *[workspace] Workspace music allowance
        }
    }

# Fact value.
media_balance = { $limit } limit, { $left } left

# Fact value. The amount to reserve is not a second fee.
media_cost = Estimated { $estimate }, { $reserve } to reserve

# Fact value. How long a video or a recording is. It can stand alone or follow after a comma.
media_length = { $duration }

# Fact label. The scope says whose limit or allowance this is.
media_limit = { $period ->
        [day] { $scope ->
            [overall] Overall daily limit
            [sign_in] Sign-in daily limit
            [project] Project daily limit
           *[alfonso] Fonso daily limit
        }
       *[month] { $scope ->
            [overall] Overall monthly limit
            [sign_in] Sign-in monthly limit
            [project] Project monthly limit
           *[alfonso] Fonso monthly limit
        }
    }

# Sentence in the question. The estimate and the amount reserved are different.
media_reservation = Estimated cost { $estimate }, { $reserve } to reserve.

# Fact value. Width and height of an image or a video in pixels.
media_size = { $width } × { $height }

# Card title.
media_title = Allow spending for media?

# Fact label. The AI model used to make the output.
model = Model

# Fact label.
monthly_limit = Monthly limit

# Fact value. What the media request makes. Not every piece is a song.
music_pieces = { $count ->
        [one] { $count } piece of music
       *[other] { $count } pieces of music
    }

# Fact label. Introduces the reason for a media approval.
need_approval = Why approval is needed

# Reason in the question and the value of the reason fact.
no_allowance = No allowance set.

# Fact value. No price is known for this request. This does not mean free.
not_known = Not known

# Fact label. The scope says whose limit or allowance this is.
other_limit = { $period ->
        [day] { $scope ->
            [overall] Overall daily limit
            [sign_in] Sign-in daily limit
            [project] Project daily limit
           *[alfonso] Fonso daily limit
        }
       *[month] { $scope ->
            [overall] Overall monthly limit
            [sign_in] Sign-in monthly limit
            [project] Project monthly limit
           *[alfonso] Fonso monthly limit
        }
    }

# Fact label. The item to make, such as a video.
output = Output

# Fact label.
paid_month = Paid this month

# Fact label.
paid_today = Paid today

# Fact label. Estimated charges for reported work that has no final price yet.
pending_price = Estimated, price pending

# Fact label. The price of this request, not a budget.
price = Price

# Sentence in the question.
price_unknown = The price of this request isn’t known.

# Fact label. The service that makes the output.
provider = Provider

# Sentence in the question.
request_cost = This request could cost { $amount }.

# Card title.
request_title = Allow this request to exceed a spending limit?

# Fact label. Money held for open requests, not yet spent.
reserved = Reserved

# Sentence in the question. The rise includes a previous reservation, not just this request.
restored_reservation = Counting the earlier reservation for this work, the total would rise by { $amount }.

# Sentence in the question. The agent is the one waiting for the result of the search.
resume_search = If the agent has stopped waiting, it runs when the agent resumes it.

# Reason in the question and the value of the reason fact.
rule_asks = A media rule requires approval.

# Sentence in the question.
run_above_limit = { $period ->
        [day] Allow this run to go up to { $extra } over the limit today?
       *[month] Allow this run to go up to { $extra } over the limit this month?
    }

# Sentence in the question. Spending already exceeds the limit, so extra is measured from the current total.
run_above_total = { $period ->
        [day] Allow this run to go up to { $extra } above the current total of { $total } today?
       *[month] Allow this run to go up to { $extra } above the current total of { $total } this month?
    }

# Card title. Spending already exceeds the limit, so extra is measured from the current total.
run_from_total = Allow this run up to { $extra } above { $total }?

# Card title.
run_over_limit = Allow this run up to { $extra } over the limit?

# Card title.
run_title = Allow up to { $extra } extra for this run?

# Sentence in the question.
search_resume = Otherwise, that program must resume the same search.

# Sentence in the question. The quoted phrase is the label of the allow_once button.
search_waiting = “Allow once” runs this search if the program that requested it is still waiting.

# Fact value. Sound files in which an AI voice reads a text aloud, not recordings of a person.
speech_clips = { $count ->
        [one] { $count } speech clip
       *[other] { $count } speech clips
    }

# Card title.
spending_limit = Spending limit

# Fact value. How long the text is that an AI voice reads aloud: letters, spaces and marks, not words.
spoken_characters = { $count ->
        [one] { $count } character
       *[other] { $count } characters
    }

# Sentence in the question.
step_above_limit = { $period ->
        [day] Allow only this step, { $extra } over the limit today?
       *[month] Allow only this step, { $extra } over the limit this month?
    }

# Sentence in the question. Spending already exceeds the limit, so extra is measured from the current total.
step_above_total = { $period ->
        [day] Allow only this step, { $extra } above the current total of { $total } today?
       *[month] Allow only this step, { $extra } above the current total of { $total } this month?
    }

# Sentence in the question.
step_cost = The next step could cost { $amount }.

# Card title. Spending already exceeds the limit, so extra is measured from the current total.
step_from_total = Allow this step up to { $extra } above { $total }?

# Card title.
step_over_limit = Allow this step up to { $extra } over the limit?

# Card title.
step_title = Allow { $extra } extra for this step?

# Name of the module asking the question.
tracker = { -spending-tracker }

# Fact value. Written texts of what is said in a recording.
transcripts = { $count ->
        [one] { $count } transcript
       *[other] { $count } transcripts
    }

# Fact value. What the media request makes. The length and the size can follow after a comma.
videos = { $count ->
        [one] { $count } video
       *[other] { $count } videos
    }
