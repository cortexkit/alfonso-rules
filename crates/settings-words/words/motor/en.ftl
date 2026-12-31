# The settings of Remote Builds: large programs are built and tested on another machine. A “job” is one such run.
# Names of settings, their choices and what a safety level means for them. Each stands in a narrow row, so keep it short.

# Whether programs on this computer may start jobs on the build server without going through a Fonso.
admit_direct_exec = Direct runs from local programs

# Git leaves some files out, such as those with passwords. Whether a job may take such a file along if it was named.
allow_named_ignored_files = Named Git-ignored files

# A protection: a job can’t simply be cancelled from another copy of the project than the one that it was started from.
cancel_other_checkout_requires_force = Check the checkout before cancelling a job

# A program can start a job directly and say how long it may take at most. It can’t ask for more than this.
direct_exec_max_timeout_secs = Longest time limit for a direct run (seconds)

# The name until Remote Builds 0.1.2. Remove it when nobody has that version any more.
direct_exec_max_timeout_secs---older = Longest direct-run timeout (seconds)

# When internet access is allowed, give it to Linux jobs even when they do not request it. Turn this off to require an explicit request.
linux_jobs_online_by_default = Linux jobs online by default

# Beside the safety levels balanced and open: what the level means for “Linux jobs online by default”.
linux_jobs_online_by_default---safety-balanced = Linux build jobs can reach the internet

# Beside the safety levels careful and locked: what the level means for “Linux jobs online by default”.
linux_jobs_online_by_default---safety-careful = Linux build jobs reach the internet only when they ask

# Whether a job may say how much RAM it needs. Otherwise each job gets the usual amount.
memory_sizes = Let jobs choose their RAM size

# The name until Remote Builds 0.1.2. Remove it when nobody has that version any more.
memory_sizes---older = Job memory sizes

# Allow Linux jobs to connect to the internet. Turn this off to block access even when a job requests it. A job with access can send anything it can read to the internet.
network_routing = Internet access for Linux jobs

# Beside the safety levels balanced, careful, locked and open: what the level means for “Internet access for Linux jobs”.
network_routing---safety-balanced = Linux build jobs may ask for internet access

# Absolute paths to folders that hold short-lived task worktrees. A remote copy of a checkout under one of these folders is removed sooner when idle.
worktree_roots = Task worktree folders
