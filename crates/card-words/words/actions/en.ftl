# What a Fonso may do on GitHub, or with a saved secret. A person reads such a line on a card before they sign it, in the list of what is allowed,
# and in the history. The English is a part of what they sign, so it stands here exactly as it is signed, and it never changes.
#
# Each line is the name of something that may be done. It stands below or behind “Read”, “Change” or “Send” (“Can read”, “Can change”, “Can send” in the
# history), and the first words of each note say which. So write the action itself, as in “Einen Kommentar schreiben” or “Yorum göndermek”. In Turkish
# never end it in “-me” or “-ma”, which can also mean that it must not be done. Never let it sound smaller or more harmless than the English does.
#
# Keep the words that people know from GitHub’s own pages in your language. “Repository” is where a project’s files and their history are kept. “The bot”
# is the account with which a Fonso appears on GitHub. A repository can be open to everybody, so what is sent there can be read by the whole world.

# Below “Send”. Closes an issue or a pull request, sometimes with a comment. Everybody who can see the repository sees it, and that the bot did it. It
# can be reopened.
close = Close an issue or pull request

# Below “Send”. Writes a new comment below an issue or a pull request, in the name of the bot. Everybody who can see the repository can read it, and
# those who follow the issue are notified.
comment = Post a comment

# Below “Change”. Deletes, for good, a comment below an issue or a pull request that does harm, such as spam or a dangerous link, and that a stranger
# wrote: somebody who has no rights in the repository. Say whose comment it is and that it does harm. “Discussion” is the conversation below an issue
# or a pull request, not a chat with a Fonso.
comment_delete = Delete a harmful discussion comment from a stranger

# Below “Send”. Changes the text of a comment that is already there. Everybody who can see the repository reads the new text. It doesn’t say whose
# comment, so don’t say “its own”.
comment_edit = Edit a comment

# Below “Send”. Changes the text of the last comment that the bot itself wrote there. The bot is the account on GitHub with which a Fonso writes.
comment_edit_last = Edit the bot’s last comment

# Below “Read”. Reads how much space the caches take up. GitHub Actions is the part of GitHub that runs tests and other programs for a repository, and
# a cache is what it keeps to be faster the next time.
github_actions_cache_usage = Read Actions cache usage

# Below “Read”. Reads which caches GitHub Actions keeps for the repository.
github_actions_caches_list = List Actions caches

# Below “Read”. Reads one job: what it’s called and how it ended. A run of GitHub Actions is made of jobs, such as “tests on Windows”.
github_actions_job_get = Read an Actions job

# Below “Read”. Reads everything that a job has written while it ran.
github_actions_job_log = Read an Actions job log

# Below “Send”. Lets one job of a run that is over run again. Everybody who can see the repository sees the new result.
github_actions_job_rerun = Repeat one job of a test run

# Below “Read”. Reads which files a run has made and kept, such as a finished program. GitHub calls them artifacts. They aren’t what a Fonso makes,
# which has the same name in the apps.
github_actions_run_artifacts = List artifacts from an Actions run

# Below “Read”. Reads which jobs belong to one attempt. A run that was repeated has several attempts.
github_actions_run_attempt_jobs = List jobs in an Actions run attempt

# Below “Send”. Cancels a run that isn’t over yet, so its result never comes. Everybody who can see the repository sees that it was canceled. Such a
# run is mostly for tests, but it can also publish something.
github_actions_run_cancel = Cancel a test run

# Below “Send”. Stops a run at once, also one that doesn’t react to being canceled. What it does at its end, such as cleaning up, may not happen. It
# has to sound stronger than canceling.
github_actions_run_force_cancel = Force a test run to stop

# Below “Read”. Reads one run: what started it, how far it is and how it ended. GitHub Actions runs tests and other programs for a repository.
github_actions_run_get = Read an Actions run

# Below “Read”. Reads which jobs a run has and how each one ended.
github_actions_run_jobs = List jobs in an Actions run

# Below “Send”. Lets a whole run that is over run again. Everybody who can see the repository sees the new result.
github_actions_run_rerun = Repeat a test run

# Below “Send”. Lets only those jobs of a run run again that have failed.
github_actions_run_rerun_failed = Repeat the failed jobs of a test run

# Below “Read”. Reads which runs there were in the repository.
github_actions_runs_list = List Actions runs

