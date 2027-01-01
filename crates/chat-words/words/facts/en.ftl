### Labels and explanations for what a chat knows. Keep guesses apart from known outcomes.

# What this part of CortexKit is called when it is shown as the source of a message.
module_name = { $module ->
    [prefrontal] { -agent-coordination }
    [broca] { -model-runner }
    [thalamus] { -third-party-harnesses }
    [insula] { -usage-limits }
    [claustrum] { -credential-vault }
    [callosum] { -connected-devices }
    [entorhinal] { -fonsos-and-projects }
    [astrocyte] { -spending-tracker }
    [basal] { -automations }
    [occipital] { -chat-views }
    [colliculus] { -voice-and-media }
    [engram] { -backup-and-restore }
    [plexus] { -service-connections }
    [cingulate] { -approvals }
    [fusiform] { -model-catalog }
    [striatum] { -ai-model-routing }
    [magic_context] { -context-and-memory-manager }
    [cerebellum] { -browser-and-computer-use }
    [synapse] { -local-ai-engine }
    [aft] { -agent-foundational-toolkit }
   *[core] { -cortexkit }
}

# The names of things a person can show or hide in the chat's display settings.
chat_kind = { $chat_kind ->
    [thinking] Thinking
    [commentary] Work notes
    [shell] Commands
    [edits] Edits
    [reads] Reading and searching
    [workers] Workers
    [sent] Messages to other Fonsos
    [arrivals] What arrives from others
    [rides] What comes with a result
    [housekeeping] Housekeeping
   *[other_tools] Other tools
}

# A more compact setting for the model's thinking; no more than three lines of each piece show.
chat_short_thinking = Three lines of each piece

# A compact setting for words the model wrote between calls; one line shows.
chat_short_commentary = One line

# A compact setting for terminal commands; their output is hidden.
chat_short_shell = Without their output

# A compact setting for what arrived or was sent; one line of each shows.
chat_short_messages = One line each

# Notices that arrived beside a result are shown as a mark on the call, not as rows.
chat_short_rides = A sign on the call

# The four choices for how much a chat shows of each stretch of work.
chat_stretches = { $stretches ->
    [hidden] Not shown
    [collapsed] One line each
    [older] Newest open, older one line
   *[open] All open
}

# Display levels in a chat's settings, from least to most detail.
chat_level = { $level ->
    [conversation] Conversation
    [activity] Activity
    [work] Work
   *[everything] Everything
}

# Below the simplest display level in chat settings. $agent: the Fonso's name, e.g. Sam.
chat_level_conversation = Messages only. While { $agent } works, one line says what it is doing.

# Below the display level that shows a folded line for each stretch of work.
chat_level_activity = Messages, and between them one line for each stretch of work. A press opens it.

# Below the display level that opens the newest stretch. The mark identifies work that will leave the model's context.
chat_level_work = The newest stretch open, call by call, with thinking and the mark of what is to be dropped. Older stretches are one line.

# The same display level in a quick session, where nothing is marked for removal from the model's context.
chat_level_work_no_drops = The newest stretch open, call by call, with thinking. Older stretches are one line.

# Below the display level that shows all of a Fonso's work and the cost of each result in tokens.
chat_level_everything = Every call, housekeeping too, with all thinking, times, token costs and what arrived, in full.

# The choices for the width of the chat column, not the width of the app window.
chat_width = { $width ->
    [focused] Focused
    [comfortable] Comfortable
   *[wide] Wide
}

# In a chat whose owner has not allowed apps to read it.
chat_not_readable = This chat can’t be shown in the app.

# In the empty transcript while the app waits to learn which computer serves it.
chat_looking = Looking for this chat…

# In the empty transcript when its server is not one this app can read.
chat_unsupported = This chat runs on a server this app can’t read.

# A chat the computer no longer holds, not a temporary connection failure.
chat_not_kept = This chat is no longer kept.

# A chat whose Fonso has been archived. $agent is its name, e.g. Sam.
chat_archived = { $agent } is archived.

# After a restart, the chat's key has not yet been loaded. The app keeps asking without a press.
chat_unlocking = This chat is still unlocking after a restart. It tries again by itself.

# The chat is missing here and has no recoverable messages in the backup.
chat_not_backed_up = { $computer ->
     [here] This chat’s messages are missing on this computer, and the backup doesn’t hold them.
     [unnamed] This chat’s messages are missing on that computer, and the backup doesn’t hold them.
    *[other] This chat’s messages are missing on { $computer }, and the backup doesn’t hold them.
}

# A chat is moving back from a backup. This is a wait, not a failure.
chat_restoring = This chat is being brought back from the backup.

# The chat works in a folder, and that has to be chosen on this computer. It can be another one than before. The old path is known only in the second form.
# $path: a folder, e.g. /home/sam/work.
chat_restore_folder = { $computer ->
     [here] { $path ->
            [missing] This chat comes back once its folder is chosen on this computer.
           *[other] This chat comes back once its folder is chosen on this computer. It was { $path }.
        }
     [unnamed] { $path ->
             [missing] This chat comes back once its folder is chosen on that computer.
            *[other] This chat comes back once its folder is chosen on that computer. It was { $path }.
        }
    *[other] { $path ->
             [missing] This chat comes back once its folder is chosen on { $computer }.
            *[other] This chat comes back once its folder is chosen on { $computer }. It was { $path }.
        }
}

# Two computers cannot use the same chat at once; this one is waiting for the original computer to let go.
chat_restore_in_use = { $computer ->
     [here] The computer that the backup is from still uses this chat. It comes back here a few minutes after { -cortexkit } stops there.
     [unnamed] The computer that the backup is from still uses this chat. It comes back a few minutes after { -cortexkit } stops on the original computer.
    *[other] The computer that the backup is from still uses this chat. It comes back on { $computer } a few minutes after { -cortexkit } stops on the original computer.
}

# The backup could not be restored on the latest try. The app will try again.
chat_restore_retrying = This chat couldn’t be brought back from the backup yet. { -cortexkit } keeps trying.

