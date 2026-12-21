use std::collections::BTreeMap;
use std::str::FromStr;

/// Helper to parse a CLI text table
pub struct TextTable {
    columns: Vec<(String, usize)>,
    rows: Vec<Vec<char>>,
}

impl FromStr for TextTable {
    type Err = !;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut lines = text.lines();
        let header: Vec<char> = lines.next().expect("a header line").chars().collect();
        let starts: Vec<usize> = (0..header.len())
            .filter(|&i| header[i] != ' ' && (i == 0 || i >= 2 && header[i - 2..i] == [' ', ' ']))
            .collect();
        let columns = starts
            .iter()
            .enumerate()
            .map(|(n, &start)| (cell(&header, &starts, n), start))
            .collect();
        Ok(Self {
            columns,
            rows: lines.map(|line| line.chars().collect()).collect(),
        })
    }
}
impl TextTable {
    /// Each row, as cells keyed by column reader
    pub fn rows(&self) -> Vec<BTreeMap<String, String>> {
        let starts: Vec<usize> = self.columns.iter().map(|(_, start)| *start).collect();
        self.rows
            .iter()
            .map(|row| {
                self.columns
                    .iter()
                    .enumerate()
                    .map(|(n, (name, _))| (name.clone(), cell(row, &starts, n)))
                    .collect()
            })
            .collect()
    }
}

/// The text of `line` in the column that begins at `starts[n]`, trimmed.
fn cell(line: &[char], starts: &[usize], n: usize) -> String {
    let from = starts[n].min(line.len());
    let to = starts
        .get(n + 1)
        .map_or(line.len(), |&next| next.min(line.len()));
    line[from..to].iter().collect::<String>().trim().to_string()
}

/// The value on the line of `text` that is labelled `label`.
pub fn field<'a>(text: &'a str, label: &str) -> &'a str {
    text.lines()
        .find_map(|line| line.strip_prefix(label)?.strip_prefix(':'))
        .unwrap_or_else(|| panic!("no {label} in:\n{text}"))
        .trim()
}

/// The part of `text` under the title `title`, up to the next blank line.
pub fn section<'a>(text: &'a str, title: &str) -> &'a str {
    text.split("\n\n")
        .find_map(|part| part.strip_prefix(title)?.strip_prefix(":\n"))
        .unwrap_or_else(|| panic!("no {title} in:\n{text}"))
}
