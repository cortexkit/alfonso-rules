today = 今天
yesterday = 昨天
date = { WORDS($month, -chat-month-short) }{ NUMBER($day) }日
date_with_year = { $year }年{ WORDS($month, -chat-month-short) }{ NUMBER($day) }日
clock_minute = { $hour_digits }:{ $minute_digits }
clock_second = { $hour_digits }:{ $minute_digits }:{ $second_digits }
dated_clock = { $date } { $clock }
call_dated_clock = { $date } { $clock }
weekday_name = { WORDS($weekday, -chat-weekday-short) }
span_milliseconds = { $milliseconds } 毫秒
span_seconds = { $seconds } 秒
span_minutes_seconds = { NUMBER($minute_count) } 分 { $second_digits } 秒
span_hours_minutes = { NUMBER($hour_count) } 小时 { $minute_digits } 分
voice_minutes = { NUMBER($minutes) } 分钟
voice_hours = { NUMBER($hours) } 小时
voice_hours_minutes = { NUMBER($hours) } 小时 { NUMBER($minutes) } 分
retry_minutes_seconds = { NUMBER($minutes) } 分 { NUMBER($seconds) } 秒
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
dollar_amount = ${ $dollars }.{ $cents }
