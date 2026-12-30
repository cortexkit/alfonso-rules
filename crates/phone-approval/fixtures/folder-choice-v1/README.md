# Folder choice, Approvals 0.98.0

From `cingulate/test-vectors/folder-choice-v1` at `v0.98.0`. The real handler records these requests and replies in a scratch store with a
fixed clock and a sample home folder. Names, paths and device identities are invented.

- `cards.json`: the same six folders through list, get and watch on the local desktop, paired app and phone, with and without `folder-choice`.
  It also shows a name written right to left, a suggested folder, a Windows drive and a share.
- `answers.json`: a narrower, suggested and wider answer; a refusal without the feature and a refusal of an unoffered id; the settled cards,
  the replies and notice sent to the requester, and the answer history shown in an app.
- `refusals.json`: file requests that cannot offer folder choices.
