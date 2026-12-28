# Title for a new pick for a named Fonso. Do not imply the change already happened.
pick-fonso = Change { $fonso } to { $model }?

# Title for a new pick in a chat without a named Fonso. Do not invent a name.
pick-chat = Change this chat to { $model }?

# Title and row when the accepted change waits for all the current work. Not the next step.
wait-turn = { $model } at the end of the turn

# Title and row when the accepted change waits for the next model request. Not the next turn.
wait-step = { $model } from the next step

# Title when an accepted change was tried but did not happen. The old model is still running.
failed-title = Not changed to { $model }

# Row after a failed change. The reason is a whole sentence; the next turn tries, not necessarily succeeds.
failed-row = Not changed to { $model }: { $why } The next turn tries it again.

# First line of a failed change for which the reason could not be read. Do not guess why.
failed-unknown = Why it didn’t change isn’t known.

# While the cost reading is pending. Do not say that the change itself is underway.
checking = Checking what the change costs…

# When the reading is replaced because another turn began. Do not show earlier costs.
checking-new-turn = A new turn has begun. Checking what the change costs…

# If there are no readable cost lines. Unknown is not free.
unknown = What the change costs isn’t known.

# Past thoughts for a named Fonso. Only thoughts are lost, not the work or the conversation.
reasoning-fonso = { $fonso }’s thoughts so far are lost, because { $model } can’t read them. What it said and did stays.

# Past thoughts in a chat without a named Fonso. Only thoughts are lost, not the work or the conversation.
reasoning-chat = The model’s thoughts so far are lost, because { $model } can’t read them. What it said and did stays.

# Additional thoughts about the open step; only below the button for the next model request. Not loss of work.
turn-reasoning = The thoughts about the work in hand are lost, too.

# If rereading is needed and billing is unknown. The number is an upper bound, not a charge.
cache = The conversation is read again once: up to { $tokens } tokens.

# If rereading uses a named plan. The number is an upper bound, not a charge.
cache-named-plan = The conversation is read again once: up to { $tokens } tokens of your { $plan } plan.

# If rereading uses a plan without a name. The number is an upper bound, not a charge.
cache-plan = The conversation is read again once: up to { $tokens } tokens of your plan.

# If rereading is billed and its price is known. Keep both “up to” and “about”; neither is an exact charge.
cache-price = The conversation is read again once: up to { $tokens } tokens, about { $price }.

# If rereading is billed but the price is unknown. Do not guess a price or omit the upper bound.
cache-paid = The conversation is read again once: up to { $tokens } tokens, which you pay for.

# If rereading is needed, but nobody knows how much it is. Billing is unknown, too. Do not say that it is little or free.
cache-no-size = The conversation is read again once.

# If rereading uses a named plan, but nobody knows how much it is.
cache-no-size-named-plan = The conversation is read again once, using your { $plan } plan.

# If rereading uses a plan without a name, but nobody knows how much it is.
cache-no-size-plan = The conversation is read again once, using your plan.

# If rereading is billed, but nobody knows how much it is. The person must read that it costs money.
cache-no-size-paid = The conversation is read again once, which you pay for.

# When the chat is too long for the new model. Do not promise a summary or loss of the person's work.
too-long = The chat is shortened first, because { $model } can’t read all of it at once.

# Cost when only pictures are unreadable. Do not say that they are deleted.
pictures = { $pictures ->
    [one] { $model } can’t read { $pictures } picture in this chat.
   *[other] { $model } can’t read { $pictures } pictures in this chat.
}

# Cost when only files are unreadable. Do not say that they are deleted.
files = { $files ->
    [one] { $model } can’t read { $files } file in this chat.
   *[other] { $model } can’t read { $files } files in this chat.
}

# Cost when both pictures and files are unreadable. Do not say that they are deleted.
pictures-and-files = { $pictures ->
    [one] { $files ->
        [one] { $model } can’t read { $pictures } picture and { $files } file in this chat.
       *[other] { $model } can’t read { $pictures } picture and { $files } files in this chat.
    }
   *[other] { $files ->
        [one] { $model } can’t read { $pictures } pictures and { $files } file in this chat.
       *[other] { $model } can’t read { $pictures } pictures and { $files } files in this chat.
    }
}

# Cost when the picked effort isn't offered. Quote both effort names; do not imply the model was changed.
effort = { $model } has no “{ $from }”. It works with “{ $to }” instead.

# Unavailable cost with a full reason after the colon. Do not make it sound permanent.
unavailable = { $model } can’t work at the moment: { $why }

# Unavailable cost without a readable reason. Do not invent one.
unavailable-unknown = { $model } can’t work at the moment.

# First sheet line if the turn is held by the current model's limit. The time may include a date.
limit-at = This turn is waiting for { $model }’s limit to reset at { $when }.

# First sheet line for a limit with no reset time. Do not promise when the turn resumes.
limit-unknown = This turn is waiting for { $model }’s limit to reset.

# Button for the next model request. It does not interrupt a request already on its way.
now = Apply now

# First below Apply now or Try again now unless held by a limit. The current step, not the whole turn, finishes first.
now-step = The step that’s running now finishes first.

# Below Apply now when the current model is held by a limit. Promise an attempt, not that the new model can work.
now-tries = The turn tries { $model } now instead of waiting.

# Button to change when all the current work ends. Not the next message or step.
after-turn = Apply at the end of the turn

# Below Apply at the end of the turn in the ordinary case. Do not say the old model is interrupted.
after-finishes = { $model } finishes what it’s doing.

# Below Apply at the end of the turn when held by a known reset. Do not put this below Apply now.
after-waits-at = The turn waits until { $when }.

# Below Apply at the end of the turn when the reset time is unknown. Do not guess a time.
after-waits = The turn waits for the limit to reset.

# Below Apply at the end of the turn when the picked model is unavailable then. Do not promise success.
after-tries = The next turn tries { $model }.

# Button if the turn ended while the sheet was open. Do not imply that anything has been sent.
change = Change to { $model }

# Button and direct spoken row action to take back a waiting change. Name the model that is still running.
keep = Keep { $model }

# Button to read the costs again. It must not sound like it applies the change.
try-again = Check the costs again

# Button for retrying the failed change at the next model request. Not a button to read the costs.
try-again-now = Try again now

# Button to dismiss an unsent pick without changing anything.
cancel = Cancel

# Button to dismiss the sheet without changing the existing choice.
close = Close

# Below Close after a failed change. Do not say that closing cancels it or promise success next turn.
tries-again = The next turn tries it again.
