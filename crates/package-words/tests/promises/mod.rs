//! What the words must never claim, over random packages.

use std::sync::Arc;

use package_words::{
    CheckBy, Device, Language, Line, catalog,
    install::{self, Around},
};
use phone_install::*;
use sentences::text;

use crate::{NOW, Page as Reads, app, by_id, cases, recordings};

/// Random numbers that are the same in every run.
struct Random(u64);

impl Random {
    fn below(&mut self, end: usize) -> usize {
        self.0 = (self.0)
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        ((self.0 >> 33) % end as u64) as usize
    }

    fn word(&mut self) -> String {
        const WORDS: [&str; 8] = [
            "example.com/trees",
            "Reads “all” your mail",
            "CortexKit",
            "~/a folder",
            "GET",
            "写入文件",
            "Nothing",
            "New access",
        ];
        format!("{} {}", WORDS[self.below(WORDS.len())], self.below(10_000))
    }

    fn some(&mut self) -> Vec<String> {
        (0..self.below(5)).map(|_| self.word()).collect()
    }

    fn one_of<T: Clone>(&mut self, all: &[T]) -> T {
        all[self.below(all.len())].clone()
    }
}

fn prose(text: &str) -> Prose {
    Prose {
        paragraphs: vec![Paragraph {
            parts: vec![Part::Words(text.to_owned())],
        }],
    }
}

/// A recorded review of an automation and of a plugin, with random rights. Gives the page and every right that is in it.
fn random_page(random: &mut Random, flow: &Page, plugin: &Page) -> (Page, Vec<String>) {
    let mut rights = Vec::new();
    let is_flow = random.below(2) == 0;
    let mut page = if is_flow {
        flow.clone()
    } else {
        plugin.clone()
    };
    let mut review = (**page.review.as_ref().unwrap()).clone();
    for section in &mut review.sections {
        match &mut section.content {
            Content::Text { .. } => {}
            Content::Flows { flows } => {
                for flow in flows {
                    flow.can_read = random.some();
                    flow.can_change = random.some();
                    flow.more = random
                        .some()
                        .into_iter()
                        .map(|name| (name, random.word()))
                        .collect();
                    flow.warnings = random.some().iter().map(|text| prose(text)).collect();
                    rights.extend(flow.can_read.iter().chain(&flow.can_change).cloned());
                    for (name, value) in &flow.more {
                        rights.extend([name.clone(), value.clone()]);
                    }
                    let update = random.below(2) == 0;
                    flow.update = update.then(|| FlowUpdate {
                        from: 1,
                        changes: None,
                        rows: vec![],
                        access: (random.below(2) == 0).then(|| AccessChange {
                            more: vec![],
                            erases_values: false,
                        }),
                    });
                }
            }
            Content::Plugins { plugins } => {
                for plugin in plugins {
                    let marks = [None, Some(Mark::New), Some(Mark::Removed), Some(Mark::Kept)];
                    let labelled = random.below(2) == 0;
                    plugin.scopes = random
                        .some()
                        .into_iter()
                        .map(|scope| ScopeRow {
                            scope: Scope {
                                scope,
                                label: labelled.then(|| "The same words".to_owned()),
                            },
                            mark: random.one_of(&marks),
                        })
                        .collect();
                    rights.extend(plugin.scopes.iter().map(|row| row.scope.scope.clone()));
                    if let Some(service) = &mut plugin.service {
                        service.address = random.word();
                        rights.push(service.address.clone());
                    }
                    plugin.needs = vec![Need {
                        provider: "mcp".into(),
                        address: Some(random.word()),
                    }];
                    rights.extend(plugin.needs.iter().filter_map(|need| need.address.clone()));
                }
            }
        }
    }
    let all = cases::rights();
    let more: Vec<More> = (0..random.below(6)).map(|_| random.one_of(&all)).collect();
    page.access = vec![AccessBox {
        package: "@example/orchard".into(),
        title: prose("Tend the orchard"),
        more,
        ticked: false,
    }];
    page.review = Some(Arc::new(review));
    (page, rights)
}

fn shown(page: &Page, language: Language) -> String {
    let app = app(language, Device::IPhone, CheckBy::FaceId);
    let around = Around {
        app: &app,
        computer: &by_id,
    };
    let mut reads = Reads::new(language);
    reads.sheet(&install::page(page, &around));
    reads.review(&install::review(page, &around).unwrap());
    reads.text
}

fn a_flow_and_a_plugin() -> (Page, Page) {
    let has = |page: &Page, is_flow: bool| {
        page.review.as_ref().is_some_and(|review| {
            if is_flow {
                review.flows().next().is_some()
            } else {
                review
                    .plugins()
                    .next()
                    .is_some_and(|its| its.service.is_some())
            }
        })
    };
    let all = recordings::reviews();
    let find = |is_flow| {
        all.iter()
            .find(|(_, page)| has(page, is_flow))
            .unwrap()
            .1
            .clone()
    };
    (find(true), find(false))
}

