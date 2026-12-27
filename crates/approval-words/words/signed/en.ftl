### Words for the signed approval.
### Keep the limits on what a yes would allow. The card can ask for more than has been granted; don’t say it ran just because permission was granted.

# Access add — in the question on the vault access card.
# $name: studio.
access_add = Add the plugin “{ $name }”?

# Access asked name — in the details of a vault access request.
# $name: studio.
access_asked_name = It asked for the name “{ $name }”.

# Access can — in the question above the answer buttons.
access_can = It will be able to:

# Access give — in the question on the vault access card.
# $name: studio.
access_give = Give the plugin “{ $name }” more access?

# Access give part — in the question on the vault access card.
# $module: Usage Limits.
access_give_part = { $module ->
    [aft] Give { -agent-foundational-toolkit } more access?
    [astrocyte] Give { -spending-tracker } more access?
    [basal] Give { -automations } more access?
    [broca] Give { -model-runner } more access?
    [callosum] Give { -connected-devices } more access?
    [cerebellum] Give { -browser-and-computer-use } more access?
    [cingulate] Give { -approvals } more access?
    [ckbus] Give { -message-bus } more access?
    [claustrum] Give { -credential-vault } more access?
    [colliculus] Give { -voice-and-media } more access?
    [core] Give { -cortexkit } more access?
    [engram] Give { -backup-and-restore } more access?
    [entorhinal] Give { -fonsos-and-projects } more access?
    [fusiform] Give { -model-catalog } more access?
    [inspect] Give { -process-inspector } more access?
    [insula] Give { -usage-limits } more access?
    [magic_context] Give { -context-and-memory-manager } more access?
    [motor] Give { -remote-builds } more access?
    [nats_hub] Give { -message-bus-hub } more access?
    [nats_server] Give { -message-bus-server } more access?
    [occipital] Give { -chat-views } more access?
   *[other_service] Give { -unnamed-service } more access?
    [plexus] Give { -service-connections } more access?
    [prefrontal] Give { -agent-coordination } more access?
    [striatum] Give { -ai-model-routing } more access?
    [mcp] Give { -mcp-gateway } more access?
    [synapse] Give { -local-ai-engine } more access?
    [thalamus] Give { -third-party-harnesses } more access?
    [wernicke] Give { -chat-bots } more access?
}

# Access give unknown — in the question on the vault access card.
# $name: studio.
access_give_unknown = Give “{ $name }” more access?

# Access list all — in the list of access a vault request asks for.
# $name: studio.
access_list_all = See the secrets in “{ $name }”, without reading them

# Access list one — in the list of access a vault request asks for.
# $name: studio.
access_list_one = See that “{ $name }” exists, without reading it

# Access nothing — in the question above the answer buttons.
access_nothing = It asks for no access. You can give it access later.

# Access read all — in the list of access a vault request asks for.
# $name: studio.
access_read_all = Read every secret in “{ $name }”

# Access read one — in the list of access a vault request asks for.
# $name: studio.
access_read_one = Read “{ $name }”

# Act allow revoked — in the button that gives a yes.
act_allow_revoked = Allow until revoked

# Another computer — in the line naming the computers a permission reaches.
another_computer = another computer

# Asked from — in the details of a request to use a saved item.
# $home: studio or an unnamed computer.
asked_from = { $home ->
    [unnamed] Asked from another computer
   *[other] Asked from { $home }
}

# Asker not yours — in the signed approval.
asker_not_yours = Not one of your Fonsos.

# Check everywhere — in the system prompt for a signature.
check_everywhere = on every computer

# Code changed — in the explanation of what the vault answered.
code_changed = Something changed on the computer since this card was made. Start it again where you began it.

# Code decided — in the explanation of what the vault answered.
code_decided = This request was already answered.

# Code expired — in the explanation of what the vault answered.
code_expired = This request has expired. The Fonso has to ask again.

# Code grant conflict — in the explanation of what the vault answered.
code_grant_conflict = Another permission is in the way of this one. Look under Permissions.

# Code home elsewhere — in the explanation of what the vault answered.
code_home_elsewhere = The secrets are kept on another computer.

# Code invalid — in the explanation of what the vault answered.
code_invalid = The computer didn’t accept the approval. It may have expired or been answered already.

