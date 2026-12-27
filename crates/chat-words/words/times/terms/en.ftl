### Calendar names used in short dates and reset times in chat.

# The short forms of the months, e.g. “Oct” in “24 Oct”.
-chat-month-short = { $word ->
    [jan] Jan
    [feb] Feb
    [mar] Mar
    [apr] Apr
    [may] May
    [jun] Jun
    [jul] Jul
    [aug] Aug
    [sep] Sep
    [oct] Oct
    [nov] Nov
   *[dec] Dec
}

# The short names of days of the week, e.g. “Fri” in “on Fri at 00:00”.
-chat-weekday-short = { $word ->
    [mon] Mon
    [tue] Tue
    [wed] Wed
    [thu] Thu
    [fri] Fri
    [sat] Sat
   *[sun] Sun
}
