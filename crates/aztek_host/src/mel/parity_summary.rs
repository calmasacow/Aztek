//! Build the parity summary from the ledger. Shared with the Cargo build script.

use std::path::{Path, PathBuf};

/// A tab-separated file with a header row. Cells stay as written (tabs and newlines in them are escaped).
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    pub fn parse(text: &str) -> Table {
        let mut lines = text.lines().filter(|l| !l.is_empty());
        let header: Vec<String> = lines.next().unwrap_or("").split('\t').map(str::to_string).collect();
        let rows = lines
            .map(|l| {
                let mut r: Vec<String> = l.split('\t').map(str::to_string).collect();
                r.resize(header.len(), String::new());
                r
            })
            .collect();
        Table { header, rows }
    }

    pub fn col(&self, name: &str) -> Option<usize> {
        self.header.iter().position(|h| h == name)
    }

    pub fn text(&self) -> String {
        let mut s = self.header.join("\t");
        s.push('\n');
        for r in &self.rows {
            s.push_str(&r.join("\t"));
            s.push('\n');
        }
        s
    }
}

/// One line of `parity/areas.tsv`.
#[derive(Clone, Debug)]
pub struct Area {
    pub area: String,
    /// The columns that name a row, comma-separated in the file.
    pub key: Vec<String>,
    /// `commands`, `flags`, `node_types`, `node_attributes`, or `hand`.
    pub check: String,
    pub weight: f64,
}

pub fn areas(dir: &Path) -> Result<Vec<Area>, String> {
    let path = dir.join("areas.tsv");
    let t = Table::parse(&std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?);
    let get = |r: &Vec<String>, n: &str| t.col(n).and_then(|i| r.get(i)).cloned().unwrap_or_default();
    Ok(t.rows
        .iter()
        .map(|r| Area {
            area: get(r, "area"),
            key: get(r, "key").split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(),
            check: get(r, "check"),
            weight: get(r, "weight").parse().unwrap_or(1.0),
        })
        .collect())
}

/// Counts for one area: rows, done, partial, missing, n/a.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Counts {
    pub rows: usize,
    pub done: usize,
    pub partial: usize,
    pub missing: usize,
    pub na: usize,
}

impl Counts {
    /// Done, and partial at half, over the rows that apply; None when none do.
    pub fn percent(&self) -> Option<f64> {
        let applies = self.rows - self.na;
        (applies > 0).then(|| (self.done as f64 + 0.5 * self.partial as f64) * 100.0 / applies as f64)
    }
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

/// Summarize on-disk rows, using any checked replacements that have not been written yet.
pub fn summarize(dir: &Path, updates: &[(PathBuf, String)]) -> Result<String, String> {
    let mut summary = Table {
        header: ["area", "rows", "done", "partial", "missing", "na", "percent", "weight"].map(String::from).to_vec(),
        rows: Vec::new(),
    };
    let (mut sum, mut weights) = (0.0, 0.0);
    let mut errors = Vec::new();
    for a in areas(dir)? {
        let path = dir.join(format!("{}.tsv", a.area));
        let text = match updates.iter().find(|(p, _)| *p == path) {
            Some((_, text)) => text.clone(),
            None => match std::fs::read_to_string(&path) {
                Ok(text) => text,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
                Err(e) => return Err(format!("{}: {e}", path.display())),
            },
        };
        let mut c = Counts::default();
        if !text.is_empty() {
            let t = Table::parse(&text);
            let si = t.col("status").ok_or_else(|| format!("{}: no status column", path.display()))?;
            for (n, r) in t.rows.iter().enumerate() {
                match r[si].as_str() {
                    "done" => c.done += 1,
                    "partial" => c.partial += 1,
                    "" | "missing" => c.missing += 1,
                    "n/a" => c.na += 1,
                    other => errors.push(format!("{}:{}: status '{other}' (done, partial, missing or n/a)", path.display(), n + 2)),
                }
                c.rows += 1;
            }
        }
        if let Some(p) = c.percent() {
            sum += p * a.weight;
            weights += a.weight;
        }
        summary.rows.push(vec![
            a.area,
            c.rows.to_string(),
            c.done.to_string(),
            c.partial.to_string(),
            c.missing.to_string(),
            c.na.to_string(),
            c.percent().map(|p| format!("{:.1}", round1(p))).unwrap_or_default(),
            format!("{}", a.weight),
        ]);
    }
    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    let all = if weights > 0.0 { sum / weights } else { 0.0 };
    summary.rows.push(vec!["all".into(), String::new(), String::new(), String::new(), String::new(), String::new(), format!("{:.1}", round1(all)), String::new()]);
    Ok(summary.text())
}
