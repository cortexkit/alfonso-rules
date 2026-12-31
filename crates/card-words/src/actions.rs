//! The names of what a Fonso may do, such as "Post a comment", in the person's language.
//!
//! The Credential Vault publishes these names. A permission that a person signs holds the id and the English name of each action, so the English is
//! part of what they sign. A translation must never say something else than that. So each function here answers only for an English name that is
//! letter for letter the published one. For anything else it's `None`, and the app shows the name as it came.

use std::sync::LazyLock;

use sentences::{JoinMark, Language, Piece, Sentence, text};

use crate::words::actions as w;

type Words = fn(Language) -> Sentence;

/// Every published id. The English name and its translations are in `words/actions`.
const IDS: [(&str, Words); 75] = [
    ("close", w::close),
    ("comment", w::comment),
    ("comment_delete", w::comment_delete),
    ("comment_edit", w::comment_edit),
    ("comment_edit_last", w::comment_edit_last),
    ("github.actions.cache.usage", w::github_actions_cache_usage),
    ("github.actions.caches.list", w::github_actions_caches_list),
    ("github.actions.job.get", w::github_actions_job_get),
    ("github.actions.job_log", w::github_actions_job_log),
    ("github.actions.job.rerun", w::github_actions_job_rerun),
    (
        "github.actions.run.artifacts",
        w::github_actions_run_artifacts,
    ),
    (
        "github.actions.run.attempt_jobs",
        w::github_actions_run_attempt_jobs,
    ),
    ("github.actions.run.cancel", w::github_actions_run_cancel),
    (
        "github.actions.run.force_cancel",
        w::github_actions_run_force_cancel,
    ),
    ("github.actions.run.get", w::github_actions_run_get),
    ("github.actions.run.jobs", w::github_actions_run_jobs),
    ("github.actions.run.rerun", w::github_actions_run_rerun),
    (
        "github.actions.run.rerun_failed",
        w::github_actions_run_rerun_failed,
    ),
    ("github.actions.runs.list", w::github_actions_runs_list),
    (
        "github.actions.workflow.dispatch",
        w::github_actions_workflow_dispatch,
    ),
    (
        "github.actions.workflow.get",
        w::github_actions_workflow_get,
    ),
    (
        "github.actions.workflow.runs",
        w::github_actions_workflow_runs,
    ),
    (
        "github.actions.workflows.list",
        w::github_actions_workflows_list,
    ),
    ("github.commit.check_runs", w::github_commit_check_runs),
    ("github.commit.get", w::github_commit_get),
    ("github.commit.status", w::github_commit_status),
    ("github.git.matching_refs", w::github_git_matching_refs),
    ("github.group.change", w::github_group_change),
    (
        "github.group.delete_comments",
        w::github_group_delete_comments,
    ),
    ("github.group.label_issues", w::github_group_label_issues),
    ("github.group.read", w::github_group_read),
    ("github.group.send", w::github_group_send),
    ("github.group.start_runs", w::github_group_start_runs),
    ("github.group.test_runs", w::github_group_test_runs),
    ("github.issue_comment.get", w::github_issue_comment_get),
    ("github.issue_comments.list", w::github_issue_comments_list),
    ("github.issue_events.list", w::github_issue_events_list),
    ("github.issue.get", w::github_issue_get),
    ("github.issue_timeline.list", w::github_issue_timeline_list),
    ("github.pr.review_threads", w::github_pr_review_threads),
    (
        "github.pull_request.commits",
        w::github_pull_request_commits,
    ),
    ("github.pull_request.files", w::github_pull_request_files),
    ("github.pull_request.get", w::github_pull_request_get),
    (
        "github.pull_request.queue_state.get",
        w::github_pull_request_queue_state_get,
    ),
    (
        "github.pull_request.review_comments",
        w::github_pull_request_review_comments,
    ),
    ("github.pulls.open", w::github_pulls_open),
    ("github.repo.get", w::github_repo_get),
    ("github.repo.read_other", w::github_repo_read_other),
    ("github.review_thread.get", w::github_review_thread_get),
    ("github.search.code", w::github_search_code),
    ("github.search.issues", w::github_search_issues),
    ("github.stack.get", w::github_stack_get),
    ("github.workflow_file.get", w::github_workflow_file_get),
    ("issue_create", w::issue_create),
    ("issue_edit", w::issue_edit),
    ("issue_label", w::issue_label),
    ("node_repository", w::node_repository),
    ("pr_create", w::pr_create),
    ("pr_dequeue", w::pr_dequeue),
    ("pr_draft", w::pr_draft),
    ("pr_edit", w::pr_edit),
    ("pr_enqueue", w::pr_enqueue),
    ("pr_ready", w::pr_ready),
    ("pr_review", w::pr_review),
    ("reaction", w::reaction),
    ("reopen", w::reopen),
    ("resolve_thread", w::resolve_thread),
    ("review_comment_delete", w::review_comment_delete),
    ("review_reply", w::review_reply),
    ("sign_in", w::sign_in),
    ("stack_add", w::stack_add),
    ("stack_create", w::stack_create),
    ("stack_unstack", w::stack_unstack),
    ("unresolve_thread", w::unresolve_thread),
    ("use", w::use_),
];