# Code key unproven — in the explanation of what the vault answered.
# $device: the phone, tablet or computer showing the page.
code_key_unproven = The computer hasn’t confirmed { WORDS($device, -this-device) }’s key for approvals yet. Try again in a moment.

# Code name used — in the explanation of what the vault answered.
code_name_used = Another plugin already has this name. Start it again with another name.

# Code no keys — in the explanation of what the vault answered.
# $device: the phone, tablet or computer showing the page.
code_no_keys = The computer doesn’t have { WORDS($device, -this-device) }’s keys yet. Try again.

# Code no pairing — in the explanation of what the vault answered.
# $device: the phone, tablet or computer showing the page.
code_no_pairing = The computer couldn’t check { WORDS($device, -this-device) }’s pairing just now. Try again.

# Code no programs — in the explanation of what the vault answered.
# $home: studio or an unnamed computer.
code_no_programs = { $home ->
    [unnamed] The computer doesn’t accept sudo passwords yet.
   *[other] { $home } doesn’t accept sudo passwords yet.
}

# Code not found — in the explanation of what the vault answered.
# $device: the phone, tablet or computer showing the page.
code_not_found = The computer has no such secret, or doesn’t let { WORDS($device, -this-device) } use secrets.

# Code not genuine — in the explanation of what the vault answered.
code_not_genuine = Only a release build of Alfonso can approve this.

# Code not understood — in the explanation of what the vault answered.
code_not_understood = The computer didn’t accept the request. This version of Alfonso may not match the computer’s.

# Code other — in the explanation of what the vault answered.
code_other = The computer refused the request.

# Code other keys — in the explanation of what the vault answered.
# $device: the phone, tablet or computer showing the page.
code_other_keys = The computer holds other keys for { WORDS($device, -this-device) }. { WORDS($device, -this-device-first) } can’t store or approve secrets until it’s paired again.

# Code remote setup — in the explanation of what the vault answered.
code_remote_setup = The computer can’t tell which computer keeps the secrets.

# Code replaced — in the explanation of what the vault answered.
code_replaced = The saved key changed or was removed.

# Code revoking — in the explanation of what the vault answered.
code_revoking = The computer is still taking other permissions back. Try again in a moment.

# Code setup — in the explanation of what the vault answered.
code_setup = The computer isn’t set up to store secrets yet.

# Code store — in the explanation of what the vault answered.
code_store = The computer couldn’t save that. Nothing changed. Try again.

# Code sync not ready — in the explanation of what the vault answered.
# $home: studio or an unnamed computer.
code_sync_not_ready = { $home ->
    [unnamed] The computer isn’t sharing keys with your other computers yet.
   *[other] { $home } isn’t sharing keys with your other computers yet.
}

# Code too large — in the explanation of what the vault answered.
code_too_large = This is larger than the computer accepts.

# Covers fonso — in the scope of a requested grant.
covers_fonso = Covers only this Fonso, not its workers.

# Covers what asked — in the scope of a requested grant.
covers_what_asked = Covers only what asked.

# Covers worker — in the scope of a requested grant.
covers_worker = Covers only this worker.

# Covers workers — in the scope of a requested grant.
covers_workers = Covers the Fonso and all its workers.

# Effect change — in one row of the signed permissions.
effect_change = Change

# Effect read — in one row of the signed permissions.
effect_read = Read

# Effect send — in one row of the signed permissions.
effect_send = Send

# Expects in words — in the details of a request to use a saved item.
# $fonso: Juniper, or unnamed.
expects_in_words = { $fonso ->
    [unnamed] What the Fonso expects
   *[other] What { $fonso } expects
}

# Warning before a lasting grant. It must not say this access was already granted.
# $asker identifies the requester; $fonso can be Juniper or unnamed. $home is the request’s computer (studio).
# $device is the app’s device, such as an iPhone. $secret is the chosen secret’s label, for example work.
far_text = { $asker ->
    [worker] { $fonso ->
        [unnamed] One of a Fonso’s workers can use “{ $secret }” until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions.
       *[other] One of { $fonso }’s workers can use “{ $secret }” until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions.
    }
   *[other] { $fonso ->
        [unnamed] A Fonso can use “{ $secret }” until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions.
       *[other] { $fonso } can use “{ $secret }” until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions.
    }
    [unknown_worker] A worker can use “{ $secret }” until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions.
    [unknown_fonso] A Fonso { WORDS($device, -this-device) } doesn’t know can use “{ $secret }” until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions.
    [program_on_home] { $home ->
        [unnamed] A program on the computer can use “{ $secret }” until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions.
       *[other] A program on { $home } can use “{ $secret }” until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions.
    }
    [something_on_home] { $home ->
        [unnamed] Something on the computer can use “{ $secret }” until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions.
       *[other] Something on { $home } can use “{ $secret }” until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions.
    }
}

