welcome = Yeniden hoş geldiniz, { $name }.
keys-saved = { -vault } içinde { $provider } için { $count } anahtar kayıtlı.
    .short = { $count } anahtar
    .help = Kullanmadıklarınızı kaldırın.
turned = { $whom }, { $who } tarafından soruldu.
# Test-only copies fill out the language so the translated cases above can be exercised.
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
vaults = The vault door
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
driver-old = The driver is too old.
    .help = Install a newer one.
wait = Time left: { COUNTDOWN($until) }.
this-device = Use { WORDS($device, -another-device) }.
device-title = { $device ->
    [phone] Phone
   *[other] Computer
}
