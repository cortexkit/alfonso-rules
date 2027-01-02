# The answer had no text.
answer_empty = The answer is empty.
    .help = Write something, or choose one of the answers.

# The answer to a permission question can't carry pictures.
answer_without_pictures = The answer to this question can’t carry pictures.
    .help = Send it without them.

# An older app can't tell two skills with the same name apart.
app_mixes_up_skills = This app can’t tell which of two skills with the same name you mean.
    .help = Update the app.

# The app sent a request again with other content. Nothing was changed.
app_repeated_wrongly = The app sent this twice with different content.
    .help = Try again.

# The app has to show what the change does, and this version can't.
app_too_old_for_change = This app is too old for this change.
    .help = Update the app, then try again.

# The work that asked has ended, so an answer can't reach it any more.
asker_gone = The work that asked this has ended, so your answer can’t reach it.
    .help = If it still matters, tell the Fonso in its chat.

# An earlier change of this automation is still being set up.
automation_being_set_up = This automation is still being set up.
    .help = Look again in a moment.

# The change was saved, and setting it up hasn't finished yet.
automation_change_open = Your change is saved, but the automation isn’t set up yet.
    .help = Look again in a moment.

# Two versions of an automation contradict each other, so it is paused.
automation_conflict = { $automations ->
        [missing] An automation is paused, because two versions of it contradict each other.
        [one] { $automations } is paused, because two versions of it contradict each other.
       *[other] { $automations } are paused, because two versions of each contradict each other.
    }

# An automation that isn't in the Fonso's list has to be turned on in a change of its own.
automation_needs_own_change = This automation can’t be turned on together with other changes.
    .help = Turn it on first, then change the rest.

# The automation isn't installed on this computer.
automation_not_installed = { $computer ->
        [here] This automation isn’t installed on this computer.
        [unnamed] This automation isn’t installed on that computer.
       *[other] This automation isn’t installed on { $computer }.
    }
    .help = Install it first.

# The automation's package, or something that it needs, isn't available on this computer.
automation_not_possible_here = { $computer ->
        [here] This automation can’t run on this computer, because something it needs is missing.
        [unnamed] This automation can’t run on that computer, because something it needs is missing.
       *[other] This automation can’t run on { $computer }, because something it needs is missing.
    }

# The automation couldn't be turned on. The cause of the part that runs it follows.
automation_refused = This automation couldn’t be turned on.

# A task that runs again and again in the background fails each time. It is tried again by itself and can recover.
background_work_failing = Some of { -agent-coordination }’s regular work in the background keeps failing. It’s tried again by itself.
    .help = If this continues, let { -cortexkit } check itself.
    .command = ck doctor

# The message bus of this computer hasn't answered for a minute or more.
bus_unreachable = { -agent-coordination } can’t reach the { -message-bus }, so the apps and your other computers may show something old.
    .help = If this continues, let { -cortexkit } check itself.
    .command = ck doctor

# The person said no when the computer asked for a confirmation.
change_not_confirmed = “Verify it’s you” was answered with no.

# A part of CortexKit couldn't be reached, so nothing was changed.
change_not_made = A part of { -cortexkit } couldn’t be reached, so nothing was changed.
    .help = Try again.

# No answer came, so nobody knows yet whether the change was made.
change_unknown = It isn’t known yet whether this change was made.
    .help = Look again in a minute, before you try again.

# One of the chosen chats was imported before.
chat_already_here = One of these chats was already imported.
    .help = Leave it out, then try again.

# A module that may look into chats can't do its work in this one, so the chat isn't started without it.
chat_module_unusable = { $module } is allowed to look into your chats, but it can’t do that in this one, so the chat didn’t start.
    .help = Update { $module }, or turn it off.

# This can be either a Fonso’s chat or a quick session. The row supplies the name if known.
chat_moving = The chat is moving to another computer or switching to another program.
    .help = Try again when the move is finished.

# The program that runs the chat doesn't answer right now.
chat_program_not_running = { $program ->
        [missing] The chat program isn’t responding.
       *[other] { $program } isn’t responding.
    }
    .help = Check that it’s running, then try again.

# The installed version of the program that runs the chat can't follow a moved folder.
chat_program_too_old = { $program ->
        [missing] The chat program needs an update to use the new folder.
       *[other] { $program } needs an update to use the new folder.
    }
    .help = Install the updates, then try again.

# The program that runs a Fonso's chat doesn't say whether it is busy, so its messages wait.
chat_state_unreadable = Messages to a Fonso wait, because its program doesn’t say whether it is busy. They’re kept.

# The Fonso went on in another chat meanwhile, so the change wasn't sent.
chat_was_replaced = This Fonso went on in another chat, so nothing was changed.
    .help = Try again.

# Another computer took this one's place in the account, with its Fonsos. Whoever starts something here (hires a Fonso, imports chats, changes a Fonso's program) reads this.
computer_starts_nothing = { $computer ->
        [here] Another of your computers replaced this one, so nothing starts here.
        [unnamed] Another of your computers replaced that computer, so nothing starts there.
       *[other] Another of your computers replaced { $computer }, so nothing starts there.
    }
    .help = { $computer ->
        [here] Use your Fonsos on the other computer, or keep this one as a new computer.
        [unnamed] Use your Fonsos on the other computer, or keep that one as a new computer.
       *[other] Use your Fonsos on the other computer, or keep { $computer } as a new computer.
    }
    .command = ck callosum keep-as-new

# The computer can't show the question for a confirmation yet.
confirmation_not_ready = “Verify it’s you” can’t be shown yet.
    .help = Try again in a moment.

# The check of the database in the background didn't finish.
data_check_unfinished = { -agent-coordination } couldn’t finish the check of its data. That doesn’t mean that something is wrong with it.

# A tool or skill can't be given to the Fonso in the chosen way.
delivery_not_possible = This can’t be given to the Fonso that way.
    .help = Choose another way.

# The file changed while it was being read.
file_changed_meanwhile = This file changed while it was being opened.
    .help = Open it again.

# Only pictures can go with an answer.
file_not_picture = Only pictures can go with an answer.
    .help = Choose a PNG, JPEG, GIF or WebP picture.

# The file is larger than what can be sent.
file_too_large = This file is larger than { $most }.
    .help = Choose a smaller one.

# Several finished tasks wait to be recorded.
finished_work_waiting = Finished tasks are waiting to be recorded. Their results are kept.

# No answer came, so nobody knows yet whether the first message arrived.
first_message_unknown = It isn’t known yet whether your first message arrived.
    .help = Look in a minute whether the quick session is there, before you send it again.

# The folder isn't approved for the project.
folder_not_approved = { $folder ->
        [missing] This folder isn’t approved for the project.
       *[other] The folder { $folder } isn’t approved for the project.
    }
    .help = Approve it in the project, or choose another one.

# The folder doesn't exist, or it isn't a folder.
folder_not_found = { $folder ->
        [missing] There’s no such folder.
       *[other] There’s no folder at { $folder }.
    }
    .help = Choose another one.
# The folder can't be opened, often because the system asks whether CortexKit may.
folder_not_readable = { $folder ->
        [missing] This folder can’t be opened.
       *[other] The folder { $folder } can’t be opened.
    }
    .help = { $computer ->
        [here] If this computer asks whether { -cortexkit } may open it, allow it. Then try again.
        [unnamed] If that computer asks whether { -cortexkit } may open it, allow it there. Then try again.
       *[other] If { $computer } asks whether { -cortexkit } may open it, allow it there. Then try again.
    }

# The whole disk or the whole home folder was chosen.
folder_too_broad = This is your whole disk or your whole home folder.
    .help = Choose a folder inside of it.

# A Fonso can't take messages yet, because its computer was replaced by another one, is used again, or has its data from a backup. The reason says what is still missing.
fonso_admission_wait = { $reason ->
        [computer_replaced] Another computer took over. Messages are answered there now.
        [residence_pending] After a copy or restore, { -cortexkit } still needs to check where this Fonso works.
        [replacement_summary_pending] The original computer is back in use. { -cortexkit } is checking which work was interrupted.
        [folder_not_approved] The project folder still needs approval after the restore.
        [restored_chat_pending] { -cortexkit } is checking the restored chat with the program that runs it.
        [restored_chat_missing] This Fonso can’t answer because its chat is missing after the restore.
       *[other] This Fonso can’t take messages yet.
    }
    .help = { $reason ->
        [computer_replaced] Continue on the replacement computer.
        [residence_pending] Make sure the computer is online. If the check doesn’t finish, check for updates.
        [replacement_summary_pending] Messages wait until the check finishes.
        [folder_not_approved] Approve the project folder or choose its current location.
        [restored_chat_pending] Messages wait until the check finishes.
        [restored_chat_missing] Restore a backup that includes the chat or hire a new Fonso for the work.
       *[other] Check the Fonso’s status on its computer.
    }

# The Fonso is archived.
fonso_archived = { $fonso ->
        [unnamed] This Fonso is archived.
       *[other] { $fonso } is archived.
    }
    .help = Bring it back first.

# The Fonso's data is being copied to another computer and can't change for a few seconds.
fonso_data_moving = This Fonso is moving to another computer.
    .help = Try again in a few seconds.

# No living Fonso with this id is on this computer.
fonso_gone = { $computer ->
        [here] This Fonso isn’t on this computer any more.
        [unnamed] This Fonso isn’t on that computer any more.
       *[other] This Fonso isn’t on { $computer } any more.
    }

# Other Fonsos still report to this one.
fonso_has_reports = Other Fonsos still report to this one.
    .help = Let them report to somebody else first.

# The Fonso moved to another computer, so this copy of its data takes no changes.
fonso_moved_away = This Fonso moved to another computer.
    .help = Make the change there.

# The Fonso is moving to another computer.
fonso_moving = { $fonso ->
        [unnamed] This Fonso is moving to another computer.
       *[other] { $fonso } is moving to another computer.
    }
    .help = Make the change after the move.

# The Fonso lives on another computer, which keeps its settings.
fonso_on_other_computer = { $on ->
        [missing] { $fonso ->
                [unnamed] This Fonso runs on another computer.
               *[other] { $fonso } runs on another computer.
            }
        [unnamed] { $fonso ->
                [unnamed] This Fonso runs on another computer.
               *[other] { $fonso } runs on another computer.
            }
       *[other] { $fonso ->
                [unnamed] This Fonso runs on { $on }.
               *[other] { $fonso } runs on { $on }.
            }
    }
    .help = Change its settings there.

# The Fonso's hire is still being finished.
fonso_still_starting = { $fonso ->
        [unnamed] This Fonso is still being set up.
       *[other] { $fonso } is still being set up.
    }
    .help = Try again when it has started.

# Some answers of a form are missing or don't fit their question.
form_incomplete = Some answers in this form are missing or don’t fit.
    .help = Look at them again.

# The health report hasn't been renewed for a while, so it may not be true any more.
health_outdated = The status of { -agent-coordination } hasn’t been renewed for a while, so it may not be right any more.

# The new Fonso's chat couldn't be started, and nothing more exact is known.
hire_chat_not_started = The chat couldn’t be started.
    .help = { $again ->
        [by_itself] It’s tried again by itself.
       *[other] Retire this Fonso and hire it again.
    }

# The card has install choices that aren't made, or don't fit any more.
hire_choices_open = Some choices on this card are still open.
    .help = Make them, then approve the hire.

# The new Fonso's chat is there, but its first message couldn't be sent. It's tried again.
hire_first_message_unsent = The chat started, but its first message couldn’t be sent.
    .help = { $again ->
        [by_itself] It’s tried again by itself.
       *[other] Retire this Fonso and hire it again.
    }

# The folder in which the Fonso should start was taken out of its project.
hire_folder_left_project = The folder where this Fonso starts doesn’t belong to its project any more.
    .help = { $again ->
        [by_itself] Add it to the project again. Then it’s tried again by itself.
       *[other] Add it to the project again. Then retire this Fonso and hire it again.
    }

# The folder in which the Fonso should start doesn't exist any more.
hire_folder_missing = The folder where this Fonso starts isn’t there any more.
    .help = { $again ->
        [by_itself] Put it back. Then it’s tried again by itself.
       *[other] Retire this Fonso and hire it again with another folder.
    }

# The folder in which the Fonso should start isn't approved for its project.
hire_folder_not_approved = The folder where this Fonso starts isn’t approved for its project.
    .help = { $again ->
        [by_itself] Approve it in the project. Then it’s tried again by itself.
       *[other] Approve it in the project. Then retire this Fonso and hire it again.
    }

# What the persona installs changed after the hire was approved.
hire_install_changed = What this persona installs has changed, so nobody was hired.
    .help = { $by ->
        [missing] Have the hire proposed again, so that you see what is new.
        [unnamed] Have the hire proposed again, so that you see what is new.
       *[other] Ask { $by } to propose the hire again, so that you see what is new.
    }

