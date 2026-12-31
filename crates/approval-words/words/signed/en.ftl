### Words for the signed approval.
### Keep the limits on what a yes would allow. The card can ask for more than has been granted; don’t say it ran just because permission was granted.

# Question on the card and in the system check when enrolling a new plugin in the vault.
# $name: the plugin’s own name, e.g. “Harbour”. Only the listed access, if any, would be granted.
access_add = Add the plugin “{ $name }”?

# Detail when a plugin asked for a name different from the one it will use. “It” is the plugin.
# $name: requested plugin name, e.g. “Harbour Beta”, not a secret name.
access_asked_name = It asked for the name “{ $name }”.

# Heading before what the plugin or CortexKit part could do if approved. “It” is the requester named in the question.
# The lines below limit its access; don't imply access already exists.
access_can = It will be able to:

# Question on the card and in the system check to extend an existing plugin’s vault access, not add a new plugin.
# $name: the plugin’s name, e.g. “Harbour”. Unlike keeping permissions, this grants more access.
access_give = Give the plugin “{ $name }” more access?

# Same extension question for a recognized part of CortexKit. $module: shared part name, e.g. Service Connections.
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

# Same for an unrecognized CortexKit part. $name: supplied part name, e.g. “Archive Connector”, not a verified display name.
access_give_unknown = Give “{ $name }” more access?

# Capability in a vault grant. $name: category of secrets, e.g. “Work logins”.
# Only lists their existence; it does not reveal the values. “Them” are the secrets, not the categories.
access_list_all = See the secrets in “{ $name }”, without reading them

# Same capability for one item. $name: saved secret label, e.g. “Harbour token”. The secret’s value remains unreadable.
access_list_one = See that “{ $name }” exists, without reading it

# Below the new-plugin question if it requests no vault access. “It” is the plugin. A yes enrolls it but grants no access to secrets.
access_nothing = It asks for no access. You can give it access later.

# Capability that would allow reading actual values of every secret in a category.
# $name: category label, e.g. “Work logins”. This is broader than listing their names.
access_read_all = Read every secret in “{ $name }”

# Capability that would allow reading one secret’s value. $name: its saved label, e.g. “Harbour token”, never the secret value.
access_read_one = Read “{ $name }”

# Yes button when a lasting permission needs no local identity prompt at this point. It lasts until the person revokes it.
act_allow_revoked = Allow until revoked

# Value in the list after “On …” when one covered computer has no readable name, e.g. “On studio and another computer”.
# It is a member of the permission’s scope, not the device showing the page. A short identifying mark may follow.
another_computer = another computer

# Detail of a secret request that came from a computer other than the one the card is on.
# $home: asking computer, e.g. studio, or unnamed. Do not confuse it with the vault computer where access counts.
asked_from = { $home ->
    [unnamed] Asked from another computer
   *[other] Asked from { $home }
}

# Warning under the signed question when the requester is not recognized as one of the person’s Fonsos.
# This is not evidence that the requester is a malicious program.
asker_not_yours = Not one of your Fonsos.

# Short value at the end of the system check’s middle-dot line, e.g. “Juniper · Once · on every computer”.
# This is where permission counts, not where the person is answering.
check_everywhere = on every computer

# Refusal after the computer found a mismatch with the approved request or enrollment state.
# “It” is the operation that produced the card; start it again at its original source, not by resending the yes.
code_changed = Something changed on the computer since this card was made. Start it again where you began it.

# Refusal because this request already has an answer. Do not say whether it was allowed or declined.
code_decided = This request was already answered.

# Refusal or status when the signed request’s own deadline passed. The requester must ask again; the old yes will not work.
code_expired = This request has expired. The Fonso has to ask again.

# Vault refusal because an existing permission conflicts with the requested grant.
# Permissions is the view to inspect; do not imply that the old permission was removed.
code_grant_conflict = Another permission is in the way of this one. Look under Permissions.

# Vault refusal from a computer that is not the one holding these secrets. It does not say where they are.
code_home_elsewhere = The secrets are kept on another computer.

# Vault refusal of an invalid approval. Expiry and another answer are possibilities, not known causes.
code_invalid = The computer didn’t accept the approval. It may have expired or been answered already.

# Vault refusal because the approval key is not yet confirmed. $device: device with that key, e.g. iPhone.
# This is not the person’s identity check or a permanent ban; retry is offered.
code_key_unproven = The computer hasn’t confirmed { WORDS($device, -this-device) }’s key for approvals yet. Try again in a moment.

# Vault refusal of plugin enrollment because the requested name is already in use or has grants.
# “It” is the enrollment process. Start it again with a different name rather than replacing the other plugin.
code_name_used = Another plugin already has this name. Start it again with another name.