struct Known {
    id: &'static str,
    /// The English name as it is published and signed.
    label: String,
    words: Words,
}

impl Known {
    fn say(&self, language: Language) -> Sentence {
        match language {
            // The files have a typographic apostrophe where the signed name has a plain one. In English it stays as signed.
            Language::English => sentence(language, self.label.clone()),
            _ => (self.words)(language),
        }
    }
}

static KNOWN: LazyLock<Vec<Known>> = LazyLock::new(|| {
    IDS.iter()
        .map(|(id, words)| Known {
            id,
            label: text(&words(Language::English)).replace('’', "'"),
            words: *words,
        })
        .collect()
});

fn sentence(language: Language, words: String) -> Sentence {
    Sentence {
        language,
        pieces: vec![Piece::Words(words)],
    }
}

/// The name of one action of a signed permission. `id` and `label` are those that are signed.
///
/// `None` if the id isn't known, or if its label isn't exactly the published English one. **Then show the label itself,** as English. In English
/// the answer is the label.
///
/// ```
/// use card_words::action;
/// use sentences::{Language, text};
///
/// let said = action(Language::German, "comment", "Post a comment").unwrap();
/// assert_eq!(text(&said), "Einen Kommentar schreiben");
/// // Something else is signed here than what the German says.
/// assert_eq!(action(Language::German, "comment", "Post any comment"), None);
/// ```
pub fn action(language: Language, id: &str, label: &str) -> Option<Sentence> {
    let known = KNOWN.iter().find(|known| known.id == id)?;
    (known.label == label).then(|| known.say(language))
}

/// The names of several actions where a service sends only their English names in one text, with commas between them, such as
/// "Read, Send, Start test runs and releases".
///
/// It's for a text that tells about a permission, such as a row of the list or an entry of the history. Without the ids nobody can compare them, so
/// **never use it for what a person is about to sign**: that's for [`action`]. No two actions have the same name.
///
/// `None` as soon as any part of the text isn't exactly such a name. A line that is half translated would hide what the rest of it says.
pub fn actions_by_label(language: Language, labels: &str) -> Option<Sentence> {
    const COMMA: &str = ", ";
    let mut rest = labels;
    let mut said = String::new();
    loop {
        // A name can have a comma of its own, as in "Edit an issue, its labels or assignees". So no comma is taken for the end of a name before
        // the names themselves were looked at.
        let (known, behind) = KNOWN.iter().find_map(|known| {
            let behind = rest.strip_prefix(known.label.as_str())?;
            (behind.is_empty() || behind.starts_with(COMMA)).then_some((known, behind))
        })?;
        said.push_str(&text(&known.say(language)));
        if behind.is_empty() {
            return Some(sentence(language, said));
        }
        rest = behind.strip_prefix(COMMA)?;
        said.push_str(match language {
            Language::English => COMMA,
            _ => language.join_mark(JoinMark::Commas),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_name_goes_on_where_another_one_ends() {
        for one in KNOWN.iter() {
            for other in KNOWN.iter().filter(|other| other.id != one.id) {
                let behind = other.label.strip_prefix(one.label.as_str());
                assert!(
                    behind.is_none_or(|behind| !behind.is_empty() && !behind.starts_with(", ")),
                    "{} and {} can’t be told apart in a list",
                    one.id,
                    other.id
                );
            }
        }
    }
}