# Below “Send”. Starts a workflow: a list of steps that somebody has written for this repository. It can do whatever is in that list, also publish a
# new version for everybody. So never say that it’s only a test.
github_actions_workflow_dispatch = Start a workflow

# Below “Read”. Reads one workflow: its name and whether it’s switched on. A workflow is a list of steps for GitHub Actions.
github_actions_workflow_get = Read an Actions workflow

# Below “Read”. Reads when a workflow has run and how that ended.
github_actions_workflow_runs = List runs of an Actions workflow

# Below “Read”. Reads which workflows the repository has.
github_actions_workflows_list = List Actions workflows

# Below “Read”. Reads which checks, such as tests, have run for a commit and how they ended. A commit is a saved change of the files.
github_commit_check_runs = List checks on a commit

# Below “Read”. Reads one commit: who changed which files, and how. A commit is a saved change of the files.
github_commit_get = Read a commit

# Below “Read”. Reads whether everything that checks a commit is content with it.
github_commit_status = Read a commit’s status

# Below “Read”. Reads which branches or tags have a name that begins in a certain way. Git calls both of them references: names that stand for a
# commit.
github_git_matching_refs = List matching Git references

# Below “Change”. All the actions together that change how a pull request stands: drafts, stacks, the merge queue and threads of a review. The word is
# also the one above it.
github_group_change = Change

# Below “Change”. Both kinds of harmful comments together, see “comment_delete” and “review_comment_delete”. Say whose comments they are and that they
# do harm.
github_group_delete_comments = Delete harmful comments from strangers

# Below “Change”. Adds and removes labels, colored words such as “bug”, on issues that other people wrote. Say that the issues are somebody else’s.
github_group_label_issues = Set labels on other people’s issues

# Below “Read”. All the actions together that read something in a repository. The word is also the one above it.
github_group_read = Read

# Below “Send”. All the actions together with which the bot writes to others: comments, issues, pull requests, reviews and reactions. The word is also
# the one above it.
github_group_send = Send

# Below “Send”. Starts workflows. They can run tests, and they can also publish a new version for everybody, which can’t be taken back. “Releases” are
# such publications, so say that something is published.
github_group_start_runs = Start test runs and releases

# Below “Send”. Cancels runs that aren’t over yet and lets runs that are over run again, as a whole or in part.
github_group_test_runs = Cancel and repeat test runs

# Below “Read”. Reads one comment below an issue or a pull request.
github_issue_comment_get = Read a comment

# Below “Read”. Reads the comments below an issue or a pull request.
github_issue_comments_list = List issue or pull request comments

# Below “Read”. Reads what has happened to an issue, such as that it was closed or got a label.
github_issue_events_list = List events on an issue

# Below “Read”. Reads the title, the text and the state of an issue or a pull request. An issue is a report or a task, and a pull request is a change
# that somebody proposes.
github_issue_get = Read an issue or pull request

# Below “Read”. Reads everything on an issue in the order of time: comments, events and links from elsewhere.
github_issue_timeline_list = Read an issue timeline

# Below “Read”. Reads the threads of a review: a comment on a certain line of a pull request, with all replies to it.
github_pr_review_threads = List pull request review threads

# Below “Read”. Reads which commits, which are saved changes, a pull request is made of.
github_pull_request_commits = List commits in a pull request

# Below “Read”. Reads which files a pull request changes, and how.
github_pull_request_files = List changed files in a pull request

# Below “Read”. Reads the title, the text and the state of a pull request: a change that somebody proposes.
github_pull_request_get = Read a pull request

# Below “Read”. Reads whether a pull request is in the merge queue, and where. GitHub merges what is in that queue by itself, one after the other,
# once its checks have passed.
github_pull_request_queue_state_get = Read a pull request’s merge queue status

# Below “Read”. Reads the comments that stand at certain lines of a pull request.
github_pull_request_review_comments = List pull request review comments

# Below “Read”. Reads which pull requests of the repository are open: neither merged nor closed. “Open” says how they are, and nothing is opened.
github_pulls_open = List open pull requests

# Below “Read”. Reads the name, the description and the settings of the repository that everybody with access can see.
github_repo_get = Read repository information

# Below “Read”. Reads whatever else there is in the repository and has no line of its own here. It’s wide, so don’t make it sound like a few details.
github_repo_read_other = Read other information in the repository

# Below “Read”. Reads one thread of a review: a comment on a certain line of a pull request, with all replies to it.
github_review_thread_get = Read a review thread