# Vault refusal because the computer does not yet have the device’s registration keys.
# $device: device answering, e.g. iPhone, not the computer that stores the secrets.
code_no_keys = The computer doesn’t have { WORDS($device, -this-device) }’s keys yet. Try again.

# Vault refusal when the computer could not check pairing just now. $device: paired device, e.g. iPhone.
# Do not claim the device has been unpaired; try again is appropriate.
code_no_pairing = The computer couldn’t check { WORDS($device, -this-device) }’s pairing just now. Try again.

# Vault refusal because local sudo-password use is disabled. $home: computer that rejected it, e.g. studio, or unnamed.
code_no_programs = { $home ->
    [unnamed] The computer doesn’t accept sudo passwords yet.
   *[other] { $home } doesn’t accept sudo passwords yet.
}

# Vault refusal that does not distinguish an absent secret from lack of permission to use secrets from this device.
# $device: e.g. iPhone. Keep both possibilities; do not report the secret as definitely missing.
code_not_found = The computer has no such secret, or doesn’t let { WORDS($device, -this-device) } use secrets.

# Vault refusal because the app build was not attested. A release build is required; do not call the app counterfeit.
code_not_genuine = Only a release build of Alfonso can approve this.

# Vault refusal of request details the computer did not accept. Version mismatch is possible, not certain.
code_not_understood = The computer didn’t accept the request. This version of Alfonso may not match the computer’s.

# Generic refusal when the vault’s reason is unknown to this app. Do not infer the cause or promise a retry will help.
code_other = The computer refused the request.

# Vault refusal because the computer has different keys for this device. $device: e.g. iPhone.
# The device has to be paired again before storing or approving secrets. The computer’s secrets were not necessarily lost.
code_other_keys = The computer holds other keys for { WORDS($device, -this-device) }. { WORDS($device, -this-device-first) } can’t store or approve secrets until it’s paired again.

# Vault refusal because the computer cannot identify which computer holds the secrets for remote use.
code_remote_setup = The computer can’t tell which computer keeps the secrets.

# Vault refusal because the saved key the approval was for was replaced or removed. Not a failure to verify the person.
code_replaced = The saved key changed or was removed.

# Temporary vault refusal while earlier revocations are pending. “Other permissions” are those being taken back, not the one requested.
code_revoking = The computer is still taking other permissions back. Try again in a moment.

# Vault refusal because secret storage has not been set up on this computer. Not a missing individual secret.
code_setup = The computer isn’t set up to store secrets yet.

# Vault refusal after a failed save. “That” is what the request asked the vault to save. No change was made.
code_store = The computer couldn’t save that. Nothing changed. Try again.

# Vault refusal because key sharing has not started yet. $home: computer whose vault isn't ready, e.g. studio, or unnamed.
code_sync_not_ready = { $home ->
    [unnamed] The computer isn’t sharing keys with your other computers yet.
   *[other] { $home } isn’t sharing keys with your other computers yet.
}

# Vault refusal due to a computer-side size limit. “This” is the value or request the vault rejected; no size is supplied.
code_too_large = This is larger than the computer accepts.

# Scope line by a duration choice. A yes covers this Fonso alone, not any of its workers.
covers_fonso = Covers only this Fonso, not its workers.

# Scope line when permission is limited to the particular requester, whose type this choice does not specify.
covers_what_asked = Covers only the one that asked.

# Scope line for the single requesting worker, not its parent Fonso or its fellow workers.
covers_worker = Covers only this worker.

# Scope line when the grant covers the Fonso and all its workers, not just the one doing this task.
covers_workers = Covers the Fonso and all its workers.

# Ability labels in a permission row: change the resource, read it, or send something. This is what access permits, not what ran.
effect_change = Change

effect_read = Read

effect_send = Send

# Heading above the requester’s own statement of the expected result.
# $fonso: its Fonso, e.g. Juniper, or unnamed. Do not present an expected result as a guarantee by the app.
expects_in_words = { $fonso ->
    [unnamed] What the Fonso expects
   *[other] What { $fonso } expects
}

# Warning for a duration choice covering one secret until revoked, more than this request needs. It does not say a grant already exists.
# $secret: quoted saved label, e.g. “Harbour token”; $fonso: Juniper or unnamed; $home: computer that asked, e.g. studio or unnamed.
# $asker: Fonso, worker, unnamed Fonso or worker, or program on that computer; $device: approval device, e.g. iPhone.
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

# Same duration warning when there is no single secret label to show. “Them” are the requested secrets.
# $asker, $fonso, $home and $device have the same meanings as in the one-secret warning above.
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

