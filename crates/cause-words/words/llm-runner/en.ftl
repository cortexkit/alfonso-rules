# What a message, an answer or a chat can meet. Model Runner and Third-Party Harnesses both send these.
#
# “This goes on by itself” stands only where the program has recorded that it goes on without the person. People wait because of it, and
# send again where it’s missing. So a language has one form for it, in all of these sentences and in no other.

# --- Plans, sign-ins and money

plan_used_up = { $window ->
        [missing] { $provider ->
                [missing] Your plan’s limit is used up.
               *[other] Your plan for { $provider } is used up for now.
            }
        [five_hour] { $provider ->
                [missing] Your five-hour limit is used up.
               *[other] Your five-hour limit for { $provider } is used up.
            }
        [seven_day] { $provider ->
                [missing] Your weekly limit is used up.
               *[other] Your weekly limit for { $provider } is used up.
            }
        [monthly] { $provider ->
                [missing] Your monthly limit is used up.
               *[other] Your monthly limit for { $provider } is used up.
            }
       *[other] { $provider ->
                [missing] Your plan’s limit is used up.
               *[other] Your plan for { $provider } is used up for now.
            }
    }
    .help = { $until ->
        [missing] Wait for the reset, or choose a model of another plan.
       *[other] It’s there again at { $until }. Until then, you can choose a model of another plan.
    }
# The program has noted that it goes on by itself. Nothing for the person to do.
waits_for_plan = { $provider ->
        [missing] Your plan’s limit is used up. This goes on by itself after the reset.
       *[other] Your plan for { $provider } is used up. This goes on by itself after the reset.
    }
    .help = { $until ->
        [missing] You can also choose a model of another plan.
       *[other] The reset is at { $until }. You can also choose a model of another plan.
    }
sign_in_ended = { $provider ->
        [missing] The sign-in for this model has ended.
       *[other] Your sign-in for { $provider } has ended.
    }
    .help = Sign in again.
# The answer has been stopped halfway and is kept until the person has signed in.
waits_for_sign_in = { $provider ->
        [missing] The sign-in for this model has ended. This goes on by itself after you sign in again.
       *[other] Your sign-in for { $provider } has ended. This goes on by itself after you sign in again.
    }
key_refused = { $company ->
        [missing] The key for this model isn’t accepted.
       *[other] { $company } doesn’t accept your key.
    }
    .help = Save a new key.
no_sign_in = There’s no sign-in or key for { $provider }.
    .help = Add one, or choose a model that you have a sign-in for.
credit_used_up = { $company ->
        [missing] The credit of this key is used up.
       *[other] Your credit with { $company } is used up.
    }
    .help = { $company ->
        [missing] Top it up, or choose another model.
       *[other] Top it up there, or choose another model.
    }
# The company has closed the account or taken its access away.
access_ended = { $company ->
        [missing] This account isn’t allowed to use the model any more.
       *[other] { $company } has ended the access of this account.
    }
    .help = { $company ->
        [missing] Only the company behind this model can change that. Choose another model until then.
       *[other] Only { $company } can change that. Choose another model until then.
    }
# Only so many answers of one model run at the same time.
places_taken = Too many answers of this model are running at once, so this one couldn’t start.
    .help = Try again when one of them has finished.
waits_for_place = Too many answers of this model are running at once. This goes on by itself when there’s room.
no_account_yet = No account was found for this answer in time.
    .help = Try again in a moment.
waits_for_account = No account is free yet. This goes on by itself as soon as there’s one.
no_account_fits = { $provider ->
        [missing] None of your accounts can use this model.
       *[other] None of your accounts for { $provider } can use this model.
    }
    .help = Choose another model, or add an account that has it.
# A limit that the person has set.
spending_limit = Your spending limit is reached.
    .help = { $until ->
        [missing] Raise the limit, or wait until it starts anew.
       *[other] Raise the limit, or wait until it starts anew at { $until }.
    }
# A question about spending waits for the person’s answer.
spending_approval_pending = This waits for your answer about the spending limit.
# Between the check and the sending, another key was chosen or the price changed.
spending_placement_changed = The price or the key changed after the spending limit was checked, so this wasn’t sent.
    .help = Send your message again. The limit is checked anew.
spending_check_away = This costs money, and { -spending-tracker } doesn’t answer, so nothing is sent yet. It’s tried again by itself.

# --- The model and the company behind it

model_missing = { $computer ->
        [here] { $model } isn’t available here.
        [unnamed] { $model } isn’t available on that computer.
       *[other] { $model } isn’t available on { $computer }.
    }
    .help = Choose another model.
model_retired = { $company ->
        [missing] { $model } isn’t offered any more.
       *[other] { $company } doesn’t offer { $model } any more.
    }
    .help = Choose another model.
model_list_waits = The list of models can’t be checked right now, so nothing new starts. This goes on by itself.
model_list_changed = The list of models was replaced while this answer was written, so it ended.
    .help = Ask again.
