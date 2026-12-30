use crate::{AddressTrouble, Field, FieldTrouble, Kind, address, row::Website};

#[derive(Default)]
pub(crate) struct Draft {
    fields: Vec<Entry>,
    pub touched: bool,
}

struct Entry {
    text: String,
    saved: Option<Website>,
    left: bool,
}

impl Draft {
    pub fn from(websites: &[Website]) -> Self {
        Self {
            fields: websites
                .iter()
                .map(|site| Entry {
                    text: site.shown(),
                    saved: Some(site.clone()),
                    left: false,
                })
                .collect(),
            touched: false,
        }
    }

    pub fn change(&mut self, field: usize, text: String) -> bool {
        let Some(entry) = self.fields.get_mut(field) else {
            return false;
        };
        if entry.text == text {
            return false;
        }
        entry.text = text;
        self.touched = true;
        true
    }

    pub fn leave(&mut self, field: usize, kind: Kind, ports: bool, current: &[Website]) {
        if let Some(entry) = self.fields.get_mut(field) {
            entry.left = true;
            if let Ok(website) = entry.website(kind, ports, current) {
                entry.text = website.shown();
            }
        }
    }

    pub fn add(&mut self, max: usize) -> bool {
        if self.fields.len() >= max {
            return false;
        }
        self.fields.push(Entry {
            text: String::new(),
            saved: None,
            left: false,
        });
        self.touched = true;
        true
    }

    pub fn remove(&mut self, field: usize) -> bool {
        if self.fields.len() <= 1 || field >= self.fields.len() {
            return false;
        }
        self.fields.remove(field);
        self.touched = true;
        true
    }

    pub fn check(
        &self,
        kind: Kind,
        ports: bool,
        current: &[Website],
    ) -> (Vec<Field>, Option<Vec<Website>>) {
        let mut websites: Vec<Website> = Vec::new();
        let mut fields = Vec::new();
        for entry in &self.fields {
            let trouble = match entry.website(kind, ports, current) {
                Ok(site) if websites.iter().any(|other| other.same(&site)) => {
                    Some(FieldTrouble::Address(AddressTrouble::Twice))
                }
                Ok(site) => {
                    websites.push(site);
                    None
                }
                Err(FieldTrouble::Empty) if !entry.left => None,
                Err(trouble) => Some(trouble),
            };
            fields.push(Field {
                text: entry.text.clone(),
                trouble,
            });
        }
        (
            fields,
            (!websites.is_empty() && websites.len() == self.fields.len()).then_some(websites),
        )
    }
}

impl Entry {
    fn website(
        &self,
        kind: Kind,
        ports: bool,
        current: &[Website],
    ) -> Result<Website, FieldTrouble> {
        let matches = |site: &&Website| {
            let shown = site.shown();
            self.text == shown || self.text.strip_prefix("https://") == Some(shown.as_str())
        };
        if let Some(saved) = current.iter().find(matches) {
            return Ok(saved.clone());
        }
        if let Some(saved) = self.saved.as_ref().filter(matches)
            && matches!(
                (saved, kind),
                (Website::Api(_), Kind::ApiKey) | (Website::Login(_), Kind::Login)
            )
        {
            return Ok(saved.clone());
        }
        let cleaned = match kind {
            Kind::ApiKey => address::clean(&self.text, ports)
                .map(|result| result.map(|cleaned| Website::Api(cleaned.rule))),
            Kind::Login => address::clean_site(&self.text).map(|result| result.map(Website::Login)),
        };
        cleaned
            .ok_or(FieldTrouble::Empty)?
            .map_err(FieldTrouble::Address)
    }
}
