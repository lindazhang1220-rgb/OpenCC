// Use OpenCC's existing parser locally. The URL is a transient part of the
// same one-use authorization as the process tree, capture folder and model.
fn checked_browser_link(input: &str, value: Option<String>) -> Result<Option<String>, String> {
    let browser = input.starts_with("browser:");
    let Some(raw) = value else {
        return if browser { Err("invalid_video_url".into()) } else { Ok(None) };
    };
    let (scheme, rest) = raw.split_once("://").ok_or("invalid_video_url")?;
    if !browser || !matches!(scheme.to_ascii_lowercase().as_str(), "http" | "https")
        || rest.is_empty() || rest.starts_with('/') || rest.starts_with(char::is_whitespace)
        || raw.contains(['\\', '"']) {
        return Err("invalid_video_url".into());
    }
    let url = crate::url_media::validate_url(&raw).map_err(|_| "invalid_video_url")?;
    if !url.as_str().is_ascii() || url.as_str().len() > 4096 { return Err("invalid_video_url".into()); }
    Ok(Some(url.into()))
}