# Earlier spending is still being added up, so the chat turn could not check its limits. No limit was reached.
spending_unsettled = { -spending-tracker } is still adding up what you’ve spent so far, so your limits can’t be checked yet.
    .help = Try again in a minute.

replaced_send_unproven = It’s not clear whether the first message reached the model. It won’t be sent again automatically.
    .help = Check the chat. If there’s no answer, send the message again.
selection_changed = The message wasn’t sent because the model changed again.
    .help = Send the message again to use the model selected now.
speed_not_available = { $model ->
        [missing] This model can’t run at the speed you chose.
       *[other] { $model } can’t run at the speed you chose.
    }
    .help = Choose another speed.
# How long a model thinks before it answers.
effort_not_available = { $model ->
        [missing] This model doesn’t have the thinking effort you chose.
       *[other] { $model } doesn’t have the thinking effort you chose.
    }
    .help = Choose another effort.
provider_busy = { $company ->
        [missing] The company behind this model has too many requests at the moment.
       *[other] { $company } has too many requests at the moment.
    }
    .help = Try again in a few minutes, or choose another model.
provider_has_a_fault = { $company ->
        [missing] The company behind this model has a problem.
       *[other] { $company } has a problem.
    }
    .help = Try again later, or choose another model.
provider_silent = { $company ->
        [missing] The model took too long to answer.
       *[other] { $company } took too long to answer.
    }
    .help = Try again, or choose another model.
provider_unreachable = { $company ->
        [missing] The company behind this model can’t be reached.
       *[other] { $company } can’t be reached.
    }
    .help = { $computer ->
        [here] Check the internet connection of this computer.
        [unnamed] Check the internet connection of that computer.
       *[other] Check the internet connection of { $computer }.
    }
no_network = { $computer ->
        [here] This computer has no internet connection. This goes on by itself when it’s back.
        [unnamed] That computer has no internet connection. This goes on by itself when it’s back.
       *[other] { $computer } has no internet connection. This goes on by itself when it’s back.
    }
provider_refused = { $company ->
        [missing] The company behind this model refused the request.
       *[other] { $company } refused the request.
    }
    .help = Try again, or choose another model.
# The company’s rules on what its model may write about.
content_refused = { $about ->
        [missing] { $company ->
                [missing] The rules for this model stopped the answer.
               *[other] { $company }’s rules stopped the answer.
            }
        [security] { $company ->
                [missing] The rules for this model on computer security stopped the answer.
               *[other] { $company }’s rules on computer security stopped the answer.
            }
        [biology] { $company ->
                [missing] The rules for this model on biology stopped the answer.
               *[other] { $company }’s rules on biology stopped the answer.
            }
       *[other] { $company ->
                [missing] The rules for this model stopped the answer.
               *[other] { $company }’s rules stopped the answer.
            }
    }
    .help = Put it in other words, or choose another model.

# --- What was sent, and how long the chat is

chat_too_long = { $model ->
        [missing] This chat is too long for the model.
       *[other] This chat is too long for { $model }.
    }
    .help = Choose a model that reads more, or start a new chat.
chat_at_its_ceiling = This chat has reached the length that’s set for it.
    .help = Start a new chat.
answer_too_long = The answer reached its length limit, so it breaks off.
    .help = Ask it to go on.
too_much_attached = { $limit ->
        [missing] There are too many pictures or files for one request.
        [one] The model takes only one picture or file at once.
       *[other] There are too many pictures or files for one request. The model takes at most { $limit } at once.
    }
    .help = Send fewer, or start a new chat.
file_kind_not_read = { $kind ->
        [missing] This model can’t read this kind of file.
        [picture] This model can’t read pictures.
        [pdf] This model can’t read PDFs.
        [sound] This model can’t listen to recordings.
        [video] This model can’t watch videos.
       *[other] This model can’t read this kind of file.
    }
    .help = Choose another model, or send it without the file.
file_too_large = { $limit ->
        [missing] { $size ->
                [missing] This file is too large.
               *[other] This file is too large. It has { $size }.
            }
       *[other] { $size ->
                [missing] This file is too large. At most { $limit } can be sent.
               *[other] This file is too large. It has { $size }, and at most { $limit } can be sent.
            }
    }
    .help = Send a smaller one.
# A file that was sent earlier in the chat.
file_unreadable = A file in this chat can’t be read any more.
    .help = Send the file again.
message_too_long = { $limit ->
        [missing] This message is too long.
       *[other] This message is too long. At most { $limit } can be sent.
    }
    .help = Send a shorter one, or put the text into a file.

# --- The chat and its message

# The chat is on its way to another computer or into another program.
chat_moving = This chat is moving at the moment.
    .help = Send your message again when it has arrived.
chat_elsewhere = { $place ->
        [missing] This chat goes on at another of your computers.
        [unnamed] This chat goes on at another of your computers.
       *[other] This chat goes on at { $place }.
    }
# Programs such as Claude Code or OpenCode.
chat_switched = { $program ->
        [missing] This chat goes on in another program now.
       *[other] This chat goes on in { $program } now.
    }
    .help = Open it again to see the newest messages.