# Heading over the warning about a lasting grant. “It” is the permission the person can revoke later.
far_title = Lasts until you revoke it

# Reason the yes is unavailable because the vault’s computer cannot be reached.
# $home: vault computer, e.g. studio, or unnamed, not necessarily the computer that filed the card.
here_away = { $home ->
    [unnamed] The computer can’t be reached.
   *[other] { $home } can’t be reached.
}

# Reason and fix when vault access from this device awaits confirmation on the vault computer.
# $device: approval device, e.g. iPhone; $home: vault computer, e.g. studio, or unnamed.
# “Its secrets” belong to that computer. Computers is the view on that computer; the command is shown separately.
here_confirm = { $home ->
    [unnamed] Confirm { WORDS($device, -this-device) } on the computer first. Until then, its secrets can’t be used from { WORDS($device, -this-device) }. On the computer, open Computers and allow vault use for { WORDS($device, -this-device) }, or run the command below.
   *[other] Confirm { WORDS($device, -this-device) } on { $home } first. Until then, its secrets can’t be used from { WORDS($device, -this-device) }. On { $home }, open Computers and allow vault use for { WORDS($device, -this-device) }, or run the command below.
}

# Reason a yes is unavailable here: the approval device is not paired with the vault computer.
# $device: e.g. iPhone. “This” is the requested access, not a local approval-device setting.
here_elsewhere = This is on a computer that { WORDS($device, -this-device) } isn’t paired with. Answer on a computer.

# Reason a yes is unavailable without an enrolled face or fingerprint. $device: e.g. iPhone.
# Lock and settings terms must both match that device. A basic screen lock alone will not enable approval.
here_no_finger = To approve this, add a fingerprint or your face in { WORDS($device, -device-settings) }. On { WORDS($device, -this-device) }, { WORDS($device, -screen-lock) } alone isn’t enough.

# Reason and fix when the device has no base lock registered. $device: e.g. Android phone with a screen lock, or iPhone with a passcode.
here_no_lock = To approve this, set up { WORDS($device, -screen-lock) } on { WORDS($device, -this-device) }.

# Reason or refusal when the vault has phone access turned off for everyone, not just for an unpaired device.
# $home: vault computer, e.g. studio, or unnamed.
here_no_phones = { $home ->
    [unnamed] Phone access is off for the vault on the computer.
   *[other] Phone access is off for the vault on { $home }.
}

# Reason the device cannot sign a request requiring biometric verification: no face or fingerprint sensor.
# $device: e.g. Android phone. Use a different device, not another setting here.
here_no_sensor = { WORDS($device, -this-device-first) } can’t approve this. It needs a fingerprint or your face to verify it’s you, and it has no sensor for either. Approve on another device.

# Reason a yes is unavailable because the computer does not know this device’s key. A no is still possible.
# $device: e.g. iPhone; $home: card or vault computer that does not accept it, e.g. studio, or unnamed.
here_not_accepted = { $home ->
    [unnamed] { WORDS($device, -this-device-first) } isn’t set up to approve on the computer yet. You can still decline.
   *[other] { WORDS($device, -this-device-first) } isn’t set up to approve on { $home } yet. You can still decline.
}

# Status while setting up this approval device for the other computer; not yet ready to accept yes.
# $device: device being set up, e.g. iPhone; $home: computer it would approve for, e.g. studio, or unnamed.
here_preparing = { $home ->
    [unnamed] Setting up approvals from { WORDS($device, -this-device) } for the computer…
   *[other] Setting up approvals from { WORDS($device, -this-device) } for { $home }…
}

# Reason this device cannot approve for the vault. $device: e.g. iPhone. Say to use a computer, not just to try again here.
here_refused = { WORDS($device, -this-device-first) } can’t approve for this vault. Use a computer.

# Recipient label in a permission row or the system check line. Access is for one specific installed flow version.
# $flow: quoted flow name or id, e.g. “daily-briefing”; $version: its version number, e.g. 4.
holder_automation = The automation “{ $flow }”, version { $version }

# Recipient label in a permission row or system check when the holder represents each computer, not an individual Fonso.
holder_computer = Each computer

# Recipient label in a permission row or system check. $package: quoted package name, e.g. “harbour-reporter”.
holder_package = The package “{ $package }”

# Recipient label in a permission row or system check. Permission covers everyone in the named project.
# $project: quoted project name, e.g. “Orchard”. Do not restrict the meaning to the project’s owner.
holder_project = Everyone in “{ $project }”

