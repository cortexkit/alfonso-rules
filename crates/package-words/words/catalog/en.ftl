quoted = “{ $text }”

beside = { $left } · { $right }

comma = { $left }, { $right }

cat_a_fonso = A Fonso

cat_a_fonso_inside = a Fonso

cat_a_package = A package

cat_a_project = A project

cat_action_tools = Action tools

cat_another_service = another service

cat_came_by_itself = Updated automatically on { DAY($date) }

cat_can_label = What it can do

# Read aloud for the seal. The registry has certified this version, and a name alone never gets this sentence.
cat_certified = Verified first-party version

cat_changes_label = Changes

cat_check_incomplete = The last check for updates didn’t look at every package.

cat_check_invalid = The update list from a package source couldn’t be verified.

cat_check_no_registry = A publisher has no package source set up.

cat_check_other = A package source couldn’t be read.

cat_check_toomany = A package source has more versions than the computer can look through.

cat_check_unreachable = A package source couldn’t be reached.

cat_checking = Checking…

cat_checksum = Checksum

cat_chosen_unknown = It isn’t known which version is chosen

cat_computer_by_key = Computer · Key { $key }

# It has only just been asked. “Doesn’t answer” would be too early.
cat_computer_not_yet = { $computer ->
    [unnamed] The computer hasn’t answered yet.
   *[other] { $computer } hasn’t answered yet.
}

cat_computer_partial = Computer results are partial.

cat_computer_refused = { $computer ->
    [unnamed] The computer doesn’t tell { WORDS($device, -this-device) } what is installed.
   *[other] { $computer } doesn’t tell { WORDS($device, -this-device) } what is installed.
}

cat_computer_silent = { $computer ->
    [unnamed] The computer doesn’t answer.
   *[other] { $computer } doesn’t answer.
}

cat_computer_silent_at = { $computer ->
    [unnamed] The computer doesn’t answer. Showing what was there at { $time }.
   *[other] { $computer } doesn’t answer. Showing what was there at { $time }.
}

cat_computer_stale = Showing earlier results from some computers.

cat_earlier_results = Showing earlier computer results.

cat_filter_abilities = Abilities

cat_filter_all = All

cat_filter_flows = Automations

cat_filter_memory_packs = Memory packs

cat_filter_personas = Personas

cat_filter_plugins = Plugins

cat_filter_skills = Skills

cat_here_label = Here

cat_how_by_itself = Eligible for automatic updates

cat_kind_ability = Ability

cat_kind_flow = Automation

cat_kind_memory_pack = Memory pack

cat_kind_package = Package

cat_kind_persona = Persona

cat_kind_plugin = Plugin

cat_kind_skill = Skill

cat_label_publisher = Publisher

cat_latest_version = Latest version

cat_no_button_no_answer = No computer answers right now.

cat_no_button_no_computer = Add a computer to install packages.

cat_no_button_not_listed = This package isn’t in the catalog anymore.

cat_no_button_not_phone = Update CortexKit on your computer to install from { WORDS($device, -this-device) }.

cat_no_button_not_understood = Update Alfonso to install this here.

cat_no_button_old = This package can be installed once the catalog has been read again.

cat_no_button_unclear = The computer’s answer is incomplete, so nothing can be installed from here now.

cat_no_match = Nothing in the catalog matches “{ $query }”.

# A link from the catalog’s website led here, and the whole catalog was read. $name: the exact name in the link, such as @cortexkit/plugin-notion. It never gets an ending.
cat_not_found = There’s no “{ $name }” in the catalog.

cat_no_packages = No packages to show.

# Only when every computer has said who uses it. Otherwise it’s “Use unknown”.
cat_not_in_use = Installed · Not in use

cat_not_installed = Not installed

cat_not_selected = Not selected

cat_on_computers = On your computers

cat_only_dependency = Only here because other packages need it

cat_package_unavailable = Package details are unavailable.

cat_personal_on = { $computer ->
    [unnamed] Personal use on the computer
   *[other] Personal use on { $computer }
}

cat_personal_unknown = Personal use on a computer

cat_platform_other = Other

cat_public_partial = Catalog results are partial.

cat_public_reading = Reading the catalog…