chat_deleted = This chat isn’t kept any more.
# Automatic messages can have a time after which they are of no use.
message_expired = This message waited longer than it was allowed to, so it wasn’t sent.
# For example while a Fonso sleeps.
chat_on_hold = This chat is on hold. Your message waits until the chat goes on.
chat_at_work = This chat is working. What you want to do is only possible when it rests.
    .help = Wait for the answer, or stop it.
# After a chat came back from the backup.
chat_without_fonso = { $computer ->
        [here] Nobody runs this chat on this computer.
        [unnamed] Nobody runs this chat on that computer.
       *[other] Nobody runs this chat on { $computer }.
    }
    .help = Give it to a Fonso first.
folder_missing = The project’s folder isn’t there: { $folder }.
    .help = Put it back, connect the drive that it’s on, or choose another folder.
message_withdrawn = This message was taken back before it was read.
message_already_started = It’s too late to change this message. It has been answered, or it’s on its way.
message_not_delivered = { $program ->
        [missing] This message didn’t reach the model.
       *[other] This message didn’t reach { $program }.
    }
    .help = Send it again.
# Nobody knows whether the model has read it, so it isn’t sent again by itself.
message_uncertain = It isn’t certain whether this message has arrived. It isn’t sent again by itself.
    .help = Look at the chat before you send it again.

# --- Programs, parts and restarts

# $program is the program in which a chat runs, for example Claude Code.
program_not_there = { $computer ->
        [here] { $program }, which runs this chat, isn’t installed on this computer.
        [unnamed] { $program }, which runs this chat, isn’t installed on that computer.
       *[other] { $program }, which runs this chat, isn’t installed on { $computer }.
    }
    .help = Install it, then send your message again.
program_off = { $program }, which runs this chat, is switched off.
    .help = Switch it on, then send your message again.
program_not_allowed = Your company’s rules don’t let { $program } run for this chat.
    .help = Ask whoever manages the computer, or start a chat in another program.
program_broken = { $program }, which runs this chat, doesn’t start.
    .help = Let { -cortexkit } check itself. It says what’s wrong.
    .command = ck doctor
program_starting = { $program ->
        [missing] The program that runs this chat is starting. This goes on by itself.
       *[other] { $program } is starting. This goes on by itself.
    }
program_ended = { $program ->
        [missing] The program that runs this chat ended in the middle of the answer.
       *[other] { $program } ended in the middle of the answer.
    }
    .help = Look at what’s there, then ask it to go on.
# $part is another part of CortexKit.
part_not_answering = { $part } doesn’t answer, and this chat needs it.
    .help = Try again in a moment. If this continues, let { -cortexkit } check itself.
    .command = ck doctor
part_refused = { $part } refused something that this chat needs.
    .help = Try again in a moment. If this continues, let { -cortexkit } check itself.
    .command = ck doctor
# The chat’s earlier messages have to be prepared before each answer.
memory_unavailable = The earlier messages of this chat couldn’t be prepared for the answer, so it ended.
    .help = Try again in a moment. If this continues, let { -cortexkit } check itself.
    .command = ck doctor
restarting = { -cortexkit } is restarting. This goes on by itself afterwards.
cut_by_restart = A restart cut this answer off, and it couldn’t be continued.
    .help = Look at what’s there, then ask it to go on.
repeats_itself = { $tool ->
        [missing] The model repeated the same step again and again, so the answer was stopped.
       *[other] The model used { $tool } the same way again and again, so the answer was stopped.
    }
    .help = Say in other words what you want.
steps_used_up = { $limit ->
        [missing] The answer reached the number of steps that’s set for it.
        [one] The answer reached the one step that’s set for it.
       *[other] The answer reached the { $limit } steps that are set for it.
    }
    .help = Ask it to go on.
time_used_up = The answer reached the time that’s set for it.
    .help = Ask it to go on.
stop_not_finished = { $chats ->
        [missing] Not everything could be stopped yet.
        [one] One chat couldn’t be stopped yet.
       *[other] { $chats } chats couldn’t be stopped yet.
    }
    .help = Stop once more.
# The person pressed Stop, and before it took effect a newer answer had begun.
stop_too_old = Something newer has started since you pressed Stop, so it goes on.
    .help = Press Stop again to end that, too.
# For example the task that a helper worked for.
work_ended = The work that this belonged to has ended, so this ended, too.
tool_not_run = { $tool ->
        [missing] The tool wasn’t used.
       *[other] { $tool } wasn’t used.
    }
tool_uncertain = { $tool ->
        [missing] It isn’t certain whether the tool did its work.
       *[other] It isn’t certain whether { $tool } did its work.
    }
    .help = Look at the result before it’s done again.
newer_part_needed = { $part ->
        [missing] A part of { -cortexkit } is too old for this.
       *[other] { $part } is too old for this.
    }
    .help = Install the updates.
# A fault of ours.
runner_fault = Something went wrong inside { -cortexkit }.
    .help = Try again. If it happens again, let { -cortexkit } check itself.
    .command = ck doctor