# Recipient label on a permission row, also first in the system check’s middle-dot line if all rows name it. It is not necessarily who asked.
# $workers: includes workers, excludes workers, or unspecified; $fonso: Juniper or unnamed; $device: device showing it, e.g. iPhone.
holder_fonso = { $workers ->
    [with_workers] { $fonso ->
        [unnamed] A Fonso { WORDS($device, -this-device) } doesn’t know, with its workers
       *[other] { $fonso } and its workers
    }
    [only] { $fonso ->
        [unnamed] Only a Fonso { WORDS($device, -this-device) } doesn’t know, without its workers
       *[other] { $fonso } only
    }
   *[other] { $fonso ->
        [unnamed] A Fonso { WORDS($device, -this-device) } doesn’t know
       *[other] { $fonso }
    }
}

# Heading over duration choices, or label beside one offered duration. It tells how long the resulting permission would last.
how_long = How long

# Location label when an automation would run on another computer whose name cannot be shown here.
install_runs_elsewhere = Runs on another computer

# Location label for where the flow would run if installed. $home: running computer, e.g. studio, or unnamed; not the reader’s device.
install_runs_on = { $home ->
    [unnamed] Runs on the computer
   *[other] Runs on { $home }
}

# Heading over an automation author’s description of the flow, not a statement verified by the app. “It” is the flow.
install_says_itself = What it says about itself

# Explanation under the installation question. A yes installs this version and gives it the listed access.
# “It” is the flow. Permission lasts only while that same version is installed.
install_text = Allowing installs this version of the automation and lets it use everything listed, until it’s uninstalled or its version changes.

# Question on the card, in the list and in the system check; keep short. $flow: quoted automation label, e.g. “Daily briefing”.
# Not a claim that the flow was installed, nor a request to run it just once.
install_title = Install the automation “{ $flow }”?

# Label beside the flow version being installed, e.g. $version = 4. Not the current CortexKit or Alfonso version.
install_version = Version { $version }

# Destination detail on a secret request. The token is used in HTTP Basic sign-in.
# $name: quoted account/user name, e.g. “build”, not the token or a secret label.
key_basic = Sign in as “{ $name }” with this token

# Destination detail: the saved key goes in the HTTP Authorization header as a bearer token. No key value is shown here.
key_bearer = Key goes in the Authorization header, as a bearer token

# Destination detail. $name: quoted HTTP header name, e.g. “X-API-Key”, not the key value.
key_header = Key goes in the “{ $name }” header

# Destination detail. $name: quoted path in the JSON body, e.g. “/auth/key”; the key goes at that path.
key_json = Key goes in the JSON body at “{ $name }”

# Destination detail when this app cannot describe where in the request the key will go. No guessed header or field.
key_place_unknown = Key goes in a place this app doesn’t know.

# Destination detail. $name: quoted query parameter name, e.g. “api_key”, not its secret value.
key_query = Key goes in the “{ $name }” query parameter

# Duration labels in the chooser, permission details and system check, e.g. “Juniper · For a day · on studio”.
# These say how long access lasts, not when this card expires. Use the form that fits after a middle dot.
lasts_day = For a day

lasts_hour = For an hour

# Use when the hour starts at approval, not merely when an already running period has one hour left.
lasts_hour_from_now = For an hour after you allow it

# The grant lasts only while this version of the flow is installed; an upgrade or uninstall ends it.
lasts_installed = As long as this version is installed

# Permission for one use, not one day or one visit to the approval screen.
lasts_once = Once

# No fixed deadline; the person must revoke the permission to end it. “It” is the grant.
lasts_revoked = Until you revoke it

# $time: an actual expiry date/time, e.g. 14:05 today, not the steady countdown for answering the request.
lasts_until = Until { $time }

# Privacy note for a saved login. The computer fills the password for the Fonso, but in this form it does not press the sign-in button.
login_never_seen = The Fonso never sees the password. The computer types it into the sign-in form.

# Same privacy note when the computer also submits the sign-in form. The password itself is still not shown to the Fonso.
login_pressed = The Fonso never sees the password. The computer types it into the sign-in form and presses the sign-in button.

# Short per-request note when a mixed card has some computer-submitted logins. Its subject is the computer, not the Fonso.
login_presses = Also presses the sign-in button

# Privacy note for a mixed request for secrets and logins. “These secrets” are the saved values the computer uses on the requester’s behalf.
neither_never_seen = The Fonso never sees these secrets.

# Decline-only reason when conflicting facts within the signed request make it unsafe to allow. The person can still say no.
no_contradicts = This request contradicts itself, so it can’t be allowed. Decline it.

# Decline-only reason when a request that needs a Fonso identity does not name one. Do not assign access to an unnamed Fonso.
no_fonso = This request doesn’t say which Fonso asks, so it can’t be allowed.

