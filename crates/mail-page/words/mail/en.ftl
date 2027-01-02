### The Mail page of a Fonso on a phone. A Fonso is an AI partner of the person. The person can give it an email address, and from then on it hears of new mail to that address and can read it, nothing else. $fonso: the Fonso's name, such as “Mira”. $computer: the name of one of the person's computers, such as “studio”. $address: an email address. “Alfonso” is the app.

## Names that the app doesn't know.

# In the place of a computer's name, inside a sentence.
a_computer = another computer
# The same at the start of a sentence, or alone.
a_computer_first = Another computer
# In the place of a Fonso's name, inside a sentence.
a_fonso = another Fonso
# The same at the start of a sentence, or alone.
a_fonso_first = Another Fonso

## The row on the Fonso's page.

# The label of the row, and the title of the page behind it.
mail = Mail
# The value of the row.
addresses = { $count ->
    [one] { $count } address
   *[other] { $count } addresses
}
# The value of the row, and in the middle of the empty page.
none_assigned = No addresses assigned
# In another list of the same Fonso, below the name of Gmail or Apple Mail: there, the Fonso can read only what stands on the page “Mail”.
only_assigned = Only the addresses on the Mail page

## The list of the addresses that the Fonso has.

# Above the list.
told = { $fonso } is told about new mail to these addresses and can read it.
# The button below the list. It opens the list to pick from. Also the title of that list, then without the three dots.
assign_address = Assign an address…
assign_address_title = Assign an address
# While the list is read for the first time.
reading = Reading addresses…
# In the place of the list, when it was never read.
read_failed = The addresses couldn’t be read right now.
try_again = Try again
# No computer can be asked, and the list is the one that was read at this moment. $at: a time of day, or a date with a time.
not_checked_since = Not checked since { $at }
# More addresses don't fit. Above the button, which is gray then, and below the field for senders.
at_most_addresses = { $count ->
    [one] At most { $count } address.
   *[other] At most { $count } addresses.
}

## Whose mail counts, in one line below an address. $from: one or several senders' addresses, joined with “or”. $subject: words that the person has typed.

rule_all = All new mail
rule_from = From { $from }
rule_subject = “{ $subject }” in the subject
rule_both = From { $from }, “{ $subject }” in the subject
# Below that line, when everything is fine. $at: a time of day, or a date with a time.
last_checked = Last checked { $at }
# After that, on the page of the address. A whole sentence.
less_often = Alfonso looks less often when this inbox gets a lot of mail.

## One problem of an address. It stands below the rule's line, in the color of a warning.

unknown = This address can’t be checked right now.
starting = Checks haven’t started yet.
# The program Mail on a Mac.
mail_closed = Mail is closed on { $computer }. Open it there and let it fetch new mail.
# The sign-in is on that computer.
sign_in_again = Google wants you to sign in again on { $computer }.
# The program Mail on a Mac has lost the account.
mail_lost_account = Mail on { $computer } no longer offers this address. Check the account in Mail.
gmail_gone = Gmail isn’t connected any more.
limit_reached = Google’s limit for today is reached.
# $time: only a time of day.
limit_reached_today = Google’s limit for today is reached. Alfonso looks again today at { $time }.
limit_reached_tomorrow = Google’s limit for today is reached. Alfonso looks again tomorrow at { $time }.
# $at: a date with a time.
limit_reached_later = Google’s limit for today is reached. Alfonso looks again on { $at }.
# The computer's own service says so.
cant_reach = Alfonso can’t reach { $computer } to check mail.
# The computer doesn't answer this phone.
not_answering = { $computer } isn’t answering, and Alfonso looks from there.
missed = Checks may have missed mail.
# $from and $to: times of day, or dates with a time.
missed_between = Checks may have missed mail from { $from } to { $to }.
# The Fonso works on $works now, and the address is read on $computer.
elsewhere_now_gmail = { $fonso } works on { $works } now. This mail is only in Gmail on { $computer }.
elsewhere_now_apple = { $fonso } works on { $works } now. This mail is only in Mail on { $computer }.
not_allowed = macOS on { $computer } hasn’t allowed its mail to be read yet. Turn it on in Alfonso there.
# The same two on the Mac that the person sits at. They're never on a phone.
not_allowed_here = macOS hasn’t allowed this computer’s mail to be read yet.
denied_here = macOS doesn’t allow it. Turn on Mail under Browser and Computer Use in System Settings → Privacy & Security → Automation.
too_old = Update CortexKit on { $computer } to get mail to this address.
clock_wrong = The clock on { $computer } is wrong. Set it right to get this mail.

## The same place, while a computer hasn't confirmed that the Fonso's other mail tools are limited. $computers: one or several computers, and $count says how many.

pending = Pending confirmation.
pending_off = Pending. Turn on { $computers } to finish.
pending_update = Pending. Update CortexKit on { $computers } to finish.
pending_confirmation = { $count ->
    [one] Pending. { $computers } confirms it in a moment.
   *[other] Pending. { $computers } confirm it in a moment.
}

