//! What is different between a review and the one that was on the page before.

use std::collections::BTreeSet;

use crate::flow::Flow;
use crate::plugin::Plugin;
use crate::review::{Content, Package, Review};

/// A package that isn't the same in two reviews.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    /// Its name.
    pub package: String,
    /// What is different, in the order in which it matters.
    pub aspects: Vec<Aspect>,
}

/// Something that can be different about a package.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Aspect {
    /// The package is only in one of the two, something else would happen to it, or something else brings it along.
    Package,
    /// Its version, or the one that is there now.
    Version,
    /// Who has published it.
    Publisher,
    /// What it may read, change, reach or ask for, and who keeps their access.
    Access,
    /// What the person has to know first.
    Warnings,
    /// Its files or its program.
    Files,
    /// The skills within it.
    Skills,
    /// The sign-ins that it needs.
    SignIns,
    /// What there is to choose.
    Choices,
    /// Who uses it.
    UsedBy,
    /// Whether it could be checked.
    Checks,
    /// Its title, and what its author says about it.
    Words,
}

/// All that a review says about one package.
struct Said<'a> {
    review: &'a Review,
    name: &'a str,
}

impl<'a> Said<'a> {
    fn package(&self) -> Option<&'a Package> {
        self.review.package(self.name)
    }

    fn flow(&self) -> Option<&'a Flow> {
        self.review.flows().find(|flow| flow.package == self.name)
    }

    fn plugin(&self) -> Option<&'a Plugin> {
        let mut plugins = self.review.plugins();
        plugins.find(|plugin| plugin.package == self.name)
    }

    fn is_subject(&self) -> bool {
        self.review.subject.name == self.name
    }

    /// Whether two reviews say the same about it. Each row here is something that the page shows.
    fn is_same(&self, other: &Self, aspect: Aspect) -> bool {
        macro_rules! same {
            ($of:ident => $what:expr) => {{
                let what = |$of: &Self| $what;
                what(self) == what(other)
            }};
        }
        match aspect {
            Aspect::Package => {
                same!(it => it.package().map(|its| {
                    (its.kind.clone(), std::mem::discriminant(&its.status), its.parents.clone(),
                        its.needs_approval_here)
                })) && same!(it => it.flow().map(|flow| flow.is_present))
                    && same!(it => (it.is_subject(), it.is_subject().then(|| it.review.proposal.clone())))
            }
            Aspect::Version => {
                same!(it => it.package().map(|its| (its.version.clone(), its.status.clone())))
                    && same!(it => it.flow().map(|flow| flow.update.as_ref().map(|update| update.from)))
                    && same!(it => it.plugin().map(|its| its.update.as_ref().map(|update| update.from.clone())))
                    && same!(it => {
                        // Also where a module names it.
                        let of = it.review.covered().filter(|(_, name, _)| *name == it.name);
                        of.map(|(.., version)| version.to_owned()).collect::<Vec<_>>()
                    })
            }
            Aspect::Publisher => same!(it => it.package().map(|its| its.from.clone())),
            Aspect::Access => {
                same!(it => it.flow().map(|flow| {
                    let update = flow.update.as_ref();
                    (flow.can_read.clone(), flow.can_change.clone(), flow.more.clone(),
                        update.map(|update| (update.rows.clone(), update.access.clone())))
                })) && same!(it => it.plugin().map(|its| {
                    let update = its.update.as_ref();
                    (its.service.clone(), its.scopes.clone(),
                        update.map(|update| (update.keeps_access, update.rows.clone())))
                }))
            }
            Aspect::Warnings => {
                same!(it => it.flow().map(|flow| flow.warnings.clone()))
                    && same!(it => it.plugin().map(|its| its.warnings.clone()))
            }
            Aspect::Files => {
                same!(it => it.flow().map(|flow| {
                    let source = &flow.source;
                    (source.language.clone(), source.bytes, source.digest.clone())
                })) && same!(it => {
                    let mut files = it.review.update.iter().flat_map(|update| &update.files);
                    files.find(|files| files.package == it.name).cloned()
                })
            }
            Aspect::Skills => same!(it => it.package().map(|its| its.skills.clone())),
            Aspect::SignIns => same!(it => {
                let all = it.review.sign_ins.iter().flat_map(|sign_in| {
                    let its = sign_in.needed_by.iter().filter(|by| by.package == it.name);
                    its.map(|by| (sign_in.need.clone(), by.clone()))
                });
                (all.collect::<Vec<_>>(), it.plugin().map(|its| its.needs.clone()))
            }),
            Aspect::Choices => same!(it => {
                let its = it.review.choices.iter().filter(|choices| choices.is_for(it.name));
                its.cloned().collect::<Vec<_>>()
            }),
            Aspect::UsedBy => same!(it => {
                let used_by = it.review.update.as_ref().and_then(|update| update.used_by.as_ref());
                used_by.map(|used_by| {
                    let users = used_by.users.iter().filter(|user| user.package == it.name);
                    (users.cloned().collect::<Vec<_>>(), it.is_subject().then_some(used_by.total))
                })
            }),
            Aspect::Checks => same!(it => {
                let its = it.review.not_checked.iter().filter(|row| row.package == it.name);
                (its.cloned().collect::<Vec<_>>(), it.is_subject().then_some(it.review.is_complete))
            }),
            Aspect::Words => {
                same!(it => it.package().map(|its| its.summary.clone()))
                    && same!(it => it.is_subject().then(|| it.review.subject.clone()))
                    && same!(it => it.flow().map(|flow| {
                        (flow.title.clone(), flow.purpose.clone(), flow.runs.clone(), flow.explanation.clone(),
                            flow.update.as_ref().map(|update| update.changes.clone()))
                    }))
                    && same!(it => {
                        let of = it.review.covered().filter(|(_, name, _)| *name == it.name);
                        let sections = of.map(|(at, ..)| {
                            let section = &it.review.sections[at];
                            let text = match &section.content {
                                Content::Text { text, .. } => Some(text.clone()),
                                Content::Flows { .. } | Content::Plugins { .. } => None,
                            };
                            (section.module.clone(), section.label.clone(), text)
                        });
                        sections.collect::<Vec<_>>()
                    })
            }
        }
    }
}