# Warning before a lasting grant. It must not say this access was already granted.
# $asker identifies the requester; $fonso can be Juniper or unnamed. $home is the request’s computer (studio).
# $device is the app’s device, such as an iPhone.
far_text_many = { $asker ->
    [worker] { $fonso ->
        [unnamed] One of a Fonso’s workers can use them until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions.
       *[other] One of { $fonso }’s workers can use them until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions.
    }
   *[other] { $fonso ->
        [unnamed] A Fonso can use them until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions.
       *[other] { $fonso } can use them until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions.
    }
    [unknown_worker] A worker can use them until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions.
    [unknown_fonso] A Fonso { WORDS($device, -this-device) } doesn’t know can use them until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions.
    [program_on_home] { $home ->
        [unnamed] A program on the computer can use them until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions.
       *[other] A program on { $home } can use them until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions.
    }
    [something_on_home] { $home ->
        [unnamed] Something on the computer can use them until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions.
       *[other] Something on { $home } can use them until you revoke it. That’s more than this request needs right now. You can revoke it under Permissions.
    }
}

# Far title — in the signed approval.
far_title = Lasts until you revoke it

# Here away — in the reason you cannot approve on this device.
# $home: studio or an unnamed computer.
here_away = { $home ->
    [unnamed] The computer can’t be reached.
   *[other] { $home } can’t be reached.
}

# Here confirm — in the reason you cannot approve on this device.
# $device: the phone, tablet or computer showing the page; $home: studio or an unnamed computer.
here_confirm = { $home ->
    [unnamed] Confirm { WORDS($device, -this-device) } on the computer first. Until then, its secrets can’t be used from { WORDS($device, -this-device) }. On the computer, open Computers and allow vault use for { WORDS($device, -this-device) }, or run the command below.
   *[other] Confirm { WORDS($device, -this-device) } on { $home } first. Until then, its secrets can’t be used from { WORDS($device, -this-device) }. On { $home }, open Computers and allow vault use for { WORDS($device, -this-device) }, or run the command below.
}

# Here elsewhere — in the reason you cannot approve on this device.
# $device: the phone, tablet or computer showing the page.
here_elsewhere = This is on a computer that { WORDS($device, -this-device) } isn’t paired with. Answer on a computer.

# Here no finger — in the reason you cannot approve on this device.
# $device: the phone, tablet or computer showing the page.
here_no_finger = To approve this, add a fingerprint or your face in { WORDS($device, -device-settings) }. On { WORDS($device, -this-device) }, { WORDS($device, -screen-lock) } alone isn’t enough.

# Here no lock — in the reason you cannot approve on this device.
# $device: the phone, tablet or computer showing the page.
here_no_lock = To approve this, set up { WORDS($device, -screen-lock) } on { WORDS($device, -this-device) }.

# Here no phones — in the explanation of what the vault answered.
# $home: studio or an unnamed computer.
here_no_phones = { $home ->
    [unnamed] Phone access is off for the vault on the computer.
   *[other] Phone access is off for the vault on { $home }.
}

# Here no sensor — in the reason you cannot approve on this device.
# $device: the phone, tablet or computer showing the page.
here_no_sensor = { WORDS($device, -this-device-first) } can’t approve this. It needs a fingerprint or your face to verify it’s you, and it has no sensor for either. Approve on another device.

# Here not accepted — in the reason you cannot approve on this device.
# $device: the phone, tablet or computer showing the page; $home: studio or an unnamed computer.
here_not_accepted = { $home ->
    [unnamed] { WORDS($device, -this-device-first) } isn’t set up to approve on the computer yet. You can still decline.
   *[other] { WORDS($device, -this-device-first) } isn’t set up to approve on { $home } yet. You can still decline.
}