## The amber box above the list, for the same. “The limit”: the Fonso's other mail tools only work for assigned mail.

limit_unreachable = { $count ->
    [one] Alfonso can’t reach { $computers }. Until it confirms the limit, { $fonso } could still read whole mailboxes there.
   *[other] Alfonso can’t reach { $computers }. Until they confirm the limit, { $fonso } could still read whole mailboxes there.
}
limit_update = { $count ->
    [one] CortexKit on { $computers } needs an update. Until it confirms the limit, { $fonso } could still read whole mailboxes there.
   *[other] CortexKit on { $computers } needs an update. Until they confirm the limit, { $fonso } could still read whole mailboxes there.
}
limit_confirmation = { $count ->
    [one] { $computers } hasn’t confirmed the limit yet. Until it confirms the limit, { $fonso } could still read whole mailboxes there.
   *[other] { $computers } haven’t confirmed the limit yet. Until they confirm the limit, { $fonso } could still read whole mailboxes there.
}

## Buttons beside a problem.

sign_in = Sign in…
connect_gmail_again = Connect Gmail again…
open_gmail = Open Gmail
# Beside “Checks may have missed mail”. The person has looked into the mailbox themselves, and the warning goes.
checked = I’ve checked
# The next three are only on a computer.
open_mail = Open Mail
turn_on = Turn on…
open_system_settings = Open System Settings…

## The list to pick from. Below an address stands at most one line.

# In the search field.
search = Search addresses
no_match = No address matches
# While the computers are asked.
reading_addresses = Reading addresses…
# This Fonso has the address already.
has_it = { $fonso } has it
# The address can be taken, and then this other Fonso loses it.
gets_it_now = { $fonso } gets its mail now
# The same account is in Gmail's list, too.
use_gmail = Use the one from Gmail
# The same account of Gmail is connected on the computer on which the Fonso works, and only that one can be taken.
use_home = Use the one on { $computer }
# Two accounts can't be told apart.
twice = Twice in Mail on { $computer }
# The Fonso works on $works, and the address is read on $computer.
elsewhere_gmail = { $fonso } works on { $works }. This mail is only in Gmail on { $computer }.
elsewhere_apple = { $fonso } works on { $works }. This mail is only in Mail on { $computer }.
pick_mail_closed = Mail is closed on { $computer }
pick_not_readable = Can’t read this address
pick_unreachable = Can’t reach { $computer }
pick_too_old = Update CortexKit on { $computer }
pick_not_yet = Comes with a later version
pick_unknown = Can’t check this address
# The name of the account and the computer that has it.
account_on = { $account } · { $computer }

## Below the list to pick from. $computers: one or several computers, and $count says how many.

pick_not_answering = { $count ->
    [one] { $computers } isn’t answering, so its addresses aren’t listed.
   *[other] { $computers } aren’t answering, so their addresses aren’t listed.
}
pick_closed_there = { $count ->
    [one] Mail is closed on { $computers }, so its addresses aren’t listed. Open it there.
   *[other] Mail is closed on { $computers }, so their addresses aren’t listed. Open it there.
}
pick_not_allowed_there = { $count ->
    [one] macOS on { $computers } hasn’t allowed its mail to be read yet. Turn it on in Alfonso there.
   *[other] macOS on { $computers } hasn’t allowed their mail to be read yet. Turn it on in Alfonso there.
}
pick_incomplete = Alfonso couldn’t check addresses on { $computers }.
# Two or more accounts that can't be told apart. $name: what all of them are called.
twice_two = Mail on { $computer } has two accounts named “{ $name }” with this address. Give one of them another name in Mail, then pick it here.
twice_many = { $count ->
    [one] Mail on { $computer } has { $count } account named “{ $name }” with this address. Give one of them another name in Mail, then pick it here.
   *[other] Mail on { $computer } has { $count } accounts named “{ $name }” with this address. Give one of them another name in Mail, then pick it here.
}
twice_other = Mail on { $computer } has more than one account with this address. Give one of them another name in Mail, then pick it here.
# Only an address on the computer on which the Fonso works can be taken.
home_unknown = Alfonso doesn’t know which computer { $fonso } works on, so no address can be assigned right now.
# The last row. It opens the page with the person's sign-ins.
connect_account = Connect a mail account…
# Below that row. $computer: a Mac.
add_there = For Apple Mail, add the account in Mail on { $computer }.

## The page of one address.

