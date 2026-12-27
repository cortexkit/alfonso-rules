today = Heute
yesterday = Gestern
date = { NUMBER($day) }. { WORDS($month, -chat-month-short) }
date_with_year = { NUMBER($day) }. { WORDS($month, -chat-month-short) } { $year }
clock_minute = { $hour_digits }:{ $minute_digits }
clock_second = { $hour_digits }:{ $minute_digits }:{ $second_digits }
dated_clock = { $date } { $clock }
call_dated_clock = { $date }, { $clock }
weekday_name = { WORDS($weekday, -chat-weekday-short) }
span_milliseconds = { $milliseconds } ms
span_seconds = { $seconds } s
span_minutes_seconds = { NUMBER($minute_count) } min { $second_digits } s
span_hours_minutes = { NUMBER($hour_count) } h { $minute_digits } min
voice_minutes = { NUMBER($minutes) } min
voice_hours = { NUMBER($hours) } h
voice_hours_minutes = { NUMBER($hours) } h { NUMBER($minutes) } min
retry_minutes_seconds = { NUMBER($minutes) } min { NUMBER($seconds) } s
size = { $size_unit ->
    [bytes] { $amount } B
    [kilo] { $amount } KB
    [mega] { $amount } MB
    [giga] { $amount } GB
   *[tera] { $amount } TB
}
size_suffix = { $size_unit ->
    [bytes] B
    [kilo] KB
    [mega] MB
    [giga] GB
   *[tera] TB
}
dollar_amount = { $dollars },{ $cents } $