# Here preparing — in the reason you cannot approve on this device.
# $device: the phone, tablet or computer showing the page; $home: studio or an unnamed computer.
here_preparing = { $home ->
    [unnamed] Setting { WORDS($device, -this-device) } up to approve on the computer…
   *[other] Setting { WORDS($device, -this-device) } up to approve on { $home }…
}

# Here refused — in the reason you cannot approve on this device.
# $device: the phone, tablet or computer showing the page.
here_refused = { WORDS($device, -this-device-first) } can’t approve for this vault. Use a computer.

# Holder automation — in the line saying who would get the permission.
# $flow: daily-briefing, the automation’s name; $version: 2.1.0.
holder_automation = The flow “{ $flow }”, version { $version }

# Holder computer — in the line saying who would get the permission.
holder_computer = Each computer

# Holder package — in the line saying who would get the permission.
# $package: a value supplied by the request, such as “work”.
holder_package = The package “{ $package }”

# Holder project — in the line saying who would get the permission.
# $project: Orchard, the supplied project name.
holder_project = Everyone in “{ $project }”

# Holder of a requested permission. $fonso can be Juniper or unnamed, $device is the approval device.
# $workers says whether access includes the workers, excludes them, or the request does not say.
holder_fonso = { $workers ->
    [with_workers] { $fonso ->
        [unnamed] A Fonso { WORDS($device, -this-device) } doesn’t know and its workers
       *[other] { $fonso } and its workers
    }
    [only] { $fonso ->
        [unnamed] A Fonso { WORDS($device, -this-device) } doesn’t know only
       *[other] { $fonso } only
    }
   *[other] { $fonso ->
        [unnamed] A Fonso { WORDS($device, -this-device) } doesn’t know
       *[other] { $fonso }
    }
}

# How long — in the duration picker.
how_long = How long

# Install runs elsewhere — in the details of an automation install request.
install_runs_elsewhere = Runs on another computer

# Install runs on — in the details of an automation install request.
# $home: studio or an unnamed computer.
install_runs_on = { $home ->
    [unnamed] Runs on the computer
   *[other] Runs on { $home }
}

# Install says itself — in the details of an automation install request.
install_says_itself = What it says about itself

# Install text — in the question above the answer buttons.
install_text = Allowing installs this version of the flow and lets it use everything listed, until it’s uninstalled or its version changes.

# Install title — in the question above the answer buttons.
# $flow: daily-briefing, the automation’s name.
install_title = Install the flow “{ $flow }”?

# Install version — in the details of an automation install request.
# $version: 2.1.0.
install_version = Version { $version }

# Key basic — in the description of where a key goes.
# $name: studio.
key_basic = Sign in as “{ $name }” with this token

# Key bearer — in the description of where a key goes.
key_bearer = Key goes in the Authorization header, as a bearer token

# Key header — in the description of where a key goes.
# $name: studio.
key_header = Key goes in the “{ $name }” header

# Key json — in the description of where a key goes.
# $name: studio.
key_json = Key goes in the JSON body at “{ $name }”

# Key place unknown — in the description of where a key goes.
key_place_unknown = Key goes in a place this app doesn’t know.

# Key query — in the description of where a key goes.
# $name: studio.
key_query = Key goes in the “{ $name }” query parameter

# Lasts day — in the answer about how long permission lasts.
lasts_day = For a day

# Lasts hour — in the answer about how long permission lasts.
lasts_hour = For an hour

# Lasts hour from now — in the answer about how long permission lasts.
lasts_hour_from_now = For an hour after you allow it

# Lasts installed — in the answer about how long permission lasts.
lasts_installed = As long as this version is installed

# Lasts once — in the answer about how long permission lasts.
lasts_once = Once

# Lasts revoked — in the answer about how long permission lasts.
lasts_revoked = Until you revoke it

# Lasts until — in the answer about how long permission lasts.
# $time: 14:05 today.
lasts_until = Until { $time }

# Login never seen — in the signed approval.
login_never_seen = The Fonso never sees the password. The computer types it into the sign-in form.

# Login pressed — in the signed approval.
login_pressed = The Fonso never sees the password. The computer types it into the sign-in form and presses the sign-in button.

# Login presses — in the details of a request to use a saved item.
login_presses = Also presses the sign-in button

# Neither never seen — in the signed approval.
neither_never_seen = The Fonso never sees these secrets.