cat_public_stale = The catalog couldn’t be refreshed. Showing earlier results.

cat_public_unreachable = The catalog can’t be reached right now.

# What the package says about itself is only its publisher’s word. Never say that it’s safe or that somebody has checked it.
cat_publisher_warning = Not from CortexKit. { $publisher } published this package and wrote what it says about itself. CortexKit hasn’t reviewed it.

cat_read_tools = Read tools

cat_reads_label = Reads

cat_reason_access = New access needs your yes

cat_reason_choices = Choices required

cat_reason_connection = New connection required

cat_reason_incomplete = Review incomplete

cat_reason_major = Major version change

cat_reason_person = Needs a person

cat_reason_publisher = Publisher approval required

cat_reason_removes = Removes a package

cat_reason_too_new = Can update automatically after { $time }

cat_reason_tried = Already tried

cat_removal_pending = Removal pending

cat_remove_ability = Remove this ability in Alfonso on a computer.

cat_remove_on_computer = Remove it in Alfonso on a computer.

cat_remove_persona = To remove this persona, first move { $people } to another persona in Alfonso on a computer.

cat_repository = Repository

cat_review_install = Review installation…

cat_review_on = { $computer ->
    [unnamed] Review on the computer…
   *[other] Review on { $computer }…
}

cat_review_update = Review update…

cat_role = Role

cat_role_base = Base memory

cat_role_fonsos = For Fonsos

cat_role_other = Its role isn’t known to this app.

cat_role_project = For projects

cat_row_changes = Changes { NUMBER($count) }

cat_row_reads = Reads { NUMBER($count) }

cat_search = Search the catalog

cat_section_find = Find a plugin

cat_section_in_use = In use

cat_selected = Selected

cat_selected_versions = Selected: { $version }

cat_selection_unknown = Selection not reported

cat_show_all = Show all { NUMBER($count) }

cat_state_needs_approval = Needs approval

cat_state_not_available = Not available

cat_state_not_ready = Not ready yet

cat_state_offline = Offline

cat_state_ready = Ready to use

cat_state_unknown = Status unknown

cat_switch_access = CortexKit updates can add access. Other publishers’ updates need prior approval on that computer and can’t add access.

cat_switch_checking = Checking the setting…

cat_switch_elsewhere = Not changed. Another device changed this setting first.

cat_switch_not_changed = Not changed.

cat_switch_not_ready = Not changed. The computers aren’t connected to each other yet. Try again in a moment.

cat_switch_not_verified = Not changed. Verifying it’s you didn’t complete.

cat_switch_scope = Applies to all computers. Updates can install 24 hours after publication.

cat_switch_title = Automatic package updates

cat_switch_unavailable = Setting unavailable

cat_switch_unconfirmed = Couldn’t confirm the change.

cat_there_at = Showing what was there at { $time }

cat_title = Catalog

cat_tools_from_server = Tools come from its server

cat_tools_later = Actions are listed when you connect.

cat_topic_ai_models = AI models

cat_topic_browser = Browser and desktop

cat_topic_calendar = Calendar

cat_topic_code = Code

cat_topic_communication = Messages and email

cat_topic_data = Data

cat_topic_design = Design

cat_topic_documents = Documents and files

cat_topic_finance = Money

cat_topic_infrastructure = Servers and cloud

cat_topic_lifestyle = Everyday life

cat_topic_media = Photos, video and music

cat_topic_meetings = Meetings

cat_topic_observability = Monitoring

# Also for a category that this version doesn’t know. A category only helps to find a plugin and says nothing about its access.
cat_topic_other = Other

cat_topic_sales = Sales and marketing

cat_topic_search = Search and research

cat_topic_tasks = Tasks and projects

cat_trouble_chosen = The choice there changed meanwhile. The next try is about the new choice.

cat_trouble_other = This package isn’t ready there yet. The computer tries again by itself.

# $package: a title with its quotation marks, or the exact name of a package. A version and the publisher can stand behind it. It can be another package than that of the page, so never say “this package”.
cat_trouble_other_package = { $package } isn’t ready there yet. The computer tries again by itself.

cat_trouble_publisher = The publisher isn’t approved there yet.

cat_trouble_refused = { $service } didn’t accept this package. It tries again by itself.

