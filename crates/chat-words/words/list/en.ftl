### Words around the chat list and under messages. Longer explanations have room to wrap.

# This particular part is unavailable, rather than the whole chat.
unreadable_part = This part of the chat can’t be read.

# The app does not understand the format of this chat entry.
unsupported_part = This version of Alfonso can’t show this.

# A failed turn produced no reply.
failed_no_reply = Failed, no reply

# A divider where another AI model starts replying, not an instruction. $model is its unchanged name.
model_changed = Now { $model }

# An interrupted reply stopped before the model received this part.
stopped_without_part = Stopped. The model didn’t get this part of the reply.

# A banner above a chat whose saved messages remain visible during a connection failure.
stands_still = New messages aren’t coming in right now. The app tries again.

# The service that supplies the chat could not be contacted.
cannot_reach_views = { -chat-views } can’t be reached right now.

# The service that supplies the chat returned a refusal.
views_not_running = { -chat-views } isn’t running right now.

# The computer that serves this chat is restoring its data. $computer: its display name, e.g. Studio.
computer_restoring = Bringing { $computer } back. You can go on writing when it’s done.

# This computer is running an older version of CortexKit. $computer: its display name, e.g. Studio.
update_computer = Update { -cortexkit } on { $computer } to read this chat.

# The Fonso moved to another computer, but its chat isn’t available there yet.
moved = This Fonso now lives on another computer, and this app can’t read its chat there yet.

# A banner while a stored chat is recovered after a computer failure.
backup_restoring = This chat is being brought back from the backup.

# The chat service can be reached, but the program running this Fonso cannot. $program: its reported program name.
program_not_running = { $program } isn’t running right now. The chat goes on when it’s back.

# The first line of a chat’s list, where the messages above it can’t be read. Somebody undid an update of CortexKit, and only the newer version can read them.
# $computer: the computer where the chat lives, e.g. Studio.
older_need_update = { $computer ->
     [here] Older messages need a newer version of { -cortexkit }. Update it on this computer to read them.
     [unnamed] Older messages need a newer version of { -cortexkit }. Update it on that computer to read them.
    *[other] Older messages need a newer version of { -cortexkit }. Update it on { $computer } to read them.
}

# The same line where the app doesn’t know why. It gives no advice, because it knows of nothing that would help.
older_unavailable = Older messages can’t be shown right now.

# In place of a chat of which nothing can be read, for the same reason as older_need_update.
# $computer: the computer where the chat lives, e.g. Studio.
chat_needs_update = { $computer ->
     [here] This chat needs a newer version of { -cortexkit }. Update it on this computer to read it.
     [unnamed] This chat needs a newer version of { -cortexkit }. Update it on that computer to read it.
    *[other] This chat needs a newer version of { -cortexkit }. Update it on { $computer } to read it.
}

# Below a message waiting to be accepted by the service.
send_sending = Sending…

# Below a message being held until this reply ends. $recipient: the Fonso’s name.
send_queued = Queued: sends when { $recipient } finishes this turn

# Below a message whose delivery could not be confirmed.
send_unconfirmed = May not have arrived

# The message failed to send. A reason may be shown underneath.
send_failed = Couldn’t be sent

# The app asked to withdraw a message that had not been delivered.
withdraw_asking = Taking back…

# The request to withdraw a message has an uncertain result.
withdraw_checking = Checking whether the message was taken back…

# A message could not be withdrawn because the Fonso already received it.
withdraw_delivered = Too late: the message was already delivered.

# The user successfully withdrew a message.
withdraw_removed = Taken back

# The server or kind of chat does not support withdrawal.
withdraw_unsupported = This chat can’t take the message back.

# The server could not process a withdrawal now.
withdraw_unavailable = The message is still waiting. Try again.

# The attempt to change a waiting message failed.
withdraw_not_saved = Couldn’t save the change. The message is still waiting.

# Button to edit a message that was not delivered.
edit_message = Edit

# Button to delete a message that was not delivered.
delete_message = Delete

# Button to try sending a failed message once more.
resend_message = Send again

# The app could not remove a message. $reason: the specific explanation.
not_deleted = Not deleted: { $reason }

# A message could not be sent because the program running the Fonso was disabled.
program_switched_off = The program for this chat was switched off.

# The Fonso could not start a reply because the accounts had used up their allowances.
account_limited = This Fonso’s model accounts were at their limit when its turn came.

# The Fonso could not use any of the model accounts at the moment it needed one.
no_chosen_account = No model account could be chosen for this Fonso when its turn came.