# A message was refused because the restored chat's account has no owner here yet. Its existing messages can already be read.
chat_restore_needs_owner = { $computer ->
     [here] This chat can be read here, but nobody on this computer answers for its account yet.
     [unnamed] This chat can be read here, but nobody on that computer answers for its account yet.
    *[other] This chat can be read here, but nobody on { $computer } answers for its account yet.
}

# In a chat transcript after a person stopped the previous reply.
host_note_interrupted = You stopped the previous reply.

# In a chat transcript after a person stopped a reply while a tool was running.
host_note_tool_interrupted = You stopped the reply during a tool call.

# In a chat transcript after a reply was cut short. The app has already asked the Fonso to continue.
host_note_continued_after_interruption = The reply was cut off, so the Fonso was asked to go on.

# In a chat transcript after the program running the Fonso restarted and asked it to continue.
host_note_continued_after_restart = The Fonso’s host restarted, so the Fonso was asked to go on.

# In a chat transcript after a reply reached its length limit. The app has already asked the Fonso to continue.
host_note_continued_after_output_limit = The reply reached its length limit, so the Fonso was asked to go on.

# In a chat transcript after the Fonso ended its turn without answering the person. The program the Fonso runs in has already reminded it, once.
host_note_answer_check = The Fonso hadn’t answered you yet, so it was reminded.

# A short label identifying who wrote an explanation of a failed or paused reply.
explanation_runner = its runner
explanation_plugin = its sign-in plugin
explanation_host = its host program
explanation_provider = the model’s provider

# The same label for another source. $source is the display form of the source identifier.
explanation_other = its { $source }

# A failed reply where the provider says it may work to send again. $status is the HTTP number, e.g. 503.
message_error_retry = The model’s provider couldn’t answer just now ({ NUMBER($status) }). Sending again may work.

# A provider did not accept a reply request. $status is the HTTP number, e.g. 400, if the provider sent one.
message_error_refused = { $status ->
    [missing] The model’s provider refused this request.
   *[other] The model’s provider refused this request ({ NUMBER($status) }).
}

# A failure because the model provider has not accepted the saved sign-in.
message_error_auth = The model’s provider needs signing in again.

# A failure because the model could not produce more words in this reply.
message_error_length = The reply stopped at the model’s output limit.

# No more specific reason for the failure is known to the app.
message_error_unknown = The reply failed.

# The reply ended early when the person stopped it.
reply_was_stopped = The reply was stopped before it finished.

# The heading of a voice-call card. $duration is how long the call took, e.g. 6 min.
voice_call_title = Call · { $duration }

# Below a voice-call card when it opens the kept transcript. $began is the time of the call, if known.
voice_call_opens = { $began ->
    [missing] Read the whole conversation
   *[other] { $began } · Read the whole conversation
}

# Below a voice-call card that has no transcript to open. $began is the time of the call, if known.
voice_call_not_kept = { $began ->
    [missing] What was said on this call wasn’t kept.
   *[other] { $began } · What was said on this call wasn’t kept.
}

# Under the heading of the call transcript. $began is a date and time together, or just a time, if known.
# $duration is the duration of the call, e.g. 1 h 12 min. The camera is not mentioned unless known to be on.
voice_call_heading = { $camera ->
    [on] { $began ->
        [missing] { $duration } · Camera on
       *[other] { $began } · { $duration } · Camera on
    }
   *[other] { $began ->
        [missing] { $duration }
       *[other] { $began } · { $duration }
    }
}

# Before the first kept words, in a voice call whose earlier conversation is missing.
voice_call_start_missing = The start of this call isn’t here. Only the last part of a long call is kept.

# The reply ended because the app could not check the person's spending, not because a known limit was reached.
run_spending_unchecked = Stopped: your spending couldn’t be checked.

# The reply waits at a spending limit; the app has no details about which limit it is or when it resets.
run_spending_paused = Paused: a spending limit was reached.

# The reply waits because every account it may use is at its limit. That can take days, so it mustn’t sound as if it were being worked on. It goes on
# by itself. The time is that of the next check, which can come before the limit is over.
run_account_limit = { $time ->
    [missing] Paused: the account’s usage limit was reached.
   *[other] Paused: the account’s usage limit was reached. Next try: { $time }.
}

# The short line in a row of the list of Fonsos, below or beside the name: this Fonso’s reply is paused, because an account or a spending limit was
# reached. The row is narrow. The whole reason is in the tip, so it isn’t here. $time: when it is looked at again, without a promise that the
# reply goes on then. It’s a time of day, or a date with a time.
fonso_paused = { $time ->
    [missing] Paused
   *[other] Paused, next try { $time }
}

# The reply stopped without answering. The person can send again, but not before the displayed time.
run_sending_again_after = No answer yet. You can send again from { $time }.

# A person needs to approve something before the turn continues.
run_wait_approval = Waiting for your approval.

# A person needs to answer a question before the turn continues.
run_wait_answer = Waiting for your answer.

# The turn waits for the person, and the app cannot say precisely what they need to do.
run_wait_person = Waiting for you.

# The turn waits, and the app knows when that wait ends but not what ends it.
run_wait_until = Waiting until { $time }.

# The turn waits, but the app does not know why or for how long.
run_wait_unknown = Waiting.

# The Fonso is summarizing the conversation to make space to continue.
run_wait_summary = Waiting while its context is summarized.

# The reply has to wait until there is room in the Fonso's context.
run_wait_context_room = Waiting for room in its context.

# The Fonso reached the maximum number of steps for one reply.
run_step_limit = The Fonso reached its step limit, so the reply ended here.

# The Fonso had no room left in its context to continue generating the reply.
run_context_full = The Fonso’s context is full, so the reply ended here.

# The reply ended before finishing because the program running the Fonso restarted.
run_runner_crash = The Fonso’s runner restarted during this reply, so it didn’t finish.

# The reply was interrupted. The app does not say who stopped it or why.
run_interrupted = The reply was interrupted before it finished.

# The model-routing service could not find a permitted account for this turn at the time.
run_no_account_yet = No answer yet: no account could take this turn.