# No contradicts — in the reason only a no is offered.
no_contradicts = This request contradicts itself, so it can’t be allowed. Decline it.

# No fonso — in the reason only a no is offered.
no_fonso = This request doesn’t say which Fonso asks, so it can’t be allowed.

# No hidden value — in the reason only a no is offered.
# $device: the phone, tablet or computer showing the page.
no_hidden_value = A value in this request is hidden, and { WORDS($device, -this-device) } can’t tell whether it changes. So it can’t be allowed here.

# No more than shown — in the reason only a no is offered.
no_more_than_shown = There’s more in this request than this version of Alfonso can show, so it can’t be allowed here.

# No needs more — in the reason only a no is offered.
no_needs_more = This request needs something besides your approval, and this version of Alfonso can’t ask for it.

# No newer — in the reason only a no is offered.
no_newer = This request needs a newer version of Alfonso. Update the app, or answer it on another device.

# No other computer — in the reason only a no is offered.
no_other_computer = This flow runs on another computer, so it can’t be allowed here.

# No other vault — in the reason only a no is offered.
no_other_vault = This request names the vault of another computer, so you can only decline it.

# No request over — in the reason a signed request cannot be approved.
no_request_over = This request has expired. The Fonso has to ask again.

# No too many — in the reason only a no is offered.
# $count: 3.
no_too_many = This needs { $count } signatures. Answer it on a computer.

# No unreadable — in the reason a signed request cannot be approved.
no_unreadable = This request can’t be read here, so it can’t be allowed.

# No words unreadable — in the reason a signed request cannot be approved.
no_words_unreadable = What this flow says about itself can’t be read, so it can’t be allowed here.

# Nothing allowed — in the status line below the heading.
# $reason: a finished explanation, such as “The request has expired.”.
nothing_allowed = Nothing was allowed. { $reason }

# On no length — in the reason a signed request cannot be approved.
on_no_length = The requests switched on don’t share a duration. Switch one off to allow the rest.

# On none — in the reason a signed request cannot be approved.
on_none = Switch on at least one request to allow it.

# On not usable — in the reason a signed request cannot be approved.
on_not_usable = This request has changed. Open it again.

# Only methods — in the line saying which methods a permission covers.
# $methods: post and send, the methods allowed.
only_methods = Only { $methods } requests

# Open settings — in the signed approval.
open_settings = Open settings

# Perm sheet on — in the line naming the computers a permission reaches.
# $computers: studio and laptop, names already joined by the app.
perm_sheet_on = On { $computers }

# Permission install — in the question for signed permissions.
permission_install = Install this?

# Permission install use — in the question for signed permissions.
permission_install_use = Install and allow this access?

# Permission keep — in the question for signed permissions.
permission_keep = Keep these permissions?

# Permission many — in the question for signed permissions.
# $count: 3.
permission_many = Allow these { $count } permissions?

# Permission many install — in the question for signed permissions.
# $count: 3.
permission_many_install = Install this and allow { $count } permissions?

# Permission many keep — in the question for signed permissions.
# $count: 3.
permission_many_keep = Keep these { $count } permissions?

# Permission replaces — in the note about permissions that would be replaced.
# $count: 3.
permission_replaces = { $count ->
    [one] Replaces an earlier permission
   *[other] Replaces { $count } earlier permissions
}

# Permission use — in the question for signed permissions.
permission_use = Allow this access?

# Reach only — in the line naming where a grant counts.
# $home: studio or an unnamed computer.
reach_only = { $home ->
    [unnamed] Only on the computer
   *[other] Only on { $home }
}

# Resource account — in one row of the signed permissions.
resource_account = Account

# Resource email — in one row of the signed permissions.
resource_email = Email

# Resource folder — in one row of the signed permissions.
resource_folder = Folder

# Resource host — in one row of the signed permissions.
resource_host = Host

# Resource mail domain — in one row of the signed permissions.
resource_mail_domain = Mail domain

# Resource repository — in one row of the signed permissions.
resource_repository = Repository

# Resource target — in one row of the signed permissions.
resource_target = Target

# Resource website — in one row of the signed permissions.
resource_website = Website

# Secret never seen — in the signed approval.
secret_never_seen = The Fonso never sees the secret. The computer adds it to the Fonso’s requests.

# Secret sent only — in the description of where a secret goes.
secret_sent_only = Sent only to

