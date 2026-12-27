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
automation_conflict = An automation is paused, because two versions of it contradict each other.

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
    .help = Look in a minute whether the session is there, before you send it again.

# The folder isn't approved for the project.
folder_not_approved = { $folder ->
        [missing] This folder isn’t approved for the project.
       *[other] The folder { $folder } isn’t approved for the project.
    }
    .help = Approve it in the project, or choose another one.

# The folder doesn't exist, or it isn't a folder.
folder_not_found = { $folder ->
        [missing] This folder isn’t there.
       *[other] The folder { $folder } isn’t there.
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
    .help = Change it there.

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
    .help = Have the hire proposed again, so that you see what is new.

# The list of what the persona installs couldn't be made in time, or got too old.
hire_install_expired = This hire waited too long, so nobody was hired.
    .help = Have it proposed again.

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
    .help = Have it proposed again, so that you see the new version.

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
hire_program_busy = The program that runs this Fonso’s chat is busy.
    .help = { $again ->
        [by_itself] It’s tried again by itself.
       *[other] Retire this Fonso and hire it again.
    }

# The program in which the Fonso's chat should run can't start new chats.
hire_program_too_old = The program that runs this Fonso’s chat can’t start new chats.
    .help = { $again ->
        [by_itself] Install the updates. Then it’s tried again by itself.
       *[other] Install the updates. Then retire this Fonso and hire it again.
    }

# The program in which the Fonso's chat runs doesn't answer.
hire_program_unreachable = The program that runs this Fonso’s chat isn’t answering.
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
import_program_missing = { $computer ->
        [here] The program that this chat comes from isn’t installed on this computer.
        [unnamed] The program that this chat comes from isn’t installed on that computer.
       *[other] The program that this chat comes from isn’t installed on { $computer }.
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
program_change_past_stop = It’s too late to stop this change. It finishes, or goes back by itself.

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

# Several starts in a row failed, so it only reads. A newer version is needed; a restart alone doesn't help.
starts_failed = { -agent-coordination } failed to start several times, so it only reads and changes nothing.
    .help = Install a newer version, or let { -cortexkit } check itself.
    .command = ck doctor

# The check of the Fonso's memory didn't finish within an hour. Nothing changed.
switch_check_stalled = The check of this Fonso’s memory didn’t finish within an hour, so nothing changed.
    .help = Try again later.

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

# The program that runs the task couldn't be reached or can't do what the task needs.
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