# The list of what the persona installs couldn't be made in time, or got too old.
hire_install_expired = This hire waited too long, so nobody was hired.
    .help = { $by ->
        [missing] Have it proposed again.
        [unnamed] Have it proposed again.
       *[other] Ask { $by } to propose it again.
    }

# A part of CortexKit didn't accept something that the persona installs. Its cause follows.
hire_install_refused = This persona couldn’t be installed, so nobody was hired.

# The model that the Fonso was hired with isn't offered on this computer any more.
hire_model_not_offered = { $computer ->
        [here] The model for this Fonso isn’t available on this computer any more.
        [unnamed] The model for this Fonso isn’t available on that computer any more.
       *[other] The model for this Fonso isn’t available on { $computer } any more.
    }
    .help = { $again ->
        [by_itself] It’s tried again by itself. If the model is gone for good, retire this Fonso and hire it again with another model.
       *[other] Retire this Fonso and hire it again with another model.
    }

# The private folder of a Fonso without a project folder can't be opened.
hire_own_folder_unavailable = This Fonso’s own folder can’t be opened.
    .help = { $again ->
        [by_itself] Check that the disk works and has free space. The start is tried again by itself.
       *[other] Check that the disk works and has free space. Then retire this Fonso and hire it again.
    }

# The persona was updated after the hire was proposed, so the card isn't true any more.
hire_persona_changed = This persona changed after the hire was proposed, so nobody was hired.
    .help = { $by ->
        [missing] Have it proposed again, so that you see the new version.
        [unnamed] Have it proposed again, so that you see the new version.
       *[other] Ask { $by } to propose it again, so that you see the new version.
    }

# A hire can bring only a persona from CortexKit.
hire_persona_not_allowed = A Fonso can’t be hired with this persona.
    .help = Choose one from { -cortexkit }.

# The persona is still being installed or read.
hire_persona_not_ready = This Fonso’s persona isn’t ready yet.
    .help = { $again ->
        [by_itself] It’s tried again by itself.
       *[other] Retire this Fonso and hire it again.
    }

# A Fonso of this kind can't be hired in this project or workspace.
hire_place_not_possible = A Fonso like this can’t be hired here.
    .help = Choose another project or workspace.

# The program in which the Fonso's chat runs is busy.
hire_program_busy = { $program ->
        [missing] The program that runs this Fonso’s chat is busy.
       *[other] { $program }, the program that runs this Fonso’s chat, is busy.
    }
    .help = { $again ->
        [by_itself] It’s tried again by itself.
       *[other] Retire this Fonso and hire it again.
    }

# The program in which the Fonso's chat should run can't start new chats.
hire_program_too_old = { $program ->
        [missing] The program that runs this Fonso’s chat can’t start new chats.
       *[other] { $program }, the program that runs this Fonso’s chat, can’t start new chats.
    }
    .help = { $again ->
        [by_itself] Install the updates. Then it’s tried again by itself.
       *[other] Install the updates. Then retire this Fonso and hire it again.
    }

# The program in which the Fonso's chat runs doesn't answer.
hire_program_unreachable = { $program ->
        [missing] The program that runs this Fonso’s chat isn’t answering.
       *[other] { $program }, the program that runs this Fonso’s chat, isn’t answering.
    }
    .help = { $again ->
        [by_itself] Check that the program is running. The start is tried again by itself.
       *[other] Retire this Fonso and hire it again.
    }

# The proposal was answered, withdrawn, or isn't a hire.
hire_proposal_closed = This proposal isn’t open any more.

# The persona brings skills from a publisher that the person hasn't confirmed.
hire_publisher_unconfirmed = This persona brings skills from a publisher that you haven’t confirmed yet, so nobody was hired.
    .help = Install the persona yourself first, so that you can look at them.

# The workspace's folder isn't on this computer.
hire_workspace_folder_elsewhere = { $computer ->
        [here] The workspace’s folder isn’t on this computer.
        [unnamed] The workspace’s folder isn’t on that computer.
       *[other] The workspace’s folder isn’t on { $computer }.
    }
    .help = { $computer ->
        [here] { $again ->
                [by_itself] Choose a folder that is on this computer. Then it’s tried again by itself.
               *[other] Choose a folder that is on this computer. Then retire this Fonso and hire it again.
            }
        [unnamed] { $again ->
                [by_itself] Choose a folder that is on that computer. Then it’s tried again by itself.
               *[other] Choose a folder that is on that computer. Then retire this Fonso and hire it again.
            }
       *[other] { $again ->
                [by_itself] Choose a folder that is on { $computer }. Then it’s tried again by itself.
               *[other] Choose a folder that is on { $computer }. Then retire this Fonso and hire it again.
            }
    }

# The workspace's folder isn't approved yet.
hire_workspace_folder_not_approved = The workspace’s folder isn’t approved yet.
    .help = { $again ->
        [by_itself] Approve it in the workspace. Then it’s tried again by itself.
       *[other] Approve it in the workspace. Then retire this Fonso and hire it again.
    }

# The Fonso leads a workspace that has no folder yet.
hire_workspace_without_folder = The workspace has no folder yet.
    .help = { $again ->
        [by_itself] Choose one for the workspace. Then it’s tried again by itself.
       *[other] Choose one for the workspace. Then retire this Fonso and hire it again.
    }

# The import stopped for a reason that trying again doesn't cure.
import_cannot_repeat = Trying again can’t help this chat’s import.
    .help = Start a new import for it.

# The chat was written by a version of its program that can't be read yet. Nothing was created.
import_chat_too_new = This chat comes from a version of its program that { -cortexkit } can’t read yet.
    .help = Update { -cortexkit }, then try again.

# The chat couldn't be turned into one that CortexKit reads. The converter's own cause follows if it gave one. Nothing was created.
import_chat_unreadable = This chat couldn’t be converted, so nothing was created for it.

# The chat isn't the same any more as the copy that was checked. Trying again doesn't help.
import_copy_changed = This chat changed after it was checked, so its import stopped.
    .help = Start a new import for it.

# The import, or the chat in it, isn't there any more.
import_gone = This import isn’t there any more.
    .help = Look at your imports again.

# The chat should have joined as a hire under a Fonso that was retired meanwhile. Nothing was created.
import_main_fonso_gone = The Fonso that this chat was to report to was retired.
    .help = Import the chat again.

# The import of this chat stopped, because the program that runs it can't use the chat's model here, for example without a key for it.
import_model_not_usable = { $model ->
        [missing] The chat’s program can’t use the chat’s model here.
       *[other] The chat’s program can’t use { $model } here.
    }
    .help = Choose another model, or try again.

# There isn't enough free space on the disk to convert the chat. Nothing was created.
import_not_enough_space = There isn’t enough free space to convert this chat.
    .help = Free some space, then try again.

# The chat's import hasn't stopped, so there's nothing to try again.
import_not_stopped = This chat’s import hasn’t stopped, so there’s nothing to try again.

# The program in which the chat runs still looks for the chat's old folder.
import_old_folder = This chat can’t start in its new folder yet, because its program still looks for the old one.
    .help = Update { -cortexkit }, then try again.

# The Fonso exists, but its persona isn't installed on this computer.
import_persona_missing = { $computer ->
        [here] This Fonso’s persona isn’t installed on this computer.
        [unnamed] This Fonso’s persona isn’t installed on that computer.
       *[other] This Fonso’s persona isn’t installed on { $computer }.
    }
    .help = Install it, then try again. The Fonso and the chat stay as they are.

# The persona asks for choices that an import can't show. Nothing was created yet.
import_persona_needs_choices = This Fonso’s persona asks you to choose options, so nothing was created for this chat yet.
    .help = Install the persona yourself first, then try again.

# The persona for the imported chat couldn't be downloaded or installed. Nothing was created yet.
import_persona_not_installed = This Fonso’s persona couldn’t be installed, so nothing was created for this chat yet.
    .help = Check the internet connection and try again.

# A part of CortexKit refused to install the persona. Nothing was created yet.
import_persona_refused = A part of { -cortexkit } refused this Fonso’s persona, so nothing was created for this chat yet.
    .help = Try again. If the import stops again, update { -cortexkit }.

# The program that the chat comes from isn't installed here, and it's needed to read the chat. Nothing was created.
import_program_missing = { $program ->
        [missing] { $computer ->
            [here] The program that this chat comes from isn’t installed on this computer.
            [unnamed] The program that this chat comes from isn’t installed on that computer.
           *[other] The program that this chat comes from isn’t installed on { $computer }.
        }
       *[other] { $computer ->
            [here] This chat comes from { $program }, which isn’t installed on this computer.
            [unnamed] This chat comes from { $program }, which isn’t installed on that computer.
           *[other] This chat comes from { $program }, which isn’t installed on { $computer }.
        }
    }
    .help = Install it, then try again.

# The project's memories and notes couldn't be brought over. There is no chat in this row. The cause of the part that keeps them follows if it gave one.
import_project_memories_stopped = This project’s memories and notes couldn’t be brought over.

# The persona brings skills of a publisher that the person hasn't confirmed. Nothing was created yet.
import_publisher_unconfirmed = This Fonso’s persona brings skills from a publisher that you haven’t confirmed, so nothing was created for this chat yet.
    .help = Install the persona yourself first, so that you can look at them. Then try again.

# Another import is still running.
import_running = An import is already running.
    .help = Wait until it has finished, then try again.

# The import of the chat stopped, and nothing more exact is known.
import_stopped = This chat’s import stopped.

# The import stopped before a Fonso was created, and nothing more exact is known.
import_stopped_early = The import stopped before a Fonso was created for this chat.
    .help = Try again.

# The import stopped after the Fonso was created and can't go on.
import_stopped_for_good = The import of this chat stopped after its Fonso was created, and it can’t go on.
    .help = Retire that Fonso, then import the chat again.

# The copy of the chat's summaries stopped. Trying again goes on from there with the same Fonso.
import_summaries_stopped = The import stopped while copying this chat’s summaries.
    .help = Try again. The import continues where it stopped, with the same Fonso.

# The copy of the chat's undo history stopped. Trying again goes on from there with the same Fonso.
import_undo_history_stopped = The import stopped while copying this chat’s undo history.
    .help = Try again. The import continues where it stopped, with the same Fonso.

# The chat waits for the project's main Fonso, whose own import stopped.
import_waits_for_main_fonso = This chat waits for the head of its project, whose own import stopped.
    .help = Try that import again first.

# A part of Agent Coordination failed inside and can't go on safely. A restart clears it.
internal_fault = { -agent-coordination } has a fault inside and can’t do everything right now.
    .help = Restart it.

# No part of CortexKit on this computer offers what was chosen.
item_not_available = { $computer ->
        [here] Nothing on this computer offers this right now.
        [unnamed] Nothing on that computer offers this right now.
       *[other] Nothing on { $computer } offers this right now.
    }

# A meeting begins when enough of the invited are there. Until then nobody can write in it.
meeting_not_started = This meeting hasn’t started yet.
    .help = It starts by itself when enough members are there.

# Important messages to Fonsos have been waiting for minutes.
messages_waiting = Important messages to your Fonsos are waiting longer than usual. They’re kept.

# The chosen program doesn't offer this model on this computer.
model_not_offered = { $computer ->
        [here] { $model } isn’t available here.
        [unnamed] { $model } isn’t available on that computer.
       *[other] { $model } isn’t available on { $computer }.
    }
    .help = Choose another model.

# The persona needs this item, so it can't be switched off or changed.
needed_by_persona = This Fonso’s persona needs this, so it stays on.

# Every account of a model that could do the task is blocked, for example because its sign-in was refused.
no_account_usable = No account for this task’s models can be used.
    .help = Check your sign-ins.

# No model was available for the task, and nothing more exact is known.
no_model_available = No model was available for this task.
    .help = Ask its Fonso to start it again later.

# None of the models that may be used here can do the task: too weak, a missing ability, or too little room for the text. More models can be allowed.
no_model_fits = No model that you allow can do this task.
    .help = Allow more models, or sign in to another account.

# Models that could do the task exist, but all are used up or busy right now.
no_model_free = Every model that could do this task is busy or used up right now.
    .help = Ask this task’s Fonso to start it again later.

# No program on this computer can run this kind of task.
no_program_fits = { $computer ->
        [here] No program on this computer can run this task.
        [unnamed] No program on that computer can run this task.
       *[other] No program on { $computer } can run this task.
    }
    .help = Check that { -model-runner } is running, or install another agent program.

# Messages to a Fonso waited too long for a program that runs its chat.
no_program_for_messages = Messages to a Fonso couldn’t be delivered, because no program was there to take them. They’re kept and go out as soon as a program is there.