# The account is already at its maximum number of replies at once. $time: when it is checked again, if known.
run_concurrency_full = { $time ->
    [missing] No answer yet: this Fonso’s model account is busy with other replies.
   *[other] No answer yet: this Fonso’s model account is busy with other replies. It’s checked again at { $time }.
}

# The turn failed because the Credential Vault on the serving computer could not be contacted.
run_no_vault = No answer: the { -credential-vault } on the Fonso’s computer couldn’t be reached.

# No account that the Fonso may use can take the turn; this is final, not a wait.
run_no_account = No answer: none of the Fonso’s accounts can take this turn.

# The model account has no remaining credit, and no work started.
run_out_of_credit = No answer: the Fonso’s account is out of credit.

# A file attached to the message is too much for the model. The exact limit is not known here.
run_attachment_limit = The reply stopped: an attachment is more than this model can take.

# The model connection was rejected because no known signer vouched for the provider's certificate.
run_tls_untrusted = No answer: the connection to the model’s provider isn’t trusted. A company network or an antivirus program may be inspecting it.

# The model connection's certificate was no longer valid according to the Fonso's clock.
run_tls_expired = No answer: the certificate on the connection to the model’s provider has expired. Check the date and time of the Fonso’s computer.

# The certificate presented on the model connection was valid for a different address.
run_tls_wrong_host = No answer: something else answered in place of the model’s provider. Check the network of the Fonso’s computer, for example for a sign-in page.

# The network proxy configured on the Fonso's computer couldn't be reached.
run_proxy_unreachable = No answer: the proxy of the Fonso’s computer doesn’t answer. Check the network of that computer, or its proxy settings.

# The proxy answered but didn't allow the model request through.
run_proxy_refused = No answer: the proxy of the Fonso’s computer doesn’t let it reach the model’s provider. Whoever runs that network can allow it.

# The network proxy needs its own sign-in before the Fonso's computer can use it.
run_proxy_sign_in = No answer: the proxy of the Fonso’s computer wants a sign-in. Add it to the proxy settings of that computer.

# The reply timed out while the model was already working on it.
run_reasoning_deadline = The reply stopped: the model reached its time limit.

# A required check could not run before the message reached a model. The responsible service is unknown here.
run_not_checked = No answer: a part of { -cortexkit } couldn’t check your message.

# This chat's connection back to CortexKit ended. A new message can start a new turn.
run_scope_ended = The reply stopped because this chat’s connection to { -cortexkit } ended. Send a message to go on.

# The reply reached the output limit on three attempts in a row.
run_output_limit = The reply stopped: the model hit its output limit three times in a row.

# The reply ended when the runner detected repeated use of the same tool with the same result.
run_tool_loop = The reply stopped: the Fonso kept repeating the same action with the same result.

# The failure came from the provider, not the Fonso's computer.
run_provider_refused = The model’s provider refused the request.

# The failure was temporary, but this sentence does not promise another attempt.
run_temporary_failure = A temporary error stopped the reply.

# The model provider needs the person to renew their sign-in.
run_provider_auth = The model’s provider needs you to sign in again.

# The provider is not available. $time is the time it reported, if known and in the future.
run_provider_unavailable = { $time ->
    [missing] The model’s provider isn’t available right now.
   *[other] The model’s provider isn’t available until { $time }.
}

# The reply did not fit in the space the model has for this conversation.
run_context_overflow = The reply didn’t fit in the Fonso’s context.

# The Fonso could not summarize its previous work enough to make room for this reply.
run_compaction_failed = The Fonso couldn’t make room in its context, so the reply never started.

# The turn has failed, but the app cannot truthfully name a more specific cause.
run_plain_failure = The reply stopped because of an error.

# The model provider rejected the saved key. The settings page is called Sign-ins & keys.
wait_key_refused = The provider refused the key. Check it in Sign-ins & keys.

# The person needs to sign in again. $account: the name of the sign-in, e.g. Work, if known.
wait_sign_in = { $account ->
    [missing] Waiting for you to sign in to the model’s provider.
   *[other] Waiting for you to sign in to “{ $account }”.
}

# The turn waits for an account. $time: when it is checked again, not a promise that the reply starts then.
wait_account = { $time ->
    [missing] Waiting for the Fonso’s account.
   *[other] Waiting for the Fonso’s account. Trying again at { $time }.
}

# All of the account's reply slots are in use. $time: when it is checked again, if known.
wait_concurrency = { $time ->
    [missing] Waiting for the Fonso’s account, which is busy with other replies.
   *[other] Waiting for the Fonso’s account, which is busy with other replies. Trying again at { $time }.
}

# The reply is held until the model's provider can be retried. $time: the next attempt, if known.
wait_retry = { $time ->
    [missing] Waiting to try again.
   *[other] Waiting to try again at { $time }.
}

# The runner is paused until its program restarts.
wait_restart = Waiting for the Fonso’s runner to restart.

# The runner is trying to select an account. Checks repeat regularly, but none guarantees a start time.
wait_account_search = Waiting for one of the Fonso’s accounts…

# The Fonso's own computer is offline. The reply resumes without a press.
wait_network = The Fonso’s computer has no internet right now. It continues by itself.

# The Credential Vault on the Fonso's computer is offline. The reply resumes without a press.
wait_vault = The { -credential-vault } on the Fonso’s computer can’t be reached right now. It continues by itself.

# The runner is summarizing prior messages to make room for the rest of the reply.
wait_compaction = Making room in the Fonso’s context…

# The runner needs more space in its context before it can continue.
wait_context_room = Waiting for room in the Fonso’s context…

# A wait that will end on its own. $time: when it ends, if the runner reported a time.
wait_automatic = { $time ->
    [missing] The Fonso is waiting and continues by itself.
   *[other] The Fonso is waiting and continues by itself at { $time }.
}

# Follows the complete sentence about why the reply stopped. The person can decide whether to send again.
run_sending_again = Sending again may work.

# Follows a complete sentence about a wait. $time: when the runner will stop trying.
run_gives_up = It gives up at { $time }.

# Begins a sentence where the person is using the computer that serves this chat.
computer_this_start = This computer

# Begins a sentence where the other computer that serves the chat has no known name.
computer_other_start = The other computer

# In a sentence, refers to the computer the person is using.
computer_this_within = this computer

