//! What a chat takes in one message.

use chat_outbox::FileTrouble;
use upload_pieces::AttachmentLimits;

use crate::events::File;
use crate::limits::{FILES, ONE_FILE};

/// What a chat takes in one message. The [default](Self::default) is for a chat that has said nothing yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// So many photos.
    pub photos: u64,
    /// So many other files.
    pub files: u64,
    /// The bytes of all other files together, if the chat names them. Otherwise each file may have 20 MiB.
    pub files_bytes: Option<u64>,
    /// The bytes of one photo, if the chat names them. A photo is made to fit before it's sent.
    pub photo_bytes: Option<u64>,
    /// The longest side of a photo in pixels, if the chat names it. A photo is made to fit before it's sent.
    pub photo_side: Option<u64>,
}

impl Default for Limits {
    fn default() -> Self {
        AttachmentLimits::default().into()
    }
}

impl From<AttachmentLimits> for Limits {
    fn from(said: AttachmentLimits) -> Self {
        Self {
            photos: said.max_images.unwrap_or(FILES),
            files: said.max_files.unwrap_or(FILES),
            files_bytes: said.files_bytes,
            photo_bytes: said.image_bytes,
            photo_side: said.image_long_edge,
        }
    }
}

impl Limits {
    /// Whether these files can go in one message.
    ///
    /// A photo that is too large isn't refused here, because it's made smaller, and if that can't be done, it goes into the
    /// project.
    pub fn check<'a>(&self, files: impl IntoIterator<Item = &'a File>) -> Result<(), FileTrouble> {
        let (mut photos, mut others, mut bytes) = (0, 0, 0_u64);
        for file in files {
            let is_photo = file.mime.starts_with("image/");
            if is_photo {
                photos += 1;
            } else {
                others += 1;
                bytes = bytes.saturating_add(file.size);
            }
            let has_its_own_limit = is_photo || self.files_bytes.is_none();
            if has_its_own_limit && file.size > ONE_FILE {
                let limit = Some(ONE_FILE);
                return Err(FileTrouble::TooLarge { limit });
            }
        }
        if photos > self.photos || others > self.files {
            return Err(FileTrouble::TooMany);
        }
        if let Some(limit) = self.files_bytes.filter(|limit| bytes > *limit) {
            let limit = Some(limit);
            return Err(if others == 1 {
                FileTrouble::TooLarge { limit }
            } else {
                FileTrouble::TooLargeTogether { limit }
            });
        }
        Ok(())
    }
}