# Nobody knows more than that.
older_messages_cannot_move_now = { $fonso ->
        [unnamed] This Fonso’s chat can’t move to another program right now.
       *[other] { $fonso }’s chat can’t move to another program right now.
    }
    .help = Try again later.

# Nothing is lost by it that wasn’t lost before.
older_messages_damaged = { $fonso ->
        [unnamed] Some of this Fonso’s older messages are missing or damaged, so its chat can’t move to another program. The Fonso goes on working in its current program.
       *[other] Some of { $fonso }’s older messages are missing or damaged, so the chat can’t move to another program. { $fonso } goes on working in its current program.
    }

# A program can’t pass on some of the older messages as they are, and can as soon as there is a newer summary of the chat. That’s made without the person.
older_messages_need_summary = { $fonso ->
        [unnamed] Some of this Fonso’s older messages can’t come along to the other program before the chat’s history has been summarized again.
       *[other] Some of { $fonso }’s older messages can’t come along to the other program before the chat’s history has been summarized again.
    }
    .help = The summary is made automatically. Try again later.

# The older messages can't come along with the installed versions.
older_messages_need_update = { $fonso ->
        [unnamed] This Fonso’s older messages can’t come along to the other program yet.
       *[other] { $fonso }’s older messages can’t come along to the other program yet.
    }
    .help = Update { -cortexkit }, then try again.

# The chosen program can't read the Fonso's older messages.
older_messages_not_readable_there = { $fonso ->
        [unnamed] { $program } can’t read this Fonso’s older messages, so they would be missing there.
       *[other] { $program } can’t read { $fonso }’s older messages, so they would be missing there.
    }
    .help = Choose another program.

# The older messages weren't ready to come along, so the change didn't start.
older_messages_not_ready = { $fonso ->
        [unnamed] This Fonso’s older messages would have stayed behind, so the change to the other program didn’t start.
       *[other] { $fonso }’s older messages would have stayed behind, so the change to the other program didn’t start.
    }
    .help = Try again in a moment.

# Only the person can do this, from a signed-in app of theirs.
only_from_your_apps = Only you can do this, from your own signed-in apps.

# Another computer of the person has a version that can't do this yet.
other_computers_too_old = Not all of your computers can do this yet.
    .help = Update { -cortexkit } on the others.

# The database is damaged. Agent Coordination only reads, so nothing gets worse.
own_store_damaged = The database of { -agent-coordination } is damaged, so it only reads and changes nothing.
    .help = Let { -cortexkit } check itself to see what is wrong.
    .command = ck doctor

# Another program holds the database, often the version before that is still ending. It tries for up to a minute.
own_store_in_use = { -agent-coordination } waits for another program to let go of its database. This usually takes less than a minute.

# Agent Coordination couldn't read its own database at the last check.
own_store_unreadable = { -agent-coordination } couldn’t read its own database.
    .help = Check that the disk works and has free space.

# Answers to permission questions are taken in late or can't be read reliably.
permission_answers_slow = Your answers to permission questions are being handled slowly. None of them is lost.

# A persona of one's own can't build on the chosen one.
persona_base_not_possible = A persona of your own can’t build on this one.
    .help = Choose another one to build on.

# The persona was changed since the editor was opened.
persona_edited_meanwhile = This persona was changed since you opened it.
    .help = Open the newest version, then make your change.

# Fonsos with this persona are moving to another computer.
persona_in_move = { $fonsos ->
        [missing] Fonsos with this persona are moving to another computer.
        [one] { $fonsos } is moving to another computer with this persona.
       *[other] { $fonsos } are moving to another computer with this persona.
    }
    .help = Try again after the move.

# Fonsos or quick sessions still use the persona.
persona_in_use = { $fonsos ->
        [missing] Something still uses this persona.
        [one] { $fonsos } still uses this persona.
       *[other] { $fonsos } still use this persona.
    }
    .help = { $fonsos ->
        [missing] First choose another persona where this one is used.
        [one] Give this Fonso another persona first.
       *[other] Give them another persona first.
    }

# The person already has a persona with this name.
persona_name_taken = You already have a persona with this name.
    .help = Choose another name.

# Quick sessions start with this persona, and the changed version can't be used for them.
persona_needed_for_sessions = Quick sessions use this persona, and with this change they couldn’t start any more.
    .help = Choose another persona for them first.

# The persona isn't installed on this computer.
persona_not_installed = { $computer ->
        [here] This persona isn’t installed on this computer.
        [unnamed] This persona isn’t installed on that computer.
       *[other] This persona isn’t installed on { $computer }.
    }
    .help = Install it, or choose another one.

# The persona is saved, and the running chat hasn't taken it yet.
persona_not_taken_yet = The new persona is saved, but the chat doesn’t use it yet.
    .help = Choose it once more to try again.

# The persona is made for Fonsos, or uses settings that a quick session doesn't have.
persona_only_for_fonsos = This persona works only for Fonsos, not for quick sessions.
    .help = Choose another persona.

# How a Fonso writes to the person can't be changed in a persona of one's own.
persona_option_fixed = This option can’t be changed in a persona of your own.

# The persona that this one builds on has an option with the same name.
persona_option_taken = The persona that this one builds on already has an option with this name.
    .help = Give yours another name.

# Something that the persona needs, a package or a tool, isn't available on this computer.
persona_part_missing = { $computer ->
        [here] Something that this persona needs isn’t available on this computer.
        [unnamed] Something that this persona needs isn’t available on that computer.
       *[other] Something that this persona needs isn’t available on { $computer }.
    }
    .help = Choose another persona, or install what is missing.

# The persona's instructions use something that doesn't exist, or a bracket is missing. A list of the places comes with the refusal.
persona_text_has_errors = The persona’s instructions have errors.
    .help = Correct them, then save again.

# The persona builds on one that builds on another, too many times.
persona_too_many_layers = This persona builds on too many others.
    .help = Choose one to build on that is closer to the original.

# The plan that the question belongs to is being reviewed again, so the question will change.
plan_being_reviewed = This plan is being reviewed again right now.
    .help = Answer when the new version is there.

# The part that keeps the plugins didn't answer.
plugins_unread = The plugins of this Fonso couldn’t be checked.
    .help = Try again.

# The Fonso already runs on the chosen program.
program_already_used = { $fonso ->
        [unnamed] This Fonso already runs on { $program }.
       *[other] { $fonso } already runs on { $program }.
    }

# The chosen program can't run a Fonso's chat.
program_cannot_host = { $program } can’t run this Fonso’s chat.
    .help = Choose another program.

# This change isn't known any more.
program_change_gone = This change isn’t there any more.

# A part of CortexKit that the change needs isn't running.
program_change_needs_part = { $module ->
        [missing] A part of { -cortexkit } isn’t running, so the change to the other program can’t start.
       *[other] { $module } isn’t running, so the change to the other program can’t start.
    }
    .help = { $module ->
        [missing] Try again when everything is running.
       *[other] Try again when { $module } is running.
    }

# The change has gone too far to be stopped. It finishes, or goes back by itself.
program_change_past_stop = It’s too late to stop this change. Either it finishes, or the Fonso goes back to its old program by itself.
# A change of the program is already running for this Fonso.
program_change_running = { $fonso ->
        [unnamed] This Fonso is already changing to another program.
       *[other] { $fonso } is already changing to another program.
    }

# It couldn't be checked just now whether the Fonso's memory can follow.
program_change_unchecked = { $fonso ->
        [unnamed] It couldn’t be checked whether this Fonso’s memory can come along.
       *[other] It couldn’t be checked whether { $fonso }’s memory can come along.
    }
    .help = Try again in a moment.

# The program that runs the chat can't change the model of a running chat.
program_keeps_model = The program that runs this chat can’t change the model of a running chat.
    .help = Install the updates, or start a new chat with the other model.

# The program that should run the chat isn't running, or can't start one now.
program_not_ready = { $program } can’t start a chat right now.
    .help = Try again in a moment, or choose another program.

# The project's folder is being moved right now, so nothing new starts in it for a moment.
project_folder_changing = This project’s folder is being moved right now, so nothing new starts in it.
    .help = Try again in a moment.

# None of the project's folders is on this computer, or the chosen one isn't.
project_folder_not_here = { $folder ->
        [missing] { $computer ->
                [here] This project’s folder isn’t on this computer.
                [unnamed] This project’s folder isn’t on that computer.
               *[other] This project’s folder isn’t on { $computer }.
            }
       *[other] { $computer ->
                [here] This project’s folder { $folder } isn’t on this computer.
                [unnamed] This project’s folder { $folder } isn’t on that computer.
               *[other] This project’s folder { $folder } isn’t on { $computer }.
            }
    }
    .help = { $computer ->
        [here] Choose a folder that is on this computer, or choose another computer.
        [unnamed] Choose a folder that is on that computer, or choose another computer.
       *[other] Choose a folder that is on { $computer }, or choose another computer.
    }

# Another import is setting up the main Fonso of one of the projects.
project_gets_fonso = A Fonso is already being set up for one of these projects.
    .help = Try again when it’s there.

# The project already has its first Fonso.
project_has_fonso = { $fonso ->
        [missing] This project already has a head.
        [unnamed] This project already has a head.
       *[other] This project already has a head, { $fonso }.
    }
    .help = { $fonso ->
        [missing] Hire this one so that it reports to the head of the project.
        [unnamed] Hire this one so that it reports to the head of the project.
       *[other] Hire this one so that it reports to { $fonso }.
    }

# The project has a Fonso whose hire didn't finish.
project_has_unfinished_hire = { $fonso ->
        [unnamed] A Fonso was hired for this project, but that hire didn’t finish.
       *[other] { $fonso } was hired for this project, but that hire didn’t finish.
    }
    .help = { $fonso ->
        [unnamed] Retire that Fonso, then hire again.
       *[other] Retire { $fonso }, then hire again.
    }

# The project isn't known on this computer. If it was just made, it can take a moment.
project_unknown_here = { $computer ->
        [here] This computer doesn’t know this project.
        [unnamed] That computer doesn’t know this project.
       *[other] { $computer } doesn’t know this project.
    }
    .help = If you have just made it, try again in a moment.

# The project or workspace has no folder.
project_without_folder = This project or workspace has no folder yet.
    .help = Choose a folder for it first.

# The hire is to report to the project's first Fonso, and there is none.
project_without_fonso = This project has no head yet that a new Fonso could report to.
    .help = Hire the head of the project first.

# The list of projects couldn't be read, so nothing was started.
projects_unreadable = Your projects can’t be read right now, so nothing was started.
    .help = Try again in a moment.

# The hire has no purpose.
purpose_missing = Say what this Fonso is for.

# The purpose has more characters than allowed.
purpose_too_long = { $most ->
        [missing] Your description of what this Fonso is for is too long.
        [one] Your description of what this Fonso is for is too long. It can have at most { $most } character.
       *[other] Your description of what this Fonso is for is too long. It can have at most { $most } characters.
    }

# The question has an answer already, for example from another device. It isn't replaced.
question_answered = This question already has an answer.

# The question or its choices changed while the person was answering.
question_changed = This question changed while you were answering.
    .help = Look at it again, then answer.

# The question was closed meanwhile.
question_closed = This question is already closed.

# The question isn't on this computer any more.
question_gone = This question isn’t there any more.

# What the person did with the question couldn't be saved.
question_not_saved = This couldn’t be saved.
    .help = Try again.

# The question isn't addressed to the person.
question_not_yours = This question isn’t for you to answer.

# A worker's or hire's question was sent to a Fonso first. Only that one can answer it, or pass it on to the person.
question_waits_for_fonso = { $fonso ->
        [missing] This question is for another Fonso.
        [unnamed] This question is for another Fonso.
       *[other] This question is for { $fonso }.
    }
    .help = { $fonso ->
        [missing] The Fonso can answer, or pass the question on to you.
        [unnamed] The Fonso can answer, or pass the question on to you.
       *[other] { $fonso } can answer, or pass the question on to you.
    }

# A note that won't be fixed needs a reason.
reason_missing = Say why this won’t be fixed.

# Agent Coordination couldn't read or write its database for a moment.
records_not_readable_now = { -agent-coordination } can’t get to its records right now.
    .help = Try again in a moment.

# Some stored messages between the parts were invalid and were left out.
records_skipped = { -agent-coordination } skipped some messages that it couldn’t read.

# A field of the release has a value that can't be used.
release_details_wrong = Something in the details of this release can’t be used.
    .help = Check the details, then try again.

release_has_local_skills = This persona can’t be released, because it uses skill folders that only this computer has.
    .help = Publish those skills first, or take them out of the persona.

# The persona builds on one that isn't in the Catalog, so others couldn't install it.
release_needs_catalog_base = This persona can’t be published, because it builds on one that isn’t in the Catalog.
    .help = Build it on a persona from the Catalog first.

