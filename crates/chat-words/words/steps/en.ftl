### Short titles in a narrow step row. The same action also has words for when it is running and for counting it in a folded stretch.

# The action behind a worker title that does not have a more specific label. $action: its reported key, e.g. pause.
work_other_title = Work: { $action }
work_other_now = Managing workers

# Starts a new worker.
work_run_title = Start a worker
work_run_now = Starting a worker

# Accepts a completed worker’s delivery.
work_accept_title = Accept a worker’s delivery
work_accept_now = Accepting a worker’s delivery

# Rejects a completed worker’s delivery.
work_reject_title = Reject a worker’s delivery
work_reject_now = Rejecting a worker’s delivery

# Reads a completed worker’s delivery without deciding whether to accept it.
work_read_title = Read a worker’s delivery
work_read_now = Reading a worker’s delivery

# Sends a running worker an answer.
work_answer_title = Answer a worker
work_answer_now = Answering a worker

# Waits for the worker.
work_wait_title = Wait for a worker
work_wait_now = Waiting for a worker

# Stops a worker.
work_stop_title = Stop a worker
work_stop_now = Stopping a worker

# Lists work that was given to workers.
work_list_title = List delegated work
work_list_now = Listing delegated work

# Stores a new memory, not a change to an existing one.
memory_write_title = Save a memory
memory_write_now = Saving a memory

# Accepts a change the memory manager has suggested.
memory_accept_title = Accept a proposed memory change
memory_accept_now = Accepting a proposed memory change

# Keeps the saved memory rather than accepting a proposed change.
memory_keep_title = Keep a memory unchanged
memory_keep_now = Keeping a memory unchanged

# Saves new information in a memory that already exists.
memory_update_title = Update a memory
memory_update_now = Updating a memory

# Archives the memory without erasing it.
memory_archive_title = Archive a memory
memory_archive_now = Archiving a memory

# Combines memories into one.
memory_merge_title = Merge memories
memory_merge_now = Merging memories

# Looks for stored memories.
memory_read_title = Look up memories
memory_read_now = Looking up memories

# Uses a memory action that this app doesn’t name more precisely.
memory_other_title = Manage memories
memory_other_now = Managing memories

# Reads notes the Fonso saved.
note_read_title = Read notes
note_read_now = Reading notes

# Changes an existing note.
note_update_title = Update a note
note_update_now = Updating a note

# Dismisses one or more notes.
note_dismiss_title = Dismiss notes
note_dismiss_now = Dismissing notes

# Writes a new note.
note_write_title = Note
note_write_now = Writing a note

# Checks the status of a command running outside this turn.
command_check_title = Check a background command
command_check_now = Checking a background command

# Waits for a background command or for particular output.
command_wait_title = Wait for a background command
command_wait_now = Waiting for a background command

# Stops a background command.
command_stop_title = Stop a background command
command_stop_now = Stopping a background command

# Posts a message in a room.
room_post_title = Room post
room_post_now = Posting in a room

# Posts a message marked urgent in a room.
room_urgent_title = Room post · urgent
room_urgent_now = Posting in a room

# Creates a new room for Fonsos to talk in.
room_create_title = Opened a room
room_create_now = Opening a room

# Invites another Fonso to a room.
room_invite_title = Invited to a room
room_invite_now = Inviting to a room

# Joins an existing room.
room_join_title = Joined a room
room_join_now = Joining a room

# Leaves the room without closing it. The running line only knows that it manages rooms.
room_leave_title = Left a room
room_leave_now = Managing rooms

# Adjourns or closes a room.
room_close_title = Closed a room
room_close_now = Closing a room

# Turns notifications for a room off.
room_mute_title = Muted a room
room_mute_now = Muting a room

# Turns notifications for a room back on.
room_unmute_title = Unmuted a room
room_unmute_now = Unmuting a room