const ALL: [Aspect; 12] = [
    Aspect::Package,
    Aspect::Version,
    Aspect::Publisher,
    Aspect::Access,
    Aspect::Warnings,
    Aspect::Files,
    Aspect::Skills,
    Aspect::SignIns,
    Aspect::Choices,
    Aspect::UsedBy,
    Aspect::Checks,
    Aspect::Words,
];

/// Every package that isn't the same, in the order of the new review, and then those that are gone.
pub(crate) fn between(before: &Review, after: &Review) -> Vec<Difference> {
    let of = |review: &Review| {
        let packages = review.packages.iter().map(|package| package.name.clone());
        // One that couldn't be checked, or a list for a package that isn't there, is still about something.
        let not_checked = review.not_checked.iter().map(|row| row.package.clone());
        let choices = review.choices.iter().flat_map(|choices| &choices.packages);
        let choices = choices.map(|(name, _)| name.clone());
        let covered: Vec<String> = (review.covered())
            .map(|(_, name, _)| name.to_owned())
            .collect();
        (std::iter::once(review.subject.name.clone()))
            .chain(packages)
            .chain(not_checked)
            .chain(choices)
            .chain(covered)
            .collect::<Vec<_>>()
    };
    let mut seen = BTreeSet::new();
    let names = of(after).into_iter().chain(of(before));
    let names = names
        .filter(|name| seen.insert(name.clone()))
        .collect::<Vec<_>>();
    let mut all = Vec::new();
    for package in names {
        let said = |review| Said {
            review,
            name: &package,
        };
        let (old, new) = (said(before), said(after));
        let is_other = |aspect: &Aspect| !new.is_same(&old, *aspect);
        let aspects: Vec<Aspect> = ALL.into_iter().filter(is_other).collect();
        if !aspects.is_empty() {
            all.push(Difference { package, aspects });
        }
    }
    all
}