# Decline-only reason when a hidden setting may change and the app cannot determine whether it does.
# $device: approval device, e.g. iPhone. Do not describe the hidden value, or claim it changed or stayed the same.
no_hidden_value = A value in this request is hidden, and { WORDS($device, -this-device) } can’t tell whether it changes. So it can’t be allowed here.

# Decline-only reason when the request contains more than the app can represent. Do not ask the person to approve just the visible part.
no_more_than_shown = There’s more in this request than this version of Alfonso can show, so it can’t be allowed here.

# Reason a yes is not offered: the request needs another input or step this app does not support. A plain yes would not be enough.
no_needs_more = This request needs something besides your approval, and this version of Alfonso can’t ask for it.

# Decline-only reason for signed details from a newer version. Suggest updating this app or using another device, not updating the vault computer.
no_newer = This request needs a newer version of Alfonso. Update the app, or answer it on another device.

# Decline-only reason for a flow set to run on another computer. It cannot be approved from here; it was not installed there by this request.
no_other_computer = This automation is set to run on another computer, so it can’t be allowed here.

# Decline-only reason when the request names another computer’s vault. Do not confuse this with the flow’s running location.
no_other_vault = This request names the vault of another computer, so you can only decline it.

# Above a card still shown as open when the signed request’s vault deadline already passed. The Fonso needs to ask again.
no_request_over = This request has expired. The Fonso has to ask again.

# Decline-only here when the request needs more signatures than this device can handle.
# $count: required signatures, e.g. 5, not a count of people. Direct the person to a computer.
no_too_many = { $count ->
    [one] This needs { $count } signature. Answer it on a computer.
   *[other] This needs { $count } signatures. Answer it on a computer.
}

# Reason beside a signed choice or request that cannot be read here. It cannot be allowed, not necessarily impossible to decline.
no_unreadable = This request can’t be read here, so it can’t be allowed.

# Reason an automation cannot be approved: the app cannot show its author’s description, source, changes or trial.
# “This flow” is the automation to be installed; it is not the card’s own title that is unreadable.
no_words_unreadable = What this automation says about itself can’t be read, so it can’t be allowed here.

# Two-sentence status after a vault refusal. $reason: a complete explanation, e.g. “This request was already answered.”
# Keep the opening assurance that this attempt allowed nothing, separate from the explanation; use the language’s sentence spacing.
nothing_allowed = Nothing was allowed. { $reason }

# By the yes button if the secret requests switched on do not share a possible duration.
# “The rest” are the requests still switched on after the person turns an incompatible one off.
on_no_length = The requests switched on don’t share a duration. Switch one off to allow the rest.

# Hint by a disabled yes when all individual requests are switched off. Switching one on selects it; it does not yet allow it.
on_none = Switch on at least one request to allow it.

# Reason by the yes when the switched requests cannot be used after the card changed. Reopen to review them.
on_not_usable = This request has changed. Open it again.

# Scope limit beside a permission that allows only some HTTP request methods.
# $methods: already joined method names, e.g. GET and POST. “Requests” means network requests, not approval cards.
only_methods = Only { $methods } requests

# Button to open this device’s settings, offered when it needs a screen lock or a face/fingerprint enrolled.
open_settings = Open settings

# Scope line beside a signed permission. $computers: already joined names, e.g. studio, laptop and 3 more.
# Computers omitted from a shortened list are still covered; do not say only the named computers are allowed.
perm_sheet_on = On { $computers }

# Question on cards, in the list and in the system window when installing with no additional permission rows.
# “This” is the flow being installed. Keep it short and don't imply installation already happened.
permission_install = Install this?

# Same short question when a yes installs the flow and gives the access on the card, not installation alone.
permission_install_use = Install and allow this access?

# Question on the card and in the system check to retain one permission that is already there.
# “This” is the permission shown, not new access and not access beyond it.
permission_keep = Keep this permission?

# Question on the card and in the system check to grant the listed permissions.
# $count: number of permissions, e.g. 2. Unlike “Keep…”, they are being allowed, not merely retained.
permission_many = { $count ->
    [1] Allow this permission?
   *[other] Allow these { $count } permissions?
}

# Adds installation to the yes on the stated permissions. $count: number of permissions, e.g. 2, not number of flows.
permission_many_install = { $count ->
    [one] Install this and allow { $count } permission?
   *[other] Install this and allow { $count } permissions?
}

# Same scope as the list, but retain existing grants. $count: number retained, e.g. 2. Not “give more access”.
permission_many_keep = { $count ->
    [1] Keep this permission?
   *[other] Keep these { $count } permissions?
}

# Detail beside a permission that supersedes earlier grants if allowed.
# $count: number of earlier permissions it replaces, e.g. 2. Do not describe them as additional access that stays in force.
permission_replaces = { $count ->
    [one] Replaces an earlier permission
   *[other] Replaces { $count } earlier permissions
}

