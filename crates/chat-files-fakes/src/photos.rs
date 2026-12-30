//! The service that takes photos for answers, as Agent Coordination does it, on several computers at once.

use std::collections::{BTreeMap, BTreeSet};

use chat_outbox::{Millis, Outcome};
use serde_json::{Value, json};

use super::rules::digest;

const DAY: Millis = 24 * 60 * 60 * 1_000;
/// A photo that is whole and that no answer names is kept for so long.
const WHOLE: Millis = 7 * DAY;
const LEAST: u64 = 47_613;
const MIB: u64 = 1024 * 1024;

/// A photo that comes, or that is whole and waits for its answer.
#[derive(Clone, Debug)]
struct Photo {
    computer: String,
    sha256: String,
    mime: String,
    size: u64,
    piece: u64,
    /// The pieces that are there, by their places.
    pieces: BTreeMap<u64, Vec<u8>>,
    begun: Millis,
    committed: Option<Millis>,
}

impl Photo {
    fn bytes(&self) -> Vec<u8> {
        self.pieces.values().flatten().copied().collect()
    }

    fn missing(&self) -> Vec<u64> {
        let places = (0..self.size.div_ceil(self.piece)).map(|number| number * self.piece);
        places
            .filter(|place| !self.pieces.contains_key(place))
            .collect()
    }

    fn is_over(&self, now: Millis) -> bool {
        self.committed.is_none() && now - self.begun >= DAY
    }
}

/// The photos for the questions of every computer.
#[derive(Clone, Debug, Default)]
pub struct Photos {
    photos: BTreeMap<String, Photo>,
    /// The computers that don't take a piece as it is yet, and don't know pieces of another size.
    pub old: BTreeSet<String>,
    /// The computers can store no more photos, and refuse each new one.
    pub are_full: bool,
    /// The next photo that becomes whole is lost right after its computer has said so. So the answer that names it is refused.
    pub loses_the_next: bool,
    /// Something on the way changes a byte of the next piece.
    pub damages_the_next: bool,
    count: u64,
    /// Every refusal and special case that has come up.
    pub seen: BTreeSet<String>,
    /// How many bytes of photos have come, as they travelled.
    pub bytes: u64,
    /// How many calls have come.
    pub calls: u64,
}

impl Photos {
    /// Every operation that [`answer`](Self::answer) knows.
    pub const OPERATIONS: [&'static str; 4] = [
        "attachment.begin",
        "attachment.append",
        "attachment.status",
        "attachment.commit",
    ];

    /// What this computer says in its catalog about the bytes that go behind the JSON of `attachment.append`.
    pub fn carries(&self, computer: &str) -> Option<u64> {
        (!self.old.contains(computer)).then_some(MIB)
    }

    fn no(&mut self, code: &str) -> Outcome {
        self.seen.insert(code.to_owned());
        Outcome::Refused {
            code: code.to_owned(),
            detail: None,
        }
    }

