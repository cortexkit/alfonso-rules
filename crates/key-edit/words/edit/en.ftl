# Labels on the saved key card and its edit page. “Replace” changes only the value, not the websites.
edit = Edit…
websites = Websites
key = Key
add = Add a website…
remove = Remove
cancel = Cancel
save_websites = Save websites
replace = Replace…
replace_key = Replace key
saved = Saved
never_shown = It’s never shown.
current_websites = Saved websites now
# These titles may name the saved key. $name is a name chosen by the person, not a website or a value.
edit_named = Edit { $name }
edit_unnamed = Edit key
new_key = New key
new_password = New password
new_key_for = New key for { $name }
new_password_for = New password for { $name }
# The new value replaces the old one; $name is the computer's display name, supplied by the app.
goes_everywhere = It takes the place of the old one on all your computers.
goes_here = It takes the place of the old one on that computer.
goes_named = It takes the place of the old one on { $name }.
# Websites added or removed by the current draft. A Fonso is a person, not software referred to as “it”.
sites_added = Fonsos ask before they use the key on a new website.
sites_removed = Fonsos can’t use the key there any more.
sites_removed_shared = Fonsos can’t use the key there any more. Other computers stop when they receive this change.
question_too_long = Add fewer websites at once.
# Field errors, shown right under the address or value the person entered.
website_empty = Enter a website.
address_space = Remove spaces and line breaks from the address.
address_https = Use an HTTPS address.
address_user = Leave the user name out of the address.
address_question = Remove the question mark and everything after it.
address_fragment = Remove the # and everything after it.
address_form = Check the website address.
address_long = This address is too long.
address_star = Check where you used the asterisk.
address_public = An asterisk can’t cover websites anyone can register.
address_port = Check the port number.
address_login_port = Leave the port out of this sign-in’s address.
address_use_name = Use the website name instead of its IP address.
address_number = Check the IP address.
address_number_refused = This IP address can’t be used.
address_twice = This website is already listed.
value_long = The new value is too long.
# The old copy on another computer. $computer, $first and $second name computers, or stand for an unnamed computer.
another_computer = another computer
another_computer_start = Another computer
awaits = Changing… Waiting for { $computer }.
behind_one = { $computer } still has the old one.
behind_two = { $first } and { $second } still have the old one.
behind_many = { NUMBER($count) } computers still have the old one.
# The permission no longer covers everything this key can do. $sites is a list of addresses.
only_on = Only on { $sites }
no_coverage = On no website any more
# A missing answer is not proof of failure or success. A changed notice is only for a known change.
changed = This key was changed. Check it before you save.
websites_stay = Your website edits are still in the fields.
value_stays = Your new value is still in the field.
missing = This key doesn’t exist any more.
not_reached = The request didn’t reach the vault.
unclear = It isn’t clear whether this was saved. Check it before you try again.
left_unclear = It isn’t clear whether this was saved before you left.
# These refusals prove no change on this attempt. More vault reasons come from the shared cause words.
refused = The { -credential-vault } couldn’t save this. Nothing was changed. You can try again.
last_website = A key needs at least one website.
limits = The vault couldn’t save this many websites or such a long address.
multi_host_off = This vault doesn’t allow a key on multiple websites.
basic_off = This vault doesn’t allow Basic sign-in for this change.
ports_off = This vault can’t save a key for that port or IP address.
home_elsewhere = Change this key on the computer that keeps it.
home_incomplete = { $computer ->
        [unnamed] That computer isn’t ready to change saved keys.
       *[other] { $computer } isn’t ready to change saved keys.
    }
update_phone = Update Alfonso on this phone before trying again.
not_paired = This phone isn’t paired with the computer any more.
pairing_unavailable = The vault couldn’t check this phone’s pairing.
not_attested = This version of Alfonso can’t change keys from a phone.
sync_off = { $computer ->
        [unnamed] That computer can’t share changes to saved keys right now.
       *[other] { $computer } can’t share changes to saved keys right now.
    }
no_connection = No connection.
read_only = This phone can’t change keys in this vault.
different_versions = Choose which copy to keep before changing this key.

# These permissions and automations will use the replacement value. “At least” excludes any counts on other computers.
# For the combined lines, $count is permissions and $other_count is automations.
keeps_permissions = { $count ->
        [one] { NUMBER($count) } permission stays and uses the new key.
       *[other] { NUMBER($count) } permissions stay and use the new key.
    }
keeps_automations = { $count ->
        [one] { NUMBER($count) } automation stays and uses the new key.
       *[other] { NUMBER($count) } automations stay and use the new key.
    }
keeps_both = { $count ->
        [one] { NUMBER($count) } permission
       *[other] { NUMBER($count) } permissions
    } and { $other_count ->
        [one] { NUMBER($other_count) } automation
       *[other] { NUMBER($other_count) } automations
    } stay and use the new key.
keeps_at_least_permissions = { $count ->
        [one] At least { NUMBER($count) } permission stays and uses the new key.
       *[other] At least { NUMBER($count) } permissions stay and use the new key.
    }
keeps_at_least_automations = { $count ->
        [one] At least { NUMBER($count) } automation stays and uses the new key.
       *[other] At least { NUMBER($count) } automations stay and use the new key.
    }
keeps_at_least_both = At least { $count ->
        [one] { NUMBER($count) } permission
       *[other] { NUMBER($count) } permissions
    } and { $other_count ->
        [one] { NUMBER($other_count) } automation
       *[other] { NUMBER($other_count) } automations
    } stay and use the new key.
