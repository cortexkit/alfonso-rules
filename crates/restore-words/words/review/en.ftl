brought_back = { $computer ->
     [here] This computer was brought back
     [unnamed] This computer was brought back
    *[other] { $computer } was brought back
    }
choose = Its automations are off. Choose whether to switch them back on.
off = Its automations are off.
zero = There are no automations to switch back on.
can_go_on_label = Automations that can go on
reminders_label = Reminders to check
switch_back_on = Switch { NUMBER($count) } back on
keep_all_off = Keep all off
done = Done
advice = If you switch them back on, they resume from now. Missed runs aren’t repeated. You can also switch them on one at a time later.

changed = This has changed since you looked. Check it again.
checking = Checking your choice.
confirmed_on = Choice recorded: Switch back on.
confirmed_off = Choice recorded: Keep all off.
unconfirmed = Couldn’t confirm which choice was recorded.
check_again = Check again
not_sent = Your choice wasn’t sent.
refused = The computer didn’t accept your choice.

can_go_on_title = Can go on
can_go_on_intro = { $computer ->
     [here] Off since this computer was brought back. They go on from now when you switch them back on.
     [unnamed] Off since this computer was brought back. They go on from now when you switch them back on.
    *[other] Off since { $computer } was brought back. They go on from now when you switch them back on.
    }
# Below the list of automations, when this phone can list fewer than the computer counts. “The button” is the one before, “Switch 5 back on”.
some_not_listed = { $count ->
     [1] It can’t be shown here. The button switches it back on, too.
    *[other] Only { NUMBER($shown) } of { NUMBER($count) } can be shown here. The button switches all { NUMBER($count) } back on.
    }
row_off = { $computer ->
     [here] Off since this computer was brought back
     [unnamed] Off since this computer was brought back
    *[other] Off since { $computer } was brought back
    }

reminders_intro = { $computer ->
     [here] They were due before this computer was brought back. They don’t come again by themselves.
     [unnamed] They were due before this computer was brought back. They don’t come again by themselves.
    *[other] They were due before { $computer } was brought back. They don’t come again by themselves.
    }
incomplete = This list isn’t complete.
reminder_named = Reminder for { $agent } · { $moment }
reminder = Reminder for { $moment }
not_started = The backup shows no start. The old computer may have sent it later.
started_unknown = It started, but the backup has no result. You may already have received it.
outcome_unknown = The backup doesn’t tell us what happened to this reminder.
