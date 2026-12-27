# The request is one to an AI model. What waits is the question whether it may cost more than the limit.
spending_approval_pending = This request is waiting for permission to spend more.
    .help = Review the pending approval.
spending_check_refused = The spending check didn’t allow this request.
    .help = Check the spending settings.
spending_limit = { $until ->
        [missing] A spending limit prevents this request.
       *[other] A spending limit prevents this request. The next period begins at { $until }.
    }
    .help = Check the limit or wait for the next spending period.
spending_totals_unavailable = Spending on other computers couldn’t be checked.
    .help = Check the connection on those computers.
