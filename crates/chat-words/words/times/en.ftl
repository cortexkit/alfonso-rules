### Calendar labels and times in chat. Short time units have to fit beside a call.

# The heading in a call transcript when the call took place on this calendar day.
today = Today

# The heading in a call transcript when the call took place on the calendar day before this one.
yesterday = Yesterday

# The short date shown beside a message from another day of this year, e.g. 3 Oct.
# $day: the day of the month, not padded with a zero. $month: the name of the month.
date = { NUMBER($day) } { WORDS($month, -chat-month-short) }

# The short date for a message from another calendar year, e.g. 3 Oct 2025.
# $year: the four-digit year. $day: the day of the month. $month: the name of the month.
date_with_year = { NUMBER($day) } { WORDS($month, -chat-month-short) } { $year }

# The hour on the computer's clock, e.g. 14:06. Each supplied number has two digits.
clock_minute = { $hour_digits }:{ $minute_digits }

# The hour on the computer's clock, with seconds for the transcript log, e.g. 14:06:05.
# All three numbers have two digits.
clock_second = { $hour_digits }:{ $minute_digits }:{ $second_digits }

# A chat timestamp for another day, e.g. 3 Oct 14:06 or 3 Oct 2025 14:06:05.
# $date: the full displayed date. $clock: the time, possibly with seconds.
dated_clock = { $date } { $clock }

# Under the heading of a voice-call transcript, e.g. Yesterday, 14:06.
# $date: a short date or the full label for today or yesterday. $clock: an hour and minute.
call_dated_clock = { $date }, { $clock }

# The short weekday name for a limit's reset time. It does not show a date.
weekday_name = { WORDS($weekday, -chat-weekday-short) }

# A duration of less than one second, e.g. 840 ms.
span_milliseconds = { $milliseconds } ms

# A duration in seconds, e.g. 45 s or 3.2 s. The number can be fractional.
span_seconds = { $seconds } s

# The duration of a call of at least one minute, e.g. 2 m 05 s.
# $minute_count: minutes without a leading zero. $second_digits: two-digit seconds.
span_minutes_seconds = { NUMBER($minute_count) } m { $second_digits } s

# The duration of a call of at least one hour, e.g. 1 h 05 m.
# $hour_count: hours without a leading zero. $minute_digits: two-digit minutes.
span_hours_minutes = { NUMBER($hour_count) } h { $minute_digits } m

# A voice call's duration rounded down to whole minutes, e.g. 6 min.
voice_minutes = { NUMBER($minutes) } min

# A voice call's duration, e.g. 2 h. It has no additional whole minutes.
voice_hours = { NUMBER($hours) } h

# A voice call's duration, e.g. 1 h 12 min. Neither number has a leading zero.
voice_hours_minutes = { NUMBER($hours) } h { NUMBER($minutes) } min

# The wait until retrying, e.g. 1 min 5 s. Seconds do not have a leading zero.
retry_minutes_seconds = { NUMBER($minutes) } min { NUMBER($seconds) } s

# A formatted file size. $amount is the rounded value, including any fractional part, e.g. 4.1.
# The measurements use powers of 1,000, not powers of 1,024.
size = { $size_unit ->
    [bytes] { $amount } B
    [kilo] { $amount } KB
    [mega] { $amount } MB
    [giga] { $amount } GB
   *[tera] { $amount } TB
}

# The suffix for a file-size field, where the digits are shown separately.
size_suffix = { $size_unit ->
    [bytes] B
    [kilo] KB
    [mega] MB
    [giga] GB
   *[tera] TB
}

# Money shown in the Spending Tracker and in notices about spending. The amount is in US dollars.
# $dollars: the already grouped whole number, e.g. 1,234. $cents: two digits, e.g. 05.
dollar_amount = ${ $dollars }.{ $cents }