# The title before it's assigned.
assign_to = Assign to { $fonso }
# The heading above the rule.
receiving = Receiving
# Opens the help.
what_counts = What counts?
# The labels of the two fields.
from = From
subject = Subject contains
# In the empty field for senders.
add_address = Add an address
# Adds a field.
add_rule = Add a rule
# For a screen reader: takes a field away. $field: “From” or “Subject contains”.
remove_rule = Remove this rule, { $field }
# For a screen reader: takes a sender away.
remove_address = Remove { $address }
# Below the fields.
invalid_from = Enter one email address, up to 100 characters.
at_most_characters = { $count ->
    [one] At most { $count } character.
   *[other] At most { $count } characters.
}
refused_from = From has an address that wasn’t accepted.

# What the rule means. $from: one or several senders' addresses, joined with “or”.
means_all = When Alfonso finds new mail to this address, { $fonso } is told and can read it. Attachments aren’t included.
means_subject = When Alfonso finds new mail to this address with “{ $subject }” in the subject, { $fonso } is told and can read it. Other mail to this address isn’t passed on. Attachments aren’t included.
means_from = When Alfonso finds new mail from { $from }, { $fonso } is told and can read it. Other mail to this address isn’t passed on. Attachments aren’t included.
means_both = When Alfonso finds new mail from { $from } with “{ $subject }” in the subject, { $fonso } is told and can read it. Other mail to this address isn’t passed on. Attachments aren’t included.
# After that, for an address of Apple Mail.
only_while_open = Alfonso looks only while Mail is open on { $computer }, so it can miss some.

# The boxes above the rule. Another Fonso has the address.
moves_from = { $owner } gets this mail today. When you move the address, { $owner } no longer gets or opens it. What’s already in { $owner }’s chats stays there.
# In bold. The Fonso's wider mail tools end with this change.
limits_gmail = This limits { $fonso }’s Gmail tools to assigned mail, in every account.
limits_apple = This limits { $fonso }’s Apple Mail tools to assigned mail, in every account.
limits_both = This limits { $fonso }’s Gmail and Apple Mail tools to assigned mail, in every account.
# Below that.
limits_not = It doesn’t limit a browser, files, commands or servers that you added yourself. Mail already in { $fonso }’s chats stays there.
# From when on. $time: only a time of day. $at: a date with a time.
limit_starts_today = The limit starts today at { $time }.
limit_starts_tomorrow = The limit starts tomorrow at { $time }.
limit_starts_later = The limit starts on { $at }.
# $computers: one or several other computers.
also_on = This also changes access on { $computers }.
# For a saved rule that lets more mail in now.
wider = The wider rule counts for mail that arrives after you save.

# The button. Before the address is assigned.
assign = Assign
limit_and_assign = Limit access and assign
# When another Fonso has it.
move_to = Move to { $fonso }
# For a saved rule.
save = Save
# On the same button while the boxes above it aren't read to their end. A press only scrolls down.
scroll_to_assign = Scroll down to assign
# When another Fonso has the address.
scroll_to_move = Scroll down to move it
# For a saved rule.
scroll_to_save = Scroll down to save
# For a screen reader: the sign of the check on a button.
verify = Verify it’s you
# Quiet, at the foot of the page.
unassign_ask = Unassign…

## The question before an address is taken away.

unassign_title = Unassign { $address }?
unassign_text = { $fonso } no longer gets or opens mail to it. What’s already in { $fonso }’s chats stays. Access to the whole mailbox doesn’t come back by itself.
# The computer that looks into the mailbox doesn't answer now.
hears_later = { $computer } hears of it when it’s back.
unassign = Unassign
cancel = Cancel

## While a change is under way, and why it wasn't made.

changing = Waiting for the change…
# The answer got lost.
uncertain = This change may not have been made. Alfonso is checking.
result_unknown = Alfonso doesn’t know whether this change was made.
check_again = Check again
# $fonso: another Fonso.
taken = { $fonso } has this address now.
changed = Something changed. Check it before trying again.
review_ended = That took too long, so nothing changed. Check it and try again.
not_verified = You weren’t verified. Nothing changed.
refused_unreachable = Alfonso can’t reach { $computer }.
# The computer that was asked has no connection to the person's other computers, and so it can't change anything that they share.
cant_reach_others = { $computer } can’t reach your other computers right now, so nothing was changed. Try again later.
refused_too_old = Update CortexKit on { $computer } to make this change. If you no longer have it, remove it under Computers.
refused = The change couldn’t be made.
address_changed = This address changed while you were editing.
assignment_changed = This assignment changed while you were editing.
assignment_ended = This assignment ended while you were editing.

## “What counts?”. Each is a paragraph of its own.

help_recipient = This address has to be in To or Cc.
help_from = From is what the email says. It doesn’t prove who wrote it.
help_subject = Alfonso looks at the subject, not at the text.
help_quotes = An email can quote older ones. { $fonso } sees those quotes, too.
help_moved = An email moved into the inbox can count as new. One that’s moved away before Alfonso looks can be missed.
help_google = Google doesn’t make every email available.
help_tools = These rules cover Alfonso’s own mail tools, not a browser, files, commands or servers that you added yourself.