# In a sentence, refers to the other computer that serves the chat, when its name is unknown.
computer_other_within = the other computer

# A send couldn't be started because CortexKit withdrew its own list of models.
model_list_withdrawn = { -cortexkit } no longer trusts its list of AI models.

# A send is waiting until the Fonso's computer can check the list again. $computer: e.g. Workshop.
model_list_waiting = { $computer } can’t check the list of AI models right now.

# A send couldn't be started because its computer couldn't check the list. $computer: e.g. Workshop.
model_list_not_sent = { $computer } couldn’t check the list of AI models.

# The list changed before the waiting message could set off and this message was given back.
model_list_changed_before_send = The list of AI models changed, so this message wasn’t sent.

# A reply stopped mid-turn because CortexKit withdrew its list of models.
model_list_run_stopped = The reply stopped: { -cortexkit } no longer trusts its list of AI models.

# A reply stopped mid-turn because its computer couldn't check the list. $computer: e.g. Workshop.
model_list_run_unchecked = The reply stopped. { $computer } couldn’t check the list of AI models.

# A reply stopped mid-turn when the list changed. The person can send a new message.
model_list_run_replaced = The reply stopped because the list of AI models changed. Send a message to continue.

# The action under a message whose model can't answer any more. It opens the model picker.
choose_model = Choose a model…

# No sign-in works for the model. The first form is an explanation within a larger sentence; the others stand alone.
model_gone_sign_in_fonso = { $model_gone_form ->
    [part] no key or sign-in is left for this Fonso’s model
    [no_answer] No answer: no key or sign-in is left for this Fonso’s model.
   *[sentence] No key or sign-in is left for this Fonso’s model.
}

# The Fonso's model has gone, and the runner did not name it.
model_gone_unknown_fonso = { $model_gone_form ->
    [part] this Fonso’s model isn’t available any more
    [no_answer] No answer: this Fonso’s model isn’t available any more.
   *[sentence] This Fonso’s model isn’t available any more.
}

# No sign-in works for the model in a quick chat that isn't tied to a Fonso.
model_gone_sign_in_session = { $model_gone_form ->
    [part] no key or sign-in is left for this session’s model
    [no_answer] No answer: no key or sign-in is left for this session’s model.
   *[sentence] No key or sign-in is left for this session’s model.
}

# The model in a quick chat has gone, and the runner did not name it.
model_gone_unknown_session = { $model_gone_form ->
    [part] this session’s model isn’t available any more
    [no_answer] No answer: this session’s model isn’t available any more.
   *[sentence] This session’s model isn’t available any more.
}

# No sign-in works for the named model provider. $provider: e.g. Anthropic. $computer: e.g. Workshop, if known.
model_gone_sign_in_provider = { $model_gone_form ->
    [part] { $computer ->
        [missing] no key or sign-in for { $provider } is left
       *[other] no key or sign-in for { $provider } is left on { $computer }
    }
    [no_answer] { $computer ->
        [missing] No answer: no key or sign-in for { $provider } is left.
       *[other] No answer: no key or sign-in for { $provider } is left on { $computer }.
    }
   *[sentence] { $computer ->
        [missing] No key or sign-in for { $provider } is left.
       *[other] No key or sign-in for { $provider } is left on { $computer }.
    }
}

# A named model isn't offered any more. $model: e.g. Claude Opus. $computer: e.g. Workshop, if known.
model_gone_unknown_model = { $model_gone_form ->
    [part] { $computer ->
        [missing] { $model } isn’t available any more
       *[other] { $model } isn’t available on { $computer } any more
    }
    [no_answer] { $computer ->
        [missing] No answer: { $model } isn’t available any more.
       *[other] No answer: { $model } isn’t available on { $computer } any more.
    }
   *[sentence] { $computer ->
        [missing] { $model } isn’t available any more.
       *[other] { $model } isn’t available on { $computer } any more.
    }
}

# this Fonso reached a daily spending limit. $limit: the amount of the limit, e.g. $2.00.
spend_agent_daily_reached = Paused: the Fonso reached its { $limit } daily spending limit.

# The next step might use more than the money left for this Fonso under its daily limit.
# $limit: the full limit, e.g. $2.00, not the money left.
spend_agent_daily_short = Paused: the Fonso’s next step could cost more than its { $limit } daily spending limit has left.

# this Fonso reached a monthly spending limit. $limit: the amount of the limit, e.g. $2.00.
spend_agent_monthly_reached = Paused: the Fonso reached its { $limit } monthly spending limit.

# The next step might use more than the money left for this Fonso under its monthly limit.
# $limit: the full limit, e.g. $2.00, not the money left.
spend_agent_monthly_short = Paused: the Fonso’s next step could cost more than its { $limit } monthly spending limit has left.

# this project reached a daily spending limit. $limit: the amount of the limit, e.g. $2.00.
spend_project_daily_reached = Paused: the project reached its { $limit } daily spending limit.

# The next step might use more than the money left for this project under its daily limit.
# $limit: the full limit, e.g. $2.00, not the money left.
spend_project_daily_short = Paused: the next step could cost more than the project’s { $limit } daily spending limit has left.

# this project reached a monthly spending limit. $limit: the amount of the limit, e.g. $2.00.
spend_project_monthly_reached = Paused: the project reached its { $limit } monthly spending limit.

# The next step might use more than the money left for this project under its monthly limit.
# $limit: the full limit, e.g. $2.00, not the money left.
spend_project_monthly_short = Paused: the next step could cost more than the project’s { $limit } monthly spending limit has left.

# the sign-in the Fonso uses reached a daily spending limit. $limit: the amount of the limit, e.g. $2.00.
spend_sign_in_daily_reached = Paused: the Fonso’s sign-in reached its { $limit } daily spending limit.

# The next step might use more than the money left for the sign-in the Fonso uses under its daily limit.
# $limit: the full limit, e.g. $2.00, not the money left.
spend_sign_in_daily_short = Paused: the next step could cost more than the { $limit } daily spending limit of the Fonso’s sign-in has left.