# Below “Read”. Searches all the code of the repository, so it can read any of it.
github_search_code = Search repository code

# Below “Read”. Searches the issues and pull requests.
github_search_issues = Search issues and pull requests

# Below “Read”. Reads a stack: several pull requests that build on each other and are merged from the bottom up.
github_stack_get = Read a pull request stack

# Below “Read”. Reads the file in which the steps of a workflow for GitHub Actions stand.
github_workflow_file_get = Read a workflow file

# Below “Send”. Writes a new issue, a report or a task, in the name of the bot. Everybody who can see the repository can read it. “Open” means to make
# one, not to look at one.
issue_create = Open an issue

# Below “Send”. Changes the title or the text of an issue, its labels, or who is to take care of it. Labels are colored words such as “bug”, and
# assignees are the people that GitHub names as responsible. Everybody who can see the repository sees it.
issue_edit = Edit an issue, its labels or assignees

# Below “Change”. Adds and removes labels, colored words such as “bug”, on an issue that somebody else wrote. Say that the issue is somebody else’s.
# “Set” is both: a label can also go away.
issue_label = Set labels on another person’s issue

# Below “Read”. Finds out in which repository something is of which only GitHub’s internal number is known.
node_repository = Find the repository for a GitHub item

# Below “Send”. Proposes a change of the code in the name of the bot. Everybody who can see the repository sees it. “Open” means to make one, not to
# look at one. The code itself only changes when somebody merges it.
pr_create = Open a pull request

# Below “Change”. Takes a pull request out of the queue in which GitHub merges one after the other by itself. So it isn’t merged for now.
pr_dequeue = Remove a pull request from the merge queue

# Below “Change”. Marks a pull request as not finished. It can’t be merged then, until somebody marks it as ready.
pr_draft = Convert a pull request to a draft

# Below “Send”. Changes the title or the description of a pull request, but not the code in it. Everybody who can see the repository reads it.
pr_edit = Edit a pull request title or description

# Below “Change”. Puts a pull request into the queue in which GitHub merges one after the other by itself. So its change gets into the code without
# anybody pressing a button again, once its checks have passed.
pr_enqueue = Add a pull request to the merge queue

# Below “Send”. Says that a draft is finished and that others can look at it now. GitHub notifies those who are to review it.
pr_ready = Mark a pull request ready for review

# Below “Send”. Gives a verdict on a pull request in the name of the bot: a comment, an approval, or that something has to change. Everybody who can
# see the repository sees it.
pr_review = Submit a pull request review

# Below “Send”. Puts an emoji, such as a thumbs up, below something that somebody wrote. Everybody who can see the repository sees it and who did it.
reaction = Add a reaction

# Below “Send”. Opens an issue or a pull request again that was closed, sometimes with a comment. Everybody who can see the repository sees it.
reopen = Reopen an issue or pull request

# Below “Change”. Marks a thread at a line of a pull request as settled. GitHub folds it then, but nothing is deleted.
resolve_thread = Resolve a review thread

# Below “Change”. Deletes, for good, a comment at a line of a pull request that does harm, such as spam or a dangerous link, and that a stranger
# wrote: somebody who has no rights in the repository. Say whose comment it is and that it does harm.
review_comment_delete = Delete a harmful review comment from a stranger

# Below “Send”. Answers a comment at a line of a pull request, in the name of the bot. Everybody who can see the repository can read it.
review_reply = Reply to a review comment

# Below “Send”. Signs in to a website with a saved login: the computer types the password and also presses the button. Word for word the same as
# `sign_in_with_this_login` in `crates/cause-words/words/cingulate`, because the history says it with that one.
sign_in = Sign in with this login

# Below “Change”. Adds pull requests to a stack: several that build on each other and are merged from the bottom up.
stack_add = Add pull requests to a stack

# Below “Change”. Makes a stack of pull requests that are already there: each one then builds on the one below it. Nothing is merged by this, so don’t
# use the word for merging.
stack_create = Stack existing pull requests

# Below “Change”. Takes pull requests out of their stack, so that each one stands by itself again. None of them is closed or deleted.
stack_unstack = Unstack pull requests

# Below “Change”. Marks a thread at a line of a pull request as not settled after all.
unresolve_thread = Reopen a review thread

# Below “Send”. Uses a saved secret, such as a key or a login, for one of the places that stand below it. The Fonso doesn’t see it.
# (The id is only `use`, but that is a word of Rust, so it has a line behind it here.)
use_ = Use this secret
