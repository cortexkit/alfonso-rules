### Words for the spending approval.
### Say whether an amount is an estimate, a reservation or a limit, not what the person ultimately pays. The request is not a lasting allowance.

# Media a day — in the amount the allowance or limit covers.
# $amount: $0.04.
media_a_day = { $amount } a day

# Media a month — in the amount the allowance or limit covers.
# $amount: $0.04.
media_a_month = { $amount } a month

# Media a project — in the spending approval.
media_a_project = A project

# Media a provider — in the spending approval.
# $device: the phone, tablet or computer showing the page.
media_a_provider = a provider { WORDS($device, -this-device) } doesn’t know

# Media a sign in — in the spending approval.
media_a_sign_in = A sign-in

# Media a workspace — in the spending approval.
media_a_workspace = A workspace

# Media all — in which media a rule covers.
media_all = All generated media

# Media ask every time — in the explanation of why the person is asked to approve spending.
media_ask_every_time = Ask every time

# Media asked by — in the spending approval.
media_asked_by = Why you’re asked

# Media cost — in the spending approval.
media_cost = Cost

# Media cost short — in the cost shown first in the system prompt.
# $amount: $0.04.
media_cost_short = Cost: { $amount }

# Media default ask — in the explanation of why the person is asked to approve spending.
media_default_ask = No allowance set · Ask every time (default)

# Media estimate short — in the cost shown first in the system prompt.
# $amount: $0.04; $reserved: a value supplied by the request, such as “work”.
media_estimate_short = Estimate: { $amount } · To reserve: { $reserved }

# Media estimated cost — in the spending approval.
media_estimated_cost = Estimated cost

# Media everyone — in the spending approval.
media_everyone = Everyone

# Above the rows listing the crossed rules. $allowances and $limits are counts, such as 2 allowances and 1 limit.
# This describes the request, not permission to spend beyond the rules.
media_exceeds = { $allowances ->
    [0] { $limits ->
        [1] This request exceeds a spending limit.
       *[other] This request exceeds { $limits } spending limits.
    }
    [1] { $limits ->
        [0] This request exceeds an allowance.
        [1] This request exceeds an allowance and a spending limit.
       *[other] This request exceeds an allowance and { $limits } spending limits.
    }
   *[other] { $limits ->
        [0] This request exceeds { $allowances } allowances.
        [1] This request exceeds { $allowances } allowances and a spending limit.
       *[other] This request exceeds { $allowances } allowances and { $limits } spending limits.
    }
}

# Media images — in the spending approval.
media_images = Images

# Media left — in the amount still left under a rule.
# $amount: $0.04.
media_left = { $amount } left

# Media may cost more — in the spending approval.
media_may_cost_more = The provider may charge more than the reserved amount.

# Media model — in the spending approval.
media_model = Model

# Name of the Fonso covered by a spending limit, beside the kind of media it covers.
# $fonso can be Juniper or unnamed. The label does not say that the Fonso has permission to spend.
media_fonso_label = { $fonso ->
    [unnamed] A Fonso
   *[other] { $fonso }
}

# Media music — in the spending approval.
media_music = Music

# Media one off — in the amount the allowance or limit covers.
# $amount: $0.04.
media_one_off = One-off { $amount }

# Media only this one — in the spending approval.
media_only_this_one = Approve once covers this request only.

# Media other — in which media a rule covers.
media_other = Other media

# Media speech — in the spending approval.
media_speech = Speech

# Media spending limit — in the explanation of why the person is asked to approve spending.
media_spending_limit = Spending limit

# Media to reserve — in the spending approval.
# $amount: $0.04; $reserved: a value supplied by the request, such as “work”.
media_to_reserve = { $amount } · { $reserved } to reserve

# Media transcription — in the spending approval.
media_transcription = Transcription

# Media unshown — in an amount the app cannot show.
# $device: the phone, tablet or computer showing the page.
media_unshown = Can’t be shown on { WORDS($device, -this-device) }

# Media video — in the spending approval.
media_video = Video

# Media wants — in the question above the answer buttons.
# $output: one 10-second video, the description from the request; $fonso: Juniper, or unnamed.
media_wants = { $fonso ->
    [unnamed] A Fonso wants to make “{ $output }”
   *[other] { $fonso } wants to make “{ $output }”
}

# Media wants unnamed — in the question above the answer buttons.
# $fonso: Juniper, or unnamed.
media_wants_unnamed = { $fonso ->
    [unnamed] A Fonso wants to make generated media
   *[other] { $fonso } wants to make generated media
}

# Spending for — in the list of whose spending the request would count against.
# $fonso: Juniper or an unnamed Fonso.
spending_for = For { $fonso }
