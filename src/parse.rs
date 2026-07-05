use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::Path;
use crate::sound_change::rules::SoundChangeRule;
use crate::utils::{html_sub_super_script, HtmlMappings};

pub fn preprocess_diachronica() {
    let mappings = HtmlMappings::read();
    let path = Path::new("assets/diachronica/data-raw-trimmed.txt");
    let file = File::open(path).unwrap();
    let reader = BufReader::new(file);
    let mut output = vec![];
    let mut i = 0;
    println!("Preprocessing Index Diachronica Data ...\n");
    for line in reader.lines() {
        let Ok(line) = line else {
            continue
        };
        let result = html_sub_super_script(&line, &mappings);
        output.push(result);
        i += 1;
        if i % 433 == 0 {
            print!("\r{i}");
            std::io::stdout().flush().unwrap();
        }
    }

    println!("\n");

    let mut writer = BufWriter::new(File::create("assets/diachronica/preprocessed.txt").unwrap());
    for line in output {
        writeln!(writer, "{}", line).unwrap();
    }
    writer.flush().unwrap();

    split_diachronica()
}

pub fn split_diachronica() {
    let reader = BufReader::new(File::open("assets/diachronica/preprocessed.txt").unwrap());
    let mut current : Option<BufWriter<_>>= None;
    let re = fancy_regex::Regex::new(r"S [0-9]+[^0-9\.]").unwrap();
    for line in reader.lines().filter_map(|v| v.ok()) {
        if re.is_match(&line).unwrap() {
            if let Some(w) = &mut current {
                w.flush().unwrap();
            }
            let split = line.split_whitespace().collect::<Vec<_>>();
            let end = (&split[2..]).join("_");
            let name = format!("{}_{}", split[1], end);
            println!("{name}");
            current = Some(
                BufWriter::new(File::create(format!("assets/diachronica/split/{name}.txt")).unwrap())
            );
        }
        if let Some(writer) = &mut current {
            writeln!(writer, "{}", line).unwrap();
        }
    }
    if let Some(w) = &mut current {
        w.flush().unwrap();
    }
}

#[derive(Default, Debug)]
pub struct RawSoundChangeGroup {
    name: String,
    index: String,
    from: Option<String>,
    to: Option<String>,
    text: Vec<String>,
    changes: Vec<(String, Option<String>)>,
}

pub fn read_raw_groups(input: impl AsRef<Path> + std::fmt::Debug) -> Vec<RawSoundChangeGroup> {
    let mut groups = vec![];
    let path = Path::new(input.as_ref());
    let file_name = path.file_name().unwrap().to_str().unwrap();
    let reader = BufReader::new(File::open(path).unwrap());
    for line in reader.lines().filter_map(|v| v.ok()) {
        if line.trim().is_empty() { continue; }
        if !line.contains(" ") { continue; }
        let (identifier, content) = line.split_once(" ").unwrap();
        match identifier.trim() {
            "S" => {
                let mut group = RawSoundChangeGroup::default();
                group.name = content.to_string();
                let split = content.split_whitespace().collect::<Vec<_>>();
                if let Some(i) = split.iter().position(|&x| x == "to") {
                    group.from = Some((&split[1..i]).join(" "));
                    group.to = Some((&split[i+1..]).join(" "));
                }
                group.index = split[0].to_string();
                groups.push(group);
            }
            "C" => {
                if let Some(last) = groups.last_mut() {
                    let context = if content.starts_with("—") {
                        last.text.last().cloned()
                    } else {
                        None
                    };
                    last.changes.push((content.trim_start_matches("—").trim().to_string(), context));
                }
            }
            "T" => {
                if let Some(last) = groups.last_mut() {
                    last.text.push(content.replace("<p>", "").replace("</p>", ""));
                }
            }
            "R" => {}
            _ => {
                println!("{line}");
            }
        }

        if groups.is_empty() { continue; }
    }

    groups
}


#[derive(Default, Debug)]
pub struct SoundChangeGroup{
    name: String,
    index: String,
    from: Option<String>,
    to: Option<String>,
    changes: Vec<(SoundChangeRule, Option<String>)>,
}



pub fn build_groups(groups: &[RawSoundChangeGroup]) -> Vec<SoundChangeGroup> {
    let mut result = vec![];
    for g in groups {
        let mut group = SoundChangeGroup {
            name: g.name.clone(),
            index: g.index.clone(),
            from: g.from.clone(),
            to: g.to.clone(),
            changes: vec![],
        };

        for (s, add) in &g.changes {
            if let Some(change) = parse_rule(s) {
                group.changes.push((change, add.clone()));
            } else {
                println!("Failed to parse: {s}");
            }
        }
        result.push(group);
    }
    result
}

pub fn parse_rule(input: &str) -> Option<SoundChangeRule> {
    let re = fancy_regex::Regex::new(
        r"(?x)
        (?P<from>[/\s\w\d{}̪,ʕŋʎʝ]+)
        \s*(?:->|→|➡️|>)\s*
        (?P<to>[/\s\w\d{}̪,ʕŋʎʝ]+?)
        (?:\s*/\s*(?P<context>[^\s(]+))?
    ",
    )
        .unwrap();
return
    if let Ok(Some(caps)) = re.captures(input) {
        let from = caps.name("from")?.as_str().trim().to_string();
        let to = caps.name("to")?.as_str().trim().to_string();

        let mut context_before = String::new();
        let mut context_after = String::new();
        if let Some(ctx_match) = caps.name("context") {
            if let Some((before, after)) = ctx_match.as_str().split_once('_') {
                context_before = before.trim().to_string();
                context_after = after.trim().to_string();
            }
        }

        Some(SoundChangeRule::custom(from, to, context_before, context_after))
    } else {
        println!(">>> Could not parse rule syntax from line: {input}");
        None
    };
}

