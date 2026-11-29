use crate::production::Error;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct FileProdCountryCode(String);

impl FileProdCountryCode {
    /// Builds a new [FileProdCountryCode] from readable string,
    /// which must follow the 3-letter naming convention.
    pub fn new(country_code: &str) -> Result<Self, Error> {
        if country_code.len() != 3 {
            return Err(Error::CountryCodeLen);
        }

        if !country_code.chars().all(|c| c.is_alphabetic()) {
            return Err(Error::CountryCodeAlphabetic);
        }

        Ok(Self(country_code.to_string()))
    }
}

impl Into<String> for FileProdCountryCode {
    fn into(self) -> String {
        self.0.to_string()
    }
}

impl std::ops::Deref for FileProdCountryCode {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[cfg(test)]
mod test {
    use crate::production::FileProdCountryCode;
    use std::str::FromStr;

    #[test]
    fn valid_parsing() {
        for code in ["FRA", "USA", "ENG", "VAL"] {
            let parsed = FileProdCountryCode::from_str(code).unwrap();
            assert_eq!(parsed.to_string(), code, "string reciprocal issue");
        }
    }

    #[test]
    fn invalid_parsing() {
        for code in ["TOO_LONG", "USAA", "US", "U"] {
            assert!(FileProdCountryCode::from_str(code).is_err());
        }
    }
}
