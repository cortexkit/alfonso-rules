//! The rules that the real service has for uploads and for messages that name them: the prefix that is there, a repeat that has to match, one chat and one device for each upload, a day for an upload
//! and for a finished one, and an answer under each message's id for as long as it's remembered.

use std::collections::{BTreeMap, BTreeSet};

use chat_outbox::{Address, Millis, Outcome};
use serde_json::{Value, json};

const DAY: Millis = 24 * 60 * 60 * 1_000;

fn refused(code: &str, detail: &Value) -> Outcome {
    Outcome::Refused {
        code: code.to_owned(),
        detail: (!detail.is_null()).then(|| detail.to_string()),
    }
}

/// What the chat's program and its model take.
#[derive(Clone, Debug)]
pub struct Takes {
    /// Files as a part of a message.
    pub files: bool,
    /// Files without words.
    pub files_alone: bool,
    /// The computer knows that already when an upload begins.
    pub is_known: bool,
    /// The largest photo.
    pub photo: Option<u64>,
}

/// A chat, wherever it is.
#[derive(Clone, Debug)]
pub struct Chat {
    /// Where it is now.
    pub address: Address,
    /// It's on its way to somewhere else.
    pub is_moving: bool,
    /// What it takes.
    pub takes: Takes,
    /// The folder of its project. Another number is another folder.
    pub folder: u64,
    /// The service may write into that folder.
    pub may_write: bool,
}

/// An upload.
#[derive(Debug)]
pub struct Upload {
    /// The chat that it was begun for.
    pub to: Address,
    /// The phone's key at that time.
    pub device: u64,
    /// The name that was given.
    pub name: String,
    /// The type.
    pub mime: String,
    /// How many bytes it will have.
    pub size: u64,
    /// The digest that all of it has to have.
    pub sha256: String,
    /// What is there.
    pub bytes: Vec<u8>,
    begun: Millis,
    finished: Option<Millis>,
    is_for_the_model: bool,
    folder: u64,
    /// Where it lies in the project.
    pub path: Option<String>,
    /// The message that has got it.
    pub sent_with: Option<String>,
}

/// What a computer remembers of a message.
struct Receipt {
    since: Millis,
    text: String,
    files: Vec<(String, String, String)>,
    answer: Value,
}

/// A message that a computer has taken.
#[derive(Clone, Debug)]
pub struct Taken {
    /// Its text.
    pub text: String,
    /// The bytes of its parts.
    pub parts: Vec<Vec<u8>>,
    /// The computer will find out later that the chat takes no such message.
    pub ends_because: Option<&'static str>,
}

/// All computers together, because an upload's id is good only at one of them.
#[derive(Default)]
pub struct Computers {
    /// The uploads by their ids.
    pub uploads: BTreeMap<String, Upload>,
    /// The files in the projects, by their paths.
    pub projects: BTreeMap<String, Vec<u8>>,
    receipts: BTreeMap<(String, String), Receipt>,
    /// How long a computer remembers a message.
    pub remembers: Millis,
    /// The largest piece that a computer takes.
    pub chunk_bytes: u64,
    /// The phone's key. An upload that was begun under another one isn't its own any more.
    pub device: u64,
    count: u64,
    /// Every refusal and special case that has come up.
    pub seen: BTreeSet<String>,
}

/// A digest that is as good as a real one for a world without enemies.
pub fn digest(bytes: &[u8]) -> String {
    let mut state = [0xcbf2_9ce4_8422_2325_u64 ^ bytes.len() as u64, 7, 11, 13];
    for (place, chunk) in bytes.chunks(8).enumerate() {
        let mut word = [0; 8];
        word[..chunk.len()].copy_from_slice(chunk);
        let lane = &mut state[place % 4];
        *lane = (*lane ^ u64::from_le_bytes(word)).wrapping_mul(0x0000_0100_0000_01b3);
        *lane ^= *lane >> 29;
    }
    state.iter().map(|word| format!("{word:016x}")).collect()
}

impl Computers {
    /// Computers that remember each message for so long and take no larger pieces than this.
    pub fn new(remembers: Millis, chunk_bytes: u64) -> Self {
        Self {
            remembers,
            chunk_bytes,
            ..Self::default()
        }
    }

    fn no(&mut self, code: &str, detail: Value) -> Outcome {
        self.seen.insert(code.to_owned());
        refused(code, &detail)
    }

    /// Why this chat can't be asked anything at this address.
    fn is_not_here(&mut self, chat: &Chat, computer: &str, asks: &Value) -> Option<Outcome> {
        let address = &chat.address;
        if chat.is_moving {
            return Some(self.no("session_moving", Value::Null));
        }
        let is_it = address.computer.as_str() == computer
            && asks["session"] == address.session.as_str()
            && asks["harness"] == address.harness.as_str();
        (!is_it).then(|| self.no("session_on_other_machine", Value::Null))
    }

