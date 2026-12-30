# Records written by Android

These are the bytes the Android app's `phone-files` gave in `Action::Write` for invented files. Each file has the version byte followed by JSON.
They were captured by running the original crate with its own test app, not by writing the JSON by hand.

| Record | When it was written |
|---|---|
| `half-sent.record` | The upload id is stored before sending pieces. The app ends after one 128 KiB piece of a 256 KiB file has arrived. |
| `finished.record` | A seven-byte file has been uploaded and is ready to be named in a message. |
| `question-photo.record` | A one-byte photo has been uploaded and is ready to be named in an answer to a question. |

The tests in `tests/behaviour/records.rs` start from these bytes and also compare them with new writes. Don't regenerate them with the new crate.