# Secret signs in — in the description of where a secret goes.
secret_signs_in = Signs in at

# Secret sudo on — in the description of where a secret goes.
# $home: studio or an unnamed computer.
secret_sudo_on = { $home ->
    [unnamed] Used by sudo on the computer
   *[other] Used by sudo on { $home }
}

# Secrets never seen — in the signed approval.
secrets_never_seen = The Fonso never sees them. The computer adds them to the Fonso’s requests.

# Settings changed in files — in the question above the answer buttons.
# $count: 3.
settings_changed_in_files = { $count ->
    [one] A setting was changed in CortexKit’s files
   *[other] { $count } settings were changed in CortexKit’s files
}

# Settings not yet — in the question above the answer buttons.
# $count: 3.
settings_not_yet = { $count ->
    [one] It doesn’t count until you approve it.
   *[other] They don’t count until you approve them.
}

# Settings on — in the question above the answer buttons.
# $home: studio or an unnamed computer.
settings_on = { $home ->
    [unnamed] Settings on the computer
   *[other] Settings on { $home }
}

# Sign settings title — in the system prompt for a signature.
sign_settings_title = Approve this settings change

# Signed cannot — in the status line below the heading.
# $device: the phone, tablet or computer showing the page.
signed_cannot = This can’t be approved on { WORDS($device, -this-device) }.

# Signed changed — in the status line below the heading.
signed_changed = The request changed. Nothing was sent.

# Signed check clock — in the status line below the heading.
# $device: the phone, tablet or computer showing the page.
signed_check_clock = Check the date and time on { WORDS($device, -this-device) }.

# Signed delivery over — in the status line below the heading.
signed_delivery_over = The delivery deadline has passed.

# Signed not verified — in the status line below the heading.
signed_not_verified = The approval couldn’t be verified. Nothing was changed.

# Signed permission over — in the status line below the heading.
signed_permission_over = This permission has expired.

# Signed tap not set up — in the status line below the heading.
# $home: studio or an unnamed computer.
signed_tap_not_set_up = { $home ->
    [unnamed] Couldn’t set this up on the computer. Try again.
   *[other] Couldn’t set this up on { $home }. Try again.
}

# Signed vault away — in the status line below the heading.
signed_vault_away = The vault couldn’t be reached in time. Nothing was allowed.

# Signed vault not all — in the status line below the heading.
signed_vault_not_all = The vault didn’t allow everything that this flow needs, so it wasn’t installed.

# Signed vault refused — in the status line below the heading.
signed_vault_refused = The vault didn’t allow this. Nothing changed.

# Signed wrong — in the status line below the heading.
signed_wrong = The signature didn’t work. Nothing was sent.

# Subject ability — in one row of the signed permissions.
subject_ability = Ability

# Subject bot — in one row of the signed permissions.
subject_bot = Bot

# Subject connection — in a permission the automation will need.
subject_connection = Connection

# Subject credential — in a permission the automation will need.
subject_credential = Saved key

# Subject package — in one row of the signed permissions.
subject_package = Package

# Subject secret — in a permission the automation will need.
subject_secret = Secret

# Thing left out — in the note beside a disabled switch.
thing_left_out = Left out. The computer won’t allow this one.

# Thing over — in the note beside a disabled switch.
thing_over = The time for this one is over.

# Undo no — in the details of a request to use a saved item.
# $fonso: Juniper, or unnamed.
undo_no = { $fonso ->
    [unnamed] The Fonso says it can’t be undone
   *[other] { $fonso } says it can’t be undone
}

# Undo unknown — in the details of a request to use a saved item.
# $fonso: Juniper, or unnamed.
undo_unknown = { $fonso ->
    [unnamed] The Fonso doesn’t know whether it can be undone
   *[other] { $fonso } doesn’t know whether it can be undone
}

# Undo yes — in the details of a request to use a saved item.
# $fonso: Juniper, or unnamed.
undo_yes = { $fonso ->
    [unnamed] The Fonso says it can be undone
   *[other] { $fonso } says it can be undone
}

# Unnamed thing — in the line saying who would get the permission.
# $device: the phone, tablet or computer showing the page.
unnamed_thing = It has no name that { WORDS($device, -this-device) } can check.