# Lists rooms rather than making a change to one.
room_list_title = Listed rooms
room_list_now = Listing rooms

# Reads what was posted in a room.
room_read_title = Read a room
room_read_now = Reading a room

# Changes the details of an existing question.
ask_updated_title = Updated the ask
ask_updated_now = Updating the ask

# Closes a question before an answer arrives.
ask_closed_title = Closed the ask
ask_closed_now = Closing the ask

# Lists the questions still known to the service.
ask_listed_title = Listed asks
ask_listed_now = Listing asks

# Reads a question and its details.
ask_read_title = Read an ask
ask_read_now = Reading an ask

# Reads a named function, type or other symbol in code.
read_symbol_title = Read a symbol
read_symbol_now = Reading a symbol

# Restores part of the chat’s earlier history to read it.
read_history_title = Read older history
read_history_now = Reading older history

# Reads the board where Fonsos leave notes for one another.
board_read_title = Read the board
board_read_now = Reading the board

# Changes the board where Fonsos leave notes.
board_update_title = Update the board
board_update_now = Updating the board

# Reads the next part of a program result that was too long to show at once.
program_more_title = Read more of a program’s result
program_more_now = Reading more of a program’s result

# Runs a program that calls the Fonso’s tools.
program_run_title = Run a program
program_run_now = Running a program

# Sets an automation that reminds the Fonso at a particular time.
reminder_title = Set a reminder
reminder_now = Setting a reminder

# Sends a notice that the app can show.
notice_send_title = Notify
notice_send_now = Sending a notice

# Looks up instructions that explain how to do a task.
how_to_title = Look up a how-to
how_to_now = Looking up a how-to

# Discards an inbox message.
message_discard_title = Discard a message
message_discard_now = Discarding a message

# Looks at messages that arrived from other Fonsos.
messages_read_title = Read messages
messages_read_now = Reading messages

# Lists other Fonsos the current Fonso can work with.
fonsos_list_title = List Fonsos
fonsos_list_now = Listing Fonsos

# Lists consultations with the panel of models.
panel_list_title = List consults
panel_list_now = Listing consults

# Reads a panel consultation.
panel_read_title = Read a consult
panel_read_now = Reading a consult

# Pauses a panel consultation.
panel_pause_title = Pause a consult
panel_pause_now = Pausing a consult

# Continues a paused panel consultation.
panel_resume_title = Resume a consult
panel_resume_now = Resuming a consult

# Stops a panel consultation.
panel_stop_title = Stop a consult
panel_stop_now = Stopping a consult

# Starts a new panel consultation.
panel_ask_title = Ask the panel
panel_ask_now = Asking the panel

# Counts files read.
read_files_did = { $count ->
    [one] Read { $count } file
   *[other] Read { $count } files
}

# Counts files edited.
edit_files_did = { $count ->
    [one] Edited { $count } file
   *[other] Edited { $count } files
}

# Counts files written.
write_files_did = { $count ->
    [one] Wrote { $count } file
   *[other] Wrote { $count } files
}

# Counts shell commands run.
run_commands_did = { $count ->
    [one] Ran { $count } command
   *[other] Ran { $count } commands
}

# Counts searches over code or older chat history.
search_did = { $count ->
    [one] Searched { $count } time
   *[other] Searched { $count } times
}

# Counts web searches.
search_web_did = { $count ->
    [one] Searched the web
   *[other] Searched the web { $count } times
}

# Counts actions that used the computer directly.
use_computer_did = { $count ->
    [one] Used the computer
   *[other] Used the computer { $count } times
}

# Counts actions in the browser.
use_browser_did = { $count ->
    [one] Used the browser
   *[other] Used the browser { $count } times
}

# Counts reads of the board.
board_read_did = { $count ->
    [one] Read the board
   *[other] Read the board { $count } times
}

# Counts changes to the board.
board_update_did = { $count ->
    [one] Updated the board
   *[other] Updated the board { $count } times
}

