use std::collections::HashMap;
use std::fmt::Formatter;
use egui::{Margin};
use serde::{Deserialize, Serialize};

pub const EMPTY : &'static str = "∅";

#[derive(Serialize, Deserialize, Debug)]
pub struct SoundChangeRule {
    sound_change_type: SoundChange,
    #[serde(skip)]
    regex: Option<fancy_regex::Regex>,
    from: String,
    to: String,
    context_before: String,
    context_after: String,
    additional_rules: HashMap<String, String>
}

impl SoundChangeRule {
    pub fn custom(from: String, to: String, context_before: String, context_after: String) -> Self {
        Self::new(SoundChange::Custom, from, to, context_before, context_after)
    }

    pub fn new(sound_change_type: SoundChange, from: String, to: String, context_before: String, context_after: String) -> Self {
        Self {
            sound_change_type,
            regex: None,
            from,
            to,
            context_before,
            context_after,
            additional_rules: Default::default(),
        }
    }

    pub fn split(&self) -> Vec<Self> {
        let from_split = self.from.split_whitespace().collect::<Vec<&str>>();
        let to_split = self.from.split_whitespace().collect::<Vec<&str>>();
        if from_split.len() != to_split.len() {
            panic!("Non-equal from -> to length: {self}");
        }
        let mut result = vec![];
        for i in 0..from_split.len() {
            result.push(
                Self::new(self.sound_change_type, from_split[i].to_string(), to_split[i].to_string(), self.context_before.clone(), self.context_after.clone())
            );
        }
        result
    }
}

impl std::fmt::Display for SoundChangeRule {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.format())
    }
}

pub struct BuildData {
    char_skip: String,
    vowels: String,
    rounded_vowels: String,
    unrounded_vowels: String,
}

pub struct BuildSettings {}

#[derive(Debug)]
struct EditableFields {
    from: bool,
    to: bool,
    context_before: bool,
    context_after: bool,
}

impl EditableFields {
    fn all_true() -> Self {
        Self {
            from: true,
            to: true,
            context_before: true,
            context_after: true,
        }
    }

    fn all_false() -> Self {
        Self {
            from: false,
            to: false,
            context_before: false,
            context_after: false,
        }
    }
}

pub enum ListEditResponse {
    None,
    Add,
    Remove(usize),
    Edit
}

impl SoundChangeRule {
    pub fn from_type(sound_change_type: SoundChange) -> Self {
        let mut base = Self {
            sound_change_type,
            regex: None,
            from: "".to_string(),
            to: "".to_string(),
            context_before: "".to_string(),
            context_after: "".to_string(),
            additional_rules: Default::default(),
        };

        match sound_change_type {

            // Deletions
            SoundChange::Syncope => {
                base.context_after = "#".to_string();
                base.to = EMPTY.to_string();
            }
            SoundChange::Aphaeresis => {
                base.context_before = "#".to_string();
                base.to = EMPTY.to_string();
            }

            // Insertions
            SoundChange::Prothesis => {
                base.from = EMPTY.to_string();
                base.context_before = '#'.to_string();
            }
            SoundChange::Paragoge => {
                base.from = EMPTY.to_string();
                base.context_after = '#'.to_string();
            }
            SoundChange::Anaptyxis => {
                base.from = EMPTY.to_string();
            }
            SoundChange::Excrescence => {
                base.from = EMPTY.to_string();
            }
            _ => {}
        }
        base
    }

    fn get_editability(&self) -> EditableFields {
        let mut base = EditableFields::all_true();
        match self.sound_change_type {
            SoundChange::None => { base = EditableFields::all_false(); }
            SoundChange::Syncope => {
                base.to = false;
                base.context_after = false;
            }
            SoundChange::Aphaeresis => {
                base.to = false;
                base.context_before = false;
            }
            SoundChange::Prothesis => {
                base.from = false;
                base.context_before = false;
            }
            SoundChange::Paragoge => {
                base.from = false;
                base.context_after = false;
            }
            SoundChange::Anaptyxis => {
                base.from = false;
            }
            SoundChange::Excrescence => {
                base.from = false;
            }
            _ => {  }
        }
        base
    }