# Question on the card and in the system check to allow the single listed access, rather than keep existing grants or install a flow.
permission_use = Allow this access?

# Scope beside a signed choice limited to one computer or vault. $home: that computer, e.g. studio, or unnamed.
# This is where the grant counts, not which device can show the approval.
reach_only = { $home ->
    [unnamed] Only on the computer
   *[other] Only on { $home }
}

# Labels beside the exact resource an individual permission covers. The value comes separately from the facts (e.g. “Work”).
# These labels name the kind of resource, not an action it permits. The variants here run from Account through Website, including Repository.
resource_account = Account

resource_email = Email

resource_folder = Folder

resource_host = Host

resource_mail_domain = Mail domain

resource_repository = Repository

resource_target = Target

resource_website = Website

# Privacy note for using a saved secret. The computer adds the secret to the Fonso’s requests without disclosing its value.
secret_never_seen = The Fonso never sees the secret. The computer adds it to the Fonso’s requests.

# Destination label beside the allowed endpoints of a saved key. “Sent” refers to the secret when used, not this approval answer.
secret_sent_only = Sent only to

# Destination label beside sites where a saved login can be used. The computer signs in for the requester.
secret_signs_in = Signs in at

# Destination line for a saved sudo password. $home: the computer where sudo can use the password, e.g. studio, or unnamed.
secret_sudo_on = { $home ->
    [unnamed] Used by sudo on the computer
   *[other] Used by sudo on { $home }
}

# Same non-disclosure note for several saved secrets. “Them” are the secret values used in the Fonso’s requests.
secrets_never_seen = The Fonso never sees them. The computer adds them to the Fonso’s requests.

# Heading for a settings change when the computer hasn’t said that a file was changed already. A program can ask before it writes anything.
# $count: number of settings, e.g. 3.
settings_change = { $count ->
    [one] A change to a CortexKit setting
   *[other] Changes to { $count } CortexKit settings
}

# Question-area heading or list summary for a settings edit already written to files but not yet approved to apply.
# $count: number of changed settings, e.g. 3. In the list the app has only the generic singular summary.
settings_changed_in_files = { $count ->
    [one] A setting was changed in CortexKit’s files
   *[other] { $count } settings were changed in CortexKit’s files
}

# Below the settings-edit heading. “It” or “they” are the settings edited in the files.
# $count: number edited, e.g. 3, selects the wording. Do not say the edits are in use before approval.
settings_not_yet = { $count ->
    [one] It doesn’t count until you approve it.
   *[other] They don’t count until you approve them.
}

# Heading for a proposed settings change. $home: computer with the settings to approve, e.g. studio, or unnamed.
settings_on = { $home ->
    [unnamed] Settings on the computer
   *[other] Settings on { $home }
}

# Short stand-alone question/title in the system check for giving a yes to a settings change. Not a report that it was applied.
sign_settings_title = Approve this settings change

# Status after trying a yes that this device cannot sign. $device: device showing the card, e.g. iPhone.
signed_cannot = This can’t be approved on { WORDS($device, -this-device) }.

# Status when the request changed during signing. This answer was not sent, for either the old or the new version.
signed_changed = The request changed. Nothing was sent.

# Status when the reading of the approval device’s clock prevents signing.
# $device: e.g. iPhone. Ask to check its date and time, not the vault computer’s countdown.
signed_check_clock = Check the date and time on { WORDS($device, -this-device) }.

# Status when the deadline for delivering the signature passed. Distinct from an expired permission or expired request.
signed_delivery_over = The delivery deadline has passed.

# Status when the computer cannot verify a signature and did not apply the approval. “Nothing” refers to the requested changes.
signed_not_verified = The approval couldn’t be verified. Nothing was changed.

# Status when the time of the permission itself ran out. This is not the card’s deadline for answering.
signed_permission_over = This permission has expired.

# Status after a failed attempt to set up tap-only approval. $home: computer involved, e.g. studio, or unnamed.
# “This” is the tap setup; a retry still needs the identity check, and nothing was allowed.
signed_tap_not_set_up = { $home ->
    [unnamed] Couldn’t set this up on the computer. Try again.
   *[other] Couldn’t set this up on { $home }. Try again.
}

# Failure status when the vault could not be contacted before the deadline. In this case the app knows nothing was allowed.
signed_vault_away = The vault couldn’t be reached in time. Nothing was allowed.

# Failure status when the vault did not allow everything the flow needs. It was not installed; do not claim all access was granted.
signed_vault_not_all = The vault didn’t allow everything that this automation needs, so it wasn’t installed.