    /// The upload, if it's there for this chat and this device.
    fn upload(
        &mut self,
        id: &str,
        computer: &str,
        chats: &[Chat],
        now: Millis,
    ) -> Result<(), Outcome> {
        let device = self.device;
        let Some(upload) = self.uploads.get(id) else {
            return Err(self.no("upload_unknown", Value::Null));
        };
        let is_over = now - upload.finished.unwrap_or(upload.begun) >= DAY;
        let is_placed = upload.path.is_some();
        // After a switch to another program or a move, the chat has other uploads.
        let is_elsewhere = upload.to.computer.as_str() != computer
            || !chats.iter().any(|chat| chat.address == upload.to);
        if is_elsewhere {
            Err(self.no("upload_unknown", Value::Null))
        } else if upload.device != device {
            Err(self.no("upload_not_yours", Value::Null))
        } else if is_over && !is_placed && upload.sent_with.is_none() {
            Err(self.no("upload_expired", Value::Null))
        } else {
            Ok(())
        }
    }

    /// `upload.begin`.
    pub fn begin(&mut self, chat: &Chat, computer: &str, asks: &Value, now: Millis) -> Outcome {
        if let Some(no) = self.is_not_here(chat, computer, asks) {
            return no;
        }
        self.count += 1;
        let id = format!("up{}", self.count);
        let wants_the_model = asks["prompt"] == true;
        let takes = &chat.takes;
        let is_for_the_model = wants_the_model && (takes.files || !takes.is_known);
        let text = |name: &str| asks[name].as_str().expect("text").to_owned();
        let upload = Upload {
            to: chat.address.clone(),
            device: self.device,
            name: text("name"),
            mime: text("mime"),
            size: asks["size"].as_u64().expect("a number"),
            sha256: text("sha256"),
            bytes: Vec::new(),
            begun: now,
            finished: None,
            is_for_the_model,
            folder: chat.folder,
            path: None,
            sent_with: None,
        };
        self.uploads.insert(id.clone(), upload);
        let mut answer = json!({
            "upload_id": id, "chunk_bytes": self.chunk_bytes, "placement_checks_folder": true,
        });
        if wants_the_model {
            let destination = if is_for_the_model { "prompt" } else { "folder" };
            answer["destination"] = destination.into();
        }
        if is_for_the_model && takes.is_known {
            answer["media_only"] = takes.files_alone.into();
            if let Some(photo) = takes.photo {
                answer["max_image_bytes"] = photo.into();
            }
        }
        Outcome::Answered(json!({ "result": answer }).to_string())
    }

    /// `upload.chunk`: the bytes from this place on.
    pub fn piece(
        &mut self,
        id: &str,
        computer: &str,
        chats: &[Chat],
        (offset, piece): (u64, &[u8]),
        now: Millis,
    ) -> Outcome {
        if let Err(no) = self.upload(id, computer, chats, now) {
            return no;
        }
        let upload = self.uploads.get_mut(id).expect("it's there");
        let (committed, offset) = (upload.bytes.len(), offset as usize);
        let detail = json!({ "committed": committed });
        if offset > committed {
            return self.no("offset_gap", detail);
        }
        let there = &upload.bytes[offset..];
        let both = there.len().min(piece.len());
        if there[..both] != piece[..both] {
            return self.no("chunk_mismatch", detail);
        }
        if both < piece.len() {
            upload.bytes.extend_from_slice(&piece[both..]);
        }
        committed_now(upload)
    }

    /// `upload.status`.
    pub fn status(&mut self, id: &str, computer: &str, chats: &[Chat], now: Millis) -> Outcome {
        match self.upload(id, computer, chats, now) {
            Err(no) => no,
            Ok(()) => committed_now(&self.uploads[id]),
        }
    }

    /// `upload.finish`.
    pub fn finish(&mut self, id: &str, computer: &str, chats: &[Chat], now: Millis) -> Outcome {
        if let Err(no) = self.upload(id, computer, chats, now) {
            return no;
        }
        let upload = self.uploads.get_mut(id).expect("it's there");
        if upload.bytes.len() as u64 != upload.size || digest(&upload.bytes) != upload.sha256 {
            return self.no("checksum_mismatch", Value::Null);
        }
        if !upload.is_for_the_model {
            return self.puts_into_the_project(id, chats);
        }
        upload.finished.get_or_insert(now);
        Outcome::Answered(json!({ "attachment_id": id, "size": upload.size }).to_string())
    }

    /// `upload.place`.
    pub fn place(&mut self, id: &str, computer: &str, chats: &[Chat], now: Millis) -> Outcome {
        if let Err(no) = self.upload(id, computer, chats, now) {
            return no;
        }
        let upload = &self.uploads[id];
        assert!(
            upload.finished.is_some(),
            "only a finished one can be placed"
        );
        if upload.sent_with.is_some() {
            return self.no("upload_sent", Value::Null);
        }
        self.puts_into_the_project(id, chats)
    }