    pub fn show(&mut self, ui: &mut egui::Ui, edit: bool) -> ListEditResponse {
            ui.horizontal(|ui| {
                if edit {
                    let editable = self.get_editability();

                    text_field(&mut self.from, editable.from).show(ui);
                    ui.label("➡️");
                    text_field(&mut self.to, editable.to).show(ui);
                    ui.label(" / ");
                    text_field(&mut self.context_before, editable.context_before)
                        .margin(Margin {
                            left: 4,
                            right: 0,
                            top: 2,
                            bottom: 2,
                        })
                        .show(ui);
                    ui.label("_");
                    text_field(&mut self.context_after, editable.context_after)
                        .margin(Margin {
                            left: 0,
                            right: 4,
                            top: 2,
                            bottom: 2,
                        })
                        .show(ui);

                    if ui.button("✅").clicked() {
                        return ListEditResponse::Add;
                    };
                } else {
                    ui.code(format!(" {} ", self.format()));
                    if ui.button("✏️").clicked() {}
                    if ui.button("❌").clicked() {
                        return ListEditResponse::Remove(0);
                    }
                }
                ListEditResponse::None
            }).inner
    }

    pub(crate) fn format(&self) -> String {
        let from = if self.from.is_empty() { EMPTY } else { self.from.as_str() };
        let to = if self.to.is_empty() { EMPTY } else { self.to.as_str() };
        let arrow = "→";
        if self.context_before.is_empty() && self.context_after.is_empty() {

            format!("{from} {arrow} {to}")
        } else {
            format!("{from} {arrow} {to} / {}_{}", self.context_before, self.context_after)
        }
    }

    /// Builds the regex for this rule.
    ///
    /// # Arguments
    ///
    /// * `build_data`: Data to fill placeholders.
    /// * `build_settings`: Settings for regex building.
    ///
    /// returns: ()
    pub fn build(&mut self, build_data: (), build_settings: ()) {
        let before = self.context_before.replace("#", "^");
        let after = self.context_after.replace("#", "$");
        let from = self.from.split_whitespace().enumerate().map(|(i, s)| {
            format!("(?<o{i}>{s})")
        }).collect::<Vec<_>>().join("|");
    }
}


pub use rule_selector::RuleSelector;
pub mod rule_selector {
    use egui::{Align, ComboBox, Margin};
    use crate::sound_change::rules::enums::*;
    use strum::IntoEnumIterator;
    use crate::parse::{build_groups, preprocess_diachronica, read_raw_groups};
    use crate::sound_change::rules::{ListEditResponse, SoundChangeRule};

    #[derive(Default, Debug)]
    pub struct RuleSelector {
        category: Category,
        sound_change: SoundChange,
        category_selected: bool,
        sound_change_selected: bool,
        rules: Vec<SoundChangeRule>,
        editing: Option<usize>
    }

