### Text on chat rows, their badges, and the cards that open from them.

# An action that copies the original words of this card.
copy_card = Copy

# In a previously open approval; the person can no longer make a choice on it.
approval_closed = This approval is no longer waiting.

# The card for a question doesn't open; the app doesn't know why.
ask_unavailable = The ask can’t be opened.

# Labels beside the small mark for what an arrival is about. “Your ask” is about a question sent to the person.
mark_message = Message
mark_rooms = Rooms
mark_worker = Work delivered
mark_worker_asks = Worker asks
mark_sidekick = Sidekick
mark_approval = Approval
mark_automation = Automation
mark_ask = Your ask
mark_command = Command
mark_notice = Notice
mark_mail = New mail

# A heading for things that arrived together. When an arrival is shown on its own, the time is included.
# $clock: a time or date and time, e.g. 21:11, if shown.
delivery_woken = { $clock ->
    [missing] Woken
   *[other] Woken { $clock }
}
delivery_arrived = { $clock ->
    [missing] Arrived
   *[other] Arrived { $clock }
}
delivery_with_result = { $clock ->
    [missing] Arrived with a result
   *[other] Arrived with a result { $clock }
}

# The time, beside an arrival, when the other Fonso asked, sent or delivered it.
# $clock: the time or date and time, e.g. 21:11.
event_asked = Asked { $clock }
event_posted = Posted { $clock }
event_delivered = Delivered { $clock }
event_answered = Answered { $clock }
event_requested = Requested { $clock }
event_sent = Sent { $clock }

# The model got a message that these CortexKit modules changed. $modules: a list of their names.
message_changed_by = Changed by { $modules }

# In the opened notice when the saved copy contains only its beginning.
notice_excerpt = This is the start of the notice; the chat holds no more of it.

# In a card that also shows the other items from the same arrival. $count doesn't include the item opened first.
notice_others = { $count ->
    [one] This arrived together with { $count } other thing; both are shown.
   *[other] This arrived together with { $count } other things; all of it is shown.
}

# A background command is still running. $time: how long it has been running, e.g. 2 m 05 s, if known.
command_running = { $time ->
    [missing] Still running
   *[other] Still running, { $time } so far
}

# A watch found the pattern it wanted before the command finished. $time is its elapsed duration, if known.
command_watch_matched = { $time ->
    [missing] Watch matched · Still running
   *[other] Watch matched · Still running, { $time } so far
}

# A stopped background command. $time: how long it ran, e.g. 2 m 05 s, if known.
command_killed = { $time ->
    [missing] Killed
   *[other] Killed after { $time }
}

# A background command reached its time limit. $time: how long it ran, if known.
command_timed_out = { $time ->
    [missing] Timed out
   *[other] Timed out after { $time }
}

# A failed background command with no exit code. $time: how long it ran, if known.
command_failed = { $time ->
    [missing] Failed
   *[other] Failed · took { $time }
}

# An ended background command with no other reported outcome. $time: how long it ran, if known.
command_ended = { $time ->
    [missing] Ended
   *[other] Ended · took { $time }
}

# A finished command reported an exit code, which is not an HTTP status. $code can be negative.
# $time: the duration of the command, e.g. 2 m 05 s, if known.
command_exit = { $time ->
    [missing] Exit { $code }
   *[other] Exit { $code } · took { $time }
}

# In the command report, when earlier output was left out of the saved record.
command_output_cut = The record holds only the end of the output.

# A notice that woke a sleeping Fonso. $agent: its name, e.g. Sam. $clock: the time, e.g. 21:11.
woke_line = Woke { $agent } at { $clock }

# Short words on a call whose runner did not give a result. The app has no more exact failure to show here.
call_stopped = Stopped
call_refused = Refused
call_not_run = Not run
call_no_answer = No answer
call_failed = Failed

# The speaker is thinking, writing an answer, or working between messages. Each is a short status, not a title.
thinking = Thinking
writing = Writing
working = Working

# Appended to the list of phrases about a stretch of work, if there were more than four different kinds.
# $count: how many kinds were left out. It is not the number of calls.
stretch_more = and { NUMBER($count) } more

# Above a question that still waits on the reader, or one that no longer waits.
ask_present_person = Asks you
ask_past_person = Asked you

# The narrow line that marks an earlier appearance of a question. $question is the question as filed.
# In the second line the Fonso asked another Fonso instead of the reader. $recipient is its name if known.
ask_stub_person = Asked you: { $question }
ask_stub_fonso = { $recipient ->
    [missing] Asked another Fonso: { $question }
   *[other] Asked { $recipient }: { $question }
}

# A number of things from elsewhere arrived during this stretch of work. $count: the number of arrivals.
stretch_arrived = { NUMBER($count) } arrived

# No tool was called during this stretch, but it contains model thinking.
stretch_thought = Thought
