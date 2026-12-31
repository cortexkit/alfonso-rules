# Asked before pairing with target and ending the pairing with old. Key is the target's short fingerprint and digits must match. Access says what else the pairing allows; answers says whether Alfonso can answer confirmations on the target. Introduces says whether the question includes pairing with the person's other computers; others is their count.
pair_computer_replacing = { $access ->
    [add_devices] Pair this computer with "{ $target }" (key { $key }) instead of "{ $old }"? It may then add your phones and Alfonso, to use sign-ins and keys and confirm things here.
    [add_computers] Pair this computer with "{ $target }" (key { $key }) and end the pairing with "{ $old }"? It may then add other computers here. They share like one you pair by hand.
    [alfonso] Pair this computer and Alfonso with "{ $target }" (key { $key }) instead of "{ $old }"? Alfonso can then use it{ $answers ->
        [yes] { " " }and answer its confirmations
       *[no] { "" }
    }.
   *[pair_only] Pair this computer with "{ $target }" (key { $key }) and end the pairing with "{ $old }"?
    } { $introduces ->
    [some] { $others ->
        [one] "{ $target }" is then also paired with your other computer.
       *[other] "{ $target }" is then also paired with your { $others } other computers.
    }{ " " }
   *[none] { "" }
    }{ $access ->
    [pair_only] Only if both computers show the code { $digits }.
    [alfonso] Only if both computers show the code { $digits }.
   *[add_devices] Only if both show { $digits }.
    }

# Asked before pairing with target and ending the pairing with old. Yes also lets the target add computers that share like it, and phones and Alfonso to use sign-ins and keys and confirm here. Key is the target's short fingerprint and digits must match.
pair_computer_replacing_and_add_devices_and_computers = Pair with "{ $target }" (key { $key }) instead of "{ $old }"? It may add computers sharing like it, and phones and Alfonso to use sign-ins and keys and confirm here. Only if both show { $digits }.

# Asked before pairing with target and ending the pairing with old. Yes also lets Alfonso use the target and lets the target add computers here sharing like it. Answers says whether Alfonso can answer its confirmations. Key is the target's short fingerprint and digits must match. Introduces says whether the question includes pairing with the person's other computers; others is their count.
pair_computer_replacing_with_alfonso_and_add_computers = Pair with "{ $target }" (key { $key }) instead of "{ $old }"? Alfonso can use it{ $answers ->
    [yes] { " " }and answer its confirmations
   *[no] { "" }
    }. It may add computers here sharing like it. { $introduces ->
    [some] { $others ->
        [one] "{ $target }" is then also paired with your other computer.
       *[other] "{ $target }" is then also paired with your { $others } other computers.
    }{ " " }
   *[none] { "" }
    }Only if both show { $digits }.