# Wants login — in the signed approval.
# $login: work, the name of the saved login; $site: example.com.
wants_login = Sign in to { $site } with the saved login “{ $login }”?

# Title of a saved-login request. $site is the supplied address when it isn't plain text, such as “localhost:8080 (dev)”.
# $login is the saved name, such as “work”. This asks the person; it doesn't say sign-in has happened.
wants_login_quoted_site = Sign in to “{ $site }” with the saved login “{ $login }”?

# Wants login several — in the signed approval.
# $login: work, the name of the saved login.
wants_login_several = Sign in with the saved login “{ $login }”?

# Title of the request to use a secret or run a command. This is what was requested, not what the person allowed.
# $asker identifies the requester; $fonso can be Juniper or unnamed. $home is the request’s computer (studio).
# $device is the app’s device, such as an iPhone.
wants_secret = { $asker ->
    [worker] { $fonso ->
        [unnamed] One of a Fonso’s workers wants to use a secret
       *[other] One of { $fonso }’s workers wants to use a secret
    }
   *[other] { $fonso ->
        [unnamed] A Fonso wants to use a secret
       *[other] { $fonso } wants to use a secret
    }
    [unknown_worker] A worker wants to use a secret
    [unknown_fonso] A Fonso { WORDS($device, -this-device) } doesn’t know wants to use a secret
    [program_on_home] { $home ->
        [unnamed] A program on the computer wants to use a secret
       *[other] A program on { $home } wants to use a secret
    }
    [something_on_home] { $home ->
        [unnamed] Something on the computer wants to use a secret
       *[other] Something on { $home } wants to use a secret
    }
}

# Title of the request to use a secret or run a command. This is what was requested, not what the person allowed.
# $asker identifies the requester; $fonso can be Juniper or unnamed. $home is the request’s computer (studio).
# $device is the app’s device, such as an iPhone. $count is the number of secrets, such as 3.
wants_secrets = { $asker ->
    [worker] { $fonso ->
        [unnamed] One of a Fonso’s workers wants to use { $count } secrets
       *[other] One of { $fonso }’s workers wants to use { $count } secrets
    }
   *[other] { $fonso ->
        [unnamed] A Fonso wants to use { $count } secrets
       *[other] { $fonso } wants to use { $count } secrets
    }
    [unknown_worker] A worker wants to use { $count } secrets
    [unknown_fonso] A Fonso { WORDS($device, -this-device) } doesn’t know wants to use { $count } secrets
    [program_on_home] { $home ->
        [unnamed] A program on the computer wants to use { $count } secrets
       *[other] A program on { $home } wants to use { $count } secrets
    }
    [something_on_home] { $home ->
        [unnamed] Something on the computer wants to use { $count } secrets
       *[other] Something on { $home } wants to use { $count } secrets
    }
}

# Title of the request to use a secret or run a command. This is what was requested, not what the person allowed.
# $asker identifies the requester; $fonso can be Juniper or unnamed. $home is the request’s computer (studio).
# $device is the app’s device, such as an iPhone. $host is the supplied host, for example studio.
wants_ssh = { $asker ->
    [worker] { $fonso ->
        [unnamed] One of a Fonso’s workers wants to log in to “{ $host }”
       *[other] One of { $fonso }’s workers wants to log in to “{ $host }”
    }
   *[other] { $fonso ->
        [unnamed] A Fonso wants to log in to “{ $host }”
       *[other] { $fonso } wants to log in to “{ $host }”
    }
    [unknown_worker] A worker wants to log in to “{ $host }”
    [unknown_fonso] A Fonso { WORDS($device, -this-device) } doesn’t know wants to log in to “{ $host }”
    [program_on_home] { $home ->
        [unnamed] A program on the computer wants to log in to “{ $host }”
       *[other] A program on { $home } wants to log in to “{ $host }”
    }
    [something_on_home] { $home ->
        [unnamed] Something on the computer wants to log in to “{ $host }”
       *[other] Something on { $home } wants to log in to “{ $host }”
    }
}

