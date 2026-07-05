pub(crate) mod rules;

use egui::Ui;
use fancy_regex::Captures;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt::{Display, Formatter};

const ALL_VOWELS: &'static str = "iyɨʉɯuɪʏʊeøɘɵɤoəɛœɜɞʌɔæɐaɶɑɒ";
const ROUNDED_VOWELS: &'static str = "yʉuʏøɵoœɞɔɶɒ";
const UNROUNDED: &'static str = "iɨɯɪʊeɘɤəɛɜʌæɐaɑ";

#[derive(Debug, PartialEq, Eq, Clone, strum_macros::IntoStaticStr)]
pub enum RuleSelector {
    None,
    SimpleChange {
        mapping: Vec<(String, String)>,
        before: String,
        after: String,
    },
    NucleusDelete {
        kind: NucleusDeleteKind,
    },
}

#[derive(
    Debug, PartialEq, Eq, Copy, Clone, strum_macros::IntoStaticStr, Serialize, Deserialize,
)]
pub enum NucleusDeleteKind {
    MiddleSyllable,
    BeforeStress,
}

impl RuleSelector {
    pub(crate) fn show(&mut self, ui: &mut Ui) {
        match self {
            RuleSelector::None => (),
            RuleSelector::SimpleChange {
                mapping,
                before,
                after,
            } => {
                ui.vertical(|ui| {
                    if mapping.is_empty() {
                        mapping.push((String::new(), String::new()));
                    }
                    let mut remaining = mapping.len();
                    mapping.retain(|(before, after)| {
                        remaining -= 1;
                        if remaining > 0 {
                            ui.horizontal(|ui| {
                                ui.code(before);
                                ui.code(after);
                                !ui.button("X").clicked()
                            })
                            .inner
                        } else {
                            true
                        }
                    });
                    ui.horizontal(|ui| {
                        let last = mapping.last_mut().unwrap();
                        ui.add(egui::TextEdit::singleline(&mut last.0).desired_width(20.));
                        ui.add(egui::TextEdit::singleline(&mut last.1).desired_width(20.));
                        if ui.button("✔").clicked() {
                            mapping.push((String::new(), String::new()));
                        };
                    });
                    ui.horizontal(|ui| {
                        ui.label("Before:");
                        ui.text_edit_singleline(before)
                    });
                    ui.horizontal(|ui| {
                        ui.label("After:");
                        ui.text_edit_singleline(after)
                    });
                });
            }
            &mut RuleSelector::NucleusDelete { .. } => {}
        }
    }
}

impl RuleSelector {
    pub(crate) fn build(&self) -> SubRule {
        match self {
            RuleSelector::None => SubRule::None,
            RuleSelector::SimpleChange {
                mapping,
                before,
                after,
            } => {
                let mut mapping = mapping.clone();

                mapping.retain(|(k, v)| !(k.trim_ascii().is_empty() && v.trim_ascii().is_empty()));
                SubRule::SimpleChange {
                    mapping,
                    before: if before.is_empty() {
                        None
                    } else {
                        Some(before.clone())
                    },
                    after: if after.is_empty() {
                        None
                    } else {
                        Some(after.clone())
                    },
                }
            }
            RuleSelector::NucleusDelete { kind } => SubRule::NucleusDelete { kind: *kind },
        }
    }

    pub fn name(&self) -> &'static str {
        self.into()
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Rule {
    pub(crate) sub_rule: SubRule,
    #[serde(skip)]
    pub(crate) regex: Option<fancy_regex::Regex>,
}

impl Rule {
    pub fn from_sub_rule(sub_rule: SubRule) -> Self {
        Self {
            sub_rule,
            regex: None,
        }
    }

    pub fn build_regex(&mut self, groups: &HashMap<String, String>, skips: &str) {
        self.regex = self.sub_rule.build_regex(groups, skips)
    }

    pub fn apply(&mut self, input: String, groups: &HashMap<String, String>, skips: &str) -> String {
        if self.regex.is_none() {
            self.build_regex(groups, skips);
        }
        let re = self.regex.as_ref().unwrap();
        self.sub_rule.apply(input, re, skips)
    }
}

#[derive(Debug, strum_macros::IntoStaticStr, Serialize, Deserialize)]
pub enum SubRule {
    None,
    SimpleChange {
        mapping: Vec<(String, String)>,
        before: Option<String>,
        after: Option<String>,
    },
    NucleusDelete {
        kind: NucleusDeleteKind,
    },
}

impl Display for SubRule {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            SubRule::SimpleChange {
                mapping,
                before,
                after,
            } => {
                let first = format!(
                    "{}→ {}",
                    mapping
                        .iter()
                        .map(|(v, _)| v.clone())
                        .collect::<Vec<String>>()
                        .join(" "),
                    mapping
                        .iter()
                        .map(|(_, v)| v.clone())
                        .collect::<Vec<String>>()
                        .join(" ")
                );
                if before.is_none() && after.is_none() {
                    write!(f, "{}", first)
                } else {
                    write!(
                        f,
                        "{}/ {}_{}",
                        first,
                        before.as_ref().map(|v| v.to_string()).unwrap_or_default(),
                        after.as_ref().map(|v| v.to_string()).unwrap_or_default()
                    )
                }
            }
            _ => write!(f, "NOT IMPLEMENTED"),
        }
    }
}

