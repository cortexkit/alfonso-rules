### Words for the spending approval.
### Say whether an amount is an estimate, a reservation or a limit, not what the person ultimately pays. The request is not a lasting allowance.

# Amount label on a daily allowance or limit, e.g. “$2.00 a day · $0.12 left”.
# $amount: the full allowed amount per day, e.g. $2.00, not the current request’s cost.
media_a_day = { $amount } a day

# Same amount label for a monthly allowance or limit. $amount: full amount per month, e.g. $3.00.
media_a_month = { $amount } a month

# Fallback project name beside Project or at the start of a scope row, e.g. “A project · Video”.
# The app knows a project is involved but cannot name it. Keep the capitalization of a label.
media_a_project = A project

# Fallback value after the model in “model · provider”, when the app cannot name the provider.
# $device: device showing the card, e.g. iPhone; the provider is not necessarily unknown to the other computer.
media_a_provider = a provider { WORDS($device, -this-device) } doesn’t know

# Start of a spending-limit row, e.g. “A sign-in · Spending limit”. The rule is scoped to a saved sign-in, not all accounts.
media_a_sign_in = A sign-in

# Fallback workspace name at the start of a scope row, e.g. “A workspace · Images”. The app cannot name the workspace.
media_a_workspace = A workspace

# Second part of a scope row, e.g. “Orchard · All generated media”. Covers every generated media kind, not all spending.
media_all = All generated media

# After the deciding rule’s scope, e.g. “Juniper · Video · Ask every time”. This is a rule that requires approval for each request.
media_ask_every_time = Ask every time

# Label beside the reason the tracker asked for permission, e.g. a matched rule, an exceeded limit, or the default.
media_asked_by = Why you’re asked

# Label beside the fixed cost of the media request, when there is no higher reservation amount to explain.
media_cost = Cost

# Short line at the start of a system prompt or list row: “Cost: $0.04 · on studio”.
# $amount: the cost, e.g. $0.04. Distinguish it from the two-amount form for an estimate and a higher reservation.
media_cost_short = Cost: { $amount }

# Value next to Why you’re asked when no allowance matches. This is the default, not a rule set by the person.
media_default_ask = No allowance set · Ask every time (default)

# Short line at the start of the system prompt or a list row when the reservation exceeds the estimate.
# $amount: estimated cost, e.g. $0.04; $reserved: amount held if approved, e.g. $0.05. Neither is a maximum the provider can charge.
media_estimate_short = Estimate: { $amount } · To reserve: { $reserved }

# Label beside the two amounts when the amount to be reserved is higher than the estimate.
media_estimated_cost = Estimated cost

# Start of a scope row, e.g. “Everyone · Images”. This rule covers all Fonsos, not just the requesting Fonso.
media_everyone = All Fonsos

# Heading above the rules this request exceeds, not permission to spend beyond them.
# $allowances and $limits: number of crossed media allowances and ordinary spending limits, e.g. 2 allowances and 1 limit.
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

# Kind labels used alone on a card or after the scope in a rule row, e.g. “Juniper · Images”.
# Images, Video, Music, Speech (text spoken aloud), and Transcription (speech as text) name the output kind, not an action or an amount.
media_images = Images

# Amount label for what remains under the rule, e.g. “One-off $2.00 · $0.12 left”.
# $amount: how much is left, e.g. $0.12, not an estimate of this request.
media_left = { $amount } left

# Warning by a yes when the reservation exceeds the estimate. The amount held is not a cap on what the provider may charge.
media_may_cost_more = The provider may charge more than the reserved amount.

# Label beside the model name and provider joined by a middle dot, e.g. “Harbour Video · Example Films”.
media_model = Model

# First part of a rule or limit’s scope, e.g. “Juniper · Video” or “A Fonso · Spending limit”.
# $fonso: Fonso whose spending the rule covers, e.g. Juniper, or unnamed. No claim that it can spend without asking.
media_fonso_label = { $fonso ->
    [unnamed] A Fonso
   *[other] { $fonso }
}

media_music = Music

# Amount label for an allowance with no daily or monthly renewal, e.g. “One-off $2.00 · $0.12 left”.
# $amount: full one-off allowance, e.g. $2.00, not what’s left.
media_one_off = One-off { $amount }

# Note beside the Approve once button. “This request” is only the one media generation, not all requests like it or a raised limit.
media_only_this_one = Approve once covers this request only.

# Fallback kind at the end of a rule row, e.g. “Juniper · Other media”. Do not broaden it to All generated media.
media_other = Other media

media_speech = Speech

# Value beside Why you’re asked for an ordinary spending limit, or after the scope in “Juniper · Spending limit”.
# Distinguish a spending limit from a rule about a particular media kind.
media_spending_limit = Spending limit

# Value beside Estimated cost when there is a higher reservation.
# $amount: estimate, e.g. $0.04; $reserved: what approval would set aside, e.g. $0.05. It’s a hold, not a spending cap.
media_to_reserve = { $amount } · { $reserved } to reserve

media_transcription = Transcription

# Fallback value for the reason or amounts of a spending rule when the app cannot show them.
# $device: device displaying the page, e.g. iPhone. The amount might exist; do not describe it as zero.
media_unshown = Can’t be shown on { WORDS($device, -this-device) }

media_video = Video

# Heading giving the requested output, not something already made.
# $fonso: the Fonso whose spend is requested, e.g. Juniper, or unnamed; $output: quoted description from the tracker, e.g. “one 10-second video”.
media_wants = { $fonso ->
    [unnamed] A Fonso wants to make “{ $output }”
   *[other] { $fonso } wants to make “{ $output }”
}

# Same heading without a readable output description. $fonso: e.g. Juniper, or unnamed. Do not invent a media kind or quantity.
media_wants_unnamed = { $fonso ->
    [unnamed] A Fonso wants to make generated media
   *[other] { $fonso } wants to make generated media
}

# Scope label below an ordinary spending request when the app can name whose spending it is.
# $fonso: the Fonso whose spending counts toward the limit, e.g. Juniper. Not necessarily the part that filed the card.
spending_for = For { $fonso }
