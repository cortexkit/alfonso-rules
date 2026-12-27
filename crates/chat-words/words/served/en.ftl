### Summary phrases from other parts of CortexKit. A title in a folded stretch may name several calls.
### A thing in the running line comes from the service record and is not translated.
### The historical Automation wording is only used for English in older chats.

# From Agent Foundational Toolkit: Checked the status of a background shell command.
# $count: how many matching calls or distinct things were counted, not a row number.
check_command_did = { $count ->
    [one] Checked on { $count } command
    *[other] Checked on { $count } commands
}
# While a matching call runs. $thing: the service’s display name for what it works on, if known.
check_command_now = { $thing ->
    [missing] Checking on a command
    *[other] Checking on { $thing }
}

# From Agent Foundational Toolkit: Listed a folder’s contents. While running, the service says that it is reading.
# $count: how many matching calls or distinct things were counted, not a row number.
list_folder_did = { $count ->
    [one] Listed { $count } folder
    *[other] Listed { $count } folders
}
# While a matching call runs. $thing: the service’s display name for what it works on, if known.
list_folder_now = { $thing ->
    [missing] Reading
    *[other] Reading { $thing }
}

# From Agent Foundational Toolkit: Read a file.
# $count: how many matching calls or distinct things were counted, not a row number.
read_file_did = { $count ->
    [one] Read { $count } file
    *[other] Read { $count } files
}
# While a matching call runs. $thing: the service’s display name for what it works on, if known.
read_file_now = { $thing ->
    [missing] Reading
    *[other] Reading { $thing }
}

# From Agent Foundational Toolkit: Read an issue from a code-hosting service.
# $count: how many matching calls or distinct things were counted, not a row number.
read_issue_did = { $count ->
    [one] Read { $count } issue
    *[other] Read { $count } issues
}
# While a matching call runs. $thing: the service’s display name for what it works on, if known.
read_issue_now = { $thing ->
    [missing] Reading
    *[other] Reading { $thing }
}

# From Agent Foundational Toolkit: Read a pull request from a code-hosting service.
# $count: how many matching calls or distinct things were counted, not a row number.
read_pull_request_did = { $count ->
    [one] Read { $count } pull request
    *[other] Read { $count } pull requests
}
# While a matching call runs. $thing: the service’s display name for what it works on, if known.
read_pull_request_now = { $thing ->
    [missing] Reading
    *[other] Reading { $thing }
}

# From Agent Foundational Toolkit: Searched; the service names neither a file nor a kind of target.
# $count: how many matching calls or distinct things were counted, not a row number.
search_did = { $count ->
    [one] Searched
    *[other] Searched { $count } times
}
# While a matching call runs. $thing: the service’s display name for what it works on, if known.
search_now = { $thing ->
    [missing] Searching
    *[other] Searching { $thing }
}

# From Agent Foundational Toolkit: Stopped a background shell command.
# $count: how many matching calls or distinct things were counted, not a row number.
stop_command_did = { $count ->
    [one] Stopped { $count } command
    *[other] Stopped { $count } commands
}
# While a matching call runs. $thing: the service’s display name for what it works on, if known.
stop_command_now = { $thing ->
    [missing] Stopping
    *[other] Stopping { $thing }
}

# From Agent Foundational Toolkit: Tried to read a file; do not imply it succeeded.
# $count: how many matching calls or distinct things were counted, not a row number.
try_read_file_did = { $count ->
    [one] Tried to read { $count } file
    *[other] Tried to read { $count } files
}
# While a matching call runs. $thing: the service’s display name for what it works on, if known.
try_read_file_now = { $thing ->
    [missing] Reading
    *[other] Reading { $thing }
}

# From Agent Foundational Toolkit: Tried to stop a background shell command; do not imply it succeeded.
# $count: how many matching calls or distinct things were counted, not a row number.
try_stop_command_did = { $count ->
    [one] Tried to stop { $count } command
    *[other] Tried to stop { $count } commands
}
# While a matching call runs. $thing: the service’s display name for what it works on, if known.
try_stop_command_now = { $thing ->
    [missing] Stopping
    *[other] Stopping { $thing }
}

