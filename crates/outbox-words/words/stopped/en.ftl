stop_title = Couldn’t be sent

stop_not_reached = Didn’t reach { $recipient }

stop_not_reached_sender_unknown = Didn’t reach the chat

stop_not_reached_room = { $room ->
     [missing] Didn’t reach the room
    *[other] Didn’t reach { $room }
}

stop_maybe = May not have arrived

stop_maybe_text = { $computer ->
     [here] This computer may already have this message. It disappears from here when the computer shows it arrived.
     [unnamed] That computer may already have this message. It disappears from here when the computer shows it arrived.
    *[other] { $computer } may already have this message. It disappears from here when the computer shows it arrived.
}

stop_busy_account = The Fonso’s account was busy with other replies.

stop_no_account_now = No account could take this message.

stop_busy = { $computer ->
     [here] A service on this computer was starting or busy.
     [unnamed] A service on that computer was starting or busy.
    *[other] A service on { $computer } was starting or busy.
}

stop_models_unchecked = { $computer ->
     [here] This computer couldn’t check the list of AI models.
     [unnamed] That computer couldn’t check the list of AI models.
    *[other] { $computer } couldn’t check the list of AI models.
}

stop_models_changed = The list of AI models changed before this message was sent.

# The named pause ends at this time. The app does not show a command that the outbox hasn't offered.
stop_until = { $reason } You can send the message again after { $time }.

stop_taken_back = Taken back

stop_taken_back_text = It won’t reach { $recipient }. The text and files are still here.

stop_too_long = { WORDS($device, -this-device-first) } couldn’t send it for a week and has stopped trying. You can send it again.

# Only for a Fonso: it answers at another computer, and the app cannot send there.
stop_moved = { $recipient } moved to another computer that { WORDS($device, -this-device) } can’t reach.

# For a chat or a room, whose address never changes.
stop_not_there = { $computer ->
     [here] { $recipient } isn’t on this computer any more.
     [unnamed] { $recipient } isn’t on that computer any more.
    *[other] { $recipient } isn’t on { $computer } any more.
}

stop_not_paired = Computer no longer paired

stop_not_paired_text = This message was for a computer that isn’t paired with { WORDS($device, -this-device) } any more. Edit it to send it again, or delete it.

stop_not_running = { $recipient } isn’t running any more.

stop_paused = { $recipient } is paused.

stop_spending_placement_changed = The spending check was for a different key or cost. Send it again to check the current cost.

stop_spend_check_unavailable = Your spending couldn’t be checked, so this wasn’t sent.

stop_no_program = { $program ->
     [missing] { $computer ->
             [here] This chat’s program isn’t installed on this computer. Install it, then send again.
             [unnamed] This chat’s program isn’t installed on that computer. Install it, then send again.
            *[other] This chat’s program isn’t installed on { $computer }. Install it, then send again.
        }
    *[other] { $computer ->
             [here] { $program } isn’t installed on this computer. Install it, then send again.
             [unnamed] { $program } isn’t installed on that computer. Install it, then send again.
            *[other] { $program } isn’t installed on { $computer }. Install it, then send again.
        }
}

stop_program_switched_off = { $program ->
     [missing] { $computer ->
             [here] This chat’s program is switched off on this computer. Switch it on, then send again.
             [unnamed] This chat’s program is switched off on that computer. Switch it on, then send again.
            *[other] This chat’s program is switched off on { $computer }. Switch it on, then send again.
        }
    *[other] { $computer ->
             [here] { $program } is switched off on this computer. Switch it on, then send again.
             [unnamed] { $program } is switched off on that computer. Switch it on, then send again.
            *[other] { $program } is switched off on { $computer }. Switch it on, then send again.
        }
}

stop_program_broken = { $program ->
     [missing] { $computer ->
             [here] This chat’s program doesn’t run on this computer. Repair it, then send again.
             [unnamed] This chat’s program doesn’t run on that computer. Repair it, then send again.
            *[other] This chat’s program doesn’t run on { $computer }. Repair it, then send again.
        }
    *[other] { $computer ->
             [here] { $program } doesn’t run on this computer. Repair it, then send again.
             [unnamed] { $program } doesn’t run on that computer. Repair it, then send again.
            *[other] { $program } doesn’t run on { $computer }. Repair it, then send again.
        }
}

stop_no_folder = { $path ->
     [missing] This chat’s folder isn’t there any more. Put it back, then send again.
    *[other] This chat works in { $path }, and that folder isn’t there any more. Put it back, then send again.
}

stop_vault = { $computer ->
     [here] The { -credential-vault } on this computer couldn’t be reached in time.
     [unnamed] The { -credential-vault } on that computer couldn’t be reached in time.
    *[other] The { -credential-vault } on { $computer } couldn’t be reached in time.
}

stop_restarted = { $recipient } was restarting and didn’t come back in time.

stop_host_file = The Fonso’s program can’t read a file in this message.

stop_host_setup = The Fonso’s program isn’t set up correctly.

stop_host_version = The Fonso’s program runs a version that isn’t supported.

stop_host_policy = A policy on the Fonso’s program doesn’t allow this message.

stop_host_other = The program that runs { $recipient } refused the message.

stop_archived = { $recipient } is archived.

stop_released = This chat is ending. It takes no new messages.

stop_released_at = This chat is ending. It takes no new messages. Deletion: { $time }.

