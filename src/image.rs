const MEDIA_PREFIX: &str = "https://media.rawg.io/media/";

pub fn resized_image(url: &str, width: u32) -> String {
    match url.strip_prefix(MEDIA_PREFIX) {
        Some(path) if !path.starts_with("resize/") && !path.starts_with("crop/") => {
            format!("{MEDIA_PREFIX}resize/{width}/-/{path}")
        }
        _ => url.to_string(),
    }
}

pub fn cropped_image(url: &str, width: u32, height: u32) -> String {
    match url.strip_prefix(MEDIA_PREFIX) {
        Some(path) if !path.starts_with("resize/") && !path.starts_with("crop/") => {
            format!("{MEDIA_PREFIX}crop/{width}/{height}/{path}")
        }
        _ => url.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const IMAGE: &str =
        "https://media.rawg.io/media/games/456/456dea5e1c7e3cd07060c14e96612001.jpg";

    #[test]
    fn resizes_a_rawg_image() {
        assert_eq!(
            resized_image(IMAGE, 640),
            "https://media.rawg.io/media/resize/640/-/games/456/456dea5e1c7e3cd07060c14e96612001.jpg"
        );
    }

    #[test]
    fn crops_a_rawg_image() {
        assert_eq!(
            cropped_image(IMAGE, 600, 400),
            "https://media.rawg.io/media/crop/600/400/games/456/456dea5e1c7e3cd07060c14e96612001.jpg"
        );
    }

    #[test]
    fn leaves_other_urls_untouched() {
        let resized = resized_image(IMAGE, 640);

        for url in ["https://example.com/image.jpg", resized.as_str()] {
            assert_eq!(resized_image(url, 420), url);
            assert_eq!(cropped_image(url, 600, 400), url);
        }
    }
}