# From Agent Foundational Toolkit: Waited for a background shell command.
# $count: how many matching calls or distinct things were counted, not a row number.
wait_command_did = { $count ->
    [one] Waited for { $count } command
    *[other] Waited for { $count } commands
}
# While a matching call runs. $thing: the service’s display name for what it works on, if known.
wait_command_now = { $thing ->
    [missing] Waiting for a command
    *[other] Waiting for { $thing }
}

# From Automations: Changed an automation.
# $count: how many matching calls or distinct things were counted, not a row number.
change_automation_did = { $count ->
    [one] { $spelling ->
        [historical] Changed { $count } flow
       *[current] Changed { $count } automation
    }
    *[other] { $spelling ->
        [historical] Changed { $count } flows
       *[current] Changed { $count } automations
    }
}
# While a matching call runs. $thing: the service’s display name for what it works on, if known.
change_automation_now = { $thing ->
    [missing] Changing
    *[other] Changing { $thing }
}

# From Automations: Listed automations.
# $count: how many matching calls or distinct things were counted, not a row number.
check_automation_did = { $count ->
    [one] { $spelling ->
        [historical] Checked flows
       *[current] Checked automations
    }
    *[other] { $spelling ->
        [historical] Checked flows { $count } times
       *[current] Checked automations { $count } times
    }
}
# While a matching call runs. $thing: the service’s display name for what it works on, if known.
check_automation_now = { $thing ->
    [missing] { $spelling ->
        [historical] Checking flows
       *[current] Checking automations
    }
    *[other] { $spelling ->
        [historical] Checking flows { $thing }
       *[current] Checking automations { $thing }
    }
}

# From Automations: Previewed what an automation would do.
# $count: how many matching calls or distinct things were counted, not a row number.
preview_automation_did = { $count ->
    [one] { $spelling ->
        [historical] Previewed { $count } flow
       *[current] Previewed { $count } automation
    }
    *[other] { $spelling ->
        [historical] Previewed { $count } flows
       *[current] Previewed { $count } automations
    }
}
# While a matching call runs. $thing: the service’s display name for what it works on, if known.
preview_automation_now = { $thing ->
    [missing] Previewing
    *[other] Previewing { $thing }
}

# From Automations: Ran a program that can call other tools.
# $count: how many matching calls or distinct things were counted, not a row number.
run_program_did = { $count ->
    [one] Ran { $count } program
    *[other] Ran { $count } programs
}
# While a matching call runs. $thing: the service’s display name for what it works on, if known.
run_program_now = { $thing ->
    [missing] Running
    *[other] Running { $thing }
}

# From Automations: Read the next part of a program result.
# $count: how many matching calls or distinct things were counted, not a row number.
read_result_did = { $count ->
    [one] Read { $count } result part
    *[other] Read { $count } result parts
}
# While a matching call runs. $thing: the service’s display name for what it works on, if known.
read_result_now = { $thing ->
    [missing] Reading
    *[other] Reading { $thing }
}

# From Service Connections: Searched code through a connected service.
# $count: how many matching calls or distinct things were counted, not a row number.
search_code_did = { $count ->
    [one] Searched code
    *[other] Searched code { $count } times
}
# While a matching call runs. $thing: the service’s display name for what it works on, if known.
search_code_now = { $thing ->
    [missing] Searching code
    *[other] Searching code { $thing }
}

# From Service Connections: Searched the web through a connected service.
# $count: how many matching calls or distinct things were counted, not a row number.
search_web_did = { $count ->
    [one] Searched the web
    *[other] Searched the web { $count } times
}
# While a matching call runs. $thing: the service’s display name for what it works on, if known.
search_web_now = { $thing ->
    [missing] Searching the web
    *[other] Searching the web { $thing }
}