stop_not_allowed = { $computer ->
     [here] This computer doesn’t let Alfonso send messages to this Fonso.
     [unnamed] That computer doesn’t allow { WORDS($device, -this-device) } to send messages to this Fonso.
    *[other] { $computer } doesn’t allow { WORDS($device, -this-device) } to send messages to this Fonso.
}

stop_not_allowed_room = You don’t have permission to do that here.

stop_runner = The program that runs this Fonso refused the message.

stop_invalid = { $computer ->
     [here] This computer couldn’t accept this message’s words or attachments.
     [unnamed] That computer couldn’t accept this message’s words or attachments.
    *[other] { $computer } couldn’t accept this message’s words or attachments.
}

stop_too_large = Message too large

stop_too_large_text = This message is too large to send. Shorten it or remove an attachment.

message_too_long = { $computer ->
     [here] Too long: { $size }, and this computer takes up to { $most }. Put the text into a file and attach it.
     [unnamed] Too long: { $size }, and that computer takes up to { $most }. Put the text into a file and attach it.
    *[other] Too long: { $size }, and { $computer } takes up to { $most }. Put the text into a file and attach it.
}

stop_conflict = { $computer ->
     [here] This computer refused this message because it already has it with other words or attachments. Edit it to send it as a new message.
     [unnamed] That computer refused this message because it already has it with other words or attachments. Edit it to send it as a new message.
    *[other] { $computer } refused this message because it already has it with other words or attachments. Edit it to send it as a new message.
}

stop_files = Attachment not accepted

stop_files_text = { $computer ->
     [here] This computer refused an attachment.
     [unnamed] That computer refused an attachment.
    *[other] { $computer } refused an attachment.
}

stop_file_too_large = File too large

stop_file_too_large_text = An attachment is too large.

stop_file_too_large_limit = { $computer ->
     [here] This computer takes files up to { $size }.
     [unnamed] That computer takes files up to { $size }.
    *[other] { $computer } takes files up to { $size }.
}

stop_file_no_space = { $computer ->
     [here] This computer has too little space for the file.
     [unnamed] That computer has too little space for the file.
    *[other] { $computer } has too little space for the file.
}

# This reason applies only if the file couldn't be put in the chat's project instead.
stop_file_not_taken = The model can’t read this kind of file, and the chat has no project folder for it.

stop_file_damaged = The file arrived damaged several times. Add it again before you send.

stop_file_lost = { $computer ->
     [here] This computer no longer had the file when the message came. Send the message again.
     [unnamed] That computer no longer had the file when the message came. Send the message again.
    *[other] { $computer } no longer had the file when the message came. Send the message again.
}

stop_file_not_permitted = { $computer ->
     [here] This computer isn’t allowed to save files in the project’s folder. Allow it for this project first.
     [unnamed] That computer isn’t allowed to save files in the project’s folder. Allow it for this project first.
    *[other] { $computer } isn’t allowed to save files in the project’s folder. Allow it for this project first.
}

stop_file_folder_changed = The project has another folder now. Add the file again before you send.

stop_file_folder_unsafe = { $computer ->
     [here] This computer doesn’t save files in the project’s folder, because the folder isn’t safe.
     [unnamed] That computer doesn’t save files in the project’s folder, because the folder isn’t safe.
    *[other] { $computer } doesn’t save files in the project’s folder, because the folder isn’t safe.
}

stop_file_gone = Attachment lost

stop_file_gone_text = The file is no longer on { WORDS($device, -this-device) }. Add it again before you send.

stop_too_many_files = Too many files

stop_too_many_files_text = This message has too many photos or files for this model. Remove some and send it again.

stop_files_too_large = Files too large

stop_files_too_large_text = Together the files are too large. Remove some and send it again.

stop_files_too_large_limit = Together the files can have up to { $size }. Remove some and send it again.

stop_room_closed = { $room ->
     [missing] The room has closed.
    *[other] { $room } has closed.
}

stop_not_in_room = { $room ->
     [missing] You’re no longer in this room.
    *[other] You’re no longer in { $room }.
}

stop_unknown = { $computer ->
     [here] This computer refused this message.
     [unnamed] That computer refused this message.
    *[other] { $computer } refused this message.
}

stop_model_gone = { $model ->
     [missing] This Fonso’s model isn’t available any more. Choose another model, then send again.
    *[other] { $computer ->
             [here] { $model } isn’t available on this computer any more. Choose another model, then send again.
             [unnamed] { $model } isn’t available on that computer any more. Choose another model, then send again.
            *[other] { $model } isn’t available on { $computer } any more. Choose another model, then send again.
        }
}

stop_model_no_sign_in = { $provider ->
     [missing] { $computer ->
             [here] No key or sign-in is left for this Fonso’s model. Add one on this computer or choose another model, then send again.
             [unnamed] No key or sign-in is left for this Fonso’s model. Add one on that computer or choose another model, then send again.
            *[other] No key or sign-in is left for this Fonso’s model. Add one on { $computer } or choose another model, then send again.
        }
    *[other] { $computer ->
             [here] No key or sign-in for { $provider } is left on this computer. Add one there or choose another model, then send again.
             [unnamed] No key or sign-in for { $provider } is left on that computer. Add one there or choose another model, then send again.
            *[other] No key or sign-in for { $provider } is left on { $computer }. Add one there or choose another model, then send again.
        }
}