# Failure status when the vault refused to allow anything needed for the action. “This” is the requested access or installation.
signed_vault_refused = The vault didn’t allow this. Nothing changed.

# Status when the signature could not be made or accepted locally. This answer was not sent.
signed_wrong = The signature didn’t work. Nothing was sent.

# Labels beside what a permission is for (or an automation asks to use); each has its exact item beside it.
# The following labels are item kinds, not grant actions: Ability, Bot, Connection, Saved key, Package, Secret.
subject_ability = Ability

subject_bot = Bot

subject_connection = Connection

subject_credential = Saved key

subject_package = Package

subject_secret = Secret

# Beside one disabled switch when the computer left that request out of the possible yes. “This one” is that individual request.
thing_left_out = Left out. The computer won’t allow this one.

# Beside one disabled switch when that individual request has expired, not necessarily all requests on the card.
thing_over = The time for this one is over.

# Detail above the requester’s description. “It” is the proposed action, not the approval or permanent grant.
# $fonso: the Fonso making the claim, e.g. Juniper, or unnamed. This is not an independent conclusion by the app.
undo_no = { $fonso ->
    [unnamed] The Fonso says it can’t be undone
   *[other] { $fonso } says it can’t be undone
}

# Same detail when the requester does not know whether the action can be undone. $fonso: Juniper or unnamed.
undo_unknown = { $fonso ->
    [unnamed] The Fonso doesn’t know whether it can be undone
   *[other] { $fonso } doesn’t know whether it can be undone
}

# Same when the requester says it can be undone. $fonso: Juniper or unnamed; not an app guarantee of undo.
undo_yes = { $fonso ->
    [unnamed] The Fonso says it can be undone
   *[other] { $fonso } says it can be undone
}

# Note beside a permission subject or in place of its holder name if there is no readable name to check.
# “It” is the unnamed secret, resource, package, project or flow on that row. $device: approval device, e.g. iPhone.
unnamed_thing = It has no name that { WORDS($device, -this-device) } can check.

# Question on the card, in the list and in the system check. The computer would use the saved login, not reveal its password.
# $site: single supplied site, e.g. example.com; $login: quoted saved login label, e.g. “Harbour”.
wants_login = Sign in to { $site } with the saved login “{ $login }”?

# Same short question when the single supplied site is not plain text. $site: quoted, e.g. “localhost:8080 (dev)”; $login: “Harbour”.
wants_login_quoted_site = Sign in to “{ $site }” with the saved login “{ $login }”?

# Same short question with no single site to name. $login: quoted saved login label, e.g. “Harbour”. Do not pick a site from the list.
wants_login_several = Sign in with the saved login “{ $login }”?

# Title on the card, in the list and in the system check for using a secret. It says what is asked, not what already happened.
# $asker: named Fonso or worker, unknown Fonso/worker, a program on the computer, or an unspecified requester there (“Something”).
# $fonso: Juniper or unnamed; $home: asking computer, e.g. studio, or unnamed; $device: approval device, e.g. iPhone.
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

# Same title for several requested secrets. $count: number requested, e.g. 3; not how many are ticked.
# $asker, $fonso, $home and $device have the same meanings as in the one-secret title above.
wants_secrets = { $asker ->
    [worker] { $fonso ->
        [unnamed] { $count ->
            [one] One of a Fonso’s workers wants to use { $count } secret
           *[other] One of a Fonso’s workers wants to use { $count } secrets
        }
       *[other] { $count ->
            [one] One of { $fonso }’s workers wants to use { $count } secret
           *[other] One of { $fonso }’s workers wants to use { $count } secrets
        }
    }
   *[other] { $fonso ->
        [unnamed] { $count ->
            [one] A Fonso wants to use { $count } secret
           *[other] A Fonso wants to use { $count } secrets
        }
       *[other] { $count ->
            [one] { $fonso } wants to use { $count } secret
           *[other] { $fonso } wants to use { $count } secrets
        }
    }
    [unknown_worker] { $count ->
        [one] A worker wants to use { $count } secret
       *[other] A worker wants to use { $count } secrets
    }
    [unknown_fonso] { $count ->
        [one] A Fonso { WORDS($device, -this-device) } doesn’t know wants to use { $count } secret
       *[other] A Fonso { WORDS($device, -this-device) } doesn’t know wants to use { $count } secrets
    }
    [program_on_home] { $home ->
        [unnamed] { $count ->
            [one] A program on the computer wants to use { $count } secret
           *[other] A program on the computer wants to use { $count } secrets
        }
       *[other] { $count ->
            [one] A program on { $home } wants to use { $count } secret
           *[other] A program on { $home } wants to use { $count } secrets
        }
    }
    [something_on_home] { $home ->
        [unnamed] { $count ->
            [one] Something on the computer wants to use { $count } secret
           *[other] Something on the computer wants to use { $count } secrets
        }
       *[other] { $count ->
            [one] Something on { $home } wants to use { $count } secret
           *[other] Something on { $home } wants to use { $count } secrets
        }
    }
}

