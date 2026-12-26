/// All words, in all languages.
pub static TABLE: ::sentences::Table<'static> = ::sentences::Table::new(
"page/answeredcomputerNobody answered.A computer that you didn’t name answered. answered.page/endsatIt ends on , in .page/keys-savedcountproviderNo keys are saved for One key is saved for  keys are saved for  in the Vault. keysRemove what you don’t use.Kasa içinde  için  anahtar kayıtlı. anahtarKullanmadıklarınızı kaldırın.page/maybenSome keys are old. keys are old.page/overIt’s over.It’s over since page/sign-in-overreasonendedtaken-backotherThe sign-in has ended.The sign-in was taken back.The sign-in is gone.page/startStart it on this computer.Start it on page/turnedwhowhom asked ,  tarafından soruldu.page/vaultsThe Vault’s doorpage/welcomenameWelcome back, Yeniden hoş geldiniz, ",
&[0,26,49,104,127,152,188,213,245,260],
&[0,13,0,1,12,0,0,0,0,0,13,2148139016,11,805502976,536870914,268435472,21,805306370,268435499,37,268435459,536870912,268435466,80,0,0,90,9,0,1,38,0,0,0,0,0,99,524290,8,268435467,101,553648128,268435461,112,570425344,268435457,117,0,0,118,15,0,2,63,88,0,0,0,0,133,327685,138,655368,17,805502976,1610612739,0,268435478,146,536870913,1073741827,268435477,168,536870913,268435460,536870912,268435476,189,536870913,268435470,209,3,536870912,268435461,223,2,268435484,228,8,268435469,256,536870913,268435463,269,536870912,268435475,276,3,536870912,268435464,295,2,268435491,303,338,10,0,1,116,0,0,0,0,0,348,2148139009,8,805437440,536870914,268435474,349,268435459,536870912,268435470,367,0,0,381,9,0,1,139,0,0,0,0,0,99,2148007938,10,805437440,536870914,268435468,390,268435461,268435474,402,553648128,268435457,117,0,0,420,17,0,1,171,0,0,0,0,0,437,262150,3,443,5,448,10,458,5,14,805502976,1879048194,443,5,268435478,463,1879048194,448,10,268435483,485,268435458,268435476,512,0,0,532,10,0,1,200,0,0,0,0,0,13,720904,10,805437440,2147483650,268435482,542,268435461,268435468,568,536870912,268435457,117,0,0,580,11,0,2,227,236,0,0,0,0,591,655363,594,655364,6,536870912,268435463,598,536870913,268435457,117,0,0,6,536870913,268435458,605,536870912,268435477,607,0,0,628,11,0,0,255,0,0,0,0,0,2,268435474,639,0,0,657,12,0,1,272,280,0,0,0,0,669,655364,5,268435470,673,536870912,268435457,117,0,0,5,268435479,687,536870912,268435457,117,0,0]);
/// The sentences of `page`, each as a function. The arguments come in the order of the alphabet.
#[allow(clippy::redundant_closure, clippy::too_many_arguments)]
pub mod page {
#[doc = "```text\nwelcome = Welcome back, { $name }.\n```"]
#[must_use]
pub fn welcome(language: ::sentences::Language, name: ::sentences::Filling) -> ::sentences::Sentence {
    super::TABLE.say(9, language, &[Some(name)]).says
}
#[doc = "```text\nkeys-saved = { $count ->\n        [0] No keys are saved for { $provider }\n        [one] One key is saved for { $provider }\n       *[other] { $count } keys are saved for { $provider }\n    } in the { -vault }.\n    .short = { NUMBER($count) } keys\n    .help = Remove what you don’t use.\n```"]
#[must_use]
pub fn keys_saved(language: ::sentences::Language, count: u64, provider: ::sentences::Filling) -> ::sentences::Said {
    super::TABLE.say(2, language, &[Some(::sentences::Filling::count(count)), Some(provider)])
}
#[doc = "```text\nturned = { $who } asked { $whom }.\n```"]
#[must_use]
pub fn turned(language: ::sentences::Language, who: ::sentences::Filling, whom: ::sentences::Filling) -> ::sentences::Sentence {
    super::TABLE.say(7, language, &[Some(who), Some(whom)]).says
}
#[doc = "```text\nends = It ends on { DAY($at) }, in { LEFT($at) }.\n```"]
#[must_use]
pub fn ends(language: ::sentences::Language, at: ::sentences::Millis) -> ::sentences::Sentence {
    super::TABLE.say(1, language, &[Some(::sentences::Filling::time(at))]).says
}
/// What `sign-in-over` chooses by `reason`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignInOverReason {
    /// `ended`
    Ended,
    /// `taken-back`
    TakenBack,
    /// `other`
    Other,
}
impl SignInOverReason {
    const fn word(self) -> &'static str {
        match self {
            Self::Ended => "ended",
            Self::TakenBack => "taken-back",
            Self::Other => "other",
        }
    }
}
#[doc = "```text\nsign-in-over = { $reason ->\n        [ended] The sign-in has ended.\n        [taken-back] The sign-in was taken back.\n       *[other] The sign-in is gone.\n    }\n```"]
#[must_use]
pub fn sign_in_over(language: ::sentences::Language, reason: SignInOverReason) -> ::sentences::Sentence {
    super::TABLE.say(5, language, &[Some(::sentences::Filling::choice(reason.word()))]).says
}
#[doc = "```text\nanswered = { $computer ->\n        [missing] Nobody answered.\n        [unnamed] A computer that you didn’t name answered.\n       *[other] { $computer } answered.\n    }\n```"]
#[must_use]
pub fn answered(language: ::sentences::Language, computer: Option<::sentences::Filling>) -> ::sentences::Sentence {
    super::TABLE.say(0, language, &[computer]).says
}
#[doc = "```text\nvaults = The { -vault(case: \"possessive\") } door\n```"]
#[must_use]
pub fn vaults(language: ::sentences::Language) -> ::sentences::Sentence {
    super::TABLE.say(8, language, &[]).says
}
#[doc = "```text\nstart = { $computer ->\n        [here] Start it on this computer.\n       *[other] Start it on { $computer }.\n    }\n```"]
#[must_use]
pub fn start(language: ::sentences::Language, computer: ::sentences::Where) -> ::sentences::Sentence {
    super::TABLE.say(6, language, &[Some(::sentences::Filling::place(computer))]).says
}
#[doc = "```text\nmaybe = { $n ->\n        [missing] Some keys are old.\n       *[other] { $n } keys are old.\n    }\n```"]
#[must_use]
pub fn maybe(language: ::sentences::Language, n: Option<::sentences::Filling>) -> ::sentences::Sentence {
    super::TABLE.say(3, language, &[n]).says
}
#[doc = "```text\nover = { $at ->\n        [missing] It’s over.\n       *[other] It’s over since { DAY($at) }.\n    }\n```"]
#[must_use]
pub fn over(language: ::sentences::Language, at: Option<::sentences::Millis>) -> ::sentences::Sentence {
    super::TABLE.say(4, language, &[at.map(|given| ::sentences::Filling::time(given))]).says
}
}
