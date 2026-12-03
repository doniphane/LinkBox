/// Maximum accepted title length, in characters.
pub const MAX_TITLE_CHARS: usize = 200;
/// Maximum accepted URL length, in characters.
pub const MAX_URL_CHARS: usize = 2048;
/// Maximum accepted tag length, in characters.
pub const MAX_TAG_CHARS: usize = 50;

/// A validated bookmark ready to be inserted into the database.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewBookmark {
    pub title: String,
    pub url: String,
    pub tag: Option<String>,
}

/// Validate and normalize user input.
///
/// All validation errors are collected so the form can show every problem at
/// once. Text fields are trimmed; an empty tag is stored as `NULL`.
pub fn validate_bookmark(title: &str, url: &str, tag: &str) -> Result<NewBookmark, Vec<String>> {
    let title = title.trim();
    let url = url.trim();
    let tag = tag.trim().trim_start_matches('#').trim();

    let mut errors = Vec::new();

    if title.is_empty() {
        errors.push("Title is required.".to_string());
    } else if title.chars().count() > MAX_TITLE_CHARS {
        errors.push(format!(
            "Title must be {MAX_TITLE_CHARS} characters or fewer."
        ));
    }

    if url.is_empty() {
        errors.push("URL is required.".to_string());
    } else {
        let scheme = url.split_once("://").map(|(scheme, _)| scheme);

        match scheme {
            Some(scheme)
                if scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https") =>
            {
                let rest = url
                    .split_once("://")
                    .map(|(_, rest)| rest)
                    .unwrap_or_default();
                let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();

                if authority.is_empty() {
                    errors.push("URL must include a host after the scheme.".to_string());
                }
            }
            _ => errors.push("URL must start with http:// or https://.".to_string()),
        }

        if url.chars().any(char::is_whitespace) {
            errors.push("URL must not contain spaces.".to_string());
        }

        if url.chars().count() > MAX_URL_CHARS {
            errors.push(format!("URL must be {MAX_URL_CHARS} characters or fewer."));
        }
    }

    if tag.chars().count() > MAX_TAG_CHARS {
        errors.push(format!("Tag must be {MAX_TAG_CHARS} characters or fewer."));
    }

    if errors.is_empty() {
        Ok(NewBookmark {
            title: title.to_string(),
            url: url.to_string(),
            tag: (!tag.is_empty()).then(|| tag.to_string()),
        })
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_valid_bookmark_and_trims_fields() {
        let result = validate_bookmark("  Leptos docs  ", "  https://leptos.dev  ", "  #rust  ")
            .expect("valid input should pass");

        assert_eq!(
            result,
            NewBookmark {
                title: "Leptos docs".to_string(),
                url: "https://leptos.dev".to_string(),
                tag: Some("rust".to_string()),
            }
        );
    }

    #[test]
    fn empty_tag_becomes_none() {
        let result = validate_bookmark("Title", "http://example.com", "   ")
            .expect("valid input should pass");

        assert_eq!(result.tag, None);
    }

    #[test]
    fn accepts_uppercase_scheme() {
        let result = validate_bookmark("Title", "HTTPS://example.com", "");

        assert!(result.is_ok());
    }

    #[test]
    fn reports_missing_title_and_url_together() {
        let errors = validate_bookmark("   ", "   ", "").unwrap_err();

        assert_eq!(
            errors,
            vec![
                "Title is required.".to_string(),
                "URL is required.".to_string(),
            ]
        );
    }

    #[test]
    fn rejects_non_http_urls() {
        for url in [
            "example.com",
            "ftp://example.com",
            "javascript:alert(1)",
            "http:/example.com",
        ] {
            let errors = validate_bookmark("Title", url, "").unwrap_err();

            assert!(
                errors.contains(&"URL must start with http:// or https://.".to_string()),
                "unexpected errors for {url}: {errors:?}"
            );
        }
    }

    #[test]
    fn rejects_urls_without_a_host() {
        let errors = validate_bookmark("Title", "https://", "").unwrap_err();

        assert!(errors.contains(&"URL must include a host after the scheme.".to_string()));
    }

    #[test]
    fn rejects_urls_with_spaces() {
        let errors = validate_bookmark("Title", "https://example.com/some page", "").unwrap_err();

        assert!(errors.contains(&"URL must not contain spaces.".to_string()));
    }

    #[test]
    fn rejects_overlong_fields() {
        let title = "a".repeat(MAX_TITLE_CHARS + 1);
        let url = format!("https://example.com/{}", "a".repeat(MAX_URL_CHARS));
        let tag = "a".repeat(MAX_TAG_CHARS + 1);

        let errors = validate_bookmark(&title, &url, &tag).unwrap_err();

        assert!(errors.contains(&format!(
            "Title must be {MAX_TITLE_CHARS} characters or fewer."
        )));
        assert!(errors.contains(&format!("URL must be {MAX_URL_CHARS} characters or fewer.")));
        assert!(errors.contains(&format!("Tag must be {MAX_TAG_CHARS} characters or fewer.")));
    }
}