    fn puts_into_the_project(&mut self, id: &str, chats: &[Chat]) -> Outcome {
        let upload = self.uploads.get_mut(id).expect("it's there");
        let chat = chats.iter().find(|chat| chat.address == upload.to);
        let chat = chat.expect("the upload was found by it");
        if let Some(path) = &upload.path {
            return Outcome::Answered(json!({ "path": path }).to_string());
        }
        let cause = if chat.folder != upload.folder {
            Some("project_folder_changed")
        } else if !chat.may_write {
            Some("not_permitted")
        } else {
            None
        };
        if let Some(cause) = cause {
            self.seen.insert(cause.to_owned());
            return self.no("destination_unsafe", json!({ "cause": cause }));
        }
        let path = format!("/project-{}/{id}", chat.folder);
        self.projects.insert(path.clone(), upload.bytes.clone());
        upload.path = Some(path.clone());
        Outcome::Answered(json!({ "path": path }).to_string())
    }

    /// `upload.abort`.
    pub fn abort(&mut self, id: &str) -> Outcome {
        let upload = self.uploads.get(id);
        // The message needs it, perhaps only in a moment.
        let is_used = upload.is_some_and(|it| it.sent_with.is_some());
        assert!(!is_used, "{id} belongs to a message");
        // What lies in the project stays there. The phone doesn't know that it does when the answer got lost.
        let was_there = upload.is_some_and(|it| it.path.is_none());
        if was_there {
            self.uploads.remove(id);
        }
        self.seen.insert("aborted".to_owned());
        Outcome::Answered(json!({ "aborted": was_there }).to_string())
    }

    /// A message. `Ok` when the computer has taken it only now, with its answer.
    pub fn message(
        &mut self,
        chat: &Chat,
        chats: &[Chat],
        computer: &str,
        asks: &Value,
        (now, finds_out_late): (Millis, bool),
    ) -> Result<(Taken, Outcome), Outcome> {
        let id = asks["clientMessageId"].as_str().expect("an id").to_owned();
        let text = asks["text"].as_str().expect("a text").to_owned();
        let none = Vec::new();
        let parts = asks
            .get("parts")
            .map_or(&none, |it| it.as_array().expect("a list"));
        let uploads: Vec<&str> = parts
            .iter()
            .map(|part| part["attachment_id"].as_str().expect("an id"))
            .collect();
        let key = (computer.to_owned(), id.clone());
        let remembers = self.remembers;
        self.receipts
            .retain(|_, receipt| now - receipt.since < remembers);
        if let Some(receipt) = self.receipts.get(&key) {
            // Files are compared by their bytes. The computer keeps the digests also of uploads that are gone.
            let same_files = parts.iter().zip(&receipt.files).all(|(part, had)| {
                let its = self
                    .uploads
                    .get(part["attachment_id"].as_str().unwrap_or_default());
                part["filename"] == had.0.as_str()
                    && part["mime"] == had.1.as_str()
                    && its.is_none_or(|upload| upload.sha256 == had.2)
            });
            let is_same = receipt.text == text && parts.len() == receipt.files.len() && same_files;
            assert!(is_same, "client_message_id_conflict: {id}");
            self.seen.insert("duplicate".to_owned());
            return Err(Outcome::Answered(receipt.answer.to_string()));
        }
        if let Some(no) = self.is_not_here(chat, computer, asks) {
            return Err(no);
        }
        for upload in &uploads {
            self.upload(upload, computer, chats, now)?;
            if self.uploads[*upload].finished.is_none() {
                return Err(self.no("upload_not_finished", Value::Null));
            }
            if self.uploads[*upload].sent_with.is_some() {
                return Err(self.no("upload_sent", Value::Null));
            }
        }
        let takes = &chat.takes;
        let has_too_large = uploads.iter().any(|upload| {
            let upload = &self.uploads[*upload];
            let is_photo = upload.mime.starts_with("image/");
            is_photo && takes.photo.is_some_and(|most| upload.size > most)
        });
        let wrong = if uploads.is_empty() {
            None
        } else if !takes.files {
            Some("media_unsupported")
        } else if has_too_large {
            Some("media_too_large")
        } else if text.is_empty() && !takes.files_alone {
            Some("files_need_text")
        } else {
            None
        };
        if let Some(code) = wrong.filter(|_| !finds_out_late) {
            return Err(self.no(code, Value::Null));
        }
        let mut files = Vec::new();
        let mut bytes = Vec::new();
        for upload in uploads {
            let upload = self.uploads.get_mut(upload).expect("it's there");
            files.push((
                upload.name.clone(),
                upload.mime.clone(),
                upload.sha256.clone(),
            ));
            bytes.push(upload.bytes.clone());
            // A message that ends because of its files has never got them.
            if wrong.is_none() {
                upload.sent_with = Some(id.clone());
            }
        }
        let answer = json!({ "ok": true, "clientMessageId": id });
        let receipt = Receipt {
            since: now,
            text: text.clone(),
            files,
            answer: answer.clone(),
        };
        self.receipts.insert(key, receipt);
        let taken = Taken {
            text,
            parts: bytes,
            ends_because: wrong,
        };
        Ok((taken, Outcome::Answered(answer.to_string())))
    }
}

impl Upload {
    /// Its bytes were looked at and lie somewhere else by now.
    pub fn is_sealed(&self) -> bool {
        self.finished.is_some() || self.path.is_some()
    }
}

fn committed_now(upload: &Upload) -> Outcome {
    Outcome::Answered(json!({ "committed": upload.bytes.len() }).to_string())
}
