post_sending = Sending…

cant_reach = { $computer ->
     [here] Can’t reach this computer
     [unnamed] Can’t reach that computer
    *[other] Can’t reach { $computer }
}

post_cant_reach_text = { $computer ->
     [here] Alfonso can’t connect to a service on this computer. It keeps trying.
     [unnamed] { WORDS($device, -this-device-first) } can’t connect to that computer right now. It keeps trying, and the message sends when it gets through.
    *[other] { WORDS($device, -this-device-first) } can’t connect to { $computer } right now. It keeps trying, and the message sends when it gets through.
}

post_offline = No internet connection

post_offline_text = { WORDS($device, -this-device-first) } is offline. The message sends when you’re back online.

post_not_ready = { $computer ->
     [here] This computer isn’t ready
     [unnamed] That computer isn’t ready
    *[other] { $computer } isn’t ready
}

post_not_ready_text = { $computer ->
     [here] A service on this computer is starting or busy. The message sends when it’s ready.
     [unnamed] A service on that computer is starting or busy. The message sends when it’s ready.
    *[other] A service on { $computer } is starting or busy. The message sends when it’s ready.
}

# $reason is what the computer has said itself, in whole sentences. Nobody knows when it’s over.
post_sends_when_it_can = { $reason } The message sends as soon as it can.

post_computer_restored = { $computer ->
     [here] This computer is being brought back from a backup
     [unnamed] That computer is being brought back from a backup
    *[other] { $computer } is being brought back from a backup
}

post_computer_restored_text = Your message goes out when that’s done.

# A try is still unconfirmed. A later refusal or loss of contact does not settle it.
post_dropped = No confirmation yet

post_dropped_text = It may have arrived already. { WORDS($device, -this-device-first) } keeps trying, and the Fonso won’t get it twice.

post_dropped_room = It may have arrived already. { WORDS($device, -this-device-first) } keeps trying, and it won’t appear twice.

post_waiting_fonso = Waiting for the Fonso

post_place_text = { WORDS($device, -this-device-first) } is finding out which computer { $recipient } is on.

post_move_text = { $recipient } is moving. Your message goes out once the move is done.

post_agree = { $recipient } is on another computer now

post_agree_text = { $computer ->
     [here] This message was written for another computer. Send it to { $recipient } on this computer?
     [unnamed] This message was written for another computer. Send it to { $recipient } on the computer it’s on now?
    *[other] This message was written for another computer. Send it to { $recipient } on { $computer }?
}

post_waiting_account = Waiting for an account

post_waiting_models = Waiting for the AI model list

# $reason is a whole sentence. $time can be a time of day or include a date.
post_keeps_trying = { $reason } Alfonso keeps trying until { $time }.

# The computer names the next try, not a time of delivery.
post_sends_at = { $reason } Next try: { $time }.

short_limit = Usage limit reached.
short_busy = The account is busy.
short_no_account = No account is free yet.

post_limit = The Fonso’s account is at its usage limit.

post_busy_account = The Fonso’s account is busy with other replies.

post_no_account_now = No account can take this message yet.

post_busy = { $computer ->
     [here] A service on this computer is starting or busy.
     [unnamed] A service on that computer is starting or busy.
    *[other] A service on { $computer } is starting or busy.
}

post_models_withdrawn = CortexKit no longer trusts its list of AI models.

post_models_unchecked = { $computer ->
     [here] This computer can’t check the list of AI models right now.
     [unnamed] That computer can’t check the list of AI models right now.
    *[other] { $computer } can’t check the list of AI models right now.
}

post_models_changed = The list of AI models has just changed.

post_models_other = The list of AI models can’t be used right now.

post_files = Sending its files…

post_storage = { WORDS($device, -this-device-first) } can’t save anything right now

post_storage_text = The message can’t leave until it’s saved.

post_restarting = The Fonso’s program is restarting. Your message waits for it.

post_vault = { $computer ->
     [here] The { -credential-vault } on this computer can’t be reached right now.
     [unnamed] The { -credential-vault } on that computer can’t be reached right now.
    *[other] The { -credential-vault } on { $computer } can’t be reached right now.
}

post_waiting_asleep = This waits until { $recipient } wakes up.

post_vault_blocked = { $computer ->
     [here] The { -credential-vault } on this computer is locked or still starting.
     [unnamed] The { -credential-vault } on that computer is locked or still starting.
    *[other] The { -credential-vault } on { $computer } is locked or still starting.
}

post_restore_wait = { $reason } Your message goes out when the chat is back.

post_reply_wait = { $reason } Your message goes out when the reply goes on.

post_spend_check = Waiting: your spending can’t be checked right now.

post_hub = Waiting for the shared room’s computer

post_taken_waits = { $computer ->
     [here] This computer has it and gives it to { $recipient } as soon as it can.
     [unnamed] That computer has it and gives it to { $recipient } as soon as it can.
    *[other] { $computer } has it and gives it to { $recipient } as soon as it can.
}

details_paused = Paused
