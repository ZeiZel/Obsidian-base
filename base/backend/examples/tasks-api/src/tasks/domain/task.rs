use thiserror::Error;

pub struct Task {
    pub id: i32,
    pub title: Title,
    pub done: bool,
}

pub struct Title(String);

#[derive(Debug, Error)]
#[error("title must contain 1 to 120 characters and no NUL")]
pub struct InvalidTitle;

impl Title {
    pub fn new(input: &str) -> Result<Self, InvalidTitle> {
        let input = input.trim();
        if (1..=120).contains(&input.chars().count()) && !input.contains('\0') {
            Ok(Self(input.to_owned()))
        } else {
            Err(InvalidTitle)
        }
    }

    pub fn into_string(self) -> String {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::Title;

    #[test]
    fn title_trims_edges_and_checks_unicode_length() {
        assert_eq!(Title::new("  Rust  ").unwrap().into_string(), "Rust");
        assert!(Title::new("  ").is_err());
        assert!(Title::new("x\0y").is_err());
        assert!(Title::new(&"ё".repeat(120)).is_ok());
        assert!(Title::new(&"ё".repeat(121)).is_err());
    }
}