# Same short title for an SSH login rather than general secret use. $host: quoted destination host, e.g. “build.example.com”.
# $asker, $fonso, $home and $device are the same requester and device values as above; the destination may be another computer.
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

# Title for one local program that gets a saved password. $program is the basename (e.g. restic), not the path.
# $home is the paired computer it runs on; $asker, $fonso and $device are the same as in wants_secret.
wants_program = { $home ->
    [unnamed] This request’s computer isn’t known here
   *[other] { $asker ->
        [worker] { $fonso ->
            [unnamed] One of a Fonso’s workers wants to run { $program } on { $home }
           *[other] One of { $fonso }’s workers wants to run { $program } on { $home }
        }
        [unknown_worker] A worker wants to run { $program } on { $home }
        [unknown_fonso] A Fonso { WORDS($device, -this-device) } doesn’t know wants to run { $program } on { $home }
        [program_on_home] A program on { $home } wants to run { $program }
       *[other] { $fonso ->
            [unnamed] A Fonso wants to run { $program } on { $home }
           *[other] { $fonso } wants to run { $program } on { $home }
        }
    }
}

# $password is the quoted name of the saved password, never its value. $program is the same basename as in wants_program.
program_gets_password = { $program } gets the password named “{ $password }”. CortexKit can’t check what { $program } does with it.

# Labels beside the unchanged local program details. Use program_no_arguments only if there are zero arguments.
program_path = Program
program_file = Actual program file
program_arguments = Arguments
program_no_arguments = Arguments: none
program_computer = Computer

# Same short title for a command run as the administrator, not just an ordinary login.
# $asker, $fonso, $home and $device have the same meanings as in the one-secret title above.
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

# Use for a named non-administrator account. $user: quoted account name, e.g. “build”.
# $asker, $fonso, $home and $device have the same meanings as in the one-secret title above.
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

# Button that starts the system identity check before sending. The answer has not been sent on the first tap.
# $action: use new settings, approve, allow some, both, all, once or allow. $check_by: e.g. Face ID or then_verify when unknown.
# With icon, the app draws the sign of its check beside these words, such as a fingerprint, so they say only what the button does.
# $selected and $total: chosen and offered items, e.g. 2 of 5; show them only in the matching count forms.
confirm_action = { $action ->
    [use_new] { $check_by ->
        [icon] Use the new settings
        [then_verify] Use the new settings, then verify it’s you
       *[other] Use the new settings with { WORDS($check_by, -check-method) }
    }
    [approve] { $check_by ->
        [icon] Approve
        [then_verify] Approve, then verify it’s you
       *[other] Approve with { WORDS($check_by, -check-method) }
    }
    [allow_some] { $check_by ->
        [icon] Allow { NUMBER($selected) } of { NUMBER($total) }
        [then_verify] Allow { NUMBER($selected) } of { NUMBER($total) }, then verify it’s you
       *[other] Allow { $selected } of { $total } with { WORDS($check_by, -check-method) }
    }
    [allow_both] { $check_by ->
        [icon] Allow both
        [then_verify] Allow both, then verify it’s you
       *[other] Allow both with { WORDS($check_by, -check-method) }
    }
    [allow_all] { $check_by ->
        [icon] { $total ->
            [1] Allow
           *[other] Allow all { $total }
        }
        [then_verify] { $total ->
            [1] Allow, then verify it’s you
           *[other] Allow all { $total }, then verify it’s you
        }
       *[other] { $total ->
            [1] Allow with { WORDS($check_by, -check-method) }
           *[other] Allow all { $total } with { WORDS($check_by, -check-method) }
        }
    }
    [allow_once] { $check_by ->
        [icon] Allow once
        [then_verify] Allow once, then verify it’s you
       *[other] Allow once with { WORDS($check_by, -check-method) }
    }
   *[allow] { $check_by ->
        [icon] Allow
        [then_verify] Allow, then verify it’s you
       *[other] Allow with { WORDS($check_by, -check-method) }
    }
}

# First value in the system signature prompt before the duration and scope, e.g. “Juniper · Once · on studio”.
# $asker: Fonso/worker, unknown Fonso/worker, or program on the asking computer; don't invent a name.
# $fonso: Juniper or unnamed; $home: asking computer, e.g. studio, or unnamed; $device: approval device, e.g. iPhone.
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