# The folder of the release couldn't be written.
release_not_written = The folder of this release couldn’t be written.
    .help = Check whether there is enough free space, then try again.

# The same release is already being prepared.
release_running = This release is already being prepared.
    .help = Wait until it’s finished.

# This version of the persona was released before.
release_version_taken = This version is already published.
    .help = Choose a higher version number.

# The persona is the same as in its last release.
release_without_changes = Nothing has changed since this persona was last published.

# The chosen Fonso already reports to this one, directly or through others.
reports_in_a_circle = These Fonsos would report to each other.
    .help = Choose somebody else to report to.

# Reporting to another Fonso needs a newer version on this computer.
reports_to_needs_update = A Fonso that reports to another one needs a newer version of { -cortexkit }.
    .help = Update { -cortexkit }, or hire it without somebody it reports to.

# The chosen Fonso can't have others report to it, or belongs to another workspace.
reports_to_not_possible = A Fonso can’t report to the one you chose.
    .help = Choose another one from the same workspace.

# A request has been waiting for its answer much longer than usual.
request_slow = A request to { -agent-coordination } is taking much longer than usual.

# The restore of this part was cut off after it had begun to move the folders. Undoing it works from every point; the old data is still there.
restore_cut_off = The restore stopped halfway, so your Fonsos aren’t back yet.
    .help = { $computer ->
        [here] Undo the restore, then start it again. The data that was on this computer before is still there.
        [unnamed] Undo the restore, then start it again. The data that was on that computer before is still there.
       *[other] Undo the restore, then start it again. The data that was on { $computer } before is still there.
    }

# Another computer's backup can't be put in place here, because Fonsos that live here now are in it, too, with older data, or came here by a
# move and have no place in it. $fonsos are their names. The restore was refused before anything was touched.
fonso_not_made_here = { $fonsos ->
        [missing] { $computer ->
                [here] A Fonso that lives on this computer now would lose newer data with this backup, so nothing was changed.
                [unnamed] A Fonso that lives on that computer now would lose newer data with this backup, so nothing was changed.
               *[other] A Fonso that lives on { $computer } now would lose newer data with this backup, so nothing was changed.
            }
        [one] { $computer ->
                [here] { $fonsos } lives on this computer now and would lose newer data with this backup, so nothing was changed.
                [unnamed] { $fonsos } lives on that computer now and would lose newer data with this backup, so nothing was changed.
               *[other] { $fonsos } lives on { $computer } now and would lose newer data with this backup, so nothing was changed.
            }
       *[other] { $computer ->
                [here] { $fonsos } live on this computer now and would lose newer data with this backup, so nothing was changed.
                [unnamed] { $fonsos } live on that computer now and would lose newer data with this backup, so nothing was changed.
               *[other] { $fonsos } live on { $computer } now and would lose newer data with this backup, so nothing was changed.
            }
    }
    .help = { $fonsos ->
        [missing] Bring the backup back on another computer, or move this Fonso to another computer first.
        [one] Bring the backup back on another computer, or move this Fonso to another computer first.
       *[other] Bring the backup back on another computer, or move them to another computer first.
    }

# A Fonso's move to another computer has ended, and the Fonso stays where it was, usable as before. A plugin that the Fonso needs can't be used on the computer that the Fonso should have moved to. Both computers and the phones show this, so it must not say "here". $module is the plugin. The person fixes it on that other computer and then starts the move again.
move_part_missing = { $problem ->
        [switched_off] { $module } is switched off on the computer that the Fonso should go to, and the Fonso needs it.
        [too_old] { $module } is too old on the computer that the Fonso should go to, and the Fonso needs it.
        [not_running] { $module } doesn’t run on the computer that the Fonso should go to, and the Fonso needs it.
        [not_installed] { $module } isn’t installed on the computer that the Fonso should go to, and the Fonso needs it.
       *[other] { $module } can’t be used on the computer that the Fonso should go to, and the Fonso needs it.
    }
    .help = { $problem ->
        [switched_off] Switch it on there, then move the Fonso again.
        [too_old] Update it there, then move the Fonso again.
        [not_running] Start it there, then move the Fonso again.
        [not_installed] Install it there, then move the Fonso again.
       *[other] Look at it there, then move the Fonso again.
    }

# The review or the note isn't there any more.
review_gone = This review isn’t there any more.

# The note is longer than what can be saved.
review_note_too_long = This note is too long.
    .help = Make it shorter, or write two.

# The room was just created and isn't there yet on every computer.
room_being_created = This room is still being created.
    .help = Try again in a moment.

# The room's copy on this computer is being built again.
room_being_repaired = This room is already being repaired.
    .help = You get a notice when it’s done.

# The room has too many changes to work off at this moment.
room_busy = This room is busy.
    .help = Try again in a moment.

# Only members can invite somebody into the room.
room_by_invitation = You can enter this room only by invitation.
    .help = Ask somebody who is in it.

# It can't be proven which computer has the room's first and true records, so a repair could lose posts.
room_cannot_be_repaired = This room can’t be repaired safely.
    .help = Create a new one to go on.

# The room couldn't be read or written. The person can see in the room whether the change is there.
room_change_unsaved = It isn’t certain whether this change to the room was saved.
    .help = Look at the room before you try again.

# The room was closed. It can be read, and nothing in it can change.
room_closed = This room is closed.
    .help = Create a new one to go on.

# The room's records contradict each other, so nothing is written to it until it's repaired.
room_damaged = This room is damaged.
    .help = Repair it, then try again.

# The person is a member of the room already.
room_entered_already = You are already in this room.

# The Fonso was invited before, or is a member already.
room_fonso_already_in = { $fonso ->
        [missing] This Fonso is already in this room.
        [unnamed] This Fonso is already in this room.
       *[other] { $fonso } is already in this room.
    }

# The Fonso has no chat that could take part in a room.
room_fonso_has_no_chat = { $fonso ->
        [missing] This Fonso has no running chat.
        [unnamed] This Fonso has no running chat.
       *[other] { $fonso } has no running chat.
    }
    .help = Start it, then invite the Fonso again.

# The Fonso that should be removed isn't a member of the room any more.
room_fonso_not_in = { $fonso ->
        [missing] This Fonso isn’t in this room any more.
        [unnamed] This Fonso isn’t in this room any more.
       *[other] { $fonso } isn’t in this room any more.
    }

# Where the Fonso runs couldn't be read, or its computer doesn't answer.
room_fonso_place_unknown = { $fonso ->
        [missing] This Fonso can’t be reached right now.
        [unnamed] This Fonso can’t be reached right now.
       *[other] { $fonso } can’t be reached right now.
    }
    .help = Try again in a minute.

# The room isn't on this computer any more.
room_gone = This room isn’t there any more.

# The person, other people and the one who leads the room can't be taken out of it.
room_member_stays = { $who ->
        [you] You can’t remove yourself from a room. Leave the room instead.
        [person] Only Fonsos can be removed from a room.
       *[other] The Fonso that leads a room can’t be removed from it.
    }

# Members of a meeting can be changed only by somebody who is in it.
room_members_only_here = You can change the members only of a meeting that you’re in.
    .help = Join it first.

# Posts in rooms haven't reached the Fonsos for five minutes or more. They are kept.
room_messages_stuck = Posts in rooms aren’t reaching your Fonsos right now. They’re kept.

# The room is whole, or was repaired meanwhile.
room_not_damaged = This room isn’t damaged, so there’s nothing to repair.

# The person isn't a member of the room, or left it before.
room_not_member = You aren’t in this room.

# An older room that lives on one computer only can't have members from another one.
room_only_on_this_computer = { $computer ->
        [here] { $fonso ->
                [missing] This room is only on this computer, and this Fonso lives on another one.
                [unnamed] This room is only on this computer, and this Fonso lives on another one.
               *[other] This room is only on this computer, and { $fonso } lives on another one.
            }
        [unnamed] { $fonso ->
                [missing] This room is only on that computer, and this Fonso lives on another one.
                [unnamed] This room is only on that computer, and this Fonso lives on another one.
               *[other] This room is only on that computer, and { $fonso } lives on another one.
            }
       *[other] { $fonso ->
                [missing] This room is only on { $computer }, and this Fonso lives on another computer.
                [unnamed] This room is only on { $computer }, and this Fonso lives on another computer.
               *[other] This room is only on { $computer }, and { $fonso } lives on another computer.
            }
    }
    .help = Create a new room for both.

# The post is larger than a room takes.
room_post_too_long = This post is too long.
    .help = Shorten it, or attach it as a file.

# Too many posts came in a short time.
room_posts_too_fast = There were too many posts in a short time.
    .help = Try again in a moment.

# The repair couldn't be written down, and nothing changed.
room_repair_unsaved = The repair couldn’t be started, and nothing changed.
    .help = Try again.

# The words that sum up a closed room are larger than allowed.
room_summary_too_long = The summary is too long.
    .help = Shorten it, then close the room again.

# The room has no title.
room_title_missing = The room needs a title.

# The title has more characters than allowed.
room_title_too_long = { $most ->
        [one] A room’s title can have at most { $most } character.
       *[other] A room’s title can have at most { $most } characters.
    }

# A room is shared by all computers, and this one has no connection to the place that keeps their order.
rooms_not_connected = A room can’t be created right now, because the connection between your computers is missing.
    .help = Try again in a moment.

# The CortexKit service was updated, and the connection to it is being made again.
service_reconnecting = { -cortexkit } was updated, and { -agent-coordination } is connecting to it again. This can take a moment.

# The files of the session's persona are gone from this computer, so it can't continue.
session_cannot_go_on = This session can’t go on, because the files of its persona are gone.
    .help = Start a new session.

# The program that runs the chat doesn't answer. The chat is deleted as soon as it does.
session_deleted_later = This chat is deleted as soon as the program that runs it answers.
    .help = You don’t need to delete it again.

# The quick session was deleted.
session_gone = This session isn’t there any more.

# The first message of a quick session has to be text.
session_starts_with_text = A session’s first message has to be text.
    .help = Send files with the next message.

# The settings changed since the page was opened, on another device or by an update.
settings_changed_meanwhile = These settings changed since you opened them.
    .help = Look at them again, then make your change.

# The way to the other computers for shared rooms has been down for five minutes or more. Posts wait here.
shared_rooms_unreachable = Shared rooms can’t reach your other computers. Posts wait until they can.

# The place that the skill comes from can't be read right now.
skill_unreadable = This skill can’t be read right now.
    .help = Try again.

# CortexKit can't check the person's spending limits right now, so nothing was started.
spending_not_checked = { -cortexkit } can’t check your spending limits right now, so nothing was started.
    .help = Try again in a few minutes.

# Earlier spending is still being added up, so nothing was started. It isn't a limit, and it's over in half a minute.
spending_unsettled = { -spending-tracker } is still adding up what you’ve spent so far, so nothing was started.
    .help = Try again in a minute.
# Several starts in a row failed, so it only reads. A newer version is needed; a restart alone doesn't help.
starts_failed = { -agent-coordination } failed to start several times, so it only reads and changes nothing.
    .help = Install a newer version, or let { -cortexkit } check itself.
    .command = ck doctor

# The check of the Fonso's memory didn't finish within an hour. Nothing changed.
switch_check_stalled = The check of this Fonso’s memory didn’t finish within an hour, so nothing changed.
    .help = Try again later.

# The older messages have to be saved before a change of program, and the disk is too full for that. With both sizes the sentence says them.
# With only one it says neither, because one alone explains nothing.
switch_not_enough_space = { $needed ->
        [missing] { $computer ->
            [here] This computer doesn’t have enough free disk space for the change. Nothing moved.
            [unnamed] That computer doesn’t have enough free disk space for the change. Nothing moved.
           *[other] { $computer } doesn’t have enough free disk space for the change. Nothing moved.
        }
       *[other] { $free ->
            [missing] { $computer ->
                [here] This computer doesn’t have enough free disk space for the change. Nothing moved.
                [unnamed] That computer doesn’t have enough free disk space for the change. Nothing moved.
               *[other] { $computer } doesn’t have enough free disk space for the change. Nothing moved.
            }
           *[other] { $computer ->
                [here] The change needs { $needed } of free disk space, and this computer has { $free }. Nothing moved.
                [unnamed] The change needs { $needed } of free disk space, and that computer has { $free }. Nothing moved.
               *[other] The change needs { $needed } of free disk space, and { $computer } has { $free }. Nothing moved.
            }
        }
    }
    .help = Free some space, then try again.

# A part of CortexKit gave an answer that this version can't read.
switch_part_not_understood = { $module } gave an answer that this version of { -cortexkit } can’t read.
    .help = Update { -cortexkit }, then try again.

