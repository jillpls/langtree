use std::collections::HashMap;
use eframe::epaint::Color32;
use egui::TextEdit;

pub fn text_field(value: &'_ mut String, editable: bool) -> TextEdit<'_> {
    let mut r = TextEdit::singleline(value).clip_text(false).desired_width(20.).interactive(editable);
    if !editable {
        r = r.background_color(Color32::from_gray(50).gamma_multiply(0.05));
    }
    r
}

pub struct HtmlMappings {
    pub subscript: HashMap<String, String>,
    pub superscript: HashMap<String, String>,
}

impl HtmlMappings {
    pub fn read() -> HtmlMappings {
        let (subscript, superscript) = (subscript_mapping(), superscript_mapping());
        Self { subscript, superscript }
    }
}

fn read_mapping(path: impl AsRef<std::path::Path>) -> HashMap<String, String> {
    let mut reader = csv::Reader::from_path(path).unwrap();
    let mut result = HashMap::new();
    for r in reader.records() {
        let Ok(record) = r else { continue };
        if record.len() != 2 { continue }
        result.insert(record[0].trim().to_string(), record[1].trim().to_string());
    }
    result
}

fn subscript_mapping() -> HashMap<String, String> {
    read_mapping("assets/subscript_mapping.csv")
}

fn superscript_mapping() -> HashMap<String, String> {
    read_mapping("assets/superscript_mapping.csv")
}

fn replace_group_with_mapping(regex: &fancy_regex::Regex, input: &str, mapping: &HashMap<String, String>) -> String {
    regex.replace_all(input, |caps: &fancy_regex::Captures| {
        let char = &caps[1];
        mapping.get(char).cloned().unwrap_or(char.to_string())
    }).to_string()
}

pub fn html_sub_super_script(input: &str, mappings: &HtmlMappings) -> String {
    let sub_re = fancy_regex::Regex::new(r"<sub>(.)</sub>").unwrap();
    let super_re = fancy_regex::Regex::new(r"<super>(.)</super>").unwrap();
    let result  = input;
    let result = replace_group_with_mapping(&sub_re, result, &mappings.subscript);
    let result = replace_group_with_mapping(&super_re, &result, &mappings.superscript);
    result
}