# the sign-in the Fonso uses reached a monthly spending limit. $limit: the amount of the limit, e.g. $2.00.
spend_sign_in_monthly_reached = Paused: the Fonso’s sign-in reached its { $limit } monthly spending limit.

# The next step might use more than the money left for the sign-in the Fonso uses under its monthly limit.
# $limit: the full limit, e.g. $2.00, not the money left.
spend_sign_in_monthly_short = Paused: the next step could cost more than the { $limit } monthly spending limit of the Fonso’s sign-in has left.

# The person has given this sign-in a name, and it reached its daily spending limit. The word is the same for an account and for a key.
# $name: what the person calls it, e.g. Second key. $limit: the amount of the limit, e.g. $2.00.
spend_named_sign_in_daily_reached = Paused: the sign-in “{ $name }” reached its { $limit } daily spending limit.

# The next step might use more than the money left under the daily limit of the sign-in with this name.
# $name: what the person calls it, e.g. Second key. $limit: the full limit, e.g. $2.00, not the money left.
spend_named_sign_in_daily_short = Paused: the next step could cost more than the { $limit } daily spending limit of the sign-in “{ $name }” has left.

# The person has given this sign-in a name, and it reached its monthly spending limit. The word is the same for an account and for a key.
# $name: what the person calls it, e.g. Second key. $limit: the amount of the limit, e.g. $2.00.
spend_named_sign_in_monthly_reached = Paused: the sign-in “{ $name }” reached its { $limit } monthly spending limit.

# The next step might use more than the money left under the monthly limit of the sign-in with this name.
# $name: what the person calls it, e.g. Second key. $limit: the full limit, e.g. $2.00, not the money left.
spend_named_sign_in_monthly_short = Paused: the next step could cost more than the { $limit } monthly spending limit of the sign-in “{ $name }” has left.

# all of the person’s work reached a daily spending limit. $limit: the amount of the limit, e.g. $2.00.
spend_overall_daily_reached = Paused: your { $limit } daily spending limit is reached.

# The next step might use more than the money left for all of the person’s work under its daily limit.
# $limit: the full limit, e.g. $2.00, not the money left.
spend_overall_daily_short = Paused: the next step could cost more than your { $limit } daily spending limit has left.

# all of the person’s work reached a monthly spending limit. $limit: the amount of the limit, e.g. $2.00.
spend_overall_monthly_reached = Paused: your { $limit } monthly spending limit is reached.

# The next step might use more than the money left for all of the person’s work under its monthly limit.
# $limit: the full limit, e.g. $2.00, not the money left.
spend_overall_monthly_short = Paused: the next step could cost more than your { $limit } monthly spending limit has left.

# Amount counted against today's limit, including any money held for steps that haven't ended.
# $total: an amount, e.g. $1.50.
spend_counted_today = { $held ->
    [no] { $total } counted today.
    [unreported] { $total } is spent or held back today.
   *[tiny] { $total } counted today, including less than $0.01 set aside.
}

# Amount counted against this month's limit, including any money held for steps that haven't ended.
# $total: an amount, e.g. $1.50.
spend_counted_month = { $held ->
    [no] { $total } counted this month.
    [unreported] { $total } is spent or held back this month.
   *[tiny] { $total } counted this month, including less than $0.01 set aside.
}

# The total counted today and its part held for unfinished steps. Both are amounts, e.g. $1.50 and $0.20.
spend_counted_today_reserved = { $total } counted today, including { $reserved } set aside.

# The total counted this month and its part held for unfinished steps. Both are amounts, e.g. $1.50 and $0.20.
spend_counted_month_reserved = { $total } counted this month, including { $reserved } set aside.

# A spending limit was checked already today. $clock: the time it reset, e.g. 14:06.
spend_reset_today = The limit reset at { $clock }.

# The reset has passed and was not today. $reset_day: e.g. Fri; $clock: e.g. 14:06.
spend_reset_past = The limit reset on { $reset_day } at { $clock }.

# The next reset is under one minute away; this says nothing about when work resumes.
spend_reset_soon = The limit resets in under a minute.

# A limit resets within an hour. $minutes: the whole minutes left, rounded down, at least one.
spend_reset_minutes = The limit resets in { NUMBER($minutes) } min.

# A limit resets later, but within one day. $clock: the time of day the limit resets.
# $hours: whole hours left, rounded down. $minutes: any additional minutes, not counting the hours.
spend_reset_hours = { $minutes ->
    [0] The limit resets in { NUMBER($hours) } h, at { $clock }.
   *[other] The limit resets in { NUMBER($hours) } h { NUMBER($minutes) } min, at { $clock }.
}

# A limit resets at least one day from now. $clock and $reset_day belong to the same date.
# $days: a duration rounded down to whole days, not the number of dates between now and the reset.
spend_reset_days = { $days ->
    [one] The limit resets in { $days } day, on { $reset_day } at { $clock }.
   *[other] The limit resets in { $days } days, on { $reset_day } at { $clock }.
}

# The next spending period or a release of reserved money may make room for this paused step.
spend_resume_room = It resumes when there’s room under the limit.

# In addition to waiting, the person may approve the card to let this paused step continue.
spend_resume_card = It resumes when you approve the card or there’s room under the limit.

# Paid work pauses while the other computers' spending can't be checked, if the person chose that setting.
spend_pause_offline = { $card ->
    [shown] Paused: { -cortexkit } can’t see what your other computers have spent. You chose to stop paid work until they’re connected again. It goes on by itself then, or when you approve the card.
   *[other] Paused: { -cortexkit } can’t see what your other computers have spent. You chose to stop paid work until they’re connected again. It goes on by itself then.
}

# Paid work paused for a reason the app doesn't recognize. Do not say a specific limit was reached.
spend_pause_unknown = { $card ->
    [shown] Paused: a spending limit holds this work for now. It goes on by itself, or when you approve the card.
   *[other] Paused: a spending limit holds this work for now. It goes on by itself.
}

# A short label on a worker's row while its spending limit holds it.
spend_worker = Paused: spending limit

# The voice message was not turned into text because of a spending limit; it can't pause and resume by itself.
spend_voice_limit = Not turned into text: a spending limit was reached.