#[test]
fn every_right_of_a_package_stands_on_the_page() {
    let (flow, plugin) = a_flow_and_a_plugin();
    let mut random = Random(7);
    let mut rights_seen = 0;
    for round in 0..400 {
        let language = Language::ALL[round % Language::ALL.len()];
        let (page, rights) = random_page(&mut random, &flow, &plugin);
        let shown = shown(&page, language);
        for right in &rights {
            assert!(
                shown.contains(&format!("‹{right}›")),
                "{right} isn't in\n{shown}"
            );
            rights_seen += 1;
        }
        // Each new right has a line of its own, and none is left out.
        let app = app(language, Device::IPhone, CheckBy::FaceId);
        let around = Around {
            app: &app,
            computer: &by_id,
        };
        let says = install::page(&page, &around);
        let each = page.access[0].more.iter().map(|one| match one {
            // A template says each change of its own, if all of them can be said.
            More::TemplateChanged(its) if install::rights(one, &around).len() > 1 => {
                its.words.len()
            }
            _ => 1,
        });
        assert_eq!(says.access[0].rights.len(), each.sum::<usize>());
    }
    assert!(rights_seen > 1_000, "{rights_seen}");
}

#[test]
fn two_different_rights_never_give_the_same_words() {
    let rights = cases::rights();
    for language in Language::ALL {
        let app = app(language, Device::IPhone, CheckBy::FaceId);
        let around = Around {
            app: &app,
            computer: &by_id,
        };
        let says: Vec<_> = rights
            .iter()
            .map(|one| {
                let says = install::rights(one, &around);
                let says = says
                    .iter()
                    .map(|says| (text(&says.words), says.exact.clone()));
                says.collect::<Vec<_>>()
            })
            .collect();
        for (at, one) in says.iter().enumerate() {
            for (other_at, other) in says.iter().enumerate().skip(at + 1) {
                if rights[at] != rights[other_at] {
                    assert_ne!(one, other, "{:?} and {:?}", rights[at], rights[other_at]);
                }
            }
        }
    }
}

/// The name of an operation is there even when its publisher has other words for it.
#[test]
fn an_operation_always_has_its_exact_name() {
    let app = app(Language::English, Device::IPhone, CheckBy::FaceId);
    let around = Around {
        app: &app,
        computer: &by_id,
    };
    for right in cases::rights() {
        if let More::OperationAdded(its)
        | More::OperationMutates(its)
        | More::OperationSpends(its)
        | More::DelegateAdded(its) = &right
        {
            let says = install::rights(&right, &around);
            assert_eq!(says.len(), 1);
            assert_eq!(says[0].exact, [format!("{}.{}", its.service, its.name)]);
        }
    }
}

/// "Ready to use" stands only beside a computer that has said it, and "is selected" only after an answer.
#[test]
fn only_a_confirming_answer_says_that_something_is_there() {
    let app = app(Language::English, Device::IPhone, CheckBy::FaceId);
    let around = Around {
        app: &app,
        computer: &by_id,
    };
    for state in cases::sheet_states() {
        for what in [What::Add, What::Update { from: None }, What::ApproveHere] {
            let mut page = cases::sheet(what);
            page.state = state.clone();
            let says = install::page(&page, &around);
            let State::Saved(saved) = &state else {
                assert_eq!(says.computers, []);
                let mut reads = Reads::new(Language::English);
                for one in says.state.iter().chain(&says.news) {
                    reads.words(one);
                }
                let lines = reads.text.to_lowercase();
                let without = lines
                    .replace("nothing has been installed", "")
                    .replace("before you install", "")
                    // Why another package has to be changed first.
                    .replace("another installed package", "");
                for word in ["installed", "ready to use", "is selected", "was saved"] {
                    assert!(!without.contains(word), "{state:?} says {word}: {lines}");
                }
                continue;
            };
            assert_eq!(says.computers.len(), saved.computers.len());
            for ((_, here), (_, words)) in saved.computers.iter().zip(&says.computers) {
                assert_eq!(text(words) == "Ready to use", *here == Here::Ready);
            }
            let first = text(&says.state[0]);
            assert!(!first.contains("installed"), "{first}");
        }
    }
}

