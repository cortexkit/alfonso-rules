today = Bugün
yesterday = Dün
date = { NUMBER($day) } { WORDS($month, -chat-month-short) }
date_with_year = { NUMBER($day) } { WORDS($month, -chat-month-short) } { $year }
clock_minute = { $hour_digits }:{ $minute_digits }
clock_second = { $hour_digits }:{ $minute_digits }:{ $second_digits }
dated_clock = { $date } { $clock }
call_dated_clock = { $date } { $clock }
weekday_name = { WORDS($weekday, -chat-weekday-short) }
span_milliseconds = { $milliseconds } ms
span_seconds = { $seconds } sn
span_minutes_seconds = { NUMBER($minute_count) } dk { $second_digits } sn
span_hours_minutes = { NUMBER($hour_count) } sa { $minute_digits } dk
voice_minutes = { NUMBER($minutes) } dk
voice_hours = { NUMBER($hours) } sa
voice_hours_minutes = { NUMBER($hours) } sa { NUMBER($minutes) } dk
retry_minutes_seconds = { NUMBER($minutes) } dk { NUMBER($seconds) } sn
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
dollar_amount = ${ $dollars },{ $cents }
