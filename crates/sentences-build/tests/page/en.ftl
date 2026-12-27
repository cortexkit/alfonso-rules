# Sentences without a list: the functions in words.rs are made from this file.

welcome = Welcome back, { $name }.
keys-saved = { $count ->
        [0] No keys are saved for { $provider }
        [one] One key is saved for { $provider }
       *[other] { $count } keys are saved for { $provider }
    } in the { -vault }.
    .short = { NUMBER($count) } keys
    .help = Remove what you don’t use.
turned = { $who } asked { $whom }.
ends = It ends on { DAY($at) }, in { LEFT($at) }.
sign-in-over = { $reason ->
        [ended] The sign-in has ended.
        [taken-back] The sign-in was taken back.
       *[other] The sign-in is gone.
    }
answered = { $computer ->
        [missing] Nobody answered.
        [unnamed] A computer that you didn’t name answered.
       *[other] { $computer } answered.
    }
vaults = The { -vault(case: "possessive") } door
start = { $computer ->
        [here] Start it on this computer.
        [unnamed] Start it on that computer.
       *[other] Start it on { $computer }.
    }
maybe = { $n ->
        [missing] Some keys are old.
       *[other] { $n } keys are old.
    }
over = { $at ->
        [missing] It’s over.
       *[other] It’s over since { DAY($at) }.
    }
unreachable = The other computer can’t be reached.
    .help = Let CortexKit check itself.
    .command = ck doctor
driver-old = The driver is too old.
    .help = Install a newer one.
    .link = https://example.com/drivers?for=cards

wait = Time left: { COUNTDOWN($until) }.
this-device = Use { WORDS($device, -this-device) }.
device-title = { $device ->
    [phone] Phone
   *[computer] Computer
}
