// Only bundled images registered here may be rendered or served by the site.
pub fn get(path: &str) -> Option<&'static str> {
    match path {
        "/assets/cozysoft-logo.svg" => Some(include_str!("../assets/cozysoft-logo.svg")),
        _ => None,
    }
}
