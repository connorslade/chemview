use std::borrow::Cow;

pub struct Parser<'a> {
    lines: Vec<&'a str>,
    next: usize,
}

impl<'a> Parser<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            lines: source.lines().collect(),
            next: 0,
        }
    }

    pub fn next(&mut self) -> Option<&'a str> {
        loop {
            if self.is_eof() {
                return None;
            }

            let out = self.lines[self.next];
            self.next += 1;

            // ignore comments
            if !out.starts_with('#') {
                return Some(out);
            }
        }
    }

    pub fn backtrack(&mut self) {
        self.next = self.next.saturating_sub(1);
    }

    pub fn is_eof(&self) -> bool {
        self.next >= self.lines.len()
    }
}

impl<'a> Parser<'a> {
    pub fn next_block(&mut self) -> Option<&'a str> {
        while let Some(next) = self.next() {
            if let Some(name) = next.strip_prefix("data_") {
                return Some(name);
            }
        }

        None
    }

    pub fn next_value(&mut self) -> Option<String> {
        let Some(data) = self.next().and_then(|l| l.strip_prefix(';')) else {
            return None;
        };

        let mut out = data.to_string();
        while let Some(next) = self.next() {
            if let Some(data) = next.strip_suffix(';') {
                out.push_str(data);
                break;
            } else {
                out.push_str(next);
            }
        }

        Some(out)
    }

    pub fn read_table_heading(&mut self) -> Option<&'a str> {
        if let Some(next) = self.next() {
            if let Some(property) = next.strip_prefix('_') {
                return Some(property);
            } else {
                self.backtrack();
            }
        }

        None
    }

    pub fn read_table_value(&mut self, n: usize) -> Option<Vec<Cow<'a, str>>> {
        let mut out = Vec::new();
        while out.len() < n
            && let Some(next) = self.next()
        {
            if next.starts_with('_') || next == "loop_" || next == "data_" {
                self.backtrack();
                return None;
            }

            if next.starts_with(';') {
                self.backtrack();
                out.push(Cow::Owned(self.next_value().unwrap()));
            } else {
                out.extend(next.split_whitespace().map(Cow::Borrowed));
            }
        }

        (!out.is_empty()).then_some(out)
    }
}