    /// The answer to a call. `raw` is what came behind the JSON, and `text` what stood in it, already decoded.
    ///
    /// # Panics
    ///
    /// When the call is one that no app may ever send.
    pub fn answer(
        &mut self,
        computer: &str,
        operation: &str,
        params: &Value,
        (raw, text): (Option<&[u8]>, Option<&[u8]>),
        now: Millis,
    ) -> Outcome {
        self.calls += 1;
        self.photos.retain(|_, photo| {
            let whole = photo.committed;
            whole.is_none_or(|at| now - at < WHOLE)
        });
        if operation == "attachment.begin" {
            assert!(raw.is_none() && text.is_none());
            if self.are_full {
                return self.no("store_error");
            }
            return self.begin(computer, params, now);
        }
        let id = params["attachment_id"].as_str().expect("an id");
        let is_here = |photo: &&mut Photo| photo.computer == computer;
        let Some(photo) = self.photos.get_mut(id).filter(is_here) else {
            return self.no("attachment_unknown");
        };
        let is_over = photo.is_over(now);
        let answer = match operation {
            "attachment.status" if is_over => {
                json!({"state": "expired", "landed_offsets": [], "next_offset": 0})
            }
            "attachment.status" => {
                let landed: Vec<u64> = photo.pieces.keys().copied().collect();
                let state = match photo.committed {
                    Some(_) => "committed",
                    None => "staging",
                };
                json!({"state": state, "landed_offsets": landed, "next_offset": 0})
            }
            _ if is_over => return self.no("attachment_expired"),
            "attachment.append" => {
                if photo.committed.is_some() {
                    return self.no("invalid_request");
                }
                let offset = params["offset"].as_u64().expect("a place");
                assert_eq!(offset % photo.piece, 0, "{offset} begins no piece");
                assert!(offset < photo.size, "{offset} is behind the end");
                let is_old = self.old.contains(computer);
                assert!(!(is_old && raw.is_some()), "an old computer can't read it");
                let bytes = match (raw, text) {
                    (Some(bytes), None) | (None, Some(bytes)) => bytes,
                    _ => panic!("the bytes come in exactly one way"),
                };
                let length = photo.piece.min(photo.size - offset);
                assert_eq!(bytes.len() as u64, length, "each piece has one size");
                let travelled = match raw {
                    Some(_) => length,
                    None => length.div_ceil(3) * 4,
                };
                self.bytes += travelled;
                // What came first stays, and nobody compares.
                let is_damaged = std::mem::take(&mut self.damages_the_next);
                photo.pieces.entry(offset).or_insert_with(|| {
                    let mut bytes = bytes.to_vec();
                    bytes[0] ^= u8::from(is_damaged);
                    bytes
                });
                let count = photo.pieces.len();
                json!({"landed_offset": offset, "landed_count": count})
            }
            "attachment.commit" => {
                let missing = photo.missing();
                if let Some(first) = missing.first() {
                    let first = *first;
                    self.seen.insert("missing".to_owned());
                    json!({
                        "committed": false, "code": "attachment_incomplete",
                        "missing_offsets": missing, "next_offset": first,
                    })
                } else if digest(&photo.bytes()) != photo.sha256 {
                    photo.pieces.clear();
                    return self.no("attachment_digest_mismatch");
                } else {
                    photo.committed.get_or_insert(now);
                    let answer =
                        json!({"committed": true, "sha256": photo.sha256, "size": photo.size});
                    if std::mem::take(&mut self.loses_the_next) {
                        self.photos.remove(id);
                    }
                    answer
                }
            }
            other => panic!("nobody offers {other}"),
        };
        Outcome::Answered(json!({ "result": answer }).to_string())
    }

    fn begin(&mut self, computer: &str, params: &Value, now: Millis) -> Outcome {
        let size = params["size"].as_u64().expect("a size");
        if size > 20 * MIB {
            return self.no("attachment_too_large");
        }
        let asked = params.get("max_chunk_bytes").map(|most| {
            assert!(
                !self.old.contains(computer),
                "an old computer has no word for it"
            );
            most.as_u64().expect("a number")
        });
        assert!(asked.is_none_or(|most| most >= LEAST), "that's too small");
        let piece = asked.unwrap_or(LEAST).min(MIB);
        let sha256 = params["sha256"].as_str().expect("a digest");
        let goes_on = self.photos.iter().filter(|(_, photo)| {
            photo.computer == computer
                && photo.sha256 == sha256
                && photo.committed.is_none()
                && !photo.is_over(now)
                && photo.piece <= piece
        });
        let goes_on = goes_on.max_by_key(|(_, photo)| photo.begun);
        let goes_on = goes_on.map(|(id, photo)| (id.clone(), photo.piece));
        let resumed = goes_on.is_some();
        let (id, piece) = goes_on.unwrap_or_else(|| {
            self.count += 1;
            let id = format!("att{}", self.count);
            let photo = Photo {
                computer: computer.to_owned(),
                sha256: sha256.to_owned(),
                mime: params["mime"].as_str().expect("a type").to_owned(),
                size,
                piece,
                pieces: BTreeMap::new(),
                begun: now,
                committed: None,
            };
            self.photos.insert(id.clone(), photo);
            (id, piece)
        });
        let mut answer = json!({"attachment_id": id, "chunk_bytes": piece, "max_bytes": 20 * MIB});
        if resumed {
            self.seen.insert("goes on".to_owned());
            answer["resumed"] = true.into();
        }
        Outcome::Answered(json!({ "result": answer }).to_string())
    }

