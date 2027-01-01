# Asked before adding and pairing a computer by code. Name is the new computer. Scope says if it works with just this computer or more; others counts the additional computers when scope is more. Another network adds a ten-minute wait. Replaces names a pairing that this one ends, when replacement is yes.
add_computer_to_account = Add "{ $name }"? It can use your sign-ins and keys, and works with this computer{ $scope ->
        [more] { $others ->
            [one] { " " }and one other
           *[other] { " " }and { $others } others
        }
       *[this_only] { "" }
    }.{ $network ->
        [other] { " " }It isn’t on your network, so it has to wait ten minutes.
       *[same] { "" }
    }{ $replacement ->
        [yes] { " " }It replaces "{ $replaces }".
       *[no] { "" }
    }

# Asked before taking this computer out of its account. Target is this computer's name. Warn when it is the main computer for others or the last device that can approve a new one.
leave_account_on_this_computer = Take "{ $target }" out of your account? It loses the shared sign-ins and keys, and its pairings end.{ $main ->
    [yes] { " " }It’s the main computer of your others.
   *[no] { "" }
    }{ $last_approver ->
    [yes] { " " }Afterwards, no device can approve a new one.
   *[no] { "" }
    }

leave_account_keeps_keys = Take "{ $target }" out of your account? Its pairings and shared sign-ins end. Saved keys stay on it.{ $main ->
    [yes] { " " }It’s the main computer of your others.
   *[no] { "" }
    }{ $last_approver ->
    [yes] { " " }Afterwards, no device can approve a new one.
   *[no] { "" }
    }

# Asked when a phone allowed a computer that was declined or unpaired here before. Yes pairs with target, the computer's name, whose displayed short fingerprint is key, and also lets it bring its own Alfonso. Introducer is the phone's name. Here says whether local_computer, this computer's name, is supplied.
pair_approved_computer = Pair { $here ->
    [named] "{ $local_computer }"
   *[this_computer] this computer
    } with "{ $target }" (key { $key })? "{ $introducer }" allowed it. The new one shares like one you pair by hand, and may bring its own Alfonso.

# Asked on receiving a request from a computer that vouches for another one. Yes pairs with target and also lets it bring its own Alfonso. Key is the target's displayed short key fingerprint. Introducer vouches for it. Here says whether local_computer, this computer's name, is supplied.
pair_introduced_computer_with_alfonso = Pair { $here ->
    [named] "{ $local_computer }"
   *[this_computer] this computer
    } with "{ $target }" (key { $key })? "{ $introducer }" vouches for it. The new one shares like one you pair by hand, and may bring its own Alfonso.

# Asked before showing a code on a computer that is not known to be fresh. Yes shows a code someone can use to add this computer to an account.
show_add_computer_code = Show the code for adding this computer to an account?
