//! ARA 1631 — Water Quality Lab: core analysis (no external crates).

pub const AGENT: &str = "ara1631";
pub const PORT: u16 = 16310;
pub const VERB: &str = "assess";
pub const SCORE_UNIT: &str = "";
pub const FIELD_KEYS: &[&str] = &["ph", "turbidity_ntu", "oxygen_mg_l"];

#[derive(Debug, Clone)]
pub struct Item {
    pub name: String,
    pub group: String,
    pub values: Vec<f64>,
    pub score: f64,
    pub class_index: usize,
}

#[derive(Debug, Clone)]
pub struct Summary {
    pub count: usize,
    pub average: f64,
    pub top: String,
    pub top_score: f64,
    pub lowest: String,
    pub lowest_score: f64,
    pub total_third: f64,
    pub groups: usize,
}

#[derive(Debug, Clone)]
pub struct Analysis {
    pub items: Vec<Item>,
    pub summary: Summary,
    pub input_json: String,
}

pub fn round2(x: f64) -> f64 { (x * 100.0).round() / 100.0 }

pub fn score_of(values: &[f64]) -> f64 {
    let mut v = values.to_vec();
    while v.len() < 4 { v.push(1.0); }
    70.0-(v[0]-7.0).abs()*10.0-v[1]*2.0+v[2]*3.0
}

pub fn class_index(score: f64) -> usize {
    if score >= 80.0 { 0 } else if score >= 60.0 { 1 } else { 2 }
}

pub fn class_names(lang: &str) -> [&'static str; 3] {
    match lang {
        "pt" => ["limpa", "observar", "turva"],
        "es" => ["clara", "vigilar", "turbia"],
        _ => ["clear", "watch", "murky"],
    }
}

pub fn agent_name(lang: &str) -> &'static str {
    match lang { "pt" => "Laboratório de Qualidade da Água", "es" => "Laboratorio de Calidad del Agua", _ => "Water Quality Lab" }
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+' {
            end = j + c.len_utf8();
        } else { break; }
    }
    rest[..end].parse().ok()
}

fn item_objects(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    let mut in_str = false;
    let mut esc = false;
    for (i, c) in input.char_indices() {
        if in_str {
            if esc { esc = false; } else if c == '\\' { esc = true; } else if c == '"' { in_str = false; }
            continue;
        }
        match c {
            '"' => in_str = true,
            '{' => { if depth == 1 { start = Some(i); } depth += 1; }
            '}' => { depth -= 1; if depth == 1 { if let Some(s0) = start.take() { out.push(input[s0..=i].to_string()); } } }
            _ => {}
        }
    }
    out
}

pub fn analyze(input: &str) -> Result<Analysis, String> {
    let objects = item_objects(input);
    if objects.is_empty() { return Err("no items".into()); }
    let mut items = Vec::new();
    for obj in &objects {
        let name = field_str(obj, "name").filter(|s| !s.is_empty()).ok_or("item without name")?;
        let group = field_str(obj, "group").filter(|s| !s.is_empty()).unwrap_or_else(|| "general".into());
        let mut values = Vec::new();
        for k in FIELD_KEYS {
            values.push(field_num(obj, k).ok_or_else(|| format!("item {}: missing numeric field {}", name, k))?);
        }
        if (VERB == "cultures" || VERB == "growth") && *values.last().unwrap() == 0.0 {
            return Err(format!("item {}: days must be > 0", name));
        }
        let score = round2(score_of(&values));
        items.push(Item { name, group, values, score, class_index: class_index(score) });
    }
    let mut sorted = items.clone();
    sorted.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
    let mut groups: Vec<&str> = items.iter().map(|i| i.group.as_str()).collect();
    groups.sort(); groups.dedup();
    let summary = Summary {
        count: items.len(),
        average: round2(items.iter().map(|i| i.score).sum::<f64>() / items.len() as f64),
        top: sorted[0].name.clone(), top_score: sorted[0].score,
        lowest: sorted[sorted.len() - 1].name.clone(), lowest_score: sorted[sorted.len() - 1].score,
        total_third: round2(items.iter().map(|i| i.values[2]).sum()),
        groups: groups.len(),
    };
    Ok(Analysis { items, summary, input_json: input.trim().to_string() })
}

pub const DEMO_JSON: &str = r#"{"items": [{"name": "Tap sample", "group": "treated", "ph": 7.2, "turbidity_ntu": 0.8, "oxygen_mg_l": 8.1}, {"name": "River upstream", "group": "river", "ph": 7.5, "turbidity_ntu": 4.5, "oxygen_mg_l": 9.0}, {"name": "Pond", "group": "pond", "ph": 8.1, "turbidity_ntu": 12, "oxygen_mg_l": 6.2}, {"name": "Rain barrel", "group": "rain", "ph": 6.3, "turbidity_ntu": 2.0, "oxygen_mg_l": 7.4}, {"name": "Well", "group": "groundwater", "ph": 7.0, "turbidity_ntu": 1.5, "oxygen_mg_l": 5.8}]}"#;

pub fn demo() -> Analysis { analyze(DEMO_JSON).expect("demo") }

pub fn demo_text(lang: &str) -> String {
    let lang = if ["en", "pt", "es"].contains(&lang) { lang } else { "en" };
    let res = demo();
    let mut out = format!("ARA 1631 — {} (demo, 2026-12-18)\n", agent_name(lang));
    for it in &res.items {
        out += &format!("- {:<18} {:9.2} {:<5} {}\n", it.name, it.score, SCORE_UNIT, class_names(lang)[it.class_index]);
    }
    out += &format!("{} entries · average {:.2} · top {} · lowest {}\n",
        res.summary.count, res.summary.average, res.summary.top, res.summary.lowest);
    out
}

pub fn escape(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }

pub fn to_json(res: &Analysis) -> String {
    let items: Vec<String> = res.items.iter().map(|i| format!(
        "{{\"name\":\"{}\",\"group\":\"{}\",\"values\":[{}],\"score\":{:.2},\"class_index\":{}}}",
        escape(&i.name), escape(&i.group),
        i.values.iter().map(|v| format!("{}", v)).collect::<Vec<_>>().join(","),
        i.score, i.class_index)).collect();
    let s = &res.summary;
    format!("{{\"items\":[{}],\"summary\":{{\"count\":{},\"average\":{:.2},\"top\":\"{}\",\"top_score\":{:.2},\"lowest\":\"{}\",\"lowest_score\":{:.2},\"total_third\":{:.2},\"groups\":{}}},\"input\":{}}}",
        items.join(","), s.count, s.average, escape(&s.top), s.top_score,
        escape(&s.lowest), s.lowest_score, s.total_third, s.groups, res.input_json)
}