# A part of CortexKit refused a step of the change. That part's own cause follows if it gave one.
switch_part_refused = { $module } refused a step of the change to another program.

# A part of CortexKit gave no answer for ten minutes.
switch_part_silent = { $module } didn’t answer for ten minutes, so the change to another program stopped.
    .help = Check that { $module } is running, then try again.

# Saving the older messages made no progress for an hour. Nothing changed.
switch_saving_stalled = Saving this Fonso’s older messages made no progress for an hour, so nothing changed.
    .help = Try again later.

# The change of program stopped, and nothing more exact is known.
switch_stopped = The change to another program stopped before it finished.
    .help = Try again later.

switch_summary_spend_limit = { $resets ->
        [missing] The Fonso’s chat needed a summary first, but a spending limit is reached. Nothing moved.
       *[other] The Fonso’s chat needed a summary first, but a spending limit is reached. Nothing moved. Limit reset: { $resets }.
    }
    .help = Raise the limit or wait for it to reset before starting a new move.

# The summary of the chat made no progress for an hour, so the change was given up. Nothing changed.
switch_summary_stalled = The summary of this chat made no progress for an hour, so nothing changed.
    .help = Try again later.

# The Fonso's turn is paused for another reason, and a change can only begin after a turn.
switch_turn_paused = This Fonso is in the middle of an answer that is paused.
    .help = Stop that answer, then try again.

# The Fonso's turn was still running after 15 minutes, so the change was given up.
switch_turn_too_long = This Fonso was still answering after 15 minutes, so nothing changed.
    .help = Try again when it has finished.

# The Fonso's turn waits until its account's limit resets, and a change can only begin after a turn.
switch_turn_waits_for_limit = This Fonso is in the middle of an answer that waits for its account’s limit to reset.
    .help = Stop that answer, then try again.

# The Fonso's turn waits until the person signs in to its model's account again.
switch_turn_waits_for_sign_in = This Fonso is in the middle of an answer that waits for you to sign in again.
    .help = Sign in, or stop that answer. Then try again.

# The Fonso's turn waits for the person's answer about a spending limit.
switch_turn_waits_for_spending = This Fonso is in the middle of an answer that waits for you to decide about a spending limit.
    .help = Decide, or stop that answer. Then try again.

# The person answered the card about a task’s next cost with “Don’t allow”. The task ended. Nothing asks again by itself.
task_cost_declined = You didn’t allow what its next step costs, so it stopped.

# A running task has already switched models. No payment decision is needed.
task_goes_on_without_extra_cost = Goes on with a model that costs nothing extra, because a spending limit was reached. You don’t have to do anything.

# The task has not started. Anything new must stay general, without printing a service code. Agent Coordination names what is missing since 0.1.14.
task_waits_for_model = { $waits_for ->
    [missing] Waits for a model.
    [paid_choice] Waits for your decision about a pay-per-use key.
    [concurrency_full] Waits because its model already runs as many tasks as its account allows.
    [routing_outage] Waits because { -ai-model-routing } isn’t answering.
   *[other] Waits for a model.
}

# Title and body of the notice. Use the actual page name in this language.
work_waits_for_paid_choice = Work waits for your decision about a pay-per-use key.
work_waits_for_paid_choice_more = The only model that could do it uses a key where you pay for each use. Decide on the page “Sign-ins & keys” whether Fonsos may use it. Without your yes, the work goes on waiting.

# The account that the task ran on is used up. The work can go on after the reset or with another model.
task_account_used_up = The account for this task is used up.
    .help = It can go on after the limit resets, or with another model.

# The task was changed while a model was being chosen, so this start ended. Nothing ran.
task_changed_at_start = This task was changed while its model was being chosen, so it didn’t start.
    .help = Ask its Fonso to start it again.

# What the task can cost no longer fits what was approved, so it stopped before the next paid step. Starting it again checks the cost again.
task_cost_changed = What this task can cost has changed since it was approved, so the task stopped before the next step.
    .help = Ask its Fonso to start it again. The cost is checked again then.

# The run ended with an error and nothing was handed over.
task_ended_without_result = This task ended with an error and delivered nothing.

# The task failed, and nothing more exact is known.
task_failed = This task ended with an error.

# Files that the task was given couldn't be copied into its folder.
task_files_not_copied = The files for this task couldn’t be copied.

# The task's own copy of the project couldn't be made or prepared.
task_folder_failed = The copy of the project for this task couldn’t be prepared.

# The folder of a finished worker couldn't be saved several times in a row. It stays where it is.
task_folder_unsaved = The folder of a finished task couldn’t be saved. It stays where it is.
    .help = Check that the disk has free space.

# The run was started and never gave a sign of life.
task_never_answered = This task started but never answered.
    .help = Ask its Fonso to start it again.

# The first instructions didn't arrive at the program that should run the task.
task_never_started = This task never started, because its instructions didn’t arrive.
    .help = Ask its Fonso to start it again.

# The task had begun, but its next instructions didn't arrive.
task_next_message_lost = This task didn’t go on, because its next instructions didn’t arrive.
    .help = Ask its Fonso to start it again. It goes on with the work that is saved.

# The program that runs the task can't do what the task needs.
task_program_too_old = The program that runs this task can’t do what the task needs.
    .help = Update { -cortexkit }, then ask this task’s Fonso to start the task again.
# The program that runs the task couldn't be reached.
task_program_unreachable = The program that runs this task couldn’t be reached.
    .help = Check that it’s running, then ask this task’s Fonso to start the task again.

# The program that should run the task refused it.
task_refused_by_program = The program that runs this task refused it.

# The model's provider refused the task under its usage rules. Other words or another model can help.
task_refused_by_provider = { $company ->
        [missing] The rules for this model stopped this task.
       *[other] { $company }’s rules stopped this task.
    }
    .help = Ask for it in other words, or with another model.

# The model's run ended with an error. The runner's own cause follows if it gave one.
task_run_failed = The model’s work on this task ended with an error.

# The run was paused and didn't go on in time.
task_stayed_paused = This task was paused and didn’t go on.
    .help = Ask its Fonso to start it again.

# The run was stopped by something other than the Fonso, for example a restart.
task_stopped_from_outside = This task was stopped by something other than its Fonso, for example by a restart.
    .help = Ask its Fonso to start it again.

# The account was used up, and the same work went on with another model. Nothing to do.
task_went_on_elsewhere = The account for this task was used up, so the work went on with another model.

# The chosen end is in the past.
time_already_over = This time is already over.
    .help = Choose a later one.

# One import takes only so many chats.
too_many_chats = { $most ->
        [one] One import can take at most { $most } chat.
       *[other] One import can take at most { $most } chats.
    }
    .help = Import them in smaller groups.

# A Fonso can have only so many skills in view all the time.
too_many_skills_at_hand = { $most ->
        [one] A Fonso can have at most { $most } pinned skill.
       *[other] A Fonso can have at most { $most } pinned skills.
    }
    .help = Let it search for some of them instead.

# Two parts of CortexKit offer a tool with the same name, so only one of them can be on.
tools_with_same_name = { $tool ->
        [missing] Two tools have the same name, so they can’t both be on.
       *[other] Two tools are called { $tool }, so they can’t both be on.
    }
    .help = Turn one of them off.

# The last answer ended with an error. The runner's own cause follows if it gave one.
turn_failed = The last answer ended with an error.
    .help = Write again to go on.

# The chat is answering right now.
turn_running = A reply is in progress.
    .help = Try again when it has finished.

# Updates to other parts and computers have been waiting for five minutes or more. They go out by themselves.
updates_waiting = Updates from { -agent-coordination } are going out slowly, so the apps and your other computers may show something old for a while.

# The file didn't arrive whole.
upload_damaged = This file didn’t arrive whole.
    .help = Attach it again.

# The upload was cleared away or never arrived whole.
upload_gone = The file isn’t there any more.
    .help = Attach it again.

# All Fonsos sleep after a restore, so that none goes on with old work by itself. The person wakes them.
wake_fonsos = { $count ->
        [one] One Fonso is asleep after the restore, so that it doesn’t simply go on with old work.
       *[other] { $count } Fonsos are asleep after the restore, so that they don’t simply go on with old work.
    }
    .help = { $count ->
        [one] Wake it when you want it to work again.
       *[other] Wake each one when you want it to work again.
    }

# Automations' wake-ups haven't reached the Fonsos for five minutes or more. They are kept.
wakeups_stuck = Automations can’t wake your Fonsos right now. The wake-ups are kept.

# What Agent Coordination knows about running work and what is stored differ.
work_records_differ = { -agent-coordination }’s records of running work don’t match what is saved.

# Workers, lookups, reviews or hires are at work in the folder. The service sends a positive count.
work_running = { $count ->
        [0] Tasks are still running in this folder.
        [one] One task is still running in this folder.
       *[other] { $count } tasks are still running in this folder.
    }
    .help = Try again when the work is finished.

# The task has already ended.
worker_ended = This task has already ended.

# The worker isn't on this computer any more.
worker_gone = { $computer ->
        [here] This task isn’t on this computer any more.
        [unnamed] This task isn’t on that computer any more.
       *[other] This task isn’t on { $computer } any more.
    }

# The task is one step of a larger plan, so it can't be paused or stopped alone.
worker_part_of_plan = This task is one step of a larger plan.
    .help = { $fonso ->
        [missing] Its Fonso can pause or stop the whole plan.
        [unnamed] Its Fonso can pause or stop the whole plan.
       *[other] { $fonso } can pause or stop the whole plan.
    }

# Only the Fonso that gave the task can start it again.
worker_waits_for_fonso = { $fonso ->
        [missing] Only its Fonso can start this task again.
        [unnamed] Only its Fonso can start this task again.
       *[other] Only { $fonso } can start this task again.
    }
    .help = Ask for it in the Fonso’s chat.

# This kind of work can't be paused.
worker_without_pause = This kind of task can’t be paused.
    .help = Let it finish, or stop it.

### Phrases: the notices that somebody finds without having asked, the cards about modules in chats, and the lines about hiring and retiring a Fonso. A `…_more` stands below its title.

# Yes to the module.
allow = Allow

# The question whether a module that somebody else made may look into the person's chats.
allow_module = Allow “{ $module }” in your chats on { $on }?

# The same question when the module already has a yes and now wants to do more.
allow_module_more = Allow “{ $module }” to do more in your chats on { $on }?

# The change of a Fonso to another program was given up before anything moved. One of the `change_…` texts stands below and says why.
change_given_up = { $fonso } stays on { $from }.

# Why the change couldn't begin or go on. Nothing moved.
change_not_possible = The change from { $from } to { $to } was given up. { $why ->
        [unknown_chat] { -context-and-memory-manager } doesn’t know the Fonso’s chat, so its memory can’t come along.
        [memory_moving] The Fonso’s memory is already being moved.
        [memory_moved] The Fonso’s memory was already moved somewhere else.
        [busy] The Fonso’s chat was busy with another job. Try again later.
        [needs_an_answer] The Fonso has to answer once in its chat before its memory can come along. Send it a message, then try again.
        [memory_behind] The Fonso’s newest messages aren’t in its memory yet. Try again in a few minutes.
        [summaries_off] Summaries are off for the Fonso’s chat, so its memory can’t come along.
        [other_change_open] Another change of the Fonso’s chat is already open.
        [no_cut] The Fonso’s history can’t be split safely right now. Try again after its next answer.
        [no_history] The Fonso’s chat has no history yet, so there’s nothing to take along.
        [memory_not_ready] The Fonso’s memory wasn’t ready within 15 minutes. Try again later.
        [memory_refused] { -context-and-memory-manager } found something in the Fonso’s memory that can’t come along yet.
        [older_messages_differ] The list of the Fonso’s older messages doesn’t match the one from its last change. Trying again won’t help before an update.
        [older_messages_not_saved] { $from } can’t save the Fonso’s older messages for { $to } yet.
        [older_messages_not_read] { $to } can’t read the Fonso’s older messages yet. Update { -cortexkit }, then try again.
        [not_enough_space] { $computer ->
            [here] This computer doesn’t have enough free disk space. Free some, then try again.
            [unnamed] One of your computers doesn’t have enough free disk space. Free some, then try again.
           *[other] { $computer } doesn’t have enough free disk space. Free some, then try again.
        }
        [memory_left_behind] { $to } didn’t get the Fonso’s memory. Try again. If it stops there again, { $from } needs an update.
        [spending_limit] The Fonso’s chat needed a summary first, but a spending limit is reached. Raise the limit, or try again when it starts anew.
       *[other] Nothing moved. The Fonso’s page says more.
    }

