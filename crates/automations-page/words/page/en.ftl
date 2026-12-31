### The page of a phone with everything that Fonsos have set up to run by itself. "An automation" is one such thing, for example a reminder.

# Heading above the automations that wait for the person or have failed. The app draws headings in capitals, so they are written in capitals here.
needs_you = NEEDS YOU
# Heading above everything that is switched on.
running = RUNNING
# Heading above the paused automations of one kind.
paused_heading = PAUSED
# Heading above what comes today.
today_heading = TODAY
# Heading above what comes tomorrow.
tomorrow_heading = TOMORROW
# Heading above what comes on a day after tomorrow, for example in two weeks or next year.
later_heading = LATER
# Heading above the runs of one automation. A run is one time that it does its work.
runs_heading = RUNS

# At the right of one automation in the results of a search: this one is paused.
paused = Paused
# A row that opens the list of all paused automations. Their number stands beside it.
paused_list = Paused
# A row that opens the list of all removed automations.
removed_list = Removed
# A row that opens the list of what a Fonso can set up for the person: reminders, checks and so on.
can_set_up = What Fonsos can set up
# The only line of a page with nothing on it.
nothing_yet = No automations yet.

## Below the name of a kind, for example “Processor watch”: how many automations of that kind need the person, and why. Where $whole stands,
## it's the number of all of that kind that are on.

waits_for_approval = { $count ->
    [one] { $count } waits for your approval
   *[other] { $count } wait for your approval
}
waits_for_approval_of = { $count ->
    [one] { $count } of { NUMBER($whole) } waits for your approval
   *[other] { $count } of { NUMBER($whole) } wait for your approval
}
# They run, and a newer version of them waits.
waits_for_update = { $count ->
    [one] { $count } waits for you to approve an update
   *[other] { $count } wait for you to approve an update
}
waits_for_update_of = { $count ->
    [one] { $count } of { NUMBER($whole) } waits for you to approve an update
   *[other] { $count } of { NUMBER($whole) } wait for you to approve an update
}
# A key such as an API key, which the person adds.
waits_for_key = { $count ->
    [one] { $count } waits for a key
   *[other] { $count } wait for a key
}
waits_for_key_of = { $count ->
    [one] { $count } of { NUMBER($whole) } waits for a key
   *[other] { $count } of { NUMBER($whole) } wait for a key
}
waits_for_sign_in = { $count ->
    [one] { $count } waits for you to sign in
   *[other] { $count } wait for you to sign in
}
waits_for_sign_in_of = { $count ->
    [one] { $count } of { NUMBER($whole) } waits for you to sign in
   *[other] { $count } of { NUMBER($whole) } wait for you to sign in
}
failed = { $count ->
    [one] { $count } failed
   *[other] { $count } failed
}
failed_of = { $count ->
    [one] { $count } of { NUMBER($whole) } failed
   *[other] { $count } of { NUMBER($whole) } failed
}
# Nobody knows how a run ended, and the person says how it goes on.
needs_decision = { $count ->
    [one] { $count } needs your decision
   *[other] { $count } need your decision
}
needs_decision_of = { $count ->
    [one] { $count } of { NUMBER($whole) } needs your decision
   *[other] { $count } of { NUMBER($whole) } need your decision
}
# The computer switched them off by itself, not a person and not a Fonso.
stopped = { $count ->
    [one] { $count } stopped
   *[other] { $count } stopped
}
stopped_of = { $count ->
    [one] { $count } of { NUMBER($whole) } stopped
   *[other] { $count } of { NUMBER($whole) } stopped
}
# Their Fonso moved to another computer, and they are off since then.
stopped_by_move = { $count ->
    [one] { $count } stopped by a move
   *[other] { $count } stopped by a move
}
stopped_by_move_of = { $count ->
    [one] { $count } of { NUMBER($whole) } stopped by a move
   *[other] { $count } of { NUMBER($whole) } stopped by a move
}

## Below the name of a kind such as “Reminders”: when the next one of them comes.

# $time: a time of day, such as 18:00.
next_today = Next: today at { $time }
next_tomorrow = Next: tomorrow at { $time }
# $date: a short date, such as 4 Jan or 4 Jan 2027.
next_date = Next: { $date } at { $time }

## In the card with the runs of one automation.

# The label in front of “All fine” or “3 failed”. $count: how many runs are looked at.
last_runs = { $count ->
    [one] Last run
   *[other] Last { $count } runs
}
# None of these runs failed.
all_fine = All fine
# So many of these runs failed.
runs_failed = { $count ->
    [one] { $count } failed
   *[other] { $count } failed
}
# In place of the card.
never_ran = It hasn’t run yet.