    /// Whether an answer may name these photos, or the code of the refusal. Nothing changes.
    ///
    /// # Panics
    ///
    /// When it names one twice, more than four, or something that is no photo.
    pub fn check(&mut self, computer: &str, ids: &[&str], now: Millis) -> Result<(), &'static str> {
        let each: BTreeSet<_> = ids.iter().collect();
        assert_eq!(each.len(), ids.len(), "one is named twice: {ids:?}");
        assert!(ids.len() <= 4, "{ids:?}");
        for id in ids {
            let photo = self.photos.get(*id);
            let photo = photo.filter(|photo| photo.computer == computer);
            let code = match photo {
                None => "attachment_unknown",
                Some(photo) if photo.is_over(now) => "attachment_expired",
                Some(photo) if photo.committed.is_none() => "attachment_incomplete",
                Some(photo) => {
                    assert!(photo.mime.starts_with("image/"), "{}", photo.mime);
                    continue;
                }
            };
            self.seen.insert(format!("answer {code}"));
            return Err(code);
        }
        Ok(())
    }

    /// An answer names these photos, and they are its own from now on. Their bytes in this order, or the code of the refusal,
    /// after which everything is as before.
    ///
    /// # Panics
    ///
    /// As [`check`](Self::check).
    pub fn take(
        &mut self,
        computer: &str,
        ids: &[&str],
        now: Millis,
    ) -> Result<Vec<Vec<u8>>, &'static str> {
        self.check(computer, ids, now)?;
        let taken = ids.iter().filter_map(|id| self.photos.remove(*id));
        Ok(taken.map(|photo| photo.bytes()).collect())
    }

    /// Something on the way has changed a byte of one that isn't whole. `false` when there's none.
    pub fn damage(&mut self) -> bool {
        let mut open = (self.photos.values_mut()).filter(|photo| photo.committed.is_none());
        let byte = open.find_map(|photo| photo.pieces.values_mut().next()?.first_mut());
        byte.map(|byte| *byte ^= 1).is_some()
    }

    /// The computer throws away one that is whole and that no answer has named, as another app's answer would.
    pub fn lose_one(&mut self) {
        let mut whole = (self.photos.iter()).filter(|(_, photo)| photo.committed.is_some());
        if let Some(id) = whole.next().map(|(id, _)| id.clone()) {
            self.photos.remove(&id);
        }
    }

    /// The computers throw away everything that no answer has named yet.
    pub fn lose_all(&mut self) {
        self.photos.clear();
    }

    /// Another device brings the same bytes, and the first one that isn't whole is whole now.
    pub fn is_finished_elsewhere(&mut self, bytes: impl Fn(&str) -> Vec<u8>, now: Millis) {
        let mut open = (self.photos.values_mut()).filter(|photo| photo.committed.is_none());
        if let Some(photo) = open.next().filter(|photo| !photo.is_over(now)) {
            let whole = bytes(&photo.sha256);
            let places = (0..photo.size.div_ceil(photo.piece)).map(|number| number * photo.piece);
            photo.pieces = places
                .map(|from| {
                    let to = (from + photo.piece).min(photo.size);
                    (from, whole[from as usize..to as usize].to_vec())
                })
                .collect();
            photo.committed = Some(now);
        }
    }
}
