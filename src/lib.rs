use std::fmt::{self, Debug, Display, Formatter};

pub struct SecretString(String);

impl Display for SecretString {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", "*".repeat(self.0.len()))
    }
}

impl Debug for SecretString {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", "*".repeat(self.0.len()))
    }
}

impl SecretString {
    pub fn new(s: impl ToString) -> Self {
        SecretString(s.to_string())
    }

    pub fn value(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::SecretString;

    #[test]
    fn test_display() {
        let secret = SecretString::new("my_secret");
        assert_eq!(format!("{}", secret), "*********")
    }

    #[test]
    fn test_debug() {
        let secret = SecretString::new("my_secret");
        assert_eq!(format!("{:?}", secret), "*********");
    }
}