# A part of CortexKit refused a step, gave no answer for ten minutes, or gave one that this version can't read.
change_part_failed = { $how ->
        [refused] { $module } refused a step of the change to { $to }, so nothing moved.
        [silent] { $module } gave no answer for ten minutes, so the change to { $to } was given up and nothing moved.
       *[not_understood] { $module } gave an answer that this version of { -cortexkit } can’t read, so the change to { $to } was given up and nothing moved.
    }

# A step before the move made no progress for an hour.
change_stalled = { $step ->
        [summary] The summary of its history made no progress for an hour, so the change to { $to } was given up.
        [check] The check of its memory didn’t finish within an hour, so the change to { $to } was given up.
       *[saving] Saving its older messages made no progress for an hour, so the change to { $to } was given up.
    } Try again later.

# The change of a Fonso to another program stopped halfway. The Fonso gets no messages until the person tries again and the change is finished.
change_stuck = { $fonso }’s change to { $to } stopped halfway.

# The text below the title of `change_stuck`.
change_stuck_more = Its messages wait until the change is finished. Open { $fonso }’s page to see why it stopped, and try again there.

# The Fonso's answer is paused, and a change can only begin after an answer.
change_turn_paused = { $why ->
        [limit] Its answer waits until the limit of its model’s account resets, and a change can only begin after an answer. Stop that answer, then try again.
        [spending] Its answer waits for your decision about a spending limit, and a change can only begin after an answer. Decide or stop the answer, then try again.
        [sign_in] Its answer waits until you sign in to its model’s account again, and a change can only begin after an answer. Sign in or stop the answer, then try again.
       *[other] Its answer is paused, and a change can only begin after an answer. Stop that answer, then try again.
    }

# The Fonso was still answering after 15 minutes.
change_turn_too_long = It was still answering after 15 minutes, so the change to { $to } was given up. Try again when it has answered.

# The last step of a change waits for the new program and goes on by itself.
change_waits = { $to } isn’t ready for { $fonso } yet.

# The text below the title of `change_waits`.
change_waits_more = The chat is saved, and the change goes on by itself as soon as { $to } answers. You don’t have to do anything.

# The person turned off or removed a module that may look into chats. The chats go on without it.
chat_module_gone = { $how ->
        [removed] { $computer ->
            [here] { $module } was removed from this computer.
            [unnamed] { $module } was removed from a computer.
           *[other] { $module } was removed from { $computer }.
        }
       *[stopped] { $computer ->
            [here] { $module } was turned off on this computer.
            [unnamed] { $module } was turned off on a computer.
           *[other] { $module } was turned off on { $computer }.
        }
    }

# The text below the title of `chat_module_gone`.
chat_module_gone_more = Your chats go on without it. What it would have checked or changed now goes to the model as it is.

# The person turned off or removed a module that some Fonsos' personas need. Those can't use the tools that it checks. All other chats go on without it.
chat_module_gone_needed = { $how ->
        [removed] { $computer ->
            [here] { $module } was removed from this computer.
            [unnamed] { $module } was removed from a computer.
           *[other] { $module } was removed from { $computer }.
        }
       *[stopped] { $computer ->
            [here] { $module } was turned off on this computer.
            [unnamed] { $module } was turned off on a computer.
           *[other] { $module } was turned off on { $computer }.
        }
    }

# The text below the title of `chat_module_gone_needed`.
chat_module_gone_needed_more = { $fonsos ->
        [missing] A Fonso needs it, and can’t use the tools that it checks until it’s back.
        [one] { $fonsos } needs it, and can’t use the tools that it checks until it’s back.
       *[other] These Fonsos need it, and can’t use the tools that it checks until it’s back: { $fonsos }.
    } Your other chats go on without it.

# No to the module.
do_not_allow = Don’t allow

# Fonsos can't take messages for ten minutes or longer, because their computer was replaced or its data was restored.
fonso_admission_wait_notice = { $computer ->
        [here] { $fonsos } can’t take messages on this computer right now.
        [unnamed] { $fonsos } can’t take messages on one of your computers right now.
       *[other] { $fonsos } can’t take messages on { $computer } right now.
    }

# The text below the title of `fonso_admission_wait_notice`: why they can't take messages, and what the person can do. It is about one or more Fonsos, so it names none.
fonso_admission_wait_notice_more = { $reason ->
        [computer_replaced] The computer was replaced by another one, and messages are answered there.
        [residence_pending] The computer’s data was copied or restored, and { -cortexkit } still has to confirm which Fonsos work on it. Messages wait until then. Make sure that the computer is online. If it stays like this, check for updates.
        [replacement_summary_pending] The computer is used again after another one had taken its place, and { -cortexkit } is still finding out which work was cut off. Messages wait until then.
        [folder_not_approved] The data comes from a backup, and the project’s folder isn’t approved on the computer yet. Approve it, or choose where the folder is now. Messages wait until then.
        [restored_chat_pending] The data comes from a backup, and { -cortexkit } is still checking the chat with the program that runs it. Messages wait until then.
       *[restored_chat_missing] There is no chat on the computer, and nobody can answer without one. Bring back a backup that has the chat, or hire a new Fonso for the work.
    }

# Title of a notice. A Fonso came back from a backup, but its chat wasn't in it.
fonso_chat_missing = { $fonso }’s chat isn’t in the backup.

# The text below that title.
fonso_chat_missing_more = Its board, tasks and messages are here, but it can’t answer without its chat. Bring back another backup that has the chat, or hire a new Fonso for its work.

# A Fonso's chat can't take new instructions and tools, because something changed that is fixed when a chat begins. It goes on working as before.
fonso_chat_takes_no_changes = New instructions and tools don’t reach { $fonso } any more.

# The text below the title of `fonso_chat_takes_no_changes`.
fonso_chat_takes_no_changes_more = CortexKit changed something that is fixed when a chat begins. { $fonso } still works as before. To bring it up to date, move it to another program: that begins a new chat and keeps its history.

# The first message that starts a Fonso's chat was refused. It's tried again in an hour, or when the model or the folder changes.
fonso_chat_not_started = { $fonso }’s chat didn’t start.

# The text below the title of `fonso_chat_not_started`.
fonso_chat_not_started_more = Its waiting messages are kept. The next try is within an hour, or at once when you change its model or its project folder.

# The program that runs a Fonso's chat refused a message for good. The others are kept until that program restarts or the Fonso's setup changes.
fonso_chat_refuses_messages = { $fonso }’s chat refuses its messages.

# The text below the title of `fonso_chat_refuses_messages`.
fonso_chat_refuses_messages_more = { $waiting ->
        [1] The waiting message is kept. It’s tried again when the program that runs the chat restarts, or when you change { $fonso }’s setup.
       *[other] All { $waiting } waiting messages are kept. They’re tried again when the program that runs the chat restarts, or when you change { $fonso }’s setup.
    }
# A Fonso was retired. The files that it made for itself are still on the computer where it worked.
fonso_files_kept = { $computer ->
        [here] { $fonso }’s own files are still on this computer.
        [unnamed] { $fonso }’s own files are still on a computer.
       *[other] { $fonso }’s own files are still on { $computer }.
    }

# The text below the title of `fonso_files_kept`.
fonso_files_kept_more = { $fonso } is retired, but its files aren’t deleted. They are in { $folder }. Copy what you want to keep. Then you can delete the folder.

# A Fonso moved, but the files that it made for itself stayed on the old computer.
fonso_files_stayed = { $computer ->
        [here] { $fonso }’s own files stayed on this computer.
        [unnamed] { $fonso }’s own files stayed on the old computer.
       *[other] { $fonso }’s own files stayed on { $computer }.
    }

# The text below the title of `fonso_files_stayed`.
fonso_files_stayed_more = They are in { $folder }. Copy the ones that it needs to its new computer, and ask { $fonso } there which folder it works in.
fonso_files_left_more = All the files are still in { $folder }. { $count ->
        [1] Left out: { $files }
       *[other] { $count } files were left out: { $files }
    }
fonso_files_not_archived = { $how ->
        [all] { $fonso }’s own files aren’t in the archive.
       *[some] Some of { $fonso }’s own files aren’t in the archive.
    }
fonso_files_not_archived_more = The files are still in { $folder }. Archiving doesn’t delete them.
fonso_files_not_written = { $computer ->
        [here] Some of { $fonso }’s own files couldn’t be written on this computer.
        [unnamed] Some of { $fonso }’s own files couldn’t be written on its new computer.
       *[other] Some of { $fonso }’s own files couldn’t be written on { $computer }.
    }
fonso_files_not_written_more = All the files are still on the computer that { $fonso } came from. { $count ->
        [1] Left out: { $files }
       *[other] { $count } files were left out: { $files }
    }
fonso_files_stayed_some = { $computer ->
        [here] Some of { $fonso }’s own files stayed on this computer.
        [unnamed] Some of { $fonso }’s own files stayed on the old computer.
       *[other] Some of { $fonso }’s own files stayed on { $computer }.
    }

# The Fonso's folder isn't approved in its project any more, so it gets no messages.
fonso_folder_not_approved = { $fonso } waits until you approve its folder.

# The text below the title of `fonso_folder_not_approved`.
fonso_folder_not_approved_more = { $waiting ->
        [1] The waiting message is kept.
       *[other] All { $waiting } waiting messages are kept.
    } As soon as you approve the folder in its project, everything goes out.

# The program that runs a Fonso's chat has refused its messages for at least five minutes. They are tried again. The refusal's own cause or words follow.
fonso_gets_no_messages = { $fonso } isn’t receiving messages.

# The text below the title of `fonso_gets_no_messages`.
fonso_gets_no_messages_more = The program that runs its chat keeps refusing them. { $waiting ->
        [1] The waiting message is kept and tried again.
       *[other] All { $waiting } waiting messages are kept and tried again.
    }

# The program that runs a Fonso's chat refused its messages, and trying again doesn't help until the chat is set up anew.
fonso_messages_on_hold = { $fonso }’s messages are on hold.

# The text below the title of `fonso_messages_on_hold`.
fonso_messages_on_hold_more = The program that runs its chat refused them, and trying again doesn’t help. { $waiting ->
        [1] The waiting message is kept.
       *[other] All { $waiting } waiting messages are kept.
    } Everything goes out once the chat is set up anew, for example when { $fonso } changes to another program.

# Nobody is signed in at the provider of the Fonso's model on this computer.
fonso_needs_sign_in = { $fonso } needs a sign-in.

# The text below the title of `fonso_needs_sign_in`.
fonso_needs_sign_in_more = { $computer ->
        [here] It works with { $company }, and nobody is signed in there on this computer.
        [unnamed] It works with { $company }, and nobody is signed in there on its computer.
       *[other] It works with { $company }, and nobody is signed in there on { $computer }.
    } Sign in, or give it another model. Its messages wait until then.

# The approval for what the work can cost no longer fits it, so nothing was sent.
fonso_needs_spending_check = { $fonso } waits for a new check of the cost.

# The text below the title of `fonso_needs_spending_check`.
fonso_needs_spending_check_more = The approval from before doesn’t fit this work any more, so nothing was sent. Write to { $fonso } to go on. The cost is checked again then.

# Good news: an earlier wait ended, and the waiting messages are going out.
fonso_runs_again = { $fonso } runs again, and its waiting messages are going out.

# Three or more turns of a Fonso in a row ended with an error. The last one's own cause follows if it gave one.
fonso_turns_fail = { $count ->
        [1] { $fonso } can’t answer: its last turn ended with an error.
       *[other] { $fonso } can’t answer: its last { $count } turns ended with an error.
    }

# The text below the title of `fonso_turns_fail`.
fonso_turns_fail_more = This began at { $since }. Its messages wait until a turn works again.

# A question to the person has been open for some time, and the Fonso can't go on without the answer.
fonso_waits_for_answer = { $fonso } has waited { $waited } for your answer.

# The Fonso's persona or chats need a module that the person hasn't allowed.
fonso_waits_for_module = { $fonso } waits for { $module }, which you haven’t allowed in its chats.

# The text below the title of `fonso_waits_for_module`.
fonso_waits_for_module_more = Allow it there, or give { $fonso } another persona.

# None of the accounts that a Fonso can use is free. Its messages are tried again by themselves.
fonso_without_account = { $fonso } can’t run, because no account for its model is free.

# The text below the title of `fonso_without_account`.
fonso_without_account_more = Its messages are kept and go out as soon as an account is free, or when you give it another model.

# Two or more Fonsos were reported on another computer in one check, which is no normal move. None of their chats was ended.
fonsos_reported_elsewhere = { $computer ->
        [here] Several Fonsos of this computer were reported on another one at once.
        [unnamed] Several Fonsos of one computer were reported on another one at once.
       *[other] Several Fonsos of { $computer } were reported on another computer at once.
    }

# The text below the title of `fonsos_reported_elsewhere`.
fonsos_reported_elsewhere_more = That’s no normal move, so none of their chats was ended. Look at each one’s page to see where it runs. If one really moved, restart { -agent-coordination } after its move has finished.

