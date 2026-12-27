today = Aujourd’hui
yesterday = Hier
date = { $day ->
    [1] 1er { WORDS($month, -chat-month-short) }
   *[other] { NUMBER($day) } { WORDS($month, -chat-month-short) }
}
date_with_year = { $day ->
    [1] 1er { WORDS($month, -chat-month-short) } { $year }
   *[other] { NUMBER($day) } { WORDS($month, -chat-month-short) } { $year }
}
clock_minute = { $hour_digits }:{ $minute_digits }
clock_second = { $hour_digits }:{ $minute_digits }:{ $second_digits }
dated_clock = { $date } { $clock }
call_dated_clock = { $date } à { $clock }
weekday_name = { WORDS($weekday, -chat-weekday-short) }
span_milliseconds = { $milliseconds } ms
span_seconds = { $seconds } s
span_minutes_seconds = { NUMBER($minute_count) } min { $second_digits } s
span_hours_minutes = { NUMBER($hour_count) } h { $minute_digits } min
voice_minutes = { NUMBER($minutes) } min
voice_hours = { NUMBER($hours) } h
voice_hours_minutes = { NUMBER($hours) } h { NUMBER($minutes) } min
retry_minutes_seconds = { NUMBER($minutes) } min { NUMBER($seconds) } s
size = { $size_unit ->
    [bytes] { $amount } o
    [kilo] { $amount } Ko
    [mega] { $amount } Mo
    [giga] { $amount } Go
   *[tera] { $amount } To
}
size_suffix = { $size_unit ->
    [bytes] o
    [kilo] Ko
    [mega] Mo
    [giga] Go
   *[tera] To
}
dollar_amount = { $dollars },{ $cents } $