# Counts the different rooms posted to, not the posts in each room.
room_post_did = { $count ->
    [one] Wrote to { $count } room
   *[other] Wrote to { $count } rooms
}

# The Fonso managed rooms. The number of actions is not shown.
rooms_manage_did = Managed rooms

# Counts the different rooms read.
room_read_did = { $count ->
    [one] Read { $count } room
   *[other] Read { $count } rooms
}

# Counts questions filed with the person or another Fonso.
ask_made_did = { $count ->
    [one] Asked { $count } question
   *[other] Asked { $count } questions
}

# Counts different asks changed.
ask_updated_did = { $count ->
    [one] Updated { $count } ask
   *[other] Updated { $count } asks
}

# Counts workers started.
work_run_did = { $count ->
    [one] Started { $count } worker
   *[other] Started { $count } workers
}

# The Fonso managed workers. No number is shown.
work_other_did = Managed workers

# Counts research handed to the sidekick.
sidekick_did = { $count ->
    [one] Asked sidekick
   *[other] Asked sidekick { $count } times
}

# Marked earlier tool results to leave the model’s context. No number is shown.
outputs_stamp_did = Stamped old outputs

# Counts newly saved memories.
memory_write_did = { $count ->
    [one] Saved { $count } memory
   *[other] Saved { $count } memories
}

# Counts updates to memories.
memory_update_did = { $count ->
    [one] Updated { $count } memory
   *[other] Updated { $count } memories
}

# Counts memories archived.
memory_archive_did = { $count ->
    [one] Archived { $count } memory
   *[other] Archived { $count } memories
}

# Counts proposed memory changes accepted.
memory_accept_did = { $count ->
    [one] Accepted { $count } memory change
   *[other] Accepted { $count } memory changes
}

# Counts memories kept without the proposed changes.
memory_keep_did = { $count ->
    [one] Kept { $count } memory unchanged
   *[other] Kept { $count } memories unchanged
}

# The Fonso merged memories. A single call can merge several, so no number is shown.
memory_merge_did = Merged memories

# The Fonso looked up memories. No number is shown.
memory_read_did = Looked up memories

# The Fonso managed memories. No number is shown.
memory_other_did = Managed memories

# Counts the distinct background commands checked or waited on.
command_wait_did = { $count ->
    [one] Waited on { $count } command
   *[other] Waited on { $count } commands
}

# Counts background commands stopped.
command_stop_did = { $count ->
    [one] Stopped { $count } command
   *[other] Stopped { $count } commands
}

# Counts additional pieces read of a program’s result.
program_more_did = { $count ->
    [one] Read { $count } result part
   *[other] Read { $count } result parts
}

# Counts programs run.
program_run_did = { $count ->
    [one] Ran { $count } program
   *[other] Ran { $count } programs
}

# Counts reminders set.
reminder_did = { $count ->
    [one] Set { $count } reminder
   *[other] Set { $count } reminders
}

# Automations were listed, started, stopped or changed. Only setting a reminder is counted as such.
automation_did = Managed automations

# Counts notices sent.
notice_send_did = { $count ->
    [one] Sent { $count } notice
   *[other] Sent { $count } notices
}

# Counts private messages to other Fonsos, not messages to the person.
pm_send_did = { $count ->
    [one] Sent { $count } PM
   *[other] Sent { $count } PMs
}

# Counts calls with no more specific words for what they did.
generic_calls_did = { $count ->
    [one] Made { $count } call
   *[other] Made { $count } calls
}

# The step reads a file. $file: its short file name, e.g. layout.rs; its folder is shown separately.
read_file_title = { $file }
read_file_now = Reading { $file }

# The step edits a file. $file: its short file name. For several files, the title instead shows their count.
edit_file_title = { $file }
edit_file_now = Editing { $file }

# The step writes a file. $file: its short file name, e.g. layout.rs.
write_file_title = { $file }
write_file_now = Writing { $file }