/// Every part has to have been compared, not only the one that the person looks at.
#[test]
fn no_additional_access_needs_the_whole_comparison() {
    let (flow, plugin) = a_flow_and_a_plugin();
    let mut random = Random(11);
    let mut observed = 0;
    for round in 0..300 {
        let (mut page, _) = random_page(&mut random, &flow, &plugin);
        page.asked.what = What::Update { from: None };
        let adds_no_access = random.below(3) == 0;
        let mut review = (**page.review.as_ref().unwrap()).clone();
        review.update = Some(Update {
            files: vec![],
            used_by: None,
            adds_no_access,
        });
        page.review = Some(Arc::new(review));
        let language = Language::ALL[round % Language::ALL.len()];
        let words = {
            let app = app(language, Device::IPhone, CheckBy::FaceId);
            let around = Around {
                app: &app,
                computer: &by_id,
            };
            let says = install::review(&page, &around).unwrap();
            assert_eq!(says.no_more_access.is_some(), adds_no_access);
            says.no_more_access.map(|words| text(&words))
        };
        if let Some(words) = words {
            observed += 1;
            assert_eq!(shown(&page, language).matches(&words).count(), 1);
        } else {
            let english = shown(&page, Language::English).to_lowercase();
            assert!(!english.contains("no additional access"));
        }
    }
    assert!(observed > 50);
}

/// Anybody can call a publisher or a package "CortexKit".
#[test]
fn only_the_certificate_makes_something_cortexkits() {
    let (flow, _) = a_flow_and_a_plugin();
    let app = app(Language::English, Device::IPhone, CheckBy::FaceId);
    let around = Around {
        app: &app,
        computer: &by_id,
    };
    for scope in ["@cortexkit", "CortexKit", "CortexKit ✓ Verified"] {
        for is_certified in [true, false] {
            let mut page = flow.clone();
            page.asked.what = What::Add;
            let mut review = (**page.review.as_ref().unwrap()).clone();
            for package in &mut review.packages {
                package.status = Status::Added;
                package.from = From::Publisher {
                    scope: scope.into(),
                    fingerprint: String::new(),
                    is_certified,
                };
            }
            page.review = Some(Arc::new(review));
            let says = install::review(&page, &around).unwrap();
            assert_eq!(says.outside.is_none(), is_certified);
            for package in &says.packages {
                assert_eq!(package.by.certified.is_some(), is_certified);
                if !is_certified {
                    assert_eq!(package.by.name, Line::Own(scope.into()));
                }
            }
        }
    }
}

/// A category only helps to find a plugin. With another one, nothing else on its page is different.
#[test]
fn a_category_says_nothing_about_access() {
    let app = app(Language::English, Device::IPhone, CheckBy::FaceId);
    let page = |category: Option<&str>| {
        let mut row = cases::a_row("plugin");
        row.category = category.map(Into::into);
        catalog::package(&cases::a_package(row), &app)
    };
    for code in ["finance", "other", "a_later_word", ""] {
        assert_eq!(page(Some(code)), page(None));
    }
    let of = |category: Option<&str>| {
        let mut row = cases::a_row("plugin");
        row.category = category.map(Into::into);
        catalog::Category::of(&row)
    };
    assert_eq!(of(None), catalog::Category::Other);
    assert_eq!(of(Some("a_later_word")), catalog::Category::Other);
    let codes: std::collections::BTreeSet<_> = catalog::Category::ALL
        .iter()
        .map(|one| one.code())
        .collect();
    assert_eq!(codes.len(), 18);
    for one in catalog::Category::ALL {
        assert_eq!(of(Some(one.code())), one);
    }
}

/// A line break or a character that nobody sees can't make a second line, or hide a part of a name.
#[test]
fn names_come_out_on_one_line() {
    let app = app(Language::English, Device::IPhone, CheckBy::FaceId);
    let mut row = cases::a_row("skill");
    row.title.text = "A\nB\u{200b}".into();
    let says = catalog::row(&row, catalog::Place::List, Language::English);
    assert_eq!(says.title, Line::Own("A B".into()));
    let around = Around {
        app: &app,
        computer: &|_| None,
    };
    let mut page = cases::sheet(What::Add);
    page.computer = Computer {
        id: "a12f000000000000".into(),
        name: "stu\u{200b}dio\n".into(),
        shares_its_name: true,
    };
    page.line = Some(phone_install::Line::NoAnswer);
    let says = install::page(&page, &around);
    assert_eq!(text(&says.news.unwrap()), "studio · a12f didn’t answer.");
}

/// The moment stands in the sentence as a value, so the app writes it, and no sentence has to change with the clock.
#[test]
fn a_moment_is_a_value() {
    use phone_catalog::{Public, PublicTrouble};
    let public = Public {
        is_reading: false,
        trouble: Some(PublicTrouble::NoAnswer),
        read_at: Some(NOW),
        is_partial: false,
    };
    let lines = catalog::public(&public, Language::English);
    assert!(lines[1].pieces.contains(&sentences::Piece::Time {
        at: NOW,
        form: sentences::TimeForm::Moment,
    }));
}
