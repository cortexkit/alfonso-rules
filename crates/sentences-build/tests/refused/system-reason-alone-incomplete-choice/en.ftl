sample = { $reason ->
    [ended] sign in again
   *[revoked] allow it again
}
    .alone = { $reason ->
       *[ended] Sign in again?
    }