# The voice message was not turned into text, but an approval card offers an exception.
spend_voice_card = Not turned into text: a spending limit was reached. Approve the card, then try again.

# Speech-to-text was prevented while other computers' spending was unknown.
spend_voice_offline = Not turned into text: what your other computers have spent can’t be checked right now.

# Speech-to-text was prevented for a reason the app cannot name.
spend_voice_unknown = Not turned into text: a spending limit holds it back for now.

# Speech-to-text was not started because the person answered “Don’t allow” on the card that asked about its cost. No limit has to be reached for that.
spend_voice_declined = Not turned into text: you didn’t allow what it costs.

# The key used to pay for speech-to-text reached its own limit.
spend_voice_key = Not turned into text: the key that would pay for it has reached its spending limit.

# Live dictation stopped when a spending limit was reached; what was already heard stays.
spend_dictation_limit = Dictation stopped: a spending limit was reached.

# Live dictation stopped while other computers' spending was unknown.
spend_dictation_offline = Dictation stopped: what your other computers have spent can’t be checked right now.

# Live dictation stopped because of a spending rule the app cannot name.
spend_dictation_unknown = Dictation stopped: a spending limit holds it back for now.

# Live dictation stopped because the person answered “Don’t allow” on the card that asked about its cost.
spend_dictation_declined = Dictation stopped: you didn’t allow what it costs.

# A message is returned unsent because its spending check was for a different key or amount.
spend_send_changed = The spending check was for a different key or cost. Send it again to check the current cost.

# Line below a message of the person that was never sent: they answered “Don’t allow” on the card that asked about its cost. “It” is the message. They can send it again, and are asked again then.
spend_send_declined = You didn’t allow what this message costs, so it wasn’t sent.

# Line below a message of the person that was never sent. It was sent in a way that ends at a full spending limit instead of waiting for room, so nothing goes on by itself. Nobody has said no: that’s spend_send_declined.
spend_send_limit = Not sent: a spending limit was reached.

# Line below a message of the person that was never sent, because what their other computers spent couldn’t be read and they chose that paid work stops then. No limit has to be reached.
spend_send_offline = Not sent: what your other computers have spent can’t be checked right now.

# A reply failed to start because its spending check was for a different key or amount.
spend_run_changed = No answer: the spending check was for a different key or cost. Send a new message to check the current cost.

# Line at a chat’s end. The person answered “Don’t allow” on the card that asked about the next paid step. “It” is the Fonso’s reply, and what it did before stands above.
spend_run_declined = You didn’t allow the next step’s cost, so it stopped here.

# Line at a chat’s end. The reply ended at a full spending limit instead of waiting for room, so nothing goes on by itself. What the Fonso did before stands above.
spend_run_limit = The reply stopped: a spending limit was reached.

# Line at a chat’s end: the reply ended for the same reason. What the Fonso did before stands above.
spend_run_offline = The reply stopped: what your other computers have spent can’t be checked right now.

# The reply ended because the Fonso's model account is at a limit, by the kind of limit the runner reported.
account_limit = { $window ->
    [five_hour] No answer: the Fonso’s account is at its 5-hour limit.
    [seven_day] No answer: the Fonso’s account is at its weekly limit.
    [monthly] No answer: the Fonso’s account is at its monthly limit.
    [credit] No answer: the Fonso’s account has used up its credits.
   *[other] No answer: the Fonso’s account is at its usage limit.
}

# After an account limit's reset, when it happened earlier on this calendar day. $clock: e.g. 14:06.
account_reset_today = It reset at { $clock }.

# After an account limit's reset, when it did not happen today. $reset_day: e.g. Fri; $clock: e.g. 14:06.
account_reset_past = It reset on { $reset_day } at { $clock }.

# The account limit will reset in less than one minute.
account_reset_soon = It resets in under a minute.

# The account limit will reset within an hour. $minutes: the whole number of minutes left, rounded down.
account_reset_minutes = It resets in { NUMBER($minutes) } min.

# The account limit will reset within a day. $hours and $minutes: whole hours and additional minutes left.
# $clock: the time of day when the limit resets, e.g. 14:06.
account_reset_hours = { $minutes ->
    [0] It resets in { NUMBER($hours) } h, at { $clock }.
   *[other] It resets in { NUMBER($hours) } h { NUMBER($minutes) } min, at { $clock }.
}

# The account limit will reset at least one day from now. $days: whole days until the reset, rounded down.
# $reset_day and $clock: the day of the week and time when the limit resets, e.g. Fri and 14:06.
account_reset_days = { $days ->
    [one] It resets in { $days } day, on { $reset_day } at { $clock }.
   *[other] It resets in { $days } days, on { $reset_day } at { $clock }.
}

# The first known account reset in a pool, not when a turn resumes.
pool_reset_today = Next account reset was at { $clock }.

pool_reset_past = Next account reset was on { $reset_day } at { $clock }.

pool_reset_soon = Next account reset in under a minute.

pool_reset_minutes = Next account reset in { NUMBER($minutes) } min.

pool_reset_hours = { $minutes ->
    [0] Next account reset in { NUMBER($hours) } h, at { $clock }.
   *[other] Next account reset in { NUMBER($hours) } h { NUMBER($minutes) } min, at { $clock }.
}

pool_reset_days = { $days ->
    [one] Next account reset in { $days } day, on { $reset_day } at { $clock }.
   *[other] Next account reset in { $days } days, on { $reset_day } at { $clock }.
}

# The next try is due now, or no future time was supplied.
retry_now = Retrying now…

# A countdown to the next try, from when the app received the wait. $span: e.g. 1 min 5 s.
# $attempt: the attempt number, shown only starting at the second attempt.
retry_after = { $attempt ->
    [missing] Retrying in { $span }.
   *[other] Retrying in { $span }. Attempt { NUMBER($attempt) }.
}

# A message was never sent because spending could not be checked. No claim is made about a limit being reached.
spend_check_unsent = Your spending couldn’t be checked, so this wasn’t sent.

# The turn is waiting until spending can be checked. $time: when it stops trying, if the runner gave a time.
spend_check_wait = { $time ->
    [missing] Waiting: your spending can’t be checked right now.
   *[other] Waiting: your spending can’t be checked right now. It gives up at { $time }.
}