# Title of the request to use a secret or run a command. This is what was requested, not what the person allowed.
# $asker identifies the requester; $fonso can be Juniper or unnamed. $home is the request’s computer (studio).
# $device is the app’s device, such as an iPhone.
wants_sudo = { $asker ->
    [worker] { $fonso ->
        [unnamed] One of a Fonso’s workers wants to run a command as the administrator
       *[other] One of { $fonso }’s workers wants to run a command as the administrator
    }
   *[other] { $fonso ->
        [unnamed] A Fonso wants to run a command as the administrator
       *[other] { $fonso } wants to run a command as the administrator
    }
    [unknown_worker] A worker wants to run a command as the administrator
    [unknown_fonso] A Fonso { WORDS($device, -this-device) } doesn’t know wants to run a command as the administrator
    [program_on_home] { $home ->
        [unnamed] A program on the computer wants to run a command as the administrator
       *[other] A program on { $home } wants to run a command as the administrator
    }
    [something_on_home] { $home ->
        [unnamed] Something on the computer wants to run a command as the administrator
       *[other] Something on { $home } wants to run a command as the administrator
    }
}

# Title of the request to use a secret or run a command. This is what was requested, not what the person allowed.
# $asker identifies the requester; $fonso can be Juniper or unnamed. $home is the request’s computer (studio).
# $device is the app’s device, such as an iPhone. $user is the account name, for example build.
wants_sudo_as = { $asker ->
    [worker] { $fonso ->
        [unnamed] One of a Fonso’s workers wants to run a command as “{ $user }”
       *[other] One of { $fonso }’s workers wants to run a command as “{ $user }”
    }
   *[other] { $fonso ->
        [unnamed] A Fonso wants to run a command as “{ $user }”
       *[other] { $fonso } wants to run a command as “{ $user }”
    }
    [unknown_worker] A worker wants to run a command as “{ $user }”
    [unknown_fonso] A Fonso { WORDS($device, -this-device) } doesn’t know wants to run a command as “{ $user }”
    [program_on_home] { $home ->
        [unnamed] A program on the computer wants to run a command as “{ $user }”
       *[other] A program on { $home } wants to run a command as “{ $user }”
    }
    [something_on_home] { $home ->
        [unnamed] Something on the computer wants to run a command as “{ $user }”
       *[other] Something on { $home } wants to run a command as “{ $user }”
    }
}

# Button that starts a system check before sending an answer. Don't say the answer has already been sent.
# $action says what the person chose; $check_by names the expected check (for example face_id), or then_verify when unknown.
# $selected and $total count the items, for example 2 of 5. Only show them in a form that names those items.
confirm_action = { $action ->
    [use_new] { $check_by ->
        [then_verify] Use the new settings, then verify it’s you
       *[other] Use the new settings with { WORDS($check_by, -check-method) }
    }
    [approve] { $check_by ->
        [then_verify] Approve, then verify it’s you
       *[other] Approve with { WORDS($check_by, -check-method) }
    }
    [allow_some] { $check_by ->
        [then_verify] Allow { NUMBER($selected) } of { NUMBER($total) }, then verify it’s you
       *[other] Allow { $selected } of { $total } with { WORDS($check_by, -check-method) }
    }
    [allow_both] { $check_by ->
        [then_verify] Allow both, then verify it’s you
       *[other] Allow both with { WORDS($check_by, -check-method) }
    }
    [allow_all] { $check_by ->
        [then_verify] Allow all { $total }, then verify it’s you
       *[other] Allow all { $total } with { WORDS($check_by, -check-method) }
    }
    [allow_once] { $check_by ->
        [then_verify] Allow once, then verify it’s you
       *[other] Allow once with { WORDS($check_by, -check-method) }
    }
   *[allow] { $check_by ->
        [then_verify] Allow, then verify it’s you
       *[other] Allow with { WORDS($check_by, -check-method) }
    }
}

# The requester in the signature prompt, separated from duration and reach by middle dots.
# $asker identifies who asks, $fonso can be Juniper, and $home can be studio. $device shows the prompt.
requester_label = { $asker ->
    [worker] { $fonso ->
        [unnamed] One of a Fonso’s workers
       *[other] One of { $fonso }’s workers
    }
   *[other] { $fonso ->
        [unnamed] A Fonso
       *[other] { $fonso }
    }
    [unknown_worker] A worker
    [unknown_fonso] A Fonso { WORDS($device, -this-device) } doesn’t know
    [program_on_home] { $home ->
        [unnamed] A program on the computer
       *[other] A program on { $home }
    }
    [something_on_home] { $home ->
        [unnamed] Something on the computer
       *[other] Something on { $home }
    }
}