    impl RuleSelector {
        pub fn show(&mut self, ui: &mut egui::Ui) {
            if ui.button("Preprocess Diachronica").clicked() {
                let _ = std::thread::spawn(|| {
                    preprocess_diachronica();
                });
            }
            if ui.button("Read Test").clicked() {
                for f in std::fs::read_dir("assets/diachronica/split").unwrap().filter_map(|r| r.ok()) {
                    let groups = read_raw_groups(f.path());
                    let groups = build_groups(&groups);
                }
            }
            ComboBox::from_label("Category")
                .selected_text(self.category.name())
                .show_ui(ui, |ui| {
                    for cat in Category::iter().filter(|v| *v != Category::None) {
                        if ui.selectable_value(&mut self.category, cat, cat.name()).clicked() {
                            self.category_selected = true;
                            self.sound_change = SoundChange::None;
                            self.rules.clear();
                        };
                    }
                });
            if self.category_selected {
                ComboBox::from_label("Sound Change")
                    .selected_text(self.sound_change.name())
                    .show_ui(ui, |ui| {
                        for s in self.category.sound_changes() {
                            if ui.selectable_value(&mut self.sound_change, *s, format!("{} ({})", s.name(), s.example())).clicked() {
                                self.sound_change_selected = true;
                                self.rules.push(SoundChangeRule::from_type(self.sound_change));

                            };
                        }
                    });
            }
            if self.sound_change_selected && self.category_selected {
                ui.horizontal(|ui| {
                    ui.label(self.sound_change.explanation());
                    ui.code(self.sound_change.example());
                });
            }

            let len = self.rules.len();
            let mut action =ListEditResponse::None;

            for (i, rule) in self.rules.iter_mut().enumerate() {
                let edit = if Some(i) == self.editing {
                    true
                } else {
                    i == len - 1
                };

                let r = egui::Frame::default().inner_margin(Margin {
                    left: 0,
                    right: 0,
                    top: 2,
                    bottom: 0,
                }).show(ui, |ui| {
                    rule.show(ui, edit)
                }).inner;

                match r {
                    ListEditResponse::None => {}
                    ListEditResponse::Add => { action = r }
                    ListEditResponse::Remove(_) => {
                        action = ListEditResponse::Remove(i);
                    }
                    ListEditResponse::Edit => { action = r;
                        self.editing = Some(i);
                    }
                }
            }

            match action {
                ListEditResponse::Add => {
                    self.rules.push(SoundChangeRule::from_type(self.sound_change))
                }
                ListEditResponse::Remove(index) => {
                    self.rules.remove(index);
                }
                ListEditResponse::Edit => {
                    let _ = self.rules.pop();
                }
                _ => {}
            }


            ui.with_layout(egui::Layout::right_to_left(Align::Min), |ui| {
                ui.add_enabled_ui(self.category_selected && self.sound_change_selected, |ui| {
                    ui.button("Save");
                });
            });
        }
    }
}

pub use enums::*;
use crate::utils::text_field;

pub mod enums {
    use serde::{Deserialize, Serialize};
    use strum_macros::EnumIter;

    #[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
    #[derive(Serialize, Deserialize)]
    pub enum SoundChange {
        #[default]
        None,
        Syncope,
        Apocope,
        Aphaeresis,
        Prothesis,
        Anaptyxis,
        Excrescence,
        Paragoge,
        NasalAssimilation,
        Palatalization,
        Nasalization,
        Raising,
        Lowering,
        Diphtongization,
        Monophtongization,
        IntervocalicVoicing,
        Spirantization,
        Rhotacism,
        FinalDevoicing,
        Affrication,
        Lengthening,
        Shortening,
        Gemination,
        Degemination,
        Metathesis,
        Haplology,
        Deaffrication,
        Custom
    }

    #[derive(Default, Debug, Clone, Copy, PartialEq, Eq, EnumIter)]
    #[derive(Serialize, Deserialize)]
    pub enum Category {
        #[default]
        None,
        Elision,
        Epenthesis,
        Assimilation,
        VowelShift,
        Lenition,
        Fortition,
        Quantity,
        Other,
    }

    impl SoundChange {
        pub fn name(&self) -> &'static str {
            match self {
                SoundChange::Syncope => "Syncope",
                SoundChange::Apocope => "Apocope",
                SoundChange::Aphaeresis => "Aphaeresis",
                SoundChange::Prothesis => "Prothesis",
                SoundChange::Anaptyxis => "Anaptyxis",
                SoundChange::Excrescence => "Excrescence",
                SoundChange::Paragoge => "Paragoge",
                SoundChange::NasalAssimilation => "Nasal Assimilation",
                SoundChange::Palatalization => "Palatalization",
                SoundChange::Nasalization => "Nasalization",
                SoundChange::Raising => "Vowel Raising",
                SoundChange::Lowering => "Vowel Lowering",
                SoundChange::Diphtongization => "Diphthongization",
                SoundChange::Monophtongization => "Monophthongization",
                SoundChange::IntervocalicVoicing => "Intervocalic Voicing",
                SoundChange::Spirantization => "Spirantization",
                SoundChange::Rhotacism => "Rhotacism",
                SoundChange::FinalDevoicing => "Final Devoicing",
                SoundChange::Affrication => "Affrication",
                SoundChange::Lengthening => "Lengthening",
                SoundChange::Shortening => "Shortening",
                SoundChange::Gemination => "Gemination",
                SoundChange::Degemination => "Degemination",
                SoundChange::Metathesis => "Metathesis",
                SoundChange::Haplology => "Haplology",
                SoundChange::Deaffrication => "Deaffrication",
                SoundChange::None => { "" }
                SoundChange::Custom => { "Custom"}
            }
        }