# The turn, or a message, waits until earlier spending is added up, so that it's known how much is left. It takes half a minute at most and goes
# on by itself. No limit was reached, and nothing is wrong.
spending_unsettled_wait = Waiting: earlier spending is still being added up.

# Shown if the spending check has waited for a minute. Turning off the Spending Tracker removes spending limits.
spend_check_attention = The { -spending-tracker } may need attention. If it’s switched off, work goes on without spending limits.

# A send couldn't be accepted because the chat's working folder was removed.
# $path: the folder the chat works in, e.g. /home/sam/work, if the runner reported it.
send_folder_gone = { $path ->
    [missing] This chat’s folder isn’t there any more. Put it back, then send again.
   *[other] This chat works in { $path }, and that folder isn’t there any more. Put it back, then send again.
}

# A message is queued until its recipient wakes from a sleep the person requested. $agent: e.g. Sam.
send_waits_for_wake = This waits until { $agent } wakes up.

# A queued message has its own wait for the computer's runner to finish restarting.
send_waits_for_runner = The runner is restarting. Your message will start when it’s ready.

# A queued message has its own wait for the vault on the Fonso's computer to become reachable again.
send_waits_for_vault = The { -credential-vault } on the Fonso’s computer can’t be reached right now. Your message will start when it’s back.

# The short label on a message held until one of these conditions is met.
send_hold_line = { $until ->
    [vault] Waiting for the { -credential-vault }
    [restore] Waiting for this chat to come back
   *[other] Waiting for the reply before it
}

# The longer line under a send held on the vault. The app expects the message to send without a press.
send_hold_vault = { $computer ->
     [here] It’s locked or still starting on the Fonso’s computer. Your message goes out by itself once it opens.
     [unnamed] The { -credential-vault } on that computer is locked or still starting. Your message goes out when the vault is ready.
    *[other] The { -credential-vault } on { $computer } is locked or still starting. Your message goes out when the vault is ready.
}

# Why the turn before a queued message is paused. The sentence form starts with a capital and stands alone under the hold label.
send_hold_auth = { $hold_form ->
    [part] this Fonso’s last reply is paused until its sign-in or key works again
   *[sentence] { $fonso ->
             [missing] This Fonso’s last reply is paused until its sign-in or key works again.
            *[other] { $fonso }’s last reply is paused until its sign-in or key works again.
        }
}

# The turn before the message is paused until a model account has room for it.
send_hold_account = { $hold_form ->
    [part] this Fonso’s last reply is paused until a model account has room
   *[sentence] { $fonso ->
             [missing] This Fonso’s last reply is paused until a model account has room.
            *[other] { $fonso }’s last reply is paused until a model account has room.
        }
}

# The turn before the message is held by a spending limit, not a model account limit.
send_hold_spending = { $hold_form ->
    [part] a spending limit pauses this Fonso’s last reply
   *[sentence] { $fonso ->
             [missing] A spending limit pauses this Fonso’s last reply.
            *[other] A spending limit pauses { $fonso }’s last reply.
        }
}

# The turn before the message waits because spending cannot be checked, not because a known limit was reached.
send_hold_spend_check = { $hold_form ->
    [part] this Fonso’s last reply waits until your spending can be checked
   *[sentence] This Fonso’s last reply waits until your spending can be checked.
}

# The turn before the message waits until earlier spending is added up. That takes half a minute at most.
send_hold_spending_unsettled = { $hold_form ->
    [part] this Fonso’s last reply waits until earlier spending is added up
   *[sentence] This Fonso’s last reply waits until earlier spending is added up.
}

# The turn before the message waits for the person to approve a tool call.
send_hold_tool = { $hold_form ->
    [part] this Fonso’s last reply waits for an approval
   *[sentence] { $fonso ->
             [missing] This Fonso’s last reply waits for an approval.
            *[other] { $fonso }’s last reply waits for an approval.
        }
}

# The turn before the message can continue once the runner restarts.
send_hold_restart = { $hold_form ->
    [part] this Fonso’s last reply goes on after a restart
   *[sentence] { $fonso ->
             [missing] This Fonso’s last reply goes on after a restart.
            *[other] { $fonso }’s last reply goes on after a restart.
        }
}

# The turn before the message is paused and the app cannot say why.
send_hold_unknown = { $hold_form ->
    [part] this Fonso’s last reply is paused
   *[sentence] { $fonso ->
             [missing] This Fonso’s last reply is paused.
            *[other] { $fonso }’s last reply is paused.
        }
}

# A permission check on this computer prevented the app from reading the item. $item: e.g. this chat.
read_refused_permission = { $item ->
    [missing] This computer didn’t let this app read this chat.
   *[other] This computer didn’t let this app read { $item }.
}

# An older version of the service doesn't know how to read this item.
# $service: a part of CortexKit, e.g. Chat Views. $item: e.g. this chat.
read_refused_unsupported = { $item ->
    [missing] { $service } on this computer doesn’t give this chat yet.
   *[other] { $service } on this computer doesn’t give { $item } yet.
}

# The service doesn't have the requested item any more. $service: e.g. Chat Views. $item: e.g. this chat.
read_refused_gone = { $item ->
    [missing] { $service } doesn’t have this chat anymore.
   *[other] { $service } doesn’t have { $item } anymore.
}

# The service refused a read temporarily. The app automatically makes another attempt. $service: e.g. Chat Views.
read_refused_busy = { $service } is busy right now. The app tries again.

# The service didn't give the requested item. No more specific reason is known.
# $service: e.g. Chat Views. $item: e.g. this chat.
read_refused_other = { $item ->
    [missing] { $service } couldn’t give this chat.
   *[other] { $service } couldn’t give { $item }.
}


# Above a question that was sent to another Fonso instead of to the person. $recipient: e.g. Sam, if known.
ask_recipient_asked = { $recipient ->
    [missing] Asked another Fonso
   *[other] Asked { $recipient }
}