# The step applied an edit but didn't name a file in its arguments.
patch_title = Patch
patch_now = Applying a patch

# A single patch edits several files in the folder named underneath it. $count: how many files.
patch_many_title = { $count ->
    [one] { $count } file
   *[other] { $count } files
}
patch_many_now = { $count ->
    [one] Editing { $count } file
   *[other] Editing { $count } files
}

# Beside a file read: which line numbers were requested. $from and $to are line numbers, not counts.
# No last line is shown if the read extends to the end of the file.
read_lines = { $to ->
    [missing] lines { NUMBER($from) }–
   *[other] lines { NUMBER($from) }–{ NUMBER($to) }
}

# A search while it runs. $query: either a search phrase or the exact pattern the tool was given.
search_now = Searching { $query }

# A web search whose original query isn't available, for example after spending approval.
web_search_title = Web search
web_search_now = Searching the web

# A short label when a research task has no title. A title the Fonso supplied is not translated.
research_title = Research
research_now = Asking sidekick

# Small counts beside steps. $count: how many tasks, changes or tool results the step refers to.
research_tasks = { $count ->
    [one] { $count } task
   *[other] { $count } tasks
}
board_changes = { $count ->
    [one] { $count } change
   *[other] { $count } changes
}
outputs_stamp_count = { $count ->
    [one] { $count } output
   *[other] { $count } outputs
}

# In a narrow row for the step that marks earlier tool results to leave the model's context.
outputs_stamp_title = Stamp old outputs
outputs_stamp_now = Stamping old outputs

# The Fonso asks the person using the app, not another Fonso.
ask_person_title = Asked you
ask_person_now = Asking you

# A worker asks the Fonso it reports to. $recipient: its name, e.g. Clio, if known.
ask_fonso_title = { $recipient ->
    [missing] Asked its Fonso
   *[other] Asked { $recipient }
}
ask_fonso_now = { $recipient ->
    [missing] Asking its Fonso
   *[other] Asking { $recipient }
}

# A Fonso is replying to the person's note under an earlier question.
ask_person_replied_title = Answered your note on the ask
ask_person_replied_now = Answering your note on the ask

# A worker is replying to the other Fonso’s note under an earlier question.
# $recipient: the other Fonso's name, e.g. Clio, if known.
ask_fonso_replied_title = { $recipient ->
    [missing] Answered its Fonso’s note
   *[other] Answered { $recipient }’s note
}
ask_fonso_replied_now = { $recipient ->
    [missing] Answering its Fonso’s note
   *[other] Answering { $recipient }’s note
}

# Controls the computer directly. Each title describes what the step asks it to do, not its result.
computer_read_title = Read app
computer_read_now = Reading app
computer_press_title = Press
computer_type_title = Type
computer_keys_title = Press keys
computer_move_title = Move pointer
computer_drag_title = Drag
computer_scroll_title = Scroll
computer_wait_title = Wait
computer_list_title = List apps
computer_open_title = Open app
computer_now = Using the computer
browser_now = Using the browser

# An operation other than setting a reminder. $action: the tool's recorded action key, e.g. preview.
automation_title = Automation: { $action }
automation_now = Managing automations

# A tool the app has no more specific words for. $tool is the name used by the Fonso, e.g. lookup.
unknown_tool_now = Calling { $tool }

# The reader knows that this tool is running, but no view describes the work it is doing.
# $tool: the tool’s own name, e.g. apply_patch.
unseen_tool_now = Using { $tool }
unknown_tool_did = { $count ->
    [one] Called { $tool }
   *[other] Called { $tool } { $count } times
}

# An explanation of code relationships. $symbol: the starting function or other symbol, e.g. send_message.
trace_symbol_now = Tracing { $symbol }

# A search for a pattern in code. $pattern: the pattern the step was given.
search_pattern_now = Searching { $pattern }