# Second paragraph below `records_set_back`: these Fonsos joined after the time to which the records were set back, so their chats aren't known here.
fonsos_without_chat = { $fonsos } can’t answer, because they joined after that time. Retire them and hire them again.

# The persona's installation changed after the first yes, so the hire needs another one.
hire_again_approve = Hire { $name } although what the persona installs has changed?

# Why the question comes a second time.
hire_changed = What the persona installs changed after your first yes, so the hire waits for a new one.

# The question in a list; the page behind it has the facts.
hire_fonso = Hire a new Fonso named { $name }?

# The computer on which it will live.
hire_lives_on = The new Fonso lives on { $on }, the computer of the Fonso that proposes it.

# Its model.
hire_model = Model: { $model }.

# The persona of the proposed Fonso.
hire_persona = Persona: { $persona }.

# The program that its chat runs in.
hire_program = Program: { $program }.

# What the new Fonso is for; the Fonso's own words follow.
hire_purpose = Purpose:

# The folder in which its chat starts.
hire_starts_in = It starts in the folder { $folder }.

# The short word by which other Fonsos address it.
hire_tag = Tag: { $tag }.

# The same for the Fonso that leads a workspace.
hire_workspace_head = Hire a new workspace head named { $name }?

# What the module may do.
hook_answer_add = Can read the model’s answers and add text to them.

# What the module may do.
hook_answer_read = Can read the model’s answers.

# What the module may do.
hook_call_ask = Can ask you before a tool call runs.

# What the module may do.
hook_call_change = Can change a tool call before it runs.

# What the module may do. A tool call is one step of a Fonso, such as a command or a changed file.
hook_call_stop = Can stop a tool call before it runs.

# What the module may do.
hook_message_add = Can read your messages and add text to them.

# What the module may do.
hook_message_change = Can read your messages and change them before the model sees them.

# What the module may do.
hook_message_read = Can read your messages.

# Stands before a line that the last yes doesn't cover, on a card for more.
hook_new = New:

# The same with more than five tools; their names stand in a fact of the card.
hook_only_count = { $count ->
        [one] Only for { $count } tool.
       *[other] Only for { $count } tools.
    }

# After one of the lines about tool calls or results: it holds for these tools only, at most five.
hook_only_tools = Only for { $tools }.

# What the module may do.
hook_result_add = Can read what tools return and add text to it.

# What the module may do.
hook_result_change = Can read what tools return and change it before the model or a program sees it.

# What the module may do.
hook_result_read = Can read what tools return.

# Label of a list of more than five tool names, for the line that says `hook_only_count`.
hook_tools = { $what ->
        [call_stop] Tool calls that it can stop
        [call_ask] Tool calls that it can ask you about
        [call_change] Tool calls that it can change
        [result_change] Tools whose results it can read and change
        [result_add] Tools whose results it can read and add text to
       *[result_read] Tools whose results it can read
    }

# How far the yes goes. Always on the card.
hook_until_removed = This permission is for all your Fonsos on { $on } and for the work they hand out, until you revoke it on the Permissions page.

# What happens while the module isn't running.
hook_waits_calls = If it isn’t running, these tool calls don’t run.

# What happens while the module isn't running.
hook_waits_messages = If it isn’t running, your messages can’t be sent.

# What happens while the module isn't running.
hook_waits_results = If it isn’t running, the model doesn’t get what these tools return.

# An import ended, and nothing came over. `chats` is 0 when only memories and notes of projects were to come.
import_brought_nothing = { $chats ->
        [0] The memories and notes of your projects couldn’t be brought over.
        [1] The chat couldn’t be brought over.
       *[other] None of the { $chats } chats came over.
    }

# The text below the title of `import_brought_nothing`.
import_brought_nothing_more = { $again ->
        [yes] See in the import what stopped it, and try again.
       *[no] See in the import what stopped it.
    }

# Good news: an import ended, and everything came over. `chats` is 0 when only memories and notes of projects were brought over.
import_finished = { $computer ->
        [here] { $chats ->
            [0] The memories and notes of your projects are here.
            [1] The chat is here.
           *[other] All { $chats } chats are here.
        }
        [unnamed] { $chats ->
            [0] The memories and notes of your projects were brought over.
            [1] The chat was brought over.
           *[other] All { $chats } chats were brought over.
        }
       *[other] { $chats ->
            [0] The memories and notes of your projects are on { $computer } now.
            [1] The chat is on { $computer } now.
           *[other] All { $chats } chats are on { $computer } now.
        }
    }

# An import ended, and some of its chats didn't come over.
import_finished_in_part = { $chats ->
        [one] { $ready } of { $chats } chat came over.
       *[other] { $ready } of { $chats } chats came over.
    }

# The text below the title of `import_finished_in_part`.
import_finished_in_part_more = { $again ->
        [yes] See in the import what stopped the others, and try them again.
       *[no] See in the import what stopped the others.
    }

# The text below the title of `import_finished`.
import_finished_more = Every Fonso of these projects can use these memories and notes.
# Last sentence when at least one chat came over.
import_long_chats = A long chat can take a few minutes to show all its messages.

# How many projects' memories and notes didn't come over. Stands before the sentence that says where to see why.
import_projects_failed = { $projects ->
        [1] The memories and notes of one project couldn’t be brought over.
       *[other] The memories and notes of { $projects } projects couldn’t be brought over.
    }

# An import of nothing but memories and notes ended, and only some projects' came over.
import_projects_in_part = { $projects ->
        [one] The memories and notes of { $ready } of { $projects } project came over.
       *[other] The memories and notes of { $ready } of { $projects } projects came over.
    }

# An import ended. All chats came over, but the memories and notes of some projects didn't.
import_projects_missing = { $computer ->
        [here] { $chats ->
            [1] The chat is here, but not everything came along.
           *[other] All { $chats } chats are here, but not everything came along.
        }
        [unnamed] { $chats ->
            [1] The chat was brought over, but not everything came along.
           *[other] All { $chats } chats were brought over, but not everything came along.
        }
       *[other] { $chats ->
            [1] The chat is on { $computer } now, but not everything came along.
           *[other] All { $chats } chats are on { $computer } now, but not everything came along.
        }
    }

# Where the reasons are, after `import_projects_failed` or below `import_projects_in_part`.
import_see_why = { $again ->
        [yes] See in the import why, and try again there.
       *[no] See in the import why.
    }

# A persona that is installed.
install_persona = Persona { $name } { $version }:

# A persona that another one builds on, installed with it.
install_persona_needed = Persona { $name } { $version }, which another one builds on:

# A role for workers that is installed.
install_role = Role for workers { $name } { $version }:

# A skill that is installed.
install_skill = Skill { $name } { $version }:

# A message that was reported as not delivered did arrive.
message_delivered_late = Your message to { $fonso } did arrive after all.

# The text below the title of `message_delivered_late`.
message_delivered_late_more = { $to ->
        [missing] The other computer
        [unnamed] The other computer
       *[other] { $to }
    } accepted it in time, and { $computer ->
        [here] this computer
        [unnamed] the computer that passed it on
       *[other] { $computer }
    } only heard of it now. Don’t send it again.

# The person's message couldn't be passed on to the computer on which the Fonso lives. One of the three `message_not_delivered_…` texts stands below.
message_not_delivered = Your message didn’t reach { $fonso }.

# A message with a file can't be passed on to another computer yet.
message_not_delivered_file = { $fonso } lives on { $to ->
        [missing] another computer
        [unnamed] another computer
       *[other] { $to }
    }, and a message with a file can’t be passed on there yet. Send it in { $fonso }’s chat in Alfonso instead.

# The message is too long to be passed on to another computer.
message_not_delivered_long = { $fonso } lives on { $to ->
        [missing] another computer
        [unnamed] another computer
       *[other] { $to }
    }, and your message is too long to be passed on there. Split it, or send it in { $fonso }’s chat in Alfonso instead.

# The other computer wasn't reachable for days. The start of the message follows as its own paragraph.
message_not_delivered_offline = { $fonso } lives on { $to ->
        [missing] another computer
        [unnamed] another computer
       *[other] { $to }
    }, and that computer hasn’t been reachable for { $waited }. Send your message again once { $to ->
        [missing] that computer
        [unnamed] that computer
       *[other] { $to }
    } is on.

# Label of the module's name on the card.
module = Module

# What holds while a card for more is open.
module_as_before_until_answer = Until you answer, { $module } does only what you allowed before.

# What holds while the card is open.
module_unused_until_answer = Until you answer, { $module } isn’t used in any chat.

# A Fonso runs on the other computer, but that one hasn't confirmed within an hour that it has all of its data. The copy here stays.
move_unconfirmed = { $fonso }’s move to { $to ->
        [missing] another computer
        [unnamed] another computer
       *[other] { $to }
    } hasn’t finished.

# The text below the title of `move_unconfirmed`.
move_unconfirmed_more = It runs there, but that computer hasn’t confirmed yet that it has all the data. { $computer ->
        [here] The copy here stays as it is.
        [unnamed] The copy on the old computer stays as it is.
       *[other] The copy on { $computer } stays as it is.
    }

# Label of the path of the module's program.
program = Program

# The program that runs the chats of these Fonsos has taken no message for some time. The messages are kept.
program_takes_no_messages = Messages aren’t reaching { $module }.

# The text below the title of `program_takes_no_messages`.
program_takes_no_messages_more = { $fonsos } got none for { $stuck }. They wait and arrive once it works again.

# Title of a notice. The folder of a project was taken out of it while chats worked there, and no other folder took its place.
project_folder_gone = Some chats have lost their project’s folder.

# The text below the title of `project_folder_gone`.
project_folder_gone_more = The folder { $folder } was taken out of its project, and no other folder took its place. The Fonsos and quick sessions that worked there wait. To let them go on, add this folder to the project again.

# An update was undone or a backup was put back, so what happened in between is missing in the records.
records_set_back = { -cortexkit }’s records are from an earlier time.

# The text below the title of `records_set_back`.
records_set_back_more = What happened between { $from } and { $to } is missing: messages may be lost or arrive twice, finished work may look open, and questions that you answered are open again.

# The question whether a hired Fonso is retired for good.
retire_fonso = Retire the hired Fonso { $fonso }?

# What a yes to retiring does.
retire_means = Retiring is permanent. The Fonso’s chat is deleted, its work stops and its questions close, so save what you still need from the chat first.

# This computer's copy of a shared room couldn't be rebuilt and is gone from this computer. The other computers keep theirs. `room_why` follows.
room_copy_removed = { $computer ->
        [here] This computer’s copy of room “{ $room }” was removed, because it couldn’t be rebuilt.
        [unnamed] A computer’s copy of room “{ $room }” was removed, because it couldn’t be rebuilt.
       *[other] { $computer }’s copy of room “{ $room }” was removed, because it couldn’t be rebuilt.
    }

# What the notice says once the trouble is over.
room_flows_again = Messages are flowing again.

# A shared room gets nothing from the other computers any more.
room_gets_nothing = { $computer ->
        [here] Room “{ $room }” gets no messages from your other computers any more.
        [unnamed] Room “{ $room }” on one computer gets no messages from your other computers any more.
       *[other] Room “{ $room }” on { $computer } gets no messages from your other computers any more.
    }

# Posts of a shared room wait, because it isn't known on which computer a member lives.
room_holds_posts = Room “{ $room }” holds messages back.

# The text below the title of `room_holds_posts`.
room_holds_posts_more = For ten minutes it couldn’t tell on which computer some of its members are. The messages go out as soon as it knows.

# A damaged shared room was cut off from the other computers and goes on here, whole.
room_only_here = { $computer ->
        [here] Room “{ $room }” lives only on this computer now, with all its history.
        [unnamed] Room “{ $room }” lives only on one computer now, with all its history.
       *[other] Room “{ $room }” lives only on { $computer } now, with all its history.
    }

# The text below the title of `room_only_here`.
room_only_here_more = Your other computers don’t get its new posts any more.

# The repair brought back only a part. `room_why` stands before the body's sentence.
room_partly_rebuilt = { $computer ->
        [here] This computer’s copy of room “{ $room }” was only partly rebuilt.
        [unnamed] A computer’s copy of room “{ $room }” was only partly rebuilt.
       *[other] { $computer }’s copy of room “{ $room }” was only partly rebuilt.
    }

# The text below the title of `room_partly_rebuilt`.
room_partly_rebuilt_more = { $computer ->
        [here] { $before ->
            [missing] Posts back here: { $back }. The others can’t be read on this computer any more.
           *[other] Posts back here: { $back } of { $before }. The others can’t be read on this computer any more.
        }
        [unnamed] { $before ->
            [missing] Posts back there: { $back }. The others can’t be read on that computer any more.
           *[other] Posts back there: { $back } of { $before }. The others can’t be read on that computer any more.
        }
       *[other] { $before ->
            [missing] Posts back on { $computer }: { $back }. The others can’t be read on { $computer } any more.
           *[other] Posts back on { $computer }: { $back } of { $before }. The others can’t be read on { $computer } any more.
        }
    }