# Under a question that is still waiting for the other Fonso’s answer. $recipient: e.g. Sam, if known.
ask_recipient_waits = { $recipient ->
    [missing] Waits for its answer
   *[other] Waits for { $recipient }
}

# The other Fonso answered the question. $option: the choice it picked, e.g. Ship it, if shown.
# $recipient: the answering Fonso's name, e.g. Sam, if known.
ask_recipient_answered = { $recipient ->
    [missing] { $option ->
        [missing] It answered
       *[other] It answered · { $option }
    }
   *[other] { $option ->
        [missing] { $recipient } answered
       *[other] { $recipient } answered · { $option }
    }
}

# The person answered this question. $option: the choice they picked, e.g. Ship it, if shown.
ask_person_answered = { $option ->
    [missing] You answered
   *[other] You answered · { $option }
}

# In a question the person can read but cannot answer. $asker is the Fonso that asked first.
# $recipient is the answering Fonso, if its name is known; neither is the person using the app.
ask_not_yours = { $recipient ->
    [missing] { $asker } asked another Fonso, not you. That Fonso answers it.
   *[other] { $asker } asked { $recipient }, not you. { $recipient } answers it.
}

# The status on a question card while the app looks up its details.
ask_checking = Checking…

# The call could not file this question, so the person cannot open it.
ask_not_filed = This ask wasn’t filed.

# The question still needs the person's answer. It opens when pressed.
ask_open = Waiting for your answer

# The app no longer has the record for this question.
ask_pruned = Closed

# The person chose to dismiss the question rather than answer it.
ask_dismissed = Dismissed

# The question was cancelled before anybody answered it.
ask_cancelled = Cancelled

# The time for a form ran out and the Fonso used the answers it had recommended.
ask_form_default = No answer · went ahead with the recommended answers

# The time for a question ran out. $option: the default choice the Fonso used, if it had one.
ask_question_default = { $option ->
    [missing] No answer · went ahead
   *[other] No answer · went ahead with { $option }
}

# The app could not read the Context and Memory Manager’s reply. $error: an error from the reader, with a line or column if known.
context_unreadable = a { -context-and-memory-manager } reply this app cannot read: { $error }

# A step was reported as finished even though the runner's host saved no words for it.
step_no_reply_saved = No reply saved

# Explains the “No reply saved” step when its line is opened.
step_no_reply_saved_detail = The host saved no reply for this step, so the runner wrote this empty entry.

# A step with no model reply that the runner, not the model, wrote into the transcript.
step_written_by_runner = Written by the runner

# Explains an empty step when opened. $code: the reason code as the runner wrote it.
step_written_by_runner_detail = The runner wrote this empty entry. Its reason: { $code }.

# The model never answered this step. No more exact reason is known.
step_failed_no_reply = Failed, no reply

# In a failed step, the model provider did not answer and the host says that trying again might work.
# $status: the number of the provider's error response, e.g. 503.
step_error_retry = Failed: The model’s provider couldn’t answer just now ({ NUMBER($status) }). Sending again may work.

# In a failed step, the model provider refused the request. $status: its error response number, if known.
step_error_refused = { $status ->
    [missing] Failed: The model’s provider refused this request.
   *[other] Failed: The model’s provider refused this request ({ NUMBER($status) }).
}

# In a failed step, the provider needs its sign-in renewed.
step_error_auth = Failed: The model’s provider needs signing in again.

# In a failed step, the previous reply was stopped early.
step_error_stopped = Failed: The reply was stopped before it finished.

# In a failed step, the model hit its output limit.
step_error_length = Failed: The reply stopped at the model’s output limit.

# The host marked a failed step but there is no more specific reason to display.
step_error_unknown = Failed. The reason isn’t known.

# The app couldn't decode the reply that should hold the whole tool call.
full_call_unreadable = The full call could not be read.

# The reply is readable, but the host did not put the full call in it.
full_call_missing = The host did not return the full call.

# The reply didn't include the particular message the app asked for.
full_message_missing = The host did not return this message.

# A suggested correction for a decimal typed with a comma. $number: the person's digits written with a point, e.g. 12.50.
decimal_with_point = Write it with a point: { $number }

# A file label used when an attachment has no name. It describes the kind of file, not its contents.
file_text = Text file
file_markdown = Markdown file
file_pdf = PDF
file_image = Image
file_unknown = File

# A screen-reader label for a command that acts directly on something, e.g. “Remove work laptop”.
# $action: what the button does. $target: the thing or person that it acts on.
spoken_on = { $action } { $target }

# A screen-reader label for a button beside some other text. $action: e.g. “Details”; $target: e.g. Workshop.
spoken_about = { $action }: { $target }

# A screen-reader action for opening a conversation, with the other Fonso's name when known.
open_conversation = { $peer ->
    [missing] Open the conversation
   *[other] Open the conversation with { $peer }
}

# A screen-reader action for opening a room at a particular message. $sequence: its post number.
# $room: the room’s name without the #, e.g. release, if known.
open_room = { $room ->
    [missing] Open the room at post { NUMBER($sequence) }
   *[other] Open #{ $room } at post { NUMBER($sequence) }
}

# Screen-reader actions for opening the named surface from a mark in a chat.
open_worker = Open the worker’s window
open_command_report = Read the command report
open_ask = Open the ask
open_approval = Open the approval
open_notice = Read the notice

# Short label for a reply written by a different model. $answering and $requested: model names, e.g. Claude Opus.
model_fallback_label = Answered by { $answering } instead of { $requested }

# Below a reply that another model wrote. The app does not know why the requested model didn't answer.
model_fallback_unspecified = Answered by { $answering } instead of { $requested }.

# The requested model refused this step; a different model wrote the answer. The category is shown only when reported as cybersecurity.
model_fallback_this = { $cyber ->
    [reported] { $answering } answered after { $requested } refused this request on cybersecurity grounds.
   *[other] { $answering } answered after { $requested } refused this request.
}

# The requested model refused an earlier step of the same turn; a different model wrote this step.
model_fallback_earlier = { $cyber ->
    [reported] { $answering } answered after { $requested } refused an earlier request on cybersecurity grounds.
   *[other] { $answering } answered after { $requested } refused an earlier request.
}