# The account reached its limit on how many replies can run at once.
account_busy = This Fonso’s model account was busy with other replies when its turn came.

# None of the configured model accounts is permitted for this Fonso.
no_allowed_account = There is no model account this Fonso may use.

# The message could not be preflighted; it wasn’t sent.
not_checked = A part of { -cortexkit } couldn’t check your message.

# The computer could not supply the credentials needed to send the message.
vault_unreachable = The { -credential-vault } on the Fonso’s computer couldn’t be reached.

# An attachment could not be read by the host.
attachment_unreadable = The Fonso’s host can’t read a file in this message.

# The host reported a configuration failure.
host_setup = The Fonso’s host isn’t set up correctly.

# The host reported an unsupported version.
host_version = The Fonso’s host runs a version that isn’t supported.

# The host rejected the message under its policy.
host_policy = A policy on the Fonso’s host doesn’t allow this message.

# The message expired waiting for the host to return after a handover.
host_handover = This Fonso’s host didn’t come back in time.

# The message expired waiting for the Fonso’s program to return.
runner_restarting = This Fonso was restarting and didn’t come back in time.

# The program or computer for the Fonso was being changed.
session_moving = This Fonso was still moving or changing its program.

# A message was withdrawn while it still waited for delivery.
message_withdrawn = It was withdrawn before it reached this Fonso.

# The app sent a newer message in place of this one.
message_superseded = Another message took its place.

# The message reached its time limit before it could be delivered.
message_expired = It waited too long to be delivered.

# A message meant to redirect an ongoing reply could no longer be delivered to it.
steering_expired = The turn it was meant for ended first.

# The session was closed before a message could be delivered to it.
session_ended = The chat ended before it was delivered.

# An attachment needed to send a waiting message is no longer available.
file_gone = A file it carried is gone.

# A chat entry carried the person's words from a call. The first phrase is shown
# by itself if the entry didn't carry the person's actual words.
from_your_call = From your call
said_on_call = Said on a call

# Above words that the person left on an earlier question rather than sending straight to the chat.
on_ask = On an ask

# The result of answering a form. $answered: how many answers were sent. $total: how many questions were in the form.
form_answered = { $total ->
    [one] Answered { NUMBER($answered) } of { NUMBER($total) } question
    *[other] Answered { NUMBER($answered) } of { NUMBER($total) } questions
}

# A question whose details have not been read or were not in the chat record.
ask_name_missing = A question
ask_filed = Asked

# Beside a question with several parts. $count: how many parts the form has.
ask_part_count = { $count ->
    [one] { NUMBER($count) } question
    *[other] { NUMBER($count) } questions
}

# The recipient of a message sent to another session whose details aren't known.
another_session = Another session

# Beside a tool call that did not file a question with the service.
ask_not_filed = Not filed

# The sender when the chat record doesn't say who it was.
sender_unknown = Unknown

# In chat, the number of messages that arrived at the assigned mail address. $address is shown unchanged.
mail_arrived = { $count ->
    [one] { NUMBER($count) } new mail to { $address }
    *[other] { NUMBER($count) } new mails to { $address }
}

# In a small notice that stands for several posts in one room. $count: how many posts arrived.
room_posts = { $count ->
    [one] { NUMBER($count) } post
    *[other] { NUMBER($count) } posts
}

# A question went past the time it could be answered. The default answer was used.
ask_no_answer = No answer
ask_default_applied = The default applied.

# Part of a small command notice while the command is still going. $duration looks like “3 m 05 s”.
elapsed_so_far = { $duration } so far

# In a command notice that matched what it watched for. $output: the matching output from the command.
command_printed = Printed “{ $output }”

# The short heading of a command notice: a watch matched, or a command is still running or has ended.
watch_matched = Watch matched
still_running = Still running
command_ended = Ended

# The second line of a small card in the chat, below the name of the part of CortexKit that sent it, until the card has its details.
notice_sent = Sent a notice

# At the end of a command notice. $code: the system's numeric exit code; 0 means success.
command_exit = Exit { $code }

# Size shown beside a file attached to a message. The number is already formatted to the needed precision.
file_size_bytes = { $number } B
file_size_kilobytes = { $number } KB
file_size_megabytes = { $number } MB

# The heading on a short notice about delegated work. These are broad states;
# a more specific state reported by the service can be shown as it came.
worker_running = Running
worker_pending = Pending
worker_failed = Failed
worker_stopped = Stopped
