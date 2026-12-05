/// A small CSV writer for exports: quotes a field only when it needs it.
#[derive(Default)]
pub struct Csv {
    out: String,
}

impl Csv {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn row<I, S>(&mut self, fields: I) -> &mut Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let line: Vec<String> = fields.into_iter().map(|field| escape(field.as_ref())).collect();
        self.out.push_str(&line.join(","));
        self.out.push_str("\r\n");
        self
    }

    pub fn finish(self) -> String {
        self.out
    }
}

fn escape(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_only_when_needed() {
        let mut csv = Csv::new();
        csv.row(["a", "b,c", "say \"hi\""]);
        assert_eq!(csv.finish(), "a,\"b,c\",\"say \"\"hi\"\"\"\r\n");
    }
}