fn expand_groups(input: &str, groups: &HashMap<String, String>) -> String {
    let mut result = input.to_string();
    for (c, g) in groups {
        result = result.replace(
            &format!("^{}", c),
            &format!("[^{}]", g),
        );
        result = result.replace(&format!("{}", c), &format!("[{}]", g));
    }
    result
}

pub fn default_groups() -> HashMap<String, String> {
    [
        ("V".to_owned(), ALL_VOWELS.to_string()),
        ("{rounded}".to_owned(), ROUNDED_VOWELS.to_string()),
        ("{unrounded}".to_owned(), UNROUNDED.to_string()),
    ].into_iter().collect()
}

pub fn default_skips() -> &'static str {
    // ".'ˈ,ˌ"
    ".'"
}

fn add_char_skips(input: &str, skips: &str) -> String {
    let to_skip = format!("[{}]*", regex::escape(skips));
    let tokenize_re = fancy_regex::Regex::new(r"(\[[^\]]*\])|.").unwrap();
    format!(
        "{}{}{}",
        to_skip,
        tokenize_re.replace_all(input, |caps: &Captures<'_>| {
            if let Some(bracketed) = caps.get(1) {
                format!("{}{}", bracketed.as_str(), to_skip)
            } else {
                format!("{}{}", regex::escape(&caps[0]), to_skip)
            }
        }),
        to_skip
    )
}

fn preprocess_front_back(input: &str, groups: &HashMap<String, String>, skips: &str) -> String {
    add_char_skips(&expand_groups(input, groups), skips)
}

fn create_look(input: &str, groups: &HashMap<String, String>, skips: &str, after: bool) -> String {
    let preprocessed = preprocess_front_back(input, groups, skips);
    format!(
        "(?<{}>{preprocessed})",
        if after { "after" } else { "before" }
    )
}

fn create_before_after(
    input: &Option<String>,
    groups: &HashMap<String, String>,
    skips: &str,
    after: bool,
) -> String {
    input
        .as_ref()
        .map(|v| create_look(v, groups, skips, after))
        .unwrap_or_default()
}

impl SubRule {
    pub fn name(&self) -> &'static str {
        self.into()
    }

    pub fn build_regex(
        &mut self,
        groups: &HashMap<String, String>,
        skips: &str,
    ) -> Option<fancy_regex::Regex> {
        match self {
            SubRule::SimpleChange {
                mapping,
                before,
                after,
            } => {
                mapping.retain(|(k, v)| !(k.trim_ascii().is_empty() && v.trim_ascii().is_empty())); // TODO: Remove after development
                let front = create_before_after(before, groups, skips, false);
                let back = create_before_after(after, groups, skips, true);
                let keys: Vec<String> = mapping
                    .iter()
                    .map(|(from, _)| add_char_skips(from, skips))
                    .collect();
                let targets_pattern = format!("(?<middle>{})", keys.join("|"));
                let re_string = format!("{}{}{}", front, targets_pattern, back);
                fancy_regex::Regex::new(&re_string).ok()
            }
            SubRule::NucleusDelete { kind } => match kind {
                NucleusDeleteKind::MiddleSyllable => {
                    todo!()
                }
                NucleusDeleteKind::BeforeStress => {
                    let vowels = ALL_VOWELS;
                    let replace_long = true;
                    let long_replace = if replace_long { ":?" } else { "" };
                    let skip_long = if replace_long { "" } else { ":" };
                    let stress = "'";
                    let re_str = format!(
                        "(?<preS>\\.?)(?<preC>[^{vowels}.]+)[{vowels}]+{long_replace}(?<postC>[^{vowels}.{skip_long}]*)(?<postS>\\.)(?<stress>{stress})"
                    );
                    fancy_regex::Regex::new(&re_str).ok()
                }
            },
            x => panic!("Regex build not implemented: {}", x.name()),
        }
    }

    pub fn apply(&self, input: String, re: &fancy_regex::Regex, skips: &str) -> String {
        match self {
            SubRule::SimpleChange { mapping, .. } => {
                let output = re
                    .replace_all(&input, |caps: &Captures<'_>| {
                        let before = caps
                            .name("before")
                            .map(|v| v.as_str().to_string())
                            .unwrap_or_default();
                        let after = caps
                            .name("after")
                            .map(|v| v.as_str().to_string())
                            .unwrap_or_default();

                        let matched_str = &caps["middle"];

                        let middle = mapping
                            .iter()
                            .find(|(from, _)| {
                                let cleaned_str: String = matched_str
                                    .chars()
                                    .filter(|c| !skips.contains(*c))
                                    .collect();

                                from.as_str() == cleaned_str
                            })
                            .map(|(_, to)| to.to_string())
                            .unwrap_or_else(|| matched_str.to_string());
                        format!("{before}{middle}{after}")
                    })
                    .into_owned();

                output
            }
            SubRule::NucleusDelete { .. } => { let result = re
                .replace_all(&input, |caps: &Captures<'_>| {
                    let pre_c = &caps["preC"];
                    let post_c = &caps["postC"];
                    let stress = &caps["stress"];

                    format!("{pre_c}.{stress}{post_c}")
                })
                .to_string();
                if result.chars().filter(|c| *c == '.').count() == 1 || result.chars().filter(|c| *c == '\'').count() == 1 {
                    result.replace(".","").replace("'","")
                } else {
                    result
                }
            },
            _ => input,
        }
    }
}