# A review action that replies to a note from a reviewer.
answer_review_now = Answering a note

# In a tool heading, an unnamed Fonso would otherwise appear as an internal ID.
name_missing = a Fonso

# The line at the chat’s end while the Fonso sends a message to another Fonso. $recipient: the other Fonso’s name, e.g. Clio, if the app knows it.
write_fonso_now = { $recipient ->
    [missing] Writing to another Fonso
   *[other] Writing to { $recipient }
}

# The same line when the message goes to a chat that belongs to none of the person’s Fonsos. The app doesn’t know its name.
write_session_now = Writing in another chat

# The same line while the Fonso writes a message to the person using the app.
write_person_now = Writing to you

# The same line while the Fonso asks a question and the app doesn’t know yet whether it goes to the person or to another Fonso.
ask_question_now = Asking a question

# The same line when the question went to another Fonso whose name the app doesn’t know. ask_fonso_now is used when it does.
ask_another_fonso_now = Asking another Fonso

# From here on: the line at the chat’s end while a tool runs whose call doesn’t say what it is about. This one is a command in a terminal.
run_command_now = Running a command

# Reads a file or looks at its outline. The app doesn’t know which file.
read_some_file_now = Reading a file

# Changes a file. The app doesn’t know which one.
edit_some_file_now = Editing a file

# Writes a whole file. The app doesn’t know which one.
write_some_file_now = Writing a file

# Searches the contents of files, mostly code.
search_files_now = Searching in files

# Looks for files by their names.
find_files_now = Looking for files

# Searches the chat’s earlier history and what the Fonso saved from it.
search_history_now = Searching older history

# Searches the code of public projects on the web.
search_public_code_now = Searching public code

# Finds out which parts of the code use each other.
trace_code_now = Tracing connections in the code

# Replaces a pattern of code everywhere it occurs.
replace_code_now = Replacing code

# Deletes files or folders.
delete_files_now = Deleting files

# Moves or renames a file.
move_file_now = Moving a file

# Saves, lists or brings back earlier versions of files that the Fonso changed.
saved_edits_now = Managing saved versions of files

# Types something into a program that is already running in a terminal.
write_program_now = Writing to a running program

# Proposes a new Fonso to the person, proposes to let one go, or lists earlier proposals.
team_now = Managing the team of Fonsos

# Decides which parts of a long chat the model should go on seeing. The rest stays in the archive, so nothing is deleted.
keep_context_now = Choosing what to keep in mind

# Reads an issue, a pull request or the like. “GitHub” is a name and stays as it is.
github_read_now = Reading on GitHub

# Comments, reacts or changes something there.
github_now = Working on GitHub

# Opens or runs a meeting of several Fonsos.
meeting_now = Managing a meeting

# Waits for what is said next in such a meeting.
meeting_follow_now = Following a meeting

# One line for a step of a Fonso while it’s still writing what the step does, for a few seconds, and then the line says more. Only the kind of thing,
# as a noun, so that it’s right whatever comes: “Board…” becomes “Read the board” or “Update the board”. Use the same noun as in the lines above.
unwritten_command = Command…
unwritten_file_change = File change…
unwritten_file = File…
unwritten_search = Search…
unwritten_research = Research…
unwritten_worker = Worker…
unwritten_board = Board…
unwritten_memory = Memory…
unwritten_note = Note…
unwritten_room = Room…
unwritten_messages = Messages…
unwritten_question = Question…
unwritten_computer = Computer…
unwritten_browser = Browser…
unwritten_program = Program…
unwritten_automation = Automation…
unwritten_panel = Panel…
unwritten_review = Review…

# The one line at the end of a chat that says what the Fonso does right now, while it’s still writing the step and nobody knows more than its kind.
board_now = Working on the board
notes_now = Working with notes
rooms_now = Working with rooms
panel_now = Working with a panel
review_now = Working on a review
