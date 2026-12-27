# Approval cards
add_with_reservation = Including the earlier reservation, this would add { $amount } to the total.
allow_once = Allow once
allow_run = Allow up to { $extra } extra
allow_search = Allow once runs this search.
amount = { $amount }
ask_once = Allow it once?
blocked_at = The spend stays blocked while the limit is reached.
blocked_media = The media request stays blocked without approval.
blocked_over = The spend stays blocked while it exceeds the limit.
blocked_request = The request stays blocked without approval.
blocked_step = The step stays blocked without approval.
cost = Cost
daily_limit = Daily limit
deny = Don’t allow
estimated_request = Estimated request cost
estimated_step = Estimated step cost
exceeds_allowance = This would exceed a media allowance.
exceeds_limit = This would exceed a spending limit.
extra_run = Extra for this run only
extra_step = Extra for this step only
limit_balance = { $limit } limit, { $counted } counted, { $left } left
limit_remaining = { $scope ->
        [overall] Your
        [sign_in] This sign-in’s
        [project] This project’s
       *[alfonso] This Fonso’s
    } { $limit } { $period ->
        [day] daily
       *[month] monthly
    } limit has { $left } left after reservations.
limit_used = { $scope ->
        [overall] Your
        [sign_in] This sign-in’s
        [project] This project’s
       *[alfonso] This Fonso’s
    } { $limit } { $period ->
        [day] daily
       *[month] monthly
    } limit is used up.
make_for = Make { $output } for { $amount }?
make_output = Make { $output }?
media_allowance = { $media_scope ->
        [overall] Overall
        [project] Project
        [alfonso] Fonso
       *[workspace] Workspace
    } { $kind ->
        [media] media
        [image] image
        [video] video
        [speech] speech
        [transcription] transcription
       *[music] music
    } allowance
media_balance = { $limit } limit, { $left } left
media_cost = Estimated { $estimate }, { $reserve } to reserve
media_limit = { $scope ->
        [overall] Overall
        [sign_in] Sign-in
        [project] Project
       *[alfonso] Fonso
    } { $period ->
        [day] day
       *[month] month
    } limit
media_reservation = Estimated cost { $estimate }, { $reserve } to reserve.
media_title = Approve media spending
model = Model
monthly_limit = Monthly limit
need_approval = Why approval is needed
no_allowance = No allowance set.
not_known = Not known
other_limit = { $scope ->
        [overall] Overall
        [sign_in] Sign-in
        [project] Project
       *[alfonso] Fonso
    } { $period ->
        [day] daily
       *[month] monthly
    } limit
output = Output
paid_month = Paid this month
paid_today = Paid today
pending_price = Estimated, price pending
price = Price
price_unknown = The price of this request isn’t known.
provider = Provider
request_cost = This request could cost { $amount }.
reserved = Reserved
resume_search = If the agent has stopped waiting, it runs when the agent resumes it.
rule_asks = A media rule requires approval.
run_above_limit = Allow this run to go up to { $extra } over the limit { $period ->
        [day] today
       *[month] this month
    }?
run_above_total = Allow this run to go up to { $extra } above the current total of { $total } { $period ->
        [day] today
       *[month] this month
    }?
run_title = Allow up to { $extra } extra for this run?
spending_limit = Spending limit
step_above_limit = Allow only this step, { $extra } over the limit { $period ->
        [day] today
       *[month] this month
    }?
step_above_total = Allow only this step, { $extra } above the current total of { $total } { $period ->
        [day] today
       *[month] this month
    }?
step_cost = The next step could cost { $amount }.
step_title = Allow { $extra } extra for this step?
tracker = Spending Tracker