        pub fn simple_name(&self) -> &'static str {
            match self {
                SoundChange::Syncope => { "Interior Deletion" }
                SoundChange::Apocope => { "Final Deletion" }
                SoundChange::Aphaeresis => { "Initial Deletion" }
                SoundChange::Prothesis => { "Initial Insertion" }
                SoundChange::Anaptyxis => { "Interior Vowel Insertion" }
                SoundChange::Excrescence => { "Interior Consonant Insertion" }
                SoundChange::Paragoge => { "Final Insertion" }
                SoundChange::Spirantization => { "Fricativization" }
                SoundChange::Gemination => { "Consonant Doubling" }
                SoundChange::Degemination => { "Consonant Reduction" }
                SoundChange::Metathesis => { "Position Swap" }
                SoundChange::Haplology => { "Repeated Sequence Reduction" }
                _ => self.name(),
            }
        }

        pub fn example(&self) -> &'static str {
            match self {
                SoundChange::Syncope => { "atata ➡️ atta" }
                SoundChange::Apocope => { "tato ➡️ tat" }
                SoundChange::Aphaeresis => { "atata ➡️ tata" }
                SoundChange::Prothesis => { "tata ➡️ atata" }
                SoundChange::Anaptyxis => { "atta ➡️ atata " }
                SoundChange::Excrescence => { "amra ➡️ ambra" }
                SoundChange::Paragoge => { "tat ➡️ tata" }
                SoundChange::NasalAssimilation => { "np ➡️ mp" }
                SoundChange::Palatalization => { "k ➡️ tʃ | si ➡️ sji" }
                SoundChange::Nasalization => { "tan ➡️ tãn" }
                SoundChange::Raising => { "tet ➡️ tit" }
                SoundChange::Lowering => { "tut ➡️ tat" }
                SoundChange::Diphtongization => { "tat ➡️ taut" }
                SoundChange::Monophtongization => { "taut ➡️ tat" }
                SoundChange::IntervocalicVoicing => { "ata ➡️ ada" }
                SoundChange::Spirantization => { "atʃa ➡️ aʃa" }
                SoundChange::Rhotacism => { "VsV ➡️ VrV" }
                SoundChange::FinalDevoicing => { "tad ➡️ tat" }
                SoundChange::Affrication => { "ata ➡️ atʃa " }
                SoundChange::Lengthening => { "tat ➡️ ta:t" }
                SoundChange::Shortening => { "ta:t ➡️ tat" }
                SoundChange::Gemination => { "ata ➡️ atta" }
                SoundChange::Degemination => { "atta ➡️ ata" }
                SoundChange::Metathesis => { "asta ➡️ atsa" }
                SoundChange::Haplology => { "kakasa ➡️ kasa" }
                SoundChange::Deaffrication => { "atʃa ➡️ aʃa" }
                SoundChange::None => { "" }
                SoundChange::Custom => { ""}
            }
        }

        pub fn explanation(&self) -> &'static str {
            match self {
                SoundChange::None => { "" }
                SoundChange::Syncope => { "Deletion from interior (vowel) sound." }
                SoundChange::Apocope => { "Deletion from the end of the word." }
                SoundChange::Aphaeresis => { "Deletion of initial (vowel) sound." }
                SoundChange::Prothesis => { "Insertion of initial (vowel) sound." }
                SoundChange::Anaptyxis => { "Insertion of vowel between consonants." }
                SoundChange::Excrescence => { "Insertion of consonant between consonants." }
                SoundChange::Paragoge => { "Insertion of final (vowel) sound." }
                SoundChange::NasalAssimilation => { "Nasals agree in place with the following sound." }
                SoundChange::Palatalization => { "Velar/Alveolar to palato-alveolar before/after /i/ or /j/ or before front vowels. Or consonants are palatalized." }
                SoundChange::Nasalization => { "Nasalization of vowel before nasal consonant." }
                SoundChange::Raising => { "Low or mid vowels raise to mid or high vowels." }
                SoundChange::Lowering => { "High or mid vowels lower to mid or low vowels." }
                SoundChange::Diphtongization => { "Single vowel becomes diphtong." }
                SoundChange::Monophtongization => { "Dipthong becomes single vowel." }
                SoundChange::IntervocalicVoicing => { "Voicing between vowels." }
                SoundChange::Spirantization => { "Affricate or stop becomes a fricative." }
                SoundChange::Rhotacism => { "/s/ or /z/ goes to /r/, usually between vowels or glides" }
                SoundChange::FinalDevoicing => { "Word- or syllable-final sounds devoice." }
                SoundChange::Affrication => { "Consonant (usually stop or fricative) becomes an affricate" }
                SoundChange::Deaffrication => { "Affricate becomes a fricative" }
                SoundChange::Lengthening => { "(Vowel) sound lengthens" }
                SoundChange::Shortening => { "(Vowel) sound shortens" }
                SoundChange::Gemination => { "Double consonant is reduced to single." }
                SoundChange::Degemination => { "Single consonant is doubled" }
                SoundChange::Metathesis => { "Sound changes position" }
                SoundChange::Haplology => { "Repeated sequence get's simplified" }
                SoundChange::Custom => { "Custom change"}
            }
        }
    }

    impl Category {
        pub fn sound_changes(&self) -> &'static [SoundChange] {
            match self {
                Category::Elision => &[
                    SoundChange::Syncope,
                    SoundChange::Apocope,
                    SoundChange::Aphaeresis
                ],
                Category::Epenthesis => &[
                    SoundChange::Prothesis,
                    SoundChange::Anaptyxis,
                    SoundChange::Excrescence,
                    SoundChange::Paragoge
                ],
                Category::Assimilation => &[
                    SoundChange::NasalAssimilation,
                    SoundChange::Palatalization,
                    SoundChange::Nasalization,
                    SoundChange::IntervocalicVoicing,
                ],
                Category::VowelShift => &[
                    SoundChange::Raising,
                    SoundChange::Lowering,
                    SoundChange::Diphtongization,
                    SoundChange::Monophtongization
                ],
                Category::Lenition => &[
                    SoundChange::IntervocalicVoicing,
                    SoundChange::Spirantization,
                    SoundChange::Rhotacism,
                    SoundChange::Deaffrication,
                    SoundChange::Degemination,
                ],
                Category::Fortition => &[
                    SoundChange::FinalDevoicing,
                    SoundChange::Affrication,
                    SoundChange::Gemination,
                ],
                Category::Quantity => &[
                    SoundChange::Lengthening,
                    SoundChange::Shortening,
                    SoundChange::Gemination,
                    SoundChange::Degemination,
                ],
                Category::Other => &[
                    SoundChange::Metathesis,
                    SoundChange::Haplology
                ],
                Category::None => &[]
            }
        }

        pub fn name(&self) -> &'static str {
            match self {
                Category::Elision => { "Elision" }
                Category::Epenthesis => { "Epenthesis" }
                Category::Assimilation => { "Assimilation" }
                Category::VowelShift => { "Vowel Shift" }
                Category::Lenition => { "Lenition" }
                Category::Fortition => { "Fortition" }
                Category::Quantity => { "Quantity" }
                Category::Other => { "Other"}
                Category::None => { "" }
            }
        }
    }
}