# One message of a shared room can't be read, and the ones behind it wait.
room_paused_damaged = Room “{ $room }” is paused.

# The text below the title of `room_paused_damaged`.
room_paused_damaged_more = A message from another computer is damaged, and the ones after it wait.

# Stands before `room_why` when this computer's own posts were passed on first.
room_posts_carried = { $computer ->
        [here] The posts that only this computer had are with your other computers now.
        [unnamed] The posts that only that computer had are with your other computers now.
       *[other] The posts that only { $computer } had are with your other computers now.
    }

# This computer's copy of a shared room was damaged and is whole again.
room_rebuilt = { $computer ->
        [here] This computer’s copy of room “{ $room }” was rebuilt.
        [unnamed] A computer’s copy of room “{ $room }” was rebuilt.
       *[other] { $computer }’s copy of room “{ $room }” was rebuilt.
    }

# The text below the title of `room_rebuilt`.
room_rebuilt_more = It has all the posts that your computers share.

# The repair of this computer's copy failed and changed nothing. `room_why` stands before the body's sentence.
room_still_damaged = { $computer ->
        [here] This computer’s copy of room “{ $room }” is still damaged.
        [unnamed] A computer’s copy of room “{ $room }” is still damaged.
       *[other] { $computer }’s copy of room “{ $room }” is still damaged.
    }

# The text below the title of `room_still_damaged`.
room_still_damaged_more = { $computer ->
        [here] Its messages here are unchanged.
        [unnamed] Its messages there are unchanged.
       *[other] Its messages on { $computer } are unchanged.
    }

# Why the repair of a room's copy failed.
room_why = { $why ->
        [incomplete] The other computers no longer have all the messages that are needed for it.
        [gap] The shared history has a gap, or two computers have different versions of the same room.
        [unreadable] A message in the shared history couldn’t be opened or saved.
       *[not_received] The shared history arrived incomplete or unreadable.
    }

# This computer has no permission for the rooms that the computers share.
rooms_not_allowed = { $computer ->
        [here] This computer isn’t allowed into the rooms that your computers share.
        [unnamed] One of your computers isn’t allowed into the rooms that they share.
       *[other] { $computer } isn’t allowed into the rooms that your computers share.
    }

# The text below the title of `rooms_not_allowed`.
rooms_not_allowed_more = Its shared rooms get no messages from the others.

# The shared rooms know this computer under another identity, so they don't take part here.
rooms_paused_identity = { $computer ->
        [here] Rooms that your computers share are paused on this computer.
        [unnamed] Rooms that your computers share are paused on one computer.
       *[other] Rooms that your computers share are paused on { $computer }.
    }

# The text below the title of `rooms_paused_identity`.
rooms_paused_identity_more = { $computer ->
        [here] This computer’s identity isn’t the one that the rooms know.
        [unnamed] That computer’s identity isn’t the one that the rooms know.
       *[other] { $computer }’s identity isn’t the one that the rooms know.
    }

# The next post to send was written by another computer, so nothing goes out.
rooms_stuck = { $computer ->
        [here] Messages in shared rooms don’t leave this computer.
        [unnamed] Messages in shared rooms don’t leave one of your computers.
       *[other] Messages in shared rooms don’t leave { $computer }.
    }

# The text below the title of `rooms_stuck`.
rooms_stuck_more = The next one to send was written by another computer.

# The scripts that a skill brings along and that a Fonso may run.
runs_scripts = Can run these scripts: { $scripts }
# The next paid step can cost more than what a spend limit has left. It goes on by itself when there is room.
spend_limit_too_little_left = Your spending limit of { $limit } { $period ->
        [day] a day
        [month] a month
       *[other] each period
    } may not be enough for the next step.

# The text below the title of `spend_limit_too_little_left`.
spend_limit_too_little_left_more = { $covers ->
        [everything] It counts all paid work.
        [fonso] { $name ->
            [missing] It counts what one of your Fonsos spends.
           *[other] It counts what the Fonso { $name } spends.
        }
        [project] { $name ->
            [missing] It counts what one of your projects spends.
           *[other] It counts what the project { $name } spends.
        }
        [sign_in] { $name ->
            [missing] It counts what is spent through one of your sign-ins.
           *[other] It counts what is spent through the sign-in { $name }.
        }
       *[other] It counts a part of your paid work.
    } { $left } is left, and { $used } is used or held for running work. It goes on by itself when other work has finished, when you raise the limit, or when the limit resets ({ $resets }).

# A spend limit that the person set is used up, so paid work is refused until it resets.
spend_limit_used_up = Your spending limit of { $limit } { $period ->
        [day] a day
        [month] a month
       *[other] each period
    } is used up.

# The text below the title of `spend_limit_used_up`.
spend_limit_used_up_more = { $covers ->
        [everything] It counts all paid work.
        [fonso] { $name ->
            [missing] It counts what one of your Fonsos spends.
           *[other] It counts what the Fonso { $name } spends.
        }
        [project] { $name ->
            [missing] It counts what one of your projects spends.
           *[other] It counts what the project { $name } spends.
        }
        [sign_in] { $name ->
            [missing] It counts what is spent through one of your sign-ins.
           *[other] It counts what is spent through the sign-in { $name }.
        }
       *[other] It counts a part of your paid work.
    } { $used } is used or held for running work. Paid work is refused until you raise the limit or it resets ({ $resets }).

# The last error below `fonso_turns_fail` when the chat had grown too long for the model.
turn_too_long = { $requested ->
        [one] The last request was about { $requested } token, more than the { $window } that the model takes.
       *[other] The last request was about { $requested } tokens, more than the { $window } that the model takes.
    }

# The same without the numbers.
turn_too_long_unknown = The last request was longer than the model takes.

# Work that a Fonso gave to a worker, to research or to an Athena review made no progress, and the Fonso didn't repair it after two alerts.
work_stuck = { $kind ->
        [worker] A worker of { $fonso } is stuck.
        [research] A research task of { $fonso } is stuck.
        [review] A review by several models for { $fonso } is stuck.
       *[other] Some work of { $fonso } is stuck.
    }

# The text below the title of `work_stuck`.
work_stuck_more = It made no progress for { $stuck }, and { $fonso } didn’t fix it after two alerts. Ask { $fonso } about it.

# The same when no single model is to blame: every model that this work may use is used up or busy.
work_waits_for_any_room = Work waits for room on a model.

# The text below the title of `work_waits_for_any_room`.
work_waits_for_any_room_more = { $count ->
        [1] One task has waited since { $since },
       *[other] { $count } tasks have waited since { $since },
    } because every model that this work may use is used up or busy. The next try is at { $next }, and the work goes on by itself.

# Work and Fonsos wait because every account of their model is used up or busy. They go on by themselves.
work_waits_for_room = Work waits for room on { $model }.

# The text below the title of `work_waits_for_room`.
work_waits_for_room_more = { $count ->
        [1] One task has waited since { $since }.
       *[other] { $count } tasks have waited since { $since }.
    } The next try is at { $next }, and the work goes on by itself.

# Title of a notice. A project's folder was moved. The folder in which a coding worker did its work isn't connected to the new place yet.
worker_folder_not_joined = A coding worker’s folder isn’t connected to its moved project.

# The text below the title of `worker_folder_not_joined`. The command at its end is typed as it is, so it stays in English, and nothing stands behind it.
worker_folder_not_joined_more = All its files are still in { $folder }. This is tried again every minute. To repair it yourself, open the project’s new folder in a terminal and run: git worktree repair

# After the person took the permission back, below the row on the Permissions page.
hook_removed_both = From now on, your Fonsos’ tool calls run without its check, and they see your messages and tool results without its changes.

# The same when the module only changed what the Fonsos see.
hook_removed_changes = From now on, your Fonsos see your messages and tool results without its changes.

# The same when the module only checked tool calls.
hook_removed_checks = From now on, your Fonsos’ tool calls run without its check.

# Why an allowed module isn't used, below its row on the Permissions page.
module_answer_faulty = The module { $module } runs, but its description of what it does in chats is faulty. Another version of the module can change that.

# What that means for the chats when they don't need the module. Follows one of the reasons.
module_chats_go_on = Your chats go on without this module.

# What that means for the chats when they need the module. Follows one of the reasons.
module_chats_wait = New chats wait until that changes, or until you turn the module off or revoke its permission on the Permissions page. Chats that already run go on as they are.

# A row on the Permissions page: the person said no to the module.
module_denied = { $module } isn’t allowed to work in your chats.

# The same when an earlier yes still stands and the person said no to more.
module_denied_more = { $module } isn’t allowed to do more in your chats than you allowed before.

# Why an allowed module isn't used. `programs` are the ones that run the chats.
module_needs_newer = { $programs ->
        [broca] The module { $module } needs something that { -model-runner } can’t do. A newer version of { -model-runner } or of the module can change that.
        [thalamus] The module { $module } needs something that { -third-party-harnesses } can’t do. A newer version of { -third-party-harnesses } or of the module can change that.
       *[both] The module { $module } needs something that { -model-runner } and { -third-party-harnesses } can’t do. Newer versions of both or of the module can change that.
    }

# Why an allowed module isn't used.
module_not_answering = The module { $module } runs, but didn’t answer when a chat last asked what it does.

# Why an allowed module isn't used. `programs` are the ones that run the chats.
module_not_supported = { $programs ->
        [broca] { -model-runner } can’t work with modules like { $module }. An update of { -model-runner } can change that.
        [thalamus] { -third-party-harnesses } can’t work with modules like { $module }. An update of { -third-party-harnesses } can change that.
       *[both] { -model-runner } and { -third-party-harnesses } can’t work with modules like { $module }. An update of both can change that.
    }

# Why an allowed module isn't used. `programs` are the ones that run the chats.
module_program_too_old = { $programs ->
        [broca] What the module { $module } does in chats needs a newer version of { -model-runner }.
        [thalamus] What the module { $module } does in chats needs a newer version of { -third-party-harnesses }.
       *[both] What the module { $module } does in chats needs newer versions of { -model-runner } and { -third-party-harnesses }.
    }

# Why an allowed module isn't used.
module_refused_to_say = The module { $module } runs, but refused to say what it does in chats.

# Heading of a row on the Permissions page: the permission is about the person's chats.
your_chats = Your chats

# The package with a Fonso's persona (its instructions and settings) isn't installed on its computer any more, for example because the computer joined others that don't have it. The Fonso goes on working.
fonso_persona_missing = { $computer ->
        [here] { $fonso }’s persona isn’t installed on this computer any more.
        [unnamed] { $fonso }’s persona isn’t installed on its computer any more.
       *[other] { $fonso }’s persona isn’t installed on { $computer } any more.
    }

# The text below the title of `fonso_persona_missing`. A Fonso's page is its page in Alfonso.
fonso_persona_missing_more = { $fonso } goes on with the instructions and tools that it has. To change something about it, install the persona again from the Catalog, or choose another one on { $fonso }’s page.

# A Fonso's chat after CortexKit went back to an older state, by an undo of an update or a restore: it goes on in its newest chat, waits for it, or that chat can't be found.
fonso_newest_chat = { $state ->
        [goes_on] { $fonso } goes on in its newest chat.
        [not_yet] { $fonso } can’t go on in its newest chat yet.
        [not_found] { $fonso }’s newest chat can’t be found.
        [not_known] { $fonso } can’t go on yet.
       *[newer_gone] { $fonso } stays in its current chat.
    }

# The text below the title of `fonso_newest_chat`: what happened and what is done next.
fonso_newest_chat_more = { $state ->
        [goes_on] After { -cortexkit } went back to an older state, it knew only an older chat of { $fonso }. It has found the newest one, and { $fonso } works there now.
        [not_yet] After { -cortexkit } went back to an older state, { $fonso } has to change over to its newest chat, and the program that runs that chat doesn’t accept the change yet. Its messages wait, and { -cortexkit } keeps trying.
        [not_found] After { -cortexkit } went back to an older state, it knows only an older chat of { $fonso }, which has ended. Its messages wait, and { -cortexkit } looks again every hour. If { $fonso } worked on another of your computers, start that computer.
        [not_known] { -cortexkit } went back to an older state, so it first has to find out which chat of { $fonso } is the newest. The program that knows it doesn’t answer yet. The messages for { $fonso } wait, and { -cortexkit } keeps asking.
       *[newer_gone] You chose the newer chat, but it isn’t there any more. { $fonso } goes on in its current chat.
    }
