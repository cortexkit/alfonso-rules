# What the new versions bring

Two recordings with the notes of new versions, unchanged, as the service documents them in its `docs/ck-json.md`:

| File | What it is |
|---|---|
| `ck-changelogs.json` | The report of `ck upgrade --check` |
| `daemon-changelogs.json` | The service's answer to `updates.status`, with the same report in it |

Everything in them is invented. `SHA256SUMS` has the sum of each file.

The tests take a row of these reports for the answer to `computer.notes`, which has the same members. Recordings of that answer itself
are in `../computer-read-v1`.