# $package: as in cat_trouble_other_package. $service doesn’t take it for now.
cat_trouble_refused_package = { $service } didn’t accept { $package }. The computer tries again by itself.

cat_trouble_refused_unknown = A service didn’t accept this package. It tries again by itself.

# The same where nobody has said which service it is.
cat_trouble_refused_unknown_package = A service didn’t accept { $package }. The computer tries again by itself.

cat_trouble_registry = The package source didn’t answer in time. It tries again by itself.

cat_trouble_silent = { $service } didn’t answer about this package. It tries again by itself.

# $package: as in cat_trouble_other_package. $service was asked about it and said nothing. Nobody knows whether it takes the package.
cat_trouble_silent_package = { $service } didn’t answer about { $package }. The computer tries again by itself.

cat_trouble_silent_unknown = A service didn’t answer about this package. It tries again by itself.

# The same where nobody has said which service it is.
cat_trouble_silent_unknown_package = A service didn’t answer about { $package }. The computer tries again by itself.

cat_trouble_unclear = { $service } gave an answer that couldn’t be used. It tries again by itself.

# $package: as in cat_trouble_other_package. $service did answer, and the computer can’t read the answer. Don’t say that anything is wrong with the package.
cat_trouble_unclear_package = { $service } gave an answer about { $package } that couldn’t be used. The computer tries again by itself.

cat_trouble_unclear_unknown = A service gave an answer that couldn’t be used. It tries again by itself.

# The same where nobody has said which service it is.
cat_trouble_unclear_unknown_package = A service gave an answer about { $package } that couldn’t be used. The computer tries again by itself.

cat_turn_on_for = Turn on for a Fonso…

cat_turn_on_title = Turn on for a Fonso

cat_update_available = Update available

cat_update_unknown = It isn’t known whether there’s a newer version

cat_update_version = Update available · { $version }

cat_use_unknown = Use unknown

# Not every computer has said who uses it, so there can be more.
cat_used_at_least = Used by at least { $fonso }

cat_used_at_least_fonsos = { $count ->
    [one] Used by at least { NUMBER($count) } Fonso
   *[other] Used by at least { NUMBER($count) } Fonsos
}

cat_used_at_least_fonsos_and_projects = { $projects ->
    [one] Used by at least { NUMBER($fonsos) } Fonsos and { NUMBER($projects) } project
   *[other] Used by at least { NUMBER($fonsos) } Fonsos and { NUMBER($projects) } projects
}

cat_used_at_least_name_and_projects = { $count ->
    [one] Used by at least { $fonso } and { NUMBER($count) } project
   *[other] Used by at least { $fonso } and { NUMBER($count) } projects
}

cat_used_at_least_one_fonso_and_projects = { $count ->
    [one] Used by at least 1 Fonso and { NUMBER($count) } project
   *[other] Used by at least 1 Fonso and { NUMBER($count) } projects
}

cat_used_at_least_projects = { $count ->
    [one] Used by at least { NUMBER($count) } project
   *[other] Used by at least { NUMBER($count) } projects
}

cat_used_by = Used by { $fonso }

cat_used_by_fonsos = { $count ->
    [one] Used by { NUMBER($count) } Fonso
   *[other] Used by { NUMBER($count) } Fonsos
}

cat_used_by_fonsos_and_projects = { $projects ->
    [one] Used by { NUMBER($fonsos) } Fonsos and { NUMBER($projects) } project
   *[other] Used by { NUMBER($fonsos) } Fonsos and { NUMBER($projects) } projects
}

cat_used_by_name_and_projects = { $count ->
    [one] Used by { $fonso } and { NUMBER($count) } project
   *[other] Used by { $fonso } and { NUMBER($count) } projects
}

cat_used_by_one_fonso_and_projects = { $count ->
    [one] Used by 1 Fonso and { NUMBER($count) } project
   *[other] Used by 1 Fonso and { NUMBER($count) } projects
}

cat_used_by_projects = { $count ->
    [one] Used by { NUMBER($count) } project
   *[other] Used by { NUMBER($count) } projects
}

cat_version_label = Version { $version }

cat_version_published = { $version }, published { DAY($date) }

cat_waiting_for_services = Waiting for { $services }

cat_works_on = Works on
